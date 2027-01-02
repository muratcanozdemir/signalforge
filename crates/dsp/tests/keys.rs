//! The Rhodes and the Clavinet.

use std::f64::consts::TAU;

use dsp::instrument::{Instrument, frequency};
use dsp::keys::{BELL, BRIDGE, Clavinet, NECK, Rhodes};

const RATE: f64 = 48_000.0;

/// How strong the sine of `hz` is in the samples.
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

fn run(instrument: &mut dyn Instrument, seconds: f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|_| instrument.advance())
        .collect()
}

#[test]
fn the_bell_is_where_a_bar_held_at_one_end_rings_next() {
    // The first two roots of cos x · cosh x = −1, whose squares are the pitches.
    let root = |mut low: f64, mut high: f64| {
        let f = |x: f64| x.cos() * x.cosh() + 1.0;
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if f(middle) * f(low) > 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    };
    assert!(((root(4.0, 5.0) / root(1.0, 3.0)).powi(2) - BELL).abs() < 0.001);
}

/// The first and second harmonic of a Rhodes A3.
fn rhodes(voicing: f64, velocity: f64) -> (f64, f64) {
    let mut piano = Rhodes::new(RATE);
    for (control, value) in [(0, voicing), (1, 0.0), (2, 0.0)] {
        piano.set(control, value);
    }
    piano.note_on(57, velocity);
    let heard = run(&mut piano, 0.5);
    (strength(&heard, 220.0), strength(&heard, 440.0))
}

#[test]
fn a_tine_before_the_middle_of_the_pickup_sounds_an_octave_up() {
    let (first, second) = rhodes(0.0, 0.8);
    assert!(first < 0.01 * second, "{first} and {second}");
}

#[test]
fn off_the_middle_the_note_is_there_and_grows_harsher_with_force() {
    let soft = rhodes(0.35, 0.2);
    let hard = rhodes(0.35, 1.0);
    assert!(soft.0 > 3.0 * soft.1, "{soft:?}");
    assert!(hard.1 / hard.0 > 1.5 * soft.1 / soft.0, "{soft:?} {hard:?}");
}

#[test]
fn both_keyboards_stop_when_the_key_comes_up() {
    let mut rhodes = Rhodes::new(RATE);
    let mut clavinet = Clavinet::new(RATE);
    for keys in [&mut rhodes as &mut dyn Instrument, &mut clavinet] {
        keys.note_on(52, 1.0);
        let held = run(keys, 0.5);
        keys.note_off(52);
        run(keys, 0.5);
        let after = run(keys, 0.2);
        let peak = |x: &[f64]| x.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
        assert!(peak(&held) > 0.05 && peak(&held) < 1.0, "{}", peak(&held));
        assert!(peak(&after) < 0.002, "{}", peak(&after));
    }
}

#[test]
fn the_clavinet_is_in_tune() {
    for note in [29, 40, 52, 64, 76, 88] {
        let mut clavinet = Clavinet::new(RATE);
        clavinet.note_on(note, 0.7);
        let heard = run(&mut clavinet, 1.0);
        let want = frequency(note);
        // The strongest pitch within half a semitone, in steps of a cent.
        let best = (-50..=50)
            .max_by(|&a, &b| {
                let at =
                    |cents: i32| strength(&heard, want * 2.0_f64.powf(f64::from(cents) / 1200.0));
                at(a).total_cmp(&at(b))
            })
            .expect("a pitch");
        assert!(best.abs() <= 5, "note {note} is {best} cents out");
    }
}

#[test]
fn each_pickup_misses_the_harmonic_that_has_a_still_point_under_it() {
    for (which, place) in [(0.0, NECK), (1.0, BRIDGE)] {
        let mut clavinet = Clavinet::new(RATE);
        clavinet.set(0, which);
        clavinet.set(1, 0.0);
        clavinet.note_on(45, 0.7);
        let heard = run(&mut clavinet, 0.5);
        let missing = (1.0 / place).round();
        let at = |n: f64| strength(&heard, n * frequency(45));
        assert!(
            at(missing) < 0.15 * at(missing - 1.0),
            "harmonic {missing}: {} against {}",
            at(missing),
            at(missing - 1.0)
        );
    }
}
