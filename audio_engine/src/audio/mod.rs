pub mod effects;
pub mod instruments;
pub mod looper;
pub mod telemetry;

use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};

use effects::chorus::StereoChorus;
use effects::delay::StereoDelay;
use effects::filter::StereoLowPassFilter;
use effects::reverb::StereoReverb;
use instruments::ambient_pad::AmbientPadVoice;
use instruments::classic::ClassicVoice;
use instruments::electric_piano::ElectricPianoVoice;
use instruments::pluck::PluckVoice;
use instruments::synth_bass::SynthBassEngine;
pub use instruments::{InstrumentId, VoiceRole, Waveform};
use looper::LoopEngine;
use telemetry::SharedTelemetry;

pub const MAX_VOICES: usize = 16;

#[derive(Debug, Clone)]
pub enum EngineEvent {
    NoteOn {
        note: u8,
        velocity: f32,
    },
    NoteOff {
        note: u8,
    },
    ChordOn {
        root: u8,
        quality: u8,
        notes: Vec<u8>,
        velocity: f32,
    },
    ChordOff,
    Pulse {
        velocity: f32,
    },
    LoopToggle,
    LoopClear,
    AllNotesOff,
    SetWaveform {
        waveform: Waveform,
    },
    SetLiveInstrument {
        instrument: InstrumentId,
    },
    SetChordInstrument {
        instrument: InstrumentId,
    },
}

/// Snapshot sent from audio thread -> UI ONLY on rare loop state changes
#[derive(Debug, Clone, Default)]
pub struct LoopTimelineSnapshot {
    pub chords: Vec<(f32, f32, u8, u8)>, // (start_beat, duration_beats, root_pc, quality)
}

pub struct InstrumentRack {
    pub sample_rate: f32,
    pub chord_instrument: InstrumentId,
    pub live_instrument: InstrumentId,
    pub waveform: Waveform,

    // Pre-allocated voice pools (tail-preserving switching, zero alloc in audio callback)
    pub pad_voices: [AmbientPadVoice; MAX_VOICES],
    pub epiano_voices: [ElectricPianoVoice; MAX_VOICES],
    pub pluck_voices: [PluckVoice; MAX_VOICES],
    pub classic_voices: [ClassicVoice; MAX_VOICES],
    pub bass_live: SynthBassEngine,
    pub bass_chord: SynthBassEngine,

    // Master stereo effects bus
    pub filter: StereoLowPassFilter,
    pub chorus: StereoChorus,
    pub delay: StereoDelay,
    pub reverb: StereoReverb,

    // Global continuous parameters
    pub pitch_bend: f32,
    pub master_volume: f32,
    pub norm_cutoff: f32,
    pub resonance: f32,
    pub morph: f32, // 0.0..1.0 Gesture Morphing into lush Ambient Pad
    pub base_reverb_mix: f32,
    pub base_delay_mix: f32,

    // Rhythmic pulse accent
    pub pulse_env: f32,
    pulse_decay: f32,

    // Real-time smoothed meters
    pub peak_l: f32,
    pub peak_r: f32,
    pub level_chord: f32,
    pub level_melody: f32,
    pub level_live: f32,
    pub last_active_voices: u8,
}

impl InstrumentRack {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let mut rack = Self {
            sample_rate: sr,
            chord_instrument: InstrumentId::AmbientPad,
            live_instrument: InstrumentId::ElectricPiano,
            waveform: Waveform::Saw,

            pad_voices: std::array::from_fn(|_| AmbientPadVoice::new()),
            epiano_voices: std::array::from_fn(|_| ElectricPianoVoice::new()),
            pluck_voices: std::array::from_fn(|i| PluckVoice::new(0x9E37_79B9_u32.wrapping_add(i as u32 * 7919))),
            classic_voices: std::array::from_fn(|_| ClassicVoice::new()),
            bass_live: SynthBassEngine::new(sr),
            bass_chord: SynthBassEngine::new(sr),

            filter: StereoLowPassFilter::new(sr),
            chorus: StereoChorus::new(sr),
            delay: StereoDelay::new(sr),
            reverb: StereoReverb::new(sr),

