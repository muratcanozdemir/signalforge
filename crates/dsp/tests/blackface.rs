use std::f64::consts::TAU;

use dsp::blackface::{Blackface, Driver, Front, Mixer};
use dsp::spring::Tank;

const RATE: f64 = 96_000.0;

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

fn seconds(s: f64) -> usize {
    (s * RATE) as usize
}

fn peak(of: &[f64]) -> f64 {
    of.iter().fold(0.0, |most, x| most.max(x.abs()))
}

fn close(measured: f64, expected: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < 0.2,
        "{what}: {measured:.1} V, the schematic says {expected}"
    );
}

/// The factory schematic prints what a voltmeter should read, give or take a fifth.
#[test]
fn it_rests_at_the_schematics_voltages() {
    let amp = Blackface::new(RATE);
    close(amp.front.circuit.voltage(3), 1.3, "first cathode");
    close(amp.front.circuit.voltage(4), 170.0, "first plate");
    close(amp.mixer.circuit.voltage(3), 1.3, "second cathode");
    close(amp.mixer.circuit.voltage(4), 170.0, "second plate");
    close(amp.driver.circuit.voltage(2), 8.7, "reverb driver cathode");
    close(amp.inverter.circuit.voltage(5), 77.0, "inverter cathodes");
    let (a, b) = amp.inverter.plates();
    close(a, 170.0, "one inverter plate");
    close(b, 180.0, "the other");
}

#[test]
fn the_tone_stack_scoops_the_middle() {
    let level = |hz: f64| {
        let mut front = Front::new(RATE);
        front.set(0.5, 0.5, 0.5);
        let out: Vec<f64> = (0..seconds(1.0))
            .map(|i| {
                front.circuit.advance(0.02 * sine(i, hz));
                front.circuit.voltage(Front::WIPER)
            })
            .collect();
        peak(&out[seconds(0.5)..])
    };
    let (low, middle, high) = (level(80.0), level(500.0), level(5_000.0));
    assert!(middle < 0.7 * low, "{low} {middle}");
    assert!(middle < 0.7 * high, "{middle} {high}");
}

/// A short burst, then silence: what is heard afterwards is the springs.
fn after_a_burst(reverb: f64) -> (f64, Vec<f64>) {
    let mut amp = Blackface::new(RATE);
    amp.set(0.3, 0.5, 0.5);
    amp.set_effects(reverb, 0.5, 0.0);
    let burst: Vec<f64> = (0..seconds(0.1))
        .map(|i| amp.advance(0.1 * sine(i, 440.0)))
        .collect();
    let tail = (0..seconds(3.0)).map(|_| amp.advance(0.0)).collect();
    (peak(&burst), tail)
}

#[test]
fn the_reverb_rings_on_and_dies_away() {
    let (_, dry) = after_a_burst(0.0);
    let (burst, wet) = after_a_burst(0.5);
    let at = |tail: &[f64], s: f64| peak(&tail[seconds(s)..seconds(s + 0.2)]);
    assert!(at(&wet, 0.3) > 0.03 * burst, "{} {burst}", at(&wet, 0.3));
    assert!(at(&wet, 0.3) < burst);
    assert!(at(&wet, 0.3) > 20.0 * at(&dry, 0.3));
    assert!(at(&wet, 2.5) < 0.2 * at(&wet, 0.3), "{}", at(&wet, 2.5));
}

#[test]
fn a_click_comes_back_from_the_springs_after_a_trip_and_smeared() {
    let mut tank = Tank::new(RATE);
    let out: Vec<f64> = (0..seconds(0.1))
        .map(|i| tank.advance(if i < 10 { 1.0 } else { 0.0 }))
        .collect();
    assert!(peak(&out[..seconds(0.03)]) < 1e-3);
    let echo = &out[seconds(0.032)..seconds(0.06)];
    let loud = echo.iter().filter(|x| x.abs() > 0.1 * peak(echo)).count();
    assert!(loud > seconds(0.002), "{loud}");
}

#[test]
fn the_tremolo_makes_the_level_rise_and_fall() {
    let swing = |intensity: f64| {
        let mut amp = Blackface::new(RATE);
        amp.set(0.3, 0.5, 0.5);
        amp.set_effects(0.0, 0.5, intensity);
        let out: Vec<f64> = (0..seconds(2.0))
            .map(|i| amp.advance(0.02 * sine(i, 440.0)))
            .collect();
        let levels: Vec<f64> = out[seconds(1.0)..]
            .chunks(seconds(0.01))
            .map(peak)
            .collect();
        let least = levels.iter().fold(f64::MAX, |a, &b| a.min(b));
        least / peak(&levels)
    };
    assert!(swing(0.0) > 0.95, "{}", swing(0.0));
    assert!(swing(1.0) < 0.6, "{}", swing(1.0));
}

#[test]
fn flat_out_it_stays_sane_and_comes_back_to_rest() {
    let mut amp = Blackface::new(RATE);
    amp.set(1.0, 1.0, 1.0);
    amp.set_effects(1.0, 1.0, 1.0);
    for i in 0..seconds(2.0) {
        let out = amp.advance(1.0 * sine(i, 82.4));
        assert!(out.abs() < 6.0, "{out}");
    }
    for _ in 0..seconds(5.0) {
        amp.advance(0.0);
    }
    let rest: Vec<f64> = (0..seconds(0.1)).map(|_| amp.advance(0.0)).collect();
    assert!(peak(&rest) < 0.02, "{}", peak(&rest));
    assert!(amp.driver.circuit.voltage(Driver::PLATE) > 300.0);
    assert!(amp.mixer.circuit.voltage(Mixer::SEND).abs() < 1.0);
}
