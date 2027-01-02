//! The browser's view of `dsp`: plain exported functions, called from an AudioWorklet.
//!
//! All state is allocated by `init`. Nothing after it allocates or panics.

use std::cell::RefCell;

use dsp::acid::Acid;
use dsp::bass::{Bass, FilterBench};
use dsp::chain::Chain;
use dsp::drums::Drums;
use dsp::fm::Bench;
use dsp::game;
use dsp::guitar::Guitar;
use dsp::instrument::Instrument;
use dsp::keys::{Clavinet, Rhodes};
use dsp::measure;
use dsp::orchestra::Orchestra;
use dsp::orchestra::ensemble::Ensemble;
use dsp::organ::Organ;
use dsp::output::limit;
use dsp::overdrive::{Overdrive, OverdriveBench};
use dsp::pad::Pad;
use dsp::piano::Piano;
use dsp::rig::Rig;
use dsp::stomp::{FuzzBench, Pedals};
use dsp::tape::EchoBox;
use dsp::tract::Tract;
use dsp::vocoder::Vocoder;
use dsp::voice::Voice;
use dsp::wind::{Clarinet, Flute, Violin};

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
        17 => Box::new(Rig::portaflex(sample_rate)),
        18 => Box::new(Rig::svt(sample_rate)),
        19 => Box::new(Rig::gk(sample_rate)),
        20 => Box::new(Rig::blackface(sample_rate)),
        21 => Box::new(Rig::jcm(sample_rate)),
        22 => Box::new(Rig::jc(sample_rate)),
        23 => Box::new(Voice::new(sample_rate)),
        24 => Box::new(Tract::new(sample_rate)),
        25 => Box::new(Vocoder::new(sample_rate)),
        26 => Box::new(Pedals::new(sample_rate)),
        27 => Box::new(FuzzBench::new(sample_rate)),
        28 => Box::new(EchoBox::new(sample_rate)),
        29 => Box::new(Rhodes::new(sample_rate)),
        30 => Box::new(Clavinet::new(sample_rate)),
        31 => Box::new(Clarinet::new(sample_rate)),
        32 => Box::new(Flute::new(sample_rate)),
        33 => Box::new(Violin::new(sample_rate)),
        34 => Box::new(Orchestra::new(sample_rate)),
        35 => Box::new(Ensemble::new(sample_rate)),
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

