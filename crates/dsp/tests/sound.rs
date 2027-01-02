use dsp::bessel;
use dsp::envelope::Envelope;
use dsp::fft::fft;
use dsp::fm::{Pair, index_limit};
use dsp::instrument::{Instrument, frequency};
use dsp::output::limit;
use dsp::piano::{Piano, VOICES};

const RATE: f64 = 48_000.0;

/// The amplitude in each bin of a signal that repeats exactly within its length.
fn spectrum(signal: &[f64]) -> Vec<f64> {
    let mut re = signal.to_vec();
    let mut im = vec![0.0; re.len()];
    fft(&mut re, &mut im);
    let scale = 2.0 / signal.len() as f64;
    (0..signal.len() / 2)
        .map(|k| re[k].hypot(im[k]) * scale)
        .collect()
}

fn play(piano: &mut Piano, seconds: f64) -> Vec<f64> {
    (0..(seconds * RATE) as usize)
        .map(|_| piano.advance())
        .collect()
}

fn peak(signal: &[f64]) -> f64 {
    signal.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// The amplitude-weighted mean frequency, a measure of how bright a sound is.
fn centroid(signal: &[f64]) -> f64 {
    // A Hann window stops the cut ends of the signal from smearing energy upwards.
    let windowed: Vec<f64> = (0..8192)
        .map(|i| signal[i] * (std::f64::consts::PI * i as f64 / 8192.0).sin().powi(2))
        .collect();
    let s = spectrum(&windowed);
    let total: f64 = s.iter().sum();
    s.iter().enumerate().map(|(k, a)| k as f64 * a).sum::<f64>() / total * RATE / 8192.0
}

#[test]
fn bessel_matches_published_values() {
    assert!((bessel::j(0, 1.0) - 0.765_197_686_6).abs() < 1e-9);
    assert!((bessel::j(1, 1.0) - 0.440_050_585_7).abs() < 1e-9);
    assert!((bessel::j(2, 5.0) - 0.046_565_116_3).abs() < 1e-9);
    assert!(bessel::j(0, 2.404_825_557_7).abs() < 1e-9);
}

#[test]
fn fm_sidebands_have_bessel_amplitudes() {
    const N: usize = 4096;
    let (carrier, modulator, index) = (400, 50, 2.0);
    let mut pair = Pair::default();
    let signal: Vec<f64> = (0..N)
        .map(|_| {
            pair.advance(
                carrier as f64 / N as f64,
                modulator as f64 / N as f64,
                index,
            )
        })
        .collect();
    let s = spectrum(&signal);
    for n in -7_i32..=7 {
        let bin = (carrier + n * modulator) as usize;
        // Sidebands below 0 Hz fold back with their sign flipped, on top of another one.
        let folded = -2 * carrier / modulator - n;
        let expected = (bessel::j(n, index) - bessel::j(folded, index)).abs();
        assert!(
            (s[bin] - expected).abs() < 1e-9,
            "sideband {n}: {} not {expected}",
            s[bin]
        );
    }
}

#[test]
fn index_is_held_below_half_the_sample_rate() {
    assert_eq!(index_limit(1000.0, 1000.0, RATE), 22.0);
    assert_eq!(index_limit(2000.0, 28_000.0, RATE), 0.0);
}

#[test]
fn envelope_falls_by_sixty_decibels_in_its_decay_time() {
    let mut envelope = Envelope::default();
    envelope.strike(1.0, RATE);
    while envelope.advance() < 1.0 {}
    for _ in 0..RATE as usize {
        envelope.advance();
    }
    assert!((envelope.level() - 0.001).abs() < 1e-6);
}

#[test]
fn a4_is_440_hz() {
    assert_eq!(frequency(69), 440.0);
    assert_eq!(frequency(81), 880.0);
}

#[test]
fn a_note_rings_decays_and_stops_on_release() {
    let mut piano = Piano::new(RATE);
    assert_eq!(peak(&play(&mut piano, 0.1)), 0.0);
    piano.note_on(60, 0.8);
    let early = peak(&play(&mut piano, 0.2));
    play(&mut piano, 2.0);
    let late = peak(&play(&mut piano, 0.2));
    assert!(
        early > 0.1 && late < early / 2.0 && late > 0.0,
        "{early} {late}"
    );
    piano.note_off(60);
    play(&mut piano, 0.5);
    assert_eq!(piano.active_voices(), 0);
    assert_eq!(peak(&play(&mut piano, 0.1)), 0.0);
}

#[test]
fn playing_harder_is_brighter_and_louder() {
    let render = |velocity| {
        let mut piano = Piano::new(RATE);
        piano.note_on(57, velocity);
        play(&mut piano, 0.2)
    };
    let (soft, hard) = (render(0.3), render(1.0));
    assert!(peak(&hard) > 2.0 * peak(&soft));
    assert!(centroid(&hard) > 1.5 * centroid(&soft));
}

#[test]
fn more_notes_than_voices_reuse_them() {
    let mut piano = Piano::new(RATE);
    piano.set(5, 1.0);
    piano.set(0, 2.0);
    for note in 0..=127 {
        piano.note_on(note, 1.0);
        assert!(play(&mut piano, 0.005).iter().all(|x| x.is_finite()));
    }
    assert_eq!(piano.active_voices(), VOICES);
}

#[test]
fn bad_values_are_ignored_or_silenced() {
    let mut piano = Piano::new(RATE);
    piano.set(5, f64::NAN);
    piano.note_on(60, f64::NAN);
    piano.note_on(60, 0.5);
    assert!(play(&mut piano, 0.1).iter().all(|x| x.is_finite()));
    assert_eq!(limit(f64::INFINITY), 0.0);
    assert_eq!(limit(f64::NAN), 0.0);
    assert!(limit(100.0) <= 1.0 && limit(-100.0) >= -1.0);
    assert_eq!(limit(0.5), 0.5);
}

#[test]
fn the_piano_gives_each_note_of_a_chord_its_own_voice() {
    let mut piano = Piano::new(RATE);
    for note in [60, 64, 67] {
        piano.note_on(note, 0.7);
    }
    piano.advance();
    assert_eq!(piano.active_voices(), 3);
}
