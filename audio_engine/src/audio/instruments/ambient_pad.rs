use std::f32::consts::PI;

use super::{apply_semitones, midi_to_hz, Adsr, Envelope, VoiceRole};

/// Lush 3-oscillator detuned stereo Ambient Pad with slow breathing LFO
#[derive(Debug, Clone)]
pub struct AmbientPadVoice {
    pub note: u8,
    pub role: VoiceRole,
    pub base_frequency: f32,
    pub frequency: f32,
    pub velocity: f32,
    phase_c: f32,
    phase_l: f32,
    phase_r: f32,
    phase_sub: f32,
    lfo_phase: f32,
    pub env: Envelope,
}

impl AmbientPadVoice {
    pub fn new() -> Self {
        Self {
            note: 0,
            role: VoiceRole::ChordLoop,
            base_frequency: 261.63,
            frequency: 261.63,
            velocity: 0.0,
            phase_c: 0.0,
            phase_l: 0.17,
            phase_r: 0.63,
            phase_sub: 0.0,
            lfo_phase: 0.0,
            env: Envelope::new(Adsr::default()),
        }
    }

    pub fn trigger(&mut self, note: u8, velocity: f32, pitch_bend: f32, role: VoiceRole) {
        self.note = note;
        self.role = role;
        self.velocity = velocity.clamp(0.05, 1.0);
        self.base_frequency = midi_to_hz(note);
        let bend = if role == VoiceRole::ChordLoop { 0.0 } else { pitch_bend };
        self.frequency = apply_semitones(self.base_frequency, bend);

        let adsr = match role {
            VoiceRole::ChordLoop => Adsr {
                attack: 0.24,
                decay: 0.35,
                sustain: 0.78,
                release: 0.85,
            },
            VoiceRole::Live | VoiceRole::MelodyLoop => Adsr {
                attack: 0.11,
                decay: 0.25,
                sustain: 0.76,
                release: 0.65,
            },
        };
        self.env.trigger(adsr);
    }

    pub fn release(&mut self) {
        self.env.release();
    }

    pub fn update_pitch_bend(&mut self, semitones: f32) {
        if self.role != VoiceRole::ChordLoop {
            self.frequency = apply_semitones(self.base_frequency, semitones);
        }
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.env.is_active()
    }

    #[inline]
    fn warm_saw(phase: f32) -> f32 {
        // Softened sawtooth + sine fundamental for silky pad warmth without harsh aliasing
        let saw = 2.0 * (phase - (phase + 0.5).floor());
        let sine = (phase * 2.0 * PI).sin();
        0.55 * saw + 0.45 * sine
    }

    #[inline]
    pub fn next_stereo(&mut self, sample_rate: f32) -> (f32, f32) {
        if !self.env.is_active() {
            return (0.0, 0.0);
        }
        let dt = 1.0 / sample_rate;
        let level = self.env.next(dt);
        if !self.env.is_active() {
            return (0.0, 0.0);
        }

        // Slow atmospheric breathing LFO (0.35 Hz)
        let lfo = (self.lfo_phase * 2.0 * PI).sin();
        let detune_ratio = 0.0042 + 0.0012 * lfo; // ~7-9 cents

        let f_c = self.frequency;
        let f_l = f_c * (1.0 - detune_ratio);
        let f_r = f_c * (1.0 + detune_ratio);
        let f_sub = f_c * 0.5;

        let osc_c = Self::warm_saw(self.phase_c);
        let osc_l = Self::warm_saw(self.phase_l);
        let osc_r = Self::warm_saw(self.phase_r);
        let sub = (self.phase_sub * 2.0 * PI).sin() * 0.25;

        self.phase_c = (self.phase_c + f_c * dt).fract();
        self.phase_l = (self.phase_l + f_l * dt).fract();
        self.phase_r = (self.phase_r + f_r * dt).fract();
        self.phase_sub = (self.phase_sub + f_sub * dt).fract();
        self.lfo_phase = (self.lfo_phase + 0.35 * dt).fract();

        let shimmer = 0.90 + 0.10 * lfo;
        let gain = level * self.velocity * 0.55 * shimmer;
        let out_l = (osc_c * 0.55 + osc_l * 0.72 + osc_r * 0.22 + sub) * gain;
        let out_r = (osc_c * 0.55 + osc_r * 0.72 + osc_l * 0.22 + sub) * gain;
        (out_l, out_r)
    }
}
