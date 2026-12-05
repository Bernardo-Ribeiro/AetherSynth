use serde::{Deserialize, Serialize};

/// Commands accepted on the Rust Audio/Vision UDP socket (default 127.0.0.1:8765).
/// Fully backward-compatible with existing Python AudioEngineClient & tests.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AudioCommand {
    NoteOn {
        note: u8,
        #[serde(default = "default_velocity")]
        velocity: f32,
    },
    NoteOff {
        note: u8,
    },
    ChordOn {
        root: u8,
        #[serde(default)]
        quality: String,
        notes: Vec<u8>,
        #[serde(default = "default_velocity")]
        velocity: f32,
    },
    ChordOff,
    Pulse {
        #[serde(default = "default_velocity")]
        velocity: f32,
    },
    LoopToggle,
    LoopClear,
    AllNotesOff,
    Modulate {
        #[serde(default)]
        cutoff: Option<f32>,
        #[serde(default)]
        pitch_bend: Option<f32>,
        #[serde(default)]
        volume: Option<f32>,
        #[serde(default)]
        resonance: Option<f32>,
        #[serde(default)]
        bpm: Option<f32>,
        #[serde(default)]
        morph: Option<f32>,
        #[serde(default)]
        reverb_mix: Option<f32>,
        #[serde(default)]
        delay_mix: Option<f32>,
    },
    SetWaveform {
        waveform: String,
    },
    SetInstrument {
        #[serde(default = "default_slot")]
        slot: String, // "live" | "chord"
        instrument: String,
    },
    /// Telemetry packet sent from the Python Vision AI worker to the Rust GPU UI
    VisionState(Box<VisionStatePacket>),
    Ping,
}

fn default_velocity() -> f32 {
    0.85
}

fn default_slot() -> String {
    "live".to_string()
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HandTelemetry {
    pub is_right: bool,
    pub landmarks: Vec<[f32; 2]>, // 21 normalized (x, y) coords in [0..1]
    #[serde(default)]
    pub openness: f32,
    #[serde(default)]
    pub pinch: f32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ChordDetTelemetry {
    pub shape_name: String,
    pub chord_label: String,
    pub short_label: String,
    pub confidence: f32,
    pub arrow_dir: String, // "up" | "down" | "right" | "left" | "none"
    pub root_pc: Option<u8>,
    pub is_minor: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct DetectedKeyTelemetry {
    pub key_name: String,
    pub short_key: String,
    pub confidence: f32,
    pub locked: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrainingStepTelemetry {
    #[serde(default)]
    pub kind: String, // "chord" | "fist" | "cutoff_low" | "cutoff_high" | "pulse"
    pub cifra: String,
    pub shape_idx: usize,
    pub shape_hint: String,
    pub arrow_dir: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrainingTelemetry {
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub lesson_id: String,
    #[serde(default)]
    pub chapter: u8,
    #[serde(default)]
    pub lesson_title: String,
    #[serde(default)]
    pub theory_intro: String,
    #[serde(default)]
    pub is_song: bool,
    #[serde(default)]
    pub phase: String, // "WAITING" | "CELEBRATING" | "COMPLETED"
    #[serde(default)]
    pub current_step: usize,
    #[serde(default)]
    pub total_steps: usize,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub display_step: Option<TrainingStepTelemetry>,
    #[serde(default)]
    pub score: i32,
    #[serde(default)]
    pub accuracy: i32,
    #[serde(default)]
    pub streak: i32,
    #[serde(default)]
    pub max_streak: i32,
    #[serde(default)]
    pub chords_hit: i32,
    #[serde(default)]
    pub hit_minor: bool,
    #[serde(default)]
    pub hit_accidental: bool,
    #[serde(default)]
    pub mozzi_mood: String,
    #[serde(default)]
    pub feedback_message: String,
    #[serde(default)]
    pub feedback_type: String,
    #[serde(default)]
    pub celebration_progress: f32,
    #[serde(default)]
    pub completion_seq: u32,
}

fn default_orient() -> String {
    "up".to_string()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CalibrationTelemetry {
    pub selected_cls: usize,
    #[serde(default = "default_orient")]
    pub selected_orient: String,
    pub recording: bool,
    pub rec_count: usize,
    pub rec_target: usize,
    pub status: String,
    pub val_accuracy: f32,
    pub sample_counts: Vec<usize>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct CameraDeviceInfo {
    pub index: usize,
    pub name: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VisionStatePacket {
    #[serde(default)]
    pub cam_fps: f32,
    #[serde(default)]
    pub camera_ready: bool,
    #[serde(default)]
    pub camera_error: Option<String>,
    #[serde(default)]
    pub camera_index: usize,
    #[serde(default)]
    pub available_cameras: Vec<CameraDeviceInfo>,
    #[serde(default)]
    pub hands: Vec<HandTelemetry>,
    #[serde(default)]
    pub right_mode: String, // "CHORD" | "MELODY"
    #[serde(default)]
    pub free_play: bool,
    #[serde(default)]
    pub scale_name: String,
    #[serde(default)]
    pub scale_notes: Vec<u8>,
    #[serde(default)]
    pub scale_labels: Vec<String>,
    #[serde(default)]
    pub active_note: Option<u8>,
    #[serde(default)]
    pub active_chord_tones: Vec<u8>,
    #[serde(default)]
    pub chord_det: Option<ChordDetTelemetry>,
    #[serde(default)]
    pub detected_key: Option<DetectedKeyTelemetry>,
    #[serde(default)]
    pub pulse_glow: f32,
    #[serde(default)]
    pub training: TrainingTelemetry,
    #[serde(default)]
    pub calibration: CalibrationTelemetry,
    #[serde(default)]
    pub mirror_chords: Vec<MirrorChordItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MirrorChordItem {
    pub start_beat: f32,
    pub duration_beats: f32,
    pub short_label: String,
}

/// Control messages sent from Rust GPU UI -> Python Vision AI worker (UDP 127.0.0.1:8766)
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum VisionControlCmd {
    SetScreen { screen: String }, // "MAIN_MENU" | "HOW_TO_PLAY" | "CALIBRATION" | "SETTINGS" | "STAGE"
    SetCamera { index: usize },
    RefreshCameras,
    SetRightMode { mode: String }, // "CHORD" | "MELODY"
    SetFreePlay { enabled: bool },
    CycleScale,
    LoopToggle,
    LoopClear,
    TrainingToggle,
    TrainingStart { lesson_id: String },
    TrainingNext,
    TrainingStop,
    CalSelect { cls: usize },
    CalOrient { orient: String },
    CalRecord,
    CalTrain,
    CalReset,
    Shutdown,
}
