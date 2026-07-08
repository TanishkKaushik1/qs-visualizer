use rustfft::{FftPlanner, num_complex::Complex};

pub struct FFTProcessor {
    size: usize,
    fft: std::sync::Arc<dyn rustfft::Fft<f32>>,
}

impl FFTProcessor {
    pub fn new(size: usize) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(size);

        Self { size, fft }
    }

    pub fn process(&self, input: &[f32]) -> Vec<f32> {
        let mut buffer: Vec<Complex<f32>> = input
            .iter()
            .take(self.size)
            .map(|&x| Complex { re: x, im: 0.0 })
            .collect();

        buffer.resize(self.size, Complex { re: 0.0, im: 0.0 });

        self.fft.process(&mut buffer);

        buffer.iter().map(|c| c.norm()).collect()
    }
}
pub fn to_bars(spectrum: &[f32], bars: usize) -> Vec<f32> {
    let mut result = vec![0.0; bars];

    for (i, &val) in spectrum.iter().enumerate().take(spectrum.len() / 2) {
        let freq = i as f32 / (spectrum.len() as f32 / 2.0);

let log_index = (freq.powf(0.4) * bars as f32) as usize;

let idx = log_index.min(bars - 1);
        result[idx] += val;
    }

    result
}