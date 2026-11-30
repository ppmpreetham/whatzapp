const HALF: usize = 16;

pub struct Resampler {
    step: f64,
    cutoff: f64,
    at: f64,
    tail: Vec<f32>,
}

impl Resampler {
    pub fn new(from: f64, to: f64) -> Self {
        Self { step: from / to, cutoff: (to / from).min(1.0), at: HALF as f64, tail: vec![0.0; HALF] }
    }

    pub fn push(&mut self, input: &[f32]) -> Vec<f32> {
        self.tail.extend_from_slice(input);
        let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 1);
        while self.at as usize + HALF < self.tail.len() {
            let first = self.at as usize + 1 - HALF;
            out.push(self.tail[first..first + 2 * HALF].iter().enumerate().map(|(i, s)| s * self.weight(self.at - (first + i) as f64)).sum());
            self.at += self.step;
        }
        let spent = self.at as usize + 1 - HALF;
        self.tail.drain(..spent);
        self.at -= spent as f64;
        out
    }

    fn weight(&self, distance: f64) -> f32 {
        let x = distance * self.cutoff * std::f64::consts::PI;
        let sinc = if x == 0.0 { 1.0 } else { x.sin() / x };
        let window = 0.5 + 0.5 * (distance / HALF as f64 * std::f64::consts::PI).cos();
        (sinc * window * self.cutoff) as f32
    }
}
