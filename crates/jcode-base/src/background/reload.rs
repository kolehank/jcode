use super::*;

impl BackgroundTaskManager {
    /// Abort every live in-process task before an exec-based server reload.
    ///
    /// `exec` replaces the process image without running destructors, so
    /// without this the spawned task futures simply vanish: their
    /// `kill_on_drop` children (e.g. cargo builds) are never killed and keep
    /// running orphaned, and their status files stay `Running` until the next
    /// process's reconcile sweep happens to notice. Aborting the handles here
    /// drops the futures (killing children) and persisting a terminal
    /// `Failed` status makes the interruption deterministic and immediately
    /// visible to `bg wait`/`bg status` and self-dev queue reconciliation.
    ///
    /// Returns the number of tasks finalized.
    pub async fn abort_live_tasks_for_reload(&self) -> usize {
        let tasks: Vec<RunningTask> = {
            let mut map = self.tasks.write().await;
            map.drain().map(|(_, task)| task).collect()
        };
        let mut finalized = 0;
        let mut pending_completions = Vec::new();

        for task in tasks {
            task.handle.abort();
            // Wait (bounded) for the aborted future to actually drop, so
            // kill_on_drop children are killed before the upcoming exec.
            let _ = tokio::time::timeout(Duration::from_secs(2), task.handle).await;

            let (notify_flag, wake_flag) = *task.delivery_flags.borrow();
            let prior_status = self.read_status_file(&task.status_path).await;
            // If the task won the race and finished naturally, keep its real
            // terminal status instead of stamping it as interrupted.
            if prior_status
                .as_ref()
                .is_some_and(|status| status.status != BackgroundTaskStatus::Running)
            {
                continue;
            }
            let error = "Interrupted by server reload: the owning server process was replaced before the task finished".to_string();
            let mut final_status = TaskStatusFile {
                task_id: task.task_id,
                tool_name: task.tool_name,
                display_name: prior_status
                    .as_ref()
                    .and_then(|status| status.display_name.clone())
                    .or(task.display_name),
                session_id: task.session_id,
                status: BackgroundTaskStatus::Failed,
                exit_code: None,
                error: Some(error.clone()),
                started_at: task.started_at_rfc3339,
                completed_at: Some(chrono::Utc::now().to_rfc3339()),
                duration_secs: Some(task.started_at.elapsed().as_secs_f64()),
                pid: None,
                owner_pid: Some(std::process::id()),
                owner_instance: Some(model::process_instance_token().to_string()),
                detached: false,
                notify: notify_flag,
                wake: wake_flag,
                progress: prior_status
                    .as_ref()
                    .and_then(|status| status.progress.clone()),
                event_history: prior_status
                    .map(|status| status.event_history)
                    .unwrap_or_default(),
                stall_wake_seconds: None,
            };
            push_task_event(
                &mut final_status,
                terminal_event_record(BackgroundTaskStatus::Failed, None, Some(&error)),
            );
            self.write_status_file(&task.status_path, &final_status)
                .await;
            if notify_flag || wake_flag {
                pending_completions.push(BackgroundTaskCompleted {
                    task_id: final_status.task_id.clone(),
                    tool_name: final_status.tool_name.clone(),
                    display_name: final_status.display_name.clone(),
                    session_id: final_status.session_id.clone(),
                    status: BackgroundTaskStatus::Failed,
                    exit_code: None,
                    output_preview: error.clone(),
                    output_file: self.output_dir.join(format!("{}.output", final_status.task_id)),
                    duration_secs: final_status.duration_secs.unwrap_or(0.0),
                    notify: notify_flag,
                    wake: wake_flag,
                });
            }
            finalized += 1;
        }

        if !pending_completions.is_empty() {
            let pending_path = self.output_dir.join("reload-pending-completions.json");
            let mut existing: Vec<BackgroundTaskCompleted> = tokio::fs::read(&pending_path)
                .await
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
            existing.extend(pending_completions);
            if let Ok(bytes) = serde_json::to_vec(&existing) {
                let _ = tokio::fs::write(&pending_path, bytes).await;
            }
        }

        finalized
    }

    /// Drain any reload-interrupted background task completions persisted for
    /// `session_id` before `exec` replaced the previous server process.
    pub async fn take_reload_pending_completions(
        &self,
        session_id: &str,
    ) -> Vec<BackgroundTaskCompleted> {
        let pending_path = self.output_dir.join("reload-pending-completions.json");
        let Ok(bytes) = tokio::fs::read(&pending_path).await else {
            return Vec::new();
        };
        let Ok(entries) = serde_json::from_slice::<Vec<BackgroundTaskCompleted>>(&bytes) else {
            let _ = tokio::fs::remove_file(&pending_path).await;
            return Vec::new();
        };
        let (matched, remaining): (Vec<_>, Vec<_>) = entries
            .into_iter()
            .partition(|entry| entry.session_id == session_id);
        if matched.is_empty() {
            return Vec::new();
        }
        if remaining.is_empty() {
            let _ = tokio::fs::remove_file(&pending_path).await;
        } else if let Ok(updated) = serde_json::to_vec(&remaining) {
            let _ = tokio::fs::write(&pending_path, updated).await;
        }
        matched
    }

}
