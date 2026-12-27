<div align="center">

<a href="https://github.com/afish004/Sayink/releases/latest">
  <img src="./docs/banner.jpg" alt="Sayink — Pure-Rust Offline Voice to Ink" width="100%" />
</a>

<br />

# Sayink

**Speak softly, land cleanly as ink · Pure-Rust Offline Desktop Voice Input**  
<sub>Hold to speak, release to drop clean text into any app in <code>0.16s</code> — Zero Python, Zero GPU, 100% Local</sub>

<br />

[![CI](https://img.shields.io/github/actions/workflow/status/afish004/Sayink/ci.yml?branch=main&style=flat-square&color=18181b&labelColor=27272a&label=CI)](https://github.com/afish004/Sayink/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/afish004/Sayink?style=flat-square&color=18181b&labelColor=27272a&label=Release)](https://github.com/afish004/Sayink/releases/latest)
[![Platform](https://img.shields.io/badge/Windows%20%7C%20macOS-18181b?style=flat-square&labelColor=27272a&label=Platform)](https://github.com/afish004/Sayink/releases/latest)
[![License](https://img.shields.io/badge/MIT-18181b?style=flat-square&labelColor=27272a&label=License)](./LICENSE)

<br />

**[Download Portable (Windows)](https://github.com/afish004/Sayink/releases/latest)** &nbsp;·&nbsp; **[Quick Start](#quick-start)** &nbsp;·&nbsp; **[Architecture](#architecture--specs)** &nbsp;·&nbsp; **[简体中文](./README.md)**

</div>

---

<br />

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 0.16s Offline-First ASR</h3>
      Powered by local <code>SenseVoice-Small (int8)</code>. Works completely offline — your voice never leaves your machine.
    </td>
    <td width="50%" valign="top">
      <h3>🦀 Pure Rust · Zero Dependencies</h3>
      No Python runtime, no discrete GPU, no account. Runs effortlessly on everyday laptop CPUs out of the box.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>✍️ Sub-0.05ms Fluency Engine</h3>
      Removes stutters and fillers, handles spoken self-corrections, auto-formats lists, and hot-reloads <code>hotwords.txt</code>.
    </td>
    <td width="50%" valign="top">
      <h3>🫧 Living Pearl HUD</h3>
      Dual Moonstone / Obsidian themes, pixel-accurate click-through, 120Hz native drag, and <code>3fps</code> idle sleep.
    </td>
  </tr>
</table>

<br />

## Dual Craft Themes

<p align="center">
  <img src="./docs/showcase.jpg" alt="Sayink Moonstone Light & Obsidian Dark" width="100%" />
</p>

---

## Raw Speech → Clean Ink

Built-in Pure-Rust post-processing runs in `<0.05ms` locally before pasting — zero cloud latency, zero API fees:

| Pattern | Spoken Input | Sayink `0.16s` Output |
| :--- | :--- | :--- |
| **Stutters & Choppy Pauses** | 呃，然后就是，我一句话还没说完。但是，你中间分了，很多逗号。 | 我一句话还没说完，但是你中间分了很多逗号。 |
| **Spoken Self-Correction** | 明天三点，不对，四点开会，慢慢来。 | 明天四点开会，慢慢来。 |
| **Auto Numbered Lists** | 第一把延迟降下来，第二把内存控制住，第三把准确率拉满。 | `1.` 把延迟降下来<br/>`2.` 把内存控制住<br/>`3.` 把准确率拉满。 |
| **Voice Cancel** | 刚才那段说乱了，算了不用了。 | *(Silently discarded — never pollutes cursor)* |

> **Optional Bilingual Slip**: When online, an async translated preview floats beside the orb without stealing focus or touching your paste target; degrades silently offline.

---

## Quick Start

1. Download `Sayink-Windows-x64-Portable.zip` (`163.9 MB`, offline model bundled) from **[Releases](https://github.com/afish004/Sayink/releases/latest)**.
2. Unzip and double-click **`Sayink.exe`**.
3. Focus **any text field**, hold the push-to-talk key, speak, and release.

| Control | Action |
| :--- | :--- |
| **Hold `Right Alt`** (`Right Command` on macOS) | Record & auto-paste at cursor (up to 2 minutes per utterance) |
| **Left-click / Drag Orb** | 120Hz drag / playful reactions (transparent area is 100% click-through) |
| **Right-click Orb** | Toggle compact strip: Theme, Eyes, Translation, Sound, Hotkey, Game Guard, Autostart |
| **Right-click Tray Icon** | Copy last utterance, 5-item history, custom dictionary (`hotwords.txt`), settings, quit |

---

## Architecture & Specs

<p align="center">
  <img src="./docs/architecture.jpg" alt="Sayink 100% Local 0.16s Pipeline Architecture" width="100%" />
</p>

| Spec | Measured |
| :--- | :--- |
| **Binary / Portable Archive** | `6.7 MB` single executable · `163.9 MB` portable zip (includes `228.5 MB` int8 model) |
| **Hardware & Runtime** | Zero Python · Zero GPU required · Intel & AMD 64-bit CPUs |
| **Idle Footprint** | `< 0.5%` idle CPU · `~120–180 MB` total RAM including system WebView2 UI |
| **Languages & OS** | ZH / EN / YUE / JA / KO (auto punctuation) · Windows 10/11 (x64) · macOS (Apple Silicon & Intel) |
| **Workflow Extras** | Remote desktop smart paste (UU Remote / ToDesk / Sunlogin) · Optional anti-cheat Game Guard |

---

## Developer Guide & FAQ

<details>
<summary><b>🛠️ Build from Source (Windows / macOS)</b></summary>

<br />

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

</details>

<details>
<summary><b>📖 Hot-Reload Custom Dictionary (hotwords.txt)</b></summary>

<br />

Right-click the system tray icon → **Custom Dictionary** and add `wrong=correct` pairs (one per line). Takes effect instantly with zero extra memory.

</details>

<details>
<summary><b>❓ FAQ (SmartScreen / Elevated Windows / macOS Permissions)</b></summary>

<br />

- **Windows SmartScreen**: Unsigned open-source release — click *More info* → *Run anyway*.
- **Pasting into Administrator windows**: Windows UIPI requires running `Sayink.exe` as Administrator to inject input into elevated apps.
- **macOS first run**: Grant **Microphone** and **Accessibility** permissions in *System Settings → Privacy & Security*.

</details>

---

<div align="center">

<sub>
Issues & PRs welcome — see <a href="./CONTRIBUTING.md">CONTRIBUTING.md</a> & <a href="./CHANGELOG.md">CHANGELOG.md</a><br />
Released under the <a href="./LICENSE">MIT License</a> · Powered by <a href="https://github.com/k2-fsa/sherpa-onnx">sherpa-onnx</a> & <a href="https://github.com/FunAudioLLM/SenseVoice">SenseVoice</a>
</sub>

</div>
