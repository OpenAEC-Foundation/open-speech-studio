use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_deserializing)]
    pub managed_mode: bool,
    pub language: String,
    #[serde(default = "default_ui_language")]
    pub ui_language: String,
    pub model_name: String,
    pub model_path: String,
    pub use_gpu: bool,
    pub hotkey: String,
    #[serde(default = "default_hotkey_mode")]
    pub hotkey_mode: String,
    pub auto_paste: bool,
    /// Press Enter automatically after pasting a dictation result.
    #[serde(default)]
    pub auto_enter: bool,
    pub audio_device: String,
    /// Output device captured via loopback for online meetings.
    #[serde(default = "default_device")]
    pub system_audio_device: String,
    pub theme: String,
    #[serde(default = "default_false")]
    pub file_auto_save: bool,
    #[serde(default)]
    pub file_save_directory: String,
    #[serde(default = "default_true")]
    pub file_confirm_actions: bool,
    #[serde(default = "default_true")]
    pub audio_feedback: bool,

    // Transcription
    #[serde(default = "default_incremental_interval_secs")]
    #[serde(alias = "incremental_interval")]
    pub incremental_interval_secs: f32,
    #[serde(default = "default_max_workers")]
    #[serde(alias = "max_parallel_workers")]
    pub max_workers: usize,
    #[serde(default)]
    #[serde(alias = "auto_correction_llm")]
    pub auto_correct: bool,
    #[serde(default)]
    pub auto_correct_model: String,

    // Meeting
    #[serde(default = "default_meeting_save_dir")]
    #[serde(alias = "meeting_save_directory")]
    pub meeting_save_dir: String,
    #[serde(default)]
    pub speaker_diarization: bool,
    #[serde(default = "default_true")]
    pub floating_indicator: bool,

    // Sounds
    #[serde(default = "default_sound_pack")]
    pub sound_pack: String,
    #[serde(default = "default_sound_volume")]
    pub sound_volume: f32,

    // Remote transcription server. URL + bearer token are resolved at call
    // time from the OIDC session (see crate::app_config); only the on/off
    // toggle is a user choice.
    #[serde(default)]
    pub remote_server_enabled: bool,
    #[serde(default)]
    pub check_updates_enabled: bool,

    // Local text-to-speech (Piper)
    #[serde(default)]
    pub tts_enabled: bool,
    #[serde(default)]
    pub tts_server_url: String,
    #[serde(default = "default_tts_voice")]
    pub tts_voice: String,
    /// Opt-in: allow the app to download/install Python dependencies
    /// (CUDA PyTorch, serving engine) on the user's machine via pip.
    #[serde(default)]
    pub tts_allow_install: bool,
}

pub fn managed_mode() -> bool { std::env::var("OPENAEC_BEHEERD").as_deref() == Ok("1") }

impl Settings {
    pub fn apply_runtime_overrides(&mut self) {
        self.apply_managed_options(managed_mode(), std::env::var("OPENAEC_TAAL").or_else(|_| std::env::var("OPENAEC_LANG")).ok().as_deref(), std::env::var("OPENAEC_THEME").ok().as_deref());
    }
    fn apply_managed_options(&mut self, enabled: bool, language: Option<&str>, theme: Option<&str>) {
        self.managed_mode = enabled;
        if !enabled { return; }
        self.remote_server_enabled = false;
        self.check_updates_enabled = false;
        self.tts_allow_install = false;
        if let Some(language) = language.filter(|v| matches!(*v, "nl"|"en"|"de"|"fr"|"es"|"tr"|"pt"|"it"|"pl"|"cs"|"da"|"sv"|"no"|"fi"|"el"|"hu"|"ro"|"uk"|"ru"|"zh"|"ja"|"ko"|"bg"|"hr"|"sk")) { self.ui_language = language.into(); self.language = language.into(); }
        if let Some(theme) = theme.filter(|v| matches!(*v, "light"|"dark")) { self.theme = theme.into(); }
    }
    /// These modules currently have no connected processing pipeline.
    pub fn disable_unavailable_features(&mut self) {
        self.auto_correct = false;
        self.speaker_diarization = false;
    }
}

