use open_speech_server::{http_router, App, HttpAccess};
use rmcp::{
    model::CallToolRequestParams,
    transport::{
        streamable_http_client::StreamableHttpClientTransportConfig, StreamableHttpClientTransport,
        TokioChildProcess,
    },
    ServiceExt,
};
use serde_json::json;
use speech_core::{
    dictionary::Dictionary,
    service::{SpeechConfig, SpeechService},
};

fn app(root: &std::path::Path) -> App {
    let mut dictionary = Dictionary::default();
    dictionary.add_aec_terms();
    App::new(
        SpeechService {
            config: SpeechConfig::default(),
            dictionary,
        },
        root.into(),
        1,
    )
    .unwrap()
}
fn call(name: &str, args: serde_json::Value) -> CallToolRequestParams {
    CallToolRequestParams::new(name.to_owned()).with_arguments(args.as_object().unwrap().clone())
}

#[tokio::test]
async fn official_client_discovers_and_calls_stdio_tools_and_gets_actionable_model_errors() {
    let root = tempfile::tempdir().unwrap();
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_open-speech-server"));
    command.arg("--data-dir").arg(root.path());
    let client = ().serve(TokioChildProcess::new(command).unwrap()).await.unwrap();
    let tools = client.list_all_tools().await.unwrap();
    assert_eq!(tools.len(), 6);
    for name in [
        "speech_transcribe",
        "speech_synthesize",
        "speech_status",
        "speech_terms",
        "speech_normalize",
        "speech_prepare_speech",
    ] {
        assert!(tools.iter().any(|tool| tool.name == name), "missing {name}");
    }
    let result = client
        .call_tool(call(
            "speech_normalize",
            json!({"text":"OpenAC met Revit en Alplan. it blijft it; i tee wordt IT."}),
        ))
        .await
        .unwrap();
    assert_eq!(
        result.structured_content.unwrap()["text"],
        "OpenAEC met Revit en Allplan. it blijft it; IT wordt IT."
    );
    let result = client
        .call_tool(call(
            "speech_prepare_speech",
            json!({"text":"OpenAEC IT", "language":"nl"}),
        ))
        .await
        .unwrap();
    let result = result.structured_content.unwrap();
    assert_eq!(result["written_text"], "OpenAEC IT");
    assert_eq!(result["spoken_text"], "open aa ee see ie tee");
    let result = client
        .call_tool(call("speech_transcribe", json!({"path":"recording.wav"})))
        .await
        .unwrap();
    assert_eq!(result.is_error, Some(true));
    assert!(serde_json::to_string(&result.content)
        .unwrap()
        .contains("--whisper-bin"));
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn http_and_streamable_mcp_enforce_tokens_host_origin_and_readiness() {
    let root = tempfile::tempdir().unwrap();
    let token = "integration-test-token-not-a-secret";
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let url = format!("http://{address}");
    let router = http_router(
        app(root.path()),
        HttpAccess {
            token: Some(token.into()),
            allowed_hosts: vec!["127.0.0.1".into()],
            allowed_origins: vec![],
        },
    );
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let http = reqwest::Client::new();
    assert_eq!(
        http.get(format!("{url}/health"))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(
        http.get(format!("{url}/ready"))
            .send()
            .await
            .unwrap()
            .status(),
        503
    );
    assert_eq!(
        http.get(format!("{url}/v1/terms"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    assert_eq!(
        http.get(format!("{url}/v1/terms"))
            .bearer_auth("wrong")
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    assert_eq!(
        http.get(format!("{url}/v1/terms"))
            .bearer_auth(token)
            .header("Origin", "https://untrusted.example")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        http.get(format!("{url}/v1/terms"))
            .bearer_auth(token)
            .header("Host", "untrusted.example")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    let normalized: serde_json::Value = http
        .post(format!("{url}/v1/normalize"))
        .bearer_auth(token)
        .json(&json!({"text":"Open A E C en Alplan"}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(normalized["text"], "OpenAEC en Allplan");
    assert_eq!(
        http.post(format!("{url}/v1/normalize"))
            .bearer_auth(token)
            .json(&json!({"text":"x".repeat(10_001)}))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("{url}/mcp")).auth_header(token),
    );
    let client = ().serve(transport).await.unwrap();
    assert_eq!(client.list_all_tools().await.unwrap().len(), 6);
    let result = client
        .call_tool(call("speech_normalize", json!({"text":"OpenAC"})))
        .await
        .unwrap();
    assert_eq!(result.structured_content.unwrap()["text"], "OpenAEC");
    client.cancel().await.unwrap();
    server.abort();
}

#[tokio::test]
async fn paths_cannot_escape_the_configured_audio_directory() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let binary = outside.path().join("whisper");
    let model = outside.path().join("model.bin");
    std::fs::write(&binary, b"not executed").unwrap();
    std::fs::write(&model, vec![0; 2048]).unwrap();
    let secret = outside.path().join("outside.wav");
    std::fs::write(&secret, b"private").unwrap();
    let service = SpeechService {
        config: SpeechConfig {
            whisper_binary: Some(binary),
            whisper_model: Some(model),
            ..Default::default()
        },
        dictionary: Dictionary::default(),
    };
    let app = App::new(service, root.path().into(), 1).unwrap();
    let request = |path: String| open_speech_server::TranscribeRequest {
        path: Some(path),
        audio_base64: None,
        format: None,
        language: None,
    };
    let error = app
        .transcribe(request(secret.to_string_lossy().into()))
        .await
        .unwrap_err();
    assert_eq!(error.status, 400);
    #[cfg(unix)]
    {
        let symlink = root.path().join("escape.wav");
        std::os::unix::fs::symlink(&secret, &symlink).unwrap();
        assert_eq!(
            app.transcribe(request("escape.wav".into()))
                .await
                .unwrap_err()
                .status,
            400
        );
    }
}

#[tokio::test]
#[ignore = "requires real local Whisper and Piper models; see docs/headless.md"]
async fn real_speech_to_text_and_audio_content_through_mcp() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let root = tempfile::tempdir().unwrap();
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_open-speech-server"));
    command.arg("--data-dir").arg(root.path());
    for (flag, variable) in [
        ("--whisper-bin", "SPEECH_TEST_WHISPER_BIN"),
        ("--model", "SPEECH_TEST_MODEL"),
        ("--piper-bin", "SPEECH_TEST_PIPER_BIN"),
        ("--voice-model", "SPEECH_TEST_VOICE"),
    ] {
        command
            .arg(flag)
            .arg(std::env::var(variable).expect(variable));
    }
    let client = ().serve(TokioChildProcess::new(command).unwrap()).await.unwrap();
    let sample = std::fs::read(std::env::var("SPEECH_TEST_WAV").expect("SPEECH_TEST_WAV")).unwrap();
    let result = client
        .call_tool(call(
            "speech_transcribe",
            json!({"audio_base64":STANDARD.encode(sample),"format":"wav","language":"en"}),
        ))
        .await
        .unwrap();
    assert_ne!(result.is_error, Some(true), "{result:?}");
    let transcript = result.structured_content.unwrap();
    assert!(transcript["text"]
        .as_str()
        .unwrap()
        .to_lowercase()
        .contains("ask not"));
    assert!(
        transcript["segments"]
            .as_array()
            .is_some_and(|s| !s.is_empty()),
        "{transcript}"
    );
    assert!(transcript["media_duration_ms"].as_u64().unwrap() > 10000);
    if let Ok(path) = std::env::var("SPEECH_TEST_TRANSCRIPT_JSON") {
        std::fs::write(path, serde_json::to_vec_pretty(&transcript).unwrap()).unwrap();
    }
    let result = client
        .call_tool(call(
            "speech_synthesize",
            json!({"text":"OpenAEC gebruikt Revit en Allplan. IT, IFC en BIM."}),
        ))
        .await
        .unwrap();
    assert_ne!(result.is_error, Some(true), "{result:?}");
    let audio = serde_json::to_value(&result.content).unwrap();
    assert_eq!(audio[0]["type"], "audio");
    assert_eq!(audio[0]["mimeType"], "audio/wav");
    let wav = STANDARD.decode(audio[0]["data"].as_str().unwrap()).unwrap();
    let reader = hound::WavReader::new(std::io::Cursor::new(&wav)).unwrap();
    assert!(reader.duration() > reader.spec().sample_rate);
    if let Ok(path) = std::env::var("SPEECH_TEST_OUTPUT_WAV") {
        std::fs::write(path, &wav).unwrap();
    }
    client.cancel().await.unwrap();
}
