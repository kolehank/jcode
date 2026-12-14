#[tokio::test]
async fn truncated_sse_preserves_transport_cause() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let _env_lock = jcode_base::storage::lock_test_env();
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let _base = EnvVarGuard::set("JCODE_OPENAI_API_BASE", &format!("http://{addr}/v1"));
    let server = tokio::spawn(async move {
        let (mut tcp, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        loop {
            let mut buf = [0; 4096];
            let n = tcp.read(&mut buf).await.unwrap();
            assert_ne!(n, 0);
            request.extend_from_slice(&buf[..n]);
            if let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&request[..end]);
                let length: usize = headers
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length: ")?
                            .parse()
                            .ok()
                    })
                    .unwrap();
                if request.len() >= end + 4 + length {
                    break;
                }
            }
        }
        let body = ": ping\n\n";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len() + 100
        );
        tcp.write_all(response.as_bytes()).await.unwrap();
        tcp.shutdown().await.unwrap();
    });
    let creds = Arc::new(RwLock::new(CodexCredentials {
        access_token: "fixture-token".into(),
        refresh_token: String::new(),
        id_token: None,
        account_id: None,
        expires_at: None,
    }));
    let (tx, mut rx) = mpsc::channel(64);
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        openai_stream_runtime::stream_response(
            Client::new(),
            creds,
            None,
            &serde_json::json!({"model":"fixture-model", "stream":true, "input":[]}),
            "fixture".into(),
            tx,
        ),
    )
    .await
    .expect("truncated SSE must finish without waiting for another timeout");
    server.await.unwrap();
    let error = match result {
        Err(OpenAIStreamFailure::Other(error)) => error,
        other => panic!("expected typed transport failure, got {other:?}"),
    };
    assert!(
        error.chain().any(|source| source.is::<reqwest::Error>()),
        "{error:#}"
    );
    assert!(
        !format!("{error:#}").contains("Stream error: Stream error"),
        "{error:#}"
    );
    while let Ok(item) = rx.try_recv() {
        assert!(!matches!(item, Ok(StreamEvent::MessageEnd { .. })));
    }
}
