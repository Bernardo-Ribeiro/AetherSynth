use std::f32::consts::PI;

/// State Variable Low-Pass Filter (mono channel core)
#[derive(Debug, Clone)]
pub struct LowPassFilter {
    pub cutoff: f32,
    pub resonance: f32,
    s1: f32,
    s2: f32,
    g: f32,
    target_g: f32,
    smoothing: f32,
    sample_rate: f32,
}

impl LowPassFilter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let cutoff = 5000.0_f32.min(sr * 0.45);
        let g = (PI * cutoff / sr).tan();
        Self {
            cutoff,
            resonance: 0.1,
            s1: 0.0,
            s2: 0.0,
            g,
            target_g: g,
            smoothing: 1.0 - (-1.0 / (0.02 * sr)).exp(),
            sample_rate: sr,
        }
    }

    pub fn set_cutoff(&mut self, cutoff_hz: f32) {
        self.cutoff = cutoff_hz.clamp(40.0, 18000.0_f32.min(self.sample_rate * 0.45));
        self.target_g = (PI * self.cutoff / self.sample_rate).tan();
    }

    pub fn set_resonance(&mut self, res: f32) {
        self.resonance = res.clamp(0.0, 0.92);
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        self.g += self.smoothing * (self.target_g - self.g);
        let k = 2.0 - 1.8 * self.resonance;
        let a1 = 1.0 / (1.0 + self.g * (self.g + k));
        let v1 = a1 * (self.s1 + self.g * (input - self.s2));
        let v2 = self.s2 + self.g * v1;
        self.s1 = 2.0 * v1 - self.s1;
        self.s2 = 2.0 * v2 - self.s2;
        if !v2.is_finite() {
            self.s1 = 0.0;
            self.s2 = 0.0;
            return 0.0;
        }
        v2
    }
}

/// Stereo paired Low-Pass SVF
#[derive(Debug, Clone)]
pub struct StereoLowPassFilter {
    pub left: LowPassFilter,
    pub right: LowPassFilter,
}

impl StereoLowPassFilter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            left: LowPassFilter::new(sample_rate),
            right: LowPassFilter::new(sample_rate),
        }
    }

    pub fn set_cutoff(&mut self, cutoff_hz: f32) {
        self.left.set_cutoff(cutoff_hz);
        self.right.set_cutoff(cutoff_hz);
    }

    pub fn set_resonance(&mut self, res: f32) {
        self.left.set_resonance(res);
        self.right.set_resonance(res);
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        (self.left.process(l), self.right.process(r))
    }
}
