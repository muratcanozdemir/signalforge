//! Everything in one line: an instrument, the overdrive pedal, an amp with its speaker, and the
//! effects after it.

use crate::bass::Bass;
use crate::cabinet::{Cabinet, Impulse};
use crate::chorus::Chorus;
use crate::fx::{Echo, Reverb, Tremolo};
use crate::guitar::Guitar;
use crate::instrument::{Controls, Instrument};
use crate::leslie::Leslie;
use crate::organ::Organ;
use crate::overdrive::Pedal;
use crate::pad::Pad;
use crate::piano::Piano;
use crate::resample::Oversampler;
use crate::rig::{Amp, Recording, TIMES};
use crate::stomp::{Fuzz, Phaser, Wah};
use crate::tape::{Compressor, TapeEcho};
use crate::voice::Voice;

// ANCHOR: controls
pub const SOURCE: usize = 0;
pub const INPUT: usize = 1;
pub const PEDAL: usize = 2;
pub const DRIVE: usize = 3;
pub const PEDAL_TONE: usize = 4;
pub const PEDAL_LEVEL: usize = 5;
pub const AMP: usize = 6;
pub const VOLUME: usize = 7;
pub const TREBLE: usize = 8;
pub const BASS: usize = 9;
pub const MIDDLE: usize = 10;
pub const PRESENCE: usize = 11;
pub const SPEAKER: usize = 12;
pub const CHORUS: usize = 13;
pub const ROTARY: usize = 14;
pub const TREMOLO: usize = 15;
pub const TREMOLO_HZ: usize = 16;
pub const ECHO: usize = 17;
pub const ECHO_SECONDS: usize = 18;
pub const ECHO_REPEATS: usize = 19;
pub const REVERB: usize = 20;
pub const REVERB_SECONDS: usize = 21;
pub const LEVEL: usize = 22;
/// What the guitar plays by itself: 0 for only the keys.
pub const PHRASE: usize = 23;
pub const WAH: usize = 24;
pub const TREADLE: usize = 25;
pub const WAH_ROCK: usize = 26;
pub const FUZZ: usize = 27;
pub const FUZZ_AMOUNT: usize = 28;
pub const FUZZ_LEVEL: usize = 29;
pub const PHASER: usize = 30;
pub const PHASER_SPEED: usize = 31;
pub const COMPRESSOR: usize = 32;
pub const SENSITIVITY: usize = 33;
/// Which echo: 0 for a clean digital one, 1 for tape.
pub const ECHO_KIND: usize = 34;
/// How many controls there are.
pub const CONTROLS: usize = 35;

/// Each control's lowest, highest and starting value.
pub const RANGES: [(f64, f64, f64); CONTROLS] = [
    (0.0, 7.0, 0.0),   // instrument
    (0.0, 2.0, 0.5),   // into the chain, volts at full scale
    (0.0, 1.0, 0.0),   // pedal in
    (0.0, 1.0, 0.5),   // drive
    (0.0, 1.0, 0.5),   // pedal tone
    (0.0, 1.0, 0.5),   // pedal level
    (0.0, 11.0, 1.0),  // amp: none, then the eleven
    (0.0, 1.0, 0.4),   // amp volume
    (0.0, 1.0, 0.6),   // treble, or the only tone knob
    (0.0, 1.0, 0.5),   // bass
    (0.0, 1.0, 0.5),   // middle
    (0.0, 1.0, 0.3),   // presence, or "cut"
    (0.0, 1.0, 1.0),   // speaker in
    (0.0, 2.0, 0.0),   // chorus: off, I, II
    (0.0, 2.0, 0.0),   // rotating speaker: off, slow, fast
    (0.0, 1.0, 0.0),   // tremolo depth
    (1.0, 12.0, 5.0),  // tremolo speed, Hz
    (0.0, 1.0, 0.0),   // echo level
    (0.05, 1.0, 0.35), // echo time, seconds
    (0.0, 0.9, 0.35),  // echo repeats
    (0.0, 1.0, 0.0),   // reverb level
    (0.3, 4.0, 1.5),   // reverb time, seconds
    (0.0, 1.0, 0.5),   // room level
    (0.0, 3.0, 0.0),   // guitar phrase
    (0.0, 1.0, 0.0),   // wah in
    (0.0, 1.0, 0.5),   // wah treadle
    (0.0, 5.0, 0.0),   // wah rocked by itself, times a second
    (0.0, 1.0, 0.0),   // fuzz in
    (0.0, 1.0, 0.8),   // fuzz
    (0.0, 1.0, 0.5),   // fuzz level
    (0.0, 1.0, 0.0),   // phaser in
    (0.05, 8.0, 0.8),  // phaser speed, Hz
    (0.0, 1.0, 0.0),   // compressor in
    (0.0, 1.0, 0.5),   // compressor sensitivity
    (0.0, 1.0, 0.0),   // echo: digital or tape
];
// ANCHOR_END: controls

