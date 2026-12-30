use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Transcriber that calls the pre-compiled whisper.cpp binary as a subprocess.
/// No C++ toolchain needed - we ship the binary.
#[derive(Clone)]
pub struct Transcriber {
    pub whisper_bin: PathBuf,
    pub model_path: PathBuf,
    use_gpu: bool,
    dictionary: Option<crate::dictionary::Dictionary>,
    vad: Option<Option<PathBuf>>,
}

impl Transcriber {
    pub fn new(model_path: &str, use_gpu: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let model = PathBuf::from(model_path);
        if !model.exists() {
            return Err(format!("Model not found: {}", model_path).into());
        }

        // Reject files smaller than 1 KB (likely Git LFS pointer files, ~134 bytes)
        let file_size = model.metadata()?.len();
        if file_size < 1024 {
            return Err(format!(
                "Model file is too small ({} bytes). Please download the model first.",
                file_size
            )
            .into());
        }

        let whisper_bin = find_whisper_binary(use_gpu)?;
        log::info!("Using whisper binary: {}", whisper_bin.display());
        let use_gpu = use_gpu
            && whisper_bin
                .file_name()
                .is_none_or(|n| n != "whisper-cli-cpu.exe");

        Ok(Self {
            whisper_bin,
            model_path: model,
            use_gpu,
            dictionary: None,
            vad: None,
        })
    }

    /// Explicit configuration for an offline server; no model discovery or downloads.
    pub fn configured(
        binary: PathBuf,
        model: PathBuf,
        use_gpu: bool,
        vad: Option<PathBuf>,
        dictionary: crate::dictionary::Dictionary,
    ) -> Result<Self, String> {
        suppress_loader_dialogs();
        if !binary.is_file() {
            return Err("Configured Whisper executable is missing".into());
        }
        if !model.is_file() || model.metadata().map_err(|e| e.to_string())?.len() < 1024 {
            return Err(
                "Whisper model is missing or is a Git LFS pointer; install the real model file"
                    .into(),
            );
        }
        if let Some(path) = &vad {
            if !path.is_file() || path.metadata().map_err(|e| e.to_string())?.len() < 1024 {
                return Err("Configured VAD model is missing or invalid; omit --vad-model to run without VAD".into());
            }
        }
        Ok(Self {
            whisper_bin: binary,
            model_path: model,
            use_gpu,
            dictionary: Some(dictionary),
            vad: Some(vad),
        })
    }

    /// Apply common whisper.cpp arguments to a command.
    pub fn apply_common_args(&self, cmd: &mut Command, language: &str) {
        self.apply_args(cmd, language, false);
    }
    pub fn apply_timed_args(&self, cmd: &mut Command, language: &str) {
        self.apply_args(cmd, language, true);
    }
    fn apply_args(&self, cmd: &mut Command, language: &str, timed: bool) {
        cmd.arg("-m").arg(&self.model_path);
        if !timed {
            cmd.arg("--no-timestamps");
        }

        // CUDA build uses GPU by default; pass --no-gpu to force CPU
        if !self.use_gpu {
            cmd.arg("--no-gpu");
        }
        cmd.arg("-t").arg("4");
        cmd.arg("--print-progress");
        // Leave temperature fallback enabled and suppress non-speech tokens.
        cmd.arg("--suppress-nst");
        let vad = self
            .vad
            .clone()
            .unwrap_or_else(|| crate::settings::find_model_file("ggml-silero-v5.1.2.bin"));
        if let Some(vad) = vad {
            cmd.arg("--vad").arg("--vad-model").arg(vad);
        }
        let prompt = self
            .dictionary
            .clone()
            .or_else(|| crate::dictionary::load_dictionary().ok())
            .map(|dict| dict.recognition_prompt())
            .unwrap_or_default();
        apply_context_policy(cmd, &prompt);

        cmd.arg("-l").arg(if language.is_empty() {
            "auto"
        } else {
            language
        });

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
    }

    pub fn cuda_available(&self) -> bool {
        #[cfg(windows)]
        {
            cuda_driver_available()
                && self
                    .whisper_bin
                    .file_name()
                    .is_some_and(|n| n != "whisper-cli-cpu.exe")
        }
        #[cfg(not(windows))]
        {
            self.whisper_bin
                .parent()
                .is_some_and(|p| p.join("libggml-cuda.so").exists())
        }
    }

