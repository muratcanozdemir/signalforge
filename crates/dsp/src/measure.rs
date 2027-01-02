//! Finding out what a speaker does to sound: play it a rising tone, record what comes out, and
//! divide one by the other. The method is Angelo Farina's.

use std::f64::consts::{PI, TAU};

use crate::cabinet::{Cabinet, FOUR_TWELVES};
use crate::fft::fft;

/// How long the tone rises, in seconds.
const SWEEP_SECONDS: f64 = 5.0;
/// Where it starts, Hz.
const FROM: f64 = 20.0;
/// The longest recording used, in seconds.
pub const LONGEST_RECORDING: f64 = 20.0;

/// Where the tone ends, Hz.
fn to(sample_rate: f64) -> f64 {
    20_000.0_f64.min(0.45 * sample_rate)
}

// ANCHOR: sweep
/// A sine whose pitch climbs by the same number of octaves every second.
pub fn sweep(sample_rate: f64) -> Vec<f32> {
    let n = (SWEEP_SECONDS * sample_rate) as usize;
    let ratio = (to(sample_rate) / FROM).ln();
    let (rise, fall) = (0.05 * sample_rate, 0.005 * sample_rate);
    (0..n)
        .map(|i| {
            let t = i as f64 / sample_rate;
            // The phase whose rate of change is FROM · e^(t · ratio / length).
            let turns = FROM * SWEEP_SECONDS / ratio * ((t * ratio / SWEEP_SECONDS).exp() - 1.0);
            // In and out gently, so that neither end clicks.
            let fade = (i as f64 / rise).min((n - i) as f64 / fall).min(1.0);
            (0.5 * fade * (TAU * turns).sin()) as f32
        })
        .collect()
}
// ANCHOR_END: sweep

/// A recording of the sweep through a built-in speaker, for those with none to hand.
pub fn pretend(sample_rate: f64) -> Vec<f32> {
    let mut speaker = Cabinet::new(FOUR_TWELVES, sample_rate);
    let silence = |seconds: f64| std::iter::repeat_n(0.0, (seconds * sample_rate) as usize);
    silence(0.1)
        .chain(sweep(sample_rate))
        .chain(silence(1.0))
        .map(|x| speaker.advance(f64::from(x)) as f32)
        .collect()
}

pub struct Measured {
    /// The speaker's response to a single click, from just before it arrives.
    pub response: Vec<f32>,
    /// How far the click stands above what is left half a second later, in decibels. Noise and
    /// a recording of something else both bring it down.
    pub clean: f64,
}

/// The Fourier transform of the samples, with silence after them up to `size`.
fn spectrum(samples: &[f32], size: usize) -> (Vec<f64>, Vec<f64>) {
    let mut re = vec![0.0; size];
    for (slot, &x) in re.iter_mut().zip(samples) {
        *slot = if x.is_finite() { f64::from(x) } else { 0.0 };
    }
    let mut im = vec![0.0; size];
    fft(&mut re, &mut im);
    (re, im)
}

/// The first `length` samples of the response that turns the sweep into `recording`. `None` if
/// there is nothing there to find.
pub fn impulse_response(recording: &[f32], sample_rate: f64, length: usize) -> Option<Measured> {
    let longest = (LONGEST_RECORDING * sample_rate) as usize;
    let recording = &recording[..recording.len().min(longest)];
    let played = sweep(sample_rate);
    let size = (recording.len() + played.len()).next_power_of_two();
    let (xr, xi) = spectrum(&played, size);
    let (mut re, mut im) = spectrum(recording, size);
    // ANCHOR: divide
    // What came out, divided by what went in, pitch by pitch. Outside the pitches that were
    // played there is nothing to divide, and the edges are eased so that they do not ring.
    let floor = 1e-9 * (0..size).fold(0.0_f64, |m, k| m.max(xr[k] * xr[k] + xi[k] * xi[k]));
    let (low, high) = (FROM, to(sample_rate));
    for k in 0..size {
        let hz = k.min(size - k) as f64 * sample_rate / size as f64;
        let edge = ((hz - low) / low).min((high - hz) / (0.1 * high));
        let kept = 0.5 - 0.5 * (PI * edge.clamp(0.0, 1.0)).cos();
        let power = xr[k] * xr[k] + xi[k] * xi[k] + floor;
        let (yr, yi) = (re[k], im[k]);
        re[k] = kept * (yr * xr[k] + yi * xi[k]) / power;
        // The other way round, which turns the transform into its inverse.
        im[k] = -kept * (yi * xr[k] - yr * xi[k]) / power;
    }
    fft(&mut re, &mut im);
    // ANCHOR_END: divide
    let h = |i: usize| re[i % size] / size as f64;
    let top = (0..size).max_by(|&a, &b| h(a).abs().total_cmp(&h(b).abs()))?;
    let peak = h(top).abs();
    if peak <= 1e-6 {
        return None;
    }
    // Where it begins: the first sample in the few thousandths before the peak that is a tenth
    // of it. What lies further back is the speaker's distortion, which this method puts there.
    let back = (0.005 * sample_rate) as usize;
    let onset = (size + top - back..=size + top).find(|&i| h(i).abs() > 0.1 * peak)?;
    let start = onset - 4;
    let response = (0..length)
        .map(|i| {
            let fade = ((length - i) as f64 / (length as f64 / 8.0)).min(1.0);
            (h(start + i) * fade) as f32
        })
        .collect();
    let (from, until) = ((0.3 * sample_rate) as usize, (0.8 * sample_rate) as usize);
    let rest: f64 = (from..until).map(|i| h(onset + i) * h(onset + i)).sum();
    let rest = (rest / (until - from) as f64).sqrt();
    Some(Measured {
        response,
        clean: 20.0 * (peak / rest.max(1e-12)).log10(),
    })
}
