use dsp::fft::fft;
use dsp::guitar::{Guitar, STRINGS};
use dsp::instrument::{Instrument, frequency};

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
    for control in 0..5 {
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
