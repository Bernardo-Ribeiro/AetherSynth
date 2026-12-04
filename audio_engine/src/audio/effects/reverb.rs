/// Lightweight Stereo Algorithmic Reverb (Schroeder/Freeverb style)
/// 4 damped parallel comb filters + 2 series allpass diffusers per stereo channel.
/// Pre-allocated buffers: zero heap allocation in the real-time audio callback.

#[derive(Debug, Clone)]
struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filter_store: f32,
    feedback: f32,
    damp1: f32,
    damp2: f32,
}

impl CombFilter {
    fn new(len: usize, feedback: f32, damp: f32) -> Self {
        Self {
            buf: vec![0.0; len.max(16)],
            idx: 0,
            filter_store: 0.0,
            feedback,
            damp1: damp,
            damp2: 1.0 - damp,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.filter_store = out * self.damp2 + self.filter_store * self.damp1;
        self.buf[self.idx] = input + self.filter_store * self.feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

#[derive(Debug, Clone)]
struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
}

impl AllpassFilter {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(16)],
            idx: 0,
            feedback: 0.5,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let out = -input + buf_out;
        self.buf[self.idx] = input + buf_out * self.feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct StereoReverb {
    combs_l: [CombFilter; 4],
    combs_r: [CombFilter; 4],
    allpasses_l: [AllpassFilter; 2],
    allpasses_r: [AllpassFilter; 2],
    pub mix: f32,
}

impl StereoReverb {
    pub fn new(sample_rate: f32) -> Self {
        let scale = (sample_rate.max(8_000.0)) / 44_100.0;
        let s = |n: usize| ((n as f32 * scale) as usize).max(16);
        let spread = 23; // Stereo decorrelation offset

        let fb = 0.84;
        let damp = 0.28;

        Self {
            combs_l: [
                CombFilter::new(s(1116), fb, damp),
                CombFilter::new(s(1277), fb, damp),
                CombFilter::new(s(1422), fb, damp),
                CombFilter::new(s(1617), fb, damp),
            ],
            combs_r: [
                CombFilter::new(s(1116 + spread), fb, damp),
                CombFilter::new(s(1277 + spread), fb, damp),
                CombFilter::new(s(1422 + spread), fb, damp),
                CombFilter::new(s(1617 + spread), fb, damp),
            ],
            allpasses_l: [AllpassFilter::new(s(556)), AllpassFilter::new(s(341))],
            allpasses_r: [
                AllpassFilter::new(s(556 + spread)),
                AllpassFilter::new(s(341 + spread)),
            ],
            mix: 0.24,
        }
    }

    pub fn set_mix(&mut self, mix: f32) {
        self.mix = mix.clamp(0.0, 0.85);
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        if self.mix <= 0.001 {
            return (in_l, in_r);
        }

        let input = (in_l + in_r) * 0.25;
        let mut wet_l = 0.0;
        let mut wet_r = 0.0;
        for c in &mut self.combs_l {
            wet_l += c.process(input);
        }
        for c in &mut self.combs_r {
            wet_r += c.process(input);
        }
        for ap in &mut self.allpasses_l {
            wet_l = ap.process(wet_l);
        }
        for ap in &mut self.allpasses_r {
            wet_r = ap.process(wet_r);
        }

        wet_l *= 0.45;
        wet_r *= 0.45;

        let m = self.mix;
        let dry = 1.0 - m * 0.45;
        (in_l * dry + wet_l * m, in_r * dry + wet_r * m)
    }
}
