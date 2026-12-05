pub mod camera_feed;
pub mod logo;
pub mod mozzi3d;
pub mod screens;
pub mod shapes;
pub mod theme;
pub mod widgets;

use std::net::UdpSocket;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::audio::telemetry::{SharedTelemetry, SCOPE_LEN};
use crate::audio::EngineEvent;
use crate::audio_runtime::RuntimeHandles;
use crate::game::profile::{
    AchievementId, LessonCompletion, LessonRewardSummary, PlayerProfile, ProfileStore,
};
use crate::protocol::{VisionControlCmd, VisionStatePacket};
use camera_feed::CameraTextureFeed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    MainMenu,
    Academy,
    Profile,
    HowToPlay,
    Calibration,
    Settings,
    Stage,
}

impl AppScreen {
    pub fn as_worker_str(self) -> &'static str {
        match self {
            AppScreen::MainMenu | AppScreen::Academy | AppScreen::Profile => "MAIN_MENU",
            AppScreen::HowToPlay => "HOW_TO_PLAY",
            AppScreen::Calibration => "CALIBRATION",
            AppScreen::Settings => "SETTINGS",
            AppScreen::Stage => "STAGE",
        }
    }
}

pub struct PanelState {
    pub left_open: bool,
    pub right_open: bool,
}

pub struct UiSnapshot {
    pub time_sec: f32,
    pub ui_fps: f32,
    pub vision_online: bool,
    pub vision: VisionStatePacket,
    pub audio_device_name: String,
    pub buffer_mode: String,
    pub profile: PlayerProfile,
    pub active_reward: Option<LessonRewardSummary>,

    // Direct lock-free Rust audio telemetry
    pub cutoff: f32,
    pub pitch_bend: f32,
    pub volume: f32,
    pub resonance: f32,
    pub bpm: f32,
    pub morph: f32,
    pub reverb_mix: f32,
    pub delay_mix: f32,
    pub beat_pos: f32,
    pub loop_len_beats: f32,
    pub loop_state: u8,
    pub peak_l: f32,
    pub peak_r: f32,
    pub master_energy: f32,
    pub level_chord: f32,
    pub level_melody: f32,
    pub level_live: f32,
    pub active_voices: u8,
    pub chord_instrument: InstrumentId,
    pub live_instrument: InstrumentId,
    pub classic_waveform: Waveform,
    pub scope: [f32; SCOPE_LEN],
    pub rust_loop_chords: Vec<(f32, f32, u8, u8)>,
}

pub enum AppAction {
    SetScreen(AppScreen),
    SetRightMode(String),
    SetFreePlay(bool),
    CycleScale,
    LoopToggle,
    LoopClear,
    AllNotesOff,
    TrainingToggle,
    TrainingStart(String),
    TrainingNext,
    TrainingStop,
    DismissReward,
    SetPlayerName(String),
    CalSelect(usize),
    CalOrient(String),
    CalRecord,
    CalTrain,
    CalReset,
    SetCamera(usize),
    RefreshCameras,
    SetLiveInstrument(InstrumentId),
    SetChordInstrument(InstrumentId),
    SetWaveform(Waveform),
    SetCutoff(f32),
    SetResonance(f32),
    SetMorph(f32),
    SetReverbMix(f32),
    SetDelayMix(f32),
    SetVolume(f32),
    AuditionNote(u8),
    AuditionChord,
    Quit,
}

struct AuditionRelease {
    deadline: Instant,
    is_chord: bool,
    note: u8,
}

struct AetherSynthApp {
    handles: RuntimeHandles,
    ctrl_sock: Option<UdpSocket>,
    vision_ctrl_addr: String,
    camera_feed: CameraTextureFeed,
    profile_store: ProfileStore,
    screen: AppScreen,
    panels: PanelState,
    selected_lesson_id: String,
    player_name_draft: String,
    active_reward: Option<LessonRewardSummary>,
    last_completion_seq: u32,
    prev_loop_state: u8,
    started_at: Instant,
    last_frame_at: Instant,
    ui_fps: f32,
    rust_loop_chords: Vec<(f32, f32, u8, u8)>,
    pending_releases: Vec<AuditionRelease>,
    last_screen_sync: Instant,
}

