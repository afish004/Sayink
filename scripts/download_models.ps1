$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$ModelsDir = Join-Path $Root "models"
$TargetDir = Join-Path $ModelsDir "sense-voice"

if ((Test-Path (Join-Path $TargetDir "model.int8.onnx")) -and (Test-Path (Join-Path $TargetDir "tokens.txt"))) {
    Write-Host "SenseVoice-Small (int8) already exists at $TargetDir" -ForegroundColor Green
    exit 0
}

New-Item -ItemType Directory -Path $ModelsDir -Force | Out-Null
$Archive = Join-Path $ModelsDir "sense-voice.tar.bz2"
$Url = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17.tar.bz2"

Write-Host "==> Downloading SenseVoice-Small (int8, ~228 MB)..." -ForegroundColor Cyan
Invoke-WebRequest -Uri $Url -OutFile $Archive

Write-Host "==> Extracting..." -ForegroundColor Cyan
tar -xjf $Archive -C $ModelsDir
$Extracted = Join-Path $ModelsDir "sherpa-onnx-sense-voice-zh-en-ja-ko-yue-2024-07-17"
if (Test-Path $TargetDir) { Remove-Item $TargetDir -Recurse -Force }
Rename-Item -Path $Extracted -NewName "sense-voice"
Remove-Item $Archive -Force

Write-Host "==> Done! Model ready at $TargetDir" -ForegroundColor Green