    /// Transcribe an audio/video file directly via whisper.cpp CLI.
    pub fn transcribe_file(
        &self,
        file_path: &str,
        language: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let path = std::path::Path::new(file_path);
        if !path.exists() {
            return Err(format!("File not found: {}", file_path).into());
        }

        let mut cmd = Command::new(&self.whisper_bin);
        cmd.arg("-f").arg(file_path);
        self.apply_common_args(&mut cmd, language);

        log::info!("Running whisper file transcription (gpu={})", self.use_gpu);

        let output = cmd.output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Whisper failed: {}", stderr).into());
        }

        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // stdout is the contract of the pinned Whisper CLI. Never read or
        // delete a neighbouring user-owned <input>.txt file.
        Ok(text)
    }

    /// Transcribe audio samples (f32 mono 16kHz) by writing to a temp WAV file
    /// and calling whisper.cpp CLI.
    pub fn transcribe(
        &self,
        audio_data: &[f32],
        language: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Write audio to temp WAV file (whisper.cpp expects WAV input)
        // The entire job directory is removed on success and all error paths.
        let temp_dir = tempfile::tempdir()?;
        let wav_path = temp_dir.path().join("recording.wav");
        write_wav(&wav_path, audio_data, 16000)?;

        let mut cmd = Command::new(&self.whisper_bin);
        cmd.arg("-f").arg(&wav_path);
        self.apply_common_args(&mut cmd, language);

        log::info!("Running whisper transcription (gpu={})", self.use_gpu);

        let output = cmd.output()?;

        // Clean up temp file
        let _ = std::fs::remove_file(&wav_path);

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Whisper failed: {}", stderr).into());
        }

        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();

        // Also check for .txt output file (some versions write to file)
        let txt_path = wav_path.with_extension("wav.txt");
        let result = if text.is_empty() && txt_path.exists() {
            let file_text = std::fs::read_to_string(&txt_path)?;
            let _ = std::fs::remove_file(&txt_path);
            file_text.trim().to_string()
        } else {
            text
        };

        Ok(result)
    }

    /// Transcribe audio samples (f32 mono 16kHz) with a progress callback.
    /// Reads stderr line-by-line and parses `progress = XX%` lines emitted by
    /// whisper.cpp when `--print-progress` is active (already added via
    /// `apply_common_args`).
    pub fn transcribe_with_progress<F>(
        &self,
        audio_data: &[f32],
        language: &str,
        on_progress: F,
    ) -> Result<String, Box<dyn std::error::Error>>
    where
        F: Fn(u8) + Send + 'static,
    {
        // Write audio to temp WAV file
        // The entire job directory is removed on success and all error paths.
        let temp_dir = tempfile::tempdir()?;
        let wav_path = temp_dir.path().join("recording.wav");
        write_wav(&wav_path, audio_data, 16000)?;

        let mut cmd = Command::new(&self.whisper_bin);
        cmd.arg("-f").arg(&wav_path);
        self.apply_common_args(&mut cmd, language);
        cmd.stderr(Stdio::piped());
        cmd.stdout(Stdio::piped());

        log::info!("Running whisper with progress (gpu={})", self.use_gpu);

        let mut child = cmd.spawn()?;

        // Drain stderr on a background thread, parsing progress lines.
        let stderr = child.stderr.take().expect("stderr was piped");
        let stderr_thread = std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                let line = match line {
                    Ok(l) => l,
                    Err(_) => break,
                };
                if line.contains("progress =") {
                    if let Some(pct_part) = line.split("progress =").nth(1) {
                        if let Some(pct_str) = pct_part.trim().strip_suffix('%') {
                            if let Ok(pct) = pct_str.trim().parse::<u8>() {
                                on_progress(pct);
                            }
                        }
                    }
                }
            }
        });

        // Read stdout for the transcription result.
        let stdout = child.stdout.take().expect("stdout was piped");
        let mut stdout_text = String::new();
        {
            let mut reader = BufReader::new(stdout);
            use std::io::Read;
            reader.read_to_string(&mut stdout_text)?;
        }

        let status = child.wait()?;
        let _ = stderr_thread.join();

        // Clean up temp file
        let _ = std::fs::remove_file(&wav_path);

        if !status.success() {
            return Err(format!("Whisper failed with status: {}", status).into());
        }

        let text = stdout_text.trim().to_string();

        // Also check for .txt output file (some versions write to file)
        let txt_path = wav_path.with_extension("wav.txt");
        let result = if text.is_empty() && txt_path.exists() {
            let file_text = std::fs::read_to_string(&txt_path)?;
            let _ = std::fs::remove_file(&txt_path);
            file_text.trim().to_string()
        } else {
            text
        };

        Ok(result)
    }
}

/// A zero history budget disables initial prompts in whisper.cpp as well.
/// Reserve a small bounded budget when hints exist and keep those hints across
/// windows; never permit the default unbounded accumulated transcription history.
fn apply_context_policy(cmd: &mut Command, prompt: &str) {
    if prompt.is_empty() {
        cmd.args(["--max-context", "0"]);
    } else {
        cmd.args([
            "--max-context",
            "64",
            "--carry-initial-prompt",
            "--prompt",
            prompt,
        ]);
    }
}

/// Write f32 samples to a 16-bit PCM WAV file (what whisper.cpp expects).
fn write_wav(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(path, spec)?;
    for &sample in samples {
        let s = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
        writer.write_sample(s)?;
    }
    writer.finalize()?;
    Ok(())
}

