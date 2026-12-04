use std::sync::atomic::{AtomicU32, AtomicU8, AtomicUsize, Ordering};

pub const SCOPE_LEN: usize = 256;

pub struct SharedTelemetry {
    // Continuous control parameters (UI / UDP -> Audio)
    pub cutoff_bits: AtomicU32,
    pub pitch_bend_bits: AtomicU32,
    pub volume_bits: AtomicU32,
    pub resonance_bits: AtomicU32,
    pub bpm_bits: AtomicU32,
    pub morph_bits: AtomicU32,
    pub reverb_mix_bits: AtomicU32,
    pub delay_mix_bits: AtomicU32,

    // Real-time audio telemetry (Audio -> UI / UDP)
    pub beat_pos_bits: AtomicU32,
    pub loop_len_bits: AtomicU32,
    pub loop_state: AtomicU8,
    pub active_chord_root: AtomicU8,
    pub active_chord_quality: AtomicU8,

    // Meters & state
    pub peak_l_bits: AtomicU32,
    pub peak_r_bits: AtomicU32,
    pub level_chord_bits: AtomicU32,
    pub level_melody_bits: AtomicU32,
    pub level_live_bits: AtomicU32,
    pub active_voices: AtomicU8,
    pub chord_instrument: AtomicU8,
    pub live_instrument: AtomicU8,
    pub classic_waveform: AtomicU8,

    // Lock-free waveform ring buffer for GPU oscilloscope
    pub scope_ring: [AtomicU32; SCOPE_LEN],
    pub scope_write_idx: AtomicUsize,
}

impl SharedTelemetry {
    pub fn new() -> Self {
        Self {
            cutoff_bits: AtomicU32::new(0.72_f32.to_bits()),
            pitch_bend_bits: AtomicU32::new(0.0_f32.to_bits()),
            volume_bits: AtomicU32::new(0.85_f32.to_bits()),
            resonance_bits: AtomicU32::new(0.14_f32.to_bits()),
            bpm_bits: AtomicU32::new(96.0_f32.to_bits()),
            morph_bits: AtomicU32::new(0.0_f32.to_bits()),
            reverb_mix_bits: AtomicU32::new(0.24_f32.to_bits()),
            delay_mix_bits: AtomicU32::new(0.18_f32.to_bits()),

            beat_pos_bits: AtomicU32::new(0.0_f32.to_bits()),
            loop_len_bits: AtomicU32::new(0.0_f32.to_bits()),
            loop_state: AtomicU8::new(0),
            active_chord_root: AtomicU8::new(255),
            active_chord_quality: AtomicU8::new(0),

            peak_l_bits: AtomicU32::new(0.0_f32.to_bits()),
            peak_r_bits: AtomicU32::new(0.0_f32.to_bits()),
            level_chord_bits: AtomicU32::new(0.0_f32.to_bits()),
            level_melody_bits: AtomicU32::new(0.0_f32.to_bits()),
            level_live_bits: AtomicU32::new(0.0_f32.to_bits()),
            active_voices: AtomicU8::new(0),
            chord_instrument: AtomicU8::new(0), // AmbientPad
            live_instrument: AtomicU8::new(1),  // ElectricPiano
            classic_waveform: AtomicU8::new(1), // Saw

            scope_ring: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
            scope_write_idx: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn load_f32(atom: &AtomicU32) -> f32 {
        f32::from_bits(atom.load(Ordering::Relaxed))
    }

    #[inline]
    pub fn store_f32(atom: &AtomicU32, val: f32) {
        atom.store(val.to_bits(), Ordering::Relaxed);
    }

    #[inline]
    pub fn push_scope_sample(&self, sample: f32) {
        const { assert!(SCOPE_LEN.is_power_of_two()) };
        let idx = self.scope_write_idx.fetch_add(1, Ordering::Relaxed) & (SCOPE_LEN - 1);
        self.scope_ring[idx].store(sample.to_bits(), Ordering::Relaxed);
    }

    pub fn read_scope(&self, out: &mut [f32; SCOPE_LEN]) {
        const { assert!(SCOPE_LEN.is_power_of_two()) };
        let head = self.scope_write_idx.load(Ordering::Relaxed) & (SCOPE_LEN - 1);
        for (i, slot) in out.iter_mut().enumerate() {
            let idx = (head + i) & (SCOPE_LEN - 1);
            *slot = f32::from_bits(self.scope_ring[idx].load(Ordering::Relaxed));
        }
    }
}
