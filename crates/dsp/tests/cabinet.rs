use std::f64::consts::TAU;

use dsp::cabinet::{
    Cabinet, FOUR_TENS, FOUR_TWELVES, Impulse, ONE_TWELVE, TAPS, TWO_TWELVES, Voice,
};
use dsp::instrument::Instrument;
use dsp::rig::{Rig, TONE_SOURCE};

const RATE: f64 = 48_000.0;
const ALL: [Voice; 4] = [ONE_TWELVE, FOUR_TENS, FOUR_TWELVES, TWO_TWELVES];

/// The gain at `hz`, in decibels.
fn gain(voice: Voice, hz: f64, rate: f64) -> f64 {
    let mut cabinet = Cabinet::new(voice, rate);
    let n = (rate / 2.0) as usize;
    let (mut re, mut im) = (0.0, 0.0);
    for i in 0..2 * n {
        let (s, c) = (TAU * hz * i as f64 / rate).sin_cos();
        let out = cabinet.advance(s);
        if i >= n {
            re += out * s;
            im += out * c;
        }
    }
    20.0 * (2.0 * f64::hypot(re, im) / n as f64).log10()
}

#[test]
fn a_guitar_speaker_passes_the_middle_and_little_else() {
    for (n, voice) in ALL.into_iter().enumerate() {
        for rate in [44_100.0, 96_000.0] {
            let middle = gain(voice, 1_000.0, rate);
            assert!((-10.0..6.0).contains(&middle), "{n}: {middle}");
            assert!(gain(voice, 30.0, rate) < middle - 10.0, "{n}");
            assert!(gain(voice, 10_000.0, rate) < middle - 12.0, "{n}");
        }
    }
}

#[test]
fn its_top_is_full_of_peaks_and_dips() {
    for (n, voice) in ALL.into_iter().enumerate() {
        let levels: Vec<f64> = (0..80)
            .map(|i| gain(voice, 1_200.0 + 40.0 * f64::from(i), RATE))
            .collect();
        // Turns in the curve of more than 3 dB.
        let (mut turns, mut rising, mut from) = (0, true, levels[0]);
        for &level in &levels {
            if (rising && level > from) || (!rising && level < from) {
                from = level;
            } else if (level - from).abs() > 3.0 {
                (turns, rising, from) = (turns + 1, !rising, level);
            }
        }
        assert!(turns >= 4, "{n}: {turns}");
    }
}

/// Puts `samples` through `impulse` and gives the output.
fn through(impulse: &mut Impulse, samples: &[f64]) -> Vec<f64> {
    samples
        .iter()
        .map(|&x| impulse.advance(x).expect("loaded"))
        .collect()
}

#[test]
fn a_loaded_response_comes_out_of_a_click_whatever_its_level() {
    let shape = [0.5_f32, 0.25, -0.125, 0.0, 0.0625];
    for level in [1.0_f32, 0.01] {
        let mut impulse = Impulse::new(RATE);
        for (to, x) in impulse.room(shape.len()).iter_mut().zip(shape) {
            *to = level * x;
        }
        let mut click = [0.0; 12];
        click[0] = 1.0;
        let out = through(&mut impulse, &click);
        let scale = out[0] / 0.5;
        for (i, x) in out.iter().enumerate() {
            let expected = scale * f64::from(shape.get(i).copied().unwrap_or(0.0));
            assert!((x - expected).abs() < 1e-6, "{i}: {x} {expected}");
        }
        // Its energy is that of a filter passing 5 kHz at its own level.
        let energy: f64 = out.iter().map(|x| x * x).sum();
        assert!((energy - 10_000.0 / RATE).abs() < 1e-6, "{energy}");
    }
}

#[test]
fn no_response_or_a_silent_one_leaves_the_cabinet_in() {
    let mut impulse = Impulse::new(RATE);
    assert_eq!(impulse.advance(1.0), None);
    impulse.room(100);
    assert_eq!(impulse.advance(1.0), None);
    impulse.room(1)[0] = f32::NAN;
    assert_eq!(impulse.advance(1.0), None);
    impulse.room(1)[0] = 1.0;
    assert!(impulse.advance(1.0).is_some());
    impulse.room(0);
    assert_eq!(impulse.advance(1.0), None);
    assert_eq!(impulse.room(1 << 30).len(), TAPS);
}

#[test]
fn a_rig_plays_through_the_response_it_is_given() {
    let play = |rig: &mut Rig| -> Vec<f64> { (0..4_800).map(|_| rig.advance()).collect() };
    let rig = || {
        let mut rig = Rig::deluxe(RATE);
        rig.set(2, TONE_SOURCE as f64);
        rig
    };
    let built_in = play(&mut rig());
    let mut measured = rig();
    measured.impulse(64)[63] = 1.0;
    assert_ne!(play(&mut measured), built_in);
    let mut back = rig();
    back.impulse(64)[63] = 1.0;
    back.impulse(0);
    assert_eq!(play(&mut back), built_in);
}
