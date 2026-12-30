use anyhow::{Context, Result};
use clap::Parser;
use open_speech_server::{http_router, App, HttpAccess, SpeechMcp};
use rmcp::{transport::stdio, ServiceExt};
use speech_core::{
    dictionary::Dictionary,
    service::{SpeechConfig, SpeechService},
    tts::PiperConfig,
};
use std::{net::SocketAddr, path::PathBuf, time::Duration};

#[derive(Parser)]
#[command(
    version,
    about = "Local headless speech-to-text, text-to-speech, HTTP and MCP. Defaults to MCP over stdio."
)]
struct Args {
    #[arg(long, env = "OPEN_SPEECH_HTTP")]
    http: Option<SocketAddr>,
    #[arg(long, env = "OPEN_SPEECH_DATA_DIR", default_value = ".")]
    data_dir: PathBuf,
    #[arg(long, env = "OPEN_SPEECH_WHISPER_BIN")]
    whisper_bin: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_MODEL")]
    model: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_VAD_MODEL")]
    vad_model: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_PIPER_BIN", requires = "voice_model")]
    piper_bin: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_VOICE_MODEL", requires = "piper_bin")]
    voice_model: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_VOICE_LANGUAGE", default_value = "nl")]
    voice_language: String,
    #[arg(long, env = "OPEN_SPEECH_DICTIONARY")]
    dictionary: Option<PathBuf>,
    #[arg(long, env = "OPEN_SPEECH_USE_GPU", default_value_t = false)]
    use_gpu: bool,
    #[arg(long, env = "OPEN_SPEECH_TIMEOUT", default_value_t = 600, value_parser = clap::value_parser!(u64).range(1..=3600))]
    timeout_seconds: u64,
    #[arg(long, env = "OPEN_SPEECH_MAX_JOBS", default_value_t = 1)]
    max_jobs: usize,
    #[arg(long, env = "OPEN_SPEECH_TOKEN", hide_env_values = true)]
    token: Option<String>,
    #[arg(long)]
    allowed_host: Vec<String>,
    #[arg(long)]
    allowed_origin: Vec<String>,
}
fn local_file(path: Option<PathBuf>) -> Result<Option<PathBuf>> {
    path.map(|p| {
        p.canonicalize()
            .with_context(|| format!("Configured file does not exist: {}", p.display()))
    })
    .transpose()
}
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let args = Args::parse();
    if args.http.is_some_and(|address| !address.ip().is_loopback()) {
        anyhow::ensure!(args.token.as_ref().is_some_and(|t| t.len() >= 24), "A non-loopback HTTP listener requires OPEN_SPEECH_TOKEN with at least 24 characters. Use a TLS reverse proxy for remote access.");
    }
    if let Some(token) = &args.token {
        anyhow::ensure!(
            token.len() >= 24,
            "Bearer tokens must have at least 24 characters"
        );
    }
    let dictionary = if let Some(path) = args.dictionary {
        serde_json::from_slice::<Dictionary>(&std::fs::read(path)?)?
    } else {
        let mut dict = Dictionary::default();
        dict.add_aec_terms();
        dict
    };
    let piper = match (local_file(args.piper_bin)?, local_file(args.voice_model)?) {
        (Some(binary), Some(model)) => Some(PiperConfig {
            binary,
            model,
            language: args.voice_language,
        }),
        (None, None) => None,
        _ => anyhow::bail!("Both --piper-bin and --voice-model are required"),
    };
    let config = SpeechConfig {
        whisper_binary: local_file(args.whisper_bin)?,
        whisper_model: local_file(args.model)?,
        vad_model: local_file(args.vad_model)?,
        piper,
        use_gpu: args.use_gpu,
        timeout: Duration::from_secs(args.timeout_seconds),
    };
    let app = App::new(
        SpeechService { config, dictionary },
        args.data_dir,
        args.max_jobs,
    )?;
    if let Some(address) = args.http {
        let mut hosts = vec![
            "localhost".into(),
            "127.0.0.1".into(),
            "[::1]".into(),
            address.ip().to_string(),
        ];
        hosts.extend(args.allowed_host);
        let router = http_router(
            app,
            HttpAccess {
                token: args.token,
                allowed_hosts: hosts,
                allowed_origins: args.allowed_origin,
            },
        );
        let listener = tokio::net::TcpListener::bind(address).await?;
        eprintln!(
            "Open Speech Studio headless listening on {}",
            listener.local_addr()?
        );
        axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
    } else {
        SpeechMcp::new(app).serve(stdio()).await?.waiting().await?;
    }
    Ok(())
}
