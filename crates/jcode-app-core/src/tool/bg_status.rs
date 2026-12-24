use super::*;

pub(super) fn status_label(status: &BackgroundTaskStatus) -> &'static str {
    match status {
        BackgroundTaskStatus::Running => "running",
        BackgroundTaskStatus::Completed => "completed",
        BackgroundTaskStatus::Superseded => "superseded",
        BackgroundTaskStatus::Failed => "failed",
    }
}

pub(super) fn is_terminal(status: &BackgroundTaskStatus) -> bool {
    !matches!(status, BackgroundTaskStatus::Running)
}

// Legacy Bash workers return the command output without a structured exit.
// The task is finished, not missing, but its text cannot prove success.
pub(super) fn unreported_bash_exit(task: &background::TaskStatusFile) -> bool {
    task.tool_name == "bash"
        && task.status == BackgroundTaskStatus::Completed
        && task.exit_code.is_none()
}

pub(super) fn display_status(task: &background::TaskStatusFile) -> &'static str {
    if unreported_bash_exit(task) {
        "completed (exit code not reported)"
    } else {
        status_label(&task.status)
    }
}

pub(super) fn is_success(task: &background::TaskStatusFile) -> Option<bool> {
    if task.outcome_unknown() || unreported_bash_exit(task) {
        return None;
    }
    match task.status {
        BackgroundTaskStatus::Running => None,
        BackgroundTaskStatus::Completed => Some(task.exit_code.is_none_or(|code| code == 0)),
        BackgroundTaskStatus::Superseded => Some(true),
        BackgroundTaskStatus::Failed => Some(false),
    }
}

pub(super) fn parse_status_filter(value: Option<&Value>) -> HashSet<&'static str> {
    let mut set = HashSet::new();
    let Some(value) = value else {
        return set;
    };

    let mut add = |raw: &str| match raw.to_ascii_lowercase().as_str() {
        "running" => {
            set.insert("running");
        }
        "completed" | "success" | "succeeded" => {
            set.insert("completed");
        }
        "failed" | "failure" | "error" => {
            set.insert("failed");
        }
        "superseded" => {
            set.insert("superseded");
        }
        "terminal" | "finished" | "done" => {
            set.insert("completed");
            set.insert("failed");
            set.insert("superseded");
        }
        "all" | "any" => {}
        _ => {}
    };

    match value {
        Value::String(s) => add(s),
        Value::Array(items) => {
            for item in items {
                if let Some(s) = item.as_str() {
                    add(s);
                }
            }
        }
        _ => {}
    }

    set
}

pub(super) fn task_matches_filter(
    task: &background::TaskStatusFile,
    filter: &HashSet<&str>,
) -> bool {
    filter.is_empty() || filter.contains(status_label(&task.status))
}

pub(super) fn task_metadata(
    manager: &background::BackgroundTaskManager,
    task: &background::TaskStatusFile,
) -> Value {
    json!({
        "task_id": task.task_id,
        "display_name": task.display_name,
        "tool_name": task.tool_name,
        "status": status_label(&task.status),
        "is_terminal": is_terminal(&task.status),
        "outcome_unknown": task.outcome_unknown(),
        "is_success": is_success(task),
        "exit_code": task.exit_code,
        "error": task.error,
        "session_id": task.session_id,
        "started_at": task.started_at,
        "completed_at": task.completed_at,
        "duration_secs": task.duration_secs,
        "notify": task.notify,
        "wake": task.wake,
        "pid": task.pid,
        "detached": task.detached,
        "progress": task.progress,
        "event_history": task.event_history,
        "output_file": manager.output_path_for(&task.task_id).to_string_lossy(),
        "status_file": manager.status_path_for(&task.task_id).to_string_lossy(),
    })
}

pub(super) fn format_task_details(task: &background::TaskStatusFile) -> String {
    let mut output = format!(
        "Task: {}\n\
         Name: {}\n\
         Tool: {}\n\
         Status: {}\n\
         Session: {}\n\
         Started: {}\n",
        task.task_id,
        crate::message::background_task_display_label(
            &task.tool_name,
            task.display_name.as_deref()
        ),
        task.tool_name,
        display_status(task),
        task.session_id,
        task.started_at,
    );

    if let Some(completed) = task.completed_at.as_ref() {
        output.push_str(&format!("Completed: {}\n", completed));
    }
    if let Some(duration) = task.duration_secs {
        output.push_str(&format!("Duration: {:.2}s\n", duration));
    }
    if let Some(exit_code) = task.exit_code {
        output.push_str(&format!("Exit code: {}\n", exit_code));
    }
    if let Some(progress) = task.progress.as_ref() {
        output.push_str(&format!(
            "Progress: {}\n",
            crate::background::format_progress_display(progress, 18)
        ));
        output.push_str(&format!("Progress updated: {}\n", progress.updated_at));
    }
    output.push_str(&format!("Notify: {}\n", task.notify));
    output.push_str(&format!("Wake: {}\n", task.wake));
    if let Some(error) = task.error.as_ref() {
        output.push_str(&format!("Error: {}\n", error));
    }

    if !task.event_history.is_empty() {
        output.push_str("Recent events:\n");
        let start = task.event_history.len().saturating_sub(5);
        for event in &task.event_history[start..] {
            let message = event
                .message
                .as_deref()
                .filter(|message| !message.is_empty())
                .map(|message| format!(" · {}", crate::util::truncate_str(message, 80)))
                .unwrap_or_else(String::new);
            output.push_str(&format!(
                "- {:?} · {}{}\n",
                event.kind, event.timestamp, message
            ));
        }
    }

    output
}
