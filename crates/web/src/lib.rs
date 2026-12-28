//! The browser's view of `dsp`: plain exported functions, called from an AudioWorklet.
//!
//! All state is allocated by `init`. Nothing after it allocates or panics.

use std::cell::RefCell;

use dsp::fm::{Pair, index_limit};
use dsp::output::limit;
use dsp::piano::{Control, Piano};

/// The size of the block that an AudioWorklet asks for.
const BLOCK: usize = 128;

/// The two-operator bench on the same page: one steady tone, to hear what the index does.
struct Lab {
    pair: Pair,
    hz: f64,
    ratio: f64,
    index: f64,
    level: f64,
    on: bool,
}

struct Engine {
    sample_rate: f64,
    piano: Piano,
    lab: Lab,
}

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
    static OUTPUT: RefCell<[f32; BLOCK]> = const { RefCell::new([0.0; BLOCK]) };
}

fn with(f: impl FnOnce(&mut Engine)) {
    ENGINE.with_borrow_mut(|engine| {
        if let Some(engine) = engine {
            f(engine);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn init(sample_rate: f64) {
    ENGINE.set(Some(Engine {
        sample_rate,
        piano: Piano::new(sample_rate),
        lab: Lab {
            pair: Pair::default(),
            hz: 220.0,
            ratio: 1.0,
            index: 1.0,
            level: 0.0,
            on: false,
        },
    }));
}

#[unsafe(no_mangle)]
pub extern "C" fn note_on(note: u32, velocity: f64) {
    with(|e| e.piano.note_on(note.min(127) as u8, velocity));
}

#[unsafe(no_mangle)]
pub extern "C" fn note_off(note: u32) {
    with(|e| e.piano.note_off(note.min(127) as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn set_control(control: u32, value: f64) {
    if let Some(&control) = Control::ALL.get(control as usize) {
        with(|e| e.piano.set(control, value));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn set_lab(on: u32, hz: f64, ratio: f64, index: f64) {
    if hz.is_finite() && ratio.is_finite() && index.is_finite() {
        with(|e| {
            e.lab.on = on != 0;
            e.lab.hz = hz.clamp(20.0, 5000.0);
            e.lab.ratio = ratio.clamp(0.25, 16.0);
            e.lab.index = index.clamp(0.0, 10.0);
        });
    }
}

/// Computes the next block and returns where it is in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn render() -> *const f32 {
    OUTPUT.with_borrow_mut(|out| {
        out.fill(0.0);
        with(|e| {
            let rate = e.sample_rate;
            let lab = &mut e.lab;
            let step = lab.hz / rate;
            let index = lab.index.min(index_limit(lab.hz, lab.hz * lab.ratio, rate));
            for sample in out.iter_mut() {
                // Fade over about 20 ms, so that starting and stopping do not click.
                lab.level += (f64::from(u8::from(lab.on)) - lab.level) * 50.0 / rate;
                let tone = lab.pair.advance(step, step * lab.ratio, index);
                *sample = limit(e.piano.advance() + 0.2 * lab.level * tone) as f32;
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
