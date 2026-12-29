use std::f64::consts::TAU;

use dsp::jcm::{Gain, Jcm, Tone};

const RATE: f64 = 96_000.0;

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

fn close(measured: f64, expected: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < 0.2,
        "{what}: {measured:.1} V, the drawing says {expected}"
    );
}

#[test]
fn it_rests_at_the_drawings_voltages() {
    let amp = Jcm::new(RATE);
    close(amp.gain.circuit.voltage(3), 2.0, "first cathode");
    close(amp.gain.circuit.voltage(Gain::PLATE), 250.0, "first plate");
    close(amp.gain.circuit.voltage(9), 3.0, "cold clipper's cathode");
    close(amp.tone.circuit.voltage(4), 1.1, "third cathode");
    close(amp.tone.circuit.voltage(Tone::FOLLOWER), 170.0, "follower");
}

/// How much of the output is not at the pitch played: the distortion.
fn distortion(gain: f64, master: f64) -> (f64, f64) {
    let mut amp = Jcm::new(RATE);
    amp.set(gain, 0.5, 0.5, 0.5, 0.3);
    amp.set_master(master);
    let out: Vec<f64> = (0..96_000)
        .map(|i| amp.advance(0.1 * sine(i, 220.0)))
        .collect();
    let steady = &out[48_000..];
    let (mut re, mut im, mut all) = (0.0, 0.0, 0.0);
    let mean = steady.iter().sum::<f64>() / steady.len() as f64;
    for (i, x) in steady.iter().enumerate() {
        let w = TAU * 220.0 * i as f64 / RATE;
        re += (x - mean) * w.cos();
        im += (x - mean) * w.sin();
        all += (x - mean) * (x - mean);
    }
    let n = steady.len() as f64;
    let (all, note) = (all / n, 2.0 * (re * re + im * im) / (n * n));
    ((1.0 - note / all).max(0.0).sqrt(), all.sqrt())
}

#[test]
fn the_gain_knob_sets_the_distortion_and_the_master_the_loudness() {
    let (clean, _) = distortion(0.1, 0.25);
    let (dirty, loud) = distortion(1.0, 0.25);
    assert!(dirty > 5.0 * clean && dirty > 0.2, "{clean} {dirty}");
    let (still_dirty, quiet) = distortion(1.0, 0.08);
    assert!(still_dirty > 0.2, "{still_dirty}");
    assert!(quiet < 0.3 * loud, "{quiet} {loud}");
}

#[test]
fn flat_out_it_stays_sane_and_comes_back_to_rest() {
    let mut amp = Jcm::new(RATE);
    amp.set(1.0, 1.0, 1.0, 1.0, 1.0);
    amp.set_master(1.0);
    for i in 0..192_000 {
        let out = amp.advance(sine(i, 82.4));
        assert!(out.abs() < 6.0, "{out}");
    }
    for _ in 0..480_000 {
        amp.advance(0.0);
    }
    let rest = (0..9_600)
        .map(|_| amp.advance(0.0).abs())
        .fold(0.0, f64::max);
    assert!(rest < 0.02, "{rest}");
}
