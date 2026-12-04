/// Stereo BPM-Synced Ping-Pong Delay (zero allocation after construction)
#[derive(Debug, Clone)]
pub struct StereoDelay {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
    sample_rate: f32,
    delay_samples_l: f32,
    delay_samples_r: f32,
    target_samples_l: f32,
    target_samples_r: f32,
    pub feedback: f32,
    pub mix: f32,
    damp_l: f32,
    damp_r: f32,
}

impl StereoDelay {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        // Max 1.5s delay line pre-allocated so BPM changes never allocate
        let max_len = ((sr * 1.5) as usize).max(128);
        let init_l = (sr * 0.3125).min((max_len - 4) as f32);
        let init_r = (sr * 0.46875).min((max_len - 4) as f32);
        Self {
            buf_l: vec![0.0; max_len],
            buf_r: vec![0.0; max_len],
            write_idx: 0,
            sample_rate: sr,
            delay_samples_l: init_l,
            delay_samples_r: init_r,
            target_samples_l: init_l,
            target_samples_r: init_r,
            feedback: 0.34,
            mix: 0.18,
            damp_l: 0.0,
            damp_r: 0.0,
        }
    }

    /// Sync left to 1/8 note and right to dotted 1/8 note (lush stereo ping-pong)
    pub fn sync_bpm(&mut self, bpm: f32) {
        let beat_sec = 60.0 / bpm.clamp(40.0, 220.0);
        let max_s = (self.buf_l.len() - 4) as f32;
        self.target_samples_l = (beat_sec * 0.5 * self.sample_rate).clamp(64.0, max_s);
        self.target_samples_r = (beat_sec * 0.75 * self.sample_rate).clamp(64.0, max_s);
    }

    pub fn set_mix(&mut self, mix: f32) {
        self.mix = mix.clamp(0.0, 0.75);
    }

    #[inline]
    fn read_interp(buf: &[f32], write_idx: usize, delay_samples: f32) -> f32 {
        let len = buf.len();
        let read_pos = (write_idx as f32 - delay_samples).rem_euclid(len as f32);
        let i0 = read_pos as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = read_pos - read_pos.floor();
        buf[i0] * (1.0 - frac) + buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        if self.mix <= 0.001 {
            return (in_l, in_r);
        }

        // Smooth delay-time glide to avoid clicks when BPM changes
        self.delay_samples_l += 0.0015 * (self.target_samples_l - self.delay_samples_l);
        self.delay_samples_r += 0.0015 * (self.target_samples_r - self.delay_samples_r);

        let dl = Self::read_interp(&self.buf_l, self.write_idx, self.delay_samples_l);
        let dr = Self::read_interp(&self.buf_r, self.write_idx, self.delay_samples_r);

        // One-pole low-pass damping on feedback tail for warm analog echo
        self.damp_l += 0.35 * (dl - self.damp_l);
        self.damp_r += 0.35 * (dr - self.damp_r);

        // Cross-fed ping-pong feedback
        self.buf_l[self.write_idx] = in_l + self.damp_r * self.feedback;
        self.buf_r[self.write_idx] = in_r + self.damp_l * self.feedback;
        self.write_idx = (self.write_idx + 1) % self.buf_l.len();

        let dry = 1.0 - self.mix * 0.5;
        (in_l * dry + dl * self.mix, in_r * dry + dr * self.mix)
    }
}
