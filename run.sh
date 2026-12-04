#!/usr/bin/env bash
set -euo pipefail

# Diretório base do projeto (Linux & macOS)
PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_BIN="$PROJECT_DIR/audio_engine/target/release/audio_engine"
PYTHON_VENV="$PROJECT_DIR/vision_ai/venv/bin/python"
VISION_WORKER="$PROJECT_DIR/vision_ai/vision_worker.py"

CARGO_BIN="$(command -v cargo || echo "$HOME/.cargo/bin/cargo")"
OS_NAME="$(uname -s)"

if [ ! -x "$CARGO_BIN" ]; then
    echo "[ERRO] Cargo/Rust nao encontrado. Instale via https://rustup.rs"
    exit 1
fi

if [ ! -x "$PYTHON_VENV" ]; then
    echo "[ERRO] Ambiente virtual Python nao encontrado em vision_ai/venv."
    echo "       Crie com Python 3.11 ou 3.12:"
    echo "         python3.11 -m venv vision_ai/venv"
    echo "         vision_ai/venv/bin/pip install -r vision_ai/requirements.txt"
    exit 1
fi

# Define caminho consistente de memoria compartilhada (Linux /dev/shm vs macOS /tmp)
if [ "$OS_NAME" = "Linux" ] && [ -d "/dev/shm" ]; then
    export CAM_SHM_PATH="${CAM_SHM_PATH:-/dev/shm/aethersynth_cam.shm}"
else
    export CAM_SHM_PATH="${CAM_SHM_PATH:-/tmp/aethersynth_cam.shm}"
fi

echo "=================================================================="
echo "  AetherSynth ($OS_NAME) — GPU Cockpit + Stereo Multi-Instrument"
echo "=================================================================="

# 1. Compila o app Rust (Áudio Lock-Free Estéreo + UI GPU egui/eframe)
echo "[INFO] Compilando AetherSynth Rust DSP & GPU Cockpit..."
if ! (cd "$PROJECT_DIR/audio_engine" && "$CARGO_BIN" build --release); then
    echo "[ERRO] Nao foi possivel compilar o motor Rust."
    exit 1
fi

# 2. Inicia o Python Vision AI Worker em modo headless (camera 640x360 -> shm GPU)
echo "[INFO] Iniciando Python Vision AI Worker (headless, 640x360 @ 60 FPS)..."
"$PYTHON_VENV" "$VISION_WORKER" &
VISION_PID=$!

cleanup() {
    echo ""
    echo "[INFO] Encerrando Python Vision AI Worker (PID: $VISION_PID)..."
    kill "$VISION_PID" 2>/dev/null || true
    wait "$VISION_PID" 2>/dev/null || true
    rm -f "$CAM_SHM_PATH" 2>/dev/null || true
    echo "[OK] AetherSynth finalizado com sucesso."
}
trap cleanup EXIT INT TERM

sleep 0.3

# 3. Inicia o app nativo Rust GPU em primeiro plano
echo "[INFO] Abrindo AetherSynth GPU Cockpit (resolucao nativa da tela)..."
"$RUST_BIN"
