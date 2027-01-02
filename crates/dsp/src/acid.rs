//! An acid bass line in the manner of the TB-303: one oscillator, a resonant filter, and a
//! sixteen-step sequencer with accent and slide.

use crate::flush::flush;
use crate::instrument::{Controls, Instrument, frequency};
use crate::ladder::Ladder;
use crate::osc::{saw, square};

pub const STEPS: usize = 16;
/// Controls from this number on set the steps of the pattern.
pub const FIRST_STEP: usize = 16;

const RUN: usize = 0;
const TEMPO: usize = 1;
const CUTOFF: usize = 2;
const RESONANCE: usize = 3;
const ENV_MOD: usize = 4;
const DECAY: usize = 5;
const ACCENT: usize = 6;
const SQUARE: usize = 7;
const VOLUME: usize = 8;

/// One sixteenth note: a MIDI note, or 0 for a rest.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Step {
    pub note: u8,
    pub accent: bool,
    /// Hold this note into the next one, and glide there.
    pub slide: bool,
}

impl Step {
    /// The step as one control value: the note, plus 128 for accent and 256 for slide.
    pub fn from_code(code: u16) -> Step {
        Step {
            note: (code & 127) as u8,
            accent: code & 128 != 0,
            slide: code & 256 != 0,
        }
    }
}

pub struct Acid {
    sample_rate: f64,
    controls: Controls<9>,
    pattern: [Step; STEPS],
    index: usize,
    /// Samples since the present step began.
    clock: f64,
    started: bool,
    gate: bool,
    accented: bool,
    sliding: bool,
    pitch: f64,
    target: f64,
    phase: f64,
    amp: f64,
    envelope: f64,
    /// Charge left by accents, which builds up when they come close together.
    charge: f64,
    ladder: Ladder,
}

/// The fraction of the way to a target covered in one sample, for a time constant in seconds.
fn approach(seconds: f64, sample_rate: f64) -> f64 {
    1.0 - (-1.0 / (seconds * sample_rate)).exp()
}

impl Acid {
    pub fn new(sample_rate: f64) -> Self {
        Acid {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),       // running
                (60.0, 200.0, 126.0),  // tempo, beats a minute
                (60.0, 2000.0, 300.0), // cutoff, Hz
                (0.0, 1.0, 0.8),       // resonance
                (0.0, 5.0, 3.0),       // envelope modulation, octaves
                (0.03, 1.5, 0.25),     // decay, seconds
                (0.0, 1.0, 0.7),       // accent strength
                (0.0, 1.0, 0.0),       // square instead of saw
                (0.0, 1.0, 0.5),       // volume
            ]),
            pattern: [Step::default(); STEPS],
            index: 0,
            clock: 0.0,
            started: false,
            gate: false,
            accented: false,
            sliding: false,
            pitch: 55.0,
            target: 55.0,
            phase: 0.0,
            amp: 0.0,
            envelope: 0.0,
            charge: 0.0,
            ladder: Ladder::default(),
        }
    }

    pub fn pitch(&self) -> f64 {
        self.pitch
    }

    pub fn envelope(&self) -> f64 {
        self.envelope
    }

    // ANCHOR: step
    /// Begins the step at `index`. A note reached by a slide does not strike the envelope again.
    fn begin(&mut self) {
        let step = self.pattern[self.index];
        let slid_into = self.sliding && self.gate;
        self.gate = step.note != 0;
        self.sliding = step.slide && self.gate;
        if !self.gate {
            return;
        }
        self.target = frequency(step.note);
        if !slid_into {
            self.pitch = self.target;
            self.accented = step.accent;
            self.envelope = 1.0;
            if step.accent {
                self.charge += 1.0;
            }
        }
    }
    // ANCHOR_END: step

    fn sequence(&mut self) {
        let length = self.sample_rate * 60.0 / self.controls.get(TEMPO) / 4.0;
        if !self.started {
            self.started = true;
            self.index = 0;
            self.clock = 0.0;
            self.begin();
        } else if self.clock >= length {
            self.clock -= length;
            self.index = (self.index + 1) % STEPS;
            self.begin();
        }
        // A note fills a little over half its step, unless it slides into the next.
        if self.clock > 0.55 * length && !self.sliding {
            self.gate = false;
        }
        self.clock += 1.0;
    }
}

impl Instrument for Acid {
    fn set(&mut self, control: usize, value: f64) {
        match control.checked_sub(FIRST_STEP) {
            Some(i) if i < STEPS && (0.0..512.0).contains(&value) => {
                self.pattern[i] = Step::from_code(value as u16);
            }
            Some(_) => {}
            None => self.controls.set(control, value),
        }
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let c = self.controls;
        if c.get(RUN) >= 0.5 {
            self.sequence();
        } else {
            self.started = false;
            self.gate = false;
        }
        let gate = f64::from(u8::from(self.gate));
        self.amp = flush(self.amp + (gate - self.amp) * approach(0.003, rate));

        // ANCHOR: accent
        let strength = if self.accented { c.get(ACCENT) } else { 0.0 };
        // An accented note has a short, sharp envelope, whatever the decay control says.
        let decay = if self.accented { 0.2 } else { c.get(DECAY) };
        self.envelope = flush(self.envelope * (1.0 - approach(decay / 3.0, rate)));
        self.charge = flush(self.charge * (1.0 - approach(0.15, rate)));
        let octaves = c.get(ENV_MOD) * self.envelope + 1.2 * c.get(ACCENT) * self.charge;
        let cutoff = c.get(CUTOFF) * 2.0_f64.powf(octaves);
        let level = self.amp * (1.0 + 0.8 * strength * self.envelope);
        // ANCHOR_END: accent

        self.pitch *= (self.target / self.pitch).powf(approach(0.02, rate));
        let step = self.pitch / rate;
        let wave = if c.get(SQUARE) >= 0.5 {
            0.7 * square(self.phase, step)
        } else {
            saw(self.phase, step)
        };
        self.phase = (self.phase + step).fract();
        let out = self
            .ladder
            .advance(0.6 * wave, cutoff, 3.9 * c.get(RESONANCE), rate);
        c.get(VOLUME) * level * out
    }
}
