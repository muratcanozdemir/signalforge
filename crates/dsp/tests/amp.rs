use std::f64::consts::TAU;

use dsp::deluxe::{Deluxe, Front, Inverter};
use dsp::fft::fft;
use dsp::instrument::Instrument;
use dsp::power::PushPull;
use dsp::rig::{Rig, TONE_SOURCE};
use dsp::tubes::{T12AX7, T12AY7};

const RATE: f64 = 192_000.0;

fn close(measured: f64, expected: f64, within: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < within,
        "{what}: {measured:.2}, expected about {expected}"
    );
}

/// The resting voltages of a working 5E3, from Rob Robinette's "How the 5E3 Works".
#[test]
fn the_amp_rests_where_a_real_one_does() {
    let front = Front::new(RATE);
    let v = |node| front.circuit.voltage(node);
    close(
        250.0 - v(4),
        110.0,
        0.2,
        "drop across the first plate resistor",
    );
    close(
        250.0 - v(8),
        83.0,
        0.2,
        "drop across the second plate resistor",
    );
    let inverter = Inverter::new(RATE, v(8));
    close(
        250.0 - inverter.circuit.voltage(5),
        47.0,
        0.2,
        "drop across the inverter's plate resistor",
    );
    let power = PushPull::new(RATE, 200.0, 50.0);
    close(power.supply_volts(), 370.0, 0.05, "B+");
    close(power.screen_volts(), 295.0, 0.05, "screens");
    close(power.cathode_volts(), 19.0, 0.15, "output cathodes");
}

#[test]
fn triodes_pass_more_current_as_the_grid_rises() {
    for tube in [T12AX7, T12AY7] {
        assert!(tube.plate(-1.0, 150.0).amps > tube.plate(-2.0, 150.0).amps);
        // The slopes agree with small differences.
        let at = tube.plate(-1.5, 160.0);
        let grid = (tube.plate(-1.499, 160.0).amps - tube.plate(-1.501, 160.0).amps) / 0.002;
        let plate = (tube.plate(-1.5, 160.01).amps - tube.plate(-1.5, 159.99).amps) / 0.02;
        close(at.by_grid, grid, 0.001, "slope with grid");
        close(at.by_plate, plate, 0.001, "slope with plate");
    }
}

/// The swing of `signal`'s settled second half.
fn swing(signal: &[f64]) -> f64 {
    let tail = &signal[signal.len() / 2..];
    let (low, high) = tail
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
    (high - low) / 2.0
}

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

#[test]
fn the_inverter_gives_two_equal_and_opposite_signals() {
    let mut inverter = Inverter::new(RATE, 170.0);
    let both: Vec<(f64, f64)> = (0..19_200)
        .map(|i| inverter.advance(170.0 + 5.0 * sine(i, 440.0)))
        .collect();
    let plate: Vec<f64> = both.iter().map(|p| p.0).collect();
    let cathode: Vec<f64> = both.iter().map(|p| p.1).collect();
    close(swing(&plate), swing(&cathode), 0.05, "equal halves");
    // It does not amplify.
    assert!(
        swing(&plate) > 3.5 && swing(&plate) < 5.0,
        "{}",
        swing(&plate)
    );
    let sum: Vec<f64> = both.iter().map(|p| p.0 + p.1).collect();
    assert!(swing(&sum) < 0.1 * swing(&plate), "{}", swing(&sum));
}

#[test]
fn the_supply_sags_when_driven_hard_and_recovers() {
    let mut power = PushPull::new(RATE, 200.0, 50.0);
    let idle = power.screen_volts();
    for i in 0..96_000 {
        let s = 19.0 * sine(i, 220.0);
        power.advance(200.0 + s, 50.0 - s);
    }
    let loud = power.screen_volts();
    assert!(loud < idle - 15.0, "{idle} {loud}");
    for _ in 0..96_000 {
        power.advance(200.0, 50.0);
    }
    assert!((power.screen_volts() - idle).abs() < 2.0);
}

/// Harmonics 2 to 10 over the fundamental, for a sine of `volts` into the jack.
fn distortion(volume: f64, volts: f64) -> (f64, f64) {
    const N: usize = 1 << 15;
    let mut amp = Deluxe::new(RATE);
    amp.set(volume, 0.6);
    // 20 cycles in the window.
    let hz = 20.0 * RATE / N as f64;
    let out: Vec<f64> = (0..3 * N)
        .map(|i| amp.advance(volts * sine(i, hz)))
        .collect();
    let mut re = out[2 * N..].to_vec();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let size = |k: usize| 2.0 * re[k].hypot(im[k]) / N as f64;
    let harmonics = (2..=10).map(|n| size(20 * n).powi(2)).sum::<f64>().sqrt();
    (size(20), harmonics / size(20))
}

#[test]
fn louder_is_dirtier() {
    let (quiet, clean) = distortion(0.3, 0.02);
    let (loud, dirty) = distortion(1.0, 0.3);
    assert!(quiet > 0.001 && loud > 3.0 * quiet, "{quiet} {loud}");
    assert!(clean < 0.08, "clean: {clean}");
    assert!(dirty > 0.2, "dirty: {dirty}");
    assert!(loud < 1.6, "the power stage limits: {loud}");
}

#[test]
fn an_idle_amp_is_silent_and_a_slammed_one_stays_finite() {
    let mut rig = Rig::new(48_000.0);
    let idle = (0..4800).fold(0.0_f64, |m, _| m.max(rig.advance().abs()));
    assert!(idle < 1e-3, "{idle}");
    rig.set(0, 1.0);
    rig.set(3, 1e9);
    rig.set(5, 1.0);
    rig.set(2, TONE_SOURCE as f64);
    for _ in 0..24_000 {
        let out = rig.advance();
        assert!(out.is_finite() && out.abs() < 6.0, "{out}");
    }
}

#[test]
fn a_recording_is_played_in_a_loop() {
    let mut rig = Rig::new(48_000.0);
    rig.set(2, 3.0);
    let room = rig.recording(100);
    for (i, x) in room.iter_mut().enumerate() {
        *x = (TAU as f32 * i as f32 / 100.0).sin() * 0.3;
    }
    let out = (0..9600).fold(0.0_f64, |m, _| m.max(rig.advance().abs()));
    assert!(out > 0.01, "{out}");
    assert_eq!(rig.recording(1 << 30).len(), 60 * 48_000);
}
