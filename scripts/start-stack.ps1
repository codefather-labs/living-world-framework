# Single canonical stack launcher/verifier for Living World AI Framework.
# Always use this script (or living-world-launcher.exe) instead of ad-hoc process starts.
param(
    [switch]$OpenLauncherGui,
    [switch]$KeepOmniVoice,
    [string]$DebugCallbackUrl = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $RepoRoot

Write-Host "[stack] Stopping any stale sidecar processes..." -ForegroundColor Cyan
Stop-Process -Name sidecar -Force -ErrorAction SilentlyContinue
if (-not $KeepOmniVoice) {
    Write-Host "[stack] Stopping any stale OmniVoice processes..." -ForegroundColor Cyan
    Get-CimInstance Win32_Process -Filter "Name = 'python.exe' AND CommandLine LIKE '%omnivoice_server%'" -ErrorAction SilentlyContinue |
        ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
}
Start-Sleep -Milliseconds 600

$sidecarSrc = Join-Path $RepoRoot "02-ai-core\target\release\sidecar.exe"
if (-not (Test-Path $sidecarSrc)) {
    $sidecarSrc = Join-Path $RepoRoot "02-ai-core\target\debug\sidecar.exe"
}

# Read launcher_config.json if present
$cfgPath = Join-Path $RepoRoot "data\launcher_config.json"
$cfg = if (Test-Path $cfgPath) { Get-Content $cfgPath -Raw | ConvertFrom-Json } else { $null }
$omniUrl = if ($cfg -and $cfg.omnivoice_server_url) { $cfg.omnivoice_server_url.TrimEnd('/') } else { "http://127.0.0.1:8789" }
$omniPort = ([Uri]$omniUrl).Port

if ($OpenLauncherGui) {
    $launcherExe = Join-Path $RepoRoot "02-ai-core\target\release\living-world-launcher.exe"
    if (-not (Test-Path $launcherExe)) {
        $launcherExe = Join-Path $RepoRoot "02-ai-core\target\debug\living-world-launcher.exe"
    }
    if (Test-Path $launcherExe) {
        Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
            CommandLine = "`"$launcherExe`""
            CurrentDirectory = $RepoRoot
        } | Out-Null
        Write-Host "[stack] Launched living-world-launcher.exe" -ForegroundColor Green
        exit 0
    }
}

# Hidden startup info so background sidecar/OmniVoice never pop up blank cmd.exe windows
$hiddenStartup = New-CimInstance -ClassName Win32_ProcessStartup -Property @{ ShowWindow = [uint16]0 } -ClientOnly

# Start OmniVoice if selected in launcher_config.json
if ($cfg -and $cfg.voice_engine -eq "local_omni_voice") {
    $alreadyReady = $false
    if ($KeepOmniVoice) {
        try {
            $h = Invoke-RestMethod -Uri "$omniUrl/health" -TimeoutSec 2
            if ($h.ready -eq $true) {
                Write-Host "[stack] OmniVoice already READY: device=$($h.device) gpu=$($h.gpu) profiles=$($h.profiles_loaded)" -ForegroundColor Green
                $alreadyReady = $true
            }
        } catch {}
    }
    if (-not $alreadyReady) {
        $omniPy = (Resolve-Path (Join-Path $RepoRoot "04-voice-nodes\omnivoice_server\.venv\Scripts\python.exe")).Path
        $omniScript = (Resolve-Path (Join-Path $RepoRoot "04-voice-nodes\omnivoice_server\server.py")).Path
        $res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
            CommandLine = "`"$omniPy`" `"$omniScript`" --host 127.0.0.1 --port $omniPort"
            CurrentDirectory = $RepoRoot
            ProcessStartupInformation = $hiddenStartup
        }
        Write-Host "[stack] Started OmniVoice PID=$($res.ProcessId) on port $omniPort; waiting for /health..." -ForegroundColor Cyan
        $ready = $false
        for ($i = 0; $i -lt 60; $i++) {
            Start-Sleep -Seconds 1
            try {
                $h = Invoke-RestMethod -Uri "$omniUrl/health" -TimeoutSec 2
                if ($h.ready -eq $true) {
                    Write-Host "[stack] OmniVoice READY: device=$($h.device) gpu=$($h.gpu) profiles=$($h.profiles_loaded)" -ForegroundColor Green
                    $ready = $true
                    break
                }
            } catch {}
        }
        if (-not $ready) {
            Write-Error "[stack] FAIL: OmniVoice did not become ready on $omniUrl/health within 60s!"
            exit 1
        }
    }
}

# Start sidecar.exe (which auto-loads data/launcher_config.json and WORLD_PACK_PATH)
$sidecarLogDir = Join-Path $RepoRoot "data\logs"
New-Item -ItemType Directory -Force -Path $sidecarLogDir | Out-Null
$sidecarLog = Join-Path $sidecarLogDir "sidecar_runtime.log"
$sidecarCmd = if ($DebugCallbackUrl) {
    "cmd.exe /c `"set MULTITOOL_DEBUG_MODE=1&& set MULTITOOL_CALLBACK_URL=$DebugCallbackUrl&& `"$sidecarSrc`" >> `"$sidecarLog`" 2>&1`""
} else {
    "cmd.exe /c `"`"$sidecarSrc`" >> `"$sidecarLog`" 2>&1`""
}
$resSidecar = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
    CommandLine = $sidecarCmd
    CurrentDirectory = $RepoRoot
    ProcessStartupInformation = $hiddenStartup
}
Write-Host "[stack] Started sidecar.exe PID=$($resSidecar.ProcessId); waiting for /api/dev/status..." -ForegroundColor Cyan
$status = $null
for ($i = 0; $i -lt 20; $i++) {
    Start-Sleep -Seconds 1
    try {
        $status = Invoke-RestMethod -Uri "http://127.0.0.1:17421/api/dev/status" -TimeoutSec 2
        if ($status) { break }
    } catch {}
}
if (-not $status) {
    Write-Error "[stack] FAIL: sidecar.exe did not respond on http://127.0.0.1:17421/api/dev/status!"
    exit 1
}

Write-Host "[stack] Sidecar READY: npc_llm=$($status.npc_llm.model) director_llm=$($status.director_llm.model) head=$($status.head_commit_id)" -ForegroundColor Green
exit 0
