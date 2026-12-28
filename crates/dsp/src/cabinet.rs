//! A loudspeaker in a small open cabinet, as a few filters. A stand-in shaped by ear and general
//! knowledge, not measured from any speaker.

use crate::svf::Svf;

#[derive(Default)]
pub struct Cabinet {
    low_cut: Svf,
    thump: Svf,
    bite: Svf,
    roll_off: [Svf; 2],
}

impl Cabinet {
    // ANCHOR: cabinet
    pub fn advance(&mut self, input: f64, sample_rate: f64) -> f64 {
        // Below its resonance a speaker moves little air.
        let x = self.low_cut.advance(input, 75.0, 0.7, sample_rate).high;
        // The resonance itself, and the cone's breakup, where guitar speakers shout.
        let thump = self.thump.advance(x, 110.0, 1.5, sample_rate).band / 1.5;
        let bite = self.bite.advance(x, 2_400.0, 1.2, sample_rate).band / 1.2;
        let mut y = x + 0.5 * thump + 0.9 * bite;
        // Above about 5 kHz the cone gives up, steeply.
        for stage in &mut self.roll_off {
            y = stage.advance(y, 5_000.0, 0.8, sample_rate).low;
        }
        y
    }
    // ANCHOR_END: cabinet
}
