<p align="center">
  <img src="assets/logo-primary.svg" alt="AetherSynth Logo" width="800">
</p>

# AetherSynth

> **Instrumento Musical Digital de Palco — GPU Stage Cockpit, Motor Estéreo Multi-Instrumento, Loop Session & IA Harmônica em Tempo Real**

---

## Visão Geral

O **AetherSynth** transforma uma webcam comum em um instrumento digital de performance de baixíssima latência, rodando com **interface nativa em Rust acelerada por GPU (`eframe`/`egui`)** na resolução real do monitor (1080p / 1440p / 4K / Retina), **motor DSP estéreo lock-free** e **worker de Visão & IA headless em Python** (`640×360 @ 60 FPS`).

### Pilares do Sistema

1. **Interface GPU Estilo J.A.R.V.I.S. (`audio_engine/src/ui/`):**
   - Câmera central 16:9 escalada pela GPU com cantoneiras ópticas, pads melódicos holográficos e esqueleto vetorial nítido na resolução da tela.
   - **Painéis laterais recuáveis pelo mouse** (ou tecla `Tab`): *Expressão & Efeitos* à esquerda e *Rack de Instrumentos + VU Meters + Osciloscópio A-Wave ao vivo* à direita.
2. **Motor de Áudio Estéreo Multi-Instrumento (`audio_engine/src/audio/`):**
   - **5 instrumentos pré-alocados** com troca preservando a cauda (*tail-preserving*) e seleção independente para **Base/Acordes** e **Live/Melodia**: *Ambient Pad*, *Electric Piano (Rhodes FM)*, *Synth Bass (mono/legato/glide)*, *Ambient Pluck (Karplus-Strong)* e *Classic Synth (Saw/Sine/Square/Triangle)*.
   - **Efeitos estéreo + Gesture Morphing:** filtro SVF estéreo, chorus LFO, delay ping-pong sincronizado ao BPM, reverb algorítmico estéreo e morphing contínuo em direção ao *Ambient Pad*.
   - **Looper `sample-accurate`:** quantização proporcional em múltiplos de 4 batidas, overdub melódico e *time-stretch* de BPM sem alterar a afinação.
3. **Inteligência Artificial em Tempo Real (`vision_ai/`):**
   - **Rede Neural MLP (`30 -> 64 -> 32 -> 8`) Invariante à Rotação 3D (`vision_ai/gestures.py`)** + calibração *few-shot* ao vivo.
   - **Detector de Tom e Escala (`vision_ai/harmony_ai.py`):** perfis de Krumhansl-Kessler + verossimilhança diatônica (com toggle *Free Play* cromático).
   - **Pulso Rítmico Cinemático & Filtro 1€ (`vision_ai/tracker.py`, `vision_ai/rhythm.py`):** captura assíncrona + tap-tempo no ar.

---

## Arquitetura Multiplataforma (Linux • macOS • Windows)

```
 Webcam (640×360 @ 60 FPS) ──> Python Vision Worker (MediaPipe + 1€ + MLP + Harmony AI)
                                      │                                  │
                         mmap (/dev/shm ou TEMP)                UDP 127.0.0.1:8765/8766
                                      ▼                                  ▼
  Monitor (GPU Nativa) <── Rust eframe/egui Cockpit <──> Lock-Free Stereo DSP (cpal) ──> Áudio
```

Uma única branch (`master`) compila nativamente para:
- **Linux** (ALSA/PipeWire + Wayland/X11 + V4L2 + `/dev/shm`)
- **macOS Apple Silicon / Intel** (CoreAudio + OpenGL/Retina + AVFoundation + `/tmp`)
- **Windows 10/11** (WASAPI + OpenGL + DirectShow/MSMF + `%TEMP%`)

---

## Como Instalar e Executar

### Pré-requisitos (todos os sistemas)
- **Rust** (`cargo` / `rustc` via [rustup.rs](https://rustup.rs))
- **Python 3.11 ou 3.12** *(recomendado pela compatibilidade oficial dos wheels do MediaPipe)*

### Linux
```bash
# Dependências de áudio/vídeo (Ubuntu/Debian):
# sudo apt install libasound2-dev libgl1-mesa-dev libxkbcommon-dev libwayland-dev pkg-config

python3.11 -m venv vision_ai/venv
vision_ai/venv/bin/pip install -r vision_ai/requirements.txt
./run.sh
```

### macOS (MacBook Pro Apple Silicon M1/M2/M3/M4 ou Intel)
```bash
xcode-select --install   # caso ainda não tenha as ferramentas de compilação
python3.11 -m venv vision_ai/venv
vision_ai/venv/bin/pip install -r vision_ai/requirements.txt
./run.sh
```
> Na primeira execução, autorize o acesso à câmera para o seu terminal em *Ajustes do Sistema → Privacidade e Segurança → Câmera*.

### Windows 10 / 11 (PowerShell)
```powershell
py -3.11 -m venv vision_ai\venv
vision_ai\venv\Scripts\pip install -r vision_ai\requirements.txt
.\run.ps1
```
*(Ou clique duas vezes em `run.bat` após criar o `venv`.)*

---

## Testes Automatizados

```bash
# Testes unitários do motor DSP estéreo em Rust
cargo test --manifest-path audio_engine/Cargo.toml

# Testes de IA, memória compartilhada e integração UDP com o binário Rust
./vision_ai/venv/bin/python -m unittest discover -s vision_ai/tests -v
```
