//! A warm polyphonic pad in the manner of the Juno-60: one oscillator a voice, a filter, and the
//! chorus that makes it wide.

use std::f64::consts::TAU;

use crate::chorus::Chorus;
use crate::instrument::{Controls, Instrument, frequency};
use crate::ladder::Ladder;
use crate::osc::{pulse, saw, square};

pub const VOICES: usize = 6;

const CUTOFF: usize = 0;
const RESONANCE: usize = 1;
const SWEEP: usize = 2;
const ATTACK: usize = 3;
const RELEASE: usize = 4;
const PWM: usize = 5;
const SUB: usize = 6;
pub(crate) const CHORUS: usize = 7;
const VOLUME: usize = 8;

#[derive(Clone, Copy, Default)]
struct Voice {
    note: u8,
    held: bool,
    hz: f64,
    velocity: f64,
    level: f64,
    phase: f64,
    sub: f64,
    ladder: Ladder,
}

pub struct Pad {
    sample_rate: f64,
    controls: Controls<9>,
    voices: [Voice; VOICES],
    lfo: f64,
    chorus: Chorus,
}

impl Pad {
    pub fn new(sample_rate: f64) -> Self {
        Pad {
            sample_rate,
            controls: Controls::new([
                (60.0, 8000.0, 900.0), // cutoff, Hz
                (0.0, 1.0, 0.15),      // resonance
                (0.0, 4.0, 1.0),       // envelope to filter, octaves
                (0.002, 3.0, 0.4),     // attack, seconds
                (0.02, 5.0, 1.2),      // release, seconds
                (0.0, 1.0, 0.6),       // pulse width modulation depth
                (0.0, 1.0, 0.4),       // sub oscillator
                (0.0, 2.0, 1.0),       // chorus: off, I, II
                (0.0, 1.0, 0.5),       // volume
            ]),
            voices: [Voice::default(); VOICES],
            lfo: 0.0,
            chorus: Chorus::new(sample_rate),
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices
            .iter()
            .filter(|v| v.held || v.level > 0.0)
            .count()
    }
}

impl Instrument for Pad {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        // The same note again, else a silent voice, else the quietest released one.
        let loudness = |v: &Voice| v.level + f64::from(u8::from(v.held)) * 2.0;
        let slot = self
            .voices
            .iter()
            .position(|v| v.note == note && (v.held || v.level > 0.0))
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| {
                        loudness(&self.voices[a]).total_cmp(&loudness(&self.voices[b]))
                    })
                    .unwrap_or(0)
            });
        let voice = &mut self.voices[slot];
        voice.note = note;
        voice.held = true;
        voice.hz = frequency(note);
        voice.velocity = velocity.min(1.0);
    }

    fn note_off(&mut self, note: u8) {
        for voice in self.voices.iter_mut().filter(|v| v.note == note) {
            voice.held = false;
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let (left, right) = self.advance_stereo();
        0.5 * (left + right)
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        let rate = self.sample_rate;
        let c = self.controls;
        self.lfo = (self.lfo + 0.6 / rate).fract();
        // ANCHOR: pwm
        // The pulse's high part swings around a half, never closing altogether.
        let width = 0.5 + 0.4 * c.get(PWM) * (TAU * self.lfo).sin();
        // ANCHOR_END: pwm
        let rise = 1.0 / (c.get(ATTACK) * rate);
        let fall = 0.001_f64.powf(1.0 / (c.get(RELEASE) * rate));
        let mut sum = 0.0;
        for v in self.voices.iter_mut().filter(|v| v.held || v.level > 0.0) {
            if v.held {
                v.level = (v.level + rise).min(1.0);
            } else {
                v.level *= fall;
                if v.level < 1e-4 {
                    v.level = 0.0;
                    v.ladder = Ladder::default();
                    continue;
                }
            }
            let step = v.hz / rate;
            let wave = 0.5 * saw(v.phase, step)
                + 0.5 * pulse(v.phase, step, width)
                + c.get(SUB) * square(v.sub, step / 2.0);
            v.phase = (v.phase + step).fract();
            v.sub = (v.sub + step / 2.0).fract();
            let cutoff = c.get(CUTOFF) * 2.0_f64.powf(c.get(SWEEP) * v.level);
            let out = v
                .ladder
                .advance(0.4 * wave, cutoff, 3.6 * c.get(RESONANCE), rate);
            sum += (0.5 + 0.5 * v.velocity) * v.level * out;
        }
        self.chorus
            .advance(0.8 * c.get(VOLUME) * sum, c.get(CHORUS).round() as u8)
    }
}
