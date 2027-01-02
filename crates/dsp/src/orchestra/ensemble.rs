//! Many players at once, and a conductor who reads the score and beats the time.

use std::collections::VecDeque;

use super::{INSTRUMENTS, Orchestra, State, score};
use crate::instrument::{Controls, Instrument};

pub use score::{PIECES, Part, Piece};

/// Notes that can sound at once.
const VOICES: usize = 80;
/// Samples between one player starting a note and the next. Drawing a note's wave takes a
/// moment, and a whole orchestra never starts quite together anyway.
const APART: u32 = 96;

/// One note of a part, in the score's units from the start.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub at: f64,
    pub long: f64,
    pub midi: u8,
    pub force: f64,
}

// ANCHOR: read
/// The notes of a line, and how long it lasts. `None` if any of it cannot be read.
pub fn read(line: &[&str], up: i8) -> Option<(Vec<Note>, f64)> {
    let mut notes = Vec::new();
    let mut at = 0.0;
    let mut force = 0.6;
    for word in line.iter().flat_map(|phrase| phrase.split_whitespace()) {
        if word == "|" {
            continue;
        }
        if let Some(value) = word.strip_prefix('@') {
            force = value.parse().ok()?;
            continue;
        }
        let (what, long) = match word.split_once(':') {
            Some((what, long)) => (what, long.parse::<f64>().ok()?),
            None => (word, 1.0),
        };
        if what != "r" {
            let chord = what.strip_prefix('[').and_then(|w| w.strip_suffix(']'));
            for name in chord.unwrap_or(what).split(',') {
                notes.push(Note {
                    at,
                    long,
                    midi: pitch(name)?.checked_add_signed(up)?,
                    force,
                });
            }
        }
        at += long;
    }
    Some((notes, at))
}
// ANCHOR_END: read

/// The MIDI number of a name such as `C#4`, middle C being 60.
fn pitch(name: &str) -> Option<u8> {
    let mut letters = name.chars();
    let step = match letters.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = letters.as_str();
    let (sharp, octave) = match rest.strip_prefix('#') {
        Some(octave) => (1, octave),
        None => (0, rest),
    };
    let octave: u8 = octave.parse().ok().filter(|&o| o <= 8)?;
    Some(12 * (octave + 1) + step + sharp)
}

/// The family an instrument belongs to: woodwinds, brass, strings or percussion.
pub fn family(instrument: usize) -> usize {
    match instrument {
        0..=7 => 0,
        8..=11 => 1,
        12..=16 | 30 | 31 => 2,
        _ => 3,
    }
}

/// A part ready to be played.
struct Desk {
    notes: Vec<Note>,
    next: usize,
}

/// A note that is sounding, to be let go when its time is up.
#[derive(Clone, Copy)]
struct Sounding {
    voice: usize,
    serial: u64,
    until: f64,
}

/// Controls, by number.
pub const PIECE: usize = 0;
/// Four controls from here: how loud each family is.
pub const FAMILIES: usize = 1;
pub const HALL: usize = 5;
pub const VOLUME: usize = 6;
pub const SPEED: usize = 7;
/// 0 for a small room, 1 for a concert hall.
pub const ROOM: usize = 8;

pub struct Ensemble {
    sample_rate: f64,
    controls: Controls<9>,
    orchestra: Orchestra,
    /// Every piece, read once at the start so that playing never allocates.
    scores: Vec<(Vec<Desk>, f64)>,
    piece: usize,
    /// Where in the piece, in its units.
    now: f64,
    waiting: VecDeque<(usize, Note)>,
    sounding: Vec<Sounding>,
    since: u32,
    stage: [f32; INSTRUMENTS],
}

impl Ensemble {
    pub fn new(sample_rate: f64) -> Self {
        let scores = PIECES
            .iter()
            .map(|piece| {
                let mut length = 0.0_f64;
                let desks = piece
                    .parts
                    .iter()
                    .map(|part| {
                        let (notes, long) = read(part.line, part.up).unwrap_or_default();
                        length = length.max(long);
                        Desk { notes, next: 0 }
                    })
                    .collect();
                (desks, length)
            })
            .collect();
        let mut orchestra = Orchestra::with_voices(sample_rate, VOICES);
        orchestra.set(super::VIBRATO, 0.35);
        orchestra.set(super::NOISE, 0.25);
        Ensemble {
            sample_rate,
            controls: Controls::new([
                (0.0, PIECES.len() as f64, 0.0),
                (0.0, 1.0, 0.8),
                (0.0, 1.0, 0.8),
                (0.0, 1.0, 0.8),
                (0.0, 1.0, 0.8),
                (0.0, 1.0, 0.4),
                (0.0, 1.0, 0.6),
                (0.5, 1.5, 1.0),
                (0.0, 1.0, 0.0),
            ]),
            orchestra,
            scores,
            piece: 0,
            now: 0.0,
            waiting: VecDeque::with_capacity(512),
            sounding: Vec::with_capacity(512),
            since: 0,
            stage: [0.0; INSTRUMENTS],
        }
    }

