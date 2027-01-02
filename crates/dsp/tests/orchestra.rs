use std::f64::consts::TAU;

use dsp::instrument::{Instrument, frequency};
use dsp::orchestra::{self as orch, INSTRUMENTS, Orchestra};

const RATE: f64 = 48_000.0;

/// An instrument alone, dry and without vibrato or breath.
fn dry(number: usize) -> Orchestra {
    let mut o = Orchestra::new(RATE);
    for (control, value) in [
        (orch::INSTRUMENT, number as f64),
        (orch::VIBRATO, 0.0),
        (orch::NOISE, 0.0),
        (orch::HALL, 0.0),
    ] {
        o.set(control, value);
    }
    o
}

fn run(o: &mut Orchestra, seconds: f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|_| o.advance())
        .collect()
}

/// How strong one frequency is in these samples, which hold a whole number of its turns nearly.
fn strength(x: &[f64], hz: f64) -> f64 {
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, y)| {
        let window = 0.5 - 0.5 * (TAU * i as f64 / x.len() as f64).cos();
        let a = TAU * hz * i as f64 / RATE;
        (re + window * y * a.cos(), im + window * y * a.sin())
    });
    4.0 * (re * re + im * im).sqrt() / x.len() as f64
}

fn db(a: f64, b: f64) -> f64 {
    20.0 * (a / b).log10()
}

#[test]
fn every_instrument_sounds_stays_in_bounds_and_falls_silent() {
    for number in 0..INSTRUMENTS {
        for key in [0, 64, 127] {
            let mut o = dry(number);
            o.note_on(key, 1.0);
            let sound = run(&mut o, 0.3);
            let peak = sound.iter().fold(0.0_f64, |p, x| p.max(x.abs()));
            assert!(peak > 0.02 && peak < 1.5, "{number} at {key}: {peak}");
        }
        let mut o = dry(number);
        o.note_on(64, 1.0);
        o.note_off(64);
        let after = run(&mut o, 15.0);
        let end = &after[after.len() - 4800..];
        assert!(end.iter().all(|x| x.abs() < 1e-3), "{number} rings on");
    }
}

#[test]
fn a_held_note_is_in_tune_and_has_the_measured_harmonics() {
    // A clarinet's D4 has next to no second harmonic but a strong third; a flute's D5 has a second
    // as strong as its first. Both are what the recordings hold.
    for (number, note, harmonic, low, high) in [
        (4, 62, 2, -60.0, -20.0),
        (4, 62, 3, -12.0, 12.0),
        (1, 74, 2, -8.0, 8.0),
    ] {
        let mut o = dry(number);
        o.set(orch::TOUCH, 1.0);
        o.note_on(note, 1.0);
        let sound = run(&mut o, 1.5);
        let settled = &sound[24_000..];
        let f = frequency(note);
        let first = strength(settled, f);
        assert!(
            first > 10.0 * strength(settled, f * 1.01),
            "{number} is out of tune"
        );
        let got = db(strength(settled, f * f64::from(harmonic)), first);
        assert!(
            got > low && got < high,
            "instrument {number}, harmonic {harmonic}: {got:.1} dB"
        );
    }
}

#[test]
fn playing_harder_makes_a_trumpet_brighter() {
    let upper = |touch: f64| {
        let mut o = dry(9);
        o.set(orch::TOUCH, touch);
        o.note_on(64, 1.0);
        let sound = run(&mut o, 1.0);
        let settled = &sound[24_000..];
        let f = frequency(64);
        db(strength(settled, 8.0 * f), strength(settled, f))
    };
    assert!(
        upper(1.0) > upper(0.0) + 10.0,
        "{} then {}",
        upper(0.0),
        upper(1.0)
    );
}

#[test]
fn a_section_is_not_one_player_louder() {
    // Players a little apart in pitch drift in and out of step, so the loudness wanders.
    let wander = |players: f64| {
        let mut o = dry(12);
        o.set(orch::SECTION, players);
        o.note_on(69, 0.8);
        let sound = run(&mut o, 3.0);
        let levels: Vec<f64> = sound[48_000..]
            .chunks(4800)
            .map(|c| (c.iter().map(|x| x * x).sum::<f64>() / 4800.0).sqrt())
            .collect();
        let mean = levels.iter().sum::<f64>() / levels.len() as f64;
        let spread = levels.iter().map(|l| (l - mean).powi(2)).sum::<f64>();
        (spread / levels.len() as f64).sqrt() / mean
    };
    assert!(
        wander(1.0) < 0.01 && wander(6.0) > 0.05,
        "{} {}",
        wander(1.0),
        wander(6.0)
    );
}

#[test]
fn a_bar_rings_at_its_note_and_a_marimbas_second_mode_is_two_octaves_up() {
    let mut o = dry(26);
    o.note_on(60, 1.0);
    let sound = run(&mut o, 0.2);
    let f = frequency(60);
    let at = |times: f64| {
        // The strongest within a third of a semitone, for a bar is not tuned perfectly.
        (-20..=20)
            .map(|i| strength(&sound, f * times * (1.0 + 0.001 * f64::from(i))))
            .fold(0.0_f64, f64::max)
    };
    assert!(at(1.0) > 10.0 * at(2.0));
    assert!(at(4.0) > 3.0 * at(2.0));
}

#[test]
fn letting_go_damps_a_vibraphone_but_not_a_glockenspiel() {
    let after = |number: usize, note: u8| {
        let mut o = dry(number);
        o.note_on(note, 1.0);
        run(&mut o, 0.1);
        o.note_off(note);
        run(&mut o, 0.8);
        let tail = run(&mut o, 0.1);
        tail.iter().fold(0.0_f64, |p, x| p.max(x.abs()))
    };
    assert!(after(27, 69) < 1e-3, "{}", after(27, 69));
    assert!(after(24, 91) > 5e-3, "{}", after(24, 91));
}

#[test]
fn a_phrase_plays_by_itself_and_stops() {
    let mut o = dry(8);
    o.set(orch::PLAYS, 1.0);
    let sound = run(&mut o, 2.0);
    assert!(sound.iter().any(|x| x.abs() > 0.05));
    o.set(orch::PLAYS, 0.0);
    run(&mut o, 1.0);
    assert!(run(&mut o, 0.1).iter().all(|x| x.abs() < 1e-3));
}
