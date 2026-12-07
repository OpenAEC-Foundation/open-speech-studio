#!/bin/bash
# Speech Studio-specific configuration; the Blueprint session stays unchanged.
export OPENAEC_BEHEERD=1
export OPENAEC_TAAL="${OPENAEC_TAAL:-${OPENAEC_LANG:-nl}}"
export OPENAEC_THEME="${OPENAEC_THEME:-dark}"
export LIBGL_ALWAYS_SOFTWARE=1
export WEBKIT_DISABLE_DMABUF_RENDERER=1
if [ -z "${OPENAEC_MODELS_DIR:-}" ]; then
  mkdir -p /tmp/openaec
  ln -sfn '/usr/lib/Open Speech Studio/models' /tmp/openaec/models
  export OPENAEC_MODELS_DIR=/tmp/openaec/models
fi
export OPEN_SPEECH_WHISPER_BIN="${OPEN_SPEECH_WHISPER_BIN:-/usr/bin/whisper-cli}"
if [ -f "$OPENAEC_MODELS_DIR/ggml-small.bin" ]; then
  export OPEN_SPEECH_MODEL="${OPEN_SPEECH_MODEL:-$OPENAEC_MODELS_DIR/ggml-small.bin}"
fi
if [ -f "$OPENAEC_MODELS_DIR/ggml-silero-v5.1.2.bin" ]; then
  export OPEN_SPEECH_VAD_MODEL="${OPEN_SPEECH_VAD_MODEL:-$OPENAEC_MODELS_DIR/ggml-silero-v5.1.2.bin}"
fi
export OPENAEC_MCP="${OPENAEC_MCP:-/opt/openaec/setup.d/20-mcp}"
