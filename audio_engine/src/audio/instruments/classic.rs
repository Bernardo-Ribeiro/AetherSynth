use std::f32::consts::PI;

use super::{apply_semitones, midi_to_hz, note_stereo_gains, Adsr, Envelope, VoiceRole, Waveform};

#[derive(Debug, Clone)]
pub struct ClassicVoice {
    pub note: u8,
    pub role: VoiceRole,
    pub base_frequency: f32,
    pub frequency: f32,
    pub velocity: f32,
    phase: f32,
    pub env: Envelope,
}

impl ClassicVoice {
    pub fn new() -> Self {
        Self {
            note: 0,
            role: VoiceRole::Live,
            base_frequency: 440.0,
            frequency: 440.0,
            velocity: 0.0,
            phase: 0.0,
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
                attack: 0.018,
                decay: 0.12,
                sustain: 0.68,
                release: 0.22,
            },
            VoiceRole::Live | VoiceRole::MelodyLoop => Adsr {
                attack: 0.008,
                decay: 0.10,
                sustain: 0.72,
                release: 0.16,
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
    pub fn next_stereo(&mut self, sample_rate: f32, waveform: Waveform) -> (f32, f32) {
        if !self.env.is_active() {
            return (0.0, 0.0);
        }
        let dt = 1.0 / sample_rate;
        let level = self.env.next(dt);
        if !self.env.is_active() {
            return (0.0, 0.0);
        }

        let raw = match waveform {
            Waveform::Sine => (self.phase * 2.0 * PI).sin(),
            Waveform::Saw => 2.0 * (self.phase - (self.phase + 0.5).floor()),
            Waveform::Square => {
                if self.phase < 0.5 {
                    0.8
                } else {
                    -0.8
                }
            }
            Waveform::Triangle => {
                let p = self.phase - 0.25;
                2.0 * (2.0 * (p - (p + 0.5).floor()).abs() - 0.5)
            }
        };

        self.phase += self.frequency * dt;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
        }

        let s = raw * level * self.velocity;
        let (gl, gr) = note_stereo_gains(self.note, 0.28);
        (s * gl, s * gr)
    }
}
