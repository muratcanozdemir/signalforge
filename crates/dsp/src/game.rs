//! Matching a sound: a few target sounds, each a hidden set of the chain's controls playing a
//! short phrase, and a measure of how close another setting comes.

use crate::chain::*;
use crate::fft::fft;
use crate::instrument::Instrument;
use crate::output::limit;

/// A note of a phrase: when it starts and how long it is held, in seconds, and which.
type Note = (f64, f64, u8);

pub struct Target {
    pub phrase: &'static [Note],
    /// Seconds in all, with the tail after the last note.
    pub seconds: f64,
    /// The controls that differ from where the chain starts.
    pub settings: &'static [(usize, f64)],
}

/// A chord, then single notes.
const STRUM: &[Note] = &[
    (0.0, 0.9, 40),
    (0.03, 0.9, 47),
    (0.06, 0.9, 52),
    (1.0, 0.3, 55),
    (1.35, 0.3, 59),
    (1.7, 0.6, 64),
];
/// A slow line with room between the notes, so that tails can be heard.
const LINE: &[Note] = &[
    (0.0, 0.25, 52),
    (0.45, 0.25, 55),
    (0.9, 0.25, 57),
    (1.35, 0.9, 59),
];
/// Held chords for keyboards.
const CHORDS: &[Note] = &[
    (0.0, 1.2, 48),
    (0.0, 1.2, 55),
    (0.0, 1.2, 64),
    (1.3, 1.2, 50),
    (1.3, 1.2, 57),
    (1.3, 1.2, 65),
];

// ANCHOR: targets
/// In order of difficulty. Their names are on the page, in the same order.
pub const TARGETS: [Target; 6] = [
    Target {
        phrase: STRUM,
        seconds: 3.0,
        settings: &[(AMP, 5.0), (VOLUME, 0.3)],
    },
    Target {
        phrase: STRUM,
        seconds: 3.0,
        settings: &[(AMP, 1.0), (VOLUME, 0.8), (TREBLE, 0.4)],
    },
    Target {
        phrase: LINE,
        seconds: 4.0,
        settings: &[
            (AMP, 2.0),
            (VOLUME, 0.3),
            (TREMOLO, 0.6),
            (REVERB, 0.6),
            (REVERB_SECONDS, 2.5),
        ],
    },
    Target {
        phrase: LINE,
        seconds: 4.0,
        settings: &[
            (PEDAL, 1.0),
            (DRIVE, 0.7),
            (AMP, 4.0),
            (VOLUME, 0.6),
            (ECHO, 0.45),
            (ECHO_SECONDS, 0.3),
        ],
    },
    Target {
        phrase: CHORDS,
        seconds: 3.5,
        settings: &[
            (SOURCE, ORGAN as f64),
            (AMP, 1.0),
            (VOLUME, 0.5),
            (ROTARY, 2.0),
        ],
    },
    Target {
        phrase: CHORDS,
        seconds: 4.5,
        settings: &[
            (SOURCE, PAD as f64),
            (AMP, 0.0),
            (CHORUS, 2.0),
            (ECHO, 0.4),
            (ECHO_SECONDS, 0.45),
            (REVERB, 0.5),
            (REVERB_SECONDS, 3.0),
        ],
    },
];
// ANCHOR_END: targets

/// A value for each of the chain's controls.
pub type Settings = [f64; CONTROLS];

/// Where the chain starts.
pub fn start() -> Settings {
    RANGES.map(|(_, _, start)| start)
}

/// Plays `target`'s phrase through a fresh chain with `settings`, giving left and right.
pub fn render(target: &Target, settings: &Settings, sample_rate: f64) -> [Vec<f32>; 2] {
    let mut chain = Chain::new(sample_rate);
    for (control, &value) in settings.iter().enumerate() {
        chain.set(control, value);
    }
    let length = (target.seconds * sample_rate) as usize;
    let at = |seconds: f64| (seconds * sample_rate) as usize;
    let mut out = [Vec::with_capacity(length), Vec::with_capacity(length)];
    for i in 0..length {
        for &(from, held, note) in target.phrase {
            if i == at(from) {
                chain.note_on(note, 0.8);
            }
            if i == at(from + held) {
                chain.note_off(note);
            }
        }
        let (left, right) = chain.advance_stereo();
        out[0].push(limit(left) as f32);
        out[1].push(limit(right) as f32);
    }
    out
}

/// What the target's own sound is.
pub fn settings(target: &Target) -> Settings {
    let mut all = start();
    for &(control, value) in target.settings {
        all[control] = value;
    }
    all
}

const FRAME: usize = 2048;
const BANDS: usize = 24;
/// Levels this far under a sound's loudest count as silence.
const FLOOR_DB: f64 = 50.0;

