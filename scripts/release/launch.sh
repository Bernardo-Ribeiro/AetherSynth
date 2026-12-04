#!/usr/bin/env bash
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_BIN="$APP_DIR/bin/audio_engine"
VENV_DIR="$APP_DIR/vision_ai/venv"
PYTHON_VENV="$VENV_DIR/bin/python"
VISION_WORKER="$APP_DIR/vision_ai/vision_worker.py"
REQS_FILE="$APP_DIR/vision_ai/requirements.txt"
OS_NAME="$(uname -s)"

if [ ! -x "$RUST_BIN" ]; then
    echo "[ERRO] Binario Rust nao encontrado em $RUST_BIN"
    exit 1
fi

find_python() {
    for candidate in python3.11 python3.12 python3; do
        if command -v "$candidate" >/dev/null 2>&1; then
            echo "$candidate"
            return 0
        fi
    done
    return 1
}

if [ ! -x "$PYTHON_VENV" ]; then
    SYS_PYTHON="$(find_python || true)"
    if [ -z "$SYS_PYTHON" ]; then
        echo "[ERRO] Python 3.11+ nao encontrado. Instale Python 3.11 ou 3.12 e tente novamente."
        exit 1
    fi
    echo "[INFO] Primeira execucao: criando ambiente Python em vision_ai/venv com $SYS_PYTHON..."
    "$SYS_PYTHON" -m venv "$VENV_DIR"
    "$PYTHON_VENV" -m pip install --upgrade pip
    "$PYTHON_VENV" -m pip install -r "$REQS_FILE"
fi

if [ "$OS_NAME" = "Linux" ] && [ -d "/dev/shm" ]; then
    export CAM_SHM_PATH="${CAM_SHM_PATH:-/dev/shm/aethersynth_cam.shm}"
else
    export CAM_SHM_PATH="${CAM_SHM_PATH:-/tmp/aethersynth_cam.shm}"
fi

echo "=================================================================="
echo "  AetherSynth ($OS_NAME) - GPU Cockpit + Stereo Multi-Instrument"
echo "=================================================================="

echo "[INFO] Iniciando Python Vision AI Worker (640x360 @ 60 FPS)..."
"$PYTHON_VENV" "$VISION_WORKER" &
VISION_PID=$!

cleanup() {
    echo ""
    echo "[INFO] Encerrando Python Vision AI Worker (PID: $VISION_PID)..."
    kill "$VISION_PID" 2>/dev/null || true
    wait "$VISION_PID" 2>/dev/null || true
    rm -f "$CAM_SHM_PATH" 2>/dev/null || true
    echo "[OK] AetherSynth finalizado."
}
trap cleanup EXIT INT TERM

sleep 0.3

echo "[INFO] Abrindo AetherSynth GPU Cockpit..."
"$RUST_BIN"
