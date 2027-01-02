//! Two electric keyboards that are not synthesizers: the Fender Rhodes, whose hammers strike
//! steel tines beside pickups, and the Hohner Clavinet, whose keys press strings onto an anvil.

use std::f64::consts::TAU;

use crate::delay::Delay;
use crate::flush::flush;
use crate::instrument::{Controls, Instrument, frequency};

const VOICES: usize = 16;

/// A bar held at one end rings next at this many times its lowest pitch, and that is not a
/// harmonic: it gives the bell at the start of a note.
pub const BELL: f64 = 6.267;

/// What is left after each sample of something that falls by 60 dB in `seconds`.
fn fall(seconds: f64, sample_rate: f64) -> f64 {
    0.001_f64.powf(1.0 / (seconds * sample_rate))
}

// ANCHOR: pickup
/// The magnetic flux through the coil with the tine's tip `x` pole widths from its middle.
pub fn flux(x: f64) -> f64 {
    1.0 / (1.0 + x * x)
}

/// What the coil gives out: how fast the flux changes, which is the slope of the curve where
/// the tine is, times how fast the tine moves.
pub fn pickup(x: f64, speed: f64) -> f64 {
    let slope = -2.0 * x * flux(x) * flux(x);
    slope * speed
}
// ANCHOR_END: pickup

#[derive(Clone, Copy, Default)]
struct Tine {
    note: u8,
    held: bool,
    /// Where the two ways of ringing are in their turns, 0 to 1, and how far each swings.
    turn: f64,
    bell_turn: f64,
    swing: f64,
    bell: f64,
    /// How fast each turns per sample, and what survives of each swing.
    step: f64,
    ring: f64,
    bell_ring: f64,
}

pub struct Rhodes {
    sample_rate: f64,
    voices: [Tine; VOICES],
    controls: Controls<5>,
    vibrato: f64,
}

const VOICING: usize = 0;
const BELL_LEVEL: usize = 1;
const DEPTH: usize = 2;
const SPEED: usize = 3;
const LOUD: usize = 4;

impl Rhodes {
    pub fn new(sample_rate: f64) -> Self {
        Rhodes {
            sample_rate,
            voices: [Tine::default(); VOICES],
            controls: Controls::new([
                (0.0, 1.0, 0.35), // voicing: how far the tine sits off the pickup's middle
                (0.0, 1.0, 0.5),  // bell
                (0.0, 1.0, 0.5),  // vibrato depth
                (0.5, 10.0, 4.0), // vibrato speed, Hz
                (0.0, 1.0, 0.5),  // volume
            ]),
            vibrato: 0.0,
        }
    }

    /// All the tines, before the volume and the vibrato.
    fn tines(&mut self) -> f64 {
        let offset = self.controls.get(VOICING);
        let mut sum = 0.0;
        for v in &mut self.voices {
            if v.swing == 0.0 {
                continue;
            }
            v.turn = (v.turn + v.step).fract();
            v.bell_turn = (v.bell_turn + BELL * v.step).fract();
            let (a, b) = (TAU * v.turn, TAU * v.bell_turn);
            let at = offset + v.swing * a.sin() + v.bell * b.sin();
            // Speeds are counted in swings of the note's own pitch, so that low and high notes
            // come out about as loud as each other.
            let speed = v.swing * a.cos() + BELL * v.bell * b.cos();
            sum += pickup(at, speed);
            v.swing *= v.ring;
            v.bell *= v.bell_ring;
            // Far below hearing: let the voice go.
            if v.swing < 1e-5 {
                (v.swing, v.bell) = (0.0, 0.0);
            }
        }
        sum
    }
}

impl Instrument for Rhodes {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        let slot = self
            .voices
            .iter()
            .position(|v| v.note == note && v.swing > 0.0)
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| self.voices[a].swing.total_cmp(&self.voices[b].swing))
                    .unwrap_or(0)
            });
        let rate = self.sample_rate;
        let hz = frequency(note);
        let hard = velocity.min(1.0);
        // The bell sits too high to be sampled on the top notes.
        let bell = if BELL * hz < 0.4 * rate {
            self.controls.get(BELL_LEVEL) * 0.12 * hard * hard
        } else {
            0.0
        };
        self.voices[slot] = Tine {
            note,
            held: true,
            turn: 0.0,
            bell_turn: 0.0,
            swing: 0.08 + 0.9 * hard * hard,
            bell,
            step: hz / rate,
            // High tines die sooner than low ones.
            ring: fall(9.0 * (220.0 / hz).sqrt(), rate),
            bell_ring: fall(0.5, rate),
        };
    }

    fn note_off(&mut self, note: u8) {
        // The felt damper comes back down.
        let ring = fall(0.2, self.sample_rate);
        for v in self.voices.iter_mut().filter(|v| v.note == note && v.held) {
            v.held = false;
            v.ring = ring;
            v.bell_ring = ring;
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
        let x = 1.5 * self.controls.get(LOUD) * self.tines();
        // The suitcase model's "vibrato" is no vibrato: it moves the sound from side to side.
        self.vibrato = (self.vibrato + self.controls.get(SPEED) / self.sample_rate).fract();
        let swing = (TAU * self.vibrato).sin();
        let depth = self.controls.get(DEPTH);
        (
            x * (1.0 - depth * (0.5 + 0.5 * swing)),
            x * (1.0 - depth * (0.5 - 0.5 * swing)),
        )
    }
}

