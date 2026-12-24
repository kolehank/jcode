use super::*;

fn start_hosted_retry_test(
    rt: &tokio::runtime::Runtime,
    system: bool,
) -> (App, crate::tui::backend::RemoteConnection) {
    let mut app = create_test_app();
    let mut remote = crate::tui::backend::RemoteConnection::dummy();
    remote.mark_history_loaded();
    app.is_remote = true;
    app.remote_provider_name = Some("serverless".into());
    app.remote_provider_model = Some("gpt-5.5".into());
    app.remote_model_options = vec![
        openai_oauth_route("gpt-5.4"),
        claude_oauth_route("claude-sonnet-4"),
    ];
    app.auto_poke_incomplete_todos = true;
    app.auto_poke_default_on = true;
    if system {
        rt.block_on(remote::begin_remote_send(
            &mut app,
            &mut remote,
            String::new(),
            vec![],
            true,
            Some("continue".into()),
            true,
            0,
        ))
        .unwrap();
    } else {
        app.last_submitted_input = Some("original".into());
        rt.block_on(app.begin_remote_send(&mut remote, "original".into(), vec![], false))
            .unwrap();
    }
    app.queued_messages = vec![
        crate::todo::build_auto_poke_message(1),
        "my follow-up".into(),
    ];
    (app, remote)
}

#[test]
fn worker_provider_failure_does_not_restart_the_transport_budget() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let _guard = rt.enter();
    for (code, retry_after_secs) in [(503, None), (500, Some(1)), (529, None), (599, Some(2))] {
        for system in [true, false] {
            let (mut app, mut remote) = start_hosted_retry_test(&rt, system);
            let detail = format!(
                "The model provider returned HTTP {code}. Check the provider's service status."
            );
            let prefix = if system { "Stream error: " } else { "" };
            app.handle_server_event(
                crate::protocol::ServerEvent::Error {
                    id: app.current_message_id.unwrap(),
                    message: format!("{prefix}turn failed (502 Bad Gateway): turn execution or persistence failed: {detail}"),
                    retry_after_secs,
                },
                &mut remote,
            );
            if app.rate_limit_reset.is_some() {
                app.rate_limit_reset = Some(Instant::now());
            }
            assert!(
                !rt.block_on(remote::dispatch_due_remote_retry(&mut app, &mut remote)),
                "resubmitted after {code}"
            );
            assert!(!app.is_processing && app.current_message_id.is_none());
            assert!(app.rate_limit_pending_message.is_none() && app.rate_limit_reset.is_none());
            assert_eq!(app.queued_messages(), &["my follow-up"]);
            assert!(app.auto_poke_default_on && app.auto_poke_incomplete_todos);
            assert!(app.pending_automatic_failover_route.is_none());
            assert!(app.pending_provider_failover.is_none());
            assert!(app.pending_fallback_resend.is_none());
            assert_eq!(app.input, if system { "" } else { "original" });
            // Only the typed draft retains the existing opt-in switch offer.
            assert_eq!(app.pending_fallback_offer.is_some(), !system);
            assert!(
                app.display_messages()
                    .iter()
                    .any(|m| m.role == "error" && m.content.contains(&detail))
            );
            assert!(
                !app.display_messages()
                    .iter()
                    .any(|m| m.content.contains("Connection lost"))
            );
        }
    }
}
