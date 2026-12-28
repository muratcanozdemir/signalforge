//! Prints the samples that the wasm build must reproduce, for `piano` or `bass`.

use dsp::bass::Bass;
use dsp::instrument::Instrument;
use dsp::output::limit;
use dsp::piano::Piano;

fn main() {
    let (mut instrument, note): (Box<dyn Instrument>, u8) = match std::env::args().nth(1).as_deref()
    {
        Some("bass") => (Box::new(Bass::new(48_000.0)), 36),
        _ => (Box::new(Piano::new(48_000.0)), 60),
    };
    instrument.note_on(note, 0.8);
    for _ in 0..4096 {
        println!("{}", limit(instrument.advance()) as f32);
    }
}
