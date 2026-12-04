pub mod ambient_pad;
pub mod classic;
pub mod electric_piano;
pub mod pluck;
pub mod synth_bass;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum VoiceRole {
    Live = 0,
    ChordLoop = 1,
    MelodyLoop = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum InstrumentId {
    AmbientPad = 0,
    ElectricPiano = 1,
    SynthBass = 2,
    Pluck = 3,
    ClassicSynth = 4,
}

impl InstrumentId {
    pub const ALL: [InstrumentId; 5] = [
        InstrumentId::AmbientPad,
        InstrumentId::ElectricPiano,
        InstrumentId::SynthBass,
        InstrumentId::Pluck,
        InstrumentId::ClassicSynth,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::AmbientPad,
            1 => Self::ElectricPiano,
            2 => Self::SynthBass,
            3 => Self::Pluck,
            _ => Self::ClassicSynth,
        }
    }

    pub fn from_str(s: &str) -> Self {
        let t = s.trim();
        if t.eq_ignore_ascii_case("ambient_pad")
            || t.eq_ignore_ascii_case("pad")
            || t.eq_ignore_ascii_case("ambient")
        {
            Self::AmbientPad
        } else if t.eq_ignore_ascii_case("electric_piano")
            || t.eq_ignore_ascii_case("rhodes")
            || t.eq_ignore_ascii_case("epiano")
            || t.eq_ignore_ascii_case("piano")
        {
            Self::ElectricPiano
        } else if t.eq_ignore_ascii_case("synth_bass") || t.eq_ignore_ascii_case("bass") {
            Self::SynthBass
        } else if t.eq_ignore_ascii_case("pluck")
            || t.eq_ignore_ascii_case("guitar")
            || t.eq_ignore_ascii_case("ambient_guitar")
            || t.eq_ignore_ascii_case("strings")
        {
            Self::Pluck
        } else {
            Self::ClassicSynth
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::AmbientPad => "ambient_pad",
            Self::ElectricPiano => "electric_piano",
            Self::SynthBass => "synth_bass",
            Self::Pluck => "pluck",
            Self::ClassicSynth => "classic_synth",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::AmbientPad => "Ambient Pad",
            Self::ElectricPiano => "Electric Piano",
            Self::SynthBass => "Synth Bass",
            Self::Pluck => "Ambient Pluck",
            Self::ClassicSynth => "Classic Synth",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            Self::AmbientPad => "PAD",
            Self::ElectricPiano => "RHODES",
            Self::SynthBass => "BASS",
            Self::Pluck => "PLUCK",
            Self::ClassicSynth => "SYNTH",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::AmbientPad => "3x Detuned Stereo Pad",
            Self::ElectricPiano => "FM Tine + Tremolo",
            Self::SynthBass => "Mono Sub + Glide",
            Self::Pluck => "Karplus-Strong String",
            Self::ClassicSynth => "4-Wave Poly Synth",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Waveform {
    Sine = 0,
    #[default]
    Saw = 1,
    Square = 2,
    Triangle = 3,
}

impl Waveform {
    pub const ALL: [Waveform; 4] = [
        Waveform::Saw,
        Waveform::Sine,
        Waveform::Square,
        Waveform::Triangle,
    ];

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Waveform::Sine,
            1 => Waveform::Saw,
            2 => Waveform::Square,
            3 => Waveform::Triangle,
            _ => Waveform::Saw,
        }
    }

    pub fn from_str(s: &str) -> Self {
        let t = s.trim();
        if t.eq_ignore_ascii_case("sine") {
            Waveform::Sine
        } else if t.eq_ignore_ascii_case("saw") || t.eq_ignore_ascii_case("sawtooth") {
            Waveform::Saw
        } else if t.eq_ignore_ascii_case("square") {
            Waveform::Square
        } else if t.eq_ignore_ascii_case("triangle") || t.eq_ignore_ascii_case("tri") {
            Waveform::Triangle
        } else {
            Waveform::Saw
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Waveform::Sine => "SINE",
            Waveform::Saw => "SAW",
            Waveform::Square => "SQUARE",
            Waveform::Triangle => "TRI",
        }
    }
}

#[inline]
pub fn midi_to_hz(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

#[inline]
pub fn apply_semitones(base_hz: f32, semitones: f32) -> f32 {
    base_hz * 2.0_f32.powf(semitones / 12.0)
}

/// Subtle stereo pan from MIDI note pitch (-0.35..+0.35)
#[inline]
pub fn note_stereo_gains(note: u8, spread: f32) -> (f32, f32) {
    let pan = (((note as f32 - 60.0) / 24.0).clamp(-1.0, 1.0)) * spread;
    let angle = (pan + 1.0) * 0.25 * std::f32::consts::PI;
    (angle.cos(), angle.sin())
}

#[derive(Debug, Clone, Copy)]
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Default for Adsr {
    fn default() -> Self {
        Self {
            attack: 0.012,
            decay: 0.10,
            sustain: 0.72,
            release: 0.15,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeState {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    pub state: EnvelopeState,
    pub level: f32,
    pub time: f32,
    release_level: f32,
    pub adsr: Adsr,
}

impl Envelope {
    pub fn new(adsr: Adsr) -> Self {
        Self {
            state: EnvelopeState::Idle,
            level: 0.0,
            time: 0.0,
            release_level: 0.0,
            adsr,
        }
    }

    pub fn trigger(&mut self, adsr: Adsr) {
        self.adsr = adsr;
        self.state = EnvelopeState::Attack;
        self.time = 0.0;
    }

    pub fn release(&mut self) {
        if self.state != EnvelopeState::Idle && self.state != EnvelopeState::Release {
            self.release_level = self.level;
            self.state = EnvelopeState::Release;
            self.time = 0.0;
        }
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.state != EnvelopeState::Idle
    }

    #[inline]
    pub fn next(&mut self, dt: f32) -> f32 {
        self.time += dt;
        match self.state {
            EnvelopeState::Idle => {
                self.level = 0.0;
            }
            EnvelopeState::Attack => {
                if self.adsr.attack <= 0.0001 {
                    self.level = 1.0;
                    self.state = EnvelopeState::Decay;
                    self.time = 0.0;
                } else {
                    self.level = (self.time / self.adsr.attack).min(1.0);
                    if self.time >= self.adsr.attack {
                        self.state = EnvelopeState::Decay;
                        self.time = 0.0;
                    }
                }
            }
            EnvelopeState::Decay => {
                if self.adsr.decay <= 0.0001 {
                    self.level = self.adsr.sustain;
                    self.state = EnvelopeState::Sustain;
                } else {
                    let progress = (self.time / self.adsr.decay).min(1.0);
                    self.level = 1.0 - (1.0 - self.adsr.sustain) * progress;
                    if self.time >= self.adsr.decay {
                        self.state = EnvelopeState::Sustain;
                        self.level = self.adsr.sustain;
                    }
                }
            }
            EnvelopeState::Sustain => {
                self.level = self.adsr.sustain;
            }
            EnvelopeState::Release => {
                if self.adsr.release <= 0.0001 {
                    self.level = 0.0;
                    self.state = EnvelopeState::Idle;
                } else {
                    let progress = (self.time / self.adsr.release).min(1.0);
                    self.level = self.release_level * (1.0 - progress);
                    if self.time >= self.adsr.release {
                        self.state = EnvelopeState::Idle;
                        self.level = 0.0;
                    }
                }
            }
        }
        self.level
    }
}
