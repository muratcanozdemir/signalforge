//! A drawbar organ in the manner of the Hammond: sines from spinning wheels, mixed by nine bars.

use crate::flush::flush;
use std::f64::consts::TAU;

use crate::instrument::{Controls, Instrument, frequency};
use crate::leslie::Leslie;

/// The first and last tonewheels, as MIDI note numbers: 91 of them.
const LOWEST: u8 = 24;
const HIGHEST: u8 = 114;
const WHEELS: usize = (HIGHEST - LOWEST) as usize + 1;

// ANCHOR: drawbars
/// Each drawbar's pitch, in semitones from the key: 16′, 5⅓′, 8′, 4′, 2⅔′, 2′, 1⅗′, 1⅓′, 1′.
pub const DRAWBARS: [i32; 9] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];

/// The wheel a drawbar takes for a key. Pitches off either end fold back by octaves.
pub fn wheel(note: u8, drawbar: usize) -> usize {
    let mut n = i32::from(note) + DRAWBARS[drawbar];
    while n < i32::from(LOWEST) {
        n += 12;
    }
    while n > i32::from(HIGHEST) {
        n -= 12;
    }
    (n - i32::from(LOWEST)) as usize
}

/// A drawbar runs from 0 (silent) to 8, in steps of 3 dB.
pub fn loudness(position: f64) -> f64 {
    let position = position.round();
    if position < 1.0 {
        0.0
    } else {
        10.0_f64.powf(3.0 * (position - 8.0) / 20.0)
    }
}
// ANCHOR_END: drawbars

/// Controls 0 to 8 are the drawbars.
pub(crate) const SPEED: usize = 9;
const PERCUSSION: usize = 10;
const VOLUME: usize = 11;

pub struct Organ {
    sample_rate: f64,
    controls: Controls<12>,
    keys: [bool; 128],
    /// Where each wheel is in its turn. They never stop, whether or not a key is down.
    phases: [f64; WHEELS],
    /// How much of each wheel is wanted, and how much is sounding.
    wanted: [f64; WHEELS],
    gains: [f64; WHEELS],
    percussion: f64,
    percussion_wheel: usize,
    leslie: Leslie,
}

impl Organ {
    pub fn new(sample_rate: f64) -> Self {
        let bar = |start| (0.0, 8.0, start);
        Organ {
            sample_rate,
            controls: Controls::new([
                bar(8.0),
                bar(8.0),
                bar(8.0),
                bar(0.0),
                bar(0.0),
                bar(0.0),
                bar(0.0),
                bar(0.0),
                bar(0.0),
                (0.0, 2.0, 1.0), // rotating speaker: stopped, slow, fast
                (0.0, 1.0, 0.0), // percussion
                (0.0, 1.0, 0.5), // volume
            ]),
            keys: [false; 128],
            phases: [0.0; WHEELS],
            wanted: [0.0; WHEELS],
            gains: [0.0; WHEELS],
            percussion: 0.0,
            percussion_wheel: 0,
            leslie: Leslie::new(sample_rate),
        }
    }

    // ANCHOR: mix
    /// Adds up how much of each wheel the held keys and the drawbars ask for.
    fn patch(&mut self) {
        self.wanted = [0.0; WHEELS];
        let bars: [f64; 9] = std::array::from_fn(|i| loudness(self.controls.get(i)));
        for note in (0..128u8).filter(|&n| self.keys[usize::from(n)]) {
            for (drawbar, &level) in bars.iter().enumerate() {
                self.wanted[wheel(note, drawbar)] += level;
            }
        }
    }
    // ANCHOR_END: mix
}

impl Instrument for Organ {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        // Percussion sounds only for a key struck while none other is held.
        if !self.keys.iter().any(|&down| down) {
            self.percussion = 1.0;
            self.percussion_wheel = wheel(note, 3);
        }
        self.keys[usize::from(note & 127)] = true;
        self.patch();
    }

    fn note_off(&mut self, note: u8) {
        self.keys[usize::from(note & 127)] = false;
        self.patch();
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        if control < DRAWBARS.len() {
            self.patch();
        }
    }

    fn advance(&mut self) -> f64 {
        let (left, right) = self.advance_stereo();
        0.5 * (left + right)
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        let rate = self.sample_rate;
        // Fast enough to leave the click of a key contact, slow enough not to crackle.
        let smooth = 1.0 - (-1.0 / (0.0008 * rate)).exp();
        let mut sum = 0.0;
        for (i, phase) in self.phases.iter_mut().enumerate() {
            let hz = frequency(LOWEST + i as u8);
            *phase = (*phase + hz / rate).fract();
            self.gains[i] = flush(self.gains[i] + (self.wanted[i] - self.gains[i]) * smooth);
            if self.gains[i] > 1e-5 {
                sum += self.gains[i] * (TAU * *phase).sin();
            }
        }
        if self.controls.get(PERCUSSION) >= 0.5 {
            sum += self.percussion * (TAU * self.phases[self.percussion_wheel]).sin();
        }
        self.percussion = flush(self.percussion * 0.001_f64.powf(1.0 / (0.6 * rate)));
        let speed = self.controls.get(SPEED).round() as u8;
        let out = 0.12 * self.controls.get(VOLUME) * sum;
        self.leslie.advance(out, speed)
    }
}
