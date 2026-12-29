//! A solid-state clean combo in the manner of the Roland JC-120 "Jazz Chorus": transistor
//! preamp with a tone stack, a big clean power amplifier, and the chorus that gave it its name.
//! Preamp values from a drawing of the early version.

use std::f64::consts::TAU;

use crate::circuit::{Circuit, GROUND};
use crate::jfet::K117;
use crate::svf::Svf;

/// The preamp's supply. The drawing does not print it.
const RAIL_VOLTS: f64 = 30.0;
/// The voltage into the power amplifier that drives it flat out.
const FULL_VOLTS: f64 = 6.0;

/// One transistor amplifying and a second one passing the result on.
pub struct Input {
    pub circuit: Circuit,
}

impl Input {
    pub const DRAIN: usize = 5;
    pub const OUT: usize = 8;

    pub fn new(rate: f64) -> Self {
        const JACK: usize = 1;
        const AFTER: usize = 2;
        const GATE: usize = 3;
        const BIAS: usize = 4;
        const SOURCE: usize = 6;
        const RAIL: usize = 7;
        let mut c = Circuit::new(8, rate);
        c.input(JACK);
        c.supply(RAIL, RAIL_VOLTS);
        c.resistor(JACK, AFTER, 33_000.0);
        c.capacitor(AFTER, GATE, 0.033e-6);
        c.resistor(GATE, BIAS, 1e6);
        // The drawing says 220 kΩ here, which would leave the transistor no voltage to work with;
        // the two stages like it further on have 1 MΩ.
        c.resistor(RAIL, BIAS, 1e6);
        c.resistor(BIAS, GROUND, 22_000.0);
        c.jfet(K117, GATE, Self::DRAIN, SOURCE);
        c.resistor(RAIL, Self::DRAIN, 15_000.0);
        c.resistor(SOURCE, GROUND, 1_500.0);
        c.capacitor(GATE, Self::DRAIN, 47e-12);
        c.jfet(K117, Self::DRAIN, RAIL, Self::OUT);
        c.resistor(Self::OUT, GROUND, 10_000.0);
        c.settle(0.0);
        Input { circuit: c }
    }
}

/// The tone stack, the volume control and the bright switch.
pub struct Tone {
    pub circuit: Circuit,
    treble: [usize; 2],
    bass: usize,
    middle: usize,
    volume: [usize; 2],
    bright: usize,
}

impl Tone {
    pub const WIPER: usize = 8;

    pub fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const IN: usize = 2;
        const SLOPE: usize = 3;
        const TREBLE_TOP: usize = 4;
        const TREBLE_FOOT: usize = 5;
        const MID_TOP: usize = 6;
        const TREBLE_WIPER: usize = 7;
        const MID_FOOT: usize = 9;
        const BRIGHT: usize = 10;
        const BRIGHT_FOOT: usize = 11;
        const SOURCE: usize = 12;
        let mut c = Circuit::new(12, rate);
        c.input(SOURCE);
        // What the second transistor looks like from here.
        c.resistor(SOURCE, FROM, 200.0);
        c.capacitor(FROM, IN, 0.1e-6);
        c.resistor(IN, GROUND, 1e6);
        // ANCHOR: stack
        c.resistor(IN, SLOPE, 18_000.0);
        c.capacitor(IN, TREBLE_TOP, 1_500e-12);
        let treble = [
            c.resistor(TREBLE_TOP, TREBLE_WIPER, 25_000.0),
            c.resistor(TREBLE_WIPER, TREBLE_FOOT, 25_000.0),
        ];
        c.capacitor(SLOPE, TREBLE_FOOT, 0.47e-6);
        let bass = c.resistor(TREBLE_FOOT, MID_TOP, 25_000.0);
        c.capacitor(SLOPE, MID_TOP, 0.15e-6);
        let middle = c.resistor(MID_TOP, MID_FOOT, 2_500.0);
        c.resistor(MID_FOOT, GROUND, 100.0);
        // ANCHOR_END: stack
        let volume = [
            c.resistor(TREBLE_WIPER, Self::WIPER, 50_000.0),
            c.resistor(Self::WIPER, GROUND, 50_000.0),
        ];
        // "Bright": a way past the volume control for the highs.
        let bright = c.resistor(TREBLE_WIPER, BRIGHT, 1e9);
        c.resistor(BRIGHT, BRIGHT_FOOT, 22_000.0);
        c.capacitor(BRIGHT_FOOT, Self::WIPER, 1_500e-12);
        c.settle(0.0);
        Tone {
            circuit: c,
            treble,
            bass,
            middle,
            volume,
            bright,
        }
    }

    /// Knobs from 0 to 1.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64, middle: f64, bright: bool) {
        let c = &mut self.circuit;
        c.set_resistor(self.volume[0], 100_000.0 * (1.0 - volume) + 10.0);
        c.set_resistor(self.volume[1], 100_000.0 * volume + 10.0);
        c.set_resistor(self.treble[0], 50_000.0 * (1.0 - treble) + 10.0);
        c.set_resistor(self.treble[1], 50_000.0 * treble + 10.0);
        // The bass pot has an audio taper.
        c.set_resistor(self.bass, 100_000.0 * bass * bass + 10.0);
        c.set_resistor(self.middle, 5_000.0 * middle + 10.0);
        c.set_resistor(self.bright, if bright { 1.0 } else { 1e9 });
    }
}

/// Two more transistor stages that make up what the tone stack lost.
pub struct Recovery {
    pub circuit: Circuit,
}

impl Recovery {
    pub const DRAIN: usize = 10;
    pub const OUT: usize = 13;

