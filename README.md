<div align="center">

<img src="./docs/banner.jpg" alt="Sayink — Pure-Rust Offline Voice to Ink" width="100%" />

# Sayink

**按住说话，松手 `0.16s` 自动上屏 · 纯 Rust 离线桌面语音输入悬浮球**

[![CI](https://github.com/afish004/Sayink/actions/workflows/ci.yml/badge.svg)](https://github.com/afish004/Sayink/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/afish004/Sayink?color=111827&label=Release)](https://github.com/afish004/Sayink/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-4b5563)](https://github.com/afish004/Sayink/releases)
[![Engine](https://img.shields.io/badge/Engine-Pure%20Rust%20%2B%20SenseVoice-orange)](https://github.com/k2-fsa/sherpa-onnx)

**简体中文** · [English](./README_EN.md) · [下载开箱即用绿色版](https://github.com/afish004/Sayink/releases/latest) · [更新日志](./CHANGELOG.md)

</div>

---

## 它是做什么的？

**Sayink** 是一款 **100% 本地离线、免费开源** 的全局语音转文字桌面工具。  
在微信、飞书、浏览器、VS Code、Word 等**任意输入框**里，按住快捷键说话，松手约 **`0.16s`** 自动将顺滑整理后的文字打进光标位置。

- **无 Python 环境、无独立显卡要求**：纯 Rust 单进程 + 内置 `SenseVoice-Small (int8)`，普通轻薄本 CPU 流畅跑。
- **语音永不上传云端**：断网照常秒出字，适合办公、写代码、聊私密内容。
- **专为中文口语打磨**：自动去结巴、口语改口自纠、一句话撤销、自动分点排版。

<p align="center">
  <img src="./docs/showcase.jpg" alt="Sayink 月光白与曜石黑双皮肤预览" width="100%" />
</p>

---

## 30 秒上手（普通用户）

1. **下载**：前往 [Releases 最新版](https://github.com/afish004/Sayink/releases/latest) 下载 `Sayink-Windows-x64-Portable.zip`（`163.9 MB`，已内置离线模型）。
2. **运行**：解压后直接双击 **`Sayink.exe`**（免安装，无需配置任何环境）。
3. **开始说话**：
   - 把鼠标点到任意聊天框或编辑器里；
   - **按住 `右 Alt`**（macOS 为 **`右 Command`**）说话，**松开即自动上屏**。

> **快捷操作一览**
> | 操作 | 作用 |
> | :--- | :--- |
> | **按住 `右 Alt` / `右 Cmd`** | 开始说话，松手自动转文字并上屏（最长支持连说 2 分钟） |
> | **左键拖动 / 轻点悬浮球** | 自由拖动位置 / 触发互动表情（透明空白区 100% 穿透，不挡背后按钮） |
> | **右键点击悬浮球** | 展开设置条：月光白/曜石黑皮肤、灵瞳、译文、微音、按键、护盾、开机自启 |
> | **右键系统托盘图标** | 复制上一句、最近 5 条历史记录、编辑自定义词库 (`hotwords.txt`)、设置、退出 |

---

## 核心亮点

| 维度 | 说明 |
| :--- | :--- |
| **极速纯离线引擎** | 基于 `sherpa-onnx v2.0.4` C-API + `SenseVoice-Small (int8)`，支持中/英/粤/日/韩与自动标点，内置 5 抽头抗混叠降采样与 80Hz 去风扇底噪 |
| **中文口语顺滑 (`<0.05ms`)** | 自动清理 `呃/那个/就是就是`；支持**改口自纠**（`明天三点，不对，四点开会` → `明天四点开会`）、**一句话撤销**（结尾说 `算了不用了`）、**口语分点**（`第一…第二…` → `1. / 2.`） |
| **自定义词库热加载** | 右键托盘打开 `hotwords.txt`，按 `错词=正词` 一行一条保存即刻生效，零额外内存 |
| **无打扰桌面交互** | 像素级动态鼠标穿透 + 120Hz 原生拖动 + 14 秒静默自动 `3fps` 低功耗打盹 |
| **旁路英文译文** | 联网时右侧异步滑出英文译文纸条（不抢焦点、不污染剪贴板），断网自动静默纯离线 |
| **远程桌面与防丢字** | 兼容 UU 远程 / ToDesk / 向日葵剪贴板同步粘贴；托盘一键找回上一句与最近 5 条记录 |

---

## 技术架构

```mermaid
flowchart LR
  A["麦克风 (cpal)"] --> B["5 抽头抗混叠降采样\n+ 80Hz 高通降噪"]
  B --> C["sherpa-onnx v2.0.4\nSenseVoice-Small int8"]
  C --> D["纯 Rust 口语顺滑\n(<0.05ms)"]
  D --> E["SendInput / CGEvent\n自动上屏"]
  D -. "联网异步旁路" .-> F["悬浮英文译文纸条"]
```

- **真实资源指标（绝不虚标）**：主程序 `6.7 MB`，便携压缩包 `163.9 MB`（解压后 `257.8 MB`，其中 `228.5 MB` 为离线 AI 模型权重）；Rust 语音主进程待机极轻，界面由系统 WebView2 渲染（总计约 `120~180 MB` 物理内存），待机 CPU `< 0.5%`。
- **兼容范围**：Windows 10 / 11 64 位（Intel / AMD 全支持，免独显）；macOS（Apple Silicon & Intel，通过 GitHub Actions 云端打包）。

---

## 从源码构建（开发者）

```bash
# 1. 克隆并安装前端依赖
git clone https://github.com/afish004/Sayink.git
cd Sayink
npm install

# 2. 下载离线 SenseVoice-Small (int8) 模型 (~228 MB)
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -File scripts/download_models.ps1
# macOS / Linux
bash scripts/download_models.sh

# 3. 放入 sherpa-onnx v2.0.4 动态库
#    下载页：https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4
#    Windows: sherpa-onnx-c-api.dll + onnxruntime.dll 放在 Sayink.exe 同目录
#    macOS:   libsherpa-onnx-c-api.dylib + libonnxruntime*.dylib 放在可执行文件同目录或 .app/Contents/Frameworks/

# 4. 运行测试与发布编译
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
```

---

## 常见问题（FAQ）

<details>
<summary><b>Windows 双击提示“Windows 已保护你的电脑”（SmartScreen）怎么办？</b></summary>

开源免费个人项目未购买商业 EV 代码签名证书，首次运行可能弹出提示。点击「更多信息」→「仍要运行」即可，所有源码完全公开可审计。
</details>

<details>
<summary><b>为什么在某些以管理员身份运行的软件里无法自动粘贴？</b></summary>

受 Windows UIPI 安全机制限制，普通权限进程无法向管理员权限窗口发送粘贴按键。右键 `Sayink.exe` 选择「以管理员身份运行」即可正常上屏。
</details>

<details>
<summary><b>macOS 首次使用需要注意什么？</b></summary>

在「系统设置 → 隐私与安全性」中分别授予 Sayink **麦克风**（录音）与 **辅助功能**（自动模拟 `Cmd+V` 上屏）权限即可。
</details>

---

## 参与贡献与开源协议

欢迎提交 [Issue](https://github.com/afish004/Sayink/issues) 或 Pull Request，详情请阅读 [CONTRIBUTING.md](./CONTRIBUTING.md)。  
本项目采用 [MIT License](./LICENSE) 开源，底层感谢 [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) 与阿里 [FunAudioLLM/SenseVoice](https://github.com/FunAudioLLM/SenseVoice)。
