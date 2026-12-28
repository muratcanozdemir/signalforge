use std::f64::consts::TAU;

use dsp::chain::*;
use dsp::fx::{Echo, Reverb, Tremolo};
use dsp::instrument::Instrument;

const RATE: f64 = 48_000.0;

#[test]
fn an_echo_comes_back_on_time_and_fades() {
    let mut echo = Echo::new(RATE, 0.1);
    let out: Vec<f64> = (0..12_000)
        .map(|i| echo.advance(f64::from(u8::from(i == 0)), 0.1, 0.5))
        .collect();
    let loudest = |from: usize, to: usize| {
        (from..to)
            .max_by(|&a, &b| out[a].abs().total_cmp(&out[b].abs()))
            .unwrap()
    };
    let (first, second) = (loudest(0, 7_000), loudest(7_000, 12_000));
    assert_eq!(first, 4_800);
    assert!((9_600..9_610).contains(&second), "{second}");
    assert!(out[second] < 0.5 * out[first] && out[second] > 0.0);
}

/// The energy of the reverberation between two times, after a click.
fn energy(seconds: f64, from: f64, to: f64) -> f64 {
    let mut reverb = Reverb::new(RATE, 0.0);
    let out: Vec<f64> = (0..(to * RATE) as usize)
        .map(|i| reverb.advance(f64::from(u8::from(i == 0)), seconds))
        .collect();
    out[(from * RATE) as usize..].iter().map(|x| x * x).sum()
}

#[test]
fn reverberation_fades_in_about_the_time_asked_for() {
    // Half the time should cost 30 dB. The damping of the treble makes it a little more.
    let drop = 10.0 * (energy(2.0, 0.2, 0.4) / energy(2.0, 1.2, 1.4)).log10();
    assert!((27.0..45.0).contains(&drop), "{drop} dB");
}

#[test]
fn tremolo_swings_by_its_depth() {
    let mut tremolo = Tremolo::default();
    let gains: Vec<f64> = (0..48_000).map(|_| tremolo.gain(0.6, 4.0, RATE)).collect();
    let (low, high) = gains
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &g| (l.min(g), h.max(g)));
    assert!((low - 0.4).abs() < 1e-3 && (high - 1.0).abs() < 1e-3);
}

/// A chain with its recording set to a sine, its amp and speaker out.
fn bare() -> Chain {
    let mut chain = Chain::new(RATE);
    let samples = chain.recording(480);
    for (i, x) in samples.iter_mut().enumerate() {
        *x = (TAU * i as f64 / 48.0).sin() as f32;
    }
    chain.set(SOURCE, RECORDING as f64);
    chain.set(AMP, 0.0);
    chain.set(LEVEL, 1.0);
    chain
}

#[test]
fn with_everything_out_the_chain_passes_the_sound_on() {
    let mut chain = bare();
    for i in 0..4_800 {
        let (left, right) = chain.advance_stereo();
        let expected = 0.5 * f64::from((TAU * f64::from(i % 480) / 48.0).sin() as f32);
        assert!((left - expected).abs() < 1e-9 && left == right, "{i}");
    }
}

/// Plays a chord for half a second and gives the root mean square of what comes out.
fn loudness(chain: &mut Chain) -> f64 {
    for note in [40, 47, 52] {
        chain.note_on(note, 0.8);
    }
    let mut squares = 0.0;
    for _ in 0..24_000 {
        let (left, right) = chain.advance_stereo();
        assert!(left.is_finite() && right.is_finite() && left.abs() < 20.0);
        squares += left * left;
    }
    for note in [40, 47, 52] {
        chain.note_off(note);
    }
    (squares / 24_000.0).sqrt()
}

#[test]
fn every_instrument_sounds_through_every_amp() {
    let mut chain = Chain::new(RATE);
    for amp in 0..=5 {
        for source in [GUITAR, PIANO, ORGAN, SYNTH_BASS, PAD] {
            chain.set(SOURCE, source as f64);
            chain.set(AMP, amp as f64);
            let rms = loudness(&mut chain);
            assert!(rms > 0.005, "instrument {source}, amp {amp}: {rms}");
        }
    }
}

#[test]
fn the_chain_stays_finite_at_the_extremes() {
    for end in [0, 1] {
        let mut chain = Chain::new(RATE);
        for (control, range) in RANGES.iter().enumerate() {
            if control != SOURCE {
                chain.set(control, if end == 0 { range.0 } else { range.1 });
            }
        }
        chain.set(AMP, 4.0);
        loudness(&mut chain);
    }
}