pub const GUITAR: usize = 0;
pub const PIANO: usize = 1;
pub const ORGAN: usize = 2;
pub const SYNTH_BASS: usize = 3;
pub const PAD: usize = 4;
pub const RECORDING: usize = 5;
pub const BASS_GUITAR: usize = 6;
pub const VOICE: usize = 7;

pub struct Chain {
    sample_rate: f64,
    controls: Controls<CONTROLS>,
    guitar: Guitar,
    bass_guitar: Guitar,
    piano: Piano,
    organ: Organ,
    bass: Bass,
    pad: Pad,
    voice: Voice,
    recording: Recording,
    pedal: Pedal,
    compressor: Compressor,
    wah: Wah,
    fuzz: Fuzz,
    phaser: Phaser,
    over: Oversampler,
    /// All eleven, built at the start: building one takes too long to do while sound is playing.
    amps: [(Amp, Cabinet); 11],
    /// A measured response of the player's own, used in place of whichever cabinet it is.
    impulse: Impulse,
    chorus: Chorus,
    rotary: Leslie,
    tremolo: Tremolo,
    echo: [Echo; 2],
    tape: [TapeEcho; 2],
    reverb: [Reverb; 2],
}

impl Chain {
    pub fn new(sample_rate: f64) -> Self {
        let mut organ = Organ::new(sample_rate);
        let mut pad = Pad::new(sample_rate);
        // The chain has its own chorus and rotating speaker.
        organ.set(crate::organ::SPEED, 0.0);
        pad.set(crate::pad::CHORUS, 0.0);
        let echo = || Echo::new(sample_rate, RANGES[ECHO_SECONDS].2);
        let tape = || TapeEcho::new(sample_rate, RANGES[ECHO_SECONDS].2);
        let mut chain = Chain {
            sample_rate,
            controls: Controls::new(RANGES),
            guitar: Guitar::new(sample_rate),
            bass_guitar: Guitar::bass(sample_rate),
            piano: Piano::new(sample_rate),
            organ,
            bass: Bass::new(sample_rate),
            pad,
            voice: Voice::new(sample_rate),
            recording: Recording::default(),
            pedal: Pedal::new(sample_rate),
            compressor: Compressor::new(sample_rate),
            wah: Wah::default(),
            fuzz: Fuzz::new(sample_rate),
            phaser: Phaser::new(sample_rate),
            over: Oversampler::new(TIMES),
            amps: Amp::all(sample_rate),
            impulse: Impulse::new(sample_rate),
            chorus: Chorus::new(sample_rate),
            rotary: Leslie::new(sample_rate),
            tremolo: Tremolo::default(),
            echo: [echo(), echo()],
            tape: [tape(), tape()],
            reverb: [Reverb::new(sample_rate, 0.0), Reverb::new(sample_rate, 1.3)],
        };
        chain.turn_knobs();
        chain.fuzz.set(RANGES[FUZZ_AMOUNT].2);
        chain
    }

    fn selected(&self, control: usize) -> usize {
        self.controls.get(control).round() as usize
    }

    /// Passes the pedal's and the chosen amp's knobs on. Each turn costs some arithmetic.
    fn turn_knobs(&mut self) {
        let c = self.controls;
        self.pedal.set(c.get(DRIVE), c.get(PEDAL_TONE));
        let amp = self.selected(AMP);
        if let Some((amp, _)) = amp.checked_sub(1).and_then(|i| self.amps.get_mut(i)) {
            amp.set([VOLUME, TREBLE, BASS, MIDDLE, PRESENCE].map(|i| c.get(i)));
        }
    }

