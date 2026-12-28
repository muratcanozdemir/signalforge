use dsp::fft::fft;
use dsp::instrument::Instrument;
use dsp::leslie::Leslie;
use dsp::organ::{Organ, loudness, wheel};

const RATE: f64 = 48_000.0;
const N: usize = 1 << 15;

/// The amplitude near `hz` in a held note, through a Hann window.
fn at(organ: &mut Organ, hz: &[f64]) -> Vec<f64> {
    let mut re: Vec<f64> = (0..N)
        .map(|i| organ.advance() * (std::f64::consts::PI * i as f64 / N as f64).sin().powi(2))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    hz.iter()
        .map(|f| {
            let k = (f / RATE * N as f64).round() as usize;
            (k - 2..=k + 2)
                .map(|i| re[i].hypot(im[i]))
                .fold(0.0, f64::max)
        })
        .collect()
}

#[test]
fn drawbar_steps_are_three_decibels() {
    assert_eq!(loudness(0.0), 0.0);
    assert_eq!(loudness(8.0), 1.0);
    assert!((20.0 * (loudness(5.0) / loudness(4.0)).log10() - 3.0).abs() < 1e-9);
}

#[test]
fn pitches_off_the_ends_fold_back() {
    assert_eq!(wheel(60, 2), 36);
    assert_eq!(wheel(24, 0), 0, "16 foot under the lowest wheel");
    assert_eq!(wheel(96, 8), wheel(96, 5), "1 foot above the highest wheel");
}

#[test]
fn each_drawbar_adds_its_own_sine() {
    let mut organ = Organ::new(RATE);
    organ.set(9, 0.0); // speaker still
    for bar in [0, 1] {
        organ.set(bar, 0.0);
    }
    organ.note_on(69, 1.0);
    let a = at(&mut organ, &[440.0, 220.0, 880.0]);
    assert!(
        a[1] < 0.01 * a[0] && a[2] < 0.01 * a[0],
        "8 foot alone: {a:?}"
    );
    organ.set(3, 8.0);
    let b = at(&mut organ, &[440.0, 880.0]);
    assert!(b[1] > 0.3 * b[0], "4 foot added: {b:?}");
}

#[test]
fn keys_release_to_silence() {
    let mut organ = Organ::new(RATE);
    organ.note_on(60, 1.0);
    organ.note_on(64, 1.0);
    let loud = (0..4800).fold(0.0_f64, |m, _| m.max(organ.advance().abs()));
    organ.note_off(60);
    organ.note_off(64);
    for _ in 0..4800 {
        organ.advance();
    }
    let quiet = (0..4800).fold(0.0_f64, |m, _| m.max(organ.advance().abs()));
    assert!(loud > 0.05 && quiet < 1e-3, "{loud} {quiet}");
}

#[test]
fn rotating_speaker_speeds_up_slowly_and_bends_pitch() {
    let mut leslie = Leslie::new(RATE);
    let tone = |n: usize| (std::f64::consts::TAU * 3000.0 * n as f64 / RATE).sin();
    for n in 0..4800 {
        leslie.advance(tone(n), 2);
    }
    assert!(leslie.horn_speed() < 3.0, "still speeding up after 0.1 s");
    for n in 4800..144_000 {
        leslie.advance(tone(n), 2);
    }
    assert!((leslie.horn_speed() - 6.7).abs() < 0.05);
    // Count cycles in short stretches: the pitch rises and falls about 3000 Hz.
    let out: Vec<f64> = (144_000..192_000)
        .map(|n| leslie.advance(tone(n), 2).0)
        .collect();
    let counts: Vec<usize> = out
        .chunks(1200)
        .map(|c| c.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count())
        .collect();
    let (low, high) = (counts.iter().min().unwrap(), counts.iter().max().unwrap());
    assert!(*low < 75 && *high > 75, "{low} {high}");
}
