# Changelog

本项目版本遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)，格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)。

## [1.0.0] - 2026-12-27

### Added
- **纯 Rust 单进程语音引擎**：集成 `cpal` 原生采音（支持 `F32 / I16 / U16 / I32` 与 5 抽头抗混叠降采样）与 `sherpa-onnx v2.0.4` C-API（`SenseVoice-Small int8`），彻底移除 Python 运行时与 WebSocket。
- **亚毫秒中文口语顺滑引擎 (`< 0.05ms`)**：支持口癖/结巴清理、口语改口自纠、一句话撤销、碎逗号修复、防误伤自动分点排版，以及热加载自定义词库 `hotwords.txt`。
- **高定双皮肤悬浮球 HUD**：月光白（Moonstone）与曜石黑（Obsidian）双皮肤瞬切，支持像素级动态鼠标穿透、120Hz 原生拖动、3fps 智能休眠打盹与左键互动表情。
- **防丢字与旁路英文译文**：系统托盘右键一键复制上一句、查看最近 5 条历史记录、编辑自定义词库；联网时后台异步悬浮英文译文纸条，断网静默纯离线。
- **跨平台支持与自动化构建**：支持 Windows 10/11 (x64) 绿色便携包（`163.9 MB` 开箱即用）与 macOS (Apple Silicon / Intel) GitHub Actions 云端打包。
