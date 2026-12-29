use dsp::fft::fft;
use dsp::guitar::{Guitar, PHRASE, STRINGS};
use dsp::instrument::{Instrument, frequency};
use dsp::phrase::PHRASES;

const RATE: f64 = 48_000.0;
const N: usize = 1 << 15;

fn play(guitar: &mut Guitar, samples: usize) -> Vec<f64> {
    (0..samples).map(|_| guitar.advance()).collect()
}

fn peak(signal: &[f64]) -> f64 {
    signal.iter().fold(0.0, |m, x| m.max(x.abs()))
}

fn spectrum(signal: &[f64]) -> Vec<f64> {
    let mut re: Vec<f64> = (0..N)
        .map(|i| signal[i] * (std::f64::consts::PI * i as f64 / N as f64).sin().powi(2))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    (0..N / 2).map(|k| re[k].hypot(im[k])).collect()
}

/// The frequency of the strongest peak within 3% of `near`, refined between bins.
fn strongest(s: &[f64], near: f64) -> f64 {
    let bin = |hz: f64| (hz / RATE * N as f64) as usize;
    let k = (bin(near * 0.97)..=bin(near * 1.03) + 1)
        .max_by(|&a, &b| s[a].total_cmp(&s[b]))
        .unwrap();
    let (l, m, r) = (s[k - 1].ln(), s[k].ln(), s[k + 1].ln());
    (k as f64 + 0.5 * (l - r) / (l - 2.0 * m + r)) * RATE / N as f64
}

#[test]
fn strings_are_in_tune() {
    for note in [40, 57, 69, 81] {
        let mut guitar = Guitar::new(RATE);
        guitar.set(1, 0.13);
        guitar.note_on(note, 1.0);
        let hz = strongest(&spectrum(&play(&mut guitar, N)), frequency(note));
        let cents = 1200.0 * (hz / frequency(note)).log2();
        assert!(cents.abs() < 4.0, "note {note}: {cents} cents");
    }
}

#[test]
fn pickup_cannot_hear_a_harmonic_with_a_still_point_over_it() {
    let harmonic = |pickup: f64, n: f64| {
        let mut guitar = Guitar::new(RATE);
        guitar.set(0, 0.13);
        guitar.set(1, pickup);
        guitar.note_on(45, 1.0);
        let s = spectrum(&play(&mut guitar, N));
        let k = (n * frequency(45) / RATE * N as f64).round() as usize;
        peak(&s[k - 2..=k + 2])
    };
    // A quarter of the way along is a still point of every fourth harmonic.
    assert!(harmonic(0.25, 4.0) < 0.2 * harmonic(0.125, 4.0));
}

#[test]
fn a_string_rings_down_and_a_lifted_finger_stops_it() {
    let mut guitar = Guitar::new(RATE);
    guitar.note_on(52, 0.8);
    let early = peak(&play(&mut guitar, 4800));
    play(&mut guitar, 96_000);
    let late = peak(&play(&mut guitar, 4800));
    assert!(
        early > 0.05 && late < 0.5 * early && late > 0.0,
        "{early} {late}"
    );
    guitar.note_off(52);
    play(&mut guitar, 14_400);
    assert!(peak(&play(&mut guitar, 4800)) < 1e-3);
}

#[test]
fn more_notes_than_strings_and_extremes_stay_sensible() {
    let mut guitar = Guitar::new(RATE);
    for control in 0..PHRASE {
        guitar.set(control, 1e12);
    }
    for note in (0..=127).chain([40; STRINGS]) {
        guitar.note_on(note, 1.0);
        assert!(
            play(&mut guitar, 240)
                .iter()
                .all(|x| x.is_finite() && x.abs() < 8.0)
        );
    }
}

#[test]
fn a_stiff_strings_high_harmonics_are_sharp() {
    let mut guitar = Guitar::new(RATE);
    guitar.set(1, 0.13);
    guitar.set(2, 1.0);
    guitar.set(5, 1.0);
    guitar.note_on(40, 1.0);
    let s = spectrum(&play(&mut guitar, N));
    let cents = |n: f64| {
        let ideal = n * frequency(40);
        1200.0 * (strongest(&s, ideal) / ideal).log2()
    };
    assert!(
        cents(20.0) > cents(1.0) + 3.0,
        "{} {}",
        cents(1.0),
        cents(20.0)
    );
}

#[test]
fn no_two_plucks_are_alike() {
    let mut guitar = Guitar::new(RATE);
    let mut pluck = || {
        guitar.note_on(52, 0.8);
        let heard = play(&mut guitar, 4800);
        guitar.note_off(52);
        play(&mut guitar, 48_000);
        heard
    };
    let (one, two) = (pluck(), pluck());
    let apart: f64 = one.iter().zip(&two).map(|(a, b)| (a - b).abs()).sum();
    let size: f64 = one.iter().map(|a| a.abs()).sum();
    assert!(apart > 0.05 * size, "{apart} {size}");
}

#[test]
fn every_phrase_plays_round_and_stops_when_told() {
    for (n, phrase) in PHRASES.iter().enumerate() {
        let mut guitar = Guitar::new(RATE);
        guitar.set(PHRASE, (n + 1) as f64);
        let round = (phrase.length * phrase.eighth * RATE) as usize;
        for turn in 0..2 {
            // Every second of it has something to hear, and nothing is too loud.
            for second in play(&mut guitar, round).chunks(RATE as usize) {
                let top = peak(second);
                assert!(top > 0.01 && top < 2.0, "phrase {n}, turn {turn}: {top}");
            }
        }
        guitar.set(PHRASE, 0.0);
        play(&mut guitar, 24_000);
        assert!(peak(&play(&mut guitar, 4800)) < 1e-3, "{n}");
    }
}

#[test]
fn a_phrases_strokes_come_in_order_and_within_the_guitars_reach() {
    for phrase in &PHRASES {
        assert!(phrase.strokes.windows(2).all(|w| w[0].at < w[1].at));
        for stroke in phrase.strokes {
            assert!(stroke.at < phrase.length);
            assert!(!stroke.notes.is_empty() && stroke.notes.len() <= STRINGS);
            assert!(stroke.notes.iter().all(|&n| n >= 40));
        }
    }
}
