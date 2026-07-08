mod audio;
mod fft;
mod smoothing;
mod output;

use fft::{FFTProcessor, to_bars};
use smoothing::Smoother;

const FFT_SIZE: usize = 1024;
const BARS: usize = 32;

fn normalize(mut data: Vec<f32>) -> Vec<f32> {
    let max = data.iter().cloned().fold(0.0, f32::max);

    if max > 0.0 {
        for v in data.iter_mut() {
            *v /= max;
        }
    }

    for v in data.iter_mut() {
        if *v > 1.0 {
            *v = 1.0;
        }
        if *v < 0.0 {
            *v = 0.0;
        }
    }
    for v in data.iter_mut() {
    if *v < 0.02 {
        *v = 0.0;
        }
    }
    data
}

fn main() {
    let fft = FFTProcessor::new(FFT_SIZE);
    let mut smoother = Smoother::new(BARS, 0.5);

    audio::start_audio_stream(move |data| {
        let spectrum = fft.process(data);

        let bars = to_bars(&spectrum, BARS);

        let smoothed = smoother.apply(bars);

        let normalized = normalize(smoothed);

        output::emit(&normalized);
    });
}