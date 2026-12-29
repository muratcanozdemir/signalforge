use std::f64::consts::TAU;

use dsp::svt::{FOLLOWER, PLATE, Svt, input};

const RATE: f64 = 96_000.0;

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

fn peak(signal: &[f64]) -> f64 {
    signal.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

#[test]
fn it_rests_where_a_big_stage_should() {
    let first = input(RATE);
    // The follower sits just above the plate that drives it.
    let (plate, follower) = (first.voltage(PLATE), first.voltage(FOLLOWER));
    assert!(plate > 120.0 && plate < 250.0, "{plate}");
    assert!(follower > plate && follower < plate + 15.0, "{follower}");
    let amp = Svt::new(RATE);
    assert!(
        (amp.supply_volts() - 655.0).abs() < 10.0,
        "{}",
        amp.supply_volts()
    );
    // The screens hang at about half the plates' voltage.
    let share = amp.screen_volts() / amp.supply_volts();
    assert!((share - 0.5).abs() < 0.05, "{share}");
}

/// How large a quiet tone comes out.
fn gain(treble: f64, bass: f64, middle: f64, hz: f64) -> f64 {
    let mut amp = Svt::new(RATE);
    amp.set(0.3, treble, bass, middle);
    for _ in 0..(2.0 * RATE) as usize {
        amp.advance(0.0);
    }
    let out: Vec<f64> = (0..48_000)
        .map(|i| amp.advance(0.005 * sine(i, hz)))
        .collect();
    peak(&out[24_000..])
}

#[test]
fn each_tone_control_moves_its_own_part() {
    let bass = |hz| gain(0.5, 1.0, 0.5, hz) / gain(0.5, 0.0, 0.5, hz);
    let treble = |hz| gain(1.0, 0.5, 0.5, hz) / gain(0.0, 0.5, 0.5, hz);
    let middle = |hz| gain(0.5, 0.5, 1.0, hz) / gain(0.5, 0.5, 0.0, hz);
    assert!(bass(50.0) > 2.0 && bass(50.0) > 2.0 * bass(3_000.0));
    // The 47 pF capacitor puts the treble control's reach well up.
    assert!(
        treble(8_000.0) > 1.8 && treble(8_000.0) > 1.6 * treble(50.0),
        "{}",
        treble(8_000.0)
    );
    assert!(middle(800.0) > 3.0 && middle(800.0) > 2.0 * middle(50.0));
}

#[test]
fn abused_it_keeps_its_supply_and_falls_quiet() {
    for hz in [55.0, 330.0, 3_000.0] {
        let mut amp = Svt::new(RATE);
        amp.set(1.0, 1.0, 1.0, 1.0);
        for i in 0..48_000 {
            let out = amp.advance(2.0 * sine(i, hz));
            assert!(out.is_finite() && out.abs() < 2.0, "{hz}: {out}");
            assert!(amp.supply_volts() > 500.0, "{hz}: {}", amp.supply_volts());
        }
        let after: Vec<f64> = (0..96_000).map(|_| amp.advance(0.0)).collect();
        let end = peak(&after[91_200..]);
        assert!(end < 0.05, "{hz}: still making {end}");
    }
}
