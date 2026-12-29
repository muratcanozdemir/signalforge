//! An amp with something plugged into it: a guitar, a keyboard, a recording or a test tone.

use std::f64::consts::TAU;

use crate::blackface::Blackface;
use crate::cabinet::{
    BASS_FOUR_TENS, Cabinet, EIGHT_TENS, FOUR_TENS, FOUR_TWELVES, Impulse, ONE_FIFTEEN, ONE_TWELVE,
    TWO_TWELVES, Voice,
};
use crate::chime::Chime;
use crate::deluxe::Deluxe;
use crate::gk::{Gk, Knobs};
use crate::guitar::Guitar;
use crate::head::{BASSMAN, Design, Head, JTM45, PLEXI};
use crate::instrument::{Controls, Instrument};
use crate::jc::{Chorus, Effect, Jc};
use crate::jcm::Jcm;
use crate::organ::Organ;
use crate::piano::Piano;
use crate::portaflex::Portaflex;
use crate::resample::Oversampler;
use crate::svt::Svt;

const VOLUME: usize = 0;
const TONE: usize = 1;
const SOURCE: usize = 2;
const INPUT: usize = 3;
const CABINET: usize = 4;
const OUTPUT: usize = 5;
const PITCH: usize = 6;
const BASS: usize = 7;
const MIDDLE: usize = 8;
const PRESENCE: usize = 9;
/// What the guitar plays by itself.
const PHRASE: usize = 10;
/// The solid-state head's boost knob and switches: lo cut, mid contour and hi boost, in a row.
/// Controls 11 to 14.
const BOOST: usize = 11;
/// The blackface's reverb, tremolo speed and intensity, in a row: controls 15 to 17.
const SPRING: usize = 15;
const MASTER: usize = 18;
/// The JC-120's switch: off, vibrato or chorus. Its vibrato takes the tremolo's two knobs.
const EFFECT: usize = 19;
const INTENSITY: usize = 17;

pub const GUITAR: usize = 0;
pub const PIANO: usize = 1;
pub const ORGAN: usize = 2;
pub const RECORDING: usize = 3;
pub const TONE_SOURCE: usize = 4;
pub const BASS_GUITAR: usize = 5;

/// How much faster than the sound the amp runs. Less than the pedal: a whole amp costs more.
pub(crate) const TIMES: usize = 2;
/// The longest recording kept, in seconds.
const LONGEST: f64 = 60.0;

/// Which amp is in the rig.
pub enum Amp {
    Deluxe(Box<Deluxe>),
    Head(Box<Head>),
    Chime(Box<Chime>),
    Portaflex(Box<Portaflex>),
    Svt(Box<Svt>),
    Gk(Box<Gk>),
    Blackface(Box<Blackface>),
    Jcm(Box<Jcm>),
    Jc(Box<Jc>),
}

impl Amp {
    /// Every amp with its speaker, running at `TIMES` the sound's rate, in the order of the pages.
    pub(crate) fn all(sample_rate: f64) -> [(Amp, Cabinet); 11] {
        let fast = sample_rate * TIMES as f64;
        let head = |design| Amp::Head(Box::new(Head::new(design, fast)));
        [
            (Amp::Deluxe(Box::new(Deluxe::new(fast))), ONE_TWELVE),
            (head(BASSMAN), FOUR_TENS),
            (head(JTM45), FOUR_TWELVES),
            (head(PLEXI), FOUR_TWELVES),
            (Amp::Chime(Box::new(Chime::new(fast))), TWO_TWELVES),
            (Amp::Portaflex(Box::new(Portaflex::new(fast))), ONE_FIFTEEN),
            (Amp::Svt(Box::new(Svt::new(fast))), EIGHT_TENS),
            (Amp::Gk(Box::new(Gk::new(fast))), BASS_FOUR_TENS),
            (Amp::Blackface(Box::new(Blackface::new(fast))), ONE_TWELVE),
            (Amp::Jcm(Box::new(Jcm::new(fast))), FOUR_TWELVES),
            (Amp::Jc(Box::new(Jc::new(fast))), TWO_TWELVES),
        ]
        .map(|(amp, voice)| (amp, Cabinet::new(voice, sample_rate)))
    }