            pitch_bend: 0.0,
            master_volume: 0.85,
            norm_cutoff: 0.72,
            resonance: 0.14,
            morph: 0.0,
            base_reverb_mix: 0.24,
            base_delay_mix: 0.18,

            pulse_env: 0.0,
            pulse_decay: (-1.0 / (0.12 * sr)).exp(),

            peak_l: 0.0,
            peak_r: 0.0,
            level_chord: 0.0,
            level_melody: 0.0,
            level_live: 0.0,
            last_active_voices: 0,
        };
        rack.set_cutoff(0.72);
        rack.sync_bpm(96.0);
        rack
    }

    fn trigger_pad(&mut self, note: u8, vel: f32, role: VoiceRole) {
        if let Some(v) = self
            .pad_voices
            .iter_mut()
            .find(|v| v.is_active() && v.note == note && v.role == role)
        {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.pad_voices.iter_mut().find(|v| !v.is_active()) {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.pad_voices.iter_mut().min_by(|a, b| {
            a.env
                .level
                .partial_cmp(&b.env.level)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            v.trigger(note, vel, self.pitch_bend, role);
        }
    }

    fn trigger_epiano(&mut self, note: u8, vel: f32, role: VoiceRole) {
        if let Some(v) = self
            .epiano_voices
            .iter_mut()
            .find(|v| v.is_active() && v.note == note && v.role == role)
        {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.epiano_voices.iter_mut().find(|v| !v.is_active()) {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.epiano_voices.iter_mut().min_by(|a, b| {
            a.env
                .level
                .partial_cmp(&b.env.level)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            v.trigger(note, vel, self.pitch_bend, role);
        }
    }

    fn trigger_pluck(&mut self, note: u8, vel: f32, role: VoiceRole) {
        if let Some(v) = self
            .pluck_voices
            .iter_mut()
            .find(|v| v.is_active() && v.note == note && v.role == role)
        {
            v.trigger(note, vel, self.pitch_bend, role, self.sample_rate);
            return;
        }
        if let Some(v) = self.pluck_voices.iter_mut().find(|v| !v.is_active()) {
            v.trigger(note, vel, self.pitch_bend, role, self.sample_rate);
            return;
        }
        self.pluck_voices[0].trigger(note, vel, self.pitch_bend, role, self.sample_rate);
    }

    fn trigger_classic(&mut self, note: u8, vel: f32, role: VoiceRole) {
        if let Some(v) = self
            .classic_voices
            .iter_mut()
            .find(|v| v.is_active() && v.note == note && v.role == role)
        {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.classic_voices.iter_mut().find(|v| !v.is_active()) {
            v.trigger(note, vel, self.pitch_bend, role);
            return;
        }
        if let Some(v) = self.classic_voices.iter_mut().min_by(|a, b| {
            a.env
                .level
                .partial_cmp(&b.env.level)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            v.trigger(note, vel, self.pitch_bend, role);
        }
    }

    fn trigger_on_instrument(&mut self, inst: InstrumentId, note: u8, vel: f32, role: VoiceRole) {
        match inst {
            InstrumentId::AmbientPad => self.trigger_pad(note, vel, role),
            InstrumentId::ElectricPiano => self.trigger_epiano(note, vel, role),
            InstrumentId::SynthBass => {
                if role == VoiceRole::ChordLoop {
                    self.bass_chord
                        .trigger(note, vel, 0.0, role, self.sample_rate);
                } else {
                    self.bass_live
                        .trigger(note, vel, self.pitch_bend, role, self.sample_rate);
                }
            }
            InstrumentId::Pluck => self.trigger_pluck(note, vel, role),
            InstrumentId::ClassicSynth => self.trigger_classic(note, vel, role),
        }
    }

    pub fn note_on_role(&mut self, note: u8, velocity: f32, role: VoiceRole) {
        let inst = self.live_instrument;
        self.trigger_on_instrument(inst, note, velocity, role);
        // Gesture Morphing shadow pad when morph > 0.05 and live instrument isn't already AmbientPad
        if inst != InstrumentId::AmbientPad && self.morph > 0.05 {
            self.trigger_pad(note, velocity * self.morph, role);
        }
    }

    pub fn note_off_role(&mut self, note: u8, role: VoiceRole) {
        for v in &mut self.pad_voices {
            if v.is_active() && v.note == note && v.role == role {
                v.release();
            }
        }
        for v in &mut self.epiano_voices {
            if v.is_active() && v.note == note && v.role == role {
                v.release();
            }
        }
        for v in &mut self.pluck_voices {
            if v.is_active() && v.note == note && v.role == role {
                v.release();
            }
        }
        for v in &mut self.classic_voices {
            if v.is_active() && v.note == note && v.role == role {
                v.release();
            }
        }
        if role == VoiceRole::ChordLoop {
            self.bass_chord.release_if_note(note);
        } else if self.bass_live.role == role {
            self.bass_live.release_if_note(note);
        }
    }

    pub fn release_role(&mut self, role: VoiceRole) {
        for v in &mut self.pad_voices {
            if v.is_active() && v.role == role {
                v.release();
            }
        }
        for v in &mut self.epiano_voices {
            if v.is_active() && v.role == role {
                v.release();
            }
        }
        for v in &mut self.pluck_voices {
            if v.is_active() && v.role == role {
                v.release();
            }
        }
        for v in &mut self.classic_voices {
            if v.is_active() && v.role == role {
                v.release();
            }
        }
        if role == VoiceRole::ChordLoop {
            self.bass_chord.release();
        } else if self.bass_live.role == role {
            self.bass_live.release();
        }
    }

    pub fn chord_on(&mut self, notes: &[u8], velocity: f32, role: VoiceRole) {
        // Release notes from same role that are not in the new chord
        for v in &mut self.pad_voices {
            if v.is_active() && v.role == role && !notes.contains(&v.note) {
                v.release();
            }
        }
        for v in &mut self.epiano_voices {
            if v.is_active() && v.role == role && !notes.contains(&v.note) {
                v.release();
            }
        }
        for v in &mut self.pluck_voices {
            if v.is_active() && v.role == role && !notes.contains(&v.note) {
                v.release();
            }
        }
        for v in &mut self.classic_voices {
            if v.is_active() && v.role == role && !notes.contains(&v.note) {
                v.release();
            }
        }

        let inst = self.chord_instrument;
        if inst == InstrumentId::SynthBass {
            // For Synth Bass chord mode, cleanly play the lowest root note
            if let Some(&bass_note) = notes.iter().min() {
                self.trigger_on_instrument(inst, bass_note, velocity, role);
            }
            return;
        }

        let chord_vel = (velocity * 0.68).clamp(0.1, 1.0);
        for &n in notes {
            self.trigger_on_instrument(inst, n, chord_vel, role);
        }
    }

    pub fn trigger_pulse(&mut self, velocity: f32) {
        let v = velocity.clamp(0.2, 1.0);
        self.pulse_env = self.pulse_env.max(v);
        self.apply_effective_cutoff();
    }

    pub fn all_notes_off(&mut self) {
        self.release_role(VoiceRole::Live);
        self.release_role(VoiceRole::ChordLoop);
        self.release_role(VoiceRole::MelodyLoop);
    }

    pub fn set_pitch_bend(&mut self, semitones: f32) {
        self.pitch_bend = semitones;
        for v in &mut self.pad_voices {
            v.update_pitch_bend(semitones);
        }
        for v in &mut self.epiano_voices {
            v.update_pitch_bend(semitones);
        }
        for v in &mut self.pluck_voices {
            v.update_pitch_bend(semitones, self.sample_rate);
        }
        for v in &mut self.classic_voices {
            v.update_pitch_bend(semitones);
        }
        self.bass_live.update_pitch_bend(semitones);
    }

    pub fn set_cutoff(&mut self, norm_cutoff: f32) {
        self.norm_cutoff = norm_cutoff.clamp(0.0, 1.0);
        self.apply_effective_cutoff();
    }

    fn apply_effective_cutoff(&mut self) {
        let eff = (self.norm_cutoff + 0.26 * self.pulse_env).clamp(0.0, 1.0);
        let hz = 80.0 * (14000.0 / 80.0_f32).powf(eff);
        self.filter.set_cutoff(hz);
    }

    pub fn set_resonance(&mut self, res: f32) {
        self.resonance = res.clamp(0.0, 0.92);
        self.filter.set_resonance(self.resonance);
    }

    pub fn set_morph(&mut self, morph: f32) {
        self.morph = morph.clamp(0.0, 1.0);
        self.chorus.mix = (0.14 + 0.36 * self.morph).clamp(0.0, 0.6);
        self.reverb
            .set_mix((self.base_reverb_mix + 0.35 * self.morph).clamp(0.0, 0.80));
    }

    pub fn set_reverb_mix(&mut self, mix: f32) {
        self.base_reverb_mix = mix.clamp(0.0, 0.75);
        self.reverb
            .set_mix((self.base_reverb_mix + 0.35 * self.morph).clamp(0.0, 0.80));
    }

    pub fn set_delay_mix(&mut self, mix: f32) {
        self.base_delay_mix = mix.clamp(0.0, 0.75);
        self.delay.set_mix(self.base_delay_mix);
    }

    pub fn sync_bpm(&mut self, bpm: f32) {
        self.delay.sync_bpm(bpm);
    }

    #[inline]
    pub fn next_stereo(&mut self) -> (f32, f32) {
        if self.pulse_env > 0.001 {
            self.pulse_env *= self.pulse_decay;
            self.apply_effective_cutoff();
        } else if self.pulse_env > 0.0 {
            self.pulse_env = 0.0;
            self.apply_effective_cutoff();
        }

        let mut mix_l = 0.0_f32;
        let mut mix_r = 0.0_f32;
        let mut chord_e = 0.0_f32;
        let mut melody_e = 0.0_f32;
        let mut live_e = 0.0_f32;
        let mut active_count: u8 = 0;

        let mut add_voice = |role: VoiceRole, l: f32, r: f32| {
            mix_l += l;
            mix_r += r;
            let amp = l.abs().max(r.abs());
            match role {
                VoiceRole::ChordLoop => chord_e += amp,
                VoiceRole::MelodyLoop => melody_e += amp,
                VoiceRole::Live => live_e += amp,
            }
            active_count = active_count.saturating_add(1);
        };

        for v in &mut self.pad_voices {
            if v.is_active() {
                let role = v.role;
                let (l, r) = v.next_stereo(self.sample_rate);
                add_voice(role, l, r);
            }
        }
        for v in &mut self.epiano_voices {
            if v.is_active() {
                let role = v.role;
                let (l, r) = v.next_stereo(self.sample_rate);
                add_voice(role, l, r);
            }
        }
        for v in &mut self.pluck_voices {
            if v.is_active() {
                let role = v.role;
                let (l, r) = v.next_stereo(self.sample_rate);
                add_voice(role, l, r);
            }
        }
        for v in &mut self.classic_voices {
            if v.is_active() {
                let role = v.role;
                let (l, r) = v.next_stereo(self.sample_rate, self.waveform);
                add_voice(role, l, r);
            }
        }
        if self.bass_live.is_active() {
            let role = self.bass_live.role;
            let (l, r) = self
                .bass_live
                .next_stereo(self.sample_rate, self.norm_cutoff, self.resonance);
            add_voice(role, l, r);
        }
        if self.bass_chord.is_active() {
            let (l, r) = self
                .bass_chord
                .next_stereo(self.sample_rate, self.norm_cutoff, self.resonance);
            add_voice(VoiceRole::ChordLoop, l, r);
        }

        if active_count > 1 {
            let norm = 1.0 / (active_count as f32).sqrt();
            mix_l *= norm;
            mix_r *= norm;
        }

        // Stereo FX chain: Filter -> Chorus -> BPM-Synced Delay -> Reverb -> Soft Saturator
        let (fl, fr) = self.filter.process(mix_l, mix_r);
        let (cl, cr) = self.chorus.process(fl, fr);
        let (dl, dr) = self.delay.process(cl, cr);
        let (rl, rr) = self.reverb.process(dl, dr);

        let accent = 1.0 + 0.22 * self.pulse_env;
        let out_l = (rl * self.master_volume * accent).tanh();
        let out_r = (rr * self.master_volume * accent).tanh();

        // Fast-attack / smooth-release peak followers for GPU VU meters
        let decay = 0.9994;
        self.peak_l = (self.peak_l * decay).max(out_l.abs());
        self.peak_r = (self.peak_r * decay).max(out_r.abs());
        self.level_chord = (self.level_chord * decay).max(chord_e.min(1.0));
        self.level_melody = (self.level_melody * decay).max(melody_e.min(1.0));
        self.level_live = (self.level_live * decay).max(live_e.min(1.0));
        self.last_active_voices = active_count;

        (out_l, out_r)
    }
}

pub struct AudioProcessor {
    pub rack: InstrumentRack,
    pub looper: LoopEngine,
    rx: mpsc::Receiver<EngineEvent>,
    timeline_tx: Option<mpsc::Sender<LoopTimelineSnapshot>>,
    telemetry: Arc<SharedTelemetry>,
    sample_rate: f32,
    last_cutoff: f32,
    last_pitch_bend: f32,
    last_resonance: f32,
    last_morph: f32,
    last_reverb: f32,
    last_delay: f32,
    last_bpm: f32,
    scope_decim: u32,
}

impl AudioProcessor {
    pub fn new(
        sample_rate: f32,
        rx: mpsc::Receiver<EngineEvent>,
        telemetry: Arc<SharedTelemetry>,
        timeline_tx: Option<mpsc::Sender<LoopTimelineSnapshot>>,
    ) -> Self {
        Self {
            rack: InstrumentRack::new(sample_rate),
            looper: LoopEngine::new(),
            rx,
            timeline_tx,
            telemetry,
            sample_rate,
            last_cutoff: -1.0,
            last_pitch_bend: f32::NAN,
            last_resonance: -1.0,
            last_morph: -1.0,
            last_reverb: -1.0,
            last_delay: -1.0,
            last_bpm: -1.0,
            scope_decim: 0,
        }
    }

    fn drain_events_and_sync_params(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                EngineEvent::NoteOn { note, velocity } => {
                    self.rack.note_on_role(note, velocity, VoiceRole::Live);
                    self.looper.on_live_note_on(note, velocity);
                }
                EngineEvent::NoteOff { note } => {
                    self.rack.note_off_role(note, VoiceRole::Live);
                    self.looper.on_live_note_off(note);
                }
                EngineEvent::ChordOn {
                    root,
                    quality,
                    notes,
                    velocity,
                } => {
                    self.rack.chord_on(&notes, velocity, VoiceRole::Live);
                    self.looper.on_live_chord_on(root, quality, &notes, velocity);
                }
                EngineEvent::ChordOff => {
                    self.rack.release_role(VoiceRole::Live);
                    self.looper.on_live_chord_off();
                }
                EngineEvent::Pulse { velocity } => {
                    self.rack.trigger_pulse(velocity);
                }
                EngineEvent::LoopToggle => {
                    self.looper.toggle(&mut self.rack);
                }
                EngineEvent::LoopClear => {
                    self.looper.clear(&mut self.rack);
                }
                EngineEvent::AllNotesOff => {
                    self.rack.all_notes_off();
                }
                EngineEvent::SetWaveform { waveform } => {
                    self.rack.waveform = waveform;
                    self.telemetry
                        .classic_waveform
                        .store(waveform as u8, Ordering::Relaxed);
                }
                EngineEvent::SetLiveInstrument { instrument } => {
                    self.rack.live_instrument = instrument;
                    self.telemetry
                        .live_instrument
                        .store(instrument as u8, Ordering::Relaxed);
                }
                EngineEvent::SetChordInstrument { instrument } => {
                    self.rack.chord_instrument = instrument;
                    self.telemetry
                        .chord_instrument
                        .store(instrument as u8, Ordering::Relaxed);
                }
            }
        }

        let cutoff = SharedTelemetry::load_f32(&self.telemetry.cutoff_bits);
        if (cutoff - self.last_cutoff).abs() > 1e-4 {
            self.rack.set_cutoff(cutoff);
            self.last_cutoff = cutoff;
        }

        let pitch_bend = SharedTelemetry::load_f32(&self.telemetry.pitch_bend_bits);
        if (pitch_bend - self.last_pitch_bend).abs() > 1e-4 || self.last_pitch_bend.is_nan() {
            self.rack.set_pitch_bend(pitch_bend);
            self.last_pitch_bend = pitch_bend;
        }

        let resonance = SharedTelemetry::load_f32(&self.telemetry.resonance_bits);
        if (resonance - self.last_resonance).abs() > 1e-4 {
            self.rack.set_resonance(resonance);
            self.last_resonance = resonance;
        }

        let morph = SharedTelemetry::load_f32(&self.telemetry.morph_bits);
        if (morph - self.last_morph).abs() > 1e-4 {
            self.rack.set_morph(morph);
            self.last_morph = morph;
        }

        let rev = SharedTelemetry::load_f32(&self.telemetry.reverb_mix_bits);
        if (rev - self.last_reverb).abs() > 1e-4 {
            self.rack.set_reverb_mix(rev);
            self.last_reverb = rev;
        }

        let del = SharedTelemetry::load_f32(&self.telemetry.delay_mix_bits);
        if (del - self.last_delay).abs() > 1e-4 {
            self.rack.set_delay_mix(del);
            self.last_delay = del;
        }

        self.rack.master_volume =
            SharedTelemetry::load_f32(&self.telemetry.volume_bits).clamp(0.0, 1.2);

        let bpm = SharedTelemetry::load_f32(&self.telemetry.bpm_bits).clamp(40.0, 220.0);
        if (bpm - self.last_bpm).abs() > 0.05 {
            self.looper.bpm = bpm;
            self.rack.sync_bpm(bpm);
            self.last_bpm = bpm;
        }
    }

    fn publish_telemetry(&mut self) {
        SharedTelemetry::store_f32(&self.telemetry.beat_pos_bits, self.looper.beat_pos);
        SharedTelemetry::store_f32(&self.telemetry.loop_len_bits, self.looper.loop_len_beats);
        self.telemetry
            .loop_state
            .store(self.looper.state as u8, Ordering::Relaxed);
        let (root, quality) = self.looper.active_chord();
        self.telemetry
            .active_chord_root
            .store(root, Ordering::Relaxed);
        self.telemetry
            .active_chord_quality
            .store(quality, Ordering::Relaxed);

        SharedTelemetry::store_f32(&self.telemetry.peak_l_bits, self.rack.peak_l);
        SharedTelemetry::store_f32(&self.telemetry.peak_r_bits, self.rack.peak_r);
        SharedTelemetry::store_f32(&self.telemetry.level_chord_bits, self.rack.level_chord);
        SharedTelemetry::store_f32(&self.telemetry.level_melody_bits, self.rack.level_melody);
        SharedTelemetry::store_f32(&self.telemetry.level_live_bits, self.rack.level_live);
        self.telemetry
            .active_voices
            .store(self.rack.last_active_voices, Ordering::Relaxed);

        if self.looper.snapshot_dirty {
            self.looper.snapshot_dirty = false;
            if let Some(ref tx) = self.timeline_tx {
                let _ = tx.send(LoopTimelineSnapshot {
                    chords: self.looper.chord_summaries(),
                });
            }
        }
    }

    #[inline]
    fn maybe_push_scope(&mut self, mono: f32) {
        // Decimate by 4 (~12 kHz effective scope rate -> ~21ms window across 256 samples)
        self.scope_decim = self.scope_decim.wrapping_add(1);
        if (self.scope_decim & 3) == 0 {
            self.telemetry.push_scope_sample(mono);
        }
    }

    pub fn render_f32(&mut self, data: &mut [f32], channels: usize) {
        self.drain_events_and_sync_params();
        let ch = channels.max(1);
        for chunk in data.chunks_mut(32 * ch) {
            let frames = chunk.len() / ch;
            self.looper
                .advance(frames, self.sample_rate, &mut self.rack);
            for frame in chunk.chunks_mut(ch) {
                let (l, r) = self.rack.next_stereo();
                self.maybe_push_scope(0.5 * (l + r));
                if ch == 1 {
                    frame[0] = 0.5 * (l + r);
                } else {
                    for (idx, s) in frame.iter_mut().enumerate() {
                        *s = if idx % 2 == 0 { l } else { r };
                    }
                }
            }
        }
        self.publish_telemetry();
    }

    pub fn render_i16(&mut self, data: &mut [i16], channels: usize) {
        self.drain_events_and_sync_params();
        let ch = channels.max(1);
        for chunk in data.chunks_mut(32 * ch) {
            let frames = chunk.len() / ch;
            self.looper
                .advance(frames, self.sample_rate, &mut self.rack);
            for frame in chunk.chunks_mut(ch) {
                let (l, r) = self.rack.next_stereo();
                self.maybe_push_scope(0.5 * (l + r));
                let sl = (l.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                let sr = (r.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                if ch == 1 {
                    frame[0] = ((0.5 * (l + r)).clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                } else {
                    for (idx, s) in frame.iter_mut().enumerate() {
                        *s = if idx % 2 == 0 { sl } else { sr };
                    }
                }
            }
        }
        self.publish_telemetry();
    }

    pub fn render_u16(&mut self, data: &mut [u16], channels: usize) {
        self.drain_events_and_sync_params();
        let ch = channels.max(1);
        for chunk in data.chunks_mut(32 * ch) {
            let frames = chunk.len() / ch;
            self.looper
                .advance(frames, self.sample_rate, &mut self.rack);
            for frame in chunk.chunks_mut(ch) {
                let (l, r) = self.rack.next_stereo();
                self.maybe_push_scope(0.5 * (l + r));
                let ul = ((l.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
                let ur = ((r.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
                if ch == 1 {
                    frame[0] = (((0.5 * (l + r)).clamp(-1.0, 1.0) * 0.5 + 0.5)
                        * u16::MAX as f32) as u16;
                } else {
                    for (idx, s) in frame.iter_mut().enumerate() {
                        *s = if idx % 2 == 0 { ul } else { ur };
                    }
                }
            }
        }
        self.publish_telemetry();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::effects::filter::LowPassFilter;
    use crate::audio::looper::LoopState;
    use std::f32::consts::PI;

    fn filtered_rms(sample_rate: f32, cutoff: f32, frequency: f32) -> f32 {
        let mut filter = LowPassFilter::new(sample_rate);
        filter.set_cutoff(cutoff);
        let mut energy = 0.0;
        let count = sample_rate as usize;
        for i in 0..count {
            let input = (2.0 * PI * frequency * i as f32 / sample_rate).sin();
            let output = filter.process(input);
            assert!(output.is_finite());
            if i >= count / 2 {
                energy += output * output;
            }
        }
        (energy / (count / 2) as f32).sqrt()
    }

    #[test]
    fn cutoff_audibly_changes_high_frequency_content() {
        for sample_rate in [44_100.0, 48_000.0] {
            let closed = filtered_rms(sample_rate, 200.0, 3_000.0);
            let open = filtered_rms(sample_rate, 10_000.0, 3_000.0);
            assert!(open > closed * 20.0, "closed={closed}, open={open}");
        }
    }

    #[test]
    fn all_instruments_produce_finite_stereo_audio() {
        for inst in InstrumentId::ALL {
            let mut rack = InstrumentRack::new(48_000.0);
            rack.live_instrument = inst;
            rack.note_on_role(60, 0.9, VoiceRole::Live);
            let mut energy_l = 0.0_f32;
            let mut energy_r = 0.0_f32;
            for _ in 0..2400 {
                let (l, r) = rack.next_stereo();
                assert!(l.is_finite() && r.is_finite());
                energy_l += l * l;
                energy_r += r * r;
            }
            assert!(
                energy_l > 0.01 && energy_r > 0.01,
                "Instrument {:?} silent: l={energy_l}, r={energy_r}",
                inst
            );
        }
    }

    #[test]
    fn chord_loop_ignores_pitch_bend_while_live_bends() {
        let mut rack = InstrumentRack::new(48_000.0);
        rack.chord_instrument = InstrumentId::AmbientPad;
        rack.live_instrument = InstrumentId::ElectricPiano;
        rack.chord_on(&[48, 60, 64, 67], 0.85, VoiceRole::ChordLoop);
        rack.note_on_role(72, 0.9, VoiceRole::Live);
        rack.set_pitch_bend(2.0);

        let loop_c = rack
            .pad_voices
            .iter()
            .find(|v| v.is_active() && v.note == 60 && v.role == VoiceRole::ChordLoop)
            .expect("chord loop pad voice present");
        assert!((loop_c.frequency - loop_c.base_frequency).abs() < 1e-3);

        let live_c = rack
            .epiano_voices
            .iter()
            .find(|v| v.is_active() && v.note == 72 && v.role == VoiceRole::Live)
            .expect("live epiano voice present");
        assert!(live_c.frequency > live_c.base_frequency * 1.1);
    }

    #[test]
    fn tail_preserving_instrument_switch_keeps_existing_tail_alive() {
        let mut rack = InstrumentRack::new(48_000.0);
        rack.live_instrument = InstrumentId::ElectricPiano;
        rack.note_on_role(64, 0.9, VoiceRole::Live);
        // Switch live instrument while Rhodes note is sustaining
        rack.live_instrument = InstrumentId::Pluck;
        rack.note_on_role(67, 0.9, VoiceRole::Live);

        assert!(rack.epiano_voices.iter().any(|v| v.is_active()));
        assert!(rack.pluck_voices.iter().any(|v| v.is_active()));
    }

    #[test]
    fn recording_base_waits_for_first_chord_and_quantizes_proportionally() {
        let mut rack = InstrumentRack::new(48_000.0);
        let mut looper = LoopEngine::new();
        looper.bpm = 120.0;

        looper.toggle(&mut rack);
        assert_eq!(looper.state, LoopState::RecordingBase);
        assert!(looper.base_armed);

        looper.advance(48_000, 48_000.0, &mut rack);
        assert_eq!(looper.beat_pos, 0.0);

        looper.on_live_chord_on(0, 0, &[48, 60, 64, 67], 0.85);
        assert!(!looper.base_armed);
        looper.advance(60_000, 48_000.0, &mut rack); // 2.5 beats
        looper.on_live_chord_on(7, 0, &[55, 67, 71, 74], 0.85);
        looper.advance(60_000, 48_000.0, &mut rack); // 5.0 beats -> quantizes to 4.0
        looper.toggle(&mut rack);

        assert_eq!(looper.state, LoopState::Playing);
        assert_eq!(looper.loop_len_beats, 4.0);
        assert_eq!(looper.chord_events.len(), 2);
        assert!((looper.chord_events[0].start_beat - 0.0).abs() < 1e-3);
        assert!((looper.chord_events[1].start_beat - 2.0).abs() < 1e-3);
        assert!((looper.chord_events[1].duration_beats - 2.0).abs() < 1e-3);
    }

    #[test]
    fn bpm_time_stretch_changes_loop_speed_without_changing_note_pitch() {
        let mut rack = InstrumentRack::new(48_000.0);
        let mut looper = LoopEngine::new();
        looper.bpm = 60.0;
        looper.toggle(&mut rack);
        looper.on_live_chord_on(0, 0, &[48, 60, 64, 67], 0.85);
        looper.advance(48_000 * 4, 48_000.0, &mut rack);
        looper.toggle(&mut rack);

        let freq_before = rack
            .pad_voices
            .iter()
            .find(|v| v.is_active() && v.note == 60)
            .unwrap()
            .frequency;

        looper.bpm = 120.0;
        looper.advance(24_000, 48_000.0, &mut rack);
        assert!((looper.beat_pos - 1.0).abs() < 1e-3);

        let freq_after = rack
            .pad_voices
            .iter()
            .find(|v| v.is_active() && v.note == 60)
            .unwrap()
            .frequency;
        assert!((freq_before - freq_after).abs() < 1e-4);
    }
}
