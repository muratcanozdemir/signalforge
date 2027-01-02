//! The wah, fuzz and phaser against what theory says of them.

use std::f64::consts::{PI, TAU};

use dsp::instrument::Instrument;
use dsp::stomp::{FuzzCircuit, Pedals, Phaser, Wah, wah_frequency};

const RATE: f64 = 48_000.0;

/// How much louder or quieter a sine of `hz` comes out, after a second of it.
fn gain(hz: f64, mut step: impl FnMut(f64) -> f64) -> f64 {
    let mut peak = 0.0_f64;
    for i in 0..(2.0 * RATE) as usize {
        let y = step((TAU * hz * i as f64 / RATE).sin());
        if i as f64 > RATE {
            peak = peak.max(y.abs());
        }
    }
    peak
}

#[test]
fn the_wah_peaks_where_the_coil_and_capacitor_say() {
    // Heel and toe, from 500 mH and 10 nF.
    assert!((wah_frequency(1.0) - 2_251.0).abs() < 1.0);
    assert!((wah_frequency(0.0) - 450.0).abs() < 1.0);
    for toe in [0.0, 0.5, 1.0] {
        let at = wah_frequency(toe);
        let heard = |hz| {
            let mut wah = Wah::default();
            gain(hz, |x| wah.advance(x, toe, RATE))
        };
        assert!((heard(at) - 8.0).abs() < 0.2, "toe {toe}: {}", heard(at));
        assert!(heard(at / 2.0) < 3.0 && heard(at * 2.0) < 3.0);
    }
}

#[test]
fn the_phaser_has_two_notches_where_the_stages_make_half_a_turn() {
    let corner = 600.0;
    let heard = |hz| {
        let mut phaser = Phaser::new(RATE);
        gain(hz, |x| phaser.at(x, corner, 0.0))
    };
    // Each stage turns 2·atan(f/corner) in the analogue circuit, and the sampling bends the
    // frequencies by a tangent. Four of them make π and 3π.
    for eighth in [1.0, 3.0] {
        let bent = (eighth * PI / 8.0).tan() * (PI * corner / RATE).tan();
        let notch = RATE / PI * bent.atan();
        assert!(
            heard(notch) < 0.01,
            "notch at {notch:.0} Hz: {}",
            heard(notch)
        );
        assert!(heard(notch * 1.6) > 0.3);
    }
    assert!(heard(30.0) > 0.98);
}

#[test]
fn the_fuzz_rests_near_half_its_battery() {
    let fuzz = FuzzCircuit::new(4.0 * RATE);
    // Nodes 4 and 7: the second transistor's collector and emitter.
    let (collector, emitter) = (fuzz.circuit.voltage(4), fuzz.circuit.voltage(7));
    assert!((3.0..6.0).contains(&collector), "collector {collector} V");
    assert!((0.2..1.0).contains(&emitter), "emitter {emitter} V");
}

#[test]
fn the_fuzz_knob_sets_the_gain() {
    let swing = |amount: f64| {
        let mut fuzz = FuzzCircuit::new(4.0 * RATE);
        fuzz.set_fuzz(amount);
        let (mut low, mut high) = (0.0_f64, 0.0_f64);
        for i in 0..(4.0 * RATE) as usize {
            let y = fuzz.advance(0.002 * (TAU * 220.0 * i as f64 / (4.0 * RATE)).sin());
            if i > (2.0 * RATE) as usize {
                (low, high) = (low.min(y), high.max(y));
            }
        }
        high - low
    };
    assert!(
        swing(1.0) > 3.0 * swing(0.0),
        "{} and {}",
        swing(1.0),
        swing(0.0)
    );
}

/// How much of the sound is not the note itself: what the fuzz adds to a sine.
fn added(volume: f64) -> f64 {
    let rate = 4.0 * RATE;
    let mut fuzz = FuzzCircuit::new(rate);
    fuzz.set_fuzz(0.8);
    fuzz.set_volume(volume);
    let n = rate as usize;
    let heard: Vec<f64> = (0..2 * n)
        .map(|i| fuzz.advance(0.1 * (TAU * 220.0 * i as f64 / rate).sin()))
        .collect();
    // A whole second holds whole turns of the note, so its sine can be measured and taken out.
    let settled = &heard[n..];
    let (re, im) = settled
        .iter()
        .enumerate()
        .fold((0.0, 0.0), |(re, im), (i, y)| {
            let a = TAU * 220.0 * i as f64 / rate;
            (re + y * a.cos(), im + y * a.sin())
        });
    let note = 2.0 * (re * re + im * im) / (n as f64 * n as f64);
    let all = settled.iter().map(|y| y * y).sum::<f64>() / n as f64;
    ((all - note).max(0.0) / all).sqrt()
}

#[test]
fn the_fuzz_cleans_up_when_the_guitar_is_turned_down() {
    let (full, low) = (added(1.0), added(0.2));
    assert!(
        full > 0.25 && low < 0.1,
        "{full} at full, {low} turned down"
    );
}

#[test]
fn every_pedal_in_stays_finite_and_falls_quiet() {
    let mut pedals = Pedals::new(RATE);
    for (control, value) in [(0, 1.0), (2, 2.0), (3, 1.0), (4, 1.0), (7, 1.0), (9, 0.7)] {
        pedals.set(control, value);
    }
    pedals.note_on(52, 1.0);
    let mut loudest = 0.0_f64;
    for _ in 0..RATE as usize {
        let x = pedals.advance();
        assert!(x.is_finite());
        loudest = loudest.max(x.abs());
    }
    assert!(loudest > 0.05 && loudest < 4.0, "{loudest}");
    pedals.note_off(52);
    let mut last = 0.0_f64;
    for i in 0..4 * RATE as usize {
        let x = pedals.advance();
        if i > 3 * RATE as usize {
            last = last.max(x.abs());
        }
    }
    assert!(last < 0.01, "{last}");
}
