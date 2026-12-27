use super::*;
use anyhow::Result;

fn ctx(session: &str) -> ToolContext {
    ToolContext {
        session_id: session.to_string(),
        message_id: "msg".to_string(),
        tool_call_id: "call".to_string(),
        working_dir: None,
        stdin_request_tx: None,
        graceful_shutdown_signal: None,
        execution_mode: crate::tool::ToolExecutionMode::AgentTurn,
    }
}

#[tokio::test]
async fn hosted_bash_output_without_an_exit_is_not_confirmed_success() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let manager = background::BackgroundTaskManager::with_output_dir(dir.path().into());
    let sid = "bg-exit::legacy";
    let mut agent = ctx(sid);
    agent.execution_mode = crate::tool::ToolExecutionMode::AgentTurn;
    let mut ids = Vec::new();
    for text in ["Exit code: 0", "Exit code: 7"] {
        // A legacy response has a body, but no structured process result.
        let work = tokio::spawn(async move { Ok(ToolOutput::new(text)) });
        let id = manager.adopt("bash", sid, work).await.task_id;
        let task = manager
            .wait(&id, Duration::from_secs(3), false)
            .await
            .unwrap()
            .task;
        let meta = task_metadata(&manager, &task);
        assert!(meta["is_success"].is_null());
        assert_eq!(meta["outcome_unknown"], false);
        assert_eq!(meta["status"], "completed");
        assert_eq!(manager.output(&id).await.as_deref(), Some(text));
        ids.push(id);
    }
    for action in ["wait", "output", "tail", "status", "list"] {
        let input = json!({"action":action,"intent":"inspect","task_id":ids[0]});
        let result = BgTool::execute_with_manager(&manager, input, agent.clone()).await?;
        assert!(
            result.output.contains("exit code not reported"),
            "{action}: {result:?}"
        );
    }
    let input = json!({"action":"wait", "intent":"check both", "task_ids":ids, "wait_mode":"first_failure"});
    let result = BgTool::execute_with_manager(&manager, input, agent).await?;
    assert!(result.output.contains("all_finished"));
    assert_eq!(result.output.matches("exit code not reported").count(), 2);
    Ok(())
}