/// Where the Clavinet's two pickups sit, as a share of the string from its end.
pub const NECK: f64 = 0.25;
pub const BRIDGE: f64 = 0.1;
/// The lowest note the strings have room for, Hz.
const LOWEST: f64 = 40.0;

struct ClavString {
    note: u8,
    held: bool,
    line: Delay,
    /// The string's period and the way round the loop, in samples.
    period: f64,
    delay: f64,
    keep: f64,
    dull: f64,
    /// The tangent's blow: samples so far, how many in all and how hard.
    struck: usize,
    width: usize,
    force: f64,
    /// How loud the string still is, near enough, to find a free one.
    left: f64,
}

pub struct Clavinet {
    sample_rate: f64,
    strings: Vec<ClavString>,
    controls: Controls<4>,
    /// The low part of the sound, taken away by the brilliance switch.
    low: f64,
}

const PICKUPS: usize = 0;
const BRILLIANCE: usize = 1;
const MUTE: usize = 2;
const LEVEL: usize = 3;

/// How fast the loop's filter follows, and so how soon the string loses its treble.
const CORNER: f64 = 6_000.0;

impl Clavinet {
    pub fn new(sample_rate: f64) -> Self {
        let string = || ClavString {
            note: 0,
            held: false,
            line: Delay::new((sample_rate / LOWEST) as usize + 2),
            period: 2.0,
            delay: 0.0,
            keep: 0.0,
            dull: 0.0,
            struck: 0,
            width: 0,
            force: 0.0,
            left: 0.0,
        };
        Clavinet {
            sample_rate,
            strings: (0..VOICES).map(|_| string()).collect(),
            controls: Controls::new([
                (0.0, 3.0, 2.0), // pickups: neck, bridge, both, both against each other
                (0.0, 1.0, 0.5), // brilliance
                (0.0, 1.0, 0.0), // mute
                (0.0, 1.0, 0.5), // volume
            ]),
            low: 0.0,
        }
    }

    /// How long a held note rings, in seconds.
    fn ring(&self, hz: f64) -> f64 {
        3.0 * (220.0 / hz).sqrt() * (1.0 - 0.93 * self.controls.get(MUTE))
    }
}

impl Instrument for Clavinet {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        let slot = self
            .strings
            .iter()
            .position(|s| s.note == note && s.left > 1e-3)
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| self.strings[a].left.total_cmp(&self.strings[b].left))
                    .unwrap_or(0)
            });
        let rate = self.sample_rate;
        let hz = frequency(note).max(LOWEST);
        let ring = self.ring(hz);
        let hard = velocity.min(1.0);
        let follow = 1.0 - (-TAU * CORNER / rate).exp();
        let s = &mut self.strings[slot];
        (s.note, s.held, s.left) = (note, true, 1.0);
        s.period = rate / hz;
        // The loop is the delay line, one sample for reading before writing, and the little
        // that the filter holds things back.
        s.delay = s.period - 1.0 - (1.0 - follow) / follow;
        s.keep = fall(ring * hz, 1.0);
        // A harder blow is a shorter one, with more treble in it.
        s.width = ((0.9 - 0.6 * hard) * 1e-3 * rate) as usize + 2;
        s.struck = 0;
        s.force = hard;
    }

    fn note_off(&mut self, note: u8) {
        // Yarn wound round the strings stops them almost at once.
        for s in self.strings.iter_mut().filter(|s| s.note == note && s.held) {
            s.held = false;
            let hz = self.sample_rate / s.period;
            s.keep = fall(0.08 * hz, 1.0);
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let follow = 1.0 - (-TAU * CORNER / rate).exp();
        let which = self.controls.get(PICKUPS).round() as u8;
        let mut sum = 0.0;
        for s in &mut self.strings {
            if s.left < 1e-4 {
                continue;
            }
            // ANCHOR: string
            let round = s.line.read(s.delay);
            s.dull = flush(s.dull + (round - s.dull) * follow);
            // The tangent pushes the string for a moment.
            let blow = if s.struck < s.width {
                let place = s.struck as f64 / s.width as f64;
                s.struck += 1;
                s.force * 0.5 * (1.0 - (TAU * place).cos())
            } else {
                0.0
            };
            let now = s.keep * s.dull + blow;
            s.line.push(now);
            // A pickup part of the way along hears the wave going one way less the same wave
            // coming back.
            let at = |share: f64| now - s.line.read(share * s.period);
            let (neck, bridge) = (at(NECK), at(BRIDGE));
            // ANCHOR_END: string
            sum += match which {
                0 => neck,
                1 => bridge,
                2 => 0.5 * (neck + bridge),
                _ => neck - bridge,
            };
            s.left = s.left.max(now.abs()) * fall(0.1, rate).max(s.keep.powf(1.0 / s.period));
        }
        // The brilliance switch: part of the bass taken away.
        self.low = flush(self.low + (sum - self.low) * (1.0 - (-TAU * 900.0 / rate).exp()));
        let bright = sum - self.controls.get(BRILLIANCE) * self.low;
        self.controls.get(LEVEL) * bright
    }
}
