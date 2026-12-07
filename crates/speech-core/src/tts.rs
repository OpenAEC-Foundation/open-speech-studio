use crate::{dictionary::Dictionary, process};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Command, time::Duration};

#[derive(Debug, Clone)]
pub struct PiperConfig {
    pub binary: PathBuf,
    pub model: PathBuf,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TtsOptions {
    pub speed: Option<f32>,
    pub expressiveness: Option<f32>,
    pub sentence_pause: Option<f32>,
}

pub fn synthesize(
    config: &PiperConfig,
    text: &str,
    dictionary: &Dictionary,
    options: &TtsOptions,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    if text.trim().is_empty() {
        return Err("Text is empty".into());
    }
    if text.chars().count() > 10_000 {
        return Err("Text exceeds the 10,000 character limit".into());
    }
    if !config.binary.is_file() {
        return Err("Piper binary is missing; configure a local Piper executable".into());
    }
    if !config.model.is_file() || !config.model.with_extension("onnx.json").is_file() {
        return Err("Piper voice or its .onnx.json metadata is missing".into());
    }
    let prepared = dictionary.prepare_speech(text, &config.language);
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let output_path = temp.path().join("speech.wav");
    let mut cmd = Command::new(&config.binary);
    cmd.arg("--model")
        .arg(&config.model)
        .arg("--output_file")
        .arg(&output_path);
    if let Some(dir) = config.binary.parent() {
        cmd.current_dir(dir);
    }
    for (flag, value, min, max) in [
        ("--length_scale", options.speed, 0.3, 3.0),
        ("--noise_scale", options.expressiveness, 0.0, 1.5),
        ("--sentence_silence", options.sentence_pause, 0.0, 2.0),
    ] {
        if let Some(value) = value {
            if !value.is_finite() {
                return Err("TTS options must be finite numbers".into());
            }
            cmd.arg(flag).arg(format!("{:.3}", value.clamp(min, max)));
        }
    }
    let output = process::run(cmd, Some(prepared.text.into_bytes()), timeout)?;
    if !output.status.success() {
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        if diagnostics.contains("Phonemes must be one codepoint") {
            return Err("This voice requires modern Piper (at least 1.5). Install piper-tts==1.8.0 and configure OPEN_SPEECH_PIPER_BIN (desktop) or --piper-bin (headless). See docs/headless.md.".into());
        }
        return Err(format!("Piper failed: {diagnostics}"));
    }
    let size = std::fs::metadata(&output_path)
        .map_err(|e| format!("Piper did not create audio: {e}"))?
        .len();
    if size > 32 * 1024 * 1024 {
        return Err("Generated audio exceeds 32 MiB".into());
    }
    let bytes = std::fs::read(output_path).map_err(|e| e.to_string())?;
    hound::WavReader::new(std::io::Cursor::new(&bytes))
        .map_err(|e| format!("Piper returned invalid WAV: {e}"))?;
    Ok(bytes)
}
