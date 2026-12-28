//! Prints the samples that the wasm build must reproduce.

use dsp::output::limit;
use dsp::piano::Piano;

fn main() {
    let mut piano = Piano::new(48_000.0);
    piano.note_on(60, 0.8);
    for _ in 0..4096 {
        println!("{}", limit(piano.advance()) as f32);
    }
}
