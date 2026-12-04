use crate::audio::instruments::VoiceRole;
use crate::audio::InstrumentRack;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LoopState {
    Idle = 0,
    RecordingBase = 1,
    Playing = 2,
    Overdubbing = 3,
}

#[derive(Debug, Clone)]
pub struct ChordLoopEvent {
    pub start_beat: f32,
    pub duration_beats: f32,
    pub root: u8,
    pub quality: u8,
    pub notes: Vec<u8>,
    pub velocity: f32,
}

#[derive(Debug, Clone)]
pub struct MelodyLoopEvent {
    pub start_beat: f32,
    pub duration_beats: f32,
    pub note: u8,
    pub velocity: f32,
}

pub struct LoopEngine {
    pub state: LoopState,
    pub bpm: f32,
    pub beat_pos: f32,
    pub loop_len_beats: f32,
    pub base_armed: bool,
    pub chord_events: Vec<ChordLoopEvent>,
    pub melody_events: Vec<MelodyLoopEvent>,
    open_chord: Option<ChordLoopEvent>,
    open_melody: Option<(u8, f32, f32)>,
    playing_chord_idx: Option<usize>,
    playing_melody_indices: Vec<usize>,
    scratch_melody_active: Vec<usize>,
    live_chord_info: Option<(u8, u8, Vec<u8>, f32)>,
    pub snapshot_dirty: bool,
}

impl LoopEngine {
    pub fn new() -> Self {
        Self {
            state: LoopState::Idle,
            bpm: 96.0,
            beat_pos: 0.0,
            loop_len_beats: 0.0,
            base_armed: false,
            chord_events: Vec::with_capacity(64),
            melody_events: Vec::with_capacity(128),
            open_chord: None,
            open_melody: None,
            playing_chord_idx: None,
            playing_melody_indices: Vec::with_capacity(16),
            scratch_melody_active: Vec::with_capacity(16),
            live_chord_info: None,
            snapshot_dirty: false,
        }
    }

    pub fn on_live_chord_on(&mut self, root: u8, quality: u8, notes: &[u8], velocity: f32) {
        self.live_chord_info = Some((root, quality, notes.to_vec(), velocity));
        if self.state == LoopState::RecordingBase {
            if self.base_armed {
                self.base_armed = false;
                self.beat_pos = 0.0;
            }
            if let Some(mut open) = self.open_chord.take() {
                open.duration_beats = (self.beat_pos - open.start_beat).max(0.12);
                self.chord_events.push(open);
            }
            self.open_chord = Some(ChordLoopEvent {
                start_beat: self.beat_pos,
                duration_beats: 0.25,
                root,
                quality,
                notes: notes.to_vec(),
                velocity,
            });
            self.snapshot_dirty = true;
        }
    }

    pub fn on_live_chord_off(&mut self) {
        self.live_chord_info = None;
        if self.state == LoopState::RecordingBase && !self.base_armed {
            if let Some(mut open) = self.open_chord.take() {
                open.duration_beats = (self.beat_pos - open.start_beat).max(0.12);
                self.chord_events.push(open);
                self.snapshot_dirty = true;
            }
        }
    }

    pub fn on_live_note_on(&mut self, note: u8, velocity: f32) {
        if self.state == LoopState::Overdubbing && self.loop_len_beats >= 4.0 {
            if let Some((prev_note, start_beat, vel)) = self.open_melody.take() {
                self.push_melody_event(prev_note, start_beat, self.beat_pos, vel);
            }
            self.open_melody = Some((note, self.beat_pos, velocity));
        }
    }

    pub fn on_live_note_off(&mut self, note: u8) {
        if self.state == LoopState::Overdubbing && self.loop_len_beats >= 4.0 {
            if let Some((open_note, start_beat, vel)) = self.open_melody {
                if open_note == note {
                    self.open_melody = None;
                    self.push_melody_event(open_note, start_beat, self.beat_pos, vel);
                }
            }
        }
    }

