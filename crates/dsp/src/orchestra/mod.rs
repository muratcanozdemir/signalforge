//! The instruments of a symphony orchestra, in two ways. A note that is held is a single wave of
//! the right shape, played round and round by each player of a section; the shape comes from the
//! strength of each harmonic, measured from recordings (`tables`). A note that is struck is a set
//! of pitches that each ring and die away.

// Measured numbers that happen to lie near π or e are not them.
#[allow(clippy::approx_constant)]
mod tables;

pub mod ensemble;
mod score;

use std::f64::consts::TAU;

use crate::delay::Delay;
use crate::flush::flush;
use crate::fx::Reverb;
use crate::instrument::{Controls, Instrument, frequency};

/// How many harmonics are kept for a held note.
pub const HARMONICS: usize = 48;

/// One measured note: each harmonic, in half decibels below the strongest.
pub struct Tone {
    pub midi: u8,
    pub soft: [u8; HARMONICS],
    pub loud: [u8; HARMONICS],
}

pub struct Sustained {
    /// Seconds the sound takes to get going.
    pub attack: f32,
    /// The share of a soft note's power that is breath or bow, none of the harmonics.
    pub noise: f32,
    /// Lowest first.
    pub tones: &'static [Tone],
}

/// One ringing pitch: where it is, how strong it starts, and the seconds it takes to fall 60 dB.
/// For a bar, where it is is a multiple of the note; otherwise it is in Hz.
pub struct Mode(pub f32, pub f32, pub f32);

pub struct Bar {
    pub midi: u8,
    pub modes: &'static [Mode],
}

