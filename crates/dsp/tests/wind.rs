//! The clarinet, flute and violin.

use std::f64::consts::TAU;

use dsp::instrument::{Instrument, frequency};
use dsp::wind::{Clarinet, Flute, Violin, grip, jet, reed};

const RATE: f64 = 48_000.0;

fn run(instrument: &mut dyn Instrument, seconds: f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|_| instrument.advance())
        .collect()
}

fn strength(samples: &[f64], hz: f64) -> f64 {
    let n = samples.len() as f64;
    let (re, im) = samples
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (i, x)| {
            let w = 0.5 - 0.5 * (TAU * i as f64 / n).cos();
            let a = TAU * hz * i as f64 / RATE;
            (re + w * x * a.cos(), im + w * x * a.sin())
        });
    4.0 * re.hypot(im) / n
}

/// The pitch, from how long the wave takes to look like itself again.
fn pitch(samples: &[f64], near: f64) -> f64 {
    let alike = |lag: usize| -> f64 {
        samples[lag..]
            .iter()
            .zip(samples)
            .map(|(a, b)| a * b)
            .sum::<f64>()
            / (samples.len() - lag) as f64
    };
    let from = (0.75 * RATE / near) as usize;
    let to = (1.33 * RATE / near) as usize;
    let best = (from..=to)
        .max_by(|&a, &b| alike(a).total_cmp(&alike(b)))
        .expect("a lag");
    // A parabola through the three points round the top.
    let (a, b, c) = (alike(best - 1), alike(best), alike(best + 1));
    RATE / (best as f64 + 0.5 * (a - c) / (a - 2.0 * b + c))
}

fn all() -> [(&'static str, Box<dyn Instrument>); 3] {
    [
        ("clarinet", Box::new(Clarinet::new(RATE))),
        ("flute", Box::new(Flute::new(RATE))),
        ("violin", Box::new(Violin::new(RATE))),
    ]
}

#[test]
fn each_holds_its_note_and_stops_when_let_go() {
    for (name, mut instrument) in all() {
        instrument.set(1, 0.0);
        instrument.note_on(69, 0.7);
        run(instrument.as_mut(), 1.0);
        let held = run(instrument.as_mut(), 0.5);
        let peak = |x: &[f64]| x.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        assert!(
            peak(&held) > 0.05 && peak(&held) < 1.5,
            "{name}: {}",
            peak(&held)
        );
        instrument.note_off(69);
        run(instrument.as_mut(), 1.0);
        let after = run(instrument.as_mut(), 0.2);
        assert!(peak(&after) < 0.002, "{name}: {}", peak(&after));
    }
}

#[test]
fn each_is_near_enough_in_tune() {
    for (name, mut instrument) in all() {
        instrument.set(1, 0.0);
        instrument.set(2, if name == "violin" { 0.25 } else { 0.0 });
        let mut out = Vec::new();
        for note in [62, 67, 69, 74, 79, 84] {
            instrument.note_on(note, 0.7);
            run(instrument.as_mut(), 0.5);
            let heard = run(instrument.as_mut(), 0.3);
            instrument.note_off(note);
            run(instrument.as_mut(), 0.5);
            let cents = 1200.0 * (pitch(&heard, frequency(note)) / frequency(note)).log2();
            out.push((note, cents.round()));
        }
        assert!(out.iter().all(|(_, c)| c.abs() <= 15.0), "{name}: {out:?}");
    }
}

#[test]
fn a_clarinet_is_nearly_all_odd_harmonics() {
    let mut clarinet = Clarinet::new(RATE);
    clarinet.set(1, 0.0);
    clarinet.set(2, 0.0);
    clarinet.note_on(57, 0.7);
    run(&mut clarinet, 0.5);
    let heard = run(&mut clarinet, 0.5);
    let at = |n: f64| strength(&heard, n * 220.0);
    assert!(
        at(2.0) < 0.1 * at(1.0) && at(2.0) < 0.3 * at(3.0),
        "{} {} {}",
        at(1.0),
        at(2.0),
        at(3.0)
    );
}

#[test]
fn the_three_curves_are_what_feeds_them() {
    // A reed shut by the mouth's pressure reflects everything; a jet pushed hard one way or
    // the other is all in or all out; a bow grips best when it moves with the string.
    assert_eq!(reed(-2.0), 1.0);
    assert!(reed(1.0) < reed(0.0));
    assert_eq!((jet(0.0), jet(1.0), jet(3.0)), (0.0, 0.0, 1.0));
    assert!(grip(0.0, 0.5) > 0.9 && grip(0.5, 0.5) < 0.1);
}
