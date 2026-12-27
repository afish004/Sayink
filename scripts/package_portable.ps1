$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$OutBase = Join-Path $Root "dist-portable"
$PkgName = "Sayink-Windows-x64-Portable"
$StageDir = Join-Path $OutBase $PkgName
$ZipPath = Join-Path $OutBase "$PkgName.zip"

Write-Host "==> Packaging $PkgName (Pure Rust · Zero Python!) ..." -ForegroundColor Cyan

if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

# 1. Pure-Rust binary + native sherpa-onnx v2.0.4 C-API DLLs + hotwords
Copy-Item (Join-Path $Root "Sayink.exe") $StageDir -Force
Copy-Item (Join-Path $Root "sherpa-onnx-c-api.dll") $StageDir -Force
Copy-Item (Join-Path $Root "onnxruntime.dll") $StageDir -Force
if (Test-Path (Join-Path $Root "hotwords.txt")) {
    Copy-Item (Join-Path $Root "hotwords.txt") $StageDir -Force
}
Copy-Item (Join-Path $Root "LICENSE") $StageDir -Force

# 2. Offline SenseVoice-Small int8 model (~228 MB)
$ModelsDst = Join-Path $StageDir "models\sense-voice"
New-Item -ItemType Directory -Path $ModelsDst -Force | Out-Null
Copy-Item (Join-Path $Root "models\sense-voice\*") $ModelsDst -Recurse -Force

# 3. Quick-Start Guide
$Readme = @"
Sayink — 纯 Rust 离线语音输入灵珠（绿色便携版）
==============================================
1. 双击 Sayink.exe 直接运行（无需安装 Python、无需独立显卡、无需注册登录）。
2. 核心语音转文字 100% 本地离线，断网照常秒出字；联网时右侧自动附带悬浮英文译文。
3. 按住【右 Alt】说话，松开自动上屏到任意输入框（最长支持连续说 2 分钟）。
4. 右键点击灵珠展开控制条（月光白/曜石黑、灵瞳、译文、微音、按键、护盾、开机自启）。
5. 右键点击右下角系统托盘图标：一键复制上一句、最近 5 条记录、编辑专属词库 (hotwords.txt)。
"@
Set-Content -Path (Join-Path $StageDir "使用说明.txt") -Value $Readme -Encoding UTF8

# 4. Compress to .zip
Write-Host "==> Compressing to $ZipPath ..."
Compress-Archive -Path $StageDir -DestinationPath $ZipPath -CompressionLevel Optimal -Force

$ZipMb = [math]::Round((Get-Item $ZipPath).Length / 1MB, 1)
Write-Host "==> DONE! Output: $ZipPath ($ZipMb MB)" -ForegroundColor Green
