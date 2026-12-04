#Requires -Version 5.1
$ErrorActionPreference = "Stop"

$ProjectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$AudioDir = Join-Path $ProjectDir "audio_engine"
$RustBin = Join-Path $AudioDir "target\release\audio_engine.exe"
$PythonVenv = Join-Path $ProjectDir "vision_ai\venv\Scripts\python.exe"
$VisionWorker = Join-Path $ProjectDir "vision_ai\vision_worker.py"

$CargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $CargoCmd) {
    $FallbackCargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path $FallbackCargo) {
        $CargoBin = $FallbackCargo
    } else {
        Write-Host "[ERRO] Cargo/Rust nao encontrado. Instale via https://rustup.rs" -ForegroundColor Red
        exit 1
    }
} else {
    $CargoBin = $CargoCmd.Source
}

if (-not (Test-Path $PythonVenv)) {
    Write-Host "[ERRO] Ambiente virtual Python nao encontrado em vision_ai\venv." -ForegroundColor Red
    Write-Host "       Crie com Python 3.11 ou 3.12:"
    Write-Host "         py -3.11 -m venv vision_ai\venv"
    Write-Host "         vision_ai\venv\Scripts\pip install -r vision_ai\requirements.txt"
    exit 1
}

if (-not $env:CAM_SHM_PATH) {
    $env:CAM_SHM_PATH = Join-Path $env:TEMP "aethersynth_cam.shm"
}

Write-Host "=================================================================="
Write-Host "  AetherSynth (Windows) — GPU Cockpit + Stereo Multi-Instrument"
Write-Host "=================================================================="

Write-Host "[INFO] Compilando AetherSynth Rust DSP & GPU Cockpit..."
Push-Location $AudioDir
try {
    & $CargoBin build --release
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERRO] Falha ao compilar o motor Rust." -ForegroundColor Red
        exit $LASTEXITCODE
    }
} finally {
    Pop-Location
}

Write-Host "[INFO] Iniciando Python Vision AI Worker (headless, 640x360 @ 60 FPS)..."
$VisionProc = Start-Process -FilePath $PythonVenv -ArgumentList "`"$VisionWorker`"" -NoNewWindow -PassThru

try {
    Start-Sleep -Milliseconds 400
    Write-Host "[INFO] Abrindo AetherSynth GPU Cockpit..."
    & $RustBin
} finally {
    Write-Host ""
    Write-Host "[INFO] Encerrando Python Vision AI Worker..."
    if ($VisionProc -and -not $VisionProc.HasExited) {
        Stop-Process -Id $VisionProc.Id -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path $env:CAM_SHM_PATH) {
        Remove-Item $env:CAM_SHM_PATH -Force -ErrorAction SilentlyContinue
    }
    Write-Host "[OK] AetherSynth finalizado com sucesso."
}