    fn push_melody_event(&mut self, note: u8, start_beat: f32, end_beat: f32, velocity: f32) {
        let len = self.loop_len_beats.max(4.0);
        let dur = if end_beat >= start_beat {
            (end_beat - start_beat).max(0.15)
        } else {
            (len - start_beat).max(0.15)
        };
        let clamped_dur = dur.min((len - start_beat).max(0.15));
        self.melody_events.push(MelodyLoopEvent {
            start_beat,
            duration_beats: clamped_dur,
            note,
            velocity,
        });
    }

    pub fn toggle(&mut self, rack: &mut InstrumentRack) {
        match self.state {
            LoopState::Idle => {
                self.chord_events.clear();
                self.melody_events.clear();
                self.open_chord = None;
                self.open_melody = None;
                self.playing_chord_idx = None;
                self.playing_melody_indices.clear();
                self.beat_pos = 0.0;
                self.loop_len_beats = 0.0;
                self.state = LoopState::RecordingBase;

                if let Some((root, quality, ref notes, vel)) = self.live_chord_info {
                    self.base_armed = false;
                    self.open_chord = Some(ChordLoopEvent {
                        start_beat: 0.0,
                        duration_beats: 0.25,
                        root,
                        quality,
                        notes: notes.clone(),
                        velocity: vel,
                    });
                } else {
                    self.base_armed = true;
                }
                self.snapshot_dirty = true;
            }
            LoopState::RecordingBase => {
                if self.base_armed && self.chord_events.is_empty() && self.open_chord.is_none() {
                    self.state = LoopState::Idle;
                    self.base_armed = false;
                    self.beat_pos = 0.0;
                    self.snapshot_dirty = true;
                    return;
                }

                if let Some(mut open) = self.open_chord.take() {
                    open.duration_beats = (self.beat_pos - open.start_beat).max(0.15);
                    self.chord_events.push(open);
                }

                if self.chord_events.is_empty() {
                    self.state = LoopState::Idle;
                    self.base_armed = false;
                    self.beat_pos = 0.0;
                    self.snapshot_dirty = true;
                    return;
                }

                let raw_len = self.beat_pos.max(1.0);
                let q_len = ((raw_len / 4.0).round().max(1.0)) * 4.0;
                let scale = q_len / raw_len;

                for ev in &mut self.chord_events {
                    ev.start_beat = (ev.start_beat * scale).clamp(0.0, q_len - 0.1);
                    let scaled_dur = (ev.duration_beats * scale).max(0.25);
                    ev.duration_beats = scaled_dur.min((q_len - ev.start_beat).max(0.1));
                }

                rack.release_role(VoiceRole::Live);
                self.loop_len_beats = q_len;
                self.beat_pos = 0.0;
                self.playing_chord_idx = None;
                self.playing_melody_indices.clear();
                self.state = LoopState::Playing;
                self.snapshot_dirty = true;
                self.sync_voices_at_current_beat(rack);
            }
            LoopState::Playing => {
                self.state = LoopState::Overdubbing;
            }
            LoopState::Overdubbing => {
                if let Some((note, start_beat, vel)) = self.open_melody.take() {
                    self.push_melody_event(note, start_beat, self.beat_pos, vel);
                }
                self.state = LoopState::Playing;
            }
        }
    }

    pub fn clear(&mut self, rack: &mut InstrumentRack) {
        rack.release_role(VoiceRole::ChordLoop);
        rack.release_role(VoiceRole::MelodyLoop);
        self.state = LoopState::Idle;
        self.beat_pos = 0.0;
        self.loop_len_beats = 0.0;
        self.base_armed = false;
        self.chord_events.clear();
        self.melody_events.clear();
        self.open_chord = None;
        self.open_melody = None;
        self.playing_chord_idx = None;
        self.playing_melody_indices.clear();
        self.snapshot_dirty = true;
    }

