use std::f32::consts::PI;

/// Warm Stereo LFO Chorus (zero allocations after init)
#[derive(Debug, Clone)]
pub struct StereoChorus {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
    sample_rate: f32,
    lfo_phase: f32,
    pub rate_hz: f32,
    pub depth_ms: f32,
    pub mix: f32,
}

impl StereoChorus {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let len = ((sr * 0.05) as usize).max(64);
        Self {
            buf_l: vec![0.0; len],
            buf_r: vec![0.0; len],
            write_idx: 0,
            sample_rate: sr,
            lfo_phase: 0.0,
            rate_hz: 0.65,
            depth_ms: 3.2,
            mix: 0.22,
        }
    }

    #[inline]
    fn read_interp(buf: &[f32], write_idx: usize, delay_samples: f32) -> f32 {
        let len = buf.len();
        let pos = (write_idx as f32 - delay_samples).rem_euclid(len as f32);
        let i0 = pos as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = pos - pos.floor();
        buf[i0] * (1.0 - frac) + buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.buf_l[self.write_idx] = in_l;
        self.buf_r[self.write_idx] = in_r;

        if self.mix <= 0.001 {
            self.write_idx = (self.write_idx + 1) % self.buf_l.len();
            return (in_l, in_r);
        }

        let lfo_l = (self.lfo_phase * 2.0 * PI).sin();
        let lfo_r = ((self.lfo_phase + 0.25) * 2.0 * PI).sin(); // 90 deg stereo quadrature

        let base_ms = 11.0;
        let max_d = (self.buf_l.len() - 3) as f32;
        let d_l = ((base_ms + lfo_l * self.depth_ms) * 0.001 * self.sample_rate).clamp(2.0, max_d);
        let d_r = ((base_ms + lfo_r * self.depth_ms) * 0.001 * self.sample_rate).clamp(2.0, max_d);

        let wet_l = Self::read_interp(&self.buf_l, self.write_idx, d_l);
        let wet_r = Self::read_interp(&self.buf_r, self.write_idx, d_r);

        self.write_idx = (self.write_idx + 1) % self.buf_l.len();
        self.lfo_phase += self.rate_hz / self.sample_rate;
        if self.lfo_phase >= 1.0 {
            self.lfo_phase -= 1.0;
        }

        let m = self.mix.clamp(0.0, 0.7);
        (in_l * (1.0 - m) + wet_l * m, in_r * (1.0 - m) + wet_r * m)
    }
}
