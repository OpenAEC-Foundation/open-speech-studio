#!/bin/bash
set -euo pipefail
if [ "$#" != 4 ]; then echo 'Usage: build-desktop-container.sh <amd64.deb> <headless-Linux.tar.gz> <image> <version>' >&2; exit 2; fi
speech_deb=$1
speech_server=$2
speech_image=$3
speech_version=$4
speech_root=$(cd "$(dirname "$0")/.." && pwd)
speech_context=$(mktemp -d)
trap 'rm -rf "$speech_context"' EXIT
cp "$speech_root/packaging/docker/"{Dockerfile,index.html,openaec-start,openaec-gezond} "$speech_context/"
cp -r "$speech_root/packaging/docker/setup.d" "$speech_context/setup.d"
mkdir -p "$speech_context/setup.d/runtime"
speech_member=$(tar -tzf "$speech_server" | grep -E '^\.?/?open-speech-server$')
case "$speech_member" in open-speech-server|./open-speech-server) ;; *) echo 'Archive must contain one Linux headless executable' >&2; exit 1 ;; esac
tar -xzOf "$speech_server" "$speech_member" > "$speech_context/setup.d/runtime/open-speech-server"
chmod +x "$speech_context/setup.d/runtime/open-speech-server" "$speech_context/setup.d/20-mcp"
cp "$speech_deb" "$speech_context/app.deb"
docker build "$speech_context" -t "$speech_image" \
  --build-arg APP_DEB=app.deb --build-arg APP_COMMAND=/usr/bin/open-speech-studio \
  --build-arg APP_NAME=open-speech-studio --build-arg APP_TITLE='Open Speech Studio' \
  --build-arg APP_VERSION="$speech_version" \
  --build-arg APP_SOURCE=https://github.com/OpenAEC-Foundation/open-speech-studio \
  --build-arg APP_LICENSE=Apache-2.0 \
  --build-arg EXTRA_PACKAGES='libasound2 libxdo3 libxtst6 dbus-x11 libgl1-mesa-dri'
