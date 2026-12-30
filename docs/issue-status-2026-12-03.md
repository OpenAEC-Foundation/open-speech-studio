# Issue review — 3 December 2026

Target version: **2026.49.0**. Implementation is on PR #45, not yet merged or
published. “Implemented” below describes this branch, not deployed software.
The broader backlog is not all closed by adding MCP.

| Issues | Status and evidence |
| --- | --- |
| #1 | Implemented Dutch/English AEC hints plus shared spelling/pronunciation rules and editable Dutch spoken forms. Shared-core and browser tests cover names, literal custom replacements, Unicode boundaries and ordinary English “it”. |
| #16 | Implemented MP4/M4A/MOV AAC conversion, audio-track selection after video, missing-audio errors and streaming resampling. Fixture and duration/atomic-output tests pass. |
| #24, #35 | Implemented independent Windows CPU fallback and loader-dialog suppression. Existing Windows CI checks covered the earlier fix; the extracted shared implementation is tested again in the new matrix. |
| #29 | Implemented bounded prompt/history policy, silence/non-speech handling and repeated-phrase review warnings with original output. These reduce failure modes; they do not prove all long recordings are accurate. |
| #46 | Implemented missing-model button opening Models. |
| #47 | Implemented explicit temporary device selection passed to capture; missing devices fail clearly, dropdown locked during testing, capture stopped on leaving. Hardware switching still needs a two-device desktop check. |
| #48 | Implemented the issue's availability alternative: LLM correction is disabled with an explanation, stale enable flags are cleared, actual settings keys and legacy aliases agree. No LLM rewriting is claimed. |
| #43 | Implemented explicit unavailable speaker controls and explanation. No initialized matcher/diarization pipeline or two-speaker quality result is claimed. |
| #49 | Technical network/storage documentation added (`privacy.md`); temporary microphone/conversion directories clean on ordinary error paths, debug transcript snippets/hard-coded log file removed. No memory-only switch or compliance certification. |
| #34 | Version fields and internal crates aligned to year.week.sequence; script updates/checks fields and release tag, MSI has its own format-compatible mapping. MSI packaging is validated in Windows CI; publishing the version tag still requires upstream merge/release rights. |
| #32 | Delivered shared Rust core, standalone MCP/HTTP binary, CPU container recipe, transport tests and release packaging. Native DLL ABI, AWS deployment and signed platform parity remain open. |
| #31 | Local defaults, explicit browser opt-in, no cloud auto-enable merely on sign-in, vocabulary and repetition safeguards improved. Spoken-command confirmation, noise benchmarks, update notifications and installed-platform verification remain open. |
| #11, #12 | Current main already contains platform-specific sidecars/resource search and Linux GPU-library checks. This branch preserves those; installed Mint hotkeys and CUDA still need target hardware verification. |
| #23 | Current release workflow already uses verbose Linux bundling and collects RPMs. Historical failed release recovery and actual AppImage release validation remain maintainer work. |
| #39 | Current main already has source artwork, generated icons and branding documentation. No replacement artwork added; installed/package identity must still be checked against the issue's approved hash. |
| #17 | Dutch, English and automatic recognition are already selectable; language is passed explicitly (`auto` included). No new language model training is needed for that selection. |
| #33, #7 | Exact Windows caret restoration, UI Automation ranges and safe insertion while focus changes remain open. This branch does not claim that a top-level HWND captures an insertion point. |
| #44 | SRT/VTT needs real timed segments, not fabricated timestamps from plain text. Not implemented by this plain-text STT API. |
| #36 | Organization signing credentials and published artifact verification remain required. No signatures, trust bypasses or unsigned release substitutes were introduced. |
| #37 | Requests a streamed graphical Linux desktop image from a release package with platform signatures. The new headless CPU image is a different deployment and does not close this issue. |
| #42 | ARM64 Linux desktop packaging/managed mode not delivered. Generic Rust headless code is not evidence of an ARM64 AppImage. |
| #38 | SuperCloud Docs host contract, guest tools and host-provided transcription adapter remain open. Generic MCP does not implement that host contract. |
| #27, #28 | Fully in-browser inference and the prescribed hardware/model benchmark remain open. The server is not an in-browser Whisper runtime. |
| #21 | No update notifier added. Automatic checks would add outbound requests and need a deliberate product setting; manual Releases link remains available. |
| #15 | Usage statistics, words-per-minute history and additional style controls remain open. |
| #4 | Voice adaptation/training for large Whisper models remains open; terminology hints and TTS voices are separate capabilities. |
| #2 | Existing remote transcription preserved; ERPNext/house-style report generation remains open. |

## Validation on this workstation

Linux shared-core/server tests, desktop library tests, frontend build/type check,
version consistency, browser normalization tests, real Whisper+Piper over MCP,
and a Dutch TTS→STT roundtrip were run. The browser terminology UI was inspected
in English and Dutch. The real roundtrip produced:

> OpenAEC gebruikt Revit en Allplan, IT, IFC en BIM.

Cross-platform CI and the container smoke job are defined separately. Windows
hardware, macOS installs, organizational signing and deployment accounts are
not simulated by local Linux tests. The active GitHub account can update its
fork/PR, but has read-only access to the upstream repository; required review
also prevents merging. No tag or published release has been created upstream.
