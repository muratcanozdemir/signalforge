//! The stereo chorus of the Juno synthesizers: a short delay whose length swings slowly.

use crate::delay::Delay;

/// The delay swings between these, in seconds.
const SHORTEST: f64 = 0.001_66;
const LONGEST: f64 = 0.005_35;

pub struct Chorus {
    sample_rate: f64,
    line: Delay,
    phase: f64,
}

impl Chorus {
    pub fn new(sample_rate: f64) -> Self {
        Chorus {
            sample_rate,
            line: Delay::new((LONGEST * sample_rate) as usize + 1),
            phase: 0.0,
        }
    }

    // ANCHOR: chorus
    /// Mode 0 is off; 1 and 2 are the two buttons, which differ in speed.
    pub fn advance(&mut self, input: f64, mode: u8) -> (f64, f64) {
        self.line.push(input);
        let hz = if mode == 2 { 0.83 } else { 0.5 };
        self.phase = (self.phase + hz / self.sample_rate).fract();
        if mode == 0 {
            return (input, input);
        }
        // A triangle from 0 to 1 and back. The right side gets it upside down.
        let swing = 1.0 - (2.0 * self.phase - 1.0).abs();
        let side = |swing: f64| {
            let seconds = SHORTEST + (LONGEST - SHORTEST) * swing;
            0.7 * (input + self.line.read(seconds * self.sample_rate))
        };
        (side(swing), side(1.0 - swing))
    }
    // ANCHOR_END: chorus
}