/// The level in each of `BANDS` bands, equal in musical width from 60 Hz to 10 kHz, for each
/// frame. In decibels under the loudest, so that how loud the whole is does not count.
fn picture(sound: &[[f32; 2]], sample_rate: f64) -> Vec<[f64; BANDS]> {
    let edge = |band: usize| 60.0 * (10_000.0 / 60.0_f64).powf(band as f64 / BANDS as f64);
    let mut frames = Vec::new();
    let mut loudest = f64::MIN_POSITIVE;
    for start in (0..sound.len().saturating_sub(FRAME)).step_by(FRAME / 2) {
        let mut re: Vec<f64> = (0..FRAME)
            .map(|i| {
                let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / FRAME as f64).cos();
                let [left, right] = sound[start + i];
                window * 0.5 * f64::from(left + right)
            })
            .collect();
        let mut im = vec![0.0; FRAME];
        fft(&mut re, &mut im);
        let mut bands = [0.0; BANDS];
        for (band, power) in bands.iter_mut().enumerate() {
            let bin = |hz: f64| (hz * FRAME as f64 / sample_rate).round() as usize;
            let (from, to) = (
                bin(edge(band)),
                bin(edge(band + 1)).max(bin(edge(band)) + 1),
            );
            *power = (from..to).map(|k| re[k] * re[k] + im[k] * im[k]).sum();
            loudest = loudest.max(*power);
        }
        frames.push(bands);
    }
    for power in frames.iter_mut().flatten() {
        *power = (10.0 * (*power / loudest).log10()).max(-FLOOR_DB);
    }
    frames
}

/// What is most unlike the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    Close,
    TooBright,
    TooDark,
    TooMuchBass,
    TooLittleBass,
    TailTooLong,
    TailTooShort,
    TooMuchMovement,
    TooLittleMovement,
    Texture,
}

#[derive(Clone, Copy, Debug)]
pub struct Verdict {
    /// 0 to 100.
    pub score: f64,
    pub hint: Hint,
}

/// The mean of a picture's levels in the bands `from..to`.
fn level(picture: &[[f64; BANDS]], from: usize, to: usize) -> f64 {
    let sum: f64 = picture
        .iter()
        .map(|f| f[from..to].iter().sum::<f64>())
        .sum();
    sum / (picture.len() * (to - from)) as f64
}

/// How much the level changes from one frame to the next, on average.
fn movement(picture: &[[f64; BANDS]]) -> f64 {
    let sum: f64 = picture
        .windows(2)
        .map(|w| (0..BANDS).map(|b| (w[1][b] - w[0][b]).abs()).sum::<f64>())
        .sum();
    sum / (picture.len().saturating_sub(1).max(1) * BANDS) as f64
}

// ANCHOR: judge
/// Compares two sounds of the same phrase.
pub fn judge(target: &[Vec<f32>; 2], mine: &[Vec<f32>; 2], sample_rate: f64) -> Verdict {
    let pairs = |s: &[Vec<f32>; 2]| -> Vec<[f32; 2]> {
        s[0].iter().zip(&s[1]).map(|(&l, &r)| [l, r]).collect()
    };
    let (a, b) = (
        picture(&pairs(target), sample_rate),
        picture(&pairs(mine), sample_rate),
    );
    // The score: how many decibels apart the two pictures are, over every band and frame where
    // either one can be heard.
    let (mut sum, mut count) = (0.0, 0);
    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
        if x.max(*y) > -FLOOR_DB {
            sum += (x - y).abs();
            count += 1;
        }
    }
    let apart = sum / f64::from(count.max(1));
    // Exponential, so that the last few decibels are worth the most.
    let score = 100.0 * (-apart / 5.0).exp();

    // The hint: of a few things with names, the one that differs most for its usual size.
    let tail = |p: &[[f64; BANDS]]| level(&p[p.len() * 4 / 5..], 0, BANDS);
    let tone = |p: &[[f64; BANDS]]| level(p, 14, BANDS) - level(p, 0, 14);
    let low = |p: &[[f64; BANDS]]| level(p, 0, 7) - level(p, 7, BANDS);
    let differences = [
        ((tone(&b) - tone(&a)) / 4.0, Hint::TooBright, Hint::TooDark),
        (
            (low(&b) - low(&a)) / 5.0,
            Hint::TooMuchBass,
            Hint::TooLittleBass,
        ),
        (
            (tail(&b) - tail(&a)) / 5.0,
            Hint::TailTooLong,
            Hint::TailTooShort,
        ),
        (
            (movement(&b) - movement(&a)) / 0.6,
            Hint::TooMuchMovement,
            Hint::TooLittleMovement,
        ),
    ];
    let (size, over, under) = differences
        .into_iter()
        .max_by(|x, y| x.0.abs().total_cmp(&y.0.abs()))
        .unwrap_or((0.0, Hint::Close, Hint::Close));
    let hint = if score > 88.0 {
        Hint::Close
    } else if size.abs() < 0.35 {
        Hint::Texture
    } else if size > 0.0 {
        over
    } else {
        under
    };
    Verdict { score, hint }
}
// ANCHOR_END: judge
