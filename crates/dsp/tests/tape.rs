//! The compressor and the tape echo.

use std::f64::consts::TAU;

use dsp::instrument::Instrument;
use dsp::tape::{Compressor, EchoBox, TapeEcho};

const RATE: f64 = 48_000.0;

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

/// The peak that comes out of the compressor for a steady sine, once it has settled.
fn settled(size: f64) -> f64 {
    let mut compressor = Compressor::new(RATE);
    let mut peak = 0.0_f64;
    for i in 0..RATE as usize {
        let y = compressor.advance(size * sine(i, 440.0), 0.5);
        if i > RATE as usize / 2 {
            peak = peak.max(y.abs());
        }
    }
    peak
}

#[test]
fn the_compressor_raises_quiet_notes_and_holds_loud_ones() {
    let (quiet, middle, loud) = (settled(0.001), settled(0.1), settled(1.0));
    // About eleven times for a whisper, at half sensitivity.
    assert!(
        (quiet / 0.001 - 3.0 * 13.0_f64.sqrt()).abs() < 0.5,
        "{quiet}"
    );
    // Ten times the input is much less than ten times the output.
    assert!(loud < 1.5 * middle, "{middle} then {loud}");
    assert!(loud < 0.35, "{loud}");
}

#[test]
fn the_compressor_grabs_fast_and_lets_go_slowly() {
    let mut compressor = Compressor::new(RATE);
    let loud = 0.5;
    for i in 0..(0.05 * RATE) as usize {
        compressor.advance(loud * sine(i, 440.0), 0.5);
    }
    // How much a tiny signal is raised, some time after a loud one stopped.
    let mut gain_after = |seconds: f64| {
        for _ in 0..(seconds * RATE) as usize {
            compressor.advance(0.0, 0.5);
        }
        compressor.advance(1e-6, 0.5) / 1e-6
    };
    let soon = gain_after(0.05);
    let later = gain_after(3.0);
    assert!(soon < 0.4 * later, "{soon} then {later}");
}

#[test]
fn the_echo_comes_back_after_the_head_distance() {
    let mut echo = TapeEcho::new(RATE, 0.25);
    let first = (0..RATE as usize)
        .map(|i| echo.advance(if i == 0 { 0.5 } else { 0.0 }, 0.25, 0.0, 0.0))
        .position(|y| y.abs() > 0.01)
        .expect("an echo");
    assert!((first as f64 - 0.25 * RATE).abs() <= 2.0, "{first}");
}

/// Rising zero crossings a second, over each tenth of a second.
fn pitches(samples: &[f64]) -> Vec<f64> {
    samples
        .chunks(RATE as usize / 10)
        .map(|part| {
            let crossings: Vec<f64> = (1..part.len())
                .filter(|&i| part[i - 1] < 0.0 && part[i] >= 0.0)
                .map(|i| i as f64 - part[i] / (part[i] - part[i - 1]))
                .collect();
            let span = crossings[crossings.len() - 1] - crossings[0];
            (crossings.len() - 1) as f64 * RATE / span
        })
        .collect()
}

#[test]
fn moving_the_head_bends_the_pitch() {
    let mut echo = TapeEcho::new(RATE, 0.4);
    let heard: Vec<f64> = (0..2 * RATE as usize)
        .map(|i| {
            let seconds = if i < RATE as usize { 0.4 } else { 0.2 };
            echo.advance(0.2 * sine(i, 500.0), seconds, 0.0, 0.0)
        })
        .collect();
    let pitch = pitches(&heard[RATE as usize / 2..]);
    // Steady before, higher while the head closes in.
    assert!((pitch[0] - 500.0).abs() < 1.0, "{pitch:?}");
    assert!(pitch[5] > 600.0, "{pitch:?}");
}

#[test]
fn a_worn_tape_wavers_and_a_good_one_does_not() {
    let spread = |worn: f64| {
        let mut echo = TapeEcho::new(RATE, 0.1);
        let heard: Vec<f64> = (0..3 * RATE as usize)
            .map(|i| echo.advance(0.2 * sine(i, 1_000.0), 0.1, 0.0, worn))
            .collect();
        let pitch = pitches(&heard[RATE as usize..]);
        pitch
            .iter()
            .fold(0.0_f64, |m, p| m.max((p - 1_000.0).abs()))
    };
    assert!(spread(0.0) < 0.5, "{}", spread(0.0));
    assert!(spread(1.0) > 3.0, "{}", spread(1.0));
}

#[test]
fn repeats_above_one_build_up_and_stop_at_the_tapes_limit() {
    let mut echo = TapeEcho::new(RATE, 0.1);
    let mut late = 0.0_f64;
    for i in 0..8 * RATE as usize {
        let input = if i < 480 { 0.3 * sine(i, 800.0) } else { 0.0 };
        let y = echo.advance(input, 0.1, 1.2, 0.0);
        assert!(y.abs() < 2.0);
        if i > 7 * RATE as usize {
            late = late.max(y.abs());
        }
    }
    assert!(late > 0.1, "{late}");
}

#[test]
fn the_box_falls_quiet_after_its_echoes() {
    let mut rig = EchoBox::new(RATE);
    rig.set(0, 1.0);
    rig.note_on(52, 1.0);
    for _ in 0..RATE as usize {
        assert!(rig.advance().is_finite());
    }
    rig.note_off(52);
    let mut last = 0.0_f64;
    for i in 0..12 * RATE as usize {
        let x = rig.advance();
        if i > 11 * RATE as usize {
            last = last.max(x.abs());
        }
    }
    assert!(last < 0.005, "{last}");
}
