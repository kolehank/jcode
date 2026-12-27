use super::*;

#[derive(Clone)]
enum MockCallScript {
    StreamErrorAfterPartial { partial: String, error: String },
}

struct ScriptedNetworkProvider {
    scripts: Arc<std::sync::Mutex<std::collections::VecDeque<MockCallScript>>>,
    calls: Arc<std::sync::Mutex<usize>>,
}

impl ScriptedNetworkProvider {
    fn new(scripts: Vec<MockCallScript>) -> Self {
        Self {
            scripts: Arc::new(std::sync::Mutex::new(scripts.into())),
            calls: Arc::new(std::sync::Mutex::new(0)),
        }
    }
}

#[async_trait]
impl Provider for ScriptedNetworkProvider {
    async fn complete(
        &self,
        _messages: &[Message],
        _tools: &[ToolDefinition],
        _system: &str,
        _resume_session_id: Option<&str>,
    ) -> Result<EventStream> {
        *self.calls.lock().unwrap() += 1;
        let script = self.scripts.lock().unwrap().pop_front().unwrap();
        match script {
            MockCallScript::StreamErrorAfterPartial { partial, error } => {
                let events: Vec<Result<StreamEvent>> = vec![
                    Ok(StreamEvent::TextDelta(partial)),
                    Err(anyhow::anyhow!(error)),
                ];
                Ok(Box::pin(futures::stream::iter(events)))
            }
        }
    }

    fn name(&self) -> &'static str {
        "mock-network"
    }

    fn fork(&self) -> Arc<dyn Provider> {
        Arc::new(Self {
            scripts: self.scripts.clone(),
            calls: self.calls.clone(),
        })
    }
}

async fn run_script(agent: &mut Agent, streaming: bool) -> Result<()> {
    if streaming {
        let (tx, _rx) = tokio_mpsc::unbounded_channel();
        agent.run_turn_streaming_mpsc(tx).await
    } else {
        agent.run_turn(false).await.map(|_| ())
    }
}

#[tokio::test]
async fn neither_agent_loop_retries_an_overload_after_visible_output() -> Result<()> {
    let _sandbox = crate::auth::test_sandbox::AuthTestSandbox::new()?;
    let message =
        "Stream error: service_unavailable_error (server_is_overloaded): upstream connection reset";
    for streaming in [false, true] {
        let provider =
            ScriptedNetworkProvider::new(vec![MockCallScript::StreamErrorAfterPartial {
                partial: "visible draft".into(),
                error: message.into(),
            }]);
        let calls = provider.calls.clone();
        let mut agent = Agent::new(Arc::new(provider), Registry::empty());
        let error = run_script(&mut agent, streaming).await.unwrap_err();
        assert!(format!("{error:#}").contains(message));
        assert_eq!(*calls.lock().unwrap(), 1);
    }
    Ok(())
}
