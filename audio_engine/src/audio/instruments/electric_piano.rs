use std::f32::consts::PI;

use super::{apply_semitones, midi_to_hz, note_stereo_gains, Adsr, Envelope, VoiceRole};

/// Classic Stage Rhodes / Electric Piano voice:
/// Warm sine body + velocity-sensitive FM bell tine + gentle stereo tremolo
#[derive(Debug, Clone)]
pub struct ElectricPianoVoice {
    pub note: u8,
    pub role: VoiceRole,
    pub base_frequency: f32,
    pub frequency: f32,
    pub velocity: f32,
    phase_carrier: f32,
    phase_mod_tine: f32,
    phase_mod_bark: f32,
    tremolo_phase: f32,
    age: f32,
    pub env: Envelope,
}

impl ElectricPianoVoice {
    pub fn new() -> Self {
        Self {
            note: 0,
            role: VoiceRole::Live,
            base_frequency: 440.0,
            frequency: 440.0,
            velocity: 0.0,
            phase_carrier: 0.0,
            phase_mod_tine: 0.0,
            phase_mod_bark: 0.0,
            tremolo_phase: 0.0,
            age: 0.0,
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
        self.age = 0.0;

        let adsr = Adsr {
            attack: 0.004,
            decay: 1.45,
            sustain: 0.22,
            release: 0.35,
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
    pub fn next_stereo(&mut self, sample_rate: f32) -> (f32, f32) {
        if !self.env.is_active() {
            return (0.0, 0.0);
        }
        let dt = 1.0 / sample_rate;
        let level = self.env.next(dt);
        if !self.env.is_active() {
            return (0.0, 0.0);
        }

        self.age += dt;

        // Fast percussive metallic tine (ratio 7.0) + warm Rhodes bark (ratio 2.0)
        let tine_env = (-self.age * 16.0).exp();
        let bark_env = (-self.age * 3.8).exp();
        let vel_bright = 0.4 + 1.15 * self.velocity * self.velocity;

        let mod_tine = (self.phase_mod_tine * 2.0 * PI).sin() * (0.42 * vel_bright * tine_env);
        let mod_bark = (self.phase_mod_bark * 2.0 * PI).sin() * (0.55 * vel_bright * bark_env);

        let carrier = (self.phase_carrier * 2.0 * PI + mod_tine + mod_bark).sin();
        let bell_overtone = (self.phase_mod_tine * 2.0 * PI).sin() * (0.08 * vel_bright * tine_env);

        // Classic Rhodes stereo pan tremolo (~4.2 Hz)
        let trem = (self.tremolo_phase * 2.0 * PI).sin();
        let trem_l = 0.86 + 0.14 * trem;
        let trem_r = 0.86 - 0.14 * trem;

        self.phase_carrier = (self.phase_carrier + self.frequency * dt).fract();
        self.phase_mod_tine = (self.phase_mod_tine + self.frequency * 7.0 * dt).fract();
        self.phase_mod_bark = (self.phase_mod_bark + self.frequency * 2.0 * dt).fract();
        self.tremolo_phase = (self.tremolo_phase + 4.2 * dt).fract();

        let s = (carrier + bell_overtone) * level * self.velocity * 0.92;
        let (gl, gr) = note_stereo_gains(self.note, 0.25);
        (s * gl * trem_l, s * gr * trem_r)
    }
}
