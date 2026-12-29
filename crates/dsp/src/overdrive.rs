//! An overdrive pedal in the manner of the Ibanez TS808 "Tube Screamer": the clipping stage and
//! tone control, solved as circuits.

use crate::circuit::{Circuit, GROUND};
use crate::guitar::Guitar;
use crate::instrument::{Controls, Instrument};
use crate::resample::Oversampler;

const IN: usize = 1;
const MINUS: usize = 2;
const JOIN: usize = 3;
const OUT: usize = 4;

/// The gain stage: an op-amp whose feedback holds two diodes.
pub struct Clipper {
    circuit: Circuit,
    drive: usize,
}

impl Clipper {
    pub fn new(rate: f64) -> Self {
        // ANCHOR: netlist
        let mut c = Circuit::new(4, rate);
        c.input(IN);
        c.op_amp(IN, MINUS, OUT);
        // From the minus input to ground: lows are amplified less than highs.
        c.resistor(MINUS, JOIN, 4_700.0);
        c.capacitor(JOIN, GROUND, 0.047e-6);
        // Feedback: the drive pot, a tiny capacitor and the diodes, side by side.
        let drive = c.resistor(OUT, MINUS, 51_000.0);
        c.capacitor(OUT, MINUS, 51e-12);
        c.diodes(OUT, MINUS);
        // ANCHOR_END: netlist
        Clipper { circuit: c, drive }
    }

    /// 0 to 1: the 500 kΩ pot in series with 51 kΩ.
    pub fn set_drive(&mut self, drive: f64) {
        self.circuit
            .set_resistor(self.drive, 51_000.0 + 500_000.0 * drive);
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(OUT)
    }
}

const FEED: usize = 1;
const PLUS: usize = 2;
const BACK: usize = 3;
const WIPER: usize = 4;
const LEG: usize = 5;
const TONE_OUT: usize = 6;

/// The tone stage: a fixed low-pass, then a pot that trades treble cut for treble boost.
pub struct Tone {
    circuit: Circuit,
    towards_plus: usize,
    towards_minus: usize,
}

impl Tone {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(6, rate);
        c.input(FEED);
        c.resistor(FEED, PLUS, 1_000.0);
        c.capacitor(PLUS, GROUND, 0.22e-6);
        c.resistor(PLUS, GROUND, 10_000.0);
        c.op_amp(PLUS, BACK, TONE_OUT);
        c.resistor(TONE_OUT, BACK, 1_000.0);
        let towards_plus = c.resistor(PLUS, WIPER, 10_000.0);
        let towards_minus = c.resistor(WIPER, BACK, 10_000.0);
        c.resistor(WIPER, LEG, 220.0);
        c.capacitor(LEG, GROUND, 0.22e-6);
        Tone {
            circuit: c,
            towards_plus,
            towards_minus,
        }
    }

    /// 0 (dark) to 1 (bright): the two halves of the 20 kΩ pot.
    pub fn set_tone(&mut self, tone: f64) {
        self.circuit
            .set_resistor(self.towards_plus, 20_000.0 * tone);
        self.circuit
            .set_resistor(self.towards_minus, 20_000.0 * (1.0 - tone));
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(TONE_OUT)
    }
}

/// How much faster than the sound the clipper runs.
const TIMES: usize = 4;

/// The whole pedal, from volts in to volts out.
pub struct Pedal {
    over: Oversampler,
    clipper: Clipper,
    tone: Tone,
}

impl Pedal {
    pub fn new(sample_rate: f64) -> Self {
        Pedal {
            over: Oversampler::new(TIMES),
            clipper: Clipper::new(sample_rate * TIMES as f64),
            tone: Tone::new(sample_rate),
        }
    }

    pub fn set(&mut self, drive: f64, tone: f64) {
        self.clipper.set_drive(drive);
        self.tone.set_tone(tone);
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        let clipper = &mut self.clipper;
        let clipped = self.over.advance(volts, |v| clipper.advance(v));
        self.tone.advance(clipped)
    }
}

const DRIVE: usize = 0;
const TONE: usize = 1;
const LEVEL: usize = 2;
const ON: usize = 3;
/// What the guitar plays by itself.
const PHRASE: usize = 4;

/// The pedal with a guitar plugged in.
pub struct Overdrive {
    controls: Controls<5>,
    guitar: Guitar,
    pedal: Pedal,
}

impl Overdrive {
    pub fn new(sample_rate: f64) -> Self {
        let mut overdrive = Overdrive {
            controls: Controls::new([
                (0.0, 1.0, 0.5), // drive
                (0.0, 1.0, 0.5), // tone
                (0.0, 1.0, 0.5), // level
                (0.0, 1.0, 1.0), // switched in
                (0.0, 3.0, 0.0), // phrase
            ]),
            guitar: Guitar::new(sample_rate),
            pedal: Pedal::new(sample_rate),
        };
        overdrive.pedal.set(0.5, 0.5);
        overdrive
    }
}

impl Instrument for Overdrive {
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
        self.pedal
            .set(self.controls.get(DRIVE), self.controls.get(TONE));
    }

    fn advance(&mut self) -> f64 {
        // The guitar's full scale stands for one volt.
        let dry = self.guitar.advance();
        // The pedal runs even when bypassed, so that switching it in does not thump.
        let wet = self.pedal.advance(dry);
        if self.controls.get(ON) >= 0.5 {
            self.controls.get(LEVEL) * wet
        } else {
            dry
        }
    }
}

/// A steady sine into the pedal, to watch what clipping does.
pub struct OverdriveBench {
    sample_rate: f64,
    controls: Controls<5>,
    phase: f64,
    level: f64,
    pedal: Pedal,
}

impl OverdriveBench {
    pub fn new(sample_rate: f64) -> Self {
        OverdriveBench {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),       // on
                (80.0, 2000.0, 440.0), // pitch, Hz
                (0.01, 1.0, 0.1),      // input, volts
                (0.0, 1.0, 0.5),       // drive
                (0.0, 1.0, 0.5),       // tone
            ]),
            phase: 0.0,
            level: 0.0,
            pedal: Pedal::new(sample_rate),
        }
    }
}

impl Instrument for OverdriveBench {
    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        self.pedal.set(self.controls.get(3), self.controls.get(4));
    }

    fn advance(&mut self) -> f64 {
        let [on, hz, volts] = [0, 1, 2].map(|i| self.controls.get(i));
        self.level += (on - self.level) * 50.0 / self.sample_rate;
        self.phase = (self.phase + hz / self.sample_rate).fract();
        let out = self
            .pedal
            .advance(volts * (std::f64::consts::TAU * self.phase).sin());
        0.3 * self.level * out
    }
}
