//! Bounded subprocess execution. Both pipes are drained while the child runs;
//! timeout/overflow paths kill and reap it before temporary files are removed.
use std::{
    io::{Read, Write},
    process::{Command, Output, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

const MAX_PIPE_BYTES: usize = 8 * 1024 * 1024;

pub fn run(
    mut command: Command,
    input: Option<Vec<u8>>,
    timeout: Duration,
) -> Result<Output, String> {
    crate::transcriber::suppress_loader_dialogs();
    command.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("Cannot start speech runtime: {e}"))?;
    let overflow = Arc::new(AtomicBool::new(false));
    let drain = |mut pipe: Box<dyn Read + Send>, flag: Arc<AtomicBool>| {
        std::thread::spawn(move || {
            let mut output = Vec::new();
            let mut buffer = [0; 8192];
            loop {
                match pipe.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) => {
                        if output.len() + n <= MAX_PIPE_BYTES {
                            output.extend_from_slice(&buffer[..n]);
                        } else {
                            flag.store(true, Ordering::Relaxed);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e.to_string()),
                }
            }
            Ok(output)
        })
    };
    let stdout = drain(Box::new(child.stdout.take().unwrap()), overflow.clone());
    let stderr = drain(Box::new(child.stderr.take().unwrap()), overflow.clone());
    let writer = input.map(|bytes| {
        let mut stdin = child.stdin.take().unwrap();
        std::thread::spawn(move || stdin.write_all(&bytes).map_err(|e| e.to_string()))
    });
    let start = Instant::now();
    let status = loop {
        if start.elapsed() >= timeout || overflow.load(Ordering::Relaxed) {
            let reason = if overflow.load(Ordering::Relaxed) {
                "Speech runtime output exceeded its limit"
            } else {
                "Speech runtime timed out"
            };
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout.join();
            let _ = stderr.join();
            if let Some(writer) = writer {
                let _ = writer.join();
            }
            return Err(reason.into());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout.join();
                let _ = stderr.join();
                if let Some(writer) = writer {
                    let _ = writer.join();
                }
                return Err(e.to_string());
            }
        }
    };
    let out = stdout.join().map_err(|_| "Output reader panicked")??;
    let err = stderr.join().map_err(|_| "Diagnostic reader panicked")??;
    if let Some(writer) = writer {
        writer.join().map_err(|_| "Input writer panicked")??;
    }
    if overflow.load(Ordering::Relaxed) {
        return Err("Speech runtime output exceeded its limit".into());
    }
    Ok(Output {
        status,
        stdout: out,
        stderr: err,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subprocess_fixture() {
        if let Ok(mode) = std::env::var("OSS_PROCESS_FIXTURE") {
            if mode == "large" {
                print!("{}", "x".repeat(200_000));
                eprintln!("done");
            }
            if mode == "slow" {
                std::thread::sleep(Duration::from_secs(30));
            }
        }
    }
    fn fixture(mode: &str) -> Command {
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "process::tests::subprocess_fixture",
            "--nocapture",
        ])
        .env("OSS_PROCESS_FIXTURE", mode);
        cmd
    }
    #[test]
    fn drains_large_stdout_without_deadlocking_and_enforces_deadlines() {
        let output = run(fixture("large"), None, Duration::from_secs(5)).unwrap();
        assert!(output.status.success());
        assert!(output.stdout.len() > 200_000);
        assert!(String::from_utf8_lossy(&output.stderr).contains("done"));
        let start = Instant::now();
        assert!(run(fixture("slow"), None, Duration::from_millis(80))
            .unwrap_err()
            .contains("timed out"));
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
