//! A rotating speaker in the manner of the Leslie: a horn for the highs and a drum for the lows,
//! each turning, heard by two microphones.

use crate::flush::flush;
use std::f64::consts::{PI, TAU};

use crate::delay::Delay;

/// Where the signal is split between horn and drum, in Hz.
const CROSSOVER: f64 = 800.0;
/// How far the horn's mouth is from its axle, as a time for sound: about 19 cm.
const RADIUS: f64 = 0.000_55;

/// A turning thing that takes a while to change speed.
#[derive(Clone, Copy, Default)]
struct Rotor {
    angle: f64,
    speed: f64,
}

impl Rotor {
    fn turn(&mut self, target: f64, inertia: f64, sample_rate: f64) {
        self.speed = flush(self.speed + (target - self.speed) / (inertia * sample_rate));
        self.angle = (self.angle + self.speed / sample_rate).fract();
    }
}

pub struct Leslie {
    sample_rate: f64,
    low: f64,
    horn: Rotor,
    drum: Rotor,
    horn_line: Delay,
}

impl Leslie {
    pub fn new(sample_rate: f64) -> Self {
        Leslie {
            sample_rate,
            low: 0.0,
            horn: Rotor::default(),
            drum: Rotor::default(),
            horn_line: Delay::new((3.0 * RADIUS * sample_rate) as usize + 1),
        }
    }

    /// The horn's turns a second now.
    pub fn horn_speed(&self) -> f64 {
        self.horn.speed
    }

    // ANCHOR: leslie
    /// Speed 0 is stopped, 1 slow, 2 fast.
    pub fn advance(&mut self, input: f64, speed: u8) -> (f64, f64) {
        let rate = self.sample_rate;
        let (horn_hz, drum_hz) = match speed {
            0 => (0.0, 0.0),
            1 => (0.8, 0.7),
            _ => (6.7, 5.7),
        };
        // The light horn gets up to speed far sooner than the heavy drum.
        self.horn.turn(horn_hz, 0.35, rate);
        self.drum.turn(drum_hz, 1.6, rate);

        let follow = 1.0 - (-TAU * CROSSOVER / rate).exp();
        self.low = flush(self.low + (input - self.low) * follow);
        self.horn_line.push(input - self.low);

        // Two microphones, a quarter turn apart.
        let ear = |offset: f64| {
            let towards = (TAU * self.horn.angle + offset).cos();
            // Nearer means earlier and louder. A changing delay is the Doppler shift.
            let horn = self.horn_line.read(RADIUS * (1.5 - towards) * rate);
            let drum = self.low * (1.0 + 0.25 * (TAU * self.drum.angle + offset).cos());
            horn * (1.0 + 0.45 * towards) + drum
        };
        (ear(0.0), ear(PI / 2.0))
    }
    // ANCHOR_END: leslie
}
