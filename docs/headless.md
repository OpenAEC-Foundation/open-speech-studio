# Headless speech server (2026.50.0)

The `open-speech-server` binary shares conversion, terminology, Whisper and
Piper code with the desktop. It runs without Tauri, a display, microphone,
Node.js, login or account service. All inference is local to the server.
A remote client still sends its audio/text across the network to that server.
No models are downloaded automatically.

## Build and configure

From the repository root, with Rust 1.100 or newer:

```sh
cargo build --release --locked -p open-speech-server
cargo test --workspace --locked
```

This produces `target/release/open-speech-server` (`.exe` on Windows). Install
an executable of [whisper.cpp v1.8.3](https://github.com/ggml-org/whisper.cpp/tree/v1.8.3)
for the deployment's OS/CPU and a multilingual GGML model. CPU is the default;
`--use-gpu` requires a matching GPU-enabled Whisper build and drivers.
Provide the actual model, not a Git LFS pointer. An optional `--vad-model`
accepts a local Silero model.

For TTS install [Piper](https://github.com/OHF-Voice/piper1-gpl) in an isolated
Python environment (the Dutch Pim/Ronnie voices require at least Piper 1.5):

```sh
python3 -m venv .piper-env
.piper-env/bin/pip install piper-tts==1.8.0
# Windows: .piper-env\Scripts\pip.exe install piper-tts==1.8.0
```

Download a voice's `.onnx` **and** `.onnx.json` from the
[Piper voice repository](https://huggingface.co/rhasspy/piper-voices/tree/main).
For Dutch use `nl/nl_NL/pim/medium/nl_NL-pim-medium.onnx` and its matching JSON.
Piper is a separate GPL runtime; voice licenses vary, so keep each model's
model card with your deployment. No voice model is bundled in this server.
The desktop can use the same modern executable by setting
`OPEN_SPEECH_PIPER_BIN` to its absolute path before launching the app; download
the desired voice in Text to Speech. The legacy automatic Windows binary is
not a modern Piper installer.

Create an audio directory, then run MCP over stdio (the default):

```sh
mkdir -p /srv/speech/audio
./target/release/open-speech-server \
  --data-dir /srv/speech/audio \
  --whisper-bin /opt/whisper/whisper-cli \
  --model /srv/speech/models/ggml-small.bin \
  --piper-bin /opt/piper/bin/piper \
  --voice-model /srv/speech/voices/nl_NL-pim-medium.onnx \
  --voice-language nl
```

Diagnostics go to stderr, leaving stdout for MCP messages. `--help` lists all
flags and environment variables. Paths must exist at startup. STT and TTS can
be configured independently; terminology tools work without either model.
`--dictionary /path/dictionary.json` loads an explicit dictionary, including
`words`, `pronunciations`, and `aec_terms_enabled`. The server does not read
an unrelated desktop user's dictionary or mutate the supplied file.

Example MCP client configuration (replace every absolute path):

```json
{
  "mcpServers": {
    "speech": {
      "command": "/opt/speech/open-speech-server",
      "args": ["--data-dir", "/srv/speech/audio"],
      "env": {
        "OPEN_SPEECH_WHISPER_BIN": "/opt/whisper/whisper-cli",
        "OPEN_SPEECH_MODEL": "/srv/speech/models/ggml-small.bin",
        "OPEN_SPEECH_PIPER_BIN": "/opt/piper/bin/piper",
        "OPEN_SPEECH_VOICE_MODEL": "/srv/speech/voices/nl_NL-pim-medium.onnx"
      }
    }
  }
}
```

## HTTP and Streamable HTTP MCP

Add `--http 127.0.0.1:8098` to serve HTTP instead of stdio. MCP uses `/mcp`,
implemented with the official Rust MCP SDK; it is not the legacy SSE transport.
Remote/non-loopback binding requires `OPEN_SPEECH_TOKEN` of at least 24
characters. Store the secret in the process environment or your secret
manager, not in command-line history. Use `Authorization: Bearer …` on API
and MCP calls and a TLS reverse proxy for remote deployments. This release
uses a pre-shared bearer token, not OAuth discovery. A client must support
configuring that token.

Hosts are restricted to loopback/bind addresses by default. Supply
`--allowed-host speech.example.org` when a proxy preserves a public Host.
Browser Origin headers are rejected unless explicitly allowed with
`--allowed-origin https://your-client.example`. The API has no general browser
CORS integration, and does not replace the existing desktop account-discovered
cloud service or the older browser helper's `/api/*` contract.

| HTTP | MCP tool | Result |
| --- | --- | --- |
| `GET /health` | `speech_status` | Process/capability status; public HTTP health |
| `GET /ready` | — | 503 until at least one configured speech capability is present |
| `GET /v1/terms` | `speech_terms` | Effective AEC spellings and Dutch pronunciations |
| `POST /v1/normalize` | `speech_normalize` | Canonical text and changes |
| `POST /v1/prepare-speech` | `speech_prepare_speech` | Written text, spoken text and changes |
| `POST /v1/transcribe` | `speech_transcribe` | Text, original text, language, processing duration, repetition warning and term changes |
| `POST /v1/synthesize` | `speech_synthesize` | HTTP WAV bytes / MCP `audio` content (`audio/wav`, base64) |

`/ready` checks configuration/files, not a successful model warmup. A model
can still fail to load or an executable can fail at inference; that request
returns an actionable error. Both health routes remain public, but Host and
Origin validation also apply to them.

Examples (with token stored in `OPEN_SPEECH_TOKEN`):

```sh
curl -f http://127.0.0.1:8098/v1/normalize \
  -H "Authorization: Bearer $OPEN_SPEECH_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"text":"OpenAC met Revit en Alplan, i tee en IFC."}'

curl -f http://127.0.0.1:8098/v1/transcribe \
  -H "Authorization: Bearer $OPEN_SPEECH_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"path":"meeting.wav","language":"nl"}'

curl -f http://127.0.0.1:8098/v1/synthesize \
  -H "Authorization: Bearer $OPEN_SPEECH_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"text":"OpenAEC gebruikt Revit en Allplan. IT, IFC en BIM."}' \
  -o dutch-terms.wav
```

STT accepts exactly one of `path` or `audio_base64`. `path` resolves beneath
`--data-dir`; canonicalization rejects traversal and symlinks escaping that
root. Only expose a directory intended for speech inputs and do not let an
untrusted local process modify it during requests. Uploads require `format`
(`wav`, `mp3`, `flac`, `aac`, `mp4`, `m4a`, `mov`; codecs must be supported by
Symphonia). `language` defaults to `nl`; `auto` and Whisper language codes are
accepted. The returned language reflects the requested mode, not detected
language metadata.

TTS accepts `text` and optional numeric `speed` (Piper length scale),
`expressiveness`, and `sentence_pause`. It uses the configured voice/language;
it cannot load arbitrary voices supplied by clients. `speech_prepare_speech`
accepts `text` and optional `language` to preview pronunciation separately.

## Container on a separate machine

```sh
docker build -f deploy/headless.Dockerfile -t open-speech-headless:2026.50.0 .
# Set OPEN_SPEECH_TOKEN securely in the current environment first.
docker run --rm -p 127.0.0.1:8098:8098 \
  -e OPEN_SPEECH_TOKEN \
  -e OPEN_SPEECH_MODEL=/models/ggml-small.bin \
  -e OPEN_SPEECH_PIPER_BIN=/opt/piper/bin/piper \
  -e OPEN_SPEECH_VOICE_MODEL=/voices/nl_NL-pim-medium.onnx \
  -v /srv/speech/models:/models:ro \
  -v /srv/speech/voices:/voices:ro \
  -v /srv/speech/audio:/data:ro \
  open-speech-headless:2026.50.0
```

The image builds CPU-only Whisper and the Rust server, installs Piper 1.8.0,
and runs as UID 10001. Mounted files must be readable by that UID. Models are
not downloaded at startup. Temporary files use the container's temporary
filesystem. Pin the built image digest for reproducible deployment; base images
and Python transitive packages are not fully locked by this Dockerfile.
GPU containers and platform-specific installers are separate deployment work.

## Limits, privacy and verification

Default concurrency is one job; `--max-jobs` accepts 1–8. Additional work is
rejected as busy rather than accumulating audio in memory. Inputs are limited
to 32 MiB, HTTP bodies to 44 MiB (base64 overhead), text to 10,000 characters,
converted recordings to one hour, subprocess output to 8 MiB per stream, and
WAV responses to 32 MiB. A configurable 600-second default deadline bounds
conversion plus Whisper execution or Piper execution. Timed-out children are
killed and reaped. Temporary uploads, converted WAVs and synthesized WAVs are
removed when the job ends; killing the whole process can leave OS temp files.
See [data handling](privacy.md) for the desktop's separate storage behavior.

The test suite starts the real binary and uses the official MCP client to
initialize, list and call tools over both transports. It verifies auth,
Host/Origin checks, missing models, and path confinement. For real model tests:

```sh
SPEECH_TEST_WHISPER_BIN=/opt/whisper/whisper-cli \
SPEECH_TEST_MODEL=/models/ggml-small.bin \
SPEECH_TEST_PIPER_BIN=/opt/piper/bin/piper \
SPEECH_TEST_VOICE=/voices/nl_NL-pim-medium.onnx \
SPEECH_TEST_WAV=/path/to/whisper.cpp/samples/jfk.wav \
SPEECH_TEST_OUTPUT_WAV=/tmp/dutch-terms.wav \
  cargo test -p open-speech-server --test transports \
  real_speech_to_text_and_audio_content_through_mcp -- --ignored
```

This release does not provide diarization, live audio streaming, LLM rewriting, remote model downloads, or an account-service adapter.
Those parts of the broader headless issue remain follow-up work.

## Timed results and native SDK

STT now returns `segments` (`start_ms`, `end_ms`, `text`) and
`media_duration_ms`. Offsets come from Whisper's JSON output, not wall-clock or
inference time. Invalid timing produces `segments: null` and `timing_warning`;
plain text remains available. The file-transcription UI exports SRT/WebVTT only
when timing is available. See [the C SDK](native-sdk.md) for native integration.
