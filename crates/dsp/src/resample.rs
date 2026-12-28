//! Running part of the chain at several times the sample rate, so that the harmonics made by
//! clipping have room above the audible range and can be filtered off instead of folding back.

use std::f64::consts::PI;

/// The oversampling factor.
pub const TIMES: usize = 4;
const TAPS: usize = 96;

/// The taps that meet a real sample on the way up: the others would multiply zeros.
const PER_PHASE: usize = TAPS / TIMES;

pub struct Oversampler {
    kernel: [f64; TAPS],
    /// The last inputs, newest first.
    up: [f64; PER_PHASE],
    /// The last fast samples, written twice so that any `TAPS` of them lie in a row.
    down: [f64; 2 * TAPS],
    at: usize,
}

impl Default for Oversampler {
    fn default() -> Self {
        // A windowed sinc that cuts just below the original half sample rate.
        let cutoff = 0.45 / TIMES as f64;
        let mut kernel: [f64; TAPS] = std::array::from_fn(|i| {
            let t = i as f64 - (TAPS as f64 - 1.0) / 2.0;
            let sinc = (2.0 * PI * cutoff * t).sin() / (PI * t);
            let phase = 2.0 * PI * i as f64 / (TAPS as f64 - 1.0);
            sinc * (0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
        });
        let sum: f64 = kernel.iter().sum();
        kernel.iter_mut().for_each(|k| *k /= sum);
        Oversampler {
            kernel,
            up: [0.0; PER_PHASE],
            down: [0.0; 2 * TAPS],
            at: 0,
        }
    }
}

impl Oversampler {
    // ANCHOR: oversample
    /// Feeds one sample through `process`, which runs `TIMES` times as fast.
    pub fn advance(&mut self, input: f64, mut process: impl FnMut(f64) -> f64) -> f64 {
        self.up.copy_within(..PER_PHASE - 1, 1);
        self.up[0] = input;
        let mut out = 0.0;
        for phase in 0..TIMES {
            // On the way up, zeros go between the real samples and a low-pass filter fills in
            // the curve. Only the taps that land on a real sample need computing.
            let taps = self.kernel[phase..].iter().step_by(TIMES);
            let fine: f64 = taps.zip(&self.up).map(|(k, x)| k * x).sum();
            let made = process(fine * TIMES as f64);
            self.at = if self.at == 0 { TAPS - 1 } else { self.at - 1 };
            self.down[self.at] = made;
            self.down[self.at + TAPS] = made;
            // Filter again before throwing samples away, and keep every fourth.
            if phase == 0 {
                let recent = &self.down[self.at..self.at + TAPS];
                out = self.kernel.iter().zip(recent).map(|(k, x)| k * x).sum();
            }
        }
        out
    }
    // ANCHOR_END: oversample
}