impl Default for Settings {
    fn default() -> Self {
        // Auto-detect bundled model
        let (model_name, model_path) = find_bundled_model();

        let mut settings = Self {
            managed_mode: false,
            language: "auto".to_string(),
            ui_language: "en".to_string(),
            model_name,
            model_path,
            use_gpu: true,
            hotkey: if cfg!(windows) { "Ctrl+Super" } else { "Ctrl+Shift+Space" }.to_string(),
            hotkey_mode: "hold".to_string(),
            auto_paste: true,
            auto_enter: false,
            audio_device: "default".to_string(),
            system_audio_device: default_device(),
            theme: "light".to_string(),
            file_auto_save: false,
            file_save_directory: String::new(),
            file_confirm_actions: true,
            audio_feedback: true,
            incremental_interval_secs: 2.0,
            max_workers: 2,
            auto_correct: false,
            auto_correct_model: String::new(),
            meeting_save_dir: dirs::document_dir()
                .unwrap_or_default()
                .join("OSS Meetings")
                .to_string_lossy()
                .to_string(),
            speaker_diarization: false,
            floating_indicator: true,
            sound_pack: "retro".to_string(),
            sound_volume: 0.7,
            remote_server_enabled: false,
            check_updates_enabled: false,
            tts_enabled: false,
            tts_server_url: String::new(),
            tts_voice: "nl_NL-pim-medium".to_string(),
            tts_allow_install: false,
        };
        settings.apply_runtime_overrides();
        settings
    }
}

fn default_tts_voice() -> String {
    "nl_NL-pim-medium".to_string()
}

fn default_device() -> String {
    "default".to_string()
}

fn default_ui_language() -> String {
    "en".to_string()
}

fn default_hotkey_mode() -> String {
    "hold".to_string()
}

fn default_false() -> bool {
    false
}

fn default_true() -> bool {
    true
}

fn default_incremental_interval_secs() -> f32 {
    2.0
}

fn default_max_workers() -> usize {
    2
}

fn default_meeting_save_dir() -> String {
    dirs::document_dir()
        .unwrap_or_default()
        .join("OSS Meetings")
        .to_string_lossy()
        .to_string()
}

fn default_sound_pack() -> String {
    "retro".to_string()
}

fn default_sound_volume() -> f32 {
    0.7
}

/// Find the best available model, checking config dir (user downloads) first, then bundled dirs.
fn find_bundled_model() -> (String, String) {
    // Prefer small, fallback to base, then tiny
    let preferences = [
        "small",
        "base",
        "tiny",
        "large-v3-turbo-q5_0",
        "large-v3-turbo-q8_0",
        "medium",
        "large-v3-turbo",
        "large-v3",
    ];

    for model_name in preferences {
        let filename = format!("ggml-{}.bin", model_name);
        if let Some(path) = find_model_file(&filename) {
            return (
                model_name.to_string(),
                path.to_string_lossy().to_string(),
            );
        }
    }

    ("base".to_string(), String::new())
}

/// Get all directories where models could be stored.
fn get_model_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(directory) = std::env::var_os("OPENAEC_MODELS_DIR") { dirs.push(PathBuf::from(directory)); }

    // 1. Next to the executable (installed app)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            dirs.push(exe_dir.join("models"));
            // Tauri bundles resources into _up_/ directory
            dirs.push(exe_dir.join("_up_/models"));
            // On some platforms, resources are in a sibling directory
            dirs.push(exe_dir.join("../models"));
            dirs.push(exe_dir.join("../Resources/models"));
            // Linux packages (deb/rpm/AppImage): /usr/bin + /usr/lib/<name>/
            for name in ["Open Speech Studio", "open-speech-studio"] {
                dirs.push(exe_dir.join("../lib").join(name).join("models"));
            }
        }
    }

    // 2. Project root models/ directory (development)
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("models"));
        dirs.push(cwd.join("../models")); // When running from src-tauri/
    }

    // 3. User config directory
    if let Some(config) = dirs::config_dir() {
        dirs.push(config.join("open-speech-studio").join("models"));
    }

    dirs
}

pub fn get_config_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = dirs::config_dir()
        .ok_or("Cannot find config directory")?
        .join("open-speech-studio");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Returns the stable directory for downloading/storing models.
