<div align="center">

<img src="./docs/banner.jpg" alt="Sayink — Pure-Rust Offline Voice to Ink" width="100%" />

# Sayink

**Hold to speak, release to land clean text in `0.16s` · Pure-Rust Offline Desktop Voice Input**

[![CI](https://github.com/afish004/Sayink/actions/workflows/ci.yml/badge.svg)](https://github.com/afish004/Sayink/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/afish004/Sayink?color=111827&label=Release)](https://github.com/afish004/Sayink/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-4b5563)](https://github.com/afish004/Sayink/releases)
[![Engine](https://img.shields.io/badge/Engine-Pure%20Rust%20%2B%20SenseVoice-orange)](https://github.com/k2-fsa/sherpa-onnx)

[简体中文](./README.md) · **English** · [Download Portable Release](https://github.com/afish004/Sayink/releases/latest) · [Changelog](./CHANGELOG.md)

</div>

---

## What is Sayink?

**Sayink** is a **100% offline, free, open-source** desktop push-to-talk speech-to-text assistant built with **Tauri v2 (Rust)**, **React / Canvas2D**, and **`sherpa-onnx` (`SenseVoice-Small int8`)**.  
Hold a global hotkey in **any app** (IDE, browser, Slack, WeChat, Word), speak naturally, and release — clean punctuated text lands directly at your cursor in **`~0.16s`**.

- **Zero Python, Zero GPU required**: Single Pure-Rust process running fast on everyday laptop CPUs.
- **100% Local & Private**: Your audio never leaves your machine; works completely offline.
- **Built for Natural Speech**: Sub-0.05ms filler removal, stutter cleanup, spoken self-correction, voice cancel, and auto numbered lists.

<p align="center">
  <img src="./docs/showcase.jpg" alt="Sayink Moonstone Light and Obsidian Dark Themes" width="100%" />
</p>

---

## 30-Second Quick Start

1. **Download** `Sayink-Windows-x64-Portable.zip` (`163.9 MB`, offline model bundled) from [Releases](https://github.com/afish004/Sayink/releases/latest).
2. **Launch**: Unzip and double-click **`Sayink.exe`** — no installer, no Python, no login.
3. **Dictate anywhere**: Focus any text field, **hold `Right Alt`** (`Right Command` on macOS), speak, and release.

| Control | Action |
| :--- | :--- |
| **Hold `Right Alt` / `Right Cmd`** | Record & auto-paste on release (up to 2 minutes per utterance) |
| **Left-click / Drag Orb** | Playful reactions / smooth 120Hz drag (transparent space is 100% click-through) |
| **Right-click Orb** | Toggle compact control strip (Theme, Eyes, Translation, Sound, Hotkey, Game Guard, Autostart) |
| **Right-click Tray Icon** | Copy last utterance, 5-item history, edit custom dictionary (`hotwords.txt`), settings, quit |

---

## Key Features

- **Fast Offline ASR (`~0.16s`)**: `sherpa-onnx v2.0.4` C-API + `SenseVoice-Small (int8)` supporting ZH / EN / YUE / JA / KO with automatic punctuation, 5-tap anti-aliasing resampler, and 80Hz fan-noise high-pass filter.
- **Sub-0.05ms Fluency Engine**: Strips stutters & fillers, handles spoken self-corrections & cancel phrases, repairs choppy commas, formats spoken numbered lists, and hot-reloads `hotwords.txt`.
- **Non-Intrusive Living Pearl HUD**: Dual themes (Moonstone Light / Obsidian Dark), pixel-accurate dynamic click-through, and automatic `3fps` low-power sleep after 14s idle.
- **Async Bypass Translation**: Optional floating bilingual preview slip when online (never blocks paste or steals focus); degrades silently when offline.

---

## Architecture

```mermaid
flowchart LR
  A["Mic Input (cpal)"] --> B["5-Tap Anti-Alias\n+ 80Hz High-Pass DSP"]
  B --> C["sherpa-onnx v2.0.4\nSenseVoice-Small int8"]
  C --> D["Pure-Rust Fluency\nEngine (<0.05ms)"]
  D --> E["SendInput / CGEvent\nInstant Paste"]
  D -. "Optional Async" .-> F["Floating Bilingual Slip"]
```

- **Honest Footprint**: Core binary `6.7 MB`; portable zip `163.9 MB` (`257.8 MB` extracted including the `228.5 MB` int8 offline model); WebView2 UI + runtime uses `~120–180 MB` RAM, `< 0.5%` idle CPU.
- **Platforms**: Windows 10/11 64-bit (Intel & AMD); macOS (Apple Silicon & Intel via GitHub Actions).

---

## Build from Source

```bash
git clone https://github.com/afish004/Sayink.git
cd Sayink
npm install

# Download SenseVoice-Small (int8) (~228 MB)
powershell -ExecutionPolicy Bypass -File scripts/download_models.ps1   # Windows
bash scripts/download_models.sh                                         # macOS / Linux

# Place sherpa-onnx v2.0.4 shared libraries next to the binary (or .app/Contents/Frameworks/ on macOS)
# https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4

npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
```

---

## Contributing & License

Pull requests and issues are welcome — see [CONTRIBUTING.md](./CONTRIBUTING.md).  
Licensed under the [MIT License](./LICENSE). Powered by [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) and [FunAudioLLM/SenseVoice](https://github.com/FunAudioLLM/SenseVoice).
