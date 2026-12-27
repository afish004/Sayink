#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODELS_DIR="$ROOT_DIR/models"
TARGET_DIR="$MODELS_DIR/sense-voice"

if [[ -f "$TARGET_DIR/model.int8.onnx" && -f "$TARGET_DIR/tokens.txt" ]]; then
  echo "SenseVoice-Small (int8) already exists at $TARGET_DIR"
  exit 0
fi

mkdir -p "$MODELS_DIR"
ARCHIVE="$MODELS_DIR/sense-voice.tar.bz2"
URL="https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17.tar.bz2"

echo "==> Downloading SenseVoice-Small (int8, ~228 MB)..."
curl -fL "$URL" -o "$ARCHIVE"

echo "==> Extracting..."
tar -xjf "$ARCHIVE" -C "$MODELS_DIR"
rm -rf "$TARGET_DIR"
mv "$MODELS_DIR/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17" "$TARGET_DIR"
rm -f "$ARCHIVE"

echo "==> Done! Model ready at $TARGET_DIR"