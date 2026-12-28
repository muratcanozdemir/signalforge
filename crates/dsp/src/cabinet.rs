//! Loudspeakers in their cabinets, as a few filters each. A stand-in shaped by ear and general
//! knowledge, not measured from any speaker.

use crate::svf::Svf;

/// Where a cabinet's filters sit.
#[derive(Clone, Copy)]
pub struct Voice {
    low_cut: f64,
    thump: f64,
    bite: f64,
    top: f64,
}

/// A small open box with one 12-inch speaker.
pub const ONE_TWELVE: Voice = Voice {
    low_cut: 75.0,
    thump: 110.0,
    bite: 2_400.0,
    top: 5_000.0,
};
/// A bigger one with four 10-inch speakers: fuller below, brighter above.
pub const FOUR_TENS: Voice = Voice {
    low_cut: 60.0,
    thump: 90.0,
    bite: 2_800.0,
    top: 5_500.0,
};

/// The closed box of four 12-inch speakers that stood under a British head.
pub const FOUR_TWELVES: Voice = Voice {
    low_cut: 85.0,
    thump: 110.0,
    bite: 2_200.0,
    top: 4_500.0,
};

/// An open box with two 12-inch speakers of the old British kind, with a bright, forward top.
pub const TWO_TWELVES: Voice = Voice {
    low_cut: 75.0,
    thump: 100.0,
    bite: 3_000.0,
    top: 6_000.0,
};

pub struct Cabinet {
    voice: Voice,
    low_cut: Svf,
    thump: Svf,
    bite: Svf,
    roll_off: [Svf; 2],
}

impl Cabinet {
    pub fn new(voice: Voice) -> Self {
        Cabinet {
            voice,
            low_cut: Svf::default(),
            thump: Svf::default(),
            bite: Svf::default(),
            roll_off: Default::default(),
        }
    }

    // ANCHOR: cabinet
    pub fn advance(&mut self, input: f64, sample_rate: f64) -> f64 {
        let voice = self.voice;
        // Below its resonance a speaker moves little air.
        let x = self
            .low_cut
            .advance(input, voice.low_cut, 0.7, sample_rate)
            .high;
        // The resonance itself, and the cone's breakup, where guitar speakers shout.
        let thump = self.thump.advance(x, voice.thump, 1.5, sample_rate).band / 1.5;
        let bite = self.bite.advance(x, voice.bite, 1.2, sample_rate).band / 1.2;
        let mut y = x + 0.5 * thump + 0.9 * bite;
        // Around 5 kHz the cone gives up, steeply.
        for stage in &mut self.roll_off {
            y = stage.advance(y, voice.top, 0.8, sample_rate).low;
        }
        y
    }
    // ANCHOR_END: cabinet
}
