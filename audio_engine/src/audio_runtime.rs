use std::fmt::Write as _;
use std::net::UdpSocket;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::audio::telemetry::SharedTelemetry;
use crate::audio::{AudioProcessor, EngineEvent, LoopTimelineSnapshot};
use crate::protocol::{AudioCommand, VisionStatePacket};

pub struct SharedVisionState {
    pub latest: VisionStatePacket,
    pub last_received: Option<Instant>,
}

impl SharedVisionState {
    pub fn new() -> Self {
        Self {
            latest: VisionStatePacket::default(),
            last_received: None,
        }
    }
}

pub struct RuntimeHandles {
    pub event_tx: mpsc::Sender<EngineEvent>,
    pub telemetry: Arc<SharedTelemetry>,
    pub vision_state: Arc<Mutex<SharedVisionState>>,
    pub timeline_rx: mpsc::Receiver<LoopTimelineSnapshot>,
    pub audio_device_name: String,
    pub buffer_mode: String,
    pub _stream: Option<cpal::Stream>,
}

pub fn loop_state_str(code: u8) -> &'static str {
    match code {
        1 => "recording_base",
        2 => "playing",
        3 => "overdubbing",
        _ => "idle",
    }
}

fn build_low_latency_stream(
    device: &cpal::Device,
    default_config: &cpal::SupportedStreamConfig,
    processor: AudioProcessor,
) -> Result<(cpal::Stream, String), Box<dyn std::error::Error>> {
    let err_count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let err_fn = {
        let err_count = Arc::clone(&err_count);
        move |err| {
            let n = err_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 3 || n.is_multiple_of(200) {
                eprintln!("Erro no stream de audio (#{}): {}", n + 1, err);
            }
        }
    };
    let sample_format = default_config.sample_format();
    let channels = default_config.channels() as usize;
    let base_config = default_config.config();

    #[cfg(target_os = "linux")]
    let candidate_buffers = [
        ("Default", cpal::BufferSize::Default),
        ("Fixed(1024)", cpal::BufferSize::Fixed(1024)),
        ("Fixed(512)", cpal::BufferSize::Fixed(512)),
    ];
    #[cfg(not(target_os = "linux"))]
    let candidate_buffers = [
        ("Fixed(256)", cpal::BufferSize::Fixed(256)),
        ("Fixed(512)", cpal::BufferSize::Fixed(512)),
        ("Default", cpal::BufferSize::Default),
    ];

    let mut proc_opt = Some(processor);

    for (label, buf_size) in candidate_buffers {
        let mut cfg = base_config.clone();
        cfg.buffer_size = buf_size;

        let err_fn_clone = err_fn.clone();
        if label == "Default" {
            let mut proc = proc_opt.take().ok_or("processador de audio indisponivel")?;
            let stream = match sample_format {
                cpal::SampleFormat::F32 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [f32], _| proc.render_f32(data, channels),
                    err_fn_clone,
                    None,
                )?,
                cpal::SampleFormat::I16 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [i16], _| proc.render_i16(data, channels),
                    err_fn_clone,
                    None,
                )?,
                cpal::SampleFormat::U16 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [u16], _| proc.render_u16(data, channels),
                    err_fn_clone,
                    None,
                )?,
                other => return Err(format!("Formato de audio nao suportado: {:?}", other).into()),
            };
            return Ok((stream, label.to_string()));
        } else {
            let proc = proc_opt.take().ok_or("processador de audio indisponivel")?;
            let shared_fallback = Arc::new(Mutex::new(Some(proc)));
            let slot_cb = Arc::clone(&shared_fallback);

            let res = match sample_format {
                cpal::SampleFormat::F32 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [f32], _| {
                        if let Ok(mut guard) = slot_cb.try_lock() {
                            if let Some(ref mut p) = *guard {
                                p.render_f32(data, channels);
                            }
                        }
                    },
                    err_fn_clone,
                    None,
                ),
                cpal::SampleFormat::I16 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [i16], _| {
                        if let Ok(mut guard) = slot_cb.try_lock() {
                            if let Some(ref mut p) = *guard {
                                p.render_i16(data, channels);
                            }
                        }
                    },
                    err_fn_clone,
                    None,
                ),
                cpal::SampleFormat::U16 => device.build_output_stream(
                    &cfg,
                    move |data: &mut [u16], _| {
                        if let Ok(mut guard) = slot_cb.try_lock() {
                            if let Some(ref mut p) = *guard {
                                p.render_u16(data, channels);
                            }
                        }
                    },
                    err_fn_clone,
                    None,
                ),
                other => return Err(format!("Formato de audio nao suportado: {:?}", other).into()),
            };

            match res {
                Ok(stream) => return Ok((stream, label.to_string())),
                Err(_) => {
                    proc_opt = shared_fallback
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .take();
                }
            }
        }
    }

    Err("Falha ao criar stream de audio".into())
}

