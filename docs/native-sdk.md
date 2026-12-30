# Native C SDK — ABI 1

`speech-ffi` builds `speech_studio.dll` (Windows), `libspeech_studio.so`
(Linux), and `libspeech_studio.dylib` (macOS), without Tauri, a display or
microphone. It uses the same local engine as the MCP server.

```sh
cargo build --release --locked -p speech-ffi
cc crates/speech-ffi/examples/smoke.c -Icrates/speech-ffi/include \
  -Ltarget/release -lspeech_studio -Wl,-rpath,"$PWD/target/release" -o /tmp/speech-smoke
/tmp/speech-smoke
```

Include `crates/speech-ffi/include/speech_studio.h`. ABI version is independent
of the product's year/week version and currently returns `1`.

- `speech_studio_call(bytes, length)` synchronously processes UTF-8 JSON. The
  input need not be NUL-terminated; it must remain readable for the call.
- The returned NUL-terminated UTF-8 JSON belongs to this exact loaded library.
  Copy the result and release it **once** with `speech_studio_free`. Do not use
  `free`, `delete`, or another instance's allocator. Free results before
  unloading the library. `speech_studio_free(NULL)` is harmless.
- Results are `{ "ok": true, "result": … }` or `{ "ok": false, "error": … }`.
  Do not assume a transcript exists when `ok` is false.
- Inference admits one worker; another inference call receives a busy error.
  Status/terminology calls are stateless. Call inference outside a GUI thread.
- Requests are limited to 44 MiB. Core audio/text/output/deadline limits also
  apply. The timeout defaults to 600 seconds and accepts 1–3600.

Requests:

```json
{"method":"normalize","text":"OpenAC met Alplan en i tee; it blijft it."}
```

```json
{"method":"prepare_speech","text":"OpenAEC IT Revit Allplan","language":"nl"}
```

```json
{
  "method":"transcribe",
  "path":"/srv/audio/interview.wav",
  "language":"nl",
  "config":{
    "whisper_bin":"/opt/whisper/whisper-cli",
    "model":"/models/ggml-small.bin",
    "timeout_seconds":600
  }
}
```

`transcribe` returns the core transcript, original text, repetition warning,
real media duration and validated timed segments (or a timing warning).
`synthesize` accepts `text` and config fields `piper_bin`, `voice_model`,
`voice_language` (`nl` by default), plus optional `options` (`speed`,
`expressiveness`, `sentencePause`); its result has `mime_type: audio/wav` and
`audio_base64`. `status` reports configured capabilities and product version. `terms` lists the
shared terminology and pronunciation overrides.
Optional `dictionary` has the same schema as the desktop/server dictionary.
No models or runtimes are downloaded by this library.

This is an in-process SDK, using its host application's filesystem permissions.
Its file paths are not confined to a server root. For untrusted or remote
clients, use the authenticated/constrained [headless server](headless.md).
Distributing the SDK does not establish notarization/signature parity on every
OS; check the actual release's signatures and provenance.
