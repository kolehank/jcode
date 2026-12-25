use super::*;

// Only the local agent issuing this call can request promotion. A request may
// already be waiting before the shell starts. Dropping the sender is not one.
tokio::task_local! {
    pub(crate) static AGENT_HANDOFF: std::cell::Cell<Option<tokio::sync::oneshot::Receiver<String>>>;
}

pub(super) async fn agent_handoff() -> String {
    if let Ok(Some(request)) = AGENT_HANDOFF.try_with(std::cell::Cell::take)
        && let Ok(reason) = request.await
    {
        return reason;
    }
    std::future::pending().await
}

pub(super) fn agent_handoff_output(
    info: &crate::background::BackgroundTaskInfo,
    display_name: &str,
    reason: &str,
) -> ToolOutput {
    ToolOutput::new(format!(
        "Tool 'bash' was moved to background {reason} (task_id: {}).\n\n{BACKGROUND_WAIT_GUIDANCE}",
        info.task_id,
    ))
    .with_title(display_name)
    .with_metadata(json!({
        "background": true,
        "task_id": info.task_id,
        "display_name": display_name,
        "output_file": info.output_file.to_string_lossy(),
        "status_file": info.status_file.to_string_lossy(),
    }))
}

/// Carry the process status separately from arbitrary stdout. In particular,
/// a successful RPC can have a nonzero exit or have ended on a signal.
pub(super) fn command_receipt(output: String, code: Option<i32>) -> ToolOutput {
    let empty = output.trim().is_empty();
    let mut text = format_command_output(output, code);
    if code.is_none() {
        if empty {
            text.clear();
        } else {
            text.push_str("\n\n");
        }
        text.push_str("Command terminated without an exit code.");
    }
    ToolOutput::new(text).with_metadata(json!({"exit_code": code}))
}

pub(super) fn format_command_output(mut output: String, exit_code: Option<i32>) -> String {
    if output.len() > MAX_OUTPUT_LEN {
        output = truncate_str(&output, MAX_OUTPUT_LEN).to_string();
        output.push_str("\n... (output truncated)");
    }

    if let Some(code) = exit_code.filter(|code| *code != 0) {
        output.push_str(&format!("\n\nExit code: {}", code));
    }

    if output.trim().is_empty() {
        "Command completed successfully (no output)".to_string()
    } else {
        output
    }
}
