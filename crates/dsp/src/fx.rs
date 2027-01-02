//! The effects that come after an amp: tremolo, echo and reverb.

use crate::flush::flush;
use std::f64::consts::TAU;

use crate::delay::Delay;

/// A volume that swings, as the "vibrato" channel of many old amps did.
#[derive(Default)]
pub struct Tremolo {
    phase: f64,
}

impl Tremolo {
    // ANCHOR: tremolo
    /// The gain for the next sample: it swings between 1 and `1 - depth`, `hz` times a second.
    pub fn gain(&mut self, depth: f64, hz: f64, sample_rate: f64) -> f64 {
        self.phase = (self.phase + hz / sample_rate).fract();
        1.0 - depth * (0.5 - 0.5 * (TAU * self.phase).cos())
    }
    // ANCHOR_END: tremolo
}

/// The longest echo, in seconds.
pub const LONGEST_ECHO: f64 = 1.0;

/// A delay that feeds itself, losing some treble each time round, as a tape echo does.
pub struct Echo {
    sample_rate: f64,
    line: Delay,
    /// The delay now, in samples. It glides to the one asked for.
    length: f64,
    dark: f64,
}

impl Echo {
    pub fn new(sample_rate: f64, seconds: f64) -> Self {
        Echo {
            sample_rate,
            line: Delay::new((LONGEST_ECHO * sample_rate) as usize + 1),
            length: seconds * sample_rate,
            dark: 0.0,
        }
    }

    // ANCHOR: echo
    /// The echoes alone, without the input. `repeats` is what survives each trip.
    pub fn advance(&mut self, input: f64, seconds: f64, repeats: f64) -> f64 {
        // A jump in the delay would click. Gliding bends the pitch instead, like tape.
        let wanted = seconds.min(LONGEST_ECHO) * self.sample_rate;
        self.length += (wanted - self.length) * 20.0 / self.sample_rate;
        let out = self.line.read(self.length - 1.0);
        let follow = 1.0 - (-TAU * 3_000.0 / self.sample_rate).exp();
        self.dark = flush(self.dark + (out - self.dark) * follow);
        self.line.push(input + repeats * self.dark);
        out
    }
    // ANCHOR_END: echo
}

/// The lengths of the comb and all-pass delays, in milliseconds. They share no simple ratio, so
/// that their echoes do not pile up on each other.
const COMBS: [f64; 4] = [29.7, 37.1, 41.1, 43.7];
const PASSES: [f64; 2] = [5.0, 1.7];

/// Manfred Schroeder's reverberator: echoes that feed themselves side by side, then filters that
/// smear them.
pub struct Reverb {
    sample_rate: f64,
    combs: [(Delay, usize, f64); 4],
    passes: [(Delay, usize); 2],
    /// The decay last asked for, and what each comb keeps of a trip round for it.
    gains: (f64, [f64; 4]),
}

impl Reverb {
    /// `spread` lengthens every delay a little, so that two of these sound different, one for
    /// each side.
    pub fn new(sample_rate: f64, spread: f64) -> Self {
        Self::sized(sample_rate, 1.0, spread)
    }

    /// The same with every delay `size` times as long, as the walls of a larger or smaller room
    /// are further apart.
    pub fn sized(sample_rate: f64, size: f64, spread: f64) -> Self {
        let line = |ms: f64| {
            let length = ((ms * size + spread) * sample_rate / 1000.0) as usize;
            (Delay::new(length), length)
        };
        Reverb {
            sample_rate,
            combs: COMBS.map(|ms| {
                let (delay, length) = line(ms);
                (delay, length, 0.0)
            }),
            passes: PASSES.map(line),
            gains: (f64::NAN, [0.0; 4]),
        }
    }

    // ANCHOR: reverb
    /// The reverberation alone. It fades by 60 dB in `seconds`.
    pub fn advance(&mut self, input: f64, seconds: f64) -> f64 {
        // The gain that leaves a thousandth after `seconds` of trips round the loop. It is the
        // same for every sample until the decay changes, and costly to work out.
        if self.gains.0 != seconds {
            let trips = seconds * self.sample_rate;
            let gain = |i: usize| 10.0_f64.powf(-3.0 * self.combs[i].1 as f64 / trips);
            self.gains = (seconds, std::array::from_fn(gain));
        }
        let mut sum = 0.0;
        for ((line, length, dark), gain) in self.combs.iter_mut().zip(self.gains.1) {
            let out = line.read(*length as f64 - 1.0);
            // Walls soak up treble, so each pass is a little duller.
            *dark = flush(*dark + 0.7 * (out - *dark));
            line.push(input + gain * *dark);
            sum += out;
        }
        let mut x = sum / 4.0;
        for (line, length) in &mut self.passes {
            let old = line.read(*length as f64 - 1.0);
            let new = x + 0.6 * old;
            line.push(new);
            x = old - 0.6 * new;
        }
        x
    }
    // ANCHOR_END: reverb
}
