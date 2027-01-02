//! A channel vocoder, after Dudley's of 1939: measure how loud speech is in each of a row of
//! frequency bands, and give a synthesizer's sound the same loudness in the same bands. The
//! words cross over; the voice's own pitch does not.

use crate::flush::flush;
use crate::instrument::{Controls, Instrument, frequency};
use crate::osc::{pulse, saw};
use crate::rig::Recording;
use crate::svf::Svf;
use crate::voice::{self, VOWELS, Voice};

/// What speaks: 0 the made-up talker, 1 a recording.
pub const SPEAKER: usize = 0;
pub const BANDS: usize = 1;
/// 0 saw waves, 1 narrow pulses.
pub const CARRIER: usize = 2;
/// Noise in the upper bands of the carrier, for the hiss of "s".
pub const HISS: usize = 3;
/// How long a band's loudness takes to fall, in milliseconds.
pub const SMOOTHING: usize = 4;
/// Moves the carrier's bands up or down against the speech's, in semitones.
pub const SHIFT: usize = 5;
/// How much of the speech itself is heard beside the vocoder.
pub const SPEECH: usize = 6;
pub const VOLUME: usize = 7;
/// What the carrier plays by itself: 0 for only the keys, else a line of chords.
pub const PHRASE: usize = 8;

pub const MOST_BANDS: usize = 24;
/// The lowest and highest band centres, in Hz.
const LOW: f64 = 150.0;
const HIGH: f64 = 7_000.0;
const NOTES: usize = 8;

/// Chords for the carrier to hold by itself, two seconds each.
const CHORDS: [[[u8; 3]; 4]; 3] = [
    [[45, 52, 60], [41, 48, 57], [43, 50, 59], [40, 47, 56]],
    [[48, 55, 64], [47, 55, 62], [45, 52, 60], [43, 52, 60]],
    [[33, 45, 52], [33, 45, 52], [36, 48, 55], [31, 43, 50]],
];

// ANCHOR: talker
/// A syllable of the made-up talker: a hiss, then a vowel, then perhaps a rest. Times in seconds.
/// The vowels are numbered as in the singing voice.
struct Syllable {
    hiss: f64,
    vowel: usize,
    held: f64,
    rest: f64,
}

const fn say(hiss: f64, vowel: usize, held: f64, rest: f64) -> Syllable {
    Syllable {
        hiss,
        vowel,
        held,
        rest,
    }
}

const SENTENCE: [Syllable; 9] = [
    say(0.09, 2, 0.22, 0.0),
    say(0.0, 0, 0.18, 0.08),
    say(0.05, 4, 0.25, 0.0),
    say(0.0, 2, 0.30, 0.15),
    say(0.08, 1, 0.20, 0.0),
    say(0.0, 3, 0.22, 0.05),
    say(0.04, 0, 0.16, 0.0),
    say(0.0, 4, 0.20, 0.0),
    say(0.07, 2, 0.40, 0.45),
];
// ANCHOR_END: talker

/// Says the sentence over and over, in a flat voice.
struct Talker {
    sample_rate: f64,
    voice: Voice,
    at: usize,
    /// Seconds into the syllable.
    time: f64,
    seed: u32,
    /// To take the low part out of the hiss.
    dull: f64,
}

impl Talker {
    fn new(sample_rate: f64) -> Self {
        let mut voice = Voice::new(sample_rate);
        voice.set(voice::VIBRATO, 0.0);
        voice.set(voice::VOLUME, 1.0);
        Talker {
            sample_rate,
            voice,
            at: 0,
            time: 0.0,
            seed: 0x1234_5678,
            dull: 0.0,
        }
    }

