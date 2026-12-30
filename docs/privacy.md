# Data handling in Open Speech Studio 2026.50.0

This describes the implementation and its technical limits. It is not a
privacy policy for a particular organization or a certification of compliance.
A deploying organization still determines its purposes, retention policy,
access controls and agreements for any external services it chooses.

## Local desktop transcription and speech

With **Use remote server** off (the default), speech recognition uses a local
whisper.cpp executable and local model. Piper TTS also runs locally. No account
is required for these local processing paths.

Microphone/Windows loopback samples are buffered in memory. Whisper requires
WAV input: dictation and meeting chunks are written into an OS temporary
directory named with the `tempfile` crate's random prefix, with a
`recording.wav` file. Job directories are removed when processing ends,
including ordinary subprocess failures. File transcription also converts input
to a temporary 16 kHz WAV before recognition. Timed file/headless transcription also writes private temporary Whisper JSON
containing recognized text and media offsets; it is removed with the job directory.
Piper writes a temporary
`speech.wav` that is read into the app's audio player and removed afterward.
There is currently **no memory-only switch** for local Whisper/Piper processing.
A crash, forced kill or machine failure may leave temporary files; deleting a
file is not secure erasure. OS swap, filesystem snapshots and backups may also
retain data outside the application's control.

Imported source recordings are read, not deleted. Explicit transcript exports
and enabled file-transcription autosave write to the directory chosen by the
user. There is no automatic expiration policy for those exports. The
`MeetingWriter` module exists but is not connected to the active recording
pipeline; the meeting directory preference is not evidence that every meeting
is automatically saved there. Keep/export the result explicitly when needed.

Settings, dictionary spellings/pronunciations, downloaded models and voices
persist in the application configuration directory:

- Windows: typically `%APPDATA%\open-speech-studio`.
- Linux: `${XDG_CONFIG_HOME:-~/.config}/open-speech-studio`.
- macOS: `~/Library/Application Support/open-speech-studio`.

The shared account library stores tokens in the OS credential store and keeps
account/service configuration separately. Sign out to clear the session.
Browser UI preferences, dictionaries, voice tuning and processing-time
estimates use localStorage; estimates do not contain transcript text. Clear
site/app data to remove those browser records.

## Network connections

Local inference itself does not upload audio. The application still has
optional network features; “local” does not mean all builds can never make
network connections:

| Feature | Destination / data |
| --- | --- |
| Model/voice download initiated by the user | Hugging Face model files; ordinary request metadata such as IP address |
| Legacy Windows Piper installer | GitHub release download |
| Account sign-in/session refresh | `account.impertio.app` by default, configurable through `OPENAEC_ACCOUNTS_CONFIG`; authentication/profile data |
| Account service discovery | Authenticated `/v1/app-config` call on the account service; returns the configured remote transcription endpoint |
| **Use remote server** enabled | Audio chunks/imported audio, filename, language and bearer token sent to the discovered endpoint. That service's retention/privacy policy applies. |
| Browser recognition explicitly enabled | The browser's speech engine may send audio to its own provider. Provider behavior is outside this app. |
| External links opened by the user | The chosen website in the user's browser |

An optional release check contacts `api.github.com` for public release metadata.
Manual checks are explicit; startup checks default off and cache for 24 hours.
No audio or transcript is included. Managed deployments disable these checks.

Daily usage totals (`oss_usage_stats_v1`) store dates, word counts, audio and
processing durations and recording counts in localStorage. They contain no
transcript text. Data outside the last 30 calendar days is pruned on read/update;
closing the application does not run a background deletion service. The UI can
clear these totals. These statistics are not uploaded.

Continuous meeting segments stay in RAM while earlier segments are processed.
The retained mixed timeline is bounded to 35 minutes. Overflow or stream failure
ends capture with a visible status; it does not silently grow the buffer or
start persistent audio recording.

The automatic Web Speech fallback is disabled by default in 2026.50.0. If the
older browser helper is unavailable, the UI now explains that enabling browser
recognition can send audio externally. This does not affect the desktop's
local Whisper path. Google Fonts requests were removed; the UI uses its local
font stack.

The checked application source has no telemetry or crash-reporting client. Dependencies, the OS, browsers, and explicitly
opened external services are separate from that statement. An existing signed-in
session may trigger account refresh; sign out and block outbound network at
the deployment boundary if strict offline operation is required.

Diagnostics can contain model paths and failure details on stderr. The
hard-coded developer debug-file logger was removed, along with transcript
snippets in debug messages (which also risked invalid UTF-8 slicing). Do not
assume arbitrary subprocess errors or remote service error bodies are free of
sensitive data when collecting support logs.

## Headless server

The standalone server has no login, telemetry, automatic model downloads or
outbound inference requests. It uses only explicitly configured local
executables, models and dictionaries. Its caller receives the transcript and
original recognition text or WAV output; callers must apply their own retention
policy. Uploaded inputs and converted/generated audio use temporary job
directories and are removed on normal completion/failure. A client disconnect
does not delete input while the already-started job is still using it.

Remote access necessarily transmits audio/text to the deployment machine. Use
a TLS proxy, bearer authentication and a restricted input directory. HTTP
`/health` and `/ready` disclose capability availability without authentication.
See [headless deployment](headless.md) for request limits, configuration and
what readiness checks actually verify.

## Source references

- Capture/device selection: `src-tauri/src/audio.rs`, commands in `src-tauri/src/lib.rs`.
- Temporary recognition files: `crates/speech-core/src/transcriber.rs` and `convert.rs`.
- Temporary synthesis files: `crates/speech-core/src/tts.rs`.
- Remote upload/discovery: `src-tauri/src/lib.rs` and `app_config.rs`.
- Browser fallback/settings: `src/lib/api.ts`.
- Export/autosave: `src/components/FileTranscriber.tsx`.
- Headless uploads, access checks and concurrency: `crates/speech-server/src/lib.rs`.
