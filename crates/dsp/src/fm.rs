//! Frequency modulation the way the DX7 does it: one sine shifts the phase of another.

use std::f64::consts::TAU;

use crate::instrument::{Controls, Instrument};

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

/// The two-operator bench: one steady tone, to hear what the index does.
pub struct Bench {
    sample_rate: f64,
    controls: Controls<4>,
    pair: Pair,
    level: f64,
}

impl Bench {
    pub fn new(sample_rate: f64) -> Self {
        Bench {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),       // on
                (20.0, 5000.0, 400.0), // carrier, Hz
                (0.25, 16.0, 1.0),     // modulator over carrier
                (0.0, 10.0, 1.0),      // index
            ]),
            pair: Pair::default(),
            level: 0.0,
        }
    }
}

impl Instrument for Bench {
    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let [on, hz, ratio, index] = [0, 1, 2, 3].map(|i| self.controls.get(i));
        // Fade over about 20 ms, so that starting and stopping do not click.
        self.level += (on - self.level) * 50.0 / rate;
        let step = hz / rate;
        let index = index.min(index_limit(hz, hz * ratio, rate));
        0.2 * self.level * self.pair.advance(step, step * ratio, index)
    }
}
