mod audio;
mod audio_runtime;
mod game;
mod protocol;
mod ui;

use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bind_addr =
        std::env::var("AUDIO_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8765".to_string());
    let vision_ctrl_addr =
        std::env::var("VISION_CTRL_ADDR").unwrap_or_else(|_| "127.0.0.1:8766".to_string());
    let force_headless = std::env::var("HEADLESS_AUDIO").ok().as_deref() == Some("1")
        || std::env::args().any(|a| a == "--headless");

    println!("===========================================================");
    println!("  AetherSynth — Stereo Multi-Instrument DSP & GPU Cockpit");
    println!("===========================================================");

    let handles = audio_runtime::start_audio_and_udp(bind_addr, force_headless)?;

    if force_headless {
        println!("[INFO] Modo headless ativo (sem janela GPU).");
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    } else {
        ui::run_gpu_app(handles, vision_ctrl_addr)?;
    }

    Ok(())
}
