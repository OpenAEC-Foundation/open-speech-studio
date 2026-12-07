# No desktop, display server, microphone device, model download, or account login.
FROM rust:1.100-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake build-essential git ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY resources ./resources
RUN cargo build --release --locked -p open-speech-server
RUN git clone --depth 1 --branch v1.8.3 https://github.com/ggml-org/whisper.cpp.git /whisper && \
    cmake -S /whisper -B /whisper/build -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_CUDA=OFF -DGGML_METAL=OFF -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=OFF && \
    cmake --build /whisper/build --parallel 2 --target whisper-cli

FROM python:3.12-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends libstdc++6 && rm -rf /var/lib/apt/lists/* && \
    python -m venv /opt/piper && /opt/piper/bin/pip install --no-cache-dir piper-tts==1.8.0 && \
    useradd --uid 10001 --create-home speech && mkdir /data && chown speech:speech /data
COPY --from=build /build/target/release/open-speech-server /usr/local/bin/
COPY --from=build /whisper/build/bin/whisper-cli /usr/local/bin/
ENV OPEN_SPEECH_WHISPER_BIN=/usr/local/bin/whisper-cli OPEN_SPEECH_DATA_DIR=/data
USER speech
WORKDIR /data
EXPOSE 8098
HEALTHCHECK --interval=30s --timeout=5s CMD python -c "import urllib.request; urllib.request.urlopen('http://127.0.0.1:8098/health', timeout=3)" || exit 1
ENTRYPOINT ["/usr/local/bin/open-speech-server"]
CMD ["--http", "0.0.0.0:8098"]
