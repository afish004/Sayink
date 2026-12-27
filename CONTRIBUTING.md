# 参与贡献 · Contributing to Sayink

感谢你关注 **Sayink**！无论是提交 Bug、优化识别后处理规则，还是完善 macOS / Windows 体验，都非常欢迎。

---

## 1. 开发环境准备

- **Node.js** `>= 20`
- **Rust**（stable 工具链）
- 下载离线语音模型（约 `228 MB`）：
  ```bash
  # Windows
  powershell -ExecutionPolicy Bypass -File scripts/download_models.ps1
  # macOS / Linux
  bash scripts/download_models.sh
  ```
- 下载与 `src-tauri/src/asr.rs` ABI 对齐的 **`sherpa-onnx v2.0.4`** 动态库，放入项目根目录（或 macOS `.app/Contents/Frameworks/`）。

---

## 2. 本地验证要求

提交 PR 前请确认以下命令全部通过且无新增告警：

```bash
npm ci
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

GitHub Actions（`.github/workflows/ci.yml`）会在每次 PR 时自动在 Windows 和 macOS 上执行上述检查，检查通过后由维护者人工评审决定是否合入 `main`。

---

## 3. Commit 提交规范（Conventional Commits）

请使用简洁、语义化的提交信息：

| 前缀 | 用途 | 示例 |
| :--- | :--- | :--- |
| `feat:` | 新增功能 | `feat: add macOS universal dmg bundling` |
| `fix:` | 修复缺陷 | `fix: prevent audio state lock on stream open error` |
| `perf:` | 性能优化 | `perf: reduce idle cursor polling frequency` |
| `docs:` | 文档与配图更新 | `docs: add bilingual README and showcase images` |
| `ci:` | CI / 发布流程调整 | `ci: upgrade macOS runner to macos-latest` |
| `chore:` | 工程配置与杂项 | `chore: add issue and pull request templates` |
| `refactor:` | 重构（不改变外部行为） | `refactor: simplify tray menu layout` |

---

## 4. 提交 PR 流程

1. Fork 本仓库并从 `main` 切出独立分支（如 `feat/your-feature` 或 `fix/bug-name`）。
2. 完成修改并补充对应单元测试（尤其是 `src-tauri/src/polish.rs` 的文本规则改动必须带回归用例）。
3. 推送分支并创建 Pull Request，按 PR 模板填写改动目的与验证结果。
