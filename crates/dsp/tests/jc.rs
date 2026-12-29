use std::f64::consts::TAU;

use dsp::instrument::Instrument;
use dsp::jc::{Chorus, Effect, Input, Jc, Recovery};
use dsp::rig::Rig;

const RATE: f64 = 96_000.0;

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

#[test]
fn every_transistor_rests_with_room_to_swing() {
    let amp = Jc::new(RATE);
    for drain in [
        amp.input.circuit.voltage(Input::DRAIN),
        amp.recovery.circuit.voltage(5),
        amp.recovery.circuit.voltage(Recovery::DRAIN),
    ] {
        assert!((8.0..24.0).contains(&drain), "{drain}");
    }
}

/// The level at `hz` and at twice that, from a second of playing.
fn harmonics(amp: &mut Jc, size: f64, hz: f64) -> (f64, f64) {
    let out: Vec<f64> = (0..96_000)
        .map(|i| amp.advance(size * sine(i, hz)))
        .collect();
    let at = |f: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in out[48_000..].iter().enumerate() {
            let w = TAU * f * i as f64 / RATE;
            re += x * w.cos();
            im += x * w.sin();
        }
        re.hypot(im) / 24_000.0
    };
    (at(hz), at(2.0 * hz))
}

#[test]
fn it_stays_clean() {
    let (note, second) = harmonics(&mut Jc::new(RATE), 0.2, 220.0);
    assert!(note > 0.1 && second < 0.05 * note, "{note} {second}");
}

#[test]
fn bright_lifts_the_treble() {
    let level = |bright| {
        let mut amp = Jc::new(RATE);
        amp.set_bright(bright);
        harmonics(&mut amp, 0.05, 6_000.0).0
    };
    assert!(level(true) > 1.3 * level(false));
}

#[test]
fn chorus_leaves_the_left_dry_and_delays_the_right() {
    let mut chorus = Chorus::new(48_000.0);
    let mut heard = 0;
    for i in 0..480 {
        let (left, right) = chorus.advance(if i == 0 { 1.0 } else { 0.0 });
        assert_eq!(left, if i == 0 { 1.0 } else { 0.0 });
        if right.abs() > 0.05 && heard == 0 {
            heard = i;
        }
    }
    // Between 2 and 5 ms: the triangle starts at its longest.
    assert!((96..=245).contains(&heard), "{heard}");

    chorus.effect = Effect::Off;
    assert_eq!(chorus.advance(0.5), (0.5, 0.5));
    chorus.effect = Effect::Vibrato;
    let (left, right) = chorus.advance(0.5);
    assert_eq!(left, right);
}

#[test]
fn the_rig_is_wider_with_the_chorus_on() {
    let difference = |effect: f64| {
        let mut rig = Rig::jc(48_000.0);
        rig.set(19, effect);
        rig.note_on(52, 0.8);
        (0..48_000)
            .map(|_| rig.advance_stereo())
            .fold(0.0, |most: f64, (l, r)| most.max((l - r).abs()))
    };
    assert!(difference(2.0) > 0.05, "{}", difference(2.0));
    assert!(difference(0.0) == 0.0);
}

#[test]
fn flat_out_it_stays_within_full_scale() {
    let mut amp = Jc::new(RATE);
    amp.set(1.0, 1.0, 1.0, 1.0);
    amp.set_bright(true);
    for i in 0..96_000 {
        let out = amp.advance(2.0 * sine(i, 82.4));
        assert!(out.abs() <= 1.0, "{out}");
    }
    let after: Vec<f64> = (0..192_000).map(|_| amp.advance(0.0)).collect();
    assert!(after[190_000..].iter().all(|x| x.abs() < 0.01));
}

/// Far beyond any pickup: a 5 V square wave. The jumps are too big for one go at solving, and the
/// amp once stayed stuck at full output afterwards.
#[test]
fn it_recovers_from_an_absurd_input() {
    for hz in [41.0, 1_000.0, 7_000.0] {
        let mut amp = Jc::new(RATE);
        amp.set(1.0, 1.0, 1.0, 1.0);
        amp.set_bright(true);
        for i in 0..9_600 {
            amp.advance(5.0 * sine(i, hz).signum());
        }
        let after: Vec<f64> = (0..192_000).map(|_| amp.advance(0.0)).collect();
        assert!(after[190_000..].iter().all(|x| x.abs() < 0.01), "{hz}");
    }
}
