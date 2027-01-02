//! A compressor, in the manner of the MXR Dyna Comp, and a tape echo, in the manner of the
//! Maestro Echoplex and Roland Space Echo.

use std::f64::consts::TAU;

use crate::cabinet::{Cabinet, ONE_TWELVE};
use crate::delay::Delay;
use crate::flush::flush;
use crate::guitar::Guitar;
use crate::instrument::{Controls, Instrument};

/// How fast the compressor's detector rises, and how slowly it falls, in seconds.
const ATTACK: f64 = 0.004;
const RELEASE: f64 = 1.0;
/// The level, in volts, at which the detector would shut the amplifier altogether.
const SHUT: f64 = 0.3;

pub struct Compressor {
    rise: f64,
    fall: f64,
    /// What the detector's capacitor holds.
    held: f64,
}

impl Compressor {
    pub fn new(sample_rate: f64) -> Self {
        let step = |seconds: f64| 1.0 - (-1.0 / (seconds * sample_rate)).exp();
        Compressor {
            rise: step(ATTACK),
            fall: step(RELEASE),
            held: 0.0,
        }
    }

    // ANCHOR: compressor
    /// `sensitivity` from 0 to 1: how much a quiet signal is raised.
    pub fn advance(&mut self, input: f64, sensitivity: f64) -> f64 {
        // An amplifier whose gain is set by a current, and a detector that takes that current
        // away as the output grows. The detector listens to what has already come out.
        let most = 3.0 * 13.0_f64.powf(sensitivity);
        let out = input * most * (1.0 - self.held / SHUT).max(0.0);
        // The capacitor fills in a few thousandths of a second and empties over a second.
        let level = out.abs().min(SHUT);
        let step = if level > self.held {
            self.rise
        } else {
            self.fall
        };
        self.held = flush(self.held + (level - self.held) * step);
        out
    }
    // ANCHOR_END: compressor
}

/// The longest the tape's heads can be apart, in seconds.
pub const LONGEST_TAPE: f64 = 0.8;

pub struct TapeEcho {
    sample_rate: f64,
    line: Delay,
    /// The time from record head to play head now, in samples.
    length: f64,
    /// Where the two unevennesses of the motor are in their turns.
    wow: f64,
    flutter: f64,
    /// The two ends the tape loses: a low-pass and a high-pass.
    dull: f64,
    rumble: f64,
}

impl TapeEcho {
    pub fn new(sample_rate: f64, seconds: f64) -> Self {
        TapeEcho {
            sample_rate,
            line: Delay::new((1.1 * LONGEST_TAPE * sample_rate) as usize),
            length: seconds * sample_rate,
            wow: 0.0,
            flutter: 0.0,
            dull: 0.0,
            rumble: 0.0,
        }
    }

    // ANCHOR: tape
    /// The echoes alone. `repeats` is what survives each trip, and above 1 they build up until
    /// the tape saturates. `worn` from 0 to 1 sets how unevenly the tape runs.
    pub fn advance(&mut self, input: f64, seconds: f64, repeats: f64, worn: f64) -> f64 {
        let rate = self.sample_rate;
        // The head is slid along, which takes a moment. While it moves, the tape passes it
        // faster or slower than it was recorded, and the pitch bends.
        let wanted = seconds.clamp(0.05, LONGEST_TAPE) * rate;
        self.length += (wanted - self.length) * 3.0 / rate;
        // Wow is slow, from the reels; flutter fast, from the capstan.
        self.wow = (self.wow + 0.7 / rate).fract();
        self.flutter = (self.flutter + 7.3 / rate).fract();
        let uneven =
            worn * rate * (0.0012 * (TAU * self.wow).sin() + 0.000_12 * (TAU * self.flutter).sin());
        let played = self.line.read(self.length + uneven - 1.0);
        // Each trip round loses some treble and some bass.
        let follow = 1.0 - (-TAU * 3_500.0 / rate).exp();
        self.dull = flush(self.dull + (played - self.dull) * follow);
        let follow = 1.0 - (-TAU * 120.0 / rate).exp();
        self.rumble = flush(self.rumble + (self.dull - self.rumble) * follow);
        let out = self.dull - self.rumble;
        // Tape cannot be magnetised past a limit, and gets there gently.
        self.line.push((input + repeats * out).tanh());
        out
    }
    // ANCHOR_END: tape
}

const COMPRESSOR: usize = 0;
const SENSITIVITY: usize = 1;
const COMP_LEVEL: usize = 2;
const ECHO: usize = 3;
const SECONDS: usize = 4;
const REPEATS: usize = 5;
const WORN: usize = 6;
const CABINET: usize = 7;
/// What the guitar plays by itself.
const PHRASE: usize = 8;

/// A guitar, the compressor, the echo and a speaker.
pub struct EchoBox {
    controls: Controls<9>,
    guitar: Guitar,
    compressor: Compressor,
    echo: TapeEcho,
    cabinet: Cabinet,
}

impl EchoBox {
    pub fn new(sample_rate: f64) -> Self {
        EchoBox {
            controls: Controls::new([
                (0.0, 1.0, 0.0),            // compressor in
                (0.0, 1.0, 0.5),            // sensitivity
                (0.0, 1.0, 0.5),            // compressor level
                (0.0, 1.0, 0.6),            // echo level
                (0.05, LONGEST_TAPE, 0.35), // head distance, seconds
                (0.0, 1.2, 0.5),            // repeats
                (0.0, 1.0, 0.4),            // wow and flutter
                (0.0, 1.0, 1.0),            // speaker in
                (0.0, 3.0, 0.0),            // phrase
            ]),
            guitar: Guitar::new(sample_rate),
            compressor: Compressor::new(sample_rate),
            echo: TapeEcho::new(sample_rate, 0.35),
            cabinet: Cabinet::new(ONE_TWELVE, sample_rate),
        }
    }
}

impl Instrument for EchoBox {
    fn note_on(&mut self, note: u8, velocity: f64) {
        self.guitar.note_on(note, velocity);
    }

    fn note_off(&mut self, note: u8) {
        self.guitar.note_off(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        if control == PHRASE {
            self.guitar.set(crate::guitar::PHRASE, value);
        }
    }

    fn advance(&mut self) -> f64 {
        let c = self.controls;
        let mut x = self.guitar.advance();
        if c.get(COMPRESSOR) >= 0.5 {
            x = 2.0 * c.get(COMP_LEVEL) * self.compressor.advance(x, c.get(SENSITIVITY));
        }
        x += c.get(ECHO)
            * self
                .echo
                .advance(x, c.get(SECONDS), c.get(REPEATS), c.get(WORN));
        if c.get(CABINET) >= 0.5 {
            x = self.cabinet.advance(x);
        }
        // Nothing here distorts, so a clean guitar needs turning up to be heard beside the rest.
        2.0 * x
    }
}
