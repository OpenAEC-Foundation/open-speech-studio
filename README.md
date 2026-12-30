# Open Speech Studio

**Open source speech recognition for everyone** — a local AI alternative to Wispr Flow.

Part of the [OpenAEC Foundation](https://github.com/OpenAEC-Foundation).

## Features

- **Local processing by default** — Whisper and Piper run on your own computer. Remote transcription and browser-provider recognition are optional. See [data handling](docs/privacy.md).
- **GPU & CPU** — Works on both GPU (CUDA/Vulkan) and CPU. Choose the model that fits your hardware.
- **Multilingual** — Supports 99+ languages with automatic language detection.
- **Dictionary** — Add your own words, names and jargon for better recognition.
- **Universal speech** — Works in any application via a global hotkey.
- **Online meetings** — Records your microphone and your PC audio together, so everyone in a Teams, Zoom or Meet call ends up in the transcript (Windows).
- **Open source** — Apache 2.0 license. Free to use, modify and distribute.

## Installation

Download the latest installer from the [Releases](https://github.com/OpenAEC-Foundation/open-speech-studio/releases) page.

## Usage

1. Start **Open Speech Studio**
2. Go to **Models** and download a speech model
3. Press **Ctrl+Shift+Space** to start speaking
4. Speak your text
5. Press again to stop — text is automatically inserted

### Recording a meeting

Open **Record & Transcribe** and pick the meeting type before you start:

- **In-person** — microphone only.
- **Online** — microphone plus PC audio, so the remote participants are transcribed too. Windows only; elsewhere the recording falls back to the microphone.

Pick which output is captured under **Settings → Audio → System audio device**; by
default it follows the Windows default output. The PC level meter next to the
microphone meter shows whether that audio is actually arriving.

### Dictionary

Go to the **Dictionary** tab to:
- Add your own words (names, abbreviations, technical terms)
- Set up replacements (e.g. "OpenAEC" -> "OpenAEC Foundation")

### Models

Via the **Models** tab you can download models for speech recognition:

| Model | Size | Speed | Accuracy | Recommended for |
|-------|------|-------|----------|-----------------|
| tiny | 75 MB | Very fast | Basic | CPU, quick notes |
| **base** | **142 MB** | **Fast** | **Good** | **CPU, daily use** |
| small | 466 MB | Medium | Very good | GPU or fast CPU |
| medium | 1.5 GB | Slow | Excellent | GPU |
| large-v3 | 3.1 GB | Very slow | Best | Powerful GPU |
| large-v3-turbo | 1.6 GB | Medium | Near best | GPU |

## Tech Stack

| Component | Technology |
|-----------|-----------|
| Framework | [Tauri 2](https://tauri.app) (Rust) |
| Frontend | [SolidJS](https://solidjs.com) + Vite |
| AI Model | [whisper.cpp](https://github.com/ggml-org/whisper.cpp) via its CLI |
| Audio | cpal (Cross-Platform Audio Library) |
| UI Style | Office-style ribbon (OpenAEC Foundation) |

## Development

### Prerequisites

- [Node.js](https://nodejs.org/) (LTS)
- [Rust](https://rustup.rs/)
- Platform-specific dependencies: see [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

### Getting started

```bash
git clone https://github.com/OpenAEC-Foundation/open-speech-studio.git
cd open-speech-studio
npm install
cargo tauri dev
```

### Production build

```bash
cargo tauri build

# With GPU support
# GPU support depends on the configured whisper.cpp build
```

## Architecture

```
open-speech-studio/
├── src/                    # SolidJS frontend
│   ├── components/         # UI components (Ribbon, Settings, etc.)
│   ├── lib/                # API bindings
│   └── styles/             # CSS
├── crates/
│   ├── speech-core/        # Shared local speech and terminology
│   └── speech-server/      # Headless MCP and HTTP server
├── resources/              # Shared AEC hints and pronunciation table
├── src-tauri/              # Rust desktop backend
│   └── src/
│       ├── lib.rs          # Tauri commands & app state
│       ├── transcriber.rs  # Whisper speech recognition
│       ├── audio.rs        # Microphone recording
│       ├── settings.rs     # Configuration & model auto-detection
│       └── dictionary.rs   # Dictionary
├── models/                 # Whisper models (downloaded via app)
└── index.html              # Entry point
```

## License

Apache License 2.0 — see [LICENSE](LICENSE)

## Contributing

Contributions are welcome! Open an issue or pull request on GitHub.

### Transcription reliability and file formats

Windows releases include an independent CPU-only `whisper-cli-cpu.exe`, built
from whisper.cpp v1.8.3. If GPU mode is disabled, the NVIDIA driver cannot be
loaded, or the CUDA executable fails its startup probe, the app selects this
CPU backend. The existing CUDA backend remains available for NVIDIA systems.
For Windows development, run `pwsh -File scripts/build-whisper-cpu.ps1` once
before starting Tauri (requires CMake and the Visual Studio C++ toolchain).

Local transcription limits previous-text context and suppresses non-speech
tokens. A bundled Silero VAD model skips silence; missing VAD files do not block
transcription. Potential phrase loops are collapsed with a visible review
warning and access to the original text. This cannot recover speech omitted by
the model: check flagged output against the recording.

MP4/M4A/MOV files with a supported AAC audio track are decoded locally. Video-only
files and unsupported audio codecs produce an error; accepting a container does
not imply support for every codec inside it.

New dictionaries include Dutch and English AEC terms. Existing users can choose
**Dictionary → Add Dutch and English AEC terms** without overwriting their own
words or replacements. The words are passed as bounded recognition hints to the
local model; they do not translate the recording or train the model. Removing a
term persists until the user explicitly adds the defaults again.

### Headless, HTTP and MCP

The prepared version adds a standalone Rust server, built without Tauri, a display,
Node.js, a microphone, or account login. It provides actual local Whisper
speech-to-text and Piper text-to-speech over MCP (stdio or Streamable HTTP)
and a versioned HTTP API. See [installation and API examples](docs/headless.md).

### Dutch AEC terminology

The shared [terminology table](resources/aec-terminology.json) normalizes
recognition variants such as `OpenAC` → `OpenAEC` and `Alplan` → `Allplan`.
Dutch TTS receives `open aa ee see` for OpenAEC and `ie tee` for IT; written
text remains unchanged. Revit, Allplan, BIM and IFC have Dutch pronunciation
rules too. Dictionary → AEC terminology lets you disable these rules or save
custom pronunciations. These are deterministic corrections and recognition
hints, not a guarantee of perfect recognition for every recording.

For current Dutch Pim/Ronnie voices use Piper ≥1.5; the headless image installs
Piper 1.8.0. Desktop users can configure a modern executable with
`OPEN_SPEECH_PIPER_BIN` (see the headless guide). The legacy Windows automatic
Piper installer predates these voices.

### Release version

Use `node scripts/version.mjs --next` before committing a release. It chooses
`YYYY.ISO-week.sequence` in UTC, updates the application and internal crates,
lockfiles and Windows MSI mapping (`year - 2000.week.sequence`). Then tag that
commit with the displayed `vYYYY.W.N`. CI validates versions and release tags.
MSI uses the mapped version only; the app, NSIS, other packages and GitHub tag
keep the full year. A Windows installer build is still required to validate
packaging/signing before publication.

### Subtitle export and meeting capture

Local file transcription can export TXT, SRT or WebVTT using validated Whisper
media offsets. Missing timing keeps TXT available and disables subtitle export.
Automatic meeting segments snapshot buffers while capture continues; processing
is serialized, memory is bounded, and Stop finishes accepted segments and the
last tail. Errors and processing backpressure remain visible.

### Native library

The [C SDK](docs/native-sdk.md) exposes the shared core as a DLL/shared library
with a stateless JSON ABI. Models and runtimes are installed separately.

### Docker desktop (SuperCloud)

The [streamed desktop image](packaging/docker/README.md) is separate from the
headless CPU image. It installs the release's amd64 DEB and matching MCP binary,
then streams the GUI through noVNC. The image is not yet published; after a
maintainer publishes a signed release, the intended launch command is:

```sh
docker run --rm -p 127.0.0.1:3000:3000 -v /srv/speech/files:/openaec \
  -v speech-config:/config ghcr.io/openaec-foundation/open-speech-studio:latest
```

The publication workflow runs after a release is published, tests the stream,
records idle memory and signs/attests the image with an SBOM. The workflow is
prepared here; this does not assert an image has already been published.
`OPENAEC_BEHEERD=1` disables own login/downloads/update checks. Configure
`OPENAEC_TAAL` (or `OPENAEC_LANG`), `OPENAEC_THEME`, `OPENAEC_MODELS_DIR` and
optional `OPENAEC_OPEN` below `/openaec`. Models in the DEB are used by default.
MCP listens on loopback port 8098 inside the image. For internal-network access,
set `OPENAEC_MCP_BIND=0.0.0.0:8098` and a strong `OPEN_SPEECH_TOKEN`; put it behind
the platform's authenticated proxy. TTS additionally requires a mounted local
Piper runtime and voice configuration. noVNC does not forward the browser's
microphone; use file transcription/MCP uploads or a configured audio source.
Linux ARM64 installers are built separately; the desktop image targets amd64.

### Version status and local statistics

About → Version and updates checks the official GitHub release. Automatic
checks are opt-in. The screen identifies development builds ahead of the latest
published version. About also shows local daily usage totals; settings offer
light and dark appearance. See [data handling](docs/privacy.md).
