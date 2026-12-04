#!/usr/bin/env bash
set -euo pipefail

# Diretório base do projeto
PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUST_BIN="$PROJECT_DIR/audio_engine/target/release/audio_engine"
PYTHON_VENV="$PROJECT_DIR/vision_ai/venv/bin/python"
VISION_WORKER="$PROJECT_DIR/vision_ai/vision_worker.py"

CARGO_BIN="$(command -v cargo || echo "$HOME/.cargo/bin/cargo")"

echo "=================================================================="
echo "  AetherSynth — GPU Stage Cockpit + Stereo Multi-Instrument DSP"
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
    rm -f /dev/shm/aethersynth_cam.shm /tmp/aethersynth_cam.shm 2>/dev/null || true
    echo "[OK] AetherSynth finalizado com sucesso."
}
trap cleanup EXIT INT TERM

sleep 0.3

# 3. Inicia o app nativo Rust GPU em primeiro plano
echo "[INFO] Abrindo AetherSynth GPU Cockpit (resolucao nativa da tela)..."
"$RUST_BIN"
