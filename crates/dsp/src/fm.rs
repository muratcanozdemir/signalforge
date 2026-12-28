//! Frequency modulation the way the DX7 does it: one sine shifts the phase of another.

use std::f64::consts::TAU;

// ANCHOR: pair
/// A carrier and a modulator, each a phase that goes from 0 to 1 once per cycle.
#[derive(Clone, Copy, Default)]
pub struct Pair {
    carrier: f64,
    modulator: f64,
}

impl Pair {
    /// One sample of sin(φc + index · sin φm), then both phases move on.
    ///
    /// `carrier_step` and `modulator_step` are frequencies divided by the sample rate.
    pub fn advance(&mut self, carrier_step: f64, modulator_step: f64, index: f64) -> f64 {
        let out = (TAU * self.carrier + index * (TAU * self.modulator).sin()).sin();
        self.carrier = (self.carrier + carrier_step).fract();
        self.modulator = (self.modulator + modulator_step).fract();
        out
    }
}
// ANCHOR_END: pair

/// The largest index whose audible sidebands stay below half the sample rate.
///
/// By Carson's rule the sidebands that matter reach `carrier + (index + 1) · modulator`.
/// Anything above half the sample rate would fold back as a wrong note.
pub fn index_limit(carrier_hz: f64, modulator_hz: f64, sample_rate: f64) -> f64 {
    ((sample_rate / 2.0 - carrier_hz) / modulator_hz - 1.0).max(0.0)
}
