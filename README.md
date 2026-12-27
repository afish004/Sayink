# Sayink

**出口成字 · 纯 Rust 单进程离线桌面语音输入灵珠（Windows / macOS）**

> *Speak softly, land cleanly as ink.*  
> 基于 **Tauri v2 (Rust)** + **React / Canvas2D** + **`sherpa-onnx` (`SenseVoice-Small int8`)** 打造：无需 Python、无需独立显卡、无需注册登录，按住说话、松开约 **`0.16s`** 自动上屏到任意软件。

<!-- 建议录一段 15 秒 GIF 动图放到 docs/demo.gif 后取消下面注释 -->
<!-- ![Sayink Demo](./docs/demo.gif) -->

---

## 为什么做 Sayink？

市面上的语音输入工具通常面临两难：**云端输入法担心隐私和全家桶，开源离线工具大多需要折腾 Python / 显卡且界面简陋。**  
Sayink 专注把 **“极简离线体验 + 中文口语顺滑 + 桌面高定审美”** 做到一体：

- **纯 Rust 单进程，免环境、免独显**：主程序仅 `~6.7 MB`（含完整 `228 MB` 离线模型总计 `~258 MB`，压缩包 `< 200 MB`），零 Python 运行时，普通轻薄本 CPU 即可 `~0.16s` 极速转写。
- **100% 本地离线隐私**：内置阿里开源 `SenseVoice-Small (int8)`，支持中/英/粤/日/韩与自动标点，断网照常使用，语音永不上传。
- **专为中文口语打磨的亚毫秒顺滑引擎 (`< 0.05ms`)**：
  - **口癖/结巴自动清理**：`呃 / 那个 / 就是就是 / 然后。然后` 自动顺滑
  - **口语改口自纠 & 一句话撤销**：`明天三点，不对，四点开会` → `明天四点开会`；结尾说 `算了不用了` 自动撤销
  - **碎逗号修复 & 口语自动分点**：`第一…第二…第三…` 自动排版为 `1. / 2. / 3.`（智能规避 `第一次 / 第二天 / 第一名` 误伤）
  - **热加载专属词库 `hotwords.txt`**：保存即生效，零额外内存
- **有生命力的桌面灵珠微交互**：
  - **双高定皮肤瞬切**：月光白（月光蛋白石 + 和纸纸条）/ 曜石黑（液态曜石玻璃）
  - **像素级动态鼠标穿透 + 120Hz 原生拖动**：透明空白区 100% 穿透绝不挡背后按钮，珠体内优先拖动
  - **智能低功耗休眠**：14 秒静默自动闭眼降频至 `3fps` 打盹，靠近或按键瞬间 `60fps` 唤醒
  - **防丢字保护**：托盘右键一键“复制上一句”与最近 5 条识别记录
- **零内存旁路英文译文**：联网时在和纸侧条异步显示英文译文（绝不抢焦点、不污染粘贴框），断网时静默纯离线。

---

## 快速使用

### 方式一：直接下载绿色发布包（推荐）
从 [Releases](../../releases) 下载对应系统的发布包：
- **Windows 10/11 (x64)**：解压后双击 `Sayink.exe` 即可运行（免安装）。
- **macOS (Apple Silicon / Intel)**：打开 `.dmg` 拖入应用程序，首次使用授予“麦克风”与“辅助功能”权限即可。

### 方式二：从源码构建

```bash
# 1. 安装前端依赖
npm install

# 2. 下载离线 SenseVoice-Small (int8) 模型 (~228 MB)
# Windows (PowerShell):
powershell -ExecutionPolicy Bypass -File scripts/download_models.ps1
# macOS / Linux (Bash):
bash scripts/download_models.sh

# 3. 准备 sherpa-onnx v2.0.4 C-API 动态库
#    Windows：将 sherpa-onnx-c-api.dll + onnxruntime.dll 放在 Sayink.exe 同目录
#    macOS：将 libsherpa-onnx-c-api.dylib + libonnxruntime*.dylib 放在可执行文件同目录或 Sayink.app/Contents/Frameworks/
#    官方 v2.0.4 预编译库：https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.4

# 4. 构建前端与 Rust 发布版
npm run build
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml
```

---

## 快捷键与操作

| 操作 | 说明 |
| :--- | :--- |
| **按住 `右 Alt`（macOS 为 `右 Command`）** | 开始说话，松开自动上屏（单次最长支持 2 分钟） |
| **左键轻点 / 拖动灵珠** | 互动表情（1 次微笑、2 次眨眼、3 次弹跳、5 次眩晕）/ 任意拖动 |
| **右键点击灵珠** | 展开/收起极简侧滑控制条（皮肤、灵瞳、译文、微音、按键、护盾、自启） |
| **右键系统托盘图标** | 复制上一句、历史记录、自定义词库、设置、退出 |

---

## 开源协议

本项目基于 [MIT License](./LICENSE) 开源。底层语音识别感谢 [k2-fsa/sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) 与阿里 [FunAudioLLM/SenseVoice](https://github.com/FunAudioLLM/SenseVoice)。