    pub fn advance(&mut self, frames: usize, sample_rate: f32, rack: &mut InstrumentRack) {
        if frames == 0 || sample_rate <= 0.0 {
            return;
        }
        let d_beats = (frames as f32 / sample_rate) * (self.bpm.clamp(40.0, 220.0) / 60.0);

        match self.state {
            LoopState::Idle => {}
            LoopState::RecordingBase => {
                if !self.base_armed {
                    self.beat_pos += d_beats;
                }
            }
            LoopState::Playing | LoopState::Overdubbing => {
                if self.loop_len_beats < 4.0 {
                    return;
                }
                let prev_beat = self.beat_pos;
                self.beat_pos += d_beats;
                if self.beat_pos >= self.loop_len_beats {
                    self.beat_pos %= self.loop_len_beats;
                    if self.beat_pos < prev_beat {
                        if let Some((_, start_beat, _)) = self.open_melody {
                            if let Some((n, _, v)) = self.open_melody.take() {
                                self.push_melody_event(n, start_beat, self.loop_len_beats, v);
                                self.open_melody = Some((n, 0.0, v));
                            }
                        }
                        self.playing_chord_idx = None;
                        for &idx in &self.playing_melody_indices {
                            if let Some(ev) = self.melody_events.get(idx) {
                                rack.note_off_role(ev.note, VoiceRole::MelodyLoop);
                            }
                        }
                        self.playing_melody_indices.clear();
                    }
                }
                self.sync_voices_at_current_beat(rack);
            }
        }
    }

    fn sync_voices_at_current_beat(&mut self, rack: &mut InstrumentRack) {
        let active_chord = self.chord_events.iter().position(|ev| {
            self.beat_pos >= ev.start_beat && self.beat_pos < ev.start_beat + ev.duration_beats
        });

        if active_chord != self.playing_chord_idx {
            match active_chord {
                Some(idx) => {
                    let ev = &self.chord_events[idx];
                    rack.chord_on(&ev.notes, ev.velocity, VoiceRole::ChordLoop);
                }
                None => {
                    rack.release_role(VoiceRole::ChordLoop);
                }
            }
            self.playing_chord_idx = active_chord;
        }

        self.scratch_melody_active.clear();
        for (idx, ev) in self.melody_events.iter().enumerate() {
            if self.beat_pos >= ev.start_beat && self.beat_pos < ev.start_beat + ev.duration_beats {
                self.scratch_melody_active.push(idx);
                if !self.playing_melody_indices.contains(&idx) {
                    rack.note_on_role(ev.note, ev.velocity, VoiceRole::MelodyLoop);
                }
            }
        }
        for &old_idx in &self.playing_melody_indices {
            if !self.scratch_melody_active.contains(&old_idx) {
                if let Some(ev) = self.melody_events.get(old_idx) {
                    rack.note_off_role(ev.note, VoiceRole::MelodyLoop);
                }
            }
        }
        std::mem::swap(&mut self.playing_melody_indices, &mut self.scratch_melody_active);
    }

    pub fn active_chord(&self) -> (u8, u8) {
        if matches!(self.state, LoopState::Playing | LoopState::Overdubbing) {
            if let Some(idx) = self.playing_chord_idx {
                if let Some(ev) = self.chord_events.get(idx) {
                    return (ev.root, ev.quality);
                }
            }
        }
        if let Some((root, quality, _, _)) = self.live_chord_info {
            return (root, quality);
        }
        (255, 0)
    }

    pub fn chord_summaries(&self) -> Vec<(f32, f32, u8, u8)> {
        let mut out: Vec<(f32, f32, u8, u8)> = self
            .chord_events
            .iter()
            .map(|e| (e.start_beat, e.duration_beats, e.root, e.quality))
            .collect();
        if let Some(ref open) = self.open_chord {
            let dur = (self.beat_pos - open.start_beat).max(0.25);
            out.push((open.start_beat, dur, open.root, open.quality));
        }
        out
    }
}