/// The same for a cabinet's impulse response. None at all takes it out.
#[unsafe(no_mangle)]
pub extern "C" fn impulse(samples: u32) -> *mut f32 {
    let mut at = std::ptr::null_mut();
    with(|i| at = i.impulse(samples as usize).as_mut_ptr());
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

/// The game's own state. It runs in a worker of its own, not in the audio thread.
struct Game {
    mine: game::Settings,
    /// The target's sound and mine, left and right, as last rendered.
    sounds: [[Vec<f32>; 2]; 2],
    /// Which round and rate the target's sound is of: it need not be rendered twice.
    rendered: Option<(u32, f64)>,
    hint: u32,
}

thread_local! {
    static GAME: RefCell<Game> = RefCell::new(Game {
        mine: game::start(),
        sounds: Default::default(),
        rendered: None,
        hint: 0,
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn game_set(control: u32, value: f64) {
    GAME.with_borrow_mut(|g| {
        if let (Some(slot), true) = (g.mine.get_mut(control as usize), value.is_finite()) {
            *slot = value;
        }
    });
}

/// Renders target `round` and the player's attempt at it, and returns the score, or -1 for a
/// round that does not exist.
#[unsafe(no_mangle)]
pub extern "C" fn game_play(round: u32, sample_rate: f64) -> f64 {
    let Some(target) = game::TARGETS.get(round as usize) else {
        return -1.0;
    };
    GAME.with_borrow_mut(|g| {
        if g.rendered != Some((round, sample_rate)) {
            g.sounds[0] = game::render(target, &game::settings(target), sample_rate);
            g.rendered = Some((round, sample_rate));
        }
        g.sounds[1] = game::render(target, &g.mine, sample_rate);
        let [theirs, mine] = &g.sounds;
        let verdict = game::judge(theirs, mine, sample_rate);
        g.hint = verdict.hint as u32;
        verdict.score
    })
}

/// The hint from the last `game_play`, numbered as `game::Hint` lists them.
#[unsafe(no_mangle)]
pub extern "C" fn game_hint() -> u32 {
    GAME.with_borrow(|g| g.hint)
}

/// Where a rendered sound starts: `whose` 0 for the target and 1 for mine, `side` 0 or 1.
#[unsafe(no_mangle)]
pub extern "C" fn game_sound(whose: u32, side: u32) -> *const f32 {
    GAME.with_borrow(|g| g.sounds[whose as usize & 1][side as usize & 1].as_ptr())
}

/// How many samples each rendered sound holds.
#[unsafe(no_mangle)]
pub extern "C" fn game_length() -> u32 {
    GAME.with_borrow(|g| g.sounds[0][0].len() as u32)
}

/// One control of target `round`, for giving the answer away.
#[unsafe(no_mangle)]
pub extern "C" fn game_answer(round: u32, control: u32) -> f64 {
    game::TARGETS
        .get(round as usize)
        .and_then(|t| game::settings(t).get(control as usize).copied())
        .unwrap_or(0.0)
}

/// How many players there are to show; none for most instruments.
#[unsafe(no_mangle)]
pub extern "C" fn stage_size() -> u32 {
    let mut seats = 0;
    with(|instrument| seats = instrument.stage().len() as u32);
    seats
}

/// How loudly each is playing now.
#[unsafe(no_mangle)]
pub extern "C" fn stage() -> *const f32 {
    let mut levels = std::ptr::null();
    with(|instrument| levels = instrument.stage().as_ptr());
    levels
}

/// How long a measured response is: as long as the amps' speakers can use.
const RESPONSE: usize = 2048;

/// The speaker measurement. It runs on the page's own thread, not in the audio thread.
#[derive(Default)]
struct Measurement {
    sweep: Vec<f32>,
    recording: Vec<f32>,
    response: Vec<f32>,
}

thread_local! {
    static MEASUREMENT: RefCell<Measurement> = RefCell::default();
}

/// Makes the tone to play, and says how many samples it has.
#[unsafe(no_mangle)]
pub extern "C" fn sweep_make(sample_rate: f64) -> u32 {
    MEASUREMENT.with_borrow_mut(|m| {
        m.sweep = measure::sweep(sample_rate);
        m.sweep.len() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sweep_at() -> *const f32 {
    MEASUREMENT.with_borrow(|m| m.sweep.as_ptr())
}

/// Makes room for the recording of the tone, and says where to copy it.
#[unsafe(no_mangle)]
pub extern "C" fn measure_room(samples: u32) -> *mut f32 {
    MEASUREMENT.with_borrow_mut(|m| {
        let longest = (measure::LONGEST_RECORDING * 192_000.0) as usize;
        m.recording = vec![0.0; (samples as usize).min(longest)];
        m.recording.as_mut_ptr()
    })
}

/// Fills the recording as if a built-in speaker had been played.
#[unsafe(no_mangle)]
pub extern "C" fn measure_pretend(sample_rate: f64) {
    MEASUREMENT.with_borrow_mut(|m| m.recording = measure::pretend(sample_rate));
}

/// Works the response out, and says how clean it is in decibels, or -1 if there was nothing to
/// find.
#[unsafe(no_mangle)]
pub extern "C" fn measure_run(sample_rate: f64) -> f64 {
    MEASUREMENT.with_borrow_mut(|m| {
        match measure::impulse_response(&m.recording, sample_rate, RESPONSE) {
            Some(found) => {
                m.response = found.response;
                found.clean.max(0.0)
            }
            None => -1.0,
        }
    })
}

/// The response from the last `measure_run` that found one: 2048 samples.
#[unsafe(no_mangle)]
pub extern "C" fn measure_response() -> *const f32 {
    MEASUREMENT.with_borrow_mut(|m| {
        m.response.resize(RESPONSE, 0.0);
        m.response.as_ptr()
    })
}