impl AetherSynthApp {
    fn new(handles: RuntimeHandles, vision_ctrl_addr: String) -> Self {
        let ctrl_sock = match UdpSocket::bind("127.0.0.1:0") {
            Ok(sock) => {
                if let Err(e) = sock.set_nonblocking(true) {
                    eprintln!("Falha ao configurar socket UDP de controle: {}", e);
                }
                Some(sock)
            }
            Err(e) => {
                eprintln!("Falha ao abrir socket UDP de controle: {}", e);
                None
            }
        };
        let profile_store = ProfileStore::load_default();
        let player_name_draft = profile_store.profile.player_name.clone();
        let now = Instant::now();
        let app = Self {
            handles,
            ctrl_sock,
            vision_ctrl_addr,
            camera_feed: CameraTextureFeed::new(),
            profile_store,
            screen: AppScreen::MainMenu,
            panels: PanelState {
                left_open: true,
                right_open: true,
            },
            selected_lesson_id: "ch1_l1".to_string(),
            player_name_draft,
            active_reward: None,
            last_completion_seq: 0,
            prev_loop_state: 0,
            started_at: now,
            last_frame_at: now,
            ui_fps: 60.0,
            rust_loop_chords: Vec::new(),
            pending_releases: Vec::new(),
            last_screen_sync: now - Duration::from_secs(2),
        };
        app.send_vision_cmd(&VisionControlCmd::SetScreen {
            screen: "MAIN_MENU".to_string(),
        });
        app.send_vision_cmd(&VisionControlCmd::SetCamera {
            index: app.profile_store.profile.camera_index,
        });
        app
    }

    fn send_vision_cmd(&self, cmd: &VisionControlCmd) {
        if let Some(sock) = &self.ctrl_sock {
            if let Ok(json) = serde_json::to_vec(cmd) {
                let _ = sock.send_to(&json, &self.vision_ctrl_addr);
            }
        }
    }

    fn build_snapshot(&mut self) -> UiSnapshot {
        let now = Instant::now();
        let dt = (now - self.last_frame_at).as_secs_f32().max(1e-4);
        self.last_frame_at = now;
        self.ui_fps = self.ui_fps * 0.90 + (1.0 / dt) * 0.10;

        while let Ok(snap) = self.handles.timeline_rx.try_recv() {
            self.rust_loop_chords = snap.chords;
        }

        let (vision, vision_online) = match self.handles.vision_state.lock() {
            Ok(guard) => {
                let online = guard
                    .last_received
                    .map(|t| t.elapsed() < Duration::from_secs(2))
                    .unwrap_or(false);
                (guard.latest.clone(), online)
            }
            Err(_) => (VisionStatePacket::default(), false),
        };

        // Detect newly completed Academy Lesson / Song and award XP + Achievements + Leaderboard!
        if vision.training.completion_seq > self.last_completion_seq {
            self.last_completion_seq = vision.training.completion_seq;
            let tr = &vision.training;
            let rew = self.profile_store.profile.record_lesson_completion(LessonCompletion {
                lesson_id: &tr.lesson_id,
                lesson_title: &tr.lesson_title,
                score: tr.score.max(0) as u32,
                accuracy: tr.accuracy.max(0) as u32,
                max_streak: tr.max_streak.max(0) as u32,
                chords_hit: tr.chords_hit.max(0) as u32,
                hit_minor: tr.hit_minor,
                hit_accidental: tr.hit_accidental,
            });
            self.profile_store.save();
            self.active_reward = Some(rew);
        }

        let tel = &self.handles.telemetry;
        let loop_state = tel.loop_state.load(Ordering::Relaxed);
        if self.prev_loop_state == 1
            && loop_state == 2
            && self
                .profile_store
                .profile
                .unlock_achievement(AchievementId::LoopMaster)
        {
            self.profile_store.save();
        }
        self.prev_loop_state = loop_state;

        let peak_l = SharedTelemetry::load_f32(&tel.peak_l_bits);
        let peak_r = SharedTelemetry::load_f32(&tel.peak_r_bits);
        let mut scope = [0.0_f32; SCOPE_LEN];
        tel.read_scope(&mut scope);

        UiSnapshot {
            time_sec: self.started_at.elapsed().as_secs_f32(),
            ui_fps: self.ui_fps,
            vision_online,
            vision,
            audio_device_name: self.handles.audio_device_name.clone(),
            buffer_mode: self.handles.buffer_mode.clone(),
            profile: self.profile_store.profile.clone(),
            active_reward: self.active_reward.clone(),
            cutoff: SharedTelemetry::load_f32(&tel.cutoff_bits),
            pitch_bend: SharedTelemetry::load_f32(&tel.pitch_bend_bits),
            volume: SharedTelemetry::load_f32(&tel.volume_bits),
            resonance: SharedTelemetry::load_f32(&tel.resonance_bits),
            bpm: SharedTelemetry::load_f32(&tel.bpm_bits),
            morph: SharedTelemetry::load_f32(&tel.morph_bits),
            reverb_mix: SharedTelemetry::load_f32(&tel.reverb_mix_bits),
            delay_mix: SharedTelemetry::load_f32(&tel.delay_mix_bits),
            beat_pos: SharedTelemetry::load_f32(&tel.beat_pos_bits),
            loop_len_beats: SharedTelemetry::load_f32(&tel.loop_len_bits),
            loop_state,
            peak_l,
            peak_r,
            master_energy: peak_l.max(peak_r),
            level_chord: SharedTelemetry::load_f32(&tel.level_chord_bits),
            level_melody: SharedTelemetry::load_f32(&tel.level_melody_bits),
            level_live: SharedTelemetry::load_f32(&tel.level_live_bits),
            active_voices: tel.active_voices.load(Ordering::Relaxed),
            chord_instrument: InstrumentId::from_u8(tel.chord_instrument.load(Ordering::Relaxed)),
            live_instrument: InstrumentId::from_u8(tel.live_instrument.load(Ordering::Relaxed)),
            classic_waveform: Waveform::from_u8(tel.classic_waveform.load(Ordering::Relaxed)),
            scope,
            rust_loop_chords: self.rust_loop_chords.clone(),
        }
    }