    /// Volume, treble, bass, middle and presence, as far as the amp has them.
    pub(crate) fn set(&mut self, [volume, treble, bass, middle, presence]: [f64; 5]) {
        match self {
            Amp::Deluxe(amp) => amp.set(volume, treble),
            Amp::Jc(amp) => amp.set(volume, treble, bass, middle),
            // Here "volume" is how hard the preamp is driven.
            Amp::Jcm(amp) => amp.set(volume, treble, bass, middle, presence),
            // Its middle is a fixed resistor, and it has no presence.
            Amp::Blackface(amp) => amp.set(volume, treble, bass),
            Amp::Head(amp) => amp.set(volume, treble, bass, middle, presence),
            // The knob that is presence elsewhere is "cut" here.
            Amp::Chime(amp) => amp.set(volume, treble, bass, presence),
            Amp::Portaflex(amp) => amp.set(volume, treble, bass),
            Amp::Svt(amp) => amp.set(volume, treble, bass, middle),
            // Its two middle bands take the places of middle and presence.
            Amp::Gk(amp) => amp.set(Knobs {
                volume,
                treble,
                bass,
                lo_mid: middle,
                hi_mid: presence,
                ..amp.knobs
            }),
        }
    }

    /// The boost control and the three voicing switches, for the one amp that has them.
    pub(crate) fn set_voicing(&mut self, [boost, lo_cut, contour, hi_boost]: [f64; 4]) {
        // The same switch is the JC-120's "bright".
        if let Amp::Jc(amp) = self {
            amp.set_bright(hi_boost >= 0.5);
        }
        if let Amp::Gk(amp) = self {
            amp.set(Knobs {
                boost,
                lo_cut: lo_cut >= 0.5,
                contour: contour >= 0.5,
                hi_boost: hi_boost >= 0.5,
                ..amp.knobs
            });
        }
    }

    /// Reverb, tremolo speed and tremolo intensity, likewise.
    pub(crate) fn set_effects(&mut self, [reverb, speed, intensity]: [f64; 3]) {
        if let Amp::Blackface(amp) = self {
            amp.set_effects(reverb, speed, intensity);
        }
    }

    /// The master volume, for the amp that has one.
    pub(crate) fn set_master(&mut self, master: f64) {
        if let Amp::Jcm(amp) = self {
            amp.set_master(master);
        }
    }

    pub(crate) fn advance(&mut self, volts: f64) -> f64 {
        match self {
            Amp::Deluxe(amp) => amp.advance(volts),
            Amp::Jc(amp) => amp.advance(volts),
            Amp::Jcm(amp) => amp.advance(volts),
            Amp::Blackface(amp) => amp.advance(volts),
            Amp::Head(amp) => amp.advance(volts),
            Amp::Chime(amp) => amp.advance(volts),
            Amp::Portaflex(amp) => amp.advance(volts),
            Amp::Svt(amp) => amp.advance(volts),
            Amp::Gk(amp) => amp.advance(volts),
        }
    }
}

/// A recording of the player's own, played round and round.
#[derive(Default)]
pub(crate) struct Recording {
    samples: Vec<f32>,
    at: usize,
}

impl Recording {
    /// Empties it and makes room for `samples`, to be filled by the caller.
    pub(crate) fn room(&mut self, samples: usize, sample_rate: f64) -> &mut [f32] {
        let samples = samples.min((LONGEST * sample_rate) as usize);
        self.samples = vec![0.0; samples];
        self.at = 0;
        &mut self.samples
    }

    pub(crate) fn advance(&mut self) -> f64 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let x = f64::from(self.samples[self.at % self.samples.len()]);
        self.at = (self.at + 1) % self.samples.len();
        if x.is_finite() {
            x.clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }
}

pub struct Rig {
    sample_rate: f64,
    controls: Controls<20>,
    guitar: Guitar,
    bass_guitar: Guitar,
    piano: Piano,
    organ: Organ,
    recording: Recording,
    phase: f64,
    over: Oversampler,
    amp: Amp,
    cabinet: Cabinet,
    /// Comes after the speaker here: a delay gives the same result on either side of it.
    chorus: Option<Box<Chorus>>,
    /// A measured response of the player's own, which takes the cabinet's place.
    impulse: Impulse,
}

