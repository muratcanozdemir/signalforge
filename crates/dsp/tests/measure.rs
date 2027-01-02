//! Measuring a speaker, tried on things whose response is known.

use std::f64::consts::TAU;

use dsp::cabinet::{Cabinet, FOUR_TWELVES};
use dsp::measure::{impulse_response, sweep};

const RATE: f64 = 48_000.0;
const LENGTH: usize = 2048;

/// The size of the response at `hz`.
fn gain(response: &[f32], hz: f64) -> f64 {
    let (re, im) = response
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (i, &x)| {
            let a = TAU * hz * i as f64 / RATE;
            (re + f64::from(x) * a.cos(), im + f64::from(x) * a.sin())
        });
    re.hypot(im)
}

/// The sweep through `through`, after a wait, with a second of tail.
fn record(mut through: impl FnMut(f64) -> f64, wait: usize) -> Vec<f32> {
    let mut out = vec![0.0; wait];
    let played = sweep(RATE);
    out.extend(
        played
            .iter()
            .copied()
            .chain(std::iter::repeat_n(0.0, RATE as usize))
            .map(|x| through(f64::from(x)) as f32),
    );
    out
}

#[test]
fn a_wire_gives_back_a_click() {
    let recording = record(|x| 0.5 * x, 12_345);
    let measured = impulse_response(&recording, RATE, LENGTH).expect("a response");
    for hz in [100.0, 1_000.0, 8_000.0] {
        let level = gain(&measured.response, hz);
        // Within a quarter of a decibel: 43 ms of response cannot hold all of the lowest pitches.
        assert!((level - 0.5).abs() < 0.015, "{hz}: {level}");
    }
    assert!(measured.clean > 60.0, "{}", measured.clean);
}

#[test]
fn a_speaker_comes_out_with_the_response_it_has() {
    let mut cabinet = Cabinet::new(FOUR_TWELVES, RATE);
    let recording = record(|x| cabinet.advance(x), 4_800);
    let measured = impulse_response(&recording, RATE, LENGTH).expect("a response");
    // The same speaker, struck with one click.
    let mut cabinet = Cabinet::new(FOUR_TWELVES, RATE);
    let truth: Vec<f32> = (0..LENGTH)
        .map(|i| cabinet.advance(f64::from(u8::from(i == 0))) as f32)
        .collect();
    for hz in [100.0, 200.0, 500.0, 1_000.0, 2_350.0, 4_000.0] {
        let db = 20.0 * (gain(&measured.response, hz) / gain(&truth, hz)).log10();
        assert!(db.abs() < 1.0, "{hz} Hz is {db:.1} dB out");
    }
}

#[test]
fn noise_is_noticed_and_silence_gives_nothing() {
    let mut seed = 1_u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f64::from(seed) / f64::from(u32::MAX) - 0.5
    };
    let quiet = impulse_response(&record(|x| x + 0.001 * noise(), 100), RATE, LENGTH);
    let loud = impulse_response(&record(|x| x + 0.3 * noise(), 100), RATE, LENGTH);
    let (quiet, loud) = (quiet.expect("one").clean, loud.expect("one").clean);
    assert!(quiet > loud + 20.0, "{quiet} and {loud}");
    assert!(impulse_response(&vec![0.0; 48_000], RATE, LENGTH).is_none());
    assert!(impulse_response(&[], RATE, LENGTH).is_none());
}