    fn process_pending_auditions(&mut self) {
        let now = Instant::now();
        let mut remaining = Vec::new();
        for item in self.pending_releases.drain(..) {
            if now >= item.deadline {
                if item.is_chord {
                    let _ = self.handles.event_tx.send(EngineEvent::ChordOff);
                } else {
                    let _ = self
                        .handles
                        .event_tx
                        .send(EngineEvent::NoteOff { note: item.note });
                }
            } else {
                remaining.push(item);
            }
        }
        self.pending_releases = remaining;
    }

    fn handle_actions(&mut self, ctx: &egui::Context, actions: Vec<AppAction>) {
        let tel = &self.handles.telemetry;
        for act in actions {
            match act {
                AppAction::SetScreen(scr) => {
                    self.screen = scr;
                    self.active_reward = None;
                    self.send_vision_cmd(&VisionControlCmd::SetScreen {
                        screen: scr.as_worker_str().to_string(),
                    });
                    if matches!(
                        scr,
                        AppScreen::MainMenu | AppScreen::Academy | AppScreen::Profile | AppScreen::Settings
                    ) {
                        let _ = self.handles.event_tx.send(EngineEvent::AllNotesOff);
                    }
                    if scr == AppScreen::Settings {
                        self.send_vision_cmd(&VisionControlCmd::RefreshCameras);
                    }
                }
                AppAction::SetRightMode(mode) => {
                    self.send_vision_cmd(&VisionControlCmd::SetRightMode { mode });
                }
                AppAction::SetFreePlay(enabled) => {
                    self.send_vision_cmd(&VisionControlCmd::SetFreePlay { enabled });
                }
                AppAction::CycleScale => {
                    self.send_vision_cmd(&VisionControlCmd::CycleScale);
                }
                AppAction::LoopToggle => {
                    self.send_vision_cmd(&VisionControlCmd::LoopToggle);
                }
                AppAction::LoopClear => {
                    self.send_vision_cmd(&VisionControlCmd::LoopClear);
                }
                AppAction::AllNotesOff => {
                    let _ = self.handles.event_tx.send(EngineEvent::AllNotesOff);
                }
                AppAction::TrainingToggle => {
                    self.panels.left_open = true;
                    self.active_reward = None;
                    self.send_vision_cmd(&VisionControlCmd::TrainingToggle);
                }
                AppAction::TrainingStart(lesson_id) => {
                    self.panels.left_open = true;
                    self.active_reward = None;
                    self.selected_lesson_id = lesson_id.clone();
                    self.send_vision_cmd(&VisionControlCmd::TrainingStart { lesson_id });
                }
                AppAction::TrainingNext => {
                    self.active_reward = None;
                    self.send_vision_cmd(&VisionControlCmd::TrainingNext);
                }
                AppAction::TrainingStop => {
                    self.active_reward = None;
                    self.send_vision_cmd(&VisionControlCmd::TrainingStop);
                }
                AppAction::DismissReward => {
                    self.active_reward = None;
                }
                AppAction::SetPlayerName(name) => {
                    self.profile_store.profile.player_name = name.clone();
                    self.player_name_draft = name;
                    self.profile_store.save();
                }
                AppAction::CalSelect(cls) => {
                    self.send_vision_cmd(&VisionControlCmd::CalSelect { cls });
                }
                AppAction::CalOrient(orient) => {
                    self.send_vision_cmd(&VisionControlCmd::CalOrient { orient });
                }
                AppAction::CalRecord => {
                    self.send_vision_cmd(&VisionControlCmd::CalRecord);
                }
                AppAction::CalTrain => {
                    self.send_vision_cmd(&VisionControlCmd::CalTrain);
                    if self
                        .profile_store
                        .profile
                        .unlock_achievement(AchievementId::NeuralCalibrator)
                    {
                        self.profile_store.save();
                    }
                }
                AppAction::CalReset => {
                    self.send_vision_cmd(&VisionControlCmd::CalReset);
                }
                AppAction::SetCamera(index) => {
                    self.profile_store.profile.camera_index = index;
                    self.profile_store.save();
                    self.send_vision_cmd(&VisionControlCmd::SetCamera { index });
                }
                AppAction::RefreshCameras => {
                    self.send_vision_cmd(&VisionControlCmd::RefreshCameras);
                }
                AppAction::SetLiveInstrument(inst) => {
                    let _ = self
                        .handles
                        .event_tx
                        .send(EngineEvent::SetLiveInstrument { instrument: inst });
                }
                AppAction::SetChordInstrument(inst) => {
                    let _ = self
                        .handles
                        .event_tx
                        .send(EngineEvent::SetChordInstrument { instrument: inst });
                }
                AppAction::SetWaveform(wf) => {
                    let _ = self
                        .handles
                        .event_tx
                        .send(EngineEvent::SetWaveform { waveform: wf });
                }
                AppAction::SetCutoff(v) => {
                    SharedTelemetry::store_f32(&tel.cutoff_bits, v.clamp(0.0, 1.0));
                }
                AppAction::SetResonance(v) => {
                    SharedTelemetry::store_f32(&tel.resonance_bits, v.clamp(0.0, 0.92));
                }
                AppAction::SetMorph(v) => {
                    SharedTelemetry::store_f32(&tel.morph_bits, v.clamp(0.0, 1.0));
                }
                AppAction::SetReverbMix(v) => {
                    SharedTelemetry::store_f32(&tel.reverb_mix_bits, v.clamp(0.0, 0.75));
                }
                AppAction::SetDelayMix(v) => {
                    SharedTelemetry::store_f32(&tel.delay_mix_bits, v.clamp(0.0, 0.75));
                }
                AppAction::SetVolume(v) => {
                    SharedTelemetry::store_f32(&tel.volume_bits, v.clamp(0.0, 1.2));
                }
                AppAction::AuditionNote(note) => {
                    let _ = self
                        .handles
                        .event_tx
                        .send(EngineEvent::NoteOn { note, velocity: 0.88 });
                    self.pending_releases.push(AuditionRelease {
                        deadline: Instant::now() + Duration::from_millis(420),
                        is_chord: false,
                        note,
                    });
                }
                AppAction::AuditionChord => {
                    let _ = self.handles.event_tx.send(EngineEvent::ChordOn {
                        root: 0,
                        quality: 0,
                        notes: vec![48, 60, 64, 67],
                        velocity: 0.85,
                    });
                    self.pending_releases.push(AuditionRelease {
                        deadline: Instant::now() + Duration::from_millis(700),
                        is_chord: true,
                        note: 0,
                    });
                }
                AppAction::Quit => {
                    let _ = self.handles.event_tx.send(EngineEvent::AllNotesOff);
                    self.profile_store.save();
                    self.send_vision_cmd(&VisionControlCmd::Shutdown);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn handle_keyboard_shortcuts(
        &mut self,
        ctx: &egui::Context,
        snap: &UiSnapshot,
        actions: &mut Vec<AppAction>,
    ) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                if self.active_reward.is_some() {
                    actions.push(AppAction::DismissReward);
                } else if self.screen != AppScreen::MainMenu {
                    actions.push(AppAction::SetScreen(AppScreen::MainMenu));
                }
            }
            if self.screen == AppScreen::Stage {
                if i.key_pressed(egui::Key::Space) {
                    actions.push(AppAction::LoopToggle);
                }
                if i.key_pressed(egui::Key::C) {
                    actions.push(AppAction::LoopClear);
                }
                if i.key_pressed(egui::Key::M) {
                    let next = if snap.vision.right_mode == "MELODY" {
                        "CHORD"
                    } else {
                        "MELODY"
                    };
                    actions.push(AppAction::SetRightMode(next.to_string()));
                }
                if i.key_pressed(egui::Key::G) {
                    actions.push(AppAction::TrainingToggle);
                }
                if i.key_pressed(egui::Key::K) {
                    actions.push(AppAction::SetScreen(AppScreen::Calibration));
                }
                if i.key_pressed(egui::Key::R) {
                    actions.push(AppAction::AllNotesOff);
                }
                if i.key_pressed(egui::Key::F) {
                    actions.push(AppAction::SetFreePlay(!snap.vision.free_play));
                }
                if i.key_pressed(egui::Key::Tab) {
                    let both_closed = !self.panels.left_open && !self.panels.right_open;
                    self.panels.left_open = both_closed;
                    self.panels.right_open = both_closed;
                }
            }
        });
    }
}