    pub fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const AFTER: usize = 2;
        const GATE: usize = 3;
        const BIAS: usize = 4;
        const DRAIN1: usize = 5;
        const SOURCE1: usize = 6;
        const RAIL: usize = 7;
        const GATE2: usize = 8;
        const BIAS2: usize = 9;
        const SOURCE2: usize = 11;
        const COUPLED: usize = 12;
        let mut c = Circuit::new(13, rate);
        c.input(FROM);
        c.supply(RAIL, RAIL_VOLTS);
        c.resistor(FROM, AFTER, 1_000.0);
        c.capacitor(AFTER, GATE, 0.033e-6);
        c.resistor(GATE, BIAS, 1e6);
        c.resistor(RAIL, BIAS, 1e6);
        c.resistor(BIAS, GROUND, 33_000.0);
        c.jfet(K117, GATE, DRAIN1, SOURCE1);
        c.resistor(RAIL, DRAIN1, 15_000.0);
        c.resistor(SOURCE1, GROUND, 1_500.0);
        c.capacitor(GATE, DRAIN1, 47e-12);
        c.capacitor(DRAIN1, GATE2, 0.033e-6);
        c.resistor(GATE2, BIAS2, 100_000.0);
        c.resistor(RAIL, BIAS2, 1e6);
        c.resistor(BIAS2, GROUND, 27_000.0);
        c.jfet(K117, GATE2, Self::DRAIN, SOURCE2);
        c.resistor(RAIL, Self::DRAIN, 15_000.0);
        c.resistor(SOURCE2, GROUND, 1_200.0);
        c.capacitor(GATE2, Self::DRAIN, 47e-12);
        c.capacitor(Self::DRAIN, COUPLED, 0.033e-6);
        c.resistor(COUPLED, Self::OUT, 100_000.0);
        c.resistor(Self::OUT, GROUND, 100_000.0);
        c.settle(0.0);
        Recovery { circuit: c }
    }
}

pub struct Jc {
    pub input: Input,
    pub tone: Tone,
    pub recovery: Recovery,
    bright: bool,
    knobs: [f64; 4],
}

impl Jc {
    pub fn new(rate: f64) -> Self {
        let mut amp = Jc {
            input: Input::new(rate),
            tone: Tone::new(rate),
            recovery: Recovery::new(rate),
            bright: false,
            knobs: [0.35, 0.5, 0.5, 0.5],
        };
        amp.set(0.35, 0.5, 0.5, 0.5);
        amp
    }

    /// All from 0 to 1.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64, middle: f64) {
        self.knobs = [volume, treble, bass, middle];
        self.tone.set(volume, treble, bass, middle, self.bright);
    }

    pub fn set_bright(&mut self, on: bool) {
        self.bright = on;
        let [volume, treble, bass, middle] = self.knobs;
        self.set(volume, treble, bass, middle);
    }

    /// Takes the jack's voltage and gives the loudspeakers' signal, ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.input.circuit.advance(volts);
        self.tone
            .circuit
            .advance(self.input.circuit.voltage(Input::OUT));
        self.recovery
            .circuit
            .advance(self.tone.circuit.voltage(Tone::WIPER));
        // A transistor amplifier with much feedback: clean until it meets its supply.
        (self.recovery.circuit.voltage(Recovery::OUT) / FULL_VOLTS).clamp(-1.0, 1.0)
    }
}

/// What the switch beside the chorus is set to.
#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    Off,
    Vibrato,
    Chorus,
}

/// The delay line. In the amp it is a "bucket brigade" chip, which hands the signal along a row
/// of 512 capacitors as fast as a clock tells it: a faster clock means a shorter delay.
pub struct Chorus {
    pub effect: Effect,
    /// The vibrato's knobs, from 0 to 1. The chorus has none.
    pub speed: f64,
    pub depth: f64,
    line: [f64; 2048],
    at: usize,
    phase: f64,
    filters: [Svf; 2],
    rate: f64,
}

impl Chorus {
    pub fn new(rate: f64) -> Self {
        Chorus {
            effect: Effect::Chorus,
            speed: 0.5,
            depth: 0.5,
            line: [0.0; 2048],
            at: 0,
            phase: 0.0,
            filters: [Svf::default(), Svf::default()],
            rate,
        }
    }

    // ANCHOR: chorus
    /// Gives the left and the right speaker's signal.
    pub fn advance(&mut self, input: f64) -> (f64, f64) {
        self.line[self.at] = input;
        let hz = match self.effect {
            Effect::Vibrato => 3.0 + 7.0 * self.speed,
            _ => 0.5,
        };
        self.phase = (self.phase + hz / self.rate) % 1.0;
        let seconds = match self.effect {
            // A slow triangle for the chorus, a faster, rounder wave for the vibrato.
            Effect::Vibrato => 0.0035 + 0.0012 * self.depth * (TAU * self.phase).sin(),
            _ => 0.0035 + 0.0015 * (4.0 * (self.phase - 0.5).abs() - 1.0),
        };
        // Read that long ago, between the two samples nearest.
        let back = (seconds * self.rate).min(2046.0);
        let whole = back as usize;
        let read = |behind: usize| self.line[(self.at + 2048 - behind) % 2048];
        let part = back - whole as f64;
        let mut wet = read(whole) * (1.0 - part) + read(whole + 1) * part;
        self.at = (self.at + 1) % 2048;
        for filter in &mut self.filters {
            wet = filter.advance(wet, 7_000.0, 0.707, self.rate).low;
        }
        match self.effect {
            Effect::Off => (input, input),
            // Only the delayed signal: its pitch wavers.
            Effect::Vibrato => (wet, wet),
            // One speaker plain and one delayed, and the two meet in the air of the room.
            Effect::Chorus => (input, wet),
        }
    }
    // ANCHOR_END: chorus
}
