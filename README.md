<div align="center">

<a href="https://github.com/afish004/Sayink/releases/latest">
  <img src="./docs/banner.jpg" alt="Sayink — Pure-Rust Offline Voice to Ink" width="100%" />
</a>

<br />

# Sayink

**出口成字 · 纯 Rust 离线桌面语音输入悬浮球**  
<sub>按住说话，松手 <code>0.16s</code> 自动落字到任意软件 — 零 Python、零独显、100% 本地隐私</sub>

<br />

[![CI](https://img.shields.io/github/actions/workflow/status/afish004/Sayink/ci.yml?branch=main&style=flat-square&color=18181b&labelColor=27272a&label=CI)](https://github.com/afish004/Sayink/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/afish004/Sayink?style=flat-square&color=18181b&labelColor=27272a&label=Release)](https://github.com/afish004/Sayink/releases/latest)
[![Platform](https://img.shields.io/badge/Windows%20%7C%20macOS-18181b?style=flat-square&labelColor=27272a&label=Platform)](https://github.com/afish004/Sayink/releases/latest)
[![License](https://img.shields.io/badge/MIT-18181b?style=flat-square&labelColor=27272a&label=License)](./LICENSE)

<br />

**[下载绿色版 (Windows)](https://github.com/afish004/Sayink/releases/latest)** &nbsp;·&nbsp; **[快速上手](#快速上手)** &nbsp;·&nbsp; **[架构设计](#架构与规格)** &nbsp;·&nbsp; **[English](./README_EN.md)**

</div>

---

<br />

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>⚡ 0.16s 纯本地离线</h3>
      内置 <code>SenseVoice-Small (int8)</code>，断网照常秒出字。语音全程留在本机内存，永不上传云端。
    </td>
    <td width="50%" valign="top">
      <h3>🦀 纯 Rust 单进程 · 免环境</h3>
      彻底告别 Python 与独显依赖。普通轻薄本 CPU 流畅运行，解压双击即用，无账号、无广告。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>✍️ 懂中文口语的顺滑引擎</h3>
      亚毫秒级（<code>&lt;0.05ms</code>）去结巴、改口自纠、一句话撤销、自动分点与热加载自定义词库。
    </td>
    <td width="50%" valign="top">
      <h3>🫧 像素级穿透双皮肤灵珠</h3>
      月光白 / 曜石黑瞬切，透明区 100% 穿透不挡按钮，120Hz 原生拖动，闲置 14 秒降频 <code>3fps</code> 打盹。
    </td>
  </tr>
</table>

<br />

## 双高定皮肤 · 无打扰微交互

<p align="center">
  <img src="./docs/showcase.jpg" alt="Sayink Moonstone Light & Obsidian Dark" width="100%" />
</p>

---

## 口语直出即成文

不只是机械转写——内置纯 Rust 规则引擎在粘贴前 `<0.05ms` 完成口语整理，不排队、不花钱、断网照常生效：

| 场景 | 你随口说的话 | Sayink 0.16s 上屏结果 |
| :--- | :--- | :--- |
| **口癖与碎逗号** | 呃，然后就是，我一句话还没说完。但是，你中间分了，很多逗号。 | 我一句话还没说完，但是你中间分了很多逗号。 |
| **口语改口自纠** | 明天三点，不对，四点开会，慢慢来。 | 明天四点开会，慢慢来。 |
| **口语自动分点** | 第一把延迟降下来，第二把内存控制住，第三把准确率拉满。 | `1.` 把延迟降下来<br/>`2.` 把内存控制住<br/>`3.` 把准确率拉满。 |
| **一句话撤销** | 刚才那段说乱了，算了不用了。 | *（自动丢弃，不污染输入框）* |

> **联网加分项**：有网时右侧异步滑出英文译文纸条（不抢焦点、不污染剪贴板）；断网自动静默纯离线。

---

## 快速上手

1. 前往 **[Releases](https://github.com/afish004/Sayink/releases/latest)** 下载 `Sayink-Windows-x64-Portable.zip`（`163.9 MB`，已内置全部模型与动态库）。
2. 解压后双击 **`Sayink.exe`** 启动。
3. 在微信、飞书、IDE、浏览器等**任意输入框**内，按住快捷键说话，松手即上屏。

| 交互 | 说明 |
| :--- | :--- |
| **按住 `右 Alt`**（macOS：`右 Command`） | 开始说话，松手自动转写并粘贴到光标处（单次最长 2 分钟） |
| **左键拖动 / 轻点悬浮球** | 120Hz 自由拖动位置 / 互动表情（空白区 100% 鼠标穿透） |
| **右键悬浮球** | 展开极简设置条：皮肤、灵瞳、译文、微音、按键、护盾、自启 |
| **右键系统托盘** | 复制上一句、最近 5 条历史记录、自定义词库（`hotwords.txt`）、设置、退出 |

---

## 架构与规格

<p align="center">
  <img src="./docs/architecture.jpg" alt="Sayink 100% Local 0.16s Pipeline Architecture" width="100%" />
</p>

| 指标 | 实测规格 |
| :--- | :--- |
| **主程序 / 绿色压缩包** | `6.7 MB` 单执行文件 · `163.9 MB` 便携压缩包（内置 `228.5 MB` 离线模型） |
| **运行依赖与硬件** | 零 Python · 零独立显卡要求 · Intel / AMD 64 位核显轻薄本流畅运行 |
| **待机资源占用** | 待机 CPU `< 0.5%` · 界面 WebView2 + 运行时总物理内存约 `120~180 MB` |
| **支持语言与系统** | 中 / 英 / 粤 / 日 / 韩（自动标点）· Windows 10/11 (x64) · macOS (Apple Silicon & Intel) |
| **场景增强** | 兼容 UU 远程 / ToDesk / 向日葵剪贴板同步粘贴 · 可选游戏防反作弊护盾 |

---

## 开发者文档与常见问题

<details>
<summary><b>🛠️ 从源码构建（Windows / macOS）</b></summary>

<br />

```bash
# 1. 克隆仓库并安装前端依赖（Node.js >= 20, Rust stable）
git clone https://github.com/afish004/Sayink.git
cd Sayink
npm install

# 2. 下载离线 SenseVoice-Small (int8) 模型 (~228 MB)
powershell -ExecutionPolicy Bypass -File scripts/download_models.ps1   # Windows
bash scripts/download_models.sh                                         # macOS / Linux

# 3. 放入 sherpa-onnx v2.0.4 动态库（https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4）
#    Windows: sherpa-onnx-c-api.dll + onnxruntime.dll 与 Sayink.exe 同目录
#    macOS:   libsherpa-onnx-c-api.dylib + libonnxruntime*.dylib 置于可执行文件同目录或 .app/Contents/Frameworks/

# 4. 运行测试与编译
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
```

</details>

<details>
<summary><b>📖 自定义词库热加载（hotwords.txt）</b></summary>

<br />

右键系统托盘选择 **「自定义词库」**，按 `听错的词=正确的词` 一行一条保存即刻生效，无需重启、零额外内存：

```ini
# 示例
街巴=结巴
悠悠远程=UU 远程
某某内部词=正确写法
```

</details>

<details>
<summary><b>❓ 常见问题（Windows 拦截 / 管理员软件粘贴 / macOS 权限）</b></summary>

<br />

- **Windows 首次运行弹出 SmartScreen 提示**：个人免费开源项目未购商业 EV 证书，点击「更多信息」→「仍要运行」即可，所有代码 100% 开源可审计。
- **在管理员权限窗口中无法自动上屏**：受 Windows UIPI 隔离限制，右键 `Sayink.exe` 选择「以管理员身份运行」即可正常粘贴。
- **macOS 权限设置**：首次使用需在「系统设置 → 隐私与安全性」中授予 **麦克风** 与 **辅助功能** 权限。

</details>

---

<div align="center">

<sub>
欢迎提交 <a href="https://github.com/afish004/Sayink/issues">Issue</a> 与 Pull Request（参阅 <a href="./CONTRIBUTING.md">CONTRIBUTING.md</a> 与 <a href="./CHANGELOG.md">CHANGELOG.md</a>）<br />
基于 <a href="./LICENSE">MIT License</a> 开源 · 致谢 <a href="https://github.com/k2-fsa/sherpa-onnx">sherpa-onnx</a> 与 <a href="https://github.com/FunAudioLLM/SenseVoice">SenseVoice</a>
</sub>

</div>
