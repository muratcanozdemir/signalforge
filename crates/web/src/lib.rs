//! The browser's view of `dsp`: plain exported functions, called from an AudioWorklet.
//!
//! All state is allocated by `init`. Nothing after it allocates or panics.

use std::cell::RefCell;

use dsp::acid::Acid;
use dsp::bass::{Bass, FilterBench};
use dsp::chain::Chain;
use dsp::drums::Drums;
use dsp::fm::Bench;
use dsp::guitar::Guitar;
use dsp::instrument::Instrument;
use dsp::organ::Organ;
use dsp::output::limit;
use dsp::overdrive::{Overdrive, OverdriveBench};
use dsp::pad::Pad;
use dsp::piano::Piano;
use dsp::rig::Rig;

/// The size of the block that an AudioWorklet asks for. The output holds left, then right.
const BLOCK: usize = 128;

thread_local! {
    static INSTRUMENT: RefCell<Option<Box<dyn Instrument>>> = const { RefCell::new(None) };
    static OUTPUT: RefCell<[f32; 2 * BLOCK]> = const { RefCell::new([0.0; 2 * BLOCK]) };
}

fn with(f: impl FnOnce(&mut dyn Instrument)) {
    INSTRUMENT.with_borrow_mut(|instrument| {
        if let Some(instrument) = instrument {
            f(instrument.as_mut());
        }
    });
}

/// Each page element gets its own copy of the module, holding the one instrument `kind`.
#[unsafe(no_mangle)]
pub extern "C" fn init(sample_rate: f64, kind: u32) {
    let instrument: Box<dyn Instrument> = match kind {
        1 => Box::new(Bench::new(sample_rate)),
        2 => Box::new(Bass::new(sample_rate)),
        3 => Box::new(FilterBench::new(sample_rate)),
        4 => Box::new(Acid::new(sample_rate)),
        5 => Box::new(Pad::new(sample_rate)),
        6 => Box::new(Organ::new(sample_rate)),
        7 => Box::new(Drums::new(sample_rate)),
        8 => Box::new(Guitar::new(sample_rate)),
        9 => Box::new(Overdrive::new(sample_rate)),
        10 => Box::new(OverdriveBench::new(sample_rate)),
        11 => Box::new(Rig::deluxe(sample_rate)),
        12 => Box::new(Rig::bassman(sample_rate)),
        13 => Box::new(Rig::jtm45(sample_rate)),
        14 => Box::new(Rig::plexi(sample_rate)),
        15 => Box::new(Rig::chime(sample_rate)),
        16 => Box::new(Chain::new(sample_rate)),
        _ => Box::new(Piano::new(sample_rate)),
    };
    INSTRUMENT.set(Some(instrument));
}

#[unsafe(no_mangle)]
pub extern "C" fn note_on(note: u32, velocity: f64) {
    with(|i| i.note_on(note.min(127) as u8, velocity));
}

#[unsafe(no_mangle)]
pub extern "C" fn note_off(note: u32) {
    with(|i| i.note_off(note.min(127) as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn set_control(control: u32, value: f64) {
    with(|i| i.set(control as usize, value));
}

/// Makes room for a recording and says where to copy its samples. Allocates, so it is for
/// loading and not for the audio block.
#[unsafe(no_mangle)]
pub extern "C" fn recording(samples: u32) -> *mut f32 {
    let mut at = std::ptr::null_mut();
    with(|i| at = i.recording(samples as usize).as_mut_ptr());
    at
}

/// Computes the next block and returns where it is in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn render() -> *const f32 {
    OUTPUT.with_borrow_mut(|out| {
        out.fill(0.0);
        with(|instrument| {
            let (left, right) = out.split_at_mut(BLOCK);
            for (l, r) in left.iter_mut().zip(right) {
                let (a, b) = instrument.advance_stereo();
                (*l, *r) = (limit(a) as f32, limit(b) as f32);
            }
        });
        out.as_ptr()
    })
}

/// The strength of sideband `n` of a tone with modulation index `index`, for the page's plot.
#[unsafe(no_mangle)]
pub extern "C" fn sideband(n: i32, index: f64) -> f64 {
    dsp::bessel::j(n, index)
}

/// The gain of the ladder filter, for the page's plot.
#[unsafe(no_mangle)]
pub extern "C" fn ladder_response(hz: f64, cutoff: f64, feedback: f64, sample_rate: f64) -> f64 {
    dsp::ladder::response(hz, cutoff, feedback, sample_rate)
}
