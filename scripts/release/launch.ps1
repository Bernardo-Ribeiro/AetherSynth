#Requires -Version 5.1
$ErrorActionPreference = "Stop"

$AppDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RustBin = Join-Path $AppDir "bin\audio_engine.exe"
$VenvDir = Join-Path $AppDir "vision_ai\venv"
$PythonVenv = Join-Path $VenvDir "Scripts\python.exe"
$VisionWorker = Join-Path $AppDir "vision_ai\vision_worker.py"
$ReqsFile = Join-Path $AppDir "vision_ai\requirements.txt"

if (-not (Test-Path $RustBin)) {
    Write-Host "[ERRO] Binario Rust nao encontrado em $RustBin" -ForegroundColor Red
    exit 1
}

if (-not (Test-Path $PythonVenv)) {
    Write-Host "[INFO] Primeira execucao: criando ambiente Python em vision_ai\venv..." -ForegroundColor Cyan
    $VenvCreated = $false
    if (Get-Command py -ErrorAction SilentlyContinue) {
        foreach ($ver in @("-3.11", "-3.12", "-3")) {
            try {
                & py $ver -m venv $VenvDir
                if ($LASTEXITCODE -eq 0 -and (Test-Path $PythonVenv)) {
                    $VenvCreated = $true
                    break
                }
            } catch {
                # Try next launcher version
            }
        }
    }
    if (-not $VenvCreated -and (Get-Command python -ErrorAction SilentlyContinue)) {
        & python -m venv $VenvDir
        if ($LASTEXITCODE -eq 0 -and (Test-Path $PythonVenv)) {
            $VenvCreated = $true
        }
    }
    if (-not $VenvCreated) {
        Write-Host "[ERRO] Python 3.11+ nao encontrado. Instale Python 3.11 ou 3.12 e tente novamente." -ForegroundColor Red
        exit 1
    }

    & $PythonVenv -m pip install --upgrade pip
    & $PythonVenv -m pip install -r $ReqsFile
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERRO] Falha ao instalar dependencias Python." -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

if (-not $env:CAM_SHM_PATH) {
    $env:CAM_SHM_PATH = Join-Path $env:TEMP "aethersynth_cam.shm"
}

Write-Host "=================================================================="
Write-Host "  AetherSynth (Windows) - GPU Cockpit + Stereo Multi-Instrument"
Write-Host "=================================================================="

Write-Host "[INFO] Iniciando Python Vision AI Worker (640x360 @ 60 FPS)..."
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
    Write-Host "[OK] AetherSynth finalizado."
}
