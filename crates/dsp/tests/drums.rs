use std::f64::consts::TAU;

use dsp::drums::{CLAP, CLOSED_HAT, COWBELL, Drums, FIRST_STEP, KICK, OPEN_HAT, SNARE, STEPS};
use dsp::fft::fft;
use dsp::instrument::Instrument;
use dsp::svf::Svf;

const RATE: f64 = 48_000.0;

fn hit(drum: u8, samples: usize) -> Vec<f64> {
    let mut drums = Drums::new(RATE);
    drums.set(0, 0.0);
    drums.strike(drum);
    (0..samples).map(|_| drums.advance()).collect()
}

fn peak(signal: &[f64]) -> f64 {
    signal.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// The share of a sound's energy above `hz`.
fn above(signal: &[f64], hz: f64) -> f64 {
    let mut re = signal[..4096].to_vec();
    let mut im = vec![0.0; 4096];
    fft(&mut re, &mut im);
    let power = |k: usize| re[k] * re[k] + im[k] * im[k];
    let total: f64 = (0..2048).map(power).sum();
    let split = (hz / RATE * 4096.0) as usize;
    (split..2048).map(power).sum::<f64>() / total
}

#[test]
fn filter_peaks_at_its_frequency() {
    let gain = |hz: f64| {
        let mut filter = Svf::default();
        let out: Vec<f64> = (0..48_000)
            .map(|n| {
                filter
                    .advance((TAU * hz * n as f64 / RATE).sin(), 1000.0, 5.0, RATE)
                    .band
            })
            .collect();
        peak(&out[24_000..])
    };
    assert!((gain(1000.0) - 5.0).abs() < 0.05);
    assert!(gain(250.0) < 0.3 && gain(4000.0) < 0.3);
}

#[test]
fn each_drum_sounds_and_dies() {
    for drum in [KICK, SNARE, CLOSED_HAT, OPEN_HAT, CLAP, COWBELL] {
        let out = hit(drum, 192_000);
        assert!(
            peak(&out[..4800]) > 0.03,
            "drum {drum}: {}",
            peak(&out[..4800])
        );
        assert!(peak(&out[180_000..]) < 1e-3, "drum {drum} still ringing");
    }
}

#[test]
fn kick_is_low_and_hats_are_high() {
    assert!(above(&hit(KICK, 4096), 500.0) < 0.05);
    assert!(above(&hit(CLOSED_HAT, 4096), 5000.0) > 0.8);
}

#[test]
fn closing_the_hat_stops_the_open_one() {
    let mut drums = Drums::new(RATE);
    drums.set(0, 0.0);
    drums.strike(OPEN_HAT);
    for _ in 0..2400 {
        drums.advance();
    }
    drums.strike(CLOSED_HAT);
    let after: Vec<f64> = (0..14_400).map(|_| drums.advance()).collect();
    assert!(peak(&after[9600..]) < 1e-3);
}

#[test]
fn the_pattern_plays_in_time_and_ignores_bad_values() {
    let mut drums = Drums::new(RATE);
    drums.set(1, 120.0);
    drums.set(2, 0.1); // short kick
    drums.set(FIRST_STEP + 2, f64::from(KICK));
    drums.set(FIRST_STEP + STEPS, 1.0);
    drums.set(FIRST_STEP, 64.0);
    drums.set(FIRST_STEP, f64::NAN);
    let out: Vec<f64> = (0..18_000).map(|_| drums.advance()).collect();
    assert!(peak(&out[..12_000]) < 1e-9, "silent until the third step");
    assert!(peak(&out[12_000..]) > 0.2);
}
