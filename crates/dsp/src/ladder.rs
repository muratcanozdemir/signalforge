//! The four-pole "ladder" low-pass filter with feedback, after Robert Moog's transistor circuit.

use crate::flush::flush;
use std::f64::consts::PI;

/// Four one-pole low-pass stages in a row, with the output fed back to the input, inverted.
#[derive(Clone, Copy, Default)]
pub struct Ladder {
    state: [f64; 4],
}

impl Ladder {
    // ANCHOR: ladder
    /// `cutoff` is in Hz. `feedback` is 0 for none; at 4 the filter rings by itself.
    pub fn advance(&mut self, input: f64, cutoff: f64, feedback: f64, sample_rate: f64) -> f64 {
        // Trapezoidal integration, with the cutoff pre-warped so that it lands exactly.
        let g = (PI * cutoff.min(0.45 * sample_rate) / sample_rate).tan();
        let gain = g / (1.0 + g);
        // The output is gain⁴ · u plus what the four states already hold. Solving for the
        // feedback this way uses this sample's output, not the last one's.
        let held = self
            .state
            .iter()
            .fold(0.0, |sum, s| sum * gain + s * (1.0 - gain));
        let u = (input - feedback * held) / (1.0 + feedback * gain.powi(4));
        // The transistors clip softly, which keeps self-oscillation bounded.
        let mut x = u.tanh();
        for s in &mut self.state {
            let v = (x - *s) * gain;
            x = v + *s;
            *s = flush(x + v);
        }
        x
    }
    // ANCHOR_END: ladder
}

/// The gain of the filter at `hz` for signals small enough not to clip.
pub fn response(hz: f64, cutoff: f64, feedback: f64, sample_rate: f64) -> f64 {
    // Each stage is 1 / (1 + j·w), with w the warped frequency over the warped cutoff.
    let w = (PI * hz / sample_rate).tan() / (PI * cutoff / sample_rate).tan();
    // (1 + j·w)⁴ + feedback
    let (re, im) = (1.0 - w * w, 2.0 * w);
    let (re, im) = (re * re - im * im + feedback, 2.0 * re * im);
    1.0 / re.hypot(im)
}
