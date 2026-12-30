use std::path::PathBuf;

/// Get all directories where models could be stored.
fn get_model_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(directory) = std::env::var_os("OPENAEC_MODELS_DIR") {
        dirs.push(PathBuf::from(directory));
    }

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