    fn advance(&mut self) -> f64 {
        let s = &SENTENCE[self.at];
        let before = self.time;
        self.time += 1.0 / self.sample_rate;
        let starts = |t: f64| (before == 0.0 && t == 0.0) || (before < t && self.time >= t);
        if starts(s.hiss) {
            self.voice.set(voice::F1, VOWELS[s.vowel][0]);
            self.voice.set(voice::F2, VOWELS[s.vowel][1]);
            self.voice.note_on(43, 0.8);
        }
        if starts(s.hiss + s.held) {
            self.voice.note_off(43);
        }
        self.seed = noise(self.seed);
        let white = f64::from(self.seed) / f64::from(u32::MAX) * 2.0 - 1.0;
        self.dull += (white - self.dull) * 0.4;
        let hiss = if self.time < s.hiss {
            0.25 * (white - self.dull)
        } else {
            0.0
        };
        if self.time >= s.hiss + s.held + s.rest {
            self.at = (self.at + 1) % SENTENCE.len();
            self.time = 0.0;
        }
        self.voice.advance() + hiss
    }
}

fn noise(mut seed: u32) -> u32 {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    seed
}

/// The centre of band `i` of `n`, spaced by equal ratios.
pub fn centre(i: usize, n: usize) -> f64 {
    LOW * (HIGH / LOW).powf(i as f64 / (n - 1) as f64)
}

/// The sharpness that makes neighbouring bands of `n` meet.
fn sharpness(n: usize) -> f64 {
    let ratio = (HIGH / LOW).powf(1.0 / (n - 1) as f64);
    ratio.sqrt() / (ratio - 1.0)
}

// ANCHOR: band
/// One band: a band-pass for the speech and one for the carrier, twice over for steep sides,
/// and the speech's loudness in it.
#[derive(Clone, Copy, Default)]
struct Band {
    speech: [Svf; 2],
    carrier: [Svf; 2],
    level: f64,
}

fn pass(filters: &mut [Svf; 2], input: f64, hz: f64, q: f64, rate: f64) -> f64 {
    filters
        .iter_mut()
        .fold(input, |x, f| f.advance(x, hz, q, rate).band / q)
}
// ANCHOR_END: band

#[derive(Clone, Copy, Default)]
struct Tone {
    note: u8,
    held: bool,
    level: f64,
    phase: f64,
}

pub struct Vocoder {
    sample_rate: f64,
    controls: Controls<9>,
    tones: [Tone; NOTES],
    turn: usize,
    bands: [Band; MOST_BANDS],
    talker: Talker,
    recording: Recording,
    seed: u32,
    /// Samples into the line of chords.
    clock: u64,
}

impl Vocoder {
    pub fn new(sample_rate: f64) -> Self {
        Vocoder {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 0.0),                 // who speaks
                (4.0, MOST_BANDS as f64, 16.0),  // bands
                (0.0, 1.0, 0.0),                 // carrier
                (0.0, 1.0, 0.3),                 // hiss
                (2.0, 200.0, 20.0),              // smoothing, ms
                (-12.0, 12.0, 0.0),              // shift, semitones
                (0.0, 1.0, 0.0),                 // speech heard
                (0.0, 1.0, 0.6),                 // volume
                (0.0, CHORDS.len() as f64, 0.0), // phrase
            ]),
            tones: [Tone::default(); NOTES],
            turn: 0,
            bands: [Band::default(); MOST_BANDS],
            talker: Talker::new(sample_rate),
            recording: Recording::default(),
            seed: 0x9E37_79B9,
            clock: 0,
        }
    }

    /// The synthesizer's sound: the held keys, or the line of chords.
    fn carrier(&mut self) -> f64 {
        let rate = self.sample_rate;
        let chosen = self.controls.get(PHRASE).round() as usize;
        if let Some(line) = chosen.checked_sub(1).and_then(|i| CHORDS.get(i)) {
            let each = (2.0 * rate) as u64;
            if self.clock.is_multiple_of(each) {
                self.release();
                for note in line[(self.clock / each) as usize % line.len()] {
                    self.strike(note);
                }
            }
            self.clock += 1;
        }
        let narrow = self.controls.get(CARRIER) >= 0.5;
        let smooth = 1.0 - (-1.0 / (0.01 * rate)).exp();
        let mut sum = 0.0;
        for t in self.tones.iter_mut().filter(|t| t.held || t.level > 0.0) {
            t.level += (f64::from(u8::from(t.held)) - t.level) * smooth;
            if !t.held && t.level < 1e-4 {
                t.level = 0.0;
                continue;
            }
            let step = frequency(t.note) / rate;
            t.phase = (t.phase + step).fract();
            sum += t.level
                * if narrow {
                    pulse(t.phase, step, 0.1)
                } else {
                    saw(t.phase, step)
                };
        }
        sum
    }

    fn strike(&mut self, note: u8) {
        let slot = self
            .tones
            .iter()
            .position(|t| t.note == note && (t.held || t.level > 0.0))
            .or_else(|| self.tones.iter().position(|t| !t.held && t.level == 0.0))
            .unwrap_or_else(|| {
                self.turn = (self.turn + 1) % NOTES;
                self.turn
            });
        (self.tones[slot].note, self.tones[slot].held) = (note, true);
    }

    fn release(&mut self) {
        self.tones.iter_mut().for_each(|t| t.held = false);
    }
}

