use crate::{
    convert,
    dictionary::Dictionary,
    process,
    terminology::Change,
    transcriber::Transcriber,
    transcript,
    tts::{self, PiperConfig, TtsOptions},
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
pub struct SpeechConfig {
    pub whisper_binary: Option<PathBuf>,
    pub whisper_model: Option<PathBuf>,
    pub vad_model: Option<PathBuf>,
    pub piper: Option<PiperConfig>,
    pub use_gpu: bool,
    pub timeout: Duration,
}
impl Default for SpeechConfig {
    fn default() -> Self {
        Self {
            whisper_binary: None,
            whisper_model: None,
            vad_model: None,
            piper: None,
            use_gpu: false,
            timeout: Duration::from_secs(600),
        }
    }
}

#[derive(Clone)]
pub struct SpeechService {
    pub config: SpeechConfig,
    pub dictionary: Dictionary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Transcription {
    pub segments: Option<Vec<crate::subtitles::TimedSegment>>,
    pub media_duration_ms: Option<u64>,
    pub timing_warning: Option<String>,
    pub text: String,
    pub original_text: String,
    pub language: String,
    pub duration_ms: u64,
    pub repetition_warning: bool,
    pub terminology_changes: Vec<Change>,
}
#[derive(Debug, Serialize)]
pub struct Status {
    pub local_only: bool,
    pub speech_to_text: bool,
    pub text_to_speech: bool,
    pub version: &'static str,
}

impl SpeechService {
    pub fn status(&self) -> Status {
        let real_model = |path: &Option<PathBuf>| {
            path.as_ref()
                .is_some_and(|p| p.is_file() && p.metadata().is_ok_and(|m| m.len() > 1024))
        };
        Status {
            local_only: true,
            speech_to_text: self
                .config
                .whisper_binary
                .as_ref()
                .is_some_and(|p| p.is_file())
                && real_model(&self.config.whisper_model),
            text_to_speech: self.config.piper.as_ref().is_some_and(|p| {
                p.binary.is_file()
                    && p.model.is_file()
                    && p.model.with_extension("onnx.json").is_file()
            }),
            version: env!("CARGO_PKG_VERSION"),
        }
    }
    pub fn transcribe(&self, path: &Path, language: &str) -> Result<Transcription, String> {
        if language != "auto"
            && !(language.len() >= 2
                && language.len() <= 3
                && language.bytes().all(|c| c.is_ascii_lowercase()))
        {
            return Err("Use a Whisper language code such as nl, en, or auto".into());
        }
        let input = path
            .metadata()
            .map_err(|e| format!("Cannot read audio: {e}"))?;
        if !input.is_file() || input.len() > 32 * 1024 * 1024 {
            return Err("Audio must be a regular file of at most 32 MiB".into());
        }
        let binary = self
            .config
            .whisper_binary
            .as_ref()
            .ok_or("Configure --whisper-bin for local speech-to-text")?;
        let model = self
            .config
            .whisper_model
            .as_ref()
            .ok_or("Configure --model with a local Whisper model")?;
        let transcriber = Transcriber::configured(
            binary.clone(),
            model.clone(),
            self.config.use_gpu,
            self.config.vad_model.clone(),
            self.dictionary.clone(),
        )?;
        let start = Instant::now();
        let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
        let wav = temp.path().join("input.wav");
        convert::to_wav_with_deadline(
            path.to_str().ok_or("Audio path must be Unicode")?,
            wav.to_str().unwrap(),
            self.config.timeout,
        )?;
        let mut command = Command::new(binary);
        command.arg("-f").arg(&wav);
        let media_duration_ms = crate::subtitles::wav_duration_ms(&wav)?;
        let output_base = temp.path().join("transcript");
        command
            .args(["--output-json", "--output-file"])
            .arg(&output_base);
        transcriber.apply_timed_args(&mut command, language);
        let output = process::run(
            command,
            None,
            self.config
                .timeout
                .checked_sub(start.elapsed())
                .ok_or("Audio conversion timed out")?,
        )?;
        if !output.status.success() {
            return Err(format!(
                "Whisper failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let raw = String::from_utf8(output.stdout)
            .map_err(|e| format!("Invalid transcript encoding: {e}"))?
            .trim()
            .to_owned();
        let timing = std::fs::read(output_base.with_extension("json"))
            .map_err(|e| format!("Media timestamps unavailable: {e}"))
            .and_then(|bytes| {
                crate::subtitles::parse_whisper(&bytes, media_duration_ms, &self.dictionary)
            });
        let (segments, timing_warning) = match timing {
            Ok(segments) => (Some(segments), None),
            Err(error) => (None, Some(error)),
        };
        let raw = crate::subtitles::plain_stdout(&raw);
        let (cleaned, repetition_warning) = transcript::remove_repetition_loops(&raw);
        let normalized = if self.dictionary.aec_terms_enabled {
            crate::terminology::normalize(&cleaned)
        } else {
            crate::terminology::PreparedText {
                text: cleaned,
                changes: vec![],
            }
        };
        Ok(Transcription {
            segments,
            media_duration_ms: Some(media_duration_ms),
            timing_warning,
            text: self.dictionary.apply_corrections(&normalized.text),
            original_text: raw,
            language: language.into(),
            duration_ms: start.elapsed().as_millis() as u64,
            repetition_warning,
            terminology_changes: normalized.changes,
        })
    }
    pub fn synthesize(&self, text: &str, options: &TtsOptions) -> Result<Vec<u8>, String> {
        tts::synthesize(
            self.config
                .piper
                .as_ref()
                .ok_or("Configure --piper-bin and --voice-model for local text-to-speech")?,
            text,
            &self.dictionary,
            options,
            self.config.timeout,
        )
    }
}
