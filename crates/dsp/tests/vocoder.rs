use dsp::instrument::Instrument;
use dsp::vocoder::{self, Vocoder, centre};

const RATE: f64 = 48_000.0;

/// The amplitude at `hz` over half a second.
fn at(samples: &[f64], hz: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, x) in samples.iter().enumerate() {
        let w = std::f64::consts::TAU * hz * i as f64 / RATE;
        re += x * w.cos();
        im += x * w.sin();
    }
    2.0 * re.hypot(im) / samples.len() as f64
}

fn run(v: &mut Vocoder, n: usize) -> Vec<f64> {
    (0..n).map(|_| v.advance()).collect()
}

/// A vocoder hearing a steady tone, and playing a low saw with many harmonics.
fn hearing(hz: f64) -> Vocoder {
    let mut v = Vocoder::new(RATE);
    v.set(vocoder::SPEAKER, 1.0);
    v.set(vocoder::HISS, 0.0);
    for (i, x) in v.recording(48_000).iter_mut().enumerate() {
        *x = (std::f64::consts::TAU * hz * i as f64 / RATE).sin() as f32;
    }
    v.note_on(33, 1.0); // 55 Hz
    v
}

#[test]
fn bands_run_from_low_to_high_by_equal_ratios() {
    assert!((centre(0, 16) - 150.0).abs() < 1e-9);
    assert!((centre(15, 16) - 7000.0).abs() < 1e-6);
    assert!((centre(2, 16) / centre(1, 16) - centre(9, 16) / centre(8, 16)).abs() < 1e-9);
}

#[test]
fn the_carrier_is_loud_where_the_speech_is() {
    for hz in [330.0, 2200.0] {
        let mut v = hearing(hz);
        run(&mut v, 24_000);
        let out = run(&mut v, 24_000);
        // Harmonics of the carrier near the tone, against ones two octaves away.
        let near = at(&out, (hz / 55.0_f64).round() * 55.0);
        let other = if hz < 1000.0 { 4.0 * hz } else { hz / 4.0 };
        let far = at(&out, (other / 55.0).round() * 55.0);
        assert!(near > 10.0 * far, "{hz}: {near} {far}");
    }
}

#[test]
fn silent_without_a_key_and_talks_with_one() {
    let loud = |v: &mut Vocoder| run(v, 96_000).iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let mut v = Vocoder::new(RATE);
    assert!(loud(&mut v) == 0.0);
    v.note_on(45, 0.8);
    v.note_on(52, 0.8);
    let talking = loud(&mut v);
    assert!(talking > 0.05 && talking < 1.0, "{talking}");
    v.note_off(45);
    v.note_off(52);
    loud(&mut v);
    assert!(loud(&mut v) < 1e-3);
    v.set(vocoder::PHRASE, 1.0);
    assert!(loud(&mut v) > 0.05);
    v.set(vocoder::PHRASE, 0.0);
    loud(&mut v);
    assert!(loud(&mut v) < 1e-3);
}
