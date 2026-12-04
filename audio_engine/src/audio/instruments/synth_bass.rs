use std::f32::consts::PI;

use super::{apply_semitones, midi_to_hz, Adsr, Envelope, VoiceRole};
use crate::audio::effects::filter::LowPassFilter;

/// Monophonic/Legato Synth Bass with sub-oscillator, portamento glide & punchy resonant filter envelope
#[derive(Debug, Clone)]
pub struct SynthBassEngine {
    pub note: u8,
    pub role: VoiceRole,
    pub target_base_hz: f32,
    pub current_hz: f32,
    pub velocity: f32,
    phase_main: f32,
    phase_sub: f32,
    glide_coeff: f32,
    env: Envelope,
    filter_env: Envelope,
    filter: LowPassFilter,
    pitch_bend: f32,
}

impl SynthBassEngine {
    pub fn new(sample_rate: f32) -> Self {
        let mut filter = LowPassFilter::new(sample_rate);
        filter.set_resonance(0.42);
        Self {
            note: 36,
            role: VoiceRole::Live,
            target_base_hz: midi_to_hz(36),
            current_hz: midi_to_hz(36),
            velocity: 0.0,
            phase_main: 0.0,
            phase_sub: 0.0,
            glide_coeff: 1.0 - (-1.0 / (0.045 * sample_rate.max(8_000.0))).exp(),
            env: Envelope::new(Adsr::default()),
            filter_env: Envelope::new(Adsr::default()),
            filter,
            pitch_bend: 0.0,
        }
    }

    pub fn trigger(
        &mut self,
        note: u8,
        velocity: f32,
        pitch_bend: f32,
        role: VoiceRole,
        sample_rate: f32,
    ) {
        // Shift into bass register (C1..C3) automatically if triggered from high melodic pads
        let mut bass_note = note;
        while bass_note > 55 {
            bass_note = bass_note.saturating_sub(12);
        }
        let was_active = self.env.is_active();
        let interval = (bass_note as i32 - self.note as i32).abs() as f32;

        self.note = bass_note;
        self.role = role;
        self.velocity = velocity.clamp(0.05, 1.0);
        self.pitch_bend = if role == VoiceRole::ChordLoop { 0.0 } else { pitch_bend };
        self.target_base_hz = midi_to_hz(bass_note);

        if !was_active {
            // Fresh attack: snap immediately to target frequency (no unwanted glide from silence)
            self.current_hz = apply_semitones(self.target_base_hz, self.pitch_bend);
        } else {
            // Legato portamento scaled subtly by note distance (35ms..95ms)
            let glide_sec = (0.030 + interval * 0.005).clamp(0.030, 0.110);
            self.glide_coeff = 1.0 - (-1.0 / (glide_sec * sample_rate.max(8_000.0))).exp();
        }

        self.env.trigger(Adsr {
            attack: 0.005,
            decay: 0.16,
            sustain: 0.78,
            release: 0.12,
        });
        self.filter_env.trigger(Adsr {
            attack: 0.004,
            decay: 0.22,
            sustain: 0.20,
            release: 0.10,
        });
    }

    pub fn release(&mut self) {
        self.env.release();
        self.filter_env.release();
    }

    pub fn release_if_note(&mut self, note: u8) {
        let mut bass_note = note;
        while bass_note > 55 {
            bass_note = bass_note.saturating_sub(12);
        }
        if self.note == bass_note {
            self.release();
        }
    }

    pub fn update_pitch_bend(&mut self, semitones: f32) {
        if self.role != VoiceRole::ChordLoop {
            self.pitch_bend = semitones;
        }
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.env.is_active()
    }

    #[inline]
    pub fn next_stereo(&mut self, sample_rate: f32, norm_cutoff: f32, resonance: f32) -> (f32, f32) {
        if !self.env.is_active() {
            return (0.0, 0.0);
        }
        let dt = 1.0 / sample_rate;
        let amp = self.env.next(dt);
        let fenv = self.filter_env.next(dt);
        if !self.env.is_active() {
            return (0.0, 0.0);
        }

        let target_hz = apply_semitones(self.target_base_hz, self.pitch_bend);
        self.current_hz += self.glide_coeff * (target_hz - self.current_hz);

        // Main saw + pulse blend + tight -1 octave sub-oscillator
        let saw = 2.0 * (self.phase_main - (self.phase_main + 0.5).floor());
        let sq = if self.phase_main < 0.45 { 0.85 } else { -0.85 };
        let sub = (self.phase_sub * 2.0 * PI).sin();

        self.phase_main = (self.phase_main + self.current_hz * dt).fract();
        self.phase_sub = (self.phase_sub + self.current_hz * 0.5 * dt).fract();

        let raw = saw * 0.52 + sq * 0.25 + sub * 0.55;

        let base_hz = 110.0 + norm_cutoff.clamp(0.0, 1.0) * 1800.0;
        let env_hz = fenv * (900.0 + 1600.0 * self.velocity);
        self.filter.set_cutoff((base_hz + env_hz).clamp(90.0, 6500.0));
        self.filter.set_resonance((0.25 + resonance * 0.65).clamp(0.15, 0.85));

        let shaped = (self.filter.process(raw) * 1.35).tanh() * amp * self.velocity * 0.95;
        // Centered punchy bass with tiny analog stereo warmth
        (shaped, shaped)
    }
}