/// Always uses the user config directory so Tauri rebuilds don't overwrite downloaded models.
pub fn get_models_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = get_config_dir()?.join("models");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Search ALL known directories for a specific model file, returning the first real one found.
pub fn find_model_file(filename: &str) -> Option<PathBuf> {
    // Check config dir first (user downloads), then bundled/dev dirs
    let mut dirs = Vec::new();

    if let Some(config) = dirs::config_dir() {
        dirs.push(config.join("open-speech-studio").join("models"));
    }

    dirs.extend(get_model_search_dirs());

    for dir in &dirs {
        let path = dir.join(filename);
        if path.exists() && path.metadata().map(|m| m.len() > 1024).unwrap_or(false) {
            return Some(path);
        }
    }
    None
}

pub fn load_settings() -> Result<Settings, Box<dyn std::error::Error>> {
    let path = get_config_dir()?.join("settings.json");
    if !path.exists() {
        // First launch - create defaults with bundled model auto-detection
        let defaults = Settings::default();
        save_settings(&defaults)?;
        return Ok(defaults);
    }
    let content = std::fs::read_to_string(path)?;
    let mut settings: Settings = serde_json::from_str(&content)?;

    // If saved model_path doesn't exist or is a Git LFS pointer (<1 KB), try to find a bundled model
    let model_ok = if settings.model_path.is_empty() {
        false
    } else {
        let p = PathBuf::from(&settings.model_path);
        p.exists() && p.metadata().map(|m| m.len() > 1024).unwrap_or(false)
    };
    if !model_ok {
        let (name, path) = find_bundled_model();
        if !path.is_empty() {
            settings.model_name = name;
            settings.model_path = path;
        } else {
            // No valid model found — clear the stale path so frontend doesn't try to load it
            settings.model_path = String::new();
        }
    }

    if !cfg!(windows) && settings.hotkey == "Ctrl+Super" { settings.hotkey = "Ctrl+Shift+Space".into(); }
    if settings.tts_voice.is_empty() || settings.tts_voice == "chloe" { settings.tts_voice = default_tts_voice(); }
    settings.disable_unavailable_features();
    settings.apply_runtime_overrides();
    Ok(settings)
}

pub fn save_settings(settings: &Settings) -> Result<(), Box<dyn std::error::Error>> {
    let path = get_config_dir()?.join("settings.json");
    let content = serde_json::to_string_pretty(settings)?;
    std::fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod compatibility_tests {
    use super::*;

    #[test]
    fn legacy_frontend_keys_migrate_to_the_actual_backend_contract() {
        let mut data = serde_json::to_value(Settings::default()).unwrap();
        let object = data.as_object_mut().unwrap();
        for (old, new, value) in [
            ("incremental_interval", "incremental_interval_secs", serde_json::json!(4.0)),
            ("max_parallel_workers", "max_workers", serde_json::json!(3)),
            ("meeting_save_directory", "meeting_save_dir", serde_json::json!("custom-meetings")),
            ("auto_correction_llm", "auto_correct", serde_json::json!(true)),
        ] { object.remove(new); object.insert(old.into(), value); }
        object.insert("speaker_diarization".into(), serde_json::json!(true));
        let mut settings: Settings = serde_json::from_value(data).unwrap();
        assert_eq!(settings.incremental_interval_secs, 4.0);
        assert_eq!(settings.max_workers, 3);
        assert_eq!(settings.meeting_save_dir, "custom-meetings");
        assert!(settings.auto_correct);
        settings.disable_unavailable_features();
        assert!(!settings.auto_correct && !settings.speaker_diarization);
        let saved = serde_json::to_value(settings).unwrap();
        assert!(saved.get("incremental_interval_secs").is_some());
        assert!(saved.get("incremental_interval").is_none());
    }
    #[test]
    fn managed_options_disable_account_uploads_updates_and_installation() {
        let mut settings = Settings::default();
        settings.remote_server_enabled=true; settings.check_updates_enabled=true; settings.tts_allow_install=true;
        settings.apply_managed_options(true,Some("nl"),Some("light"));
        assert!(settings.managed_mode);
        assert!(!settings.remote_server_enabled && !settings.check_updates_enabled && !settings.tts_allow_install);
        assert_eq!(settings.ui_language,"nl"); assert_eq!(settings.theme,"light");
    }

}