impl Rig {
    pub fn deluxe(sample_rate: f64) -> Self {
        let amp = Amp::Deluxe(Box::new(Deluxe::new(sample_rate * TIMES as f64)));
        Rig::new(sample_rate, amp, ONE_TWELVE)
    }

    fn head(sample_rate: f64, design: Design, voice: Voice) -> Self {
        let amp = Amp::Head(Box::new(Head::new(design, sample_rate * TIMES as f64)));
        Rig::new(sample_rate, amp, voice)
    }

    pub fn bassman(sample_rate: f64) -> Self {
        Rig::head(sample_rate, BASSMAN, FOUR_TENS)
    }

    /// The bass amp, with a bass guitar plugged in.
    pub fn portaflex(sample_rate: f64) -> Self {
        let amp = Amp::Portaflex(Box::new(Portaflex::new(sample_rate * TIMES as f64)));
        let mut rig = Rig::new(sample_rate, amp, ONE_FIFTEEN);
        rig.controls.set(SOURCE, BASS_GUITAR as f64);
        rig
    }

    /// The big bass head, with a bass guitar plugged in.
    pub fn svt(sample_rate: f64) -> Self {
        let amp = Amp::Svt(Box::new(Svt::new(sample_rate * TIMES as f64)));
        let mut rig = Rig::new(sample_rate, amp, EIGHT_TENS);
        rig.controls.set(SOURCE, BASS_GUITAR as f64);
        rig
    }

    /// The solid-state bass head, with a bass guitar plugged in and every tone control flat.
    pub fn gk(sample_rate: f64) -> Self {
        let amp = Amp::Gk(Box::new(Gk::new(sample_rate * TIMES as f64)));
        let mut rig = Rig::new(sample_rate, amp, BASS_FOUR_TENS);
        rig.controls.set(SOURCE, BASS_GUITAR as f64);
        rig.set(PRESENCE, 0.5);
        rig
    }

    pub fn blackface(sample_rate: f64) -> Self {
        let amp = Amp::Blackface(Box::new(Blackface::new(sample_rate * TIMES as f64)));
        Rig::new(sample_rate, amp, ONE_TWELVE)
    }

    pub fn jcm(sample_rate: f64) -> Self {
        let amp = Amp::Jcm(Box::new(Jcm::new(sample_rate * TIMES as f64)));
        let mut rig = Rig::new(sample_rate, amp, FOUR_TWELVES);
        rig.set(VOLUME, 0.6);
        rig
    }

    /// The solid-state clean combo, with its chorus.
    pub fn jc(sample_rate: f64) -> Self {
        let amp = Amp::Jc(Box::new(Jc::new(sample_rate * TIMES as f64)));
        let mut rig = Rig::new(sample_rate, amp, TWO_TWELVES);
        rig.chorus = Some(Box::new(Chorus::new(sample_rate)));
        rig.set(VOLUME, 0.35);
        rig
    }

    pub fn chime(sample_rate: f64) -> Self {
        let amp = Amp::Chime(Box::new(Chime::new(sample_rate * TIMES as f64)));
        Rig::new(sample_rate, amp, TWO_TWELVES)
    }

    pub fn jtm45(sample_rate: f64) -> Self {
        Rig::head(sample_rate, JTM45, FOUR_TWELVES)
    }

    pub fn plexi(sample_rate: f64) -> Self {
        Rig::head(sample_rate, PLEXI, FOUR_TWELVES)
    }