fn spawn_headless_tick(mut processor: AudioProcessor) {
    std::thread::spawn(move || {
        let mut buf = [0.0_f32; 256 * 2];
        let mut last = Instant::now();
        let mut accum_frames: f64 = 0.0;
        loop {
            let now = Instant::now();
            let dt = now.duration_since(last).as_secs_f64();
            last = now;
            // Accumulate elapsed real-time frames so headless mode keeps 48 kHz tempo
            // even on Windows where sleep granularity defaults to ~15.6 ms.
            accum_frames += dt * 48_000.0;
            let mut blocks = ((accum_frames / 256.0) as usize).clamp(1, 8);
            accum_frames = (accum_frames - (blocks * 256) as f64).max(0.0);
            while blocks > 0 {
                processor.render_f32(&mut buf, 2);
                blocks -= 1;
            }
            std::thread::sleep(Duration::from_micros(5333));
        }
    });
}

pub fn start_audio_and_udp(
    bind_addr: String,
    force_headless: bool,
) -> Result<RuntimeHandles, Box<dyn std::error::Error>> {
    let (tx, rx) = mpsc::channel::<EngineEvent>();
    let (timeline_tx, timeline_rx) = mpsc::channel::<LoopTimelineSnapshot>();
    let telemetry = Arc::new(SharedTelemetry::new());
    let vision_state = Arc::new(Mutex::new(SharedVisionState::new()));

    let mut active_stream: Option<cpal::Stream> = None;
    let mut audio_device_name = "Headless 48kHz".to_string();
    let mut buffer_mode = "Software".to_string();

    if !force_headless {
        let host = cpal::default_host();
        if let Some(device) = host.default_output_device() {
            if let Ok(default_config) = device.default_output_config() {
                let sample_rate = default_config.sample_rate().0 as f32;
                let channels = default_config.channels() as usize;
                audio_device_name = device.name().unwrap_or_else(|_| "Audio".into());
                println!(
                    "Dispositivo: {} ({} Hz, {} canais, {:?})",
                    audio_device_name,
                    sample_rate,
                    channels,
                    default_config.sample_format()
                );

                let processor = AudioProcessor::new(
                    sample_rate,
                    rx,
                    Arc::clone(&telemetry),
                    Some(timeline_tx),
                );
                let (stream, buf_mode) =
                    build_low_latency_stream(&device, &default_config, processor)?;
                stream.play()?;
                buffer_mode = buf_mode;
                println!("Stream stereo iniciado (buffer: {}, lock-free)!", buffer_mode);
                active_stream = Some(stream);
            } else {
                println!("[AVISO] Configuracao de saida indisponivel; executando headless.");
                spawn_headless_tick(AudioProcessor::new(
                    48_000.0,
                    rx,
                    Arc::clone(&telemetry),
                    Some(timeline_tx),
                ));
            }
        } else {
            println!("[AVISO] Nenhum dispositivo de audio detectado; executando headless.");
            spawn_headless_tick(AudioProcessor::new(
                48_000.0,
                rx,
                Arc::clone(&telemetry),
                Some(timeline_tx),
            ));
        }
    } else {
        println!("[INFO] HEADLESS_AUDIO=1 ativo (48000 Hz software tick).");
        spawn_headless_tick(AudioProcessor::new(
            48_000.0,
            rx,
            Arc::clone(&telemetry),
            Some(timeline_tx),
        ));
    }

    let socket = UdpSocket::bind(&bind_addr)?;
    println!("Ouvindo comandos UDP em {}", bind_addr);

    let tx_udp = tx.clone();
    let tel_udp = Arc::clone(&telemetry);
    let vis_udp = Arc::clone(&vision_state);

    std::thread::spawn(move || {
        let mut buf = vec![0u8; 16384];
        let mut pong_buf = String::with_capacity(192);
        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, src)) => {
                    let msg = match std::str::from_utf8(&buf[..size]) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    match serde_json::from_str::<AudioCommand>(msg) {
                        Ok(cmd) => match cmd {
                            AudioCommand::NoteOn { note, velocity } => {
                                let _ = tx_udp.send(EngineEvent::NoteOn { note, velocity });
                            }
                            AudioCommand::NoteOff { note } => {
                                let _ = tx_udp.send(EngineEvent::NoteOff { note });
                            }
                            AudioCommand::ChordOn {
                                root,
                                quality,
                                notes,
                                velocity,
                            } => {
                                let q = match quality.to_lowercase().as_str() {
                                    "minor" | "m" | "1" => 1,
                                    _ => 0,
                                };
                                let _ = tx_udp.send(EngineEvent::ChordOn {
                                    root,
                                    quality: q,
                                    notes,
                                    velocity,
                                });
                            }
                            AudioCommand::ChordOff => {
                                let _ = tx_udp.send(EngineEvent::ChordOff);
                            }
                            AudioCommand::Pulse { velocity } => {
                                let _ = tx_udp.send(EngineEvent::Pulse { velocity });
                            }
                            AudioCommand::LoopToggle => {
                                let _ = tx_udp.send(EngineEvent::LoopToggle);
                            }
                            AudioCommand::LoopClear => {
                                let _ = tx_udp.send(EngineEvent::LoopClear);
                            }
                            AudioCommand::AllNotesOff => {
                                let _ = tx_udp.send(EngineEvent::AllNotesOff);
                            }
                            AudioCommand::Modulate {
                                cutoff,
                                pitch_bend,
                                volume,
                                resonance,
                                bpm,
                                morph,
                                reverb_mix,
                                delay_mix,
                            } => {
                                if let Some(c) = cutoff {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.cutoff_bits,
                                        c.clamp(0.0, 1.0),
                                    );
                                }
                                if let Some(pb) = pitch_bend {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.pitch_bend_bits,
                                        pb.clamp(-12.0, 12.0),
                                    );
                                }
                                if let Some(v) = volume {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.volume_bits,
                                        v.clamp(0.0, 1.2),
                                    );
                                }
                                if let Some(r) = resonance {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.resonance_bits,
                                        r.clamp(0.0, 0.92),
                                    );
                                }
                                if let Some(b) = bpm {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.bpm_bits,
                                        b.clamp(40.0, 220.0),
                                    );
                                }
                                if let Some(m) = morph {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.morph_bits,
                                        m.clamp(0.0, 1.0),
                                    );
                                }
                                if let Some(rv) = reverb_mix {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.reverb_mix_bits,
                                        rv.clamp(0.0, 0.75),
                                    );
                                }
                                if let Some(dl) = delay_mix {
                                    SharedTelemetry::store_f32(
                                        &tel_udp.delay_mix_bits,
                                        dl.clamp(0.0, 0.75),
                                    );
                                }
                            }
                            AudioCommand::SetWaveform { waveform } => {
                                let wf = Waveform::from_str(&waveform);
                                let _ = tx_udp.send(EngineEvent::SetWaveform { waveform: wf });
                            }
                            AudioCommand::SetInstrument { slot, instrument } => {
                                let inst = InstrumentId::from_str(&instrument);
                                if slot.eq_ignore_ascii_case("chord") {
                                    let _ = tx_udp.send(EngineEvent::SetChordInstrument {
                                        instrument: inst,
                                    });
                                } else {
                                    let _ = tx_udp.send(EngineEvent::SetLiveInstrument {
                                        instrument: inst,
                                    });
                                }
                            }
                            AudioCommand::VisionState(packet) => {
                                if let Ok(mut guard) = vis_udp.lock() {
                                    guard.latest = *packet;
                                    guard.last_received = Some(Instant::now());
                                }
                            }
                            AudioCommand::Ping => {
                                let lstate =
                                    loop_state_str(tel_udp.loop_state.load(Ordering::Relaxed));
                                let bpm = SharedTelemetry::load_f32(&tel_udp.bpm_bits);
                                let beat_pos = SharedTelemetry::load_f32(&tel_udp.beat_pos_bits);
                                let loop_len = SharedTelemetry::load_f32(&tel_udp.loop_len_bits);
                                let root = tel_udp.active_chord_root.load(Ordering::Relaxed);
                                let qual = tel_udp.active_chord_quality.load(Ordering::Relaxed);
                                pong_buf.clear();
                                let _ = write!(
                                    &mut pong_buf,
                                    "{{\"status\":\"pong\",\"loop_state\":\"{}\",\"bpm\":{:.2},\"beat_pos\":{:.3},\"loop_len_beats\":{:.2},\"active_chord_root\":{},\"active_chord_quality\":{}}}",
                                    lstate, bpm, beat_pos, loop_len, root, qual
                                );
                                let _ = socket.send_to(pong_buf.as_bytes(), src);
                            }
                        },
                        Err(e) => {
                            eprintln!("Erro JSON UDP: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Erro socket UDP: {}", e);
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    });

    Ok(RuntimeHandles {
        event_tx: tx,
        telemetry,
        vision_state,
        timeline_rx,
        audio_device_name,
        buffer_mode,
        _stream: active_stream,
    })
}
