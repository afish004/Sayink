$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$ZipPath = Join-Path $Root "dist-portable\Sayink-Windows-x64-Portable.zip"

if (-not (Test-Path $ZipPath)) {
    throw "Release zip not found: $ZipPath"
}

$Sandbox = Join-Path $env:TEMP ("sayink_release_verify_" + [DateTime]::Now.ToString("yyyyMMdd_HHmmss"))
$ExtractDir = Join-Path $Sandbox "Sayink-Windows-x64-Portable"
$SandboxPid = $null

try {
    Write-Host "==> [1/4] Extracting portable zip to isolated clean folder: $Sandbox" -ForegroundColor Cyan
    Expand-Archive -Path $ZipPath -DestinationPath $Sandbox -Force

    if (-not (Test-Path $ExtractDir)) {
        throw "Expected top-level folder missing inside zip: $ExtractDir"
    }

    $MustExist = @(
        "Sayink.exe",
        "WebView2Loader.dll",
        "sherpa-onnx-c-api.dll",
        "onnxruntime.dll",
        "LICENSE",
        "models\sense-voice\model.int8.onnx",
        "models\sense-voice\tokens.txt"
    )
    foreach ($rel in $MustExist) {
        $p = Join-Path $ExtractDir $rel
        if (-not (Test-Path $p)) {
            throw "FAIL: Missing required artifact in extracted zip: $rel"
        }
    }
    Write-Host "    PASS: All required binaries, DLLs, and model weights present." -ForegroundColor Green

    Write-Host "==> [2/4] Auditing PE DLL imports against clean Windows System32 + extracted folder" -ForegroundColor Cyan
    $Objdump = "C:\Users\Public\llvm-mingw\llvm-mingw-20261202-msvcrt-x86_64\bin\llvm-objdump.exe"
    if (Test-Path $Objdump) {
        $Binaries = @("Sayink.exe", "sherpa-onnx-c-api.dll", "onnxruntime.dll")
        $MissingDlls = @()
        foreach ($bin in $Binaries) {
            $binPath = Join-Path $ExtractDir $bin
            $lines = & $Objdump -p $binPath | Select-String "DLL Name:"
            foreach ($line in $lines) {
                if ($line.Line -match "DLL Name:\s+(\S+)") {
                    $dll = $Matches[1]
                    $inPkg = Test-Path (Join-Path $ExtractDir $dll)
                    $inSys = Test-Path (Join-Path $env:WINDIR ("System32\" + $dll))
                    $isApiSet = $dll.ToLowerInvariant().StartsWith("api-ms-win-") -or $dll.ToLowerInvariant().StartsWith("ext-ms-win-")
                    if (-not ($inPkg -or $inSys -or $isApiSet)) {
                        $MissingDlls += "$bin -> $dll"
                    }
                }
            }
        }
        if ($MissingDlls.Count -gt 0) {
            throw ("FAIL: Missing non-OS DLL dependencies: " + ($MissingDlls -join ", "))
        }
        Write-Host "    PASS: 0 missing DLL dependencies across all binaries." -ForegroundColor Green
    } else {
        Write-Host "    SKIP: llvm-objdump not found; skipping PE import scan." -ForegroundColor Yellow
    }

    Write-Host "==> [3/4] Launching isolated sandbox Sayink.exe (no dev folder in CWD/PATH)" -ForegroundColor Cyan
    Get-Process -Name Sayink -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Milliseconds 600

    $ExePath = Join-Path $ExtractDir "Sayink.exe"
    $res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
        CommandLine = ('"' + $ExePath + '"')
        CurrentDirectory = $ExtractDir
    }
    if ($res.ReturnValue -ne 0) {
        throw ("FAIL: Process create failed with code " + $res.ReturnValue)
    }
    $SandboxPid = [int]$res.ProcessId
    Start-Sleep -Seconds 4

    $proc = Get-Process -Id $SandboxPid -ErrorAction Stop
    $cpu1 = $proc.TotalProcessorTime.TotalMilliseconds
    Start-Sleep -Seconds 2
    $proc.Refresh()
    $cpu2 = $proc.TotalProcessorTime.TotalMilliseconds

    $wsMb = [math]::Round($proc.WorkingSet64 / 1MB, 1)
    $cpuDelta = [math]::Round($cpu2 - $cpu1, 1)
    $prio = $proc.PriorityClass.ToString()

    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ReleaseQosProbe {
  [StructLayout(LayoutKind.Sequential)]
  public struct PROCESS_POWER_THROTTLING_STATE {
    public uint Version;
    public uint ControlMask;
    public uint StateMask;
  }
  [DllImport("kernel32.dll", SetLastError = true)]
  public static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
  [DllImport("kernel32.dll", SetLastError = true)]
  public static extern bool GetProcessInformation(IntPtr hProcess, int infoClass, ref PROCESS_POWER_THROTTLING_STATE info, uint size);
  [DllImport("kernel32.dll", SetLastError = true)]
  public static extern bool CloseHandle(IntPtr h);
  public static string Query(int pid) {
    IntPtr h = OpenProcess(0x1000, false, pid);
    if (h == IntPtr.Zero) return "ERR_OPEN";
    PROCESS_POWER_THROTTLING_STATE s = new PROCESS_POWER_THROTTLING_STATE();
    s.Version = 1;
    bool ok = GetProcessInformation(h, 4, ref s, (uint)Marshal.SizeOf(typeof(PROCESS_POWER_THROTTLING_STATE)));
    CloseHandle(h);
    return ok ? ("0x" + s.ControlMask.ToString("X") + "/0x" + s.StateMask.ToString("X")) : "ERR_QUERY";
  }
}
"@
    $qos = [ReleaseQosProbe]::Query($SandboxPid)
    Write-Host ("    LIVE SANDBOX: PID=" + $SandboxPid + " Priority=" + $prio + " QoS=" + $qos + " WS_MB=" + $wsMb + " IdleCPU_2s_ms=" + $cpuDelta) -ForegroundColor Cyan

    if ($prio -ne "AboveNormal") {
        throw "FAIL: Expected PriorityClass=AboveNormal, got $prio"
    }
    if ($qos -ne "0x5/0x0") {
        throw "FAIL: Expected Win11 PowerThrottling=0x5/0x0 (EcoQoS OFF), got $qos"
    }
    if ($wsMb -lt 240.0) {
        throw "FAIL: WorkingSet too low ($wsMb MB) - SenseVoice model may have failed to load!"
    }
    if ($cpuDelta -gt 200.0) {
        throw "FAIL: Idle CPU too high (${cpuDelta}ms over 2s)"
    }
    Write-Host "==> [4/4] ALL RELEASE ACCEPTANCE GATES PASSED!" -ForegroundColor Green
} finally {
    if ($SandboxPid) {
        Stop-Process -Id $SandboxPid -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 500
    }
    if (Test-Path $Sandbox) {
        Remove-Item -Path $Sandbox -Recurse -Force -ErrorAction SilentlyContinue
    }
}