impl Instrument for Vocoder {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if velocity.is_finite() && velocity > 0.0 {
            self.strike(note);
        } else {
            self.note_off(note);
        }
    }

    fn note_off(&mut self, note: u8) {
        for t in self.tones.iter_mut().filter(|t| t.note == note) {
            t.held = false;
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        let before = self.controls.get(PHRASE);
        self.controls.set(control, value);
        if self.controls.get(PHRASE) != before {
            self.clock = 0;
            self.release();
        }
    }

    fn recording(&mut self, samples: usize) -> &mut [f32] {
        self.recording.room(samples, self.sample_rate)
    }

    fn advance(&mut self) -> f64 {
        let c = self.controls;
        let rate = self.sample_rate;
        let speech = if c.get(SPEAKER) >= 0.5 {
            self.recording.advance()
        } else {
            self.talker.advance()
        };
        let carrier = self.carrier();
        // The talker only shows through while something is playing it, or asked for by itself.
        self.seed = noise(self.seed);
        let white = f64::from(self.seed) / f64::from(u32::MAX) * 2.0 - 1.0;
        let playing = self.tones.iter().fold(0.0_f64, |m, t| m.max(t.level));

        // ANCHOR: vocode
        let n = c.get(BANDS).round() as usize;
        let q = sharpness(n);
        let shift = (c.get(SHIFT) / 12.0).exp2();
        let rise = 1.0 - (-1.0 / (0.002 * rate)).exp();
        let fall = 1.0 - (-1000.0 / (c.get(SMOOTHING) * rate)).exp();
        let mut sum = 0.0;
        for (i, band) in self.bands[..n].iter_mut().enumerate() {
            let hz = centre(i, n);
            let heard = pass(&mut band.speech, speech, hz, q, rate).abs();
            let follow = if heard > band.level { rise } else { fall };
            band.level = flush(band.level + (heard - band.level) * follow);
            // Speech's "s" and "f" have no pitch: above 3 kHz the carrier gets noise too.
            let hissing = if hz > 3_000.0 {
                c.get(HISS) * playing * white
            } else {
                0.0
            };
            let fed = carrier + 2.0 * hissing;
            let out = band.level * pass(&mut band.carrier, fed, hz * shift, q, rate);
            // Neighbours are half a cycle apart where they meet, and would cancel: every other
            // band is turned over.
            sum += if i % 2 == 0 { out } else { -out };
        }
        // ANCHOR_END: vocode
        // Narrower bands each hold less, so more of them need more gain.
        let made = 6.0 * (n as f64 / 16.0).sqrt() * sum;
        c.get(VOLUME) * (made + c.get(SPEECH) * speech)
    }
}