/// Find the whisper.cpp binary in known locations.
fn find_whisper_binary(use_gpu: bool) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let bin_name = if cfg!(windows) {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    };

    let alt_name = if cfg!(windows) { "main.exe" } else { "main" };

    let mut search_dirs: Vec<PathBuf> = Vec::new();

    // Next to the executable (installed app)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            search_dirs.push(dir.to_path_buf());
            search_dirs.push(dir.join("bin"));
            // Tauri bundles resources into _up_/ directory
            search_dirs.push(dir.join("_up_/bin"));
        }
    }

    // Project root bin/ directory (development)
    if let Ok(cwd) = std::env::current_dir() {
        search_dirs.push(cwd.join("bin"));
        search_dirs.push(cwd.join("../bin"));
    }

    // Config directory
    if let Some(config) = dirs::config_dir() {
        search_dirs.push(config.join("open-speech-studio").join("bin"));
    }

    // System PATH
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(if cfg!(windows) { ';' } else { ':' }) {
            search_dirs.push(PathBuf::from(dir));
        }
    }

    #[cfg(windows)]
    {
        return select_windows_backend(&search_dirs, use_gpu);
    }
    #[cfg(not(windows))]
    {
        let _ = use_gpu;
        for dir in &search_dirs {
            for name in [bin_name, alt_name] {
                let path = dir.join(name);
                if path.is_file() {
                    return Ok(path);
                }
            }
        }
    }

    Err(format!(
        "Whisper binary '{}' not found. Place it in the bin/ directory.",
        bin_name
    )
    .into())
}

#[cfg(windows)]
fn select_windows_backend(
    search_dirs: &[PathBuf],
    use_gpu: bool,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    suppress_loader_dialogs();
    let cpu = || {
        search_dirs
            .iter()
            .map(|d| d.join("whisper-cli-cpu.exe"))
            .find(|p| p.is_file())
    };
    if !use_gpu || !cuda_driver_available() {
        return cpu().ok_or_else(|| "CPU transcription backend missing. Reinstall the latest Open Speech Studio release.".into());
    }
    // A legacy CUDA build can still fail to load (e.g. a driver update or
    // a missing runtime DLL). Probe it before choosing it, then use CPU.
    for dir in search_dirs {
        let path = dir.join("whisper-cli.exe");
        if path.is_file() {
            use std::os::windows::process::CommandExt;
            if Command::new(&path)
                .arg("--help")
                .creation_flags(0x08000000)
                .output()
                .is_ok_and(|o| o.status.success())
            {
                return Ok(path);
            }
        }
    }
    cpu().ok_or_else(|| {
        "GPU backend could not start and CPU backend is missing. Reinstall Open Speech Studio."
            .into()
    })
}

/// Children inherit this mode; CREATE_NO_WINDOW alone does not suppress loader
/// error dialogs. Call once at startup, before any worker can spawn a child.
pub fn suppress_loader_dialogs() {
    #[cfg(windows)]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| unsafe {
            #[link(name = "kernel32")]
            extern "system" {
                fn SetErrorMode(mode: u32) -> u32;
            }
            let old = SetErrorMode(0x0001 | 0x0002 | 0x8000);
            SetErrorMode(old | 0x0001 | 0x0002 | 0x8000);
        });
    }
}

#[cfg(windows)]
fn cuda_driver_available() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(
            name: *const u16,
            file: *mut std::ffi::c_void,
            flags: u32,
        ) -> *mut std::ffi::c_void;
        fn FreeLibrary(module: *mut std::ffi::c_void) -> i32;
    }
    let name: Vec<u16> = "nvcuda.dll\0".encode_utf16().collect();
    unsafe {
        // Search only System32: an application-supplied DLL is not a driver.
        let module = LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), 0x00000800);
        if module.is_null() {
            return false;
        }
        FreeLibrary(module);
        true
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn cpu_mode_selects_the_independent_executable() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("whisper-cli-cpu.exe"), b"fixture").unwrap();
        assert_eq!(
            select_windows_backend(&[temp.path().into()], false)
                .unwrap()
                .file_name()
                .unwrap(),
            "whisper-cli-cpu.exe"
        );
    }

    #[test]
    fn default_gpu_preference_falls_back_without_a_driver() {
        if !cuda_driver_available() {
            let temp = tempfile::tempdir().unwrap();
            std::fs::write(temp.path().join("whisper-cli-cpu.exe"), b"fixture").unwrap();
            assert_eq!(
                select_windows_backend(&[temp.path().into()], true)
                    .unwrap()
                    .file_name()
                    .unwrap(),
                "whisper-cli-cpu.exe"
            );
        }
    }
}

#[cfg(test)]
mod context_tests {
    use super::*;

    #[test]
    fn vocabulary_hints_have_a_nonzero_but_bounded_context_budget() {
        let mut cmd = Command::new("whisper-cli");
        apply_context_policy(&mut cmd, "BIM, IFC, fundering");
        let args: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        assert!(args.windows(2).any(|w| w == ["--max-context", "64"]));
        assert!(args.contains(&"--carry-initial-prompt"));
        assert!(args
            .windows(2)
            .any(|w| w == ["--prompt", "BIM, IFC, fundering"]));
    }

    #[test]
    fn empty_dictionary_disables_previous_text_without_an_empty_prompt() {
        let mut cmd = Command::new("whisper-cli");
        apply_context_policy(&mut cmd, "");
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["--max-context", "0"]);
    }
}
