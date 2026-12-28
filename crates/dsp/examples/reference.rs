//! Prints the samples that the wasm build must reproduce, for `piano`, `bass` or `acid`.

use dsp::acid::{Acid, FIRST_STEP};
use dsp::bass::Bass;
use dsp::instrument::Instrument;
use dsp::output::limit;
use dsp::piano::Piano;

/// The instrument of that name, with something to play.
fn instrument(name: &str) -> Box<dyn Instrument> {
    const RATE: f64 = 48_000.0;
    match name {
        // A sequencer: the note is one step of its pattern, not a key.
        "acid" => {
            let mut acid = Acid::new(RATE);
            acid.set(FIRST_STEP, 36.0);
            Box::new(acid)
        }
        "bass" => {
            let mut bass = Bass::new(RATE);
            bass.note_on(36, 0.8);
            Box::new(bass)
        }
        _ => {
            let mut piano = Piano::new(RATE);
            piano.note_on(60, 0.8);
            Box::new(piano)
        }
    }
}

fn main() {
    let mut instrument = instrument(&std::env::args().nth(1).unwrap_or_default());
    for _ in 0..4096 {
        println!("{}", limit(instrument.advance()) as f32);
    }
}