    fn keyboard(&mut self) -> Option<&mut dyn Instrument> {
        match self.selected(SOURCE) {
            GUITAR => Some(&mut self.guitar),
            PIANO => Some(&mut self.piano),
            ORGAN => Some(&mut self.organ),
            SYNTH_BASS => Some(&mut self.bass),
            PAD => Some(&mut self.pad),
            BASS_GUITAR => Some(&mut self.bass_guitar),
            VOICE => Some(&mut self.voice),
            _ => None,
        }
    }
}

impl Instrument for Chain {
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
        self.bass.note_off(note);
        self.pad.note_off(note);
        self.voice.note_off(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        if control == PHRASE {
            self.guitar.set(crate::guitar::PHRASE, value);
            self.bass_guitar.set(crate::guitar::PHRASE, value);
        }
        if (DRIVE..=PRESENCE).contains(&control) {
            self.turn_knobs();
        }
        if control == FUZZ_AMOUNT {
            self.fuzz.set(self.controls.get(FUZZ_AMOUNT));
        }
    }

    fn recording(&mut self, samples: usize) -> &mut [f32] {
        self.recording.room(samples, self.sample_rate)
    }

    fn impulse(&mut self, samples: usize) -> &mut [f32] {
        self.impulse.room(samples)
    }

    fn advance(&mut self) -> f64 {
        let (left, right) = self.advance_stereo();
        0.5 * (left + right)
    }

    fn advance_stereo(&mut self) -> (f64, f64) {
        let c = self.controls;
        let rate = self.sample_rate;
        // ANCHOR: chain
        let dry = match self.selected(SOURCE) {
            RECORDING => self.recording.advance(),
            _ => self.keyboard().map_or(0.0, Instrument::advance),
        };
        let mut x = c.get(INPUT) * dry;
        // The compressor, wah and fuzz want to be first, next to the guitar. Out, they are not
        // run.
        if c.get(COMPRESSOR) >= 0.5 {
            x = self.compressor.advance(x, c.get(SENSITIVITY));
        }
        if c.get(WAH) >= 0.5 {
            x = self
                .wah
                .under_foot(x, c.get(TREADLE), c.get(WAH_ROCK), rate);
        }
        if c.get(FUZZ) >= 0.5 {
            x = 2.0 * c.get(FUZZ_LEVEL) * self.fuzz.advance(x);
        }
        // The overdrive pedal runs even when bypassed, so that switching it in does not thump. Its level
        // knob halfway gives out what the circuit does.
        let pedalled = self.pedal.advance(x);
        if c.get(PEDAL) >= 0.5 {
            x = 2.0 * c.get(PEDAL_LEVEL) * pedalled;
        }
        if c.get(PHASER) >= 0.5 {
            x = self.phaser.advance(x, c.get(PHASER_SPEED), 0.0);
        }
        let amp = self.selected(AMP);
        if let Some((amp, cabinet)) = amp.checked_sub(1).and_then(|i| self.amps.get_mut(i)) {
            x = self.over.advance(x, |v| amp.advance(v));
            if c.get(SPEAKER) >= 0.5 {
                x = match self.impulse.advance(x) {
                    Some(measured) => measured,
                    None => cabinet.advance(x),
                };
            }
        }
        // A sound that is not a number would circle in the echoes for ever.
        if !x.is_finite() {
            x = 0.0;
        }

        let (mut left, mut right) = self.chorus.advance(x, self.selected(CHORUS) as u8);
        // The rotor keeps turning when switched out, as the real one's motor does.
        let speed = self.selected(ROTARY) as u8;
        let turned = self.rotary.advance(0.5 * (left + right), speed);
        if speed > 0 {
            (left, right) = turned;
        }
        let gain = self.tremolo.gain(c.get(TREMOLO), c.get(TREMOLO_HZ), rate);
        let mut sides = [gain * left, gain * right];
        let echoes = self.echo.iter_mut().zip(&mut self.tape);
        for ((side, (echo, tape)), reverb) in sides.iter_mut().zip(echoes).zip(&mut self.reverb) {
            let (seconds, repeats) = (c.get(ECHO_SECONDS), c.get(ECHO_REPEATS));
            *side += c.get(ECHO)
                * if c.get(ECHO_KIND) >= 0.5 {
                    tape.advance(*side, seconds, repeats, 0.4)
                } else {
                    echo.advance(*side, seconds, repeats)
                };
            *side += c.get(REVERB) * reverb.advance(*side, c.get(REVERB_SECONDS));
        }
        // ANCHOR_END: chain
        (c.get(LEVEL) * sides[0], c.get(LEVEL) * sides[1])
    }
}