    fn new(sample_rate: f64, amp: Amp, voice: Voice) -> Self {
        let mut rig = Rig {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 0.4),                // amp volume
                (0.0, 1.0, 0.6),                // amp tone
                (0.0, BASS_GUITAR as f64, 0.0), // source
                (0.0, 2.0, 0.5),                // level into the jack, volts at full scale
                (0.0, 1.0, 1.0),                // cabinet in
                (0.0, 1.0, 0.5),                // room level
                (40.0, 2000.0, 220.0),          // test tone pitch, Hz
                (0.0, 1.0, 0.5),                // bass, where the amp has it
                (0.0, 1.0, 0.5),                // middle
                (0.0, 1.0, 0.3),                // presence
                (0.0, 3.0, 0.0),                // phrase
                (0.0, 1.0, 0.4),                // boost
                (0.0, 1.0, 0.0),                // lo cut
                (0.0, 1.0, 0.0),                // mid contour
                (0.0, 1.0, 0.0),                // hi boost
                (0.0, 1.0, 0.3),                // reverb
                (0.0, 1.0, 0.5),                // tremolo speed
                (0.0, 1.0, 0.0),                // tremolo intensity
                (0.0, 1.0, 0.25),               // master
                (0.0, 2.0, 2.0),                // JC-120 effect
            ]),
            guitar: Guitar::new(sample_rate),
            bass_guitar: Guitar::bass(sample_rate),
            piano: Piano::new(sample_rate),
            organ: Organ::new(sample_rate),
            recording: Recording::default(),
            phase: 0.0,
            over: Oversampler::new(TIMES),
            amp,
            cabinet: Cabinet::new(voice, sample_rate),
            chorus: None,
            impulse: Impulse::new(sample_rate),
        };
        rig.turn_knobs();
        rig
    }

    fn turn_knobs(&mut self) {
        let knobs = [VOLUME, TONE, BASS, MIDDLE, PRESENCE].map(|c| self.controls.get(c));
        self.amp.set(knobs);
        let voicing = std::array::from_fn(|i| self.controls.get(BOOST + i));
        self.amp.set_voicing(voicing);
        let effects = std::array::from_fn(|i| self.controls.get(SPRING + i));
        self.amp.set_effects(effects);
        self.amp.set_master(self.controls.get(MASTER));
        let effect = match self.controls.get(EFFECT).round() as usize {
            0 => Effect::Off,
            1 => Effect::Vibrato,
            _ => Effect::Chorus,
        };
        if let Some(chorus) = &mut self.chorus {
            chorus.effect = effect;
            chorus.speed = self.controls.get(SPRING + 1);
            chorus.depth = self.controls.get(INTENSITY);
        }
    }

    fn source(&self) -> usize {
        self.controls.get(SOURCE).round() as usize
    }

    fn keyboard(&mut self) -> Option<&mut dyn Instrument> {
        match self.source() {
            GUITAR => Some(&mut self.guitar),
            PIANO => Some(&mut self.piano),
            ORGAN => Some(&mut self.organ),
            BASS_GUITAR => Some(&mut self.bass_guitar),
            _ => None,
        }
    }

    fn dry(&mut self) -> f64 {
        match self.source() {
            RECORDING => self.recording.advance(),
            TONE_SOURCE => {
                self.phase = (self.phase + self.controls.get(PITCH) / self.sample_rate).fract();
                (TAU * self.phase).sin()
            }
            _ => self.keyboard().map_or(0.0, Instrument::advance),
        }
    }
}

impl Instrument for Rig {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if let Some(source) = self.keyboard() {
            source.note_on(note, velocity);
        }
    }

    fn note_off(&mut self, note: u8) {
        // Whichever was playing when the key went down.
        self.guitar.note_off(note);
        self.bass_guitar.note_off(note);
        self.piano.note_off(note);
        self.organ.note_off(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        if control == PHRASE {
            self.guitar.set(crate::guitar::PHRASE, value);
            self.bass_guitar.set(crate::guitar::PHRASE, value);
        }
        // Only knobs that are inside the amp: each turn costs some arithmetic.
        if matches!(
            control,
            VOLUME | TONE | BASS | MIDDLE | PRESENCE | BOOST..=EFFECT
        ) {
            self.turn_knobs();
        }
    }

    fn recording(&mut self, samples: usize) -> &mut [f32] {
        self.recording.room(samples, self.sample_rate)
    }

    fn impulse(&mut self, samples: usize) -> &mut [f32] {
        self.impulse.room(samples)
    }

    fn advance(&mut self) -> f64 {
        let volts = self.controls.get(INPUT) * self.dry();
        let amp = &mut self.amp;
        let mut out = self.over.advance(volts, |v| amp.advance(v));
        if self.controls.get(CABINET) >= 0.5 {
            out = match self.impulse.advance(out) {
                Some(measured) => measured,
                None => self.cabinet.advance(out),
            };
        }
        self.controls.get(OUTPUT) * out
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        let out = self.advance();
        match &mut self.chorus {
            Some(chorus) => chorus.advance(out),
            None => (out, out),
        }
    }
}
