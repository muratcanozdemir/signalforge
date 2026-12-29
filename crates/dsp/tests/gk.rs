use std::f64::consts::TAU;

use dsp::gk::{Gk, Knobs, Levels, START};

const RATE: f64 = 96_000.0;

/// A tone control's setting of the knobs, the pitch it works at and one it should hardly touch.
type Band = (fn(Knobs, f64) -> Knobs, f64, f64);

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

/// The strength of each stage's signal, as a meter would read it: root mean square.
fn read(knobs: Knobs, hz: f64, volts: f64) -> Levels {
    let mut amp = Gk::new(RATE);
    amp.set(knobs);
    let mut sum = [0.0; 8];
    let n = 48_000;
    for i in 0..2 * n {
        let l = amp.preamp(volts * 2.0_f64.sqrt() * sine(i, hz));
        if i >= n {
            let stages = [
                l.input, l.voicing, l.hi_mid, l.lo_mid, l.ends, l.gate, l.out, l.source,
            ];
            for (s, v) in sum.iter_mut().zip(stages) {
                *s += v * v;
            }
        }
    }
    let [input, voicing, hi_mid, lo_mid, ends, gate, out, source] =
        sum.map(|s| (s / n as f64).sqrt());
    Levels {
        input,
        voicing,
        hi_mid,
        lo_mid,
        ends,
        gate,
        source,
        drain: 0.0,
        out,
    }
}

fn close(measured: f64, expected: f64, within: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < within,
        "{what}: {measured:.4}, expected about {expected}"
    );
}

/// The factory manual's test: 2 mV at 200 Hz in, every knob at ten and every switch out.
#[test]
fn it_reads_what_the_service_manual_says() {
    let full = Knobs {
        volume: 1.0,
        treble: 1.0,
        hi_mid: 1.0,
        lo_mid: 1.0,
        bass: 1.0,
        boost: 1.0,
        ..START
    };
    let l = read(full, 200.0, 0.002);
    close(l.input, 0.019, 0.2, "input stage");
    close(l.voicing, 0.107, 0.2, "after the second stage");
    close(l.hi_mid, 0.115, 0.2, "after the hi-mid");
    close(l.lo_mid, 0.115, 0.2, "after the lo-mid");
    close(l.ends, 0.150, 0.2, "after bass and treble");
    close(l.gate, 0.093, 0.2, "into the boost stage");
    close(l.out, 1.1, 0.2, "out of the preamp");
    close(l.source, 0.6, 0.1, "the transistor's source at rest");
}

#[test]
fn each_band_moves_its_own_part() {
    let out = |knobs, hz| read(knobs, hz, 0.0005).out;
    let range = |low: Knobs, high: Knobs, hz| out(high, hz) / out(low, hz);
    let flat = START;
    let bands: [Band; 4] = [
        (|k, at| Knobs { bass: at, ..k }, 60.0, 5_000.0),
        (|k, at| Knobs { lo_mid: at, ..k }, 250.0, 7_000.0),
        (|k, at| Knobs { hi_mid: at, ..k }, 1_000.0, 50.0),
        (|k, at| Knobs { treble: at, ..k }, 7_000.0, 60.0),
    ];
    for (band, own, far) in bands {
        let (low, high) = (band(flat, 0.0), band(flat, 1.0));
        let here = range(low, high, own);
        assert!(here > 2.5, "{own} Hz: only {here:.1}");
        assert!(range(low, high, far) < 0.7 * here, "{own} Hz reaches {far}");
    }
}

#[test]
fn the_switches_do_what_their_names_say() {
    let out = |knobs, hz| read(knobs, hz, 0.0005).out;
    let cut = Knobs {
        lo_cut: true,
        ..START
    };
    assert!(out(cut, 40.0) < 0.6 * out(START, 40.0));
    let bright = Knobs {
        hi_boost: true,
        ..START
    };
    assert!(out(bright, 6_000.0) > 1.5 * out(START, 6_000.0));
    // The contour hollows out the middle compared with the ends.
    let hollow = Knobs {
        contour: true,
        ..START
    };
    let dip = |k| out(k, 500.0) / (out(k, 60.0) * out(k, 5_000.0)).sqrt();
    assert!(
        dip(hollow) < 0.6 * dip(START),
        "{} {}",
        dip(hollow),
        dip(START)
    );
}

#[test]
fn the_boost_clips_one_side_first_and_grows_even_harmonics() {
    let harmonics = |boost: f64| {
        let mut amp = Gk::new(RATE);
        amp.set(Knobs { boost, ..START });
        let out: Vec<f64> = (0..96_000)
            .map(|i| amp.preamp(0.02 * sine(i, 200.0)).out)
            .collect();
        let at = |hz: f64| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, x) in out[48_000..].iter().enumerate() {
                let w = TAU * hz * i as f64 / RATE;
                re += x * w.cos();
                im += x * w.sin();
            }
            re.hypot(im)
        };
        at(400.0) / at(200.0)
    };
    assert!(harmonics(1.0) > 4.0 * harmonics(0.1), "{}", harmonics(1.0));
}

#[test]
fn flat_out_it_stays_within_full_scale() {
    let mut amp = Gk::new(RATE);
    amp.set(Knobs {
        volume: 1.0,
        treble: 1.0,
        hi_mid: 1.0,
        lo_mid: 1.0,
        bass: 1.0,
        boost: 1.0,
        hi_boost: true,
        contour: true,
        ..START
    });
    for i in 0..96_000 {
        let out = amp.advance(2.0 * sine(i, 55.0));
        assert!(out.abs() <= 1.0, "{out}");
    }
    let after: Vec<f64> = (0..192_000).map(|_| amp.advance(0.0)).collect();
    assert!(after[190_000..].iter().all(|x| x.abs() < 0.01));
}