// ANCHOR: strength
/// The strength of each harmonic of `note`, between the measured notes on either side of it, and
/// between the soft and the loud recording by `bright`, 0 to 1.
pub fn harmonics(of: &Sustained, note: u8, bright: f64) -> [f64; HARMONICS] {
    let above = of.tones.partition_point(|t| t.midi < note);
    let high = &of.tones[above.min(of.tones.len() - 1)];
    let low = &of.tones[above.saturating_sub(1)];
    let between = if high.midi > low.midi {
        (f64::from(note) - f64::from(low.midi)) / f64::from(high.midi - low.midi)
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    let mix = |a: u8, b: u8, share: f64| f64::from(a) + (f64::from(b) - f64::from(a)) * share;
    std::array::from_fn(|k| {
        let soft = mix(low.soft[k], high.soft[k], between);
        let loud = mix(low.loud[k], high.loud[k], between);
        // Mixed in decibels, so that a harmonic grows evenly as the playing gets louder.
        let halves = soft + (loud - soft) * bright;
        10.0_f64.powf(-halves / 40.0)
    })
}
// ANCHOR_END: strength

/// How a held instrument gets its harmonics: which measurements, and how far from the note
/// played they are read. Three have no recording of their own and borrow a relative's.
struct Voicing {
    of: &'static Sustained,
    read: i16,
}

#[derive(Clone, Copy)]
enum Struck {
    Harp,
    Timpani,
    Snare,
    BassDrum,
    Cymbal,
    Gong,
    Triangle,
    Tambourine,
    Glockenspiel,
    Xylophone,
    Marimba,
    Vibraphone,
    TubularBells,
    Celesta,
    /// A bowed string plucked instead: the harmonics measured for the bow, left to die.
    Pizzicato(&'static Sustained),
}

enum Source {
    Held(Voicing),
    Struck(Struck),
}

/// The number of instruments, as the pages' lists count them from 0.
pub const INSTRUMENTS: usize = 32;

/// Each instrument's source and the lowest and highest note it has.
fn instrument(number: usize) -> (Source, u8, u8) {
    let held = |of, read, low, high| (Source::Held(Voicing { of, read }), low, high);
    let struck = |what, low, high| (Source::Struck(what), low, high);
    match number {
        // Woodwinds: piccolo, flute, oboe, cor anglais, clarinet, bass clarinet, bassoon,
        // contrabassoon.
        0 => held(&tables::FLUTE, -12, 74, 108),
        1 => held(&tables::FLUTE, 0, 60, 96),
        2 => held(&tables::OBOE, 0, 58, 91),
        3 => held(&tables::OBOE, 7, 52, 81),
        4 => held(&tables::CLARINET, 0, 50, 94),
        5 => held(&tables::BASSCLARINET, 0, 37, 77),
        6 => held(&tables::BASSOON, 0, 34, 75),
        7 => held(&tables::BASSOON, 7, 22, 58),
        // Brass: horn, trumpet, trombone, tuba.
        8 => held(&tables::HORN, 0, 34, 77),
        9 => held(&tables::TRUMPET, 0, 52, 87),
        10 => held(&tables::TROMBONE, 0, 40, 72),
        11 => held(&tables::TUBA, 0, 26, 60),
        // Strings: violin, viola, cello, double bass, harp.
        12 => held(&tables::VIOLIN, 0, 55, 100),
        13 => held(&tables::VIOLA, 0, 48, 91),
        14 => held(&tables::CELLO, 0, 36, 81),
        15 => held(&tables::DOUBLEBASS, 0, 28, 67),
        16 => struck(Struck::Harp, 24, 103),
        // Percussion.
        17 => struck(Struck::Timpani, 38, 60),
        18 => struck(Struck::Snare, 0, 127),
        19 => struck(Struck::BassDrum, 0, 127),
        20 => struck(Struck::Cymbal, 0, 127),
        21 => struck(Struck::Gong, 0, 127),
        22 => struck(Struck::Triangle, 0, 127),
        23 => struck(Struck::Tambourine, 0, 127),
        24 => struck(Struck::Glockenspiel, 79, 108),
        25 => struck(Struck::Xylophone, 65, 108),
        26 => struck(Struck::Marimba, 45, 96),
        27 => struck(Struck::Vibraphone, 53, 89),
        28 => struck(Struck::TubularBells, 60, 77),
        29 => struck(Struck::Celesta, 60, 108),
        // The cellos and basses plucked.
        30 => struck(Struck::Pizzicato(&tables::CELLO), 36, 72),
        _ => struck(Struck::Pizzicato(&tables::DOUBLEBASS), 28, 60),
    }
}

const TABLE: usize = 1024;
const VOICES: usize = 8;
const PLAYERS: usize = 8;
/// The most ringing pitches one stroke has.
const MODES: usize = 72;

#[derive(Clone, Copy, Default)]
struct Player {
    /// Where in the wave, 0 to 1.
    phase: f64,
    /// How far from the true pitch, as a ratio.
    detune: f64,
    wobble: f64,
    wobble_rate: f64,
    /// Seconds late onto the note.
    late: f64,
    pan: f64,
}

/// A ringing pitch: a point going round a circle that shrinks.
#[derive(Clone, Copy, Default)]
struct Ring {
    x: f64,
    y: f64,
    cos: f64,
    sin: f64,
    keep: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Silent,
    Held,
    Struck,
}

struct Voice {
    state: State,
    /// Which instrument, and which of the notes ever started this is.
    instrument: usize,
    serial: u64,
    /// -1 is left, 1 is right.
    pan: f64,
    gain: f64,
    /// How hard the player blows, if the note has its own; otherwise the page's slider says.
    touch: Option<f64>,
    /// The key that started it.
    key: u8,
    down: bool,
    age: f64,
    level: f64,
    velocity: f64,

    // A held note: one wave of the soft sound and one of the loud.
    soft: Vec<f32>,
    loud: Vec<f32>,
    pitch: f64,
    attack: f64,
    release: f64,
    breath: f64,
    players: [Player; PLAYERS],
    count: usize,
    low: f64,

    // A struck one.
    rings: Vec<Ring>,
    hiss: f64,
    hiss_keep: f64,
    /// How much of the hiss's low end is kept out.
    hiss_high: f64,
    damped: f64,
}

impl Voice {
    fn new() -> Self {
        Voice {
            state: State::Silent,
            instrument: 0,
            serial: 0,
            pan: 0.0,
            gain: 1.0,
            touch: None,
            key: 0,
            down: false,
            age: 0.0,
            level: 0.0,
            velocity: 0.0,
            soft: vec![0.0; TABLE],
            loud: vec![0.0; TABLE],
            pitch: 0.0,
            attack: 0.01,
            release: 0.1,
            breath: 0.0,
            players: Default::default(),
            count: 1,
            low: 0.0,
            rings: Vec::with_capacity(MODES),
            hiss: 0.0,
            hiss_keep: 0.0,
            hiss_high: 0.0,
            damped: 1.0,
        }
    }
}

// ANCHOR: wave
/// One turn of a wave with these harmonics, as loud on average as a sine of height 1.
fn draw(table: &mut [f32], strengths: &[f64; HARMONICS], below: usize) {
    table.fill(0.0);
    let power: f64 = strengths.iter().take(below).map(|a| a * a).sum();
    let scale = 1.0 / power.sqrt().max(1e-9);
    for (k, &strength) in strengths.iter().take(below).enumerate() {
        let n = (k + 1) as f64;
        if strength * scale < 2e-4 {
            continue;
        }
        // Each harmonic starts at its own place, or they would all peak at once. The same places
        // serve the soft wave and the loud, so that mixing the two never cancels.
        let start = n * n * 0.41;
        let (mut y, mut x) = (TAU * start / 7.0).sin_cos();
        let (sin, cos) = (TAU * n / TABLE as f64).sin_cos();
        let size = strength * scale;
        for sample in table.iter_mut() {
            *sample += (size * y) as f32;
            (x, y) = (x * cos - y * sin, x * sin + y * cos);
        }
    }
}
// ANCHOR_END: wave

/// Both waves at the same place, which is found only once.
fn read(soft: &[f32], loud: &[f32], phase: f64) -> (f64, f64) {
    let at = phase * TABLE as f64;
    let i = at as usize;
    let (first, next, share) = (i % TABLE, (i + 1) % TABLE, at - i as f64);
    let between = |table: &[f32]| {
        let a = f64::from(table[first]);
        a + (f64::from(table[next]) - a) * share
    };
    (between(soft), between(loud))
}

/// A tune made up for these pages: steps above the home note, and beats.
const TUNE: [(u8, f64); 12] = [
    (0, 1.0),
    (4, 0.5),
    (7, 0.5),
    (9, 1.5),
    (7, 0.5),
    (5, 1.0),
    (4, 0.5),
    (2, 0.5),
    (4, 1.0),
    (7, 1.0),
    (2, 1.0),
    (0, 2.0),
];
const LEAP: [(u8, f64); 8] = [
    (0, 0.5),
    (4, 0.5),
    (7, 0.5),
    (12, 0.5),
    (7, 0.5),
    (4, 0.5),
    (0, 0.5),
    (0, 0.5),
];
const LONG: [(u8, f64); 4] = [(0, 4.0), (5, 4.0), (7, 4.0), (0, 4.0)];

#[derive(Default)]
struct Phrase {
    which: usize,
    step: usize,
    /// Seconds until the next thing happens.
    wait: f64,
    sounding: Option<u8>,
}

/// Controls, by number.
pub const INSTRUMENT: usize = 0;
pub const TOUCH: usize = 1;
pub const SECTION: usize = 2;
pub const VIBRATO: usize = 3;
pub const NOISE: usize = 4;
pub const HALL: usize = 5;
pub const VOLUME: usize = 6;
pub const PLAYS: usize = 7;
/// 0 for a small room, 1 for a concert hall.
pub const ROOM: usize = 8;

/// A room: a moment before the first echo comes back, then echoes that blur into each other and
/// fade.
struct Room {
    /// Samples before the walls are heard.
    gap: usize,
    before: Delay,
    sides: [Reverb; 2],
    /// Seconds to fall 60 dB.
    decay: f64,
    /// How strong the echoes are, for the same setting of the slider.
    wet: f64,
}

impl Room {
    fn new(sample_rate: f64, gap: f64, size: f64, decay: f64, wet: f64) -> Self {
        let gap = (gap * sample_rate) as usize;
        Room {
            gap,
            before: Delay::new(gap + 1),
            sides: [
                Reverb::sized(sample_rate, size, 0.0),
                Reverb::sized(sample_rate, size, 1.3),
            ],
            decay,
            wet,
        }
    }

    // ANCHOR: room
    /// The echoes of this sound, on the left and on the right.
    fn advance(&mut self, sound: f64) -> (f64, f64) {
        let late = self.before.read(self.gap.saturating_sub(1) as f64);
        self.before.push(sound);
        let [left, right] = &mut self.sides;
        (
            self.wet * left.advance(late, self.decay),
            self.wet * right.advance(late, self.decay),
        )
    }
    // ANCHOR_END: room
}

pub struct Orchestra {
    sample_rate: f64,
    controls: Controls<9>,
    voices: Vec<Voice>,
    started: u64,
    /// The small room and the concert hall.
    rooms: [Room; 2],
    phrase: Phrase,
    noise: u32,
}

impl Orchestra {
    pub fn new(sample_rate: f64) -> Self {
        Self::with_voices(sample_rate, VOICES)
    }

    /// An orchestra that can sound this many notes at once.
    fn with_voices(sample_rate: f64, voices: usize) -> Self {
        Orchestra {
            sample_rate,
            controls: Controls::new([
                (0.0, (INSTRUMENTS - 1) as f64, 1.0),
                (0.0, 1.0, 0.5),
                (1.0, PLAYERS as f64, 1.0),
                (0.0, 1.0, 0.3),
                (0.0, 1.0, 0.3),
                (0.0, 1.0, 0.3),
                (0.0, 1.0, 0.5),
                (0.0, 3.0, 0.0),
                (0.0, 1.0, 0.0),
            ]),
            voices: (0..voices).map(|_| Voice::new()).collect(),
            started: 0,
            rooms: [
                Room::new(sample_rate, 0.004, 0.45, 0.6, 0.6),
                Room::new(sample_rate, 0.028, 1.7, 2.6, 0.9),
            ],
            phrase: Phrase::default(),
            noise: 0x2545_f491,
        }
    }

    /// Between 0 and 1.
    fn chance(noise: &mut u32) -> f64 {
        *noise ^= *noise << 13;
        *noise ^= *noise >> 17;
        *noise ^= *noise << 5;
        f64::from(*noise) / f64::from(u32::MAX)
    }

    /// The voice for a new note: the same key's, a silent one, or the quietest.
    fn free(&self, key: Option<u8>) -> usize {
        let same = self
            .voices
            .iter()
            .position(|v| v.state != State::Silent && Some(v.key) == key);
        let silent = self.voices.iter().position(|v| v.state == State::Silent);
        same.or(silent).unwrap_or_else(|| {
            let quiet = |v: &Voice| if v.down { v.level + 10.0 } else { v.level };
            (0..self.voices.len())
                .min_by(|&a, &b| quiet(&self.voices[a]).total_cmp(&quiet(&self.voices[b])))
                .unwrap_or(0)
        })
    }

    /// A key pressed, on the instrument the page has chosen.
    fn start(&mut self, key: u8, velocity: f64) {
        let number = self.controls.get(INSTRUMENT).round() as usize;
        let section = self.controls.get(SECTION).round() as usize;
        let i = self.free(Some(key));
        self.sound_note(i, number, section, key, velocity);
    }

    /// Starts `key` on instrument `number`, with `section` players, in voice `i`.
    fn sound_note(&mut self, i: usize, number: usize, section: usize, key: u8, velocity: f64) {
        let rate = self.sample_rate;
        let (source, lowest, highest) = instrument(number);
        // A key outside the instrument's range moves by octaves into it.
        let mut note = key;
        while note < lowest {
            note += 12;
        }
        while note > highest {
            note -= 12;
        }
        self.started += 1;
        let voice = &mut self.voices[i];
        let fresh = voice.state == State::Silent;
        voice.instrument = number;
        voice.serial = self.started;
        voice.pan = 0.0;
        voice.gain = 1.0;
        voice.touch = None;
        voice.key = key;
        voice.down = true;
        voice.age = 0.0;
        voice.velocity = velocity;
        voice.damped = 1.0;
        match source {
            Source::Held(Voicing { of, read }) => {
                let pitch = frequency(note);
                // Harmonics above what the sample rate holds would fold back as wrong pitches.
                // The detuned players and their vibrato need a little room of their own.
                let below = ((0.45 * rate / pitch) as usize).min(HARMONICS);
                let read = (i16::from(note) + read).clamp(0, 127) as u8;
                draw(&mut voice.soft, &harmonics(of, read, 0.0), below);
                draw(&mut voice.loud, &harmonics(of, read, 1.0), below);
                voice.state = State::Held;
                voice.pitch = pitch;
                voice.attack = f64::from(of.attack).max(0.012);
                voice.release = 0.06 + voice.attack;
                voice.breath = f64::from(of.noise).sqrt();
                voice.count = section;
                if fresh {
                    voice.level = 0.0;
                    voice.low = 0.0;
                }
                for (n, player) in voice.players.iter_mut().enumerate() {
                    let alone = section == 1;
                    let spread = |noise: &mut u32| 2.0 * Self::chance(noise) - 1.0;
                    *player = Player {
                        phase: Self::chance(&mut self.noise),
                        detune: if alone {
                            1.0
                        } else {
                            1.0 + 0.006 * spread(&mut self.noise)
                        },
                        wobble: Self::chance(&mut self.noise),
                        wobble_rate: 5.0 + 1.5 * Self::chance(&mut self.noise),
                        late: if alone {
                            0.0
                        } else {
                            0.05 * Self::chance(&mut self.noise)
                        },
                        // Evenly from one side of the section to the other.
                        pan: if alone {
                            0.0
                        } else {
                            n as f64 / (section.max(2) - 1) as f64 - 0.5
                        },
                    };
                }
            }
            Source::Struck(what) => {
                voice.state = State::Struck;
                voice.level = 1.0;
                strike(voice, what, note, velocity, rate);
            }
        }
    }

    fn stop(&mut self, key: u8) {
        for voice in &mut self.voices {
            if voice.down && voice.key == key {
                voice.down = false;
            }
        }
    }

    /// Plays the tune that has been chosen, an octave or so above the bottom of the range.
    fn play(&mut self) {
        let which = self.controls.get(PLAYS).round() as usize;
        if which != self.phrase.which {
            if let Some(key) = self.phrase.sounding.take() {
                self.stop(key);
            }
            self.phrase = Phrase {
                which,
                ..Phrase::default()
            };
        }
        if which == 0 {
            return;
        }
        self.phrase.wait -= 1.0 / self.sample_rate;
        if self.phrase.wait > 0.0 {
            return;
        }
        if let Some(key) = self.phrase.sounding.take() {
            // Let go a moment before the next note.
            self.stop(key);
            self.phrase.wait = 0.04;
            return;
        }
        let notes: &[(u8, f64)] = match which {
            1 => &TUNE,
            2 => &LEAP,
            _ => &LONG,
        };
        let (_, lowest, highest) = instrument(self.controls.get(INSTRUMENT).round() as usize);
        // Unpitched drums take any key; the rest start a little way up.
        let home = if highest - lowest > 60 && lowest == 0 {
            60
        } else {
            (lowest + (highest - lowest) / 3).min(highest.saturating_sub(12).max(lowest))
        };
        let (step, beats) = notes[self.phrase.step % notes.len()];
        self.phrase.step += 1;
        let key = home + step;
        self.start(key, 0.8);
        self.phrase.sounding = Some(key);
        self.phrase.wait = 0.45 * beats - 0.04;
    }

    fn sound(&mut self) -> (f64, f64) {
        self.play();
        let rate = self.sample_rate;
        let touch = self.controls.get(TOUCH);
        let vibrato = self.controls.get(VIBRATO);
        let breathing = self.controls.get(NOISE);
        let (mut left, mut right) = (0.0, 0.0);
        for voice in &mut self.voices {
            match voice.state {
                State::Silent => {}
                State::Held => {
                    voice.age += 1.0 / rate;
                    // Up in about the measured time, and away again when the key is let go.
                    let (wanted, seconds) = if voice.down {
                        (voice.velocity, voice.attack / 2.0)
                    } else {
                        (0.0, voice.release / 3.0)
                    };
                    voice.level += (wanted - voice.level) / (seconds * rate);
                    if !voice.down && voice.level < 1e-4 {
                        voice.state = State::Silent;
                        voice.level = 0.0;
                        continue;
                    }
                    // The upper harmonics arrive after the lower ones, as the player leans in.
                    let there = (voice.level / voice.velocity).min(1.0);
                    let hard = voice.touch.unwrap_or(touch * (0.5 + 0.5 * voice.velocity));
                    let bright = (hard * there * there).min(1.0);
                    // Vibrato comes in once the note has settled.
                    let depth = 0.012 * vibrato * ((voice.age - 0.2) * 2.5).clamp(0.0, 1.0);
                    let size = voice.level / (voice.count as f64).sqrt();
                    for player in &mut voice.players[..voice.count] {
                        player.wobble += player.wobble_rate / rate;
                        if player.wobble >= 1.0 {
                            player.wobble -= 1.0;
                        }
                        // Two parabolas make a wave near enough to a sine, for far less work.
                        let t = 2.0 * player.wobble - 1.0;
                        let wave = 4.0 * t * (1.0 - t.abs());
                        player.phase += voice.pitch * player.detune * (1.0 + depth * wave) / rate;
                        if player.phase >= 1.0 {
                            player.phase -= 1.0;
                        }
                        let joined = ((voice.age - player.late) * 40.0).clamp(0.0, 1.0);
                        let (soft, loud) = read(&voice.soft, &voice.loud, player.phase);
                        let swell = 1.0 + 4.0 * depth * wave;
                        let x = (soft + (loud - soft) * bright) * swell * joined * size;
                        let x = x * voice.gain;
                        left += x * (1.0 - player.pan) * (1.0 - voice.pan);
                        right += x * (1.0 + player.pan) * (1.0 + voice.pan);
                    }
                    // The breath or bow: noise with its very top and bottom taken off.
                    let white = 2.0 * Self::chance(&mut self.noise) - 1.0;
                    voice.low = flush(voice.low + (white - voice.low) * 0.3);
                    let air = 4.0 * breathing * voice.breath * voice.low * voice.level * voice.gain;
                    left += air * (1.0 - voice.pan);
                    right += air * (1.0 + voice.pan);
                }
                State::Struck => {
                    voice.age += 1.0 / rate;
                    let mut sum = 0.0;
                    for ring in &mut voice.rings {
                        let x = flush(ring.x * ring.cos - ring.y * ring.sin) * ring.keep;
                        let y = flush(ring.x * ring.sin + ring.y * ring.cos) * ring.keep;
                        (ring.x, ring.y) = (x, y);
                        sum += y;
                    }
                    if voice.hiss > 0.0 {
                        let white = 2.0 * Self::chance(&mut self.noise) - 1.0;
                        voice.low = flush(voice.low + (white - voice.low) * voice.hiss_high);
                        sum += voice.hiss * (white - voice.low);
                        voice.hiss = flush(voice.hiss * voice.hiss_keep);
                    }
                    voice.damped = flush(voice.damped);
                    // A vibraphone's felt comes down when the key is let go.
                    if voice.release < 1.0 && !voice.down {
                        voice.damped *= voice.release;
                    }
                    let x = sum * voice.damped;
                    // Roughly how loud it still is, to know when it is over and which to take.
                    voice.level = flush(voice.level + (x.abs() - voice.level) * 20.0 / rate);
                    if voice.age > 0.5 && voice.level < 2e-5 {
                        voice.state = State::Silent;
                        voice.level = 0.0;
                    }
                    let x = x * voice.gain;
                    left += x * (1.0 - voice.pan);
                    right += x * (1.0 + voice.pan);
                }
            }
        }
        let volume = self.controls.get(VOLUME);
        let (left, right) = (0.3 * volume * left, 0.3 * volume * right);
        let amount = self.controls.get(HALL);
        let room = &mut self.rooms[self.controls.get(ROOM).round() as usize];
        let (a, b) = room.advance(0.5 * (left + right));
        (left + amount * a, right + amount * b)
    }
}

/// Sets the ringing pitches of a stroke going.
fn strike(voice: &mut Voice, what: Struck, note: u8, velocity: f64, rate: f64) {
    let pitch = frequency(note);
    voice.rings.clear();
    voice.hiss = 0.0;
    voice.low = 0.0;
    // Only the vibraphone is damped by letting go; everything else rings on.
    voice.release = 1.0;
    let mut add = |hz: f64, size: f64, seconds: f64| {
        if hz < 0.45 * rate && voice.rings.len() < MODES {
            let (sin, cos) = (TAU * hz / rate).sin_cos();
            voice.rings.push(Ring {
                x: size,
                y: 0.0,
                cos,
                sin,
                keep: 10.0_f64.powf(-3.0 / (seconds.max(0.02) * rate)),
            });
        }
    };
    // A measured bar: the nearest note's modes, on this note's pitch.
    let mut bar = |bars: &[Bar]| {
        let nearest = bars.iter().min_by_key(|b| b.midi.abs_diff(note));
        for &Mode(times, size, seconds) in nearest.map_or(&[][..], |b| b.modes) {
            add(
                pitch * f64::from(times),
                f64::from(size),
                f64::from(seconds),
            );
        }
    };
    let mut hiss = (0.0, 0.1, 0.5);
    match what {
        Struck::Glockenspiel => bar(tables::BELLS),
        Struck::Xylophone => bar(tables::XYLOPHONE),
        Struck::Marimba => bar(tables::MARIMBA),
        Struck::Vibraphone => {
            bar(tables::VIBRAPHONE);
            voice.release = 10.0_f64.powf(-3.0 / (0.3 * rate));
        }
        Struck::Cymbal | Struck::Gong | Struck::Triangle | Struck::Tambourine => {
            let modes = match what {
                Struck::Cymbal => tables::CYMBAL,
                Struck::Gong => tables::GONG,
                Struck::Triangle => tables::TRIANGLE,
                _ => tables::TAMBOURINE,
            };
            for &Mode(hz, size, seconds) in modes {
                add(f64::from(hz), f64::from(size), f64::from(seconds).min(8.0));
            }
            hiss = match what {
                Struck::Cymbal => (1.2, 1.5, 0.7),
                Struck::Tambourine => (0.8, 0.35, 0.8),
                Struck::Gong => (0.15, 2.0, 0.05),
                _ => (0.0, 0.1, 0.5),
            };
        }
        // From here on, textbook shapes: no recording of these was measured.
        Struck::Timpani => {
            for (times, size, seconds) in [
                (0.63, 0.3, 0.12),
                (1.0, 1.0, 2.5),
                (1.5, 0.6, 2.0),
                (1.98, 0.4, 1.5),
                (2.44, 0.25, 1.0),
                (2.91, 0.15, 0.8),
            ] {
                add(pitch * times, size, seconds);
            }
            hiss = (0.3, 0.05, 0.1);
        }
        Struck::BassDrum => {
            for (times, size, seconds) in [
                (1.0, 1.0, 1.6),
                (1.59, 0.6, 0.8),
                (2.14, 0.35, 0.5),
                (2.3, 0.3, 0.4),
                (2.65, 0.2, 0.3),
            ] {
                add(48.0 * times, size, seconds);
            }
            hiss = (0.4, 0.08, 0.05);
        }
        Struck::Snare => {
            for (hz, size) in [(185.0, 0.7), (286.0, 0.35), (330.0, 0.5), (420.0, 0.2)] {
                add(hz, size, 0.16);
            }
            hiss = (1.4, 0.25, 0.35);
        }
        Struck::TubularBells => {
            // The tube's modes go as the squares of odd numbers; the note heard is not among
            // them, but is what the fourth to sixth suggest to the ear.
            for (odd, size, seconds) in [
                (5.0_f64, 0.25, 6.0),
                (7.0, 0.5, 5.0),
                (9.0, 1.0, 4.5),
                (11.0, 0.9, 3.5),
                (13.0, 0.7, 2.5),
                (15.0, 0.4, 1.6),
                (17.0, 0.25, 1.0),
            ] {
                add(pitch * 2.0 * odd * odd / 81.0, size, seconds);
            }
        }
        Struck::Pizzicato(of) => {
            let long = (1.2 * (110.0 / pitch).powf(0.4)).clamp(0.3, 1.8);
            for (k, size) in harmonics(of, note, 0.4).into_iter().take(20).enumerate() {
                let n = (k + 1) as f64;
                add(pitch * n, size / n.sqrt(), long / n);
            }
        }
        Struck::Celesta => {
            let long = (2.5 * (440.0 / pitch).sqrt()).clamp(0.4, 4.0);
            add(pitch, 1.0, long);
            add(pitch * 2.0, 0.12, long * 0.4);
            add(pitch * 3.0, 0.08, long * 0.25);
            add(pitch * 6.27, 0.15, 0.12);
        }
        Struck::Harp => {
            // A string plucked a third of the way along: every third harmonic is missing.
            let long = (4.0 * (220.0 / pitch).powf(0.6)).clamp(0.4, 9.0);
            for k in 1..=24 {
                let n = f64::from(k);
                let size = (n * std::f64::consts::PI / 3.0).sin().abs() / (n * n);
                add(pitch * n, size, long / n.powf(0.7));
            }
        }
    }
    // A harder stroke is louder, and brighter: the higher pitches grow the faster.
    let count = voice.rings.len().max(1) as f64;
    let power: f64 = voice.rings.iter().map(|r| r.x * r.x).sum();
    let scale = velocity / power.max(1e-9).sqrt();
    for (n, ring) in voice.rings.iter_mut().enumerate() {
        let size = ring.x * scale * velocity.powf(n as f64 / count);
        // A quarter turn apart at random-looking places, so that they do not all start together.
        let (sin, cos) = (TAU * (n * n) as f64 * 0.41 / 7.0).sin_cos();
        // Bars and strings start from rest; plates and drums are already a jumble.
        (ring.x, ring.y) = match what {
            Struck::Cymbal | Struck::Gong | Struck::Triangle | Struck::Tambourine => {
                (size * cos, size * sin)
            }
            _ => (size, 0.0),
        };
    }
    let (size, seconds, high) = hiss;
    voice.hiss = 0.3 * size * velocity * velocity;
    voice.hiss_keep = 10.0_f64.powf(-3.0 / (seconds * rate));
    voice.hiss_high = high;
}

impl Instrument for Orchestra {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 || note > 127 {
            return self.stop(note);
        }
        self.start(note, velocity.min(1.0));
    }

    fn note_off(&mut self, note: u8) {
        self.stop(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        let was = self.controls.get(INSTRUMENT);
        self.controls.set(control, value);
        // Another instrument picks up its own part: what was sounding is let go.
        if self.controls.get(INSTRUMENT) != was {
            for voice in &mut self.voices {
                voice.down = false;
            }
        }
    }

    fn advance(&mut self) -> f64 {
        let (left, right) = self.sound();
        0.5 * (left + right)
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        self.sound()
    }
}