impl eframe::App for AetherSynthApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_pending_auditions();

        if self.last_screen_sync.elapsed() >= Duration::from_secs(1) {
            self.send_vision_cmd(&VisionControlCmd::SetScreen {
                screen: self.screen.as_worker_str().to_string(),
            });
            self.last_screen_sync = Instant::now();
        }

        if matches!(
            self.screen,
            AppScreen::Stage | AppScreen::Calibration | AppScreen::Settings
        ) {
            self.camera_feed.poll_and_upload(ctx);
        }

        let snap = self.build_snapshot();
        let mut actions = Vec::new();
        self.handle_keyboard_shortcuts(ctx, &snap, &mut actions);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG_VOID))
            .show(ctx, |ui| match self.screen {
                AppScreen::MainMenu => screens::menu::draw_main_menu(ui, &snap, &mut actions),
                AppScreen::Academy => screens::academy::draw_academy(
                    ui,
                    &snap,
                    &mut self.selected_lesson_id,
                    &mut actions,
                ),
                AppScreen::Profile => screens::profile::draw_profile_screen(
                    ui,
                    &snap,
                    &mut self.player_name_draft,
                    &mut actions,
                ),
                AppScreen::HowToPlay => {
                    screens::how_to_play::draw_how_to_play(ui, &snap, &mut actions)
                }
                AppScreen::Calibration => screens::calibration::draw_calibration(
                    ui,
                    &snap,
                    &self.camera_feed,
                    &mut actions,
                ),
                AppScreen::Settings => screens::settings::draw_settings(
                    ui,
                    &snap,
                    &self.camera_feed,
                    &mut actions,
                ),
                AppScreen::Stage => screens::stage::draw_stage(
                    ui,
                    &snap,
                    &self.camera_feed,
                    &mut self.panels,
                    &mut actions,
                ),
            });

        self.handle_actions(ctx, actions);
        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.handles.event_tx.send(EngineEvent::AllNotesOff);
        self.profile_store.save();
        self.send_vision_cmd(&VisionControlCmd::Shutdown);
    }
}

pub fn run_gpu_app(
    handles: RuntimeHandles,
    vision_ctrl_addr: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AetherSynth — Holographic Gestural Instrument & Mozzi Academy")
            .with_inner_size([1366.0, 820.0])
            .with_min_inner_size([960.0, 620.0]),
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "AetherSynth",
        options,
        Box::new(move |cc| {
            theme::apply_obsidian_theme(&cc.egui_ctx);
            Ok(Box::new(AetherSynthApp::new(handles, vision_ctrl_addr)))
        }),
    )
    .map_err(|e| format!("Falha ao iniciar GPU UI (eframe): {}", e).into())
}