    fn rewind(&mut self) {
        self.now = 0.0;
        self.waiting.clear();
        self.sounding.clear();
        for (desks, _) in &mut self.scores {
            for desk in desks {
                desk.next = 0;
            }
        }
    }

    fn conduct(&mut self) {
        let chosen = self.controls.get(PIECE).round() as usize;
        if chosen != self.piece {
            self.piece = chosen;
            self.rewind();
            for voice in &mut self.orchestra.voices {
                voice.down = false;
            }
        }
        let Some(piece) = chosen.checked_sub(1).and_then(|i| PIECES.get(i)) else {
            return;
        };
        let (desks, length) = &mut self.scores[chosen - 1];
        let (from, to) = piece.speed;
        let speed = from + (to - from) * (self.now / *length).min(1.0);
        self.now += self.controls.get(SPEED) * speed / (60.0 * self.sample_rate);

        for (number, desk) in desks.iter_mut().enumerate() {
            while let Some(&note) = desk.notes.get(desk.next).filter(|n| n.at <= self.now) {
                if self.waiting.len() < self.waiting.capacity() {
                    self.waiting.push_back((number, note));
                }
                desk.next += 1;
            }
        }

        self.since += 1;
        if self.since >= APART
            && let Some((number, note)) = self.waiting.pop_front()
        {
            self.since = 0;
            let part = &piece.parts[number];
            // A held note gets a voice of its own: the same note in another part is another
            // player. A drum or a bell struck again is the same drum, and takes its own voice back.
            let struck = family(part.instrument) == 3;
            let again = self.orchestra.voices.iter().position(|v| {
                struck
                    && v.state != State::Silent
                    && v.instrument == part.instrument
                    && v.key == note.midi
            });
            let i = again.unwrap_or_else(|| self.orchestra.free(None));
            self.orchestra
                .sound_note(i, part.instrument, part.players, note.midi, note.force);
            let voice = &mut self.orchestra.voices[i];
            voice.pan = part.pan;
            voice.touch = Some(note.force);
            if self.sounding.len() < self.sounding.capacity() {
                self.sounding.push(Sounding {
                    voice: i,
                    serial: voice.serial,
                    until: note.at + note.long * piece.hold,
                });
            }
        }

        let (now, voices) = (self.now, &mut self.orchestra.voices);
        self.sounding.retain(|s| {
            let over = now >= s.until;
            if over && voices[s.voice].serial == s.serial {
                voices[s.voice].down = false;
            }
            !over
        });

        // A breath after the end, and round again.
        if self.now > *length + 12.0 {
            self.rewind();
        }
    }
}

impl Instrument for Ensemble {
    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        self.orchestra.set(super::ROOM, self.controls.get(ROOM));
        self.orchestra.set(super::HALL, self.controls.get(HALL));
        // Many players are louder than one: the whole is held back to leave them room.
        self.orchestra
            .set(super::VOLUME, 0.45 * self.controls.get(VOLUME));
    }

    fn advance(&mut self) -> f64 {
        let (left, right) = self.advance_stereo();
        0.5 * (left + right)
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        self.conduct();
        for voice in &mut self.orchestra.voices {
            if voice.state != State::Silent {
                voice.gain = self.controls.get(FAMILIES + family(voice.instrument));
            }
        }
        let (left, right) = self.orchestra.sound();
        let level = self
            .piece
            .checked_sub(1)
            .and_then(|i| PIECES.get(i))
            .map_or(1.0, |piece| piece.level);
        (level * left, level * right)
    }

    fn stage(&mut self) -> &[f32] {
        self.stage = [0.0; INSTRUMENTS];
        for voice in &self.orchestra.voices {
            // A plucked string is still the cello's or the bass's own player.
            let seat = match voice.instrument {
                30 => 14,
                31 => 15,
                other => other,
            };
            if voice.state != State::Silent {
                let level = (voice.level * voice.gain) as f32;
                self.stage[seat] = self.stage[seat].max(level);
            }
        }
        &self.stage
    }
}
