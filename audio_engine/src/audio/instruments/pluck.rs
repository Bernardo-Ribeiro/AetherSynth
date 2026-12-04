use super::{apply_semitones, midi_to_hz, note_stereo_gains, VoiceRole};

const MAX_KS_LEN: usize = 2048;

/// Karplus-Strong physical modeling plucked string / ambient guitar voice
/// Pre-allocated fixed ring buffer -> zero heap allocation in audio callback
#[derive(Debug, Clone)]
pub struct PluckVoice {
    pub note: u8,
    pub role: VoiceRole,
    pub base_frequency: f32,
    pub frequency: f32,
    pub velocity: f32,
    pub active: bool,
    ring: [f32; MAX_KS_LEN],
    delay_len: usize,
    idx: usize,
    prev_out: f32,
    damping: f32,
    releasing: bool,
    release_gain: f32,
    energy: f32,
    rng_state: u32,
}

impl PluckVoice {
    pub fn new(seed: u32) -> Self {
        Self {
            note: 60,
            role: VoiceRole::Live,
            base_frequency: 261.63,
            frequency: 261.63,
            velocity: 0.0,
            active: false,
            ring: [0.0; MAX_KS_LEN],
            delay_len: 180,
            idx: 0,
            prev_out: 0.0,
            damping: 0.994,
            releasing: false,
            release_gain: 1.0,
            energy: 0.0,
            rng_state: seed.max(1),
        }
    }

    #[inline]
    fn next_noise(&mut self) -> f32 {
        // Fast xorshift32 PRNG (allocation-free, real-time safe)
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    pub fn trigger(
        &mut self,
        note: u8,
        velocity: f32,
        pitch_bend: f32,
        role: VoiceRole,
        sample_rate: f32,
    ) {
        self.note = note;
        self.role = role;
        self.velocity = velocity.clamp(0.05, 1.0);
        self.base_frequency = midi_to_hz(note);
        let bend = if role == VoiceRole::ChordLoop { 0.0 } else { pitch_bend };
        self.frequency = apply_semitones(self.base_frequency, bend);

        let len = ((sample_rate / self.frequency.max(30.0)).round() as usize).clamp(16, MAX_KS_LEN - 1);
        self.delay_len = len;
        self.idx = 0;
        self.prev_out = 0.0;
        self.releasing = false;
        self.release_gain = 1.0;
        self.damping = 0.992 + 0.004 * self.velocity;

        // Excite string with velocity-shaped low-passed noise burst (warm pick pluck)
        let mut smooth = 0.0;
        let pick_alpha = 0.25 + 0.55 * self.velocity;
        for i in 0..len {
            let n = self.next_noise() * self.velocity;
            smooth += pick_alpha * (n - smooth);
            self.ring[i] = smooth;
        }
        // Remove DC offset from excitation burst
        let mean: f32 = self.ring[..len].iter().sum::<f32>() / (len as f32);
        for sample in &mut self.ring[..len] {
            *sample -= mean;
        }
        self.energy = 1.0;
        self.active = true;
    }

    pub fn release(&mut self) {
        self.releasing = true;
    }

    pub fn update_pitch_bend(&mut self, semitones: f32, sample_rate: f32) {
        if self.role != VoiceRole::ChordLoop && self.active {
            self.frequency = apply_semitones(self.base_frequency, semitones);
            let new_len = ((sample_rate / self.frequency.max(30.0)).round() as usize)
                .clamp(16, MAX_KS_LEN - 1);
            self.delay_len = new_len;
            if self.idx >= self.delay_len {
                self.idx = 0;
            }
        }
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.active
    }

    #[inline]
    pub fn next_stereo(&mut self, sample_rate: f32) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }

        let current = self.ring[self.idx];
        let damped = 0.5 * (current + self.prev_out) * self.damping;
        self.prev_out = current;
        self.ring[self.idx] = damped;
        self.idx += 1;
        if self.idx >= self.delay_len {
            self.idx = 0;
        }

        if self.releasing {
            // Smooth natural palm-mute decay on release (~180ms)
            let decay = (-1.0 / (0.18 * sample_rate.max(8_000.0))).exp();
            self.release_gain *= decay;
            if self.release_gain < 0.001 {
                self.active = false;
                return (0.0, 0.0);
            }
        }

        self.energy = self.energy * 0.9992 + current.abs() * 0.0008;
        if self.energy < 0.00025 {
            self.active = false;
            return (0.0, 0.0);
        }

        let s = current * self.release_gain * 1.15;
        let (gl, gr) = note_stereo_gains(self.note, 0.42);
        (s * gl, s * gr)
    }
}
