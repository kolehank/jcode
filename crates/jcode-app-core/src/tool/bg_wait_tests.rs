use super::*;
use anyhow::Result;

fn write_status(
    manager: &background::BackgroundTaskManager,
    sid: &str,
    id: &str,
    status: BackgroundTaskStatus,
    error: Option<String>,
) -> Result<()> {
    std::fs::write(
        manager.status_path_for(id),
        serde_json::to_vec(&serde_json::json!({
            "task_id":id, "session_id":sid, "tool_name":"test",
            "started_at":"now", "status":status, "error":error,
        }))?,
    )?;
    Ok(())
}

async fn until_blocking(sid: &str, mut wait: impl std::future::Future + Unpin) {
    let mut changes = crate::wait_registry::subscribe_changes();
    while crate::wait_registry::current(sid).is_none() {
        tokio::select! {
            _ = &mut wait => panic!("multi-wait returned before blocking"),
            changed = changes.changed() => changed.unwrap(),
        }
    }
}

#[tokio::test(start_paused = true)]
async fn multi_wait_rejects_disappearing_status_without_masking_unknown() -> Result<()> {
    use BackgroundTaskStatus::*;
    let dir = tempfile::tempdir()?;
    let manager = background::BackgroundTaskManager::with_output_dir(dir.path().into());
    let sid = "multi-wait::missing";
    let ids: [String; 2] = ["pending".into(), "other".into()];
    write_status(&manager, sid, &ids[0], Running, None)?;
    write_status(&manager, sid, &ids[1], Completed, None)?;
    let mut wait = std::pin::pin!(wait_many_polling(
        &manager,
        sid,
        &ids,
        Duration::from_secs(30),
        false,
        "all"
    ));
    until_blocking(sid, &mut wait).await;
    std::fs::remove_file(manager.status_path_for(&ids[0]))?;
    assert_eq!(
        wait.await.unwrap_err().to_string(),
        "Task not found: pending"
    );
    assert!(crate::wait_registry::current(sid).is_none());

    let lost = "tool outcome unknown: lost reply".to_string();
    write_status(&manager, sid, &ids[1], Failed, Some(lost))?;
    let error = wait_snapshot(&manager, &ids).await.unwrap_err();
    assert!(
        error.to_string().contains("tool outcome unknown")
            && error.to_string().contains(&ids[1]),
        "{error}"
    );
    Ok(())
}

#[tokio::test]
async fn first_failure_waits_for_a_failure_or_all_terminal() -> Result<()> {
    use BackgroundTaskStatus::*;
    let dir = tempfile::tempdir()?;
    let manager = background::BackgroundTaskManager::with_output_dir(dir.path().into());
    let sid = "bg_first_failure";
    let ids: [String; 2] = ["done".into(), "other".into()];
    let wait = || wait_many_polling(&manager, sid, &ids, Duration::ZERO, false, "first_failure");
    write_status(&manager, sid, &ids[0], Completed, None)?;
    write_status(&manager, sid, &ids[1], Running, None)?;
    assert_eq!(wait().await?.0, "timeout");
    write_status(&manager, sid, &ids[1], Completed, None)?;
    assert_eq!(wait().await?.0, "all_finished");
    Ok(())
}
