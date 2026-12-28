//! A one-note synth bass in the manner of the Minimoog: three oscillators into a ladder filter.

use crate::instrument::{Controls, Instrument, frequency};
use crate::ladder::Ladder;
use crate::osc::{saw, square};

const CUTOFF: usize = 0;
const RESONANCE: usize = 1;
const SWEEP: usize = 2;
const DECAY: usize = 3;
const SUB: usize = 4;
const DETUNE: usize = 5;
const GLIDE: usize = 6;
const VOLUME: usize = 7;
/// How many keys can be held at once and still be remembered.
const HELD: usize = 16;

pub struct Bass {
    sample_rate: f64,
    controls: Controls<8>,
    /// Keys now down, oldest first. The newest one sounds.
    held: [u8; HELD],
    count: usize,
    pitch: f64,
    target: f64,
    phases: [f64; 3],
    amp: f64,
    sweep: f64,
    attacking: bool,
    accent: f64,
    ladder: Ladder,
}

/// How far a value moves towards its target in one sample, for a time constant in seconds.
fn approach(seconds: f64, sample_rate: f64) -> f64 {
    1.0 - (-1.0 / (seconds * sample_rate)).exp()
}

impl Bass {
    pub fn new(sample_rate: f64) -> Self {
        Bass {
            sample_rate,
            controls: Controls::new([
                (40.0, 4000.0, 120.0), // cutoff, Hz
                (0.0, 1.0, 0.45),      // resonance
                (0.0, 6.0, 3.5),       // filter sweep, octaves
                (0.03, 2.0, 0.25),     // sweep decay, seconds
                (0.0, 1.0, 0.7),       // sub oscillator level
                (0.0, 30.0, 8.0),      // detune, cents
                (0.0, 0.5, 0.05),      // glide, seconds
                (0.0, 1.0, 0.5),       // volume
            ]),
            held: [0; HELD],
            count: 0,
            pitch: 0.0,
            target: 0.0,
            phases: [0.0; 3],
            amp: 0.0,
            sweep: 0.0,
            attacking: false,
            accent: 0.0,
            ladder: Ladder::default(),
        }
    }

    /// The pitch now sounding, in Hz.
    pub fn pitch(&self) -> f64 {
        self.pitch
    }

    fn forget(&mut self, note: u8) {
        if let Some(at) = self.held[..self.count].iter().position(|&n| n == note) {
            self.held.copy_within(at + 1..self.count, at);
            self.count -= 1;
        }
    }
}

impl Instrument for Bass {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        self.forget(note);
        if self.count == HELD {
            self.forget(self.held[0]);
        }
        // Playing into a held key slides without striking the envelopes again.
        if self.count == 0 {
            self.attacking = true;
            self.accent = velocity.min(1.0);
            if self.pitch == 0.0 {
                self.pitch = frequency(note);
            }
        }
        self.held[self.count] = note;
        self.count += 1;
        self.target = frequency(note);
    }

    fn note_off(&mut self, note: u8) {
        self.forget(note);
        if let Some(&newest) = self.held[..self.count].last() {
            self.target = frequency(newest);
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let c = self.controls;
        let gate = if self.count > 0 { 1.0 } else { 0.0 };
        self.amp += (gate - self.amp) * approach(if gate > 0.0 { 0.002 } else { 0.02 }, rate);
        if gate == 0.0 && self.amp < 1e-4 {
            self.amp = 0.0;
            self.ladder = Ladder::default();
            return 0.0;
        }
        if self.attacking {
            self.sweep += (1.05 - self.sweep) * approach(0.002, rate);
            self.attacking = self.sweep < 1.0;
        } else {
            // The sweep settles a fifth of the way up while a key stays down.
            self.sweep += (0.2 * gate - self.sweep) * approach(c.get(DECAY) / 3.0, rate);
        }
        // Glide moves by equal musical intervals in equal times.
        let glide = c.get(GLIDE);
        if glide > 0.0 {
            self.pitch *= (self.target / self.pitch).powf(approach(glide / 3.0, rate));
        } else {
            self.pitch = self.target;
        }

        let detune = 2.0_f64.powf(c.get(DETUNE) / 1200.0);
        let steps = [1.0, detune, 0.5].map(|ratio| ratio * self.pitch / rate);
        let mix = saw(self.phases[0], steps[0])
            + saw(self.phases[1], steps[1])
            + c.get(SUB) * square(self.phases[2], steps[2]);
        for (phase, step) in self.phases.iter_mut().zip(steps) {
            *phase = (*phase + step).fract();
        }

        let octaves = c.get(SWEEP) * self.sweep * (0.4 + 0.6 * self.accent);
        let cutoff = c.get(CUTOFF) * 2.0_f64.powf(octaves);
        let out = self
            .ladder
            .advance(0.5 * mix, cutoff, 3.9 * c.get(RESONANCE), rate);
        c.get(VOLUME) * self.amp * out
    }
}

/// A plain saw into the ladder filter, to hear and see what the filter does.
pub struct FilterBench {
    sample_rate: f64,
    controls: Controls<4>,
    phase: f64,
    level: f64,
    ladder: Ladder,
}

/// The saw's size at the filter's input: small, so that the filter stays linear.
pub const BENCH_DRIVE: f64 = 0.05;

impl FilterBench {
    pub fn new(sample_rate: f64) -> Self {
        FilterBench {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),       // on
                (40.0, 1000.0, 110.0), // pitch, Hz
                (40.0, 8000.0, 800.0), // cutoff, Hz
                (0.0, 3.8, 0.0),       // feedback
            ]),
            phase: 0.0,
            level: 0.0,
            ladder: Ladder::default(),
        }
    }
}

impl Instrument for FilterBench {
    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let [on, hz, cutoff, feedback] = [0, 1, 2, 3].map(|i| self.controls.get(i));
        self.level += (on - self.level) * 50.0 / rate;
        let step = hz / rate;
        let input = BENCH_DRIVE * saw(self.phase, step);
        self.phase = (self.phase + step).fract();
        let out = self.ladder.advance(input, cutoff, feedback, rate);
        self.level * out / BENCH_DRIVE * 0.25
    }
}
