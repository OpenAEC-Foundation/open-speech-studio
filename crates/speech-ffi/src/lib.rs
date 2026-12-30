//! Synchronous, stateless JSON C ABI. Result buffers belong to this library.
#![deny(unsafe_op_in_unsafe_fn)]
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use speech_core::{
    dictionary::Dictionary,
    service::{SpeechConfig, SpeechService},
    tts::{PiperConfig, TtsOptions},
};
use std::{
    ffi::{c_char, CString},
    path::PathBuf,
    time::Duration,
};
const MAX_REQUEST: usize = 44 * 1024 * 1024;
static WORKER: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    whisper_bin: Option<PathBuf>,
    model: Option<PathBuf>,
    vad_model: Option<PathBuf>,
    piper_bin: Option<PathBuf>,
    voice_model: Option<PathBuf>,
    voice_language: Option<String>,
    use_gpu: bool,
    timeout_seconds: Option<u64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    method: String,
    text: Option<String>,
    path: Option<PathBuf>,
    language: Option<String>,
    config: Option<Config>,
    dictionary: Option<Dictionary>,
    options: Option<TtsOptions>,
}
fn file(path: Option<PathBuf>) -> Result<Option<PathBuf>, String> {
    path.map(|p| {
        p.canonicalize()
            .map_err(|e| format!("Configured file {}: {e}", p.display()))
    })
    .transpose()
}
fn process(bytes: &[u8]) -> Result<serde_json::Value, String> {
    let request: Request =
        serde_json::from_slice(bytes).map_err(|e| format!("Invalid request JSON: {e}"))?;
    let config = request.config.unwrap_or_default();
    let seconds = config.timeout_seconds.unwrap_or(600);
    if !(1..=3600).contains(&seconds) {
        return Err("timeout_seconds must be 1–3600".into());
    }
    let piper = match (file(config.piper_bin)?, file(config.voice_model)?) {
        (Some(binary), Some(model)) => Some(PiperConfig {
            binary,
            model,
            language: config.voice_language.unwrap_or_else(|| "nl".into()),
        }),
        (None, None) => None,
        _ => return Err("Both piper_bin and voice_model are required".into()),
    };
    let mut dictionary = request.dictionary.unwrap_or_default();
    dictionary.add_aec_terms();
    let service = SpeechService {
        config: SpeechConfig {
            whisper_binary: file(config.whisper_bin)?,
            whisper_model: file(config.model)?,
            vad_model: file(config.vad_model)?,
            piper,
            use_gpu: config.use_gpu,
            timeout: Duration::from_secs(seconds),
        },
        dictionary,
    };
    let text = || {
        request
            .text
            .as_deref()
            .filter(|s| !s.trim().is_empty() && s.chars().count() <= 10000)
            .ok_or_else(|| "Supply 1–10,000 characters in text".to_string())
    };
    let language = request.language.as_deref().unwrap_or("nl");
    match request.method.as_str() {
        "status" => serde_json::to_value(service.status()).map_err(|e| e.to_string()),
        "terms" => Ok(serde_json::json!({"enabled":service.dictionary.aec_terms_enabled,"terms":speech_core::terminology::default_terms(),"pronunciations":service.dictionary.pronunciations})),
        "normalize" => {
            let source = text()?;
            Ok(
                serde_json::json!({"text":service.dictionary.apply_corrections(source),"original_text":source}),
            )
        }
        "prepare_speech" => {
            let source = text()?;
            let result = service.dictionary.prepare_speech(source, language);
            Ok(
                serde_json::json!({"written_text":source,"spoken_text":result.text,"changes":result.changes}),
            )
        }
        "transcribe" => {
            let path = request.path.ok_or("Supply path to a local audio file")?;
            let _worker = WORKER.try_lock().map_err(|_| "Speech worker is busy")?;
            serde_json::to_value(service.transcribe(&path, language)?).map_err(|e| e.to_string())
        }
        "synthesize" => {
            let source = text()?;
            let _worker = WORKER.try_lock().map_err(|_| "Speech worker is busy")?;
            let audio = service.synthesize(source, &request.options.unwrap_or_default())?;
            Ok(serde_json::json!({"mime_type":"audio/wav","audio_base64":STANDARD.encode(audio)}))
        }
        _ => Err(
            "Unknown method; use status, terms, normalize, prepare_speech, transcribe or synthesize"
                .into(),
        ),
    }
}
#[no_mangle]
pub extern "C" fn speech_studio_abi_version() -> u32 {
    1
}
/// # Safety
/// `request` must point to `length` readable bytes for the duration of this call.
/// The result must be released exactly once with `speech_studio_free`.
#[no_mangle]
pub unsafe extern "C" fn speech_studio_call(request: *const u8, length: usize) -> *mut c_char {
    let result = std::panic::catch_unwind(|| {
        if request.is_null() || length == 0 || length > MAX_REQUEST {
            return Err("Invalid request buffer or request exceeds 44 MiB".into());
        }
        // SAFETY: the C caller supplies a readable buffer as documented above.
        process(unsafe { std::slice::from_raw_parts(request, length) })
    });
    let envelope = match result {
        Ok(Ok(value)) => serde_json::json!({"ok":true,"result":value}),
        Ok(Err(error)) => serde_json::json!({"ok":false,"error":error}),
        Err(_) => serde_json::json!({"ok":false,"error":"Speech library processing failed"}),
    };
    // JSON escapes embedded NULs, so this allocation always produces a C string.
    CString::new(envelope.to_string())
        .expect("serialized JSON contains no NUL")
        .into_raw()
}
/// # Safety
/// `result` must be null or an unfreed result of `speech_studio_call` from this
/// exact loaded library. Never free it with a caller's C runtime allocator.
#[no_mangle]
pub unsafe extern "C" fn speech_studio_free(result: *mut c_char) {
    if !result.is_null() {
        unsafe {
            drop(CString::from_raw(result));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn call(bytes: &[u8]) -> serde_json::Value {
        unsafe {
            let p = speech_studio_call(bytes.as_ptr(), bytes.len());
            let value = serde_json::from_slice(std::ffi::CStr::from_ptr(p).to_bytes()).unwrap();
            speech_studio_free(p);
            value
        }
    }
    #[test]
    fn stable_json_contract_preserves_dutch_names_and_reports_configuration_errors() {
        assert_eq!(speech_studio_abi_version(), 1);
        assert_eq!(
            call(br#"{"method":"normalize","text":"OpenAC met i tee; it blijft it."}"#)["result"]
                ["text"],
            "OpenAEC met IT; it blijft it."
        );
        assert_eq!(
            call(br#"{"method":"transcribe","path":"sample.wav"}"#)["ok"],
            false
        );
    }
    #[test]
    fn malformed_buffers_return_owned_errors_without_unwinding() {
        for bytes in [
            &b"not json"[..],
            &[255][..],
            &b"{\"method\":\"unknown\"}"[..],
        ] {
            assert_eq!(call(bytes)["ok"], false);
        }
        unsafe {
            for len in [0, MAX_REQUEST + 1] {
                let p = speech_studio_call(std::ptr::null(), len);
                assert!(!p.is_null());
                speech_studio_free(p);
            }
            speech_studio_free(std::ptr::null_mut());
        }
    }
}
