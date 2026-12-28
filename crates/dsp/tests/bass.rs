use std::f64::consts::{PI, TAU};

use dsp::bass::Bass;
use dsp::fft::fft;
use dsp::instrument::{Instrument, frequency};
use dsp::ladder::{Ladder, response};
use dsp::osc::{saw, square};

const RATE: f64 = 48_000.0;

fn play(bass: &mut Bass, seconds: f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|_| bass.advance())
        .collect()
}

fn peak(signal: &[f64]) -> f64 {
    signal.iter().fold(0.0, |m, x| m.max(x.abs()))
}

#[test]
fn ladder_gain_matches_its_formula() {
    for (hz, cutoff, feedback) in [
        (100.0, 1000.0, 0.0),
        (1000.0, 1000.0, 2.0),
        (6000.0, 800.0, 1.0),
    ] {
        let mut filter = Ladder::default();
        let size = 1e-4;
        let mut squares = 0.0;
        for n in 0..48_000 {
            let input = size * (TAU * hz * n as f64 / RATE).sin();
            let out = filter.advance(input, cutoff, feedback, RATE);
            if n >= 24_000 {
                squares += out * out;
            }
        }
        // From the mean square, since few samples land on a high sine's peak.
        let amplitude = (2.0 * squares / 24_000.0).sqrt();
        let expected = response(hz, cutoff, feedback, RATE);
        let gain = amplitude / size;
        assert!(
            (gain - expected).abs() < 0.01 * expected,
            "{hz}: {gain} {expected}"
        );
    }
}

#[test]
fn ladder_falls_24_decibels_an_octave() {
    let db = |hz| 20.0 * response(hz, 100.0, 0.0, RATE).log10();
    assert!((db(2000.0) - db(4000.0) - 24.0).abs() < 1.0);
    // At the cutoff, each of the four stages is 3 dB down.
    assert!((response(100.0, 100.0, 0.0, RATE) - 0.25).abs() < 1e-9);
    assert!((response(PI, 100.0, 0.0, RATE) - 1.0).abs() < 0.01);
}

#[test]
fn ladder_rings_at_its_cutoff_and_stays_bounded() {
    let mut filter = Ladder::default();
    filter.advance(1.0, 500.0, 4.2, RATE);
    let out: Vec<f64> = (0..48_000)
        .map(|_| filter.advance(0.0, 500.0, 4.2, RATE))
        .collect();
    let tail = &out[24_000..];
    assert!(peak(tail) > 0.05 && peak(tail) < 1.0, "{}", peak(tail));
    let rises = tail
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    assert!(
        (rises as f64 - 250.0).abs() < 8.0,
        "{rises} cycles in half a second"
    );
}

/// The loudest component that is not a harmonic of the wave, relative to the fundamental.
fn alias(wave: impl Fn(f64, f64) -> f64) -> f64 {
    const N: usize = 8192;
    let cycles = 599; // about 3.5 kHz, and no harmonic folds onto another
    let step = cycles as f64 / N as f64;
    let mut re: Vec<f64> = (0..N)
        .map(|n| wave((n as f64 * step).fract(), step))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let size = |k: usize| re[k].hypot(im[k]);
    let worst = (1..N / 2)
        .filter(|k| k % cycles != 0)
        .map(size)
        .fold(0.0, f64::max);
    worst / size(cycles)
}

#[test]
fn rounding_the_jumps_reduces_aliasing() {
    let naive_saw = alias(|phase, _| 2.0 * phase - 1.0);
    assert!(alias(saw) < 0.4 * naive_saw, "{} {naive_saw}", alias(saw));
    let naive_square = alias(|phase, _| if phase < 0.5 { 1.0 } else { -1.0 });
    assert!(alias(square) < 0.4 * naive_square);
}

#[test]
fn one_note_at_a_time_newest_first() {
    let mut bass = Bass::new(RATE);
    bass.set(6, 0.0); // no glide
    bass.note_on(36, 0.8);
    bass.note_on(43, 0.8);
    play(&mut bass, 0.01);
    assert_eq!(bass.pitch(), frequency(43));
    bass.note_off(43);
    play(&mut bass, 0.01);
    assert_eq!(bass.pitch(), frequency(36));
    bass.note_off(36);
    play(&mut bass, 0.5);
    assert_eq!(peak(&play(&mut bass, 0.1)), 0.0);
}

#[test]
fn glide_passes_through_the_pitches_between() {
    let mut bass = Bass::new(RATE);
    bass.set(6, 0.3);
    bass.note_on(36, 0.8);
    play(&mut bass, 0.05);
    bass.note_on(48, 0.8);
    play(&mut bass, 0.05);
    assert!(bass.pitch() > frequency(36) && bass.pitch() < frequency(48));
    play(&mut bass, 1.0);
    assert!((bass.pitch() / frequency(48) - 1.0).abs() < 1e-3);
}

#[test]
fn stays_finite_and_sensible_at_the_extremes() {
    let mut bass = Bass::new(RATE);
    for control in 0..8 {
        bass.set(control, 1e12);
    }
    for note in 0..=127 {
        bass.note_on(note, 1.0);
        let out = play(&mut bass, 0.005);
        assert!(out.iter().all(|x| x.is_finite() && x.abs() < 1.5));
    }
}
