// Issue #533: direct OpenAI-compatible chat streams request the terminal
// usage chunk only for curated profiles; generic/custom endpoints omit
// `stream_options` by default (several gateways 4xx on the unknown field).
// `JCODE_OPENAI_INCLUDE_USAGE` pins the behavior, and extra_body can override
// or remove the generated option.

fn captured_chat_request(
    provider: OpenRouterProvider,
    request_rx: mpsc::Receiver<String>,
) -> String {
    let messages = vec![Message {
        role: Role::User,
        content: vec![ContentBlock::Text {
            text: "hello".to_string(),
            cache_control: None,
        }]
        .into(),
        timestamp: None,
        tool_duration_ms: None,
    }];
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async {
        let mut stream = provider
            .complete(&messages, &[], "", None)
            .await
            .expect("fake chat request should start");
        while let Some(event) = stream.next().await {
            event.expect("stream event should parse");
        }
    });

    request_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("capture fake provider request")
}

#[test]
fn custom_compatible_chat_request_omits_stream_options_by_default() {
    let _lock = ENV_LOCK.lock();
    let _include_usage_env = EnvVarGuard::remove("JCODE_OPENAI_INCLUDE_USAGE");
    let (api_base, request_rx) = spawn_single_response_chat_server();
    let provider = OpenRouterProvider {
        api_base,
        supports_provider_features: false,
        supports_model_catalog: false,
        send_openrouter_headers: false,
        conversation_id: new_conversation_id(),
        profile_id: None,
        ..make_custom_compatible_provider()
    };

    let request = captured_chat_request(provider, request_rx);
    assert!(
        !request.contains(r#""stream_options""#),
        "custom OpenAI-compatible endpoints must not receive the unknown stream_options field by default: {request}"
    );
}

#[test]
fn custom_compatible_chat_request_sends_stream_options_when_env_pins_true() {
    let _lock = ENV_LOCK.lock();
    let _include_usage_env = EnvVarGuard::set("JCODE_OPENAI_INCLUDE_USAGE", "true");
    let (api_base, request_rx) = spawn_single_response_chat_server();
    let provider = OpenRouterProvider {
        api_base,
        supports_provider_features: false,
        supports_model_catalog: false,
        send_openrouter_headers: false,
        conversation_id: new_conversation_id(),
        profile_id: None,
        ..make_custom_compatible_provider()
    };

    let request = captured_chat_request(provider, request_rx);
    assert!(
        request.contains(r#""stream_options":{"include_usage":true}"#),
        "JCODE_OPENAI_INCLUDE_USAGE=true must opt custom endpoints into the terminal usage chunk: {request}"
    );
}

#[test]
fn curated_profile_chat_request_keeps_usage_chunk_by_default() {
    let _lock = ENV_LOCK.lock();
    let _include_usage_env = EnvVarGuard::remove("JCODE_OPENAI_INCLUDE_USAGE");
    let (api_base, request_rx) = spawn_single_response_chat_server();
    let provider = OpenRouterProvider {
        api_base,
        supports_provider_features: false,
        supports_model_catalog: false,
        send_openrouter_headers: false,
        conversation_id: new_conversation_id(),
        profile_id: Some("deepseek".to_string()),
        ..make_custom_compatible_provider()
    };

    let request = captured_chat_request(provider, request_rx);
    assert!(
        request.contains(r#""stream_options":{"include_usage":true}"#),
        "curated compatible profiles must keep requesting the terminal usage chunk: {request}"
    );
}

#[test]
fn custom_compatible_chat_request_allows_stream_options_override() {
    let _lock = ENV_LOCK.lock();
    let _include_usage_env = EnvVarGuard::remove("JCODE_OPENAI_INCLUDE_USAGE");
    let (api_base, request_rx) = spawn_single_response_chat_server();
    let provider = OpenRouterProvider {
        api_base,
        supports_provider_features: false,
        supports_model_catalog: false,
        send_openrouter_headers: false,
        conversation_id: new_conversation_id(),
        extra_body: Some(serde_json::Map::from_iter([(
            "stream_options".to_string(),
            serde_json::json!({"include_usage": false}),
        )])),
        ..make_custom_compatible_provider()
    };

    let request = captured_chat_request(provider, request_rx);
    assert!(
        request.contains(r#""stream_options":{"include_usage":false}"#),
        "extra_body must override the generated stream options: {request}"
    );
}

#[test]
fn extra_body_null_removes_generated_stream_options() {
    let _lock = ENV_LOCK.lock();
    let _include_usage_env = EnvVarGuard::set("JCODE_OPENAI_INCLUDE_USAGE", "true");
    let (api_base, request_rx) = spawn_single_response_chat_server();
    let provider = OpenRouterProvider {
        api_base,
        supports_provider_features: false,
        supports_model_catalog: false,
        send_openrouter_headers: false,
        conversation_id: new_conversation_id(),
        extra_body: Some(serde_json::Map::from_iter([(
            "stream_options".to_string(),
            serde_json::Value::Null,
        )])),
        ..make_custom_compatible_provider()
    };

    let request = captured_chat_request(provider, request_rx);
    assert!(
        !request.contains(r#""stream_options""#),
        "extra_body with a null stream_options must remove the generated field even when the env pins include_usage on: {request}"
    );
}