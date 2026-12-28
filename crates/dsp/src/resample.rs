//! Running part of the chain at several times the sample rate, so that the harmonics made by
//! clipping have room above the audible range and can be filtered off instead of folding back.

use std::f64::consts::PI;

const TAPS: usize = 96;

pub struct Oversampler {
    /// How many times faster the inside runs.
    times: usize,
    kernel: [f64; TAPS],
    /// The last inputs, newest first. Going up, only the taps that meet a real sample are
    /// computed: the others would multiply zeros.
    up: [f64; TAPS / 2],
    /// The last fast samples, written twice so that any `TAPS` of them lie in a row.
    down: [f64; 2 * TAPS],
    at: usize,
}

impl Oversampler {
    /// `times` is 2 or 4.
    pub fn new(times: usize) -> Self {
        assert!(times == 2 || times == 4);
        // A windowed sinc that cuts just below the original half sample rate.
        let cutoff = 0.45 / times as f64;
        let mut kernel: [f64; TAPS] = std::array::from_fn(|i| {
            let t = i as f64 - (TAPS as f64 - 1.0) / 2.0;
            let sinc = (2.0 * PI * cutoff * t).sin() / (PI * t);
            let phase = 2.0 * PI * i as f64 / (TAPS as f64 - 1.0);
            sinc * (0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
        });
        let sum: f64 = kernel.iter().sum();
        kernel.iter_mut().for_each(|k| *k /= sum);
        Oversampler {
            times,
            kernel,
            up: [0.0; TAPS / 2],
            down: [0.0; 2 * TAPS],
            at: 0,
        }
    }

    // ANCHOR: oversample
    /// Feeds one sample through `process`, which runs `times` times as fast.
    pub fn advance(&mut self, input: f64, mut process: impl FnMut(f64) -> f64) -> f64 {
        let (times, per_phase) = (self.times, TAPS / self.times);
        self.up.copy_within(..per_phase - 1, 1);
        self.up[0] = input;
        let mut out = 0.0;
        for phase in 0..times {
            // On the way up, zeros go between the real samples and a low-pass filter fills in
            // the curve. Only the taps that land on a real sample need computing.
            let taps = self.kernel[phase..].iter().step_by(times);
            let fine: f64 = taps.zip(&self.up[..per_phase]).map(|(k, x)| k * x).sum();
            let made = process(fine * times as f64);
            self.at = if self.at == 0 { TAPS - 1 } else { self.at - 1 };
            self.down[self.at] = made;
            self.down[self.at + TAPS] = made;
            // Filter again before throwing samples away, and keep one in `times`.
            if phase == 0 {
                let recent = &self.down[self.at..self.at + TAPS];
                out = self.kernel.iter().zip(recent).map(|(k, x)| k * x).sum();
            }
        }
        out
    }
    // ANCHOR_END: oversample
}
