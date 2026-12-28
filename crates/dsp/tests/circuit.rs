use std::f64::consts::{PI, TAU};

use dsp::circuit::{Circuit, DIODE_IS, DIODE_NVT, GROUND};
use dsp::instrument::Instrument;
use dsp::overdrive::{Clipper, Overdrive, Tone};
use dsp::resample::Oversampler;

const RATE: f64 = 192_000.0;

/// The gain of `process` for a sine of `size`, once it has settled.
fn gain(hz: f64, size: f64, rate: f64, mut process: impl FnMut(f64) -> f64) -> f64 {
    let n = (rate / 4.0) as usize;
    let mut squares = 0.0;
    for i in 0..2 * n {
        let out = process(size * (TAU * hz * i as f64 / rate).sin());
        if i >= n {
            squares += out * out;
        }
    }
    (2.0 * squares / n as f64).sqrt() / size
}

/// The frequency that the trapezoidal rule treats as `hz`, in radians a second.
fn warped(hz: f64, rate: f64) -> f64 {
    2.0 * rate * (PI * hz / rate).tan()
}

#[test]
fn rc_low_pass_matches_its_transfer_function() {
    for hz in [100.0, 1000.0, 10_000.0] {
        let mut c = Circuit::new(2, RATE);
        c.input(1);
        c.resistor(1, 2, 1000.0);
        c.capacitor(2, GROUND, 0.22e-6);
        let measured = gain(hz, 1.0, RATE, |v| {
            c.advance(v);
            c.voltage(2)
        });
        let expected = 1.0 / 1.0_f64.hypot(warped(hz, RATE) * 1000.0 * 0.22e-6);
        assert!(
            (measured - expected).abs() < 1e-3,
            "{hz}: {measured} {expected}"
        );
    }
}

#[test]
fn clipper_has_the_op_amp_gain_for_tiny_signals() {
    // 1 + Zf / Zg, with Zf the drive resistance beside 51 pF and Zg 4.7 k in series with 47 nF.
    for hz in [100.0, 1000.0, 5000.0] {
        let w = warped(hz, RATE);
        let rf: f64 = 301_000.0;
        // The admittance of the feedback. Diodes with no voltage across them still conduct a
        // little: about 9 MΩ.
        let (ar, ai) = (1.0 / rf + 2.0 * DIODE_IS / DIODE_NVT, w * 51e-12);
        let (zr, zi) = (ar / (ar * ar + ai * ai), -ai / (ar * ar + ai * ai));
        let (gr, gi) = (4700.0, -1.0 / (w * 0.047e-6));
        let d = gr * gr + gi * gi;
        let (re, im) = (1.0 + (zr * gr + zi * gi) / d, (zi * gr - zr * gi) / d);
        let mut clipper = Clipper::new(RATE);
        clipper.set_drive(0.5);
        let measured = gain(hz, 1e-4, RATE, |v| clipper.advance(v));
        let expected = re.hypot(im);
        assert!(
            (measured / expected - 1.0).abs() < 0.01,
            "{hz}: {measured} {expected}"
        );
    }
}

/// The same clipper written as its two differential equations and integrated by another method,
/// Runge-Kutta, a hundred times as finely.
fn reference(hz: f64, size: f64, samples: usize) -> Vec<f64> {
    let rf = 301_000.0;
    let slope = |t: f64, leg: f64, across: f64| {
        let vin = size * (TAU * hz * t).sin();
        let current = (vin - leg) / 4700.0;
        let diodes = 2.0 * DIODE_IS * (across / DIODE_NVT).sinh();
        (
            current / 0.047e-6,
            (current - across / rf - diodes) / 51e-12,
        )
    };
    let fine = 200;
    let h = 1.0 / (RATE * fine as f64);
    let (mut t, mut x, mut y) = (0.0, 0.0, 0.0);
    (0..samples)
        .map(|_| {
            for _ in 0..fine {
                let a = slope(t, x, y);
                let b = slope(t + h / 2.0, x + h / 2.0 * a.0, y + h / 2.0 * a.1);
                let c = slope(t + h / 2.0, x + h / 2.0 * b.0, y + h / 2.0 * b.1);
                let d = slope(t + h, x + h * c.0, y + h * c.1);
                x += h / 6.0 * (a.0 + 2.0 * b.0 + 2.0 * c.0 + d.0);
                y += h / 6.0 * (a.1 + 2.0 * b.1 + 2.0 * c.1 + d.1);
                t += h;
            }
            size * (TAU * hz * t).sin() + y
        })
        .collect()
}

#[test]
fn clipping_matches_a_much_finer_integration() {
    let (hz, size, n) = (440.0, 0.3, 2000);
    let mut clipper = Clipper::new(RATE);
    clipper.set_drive(0.5);
    let expected = reference(hz, size, n);
    let worst = (0..n)
        .map(|i| {
            let out = clipper.advance(size * (TAU * hz * (i + 1) as f64 / RATE).sin());
            (out - expected[i]).abs()
        })
        .fold(0.0, f64::max);
    let peak = expected.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    assert!(peak > 0.6 && peak < 1.2, "clipped: {peak}");
    assert!(worst < 0.01, "differs by {worst} V");
}

#[test]
fn tone_control_moves_the_treble() {
    let at = |tone: f64, hz: f64| {
        let mut stage = Tone::new(48_000.0);
        stage.set_tone(tone);
        gain(hz, 0.1, 48_000.0, |v| stage.advance(v))
    };
    assert!(at(1.0, 3000.0) > 3.0 * at(0.0, 3000.0));
    assert!((at(1.0, 50.0) / at(0.0, 50.0) - 1.0).abs() < 0.15);
}

#[test]
fn oversampling_passes_the_band_and_cuts_what_would_fold() {
    let through = |hz: f64| {
        let mut over = Oversampler::default();
        gain(hz, 1.0, 48_000.0, |v| over.advance(v, |x| x))
    };
    assert!((through(1000.0) - 1.0).abs() < 0.01);
    assert!(through(10_000.0) > 0.9);
    // A 30 kHz tone made inside the fast part must not come back as 18 kHz.
    let mut over = Oversampler::default();
    let mut n = 0.0;
    let mut leaked = 0.0_f64;
    for i in 0..4800 {
        let out = over.advance(0.0, |_| {
            n += 1.0;
            (TAU * 30_000.0 * n / 192_000.0).sin()
        });
        // Not the click of the tone starting.
        if i >= 100 {
            leaked = leaked.max(out.abs());
        }
    }
    assert!(leaked < 0.01, "{leaked}");
}

#[test]
fn the_pedal_stays_finite_at_the_extremes() {
    for setting in [0.0, 1.0] {
        let mut pedal = Overdrive::new(48_000.0);
        for control in 0..3 {
            pedal.set(control, setting);
        }
        for note in [40, 45, 50, 55, 59, 64] {
            pedal.note_on(note, 1.0);
        }
        for _ in 0..24_000 {
            let out = pedal.advance();
            assert!(out.is_finite() && out.abs() < 5.0, "{out}");
        }
    }
}
