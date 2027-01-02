//! A big stage bass head in the manner of the Ampeg SVT: a preamp with bass, mid-range and treble
//! controls, an inverter with feedback from the speaker, a pair of driver stages and six 6550
//! output tubes. Values from Joe Piazza's drawings of the 1972 preamp and the 1970 power
//! amplifier; channel one.

use crate::flush::flush;
use std::f64::consts::TAU;

use crate::circuit::{Circuit, GROUND};
use crate::power::{PushPull, SVT_POWER};
use crate::svf::Svf;
use crate::tubes::{T12AU7, T12AX7, T12BH7, Triode};

const PREAMP_VOLTS: f64 = 300.0;
const INVERTER_VOLTS: f64 = 400.0;
const DRIVER_VOLTS: f64 = 350.0;
/// The transformer: half the primary's swing for each volt at the feedback winding.
const TURNS: f64 = 10.9;
/// Above this the transformer passes less and less of the speaker's signal back.
const FEEDBACK_HZ: f64 = 5_000.0;
/// The mid-range control: the middle of the selector's three pitches, how broad, and how far the
/// control goes either way, in decibels.
const MID_HZ: f64 = 800.0;
const MID_Q: f64 = 0.8;
const MID_DB: f64 = 12.0;
/// What the stages after the tone controls multiply by.
const RECOVERY: f64 = 1.5;

// First circuit.
const JACK: usize = 1;
const GRID: usize = 2;
const CATHODE: usize = 3;
pub const PLATE: usize = 4;
pub const FOLLOWER: usize = 5;
pub const OUT: usize = 6;
const RAIL: usize = 7;

/// The first stage and the follower behind it: the two halves of a 12DW7.
pub fn input(rate: f64) -> Circuit {
    let mut c = Circuit::new(7, rate);
    c.input(JACK);
    c.supply(RAIL, PREAMP_VOLTS);
    c.resistor(JACK, GRID, 47_000.0);
    c.resistor(GRID, GROUND, 5_600_000.0);
    c.triode(T12AX7, GRID, PLATE, CATHODE);
    c.resistor(RAIL, PLATE, 220_000.0);
    c.resistor(CATHODE, GROUND, 3_300.0);
    c.triode(T12AU7, PLATE, RAIL, FOLLOWER);
    c.resistor(FOLLOWER, GROUND, 47_000.0);
    c.capacitor(FOLLOWER, OUT, 0.1e-6);
    c.resistor(OUT, GROUND, 100_000.0);
    c.settle(0.0);
    c
}

// Second circuit.
const FROM: usize = 1;
const VOLUME_TOP: usize = 2;
const WIPER: usize = 3;
const CATHODE2: usize = 4;
pub const PLATE2: usize = 5;
const STACK: usize = 6;
const BASS_TOP: usize = 7;
const BASS_WIPER: usize = 8;
const BASS_FOOT: usize = 9;
const TREBLE_TOP: usize = 10;
pub const TREBLE_WIPER: usize = 11;
const TREBLE_FOOT: usize = 12;
pub const TONED: usize = 13;
const RAIL2: usize = 14;

/// The volume control, the second stage and the bass and treble controls.
pub struct Tone {
    pub circuit: Circuit,
    volume: [usize; 2],
    bass: [usize; 2],
    treble: [usize; 2],
}

impl Tone {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(14, rate);
        c.input(FROM);
        c.supply(RAIL2, PREAMP_VOLTS);
        c.capacitor(FROM, VOLUME_TOP, 0.1e-6);
        let volume = [
            c.resistor(VOLUME_TOP, WIPER, 500_000.0),
            c.resistor(WIPER, GROUND, 500_000.0),
        ];
        c.triode(T12AU7, WIPER, PLATE2, CATHODE2);
        c.resistor(RAIL2, PLATE2, 47_000.0);
        c.resistor(CATHODE2, GROUND, 1_500.0);
        c.capacitor(PLATE2, STACK, 0.1e-6);
        // ANCHOR: stack
        c.resistor(STACK, BASS_TOP, 220_000.0);
        c.capacitor(BASS_TOP, BASS_WIPER, 1e-9);
        c.capacitor(BASS_WIPER, BASS_FOOT, 10e-9);
        let bass = [
            c.resistor(BASS_TOP, BASS_WIPER, 500_000.0),
            c.resistor(BASS_WIPER, BASS_FOOT, 500_000.0),
        ];
        c.resistor(BASS_FOOT, GROUND, 22_000.0);
        c.resistor(BASS_WIPER, TREBLE_WIPER, 120_000.0);
        c.capacitor(STACK, TREBLE_TOP, 47e-12);
        let treble = [
            c.resistor(TREBLE_TOP, TREBLE_WIPER, 500_000.0),
            c.resistor(TREBLE_WIPER, TREBLE_FOOT, 500_000.0),
        ];
        c.capacitor(TREBLE_FOOT, GROUND, 470e-12);
        c.capacitor(TREBLE_WIPER, TONED, 0.01e-6);
        c.resistor(TONED, GROUND, 1_000_000.0);
        // ANCHOR_END: stack
        c.settle(0.0);
        Tone {
            circuit: c,
            volume,
            bass,
            treble,
        }
    }

    /// All from 0 to 1. The volume pot is linear, as drawn; the others are taken as audio taper.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64) {
        for (pot, at) in [
            (self.volume, volume),
            (self.bass, bass * bass),
            (self.treble, treble * treble),
        ] {
            self.circuit.set_resistor(pot[0], 1e6 * (1.0 - at) + 100.0);
            self.circuit.set_resistor(pot[1], 1e6 * at + 100.0);
        }
    }
}

// Third circuit.
const SIGNAL: usize = 1;
const GRID_A: usize = 2;
const CATHODE_A: usize = 3;
const FOOT: usize = 4;
pub const PLATE_A: usize = 5;
const GRID_B: usize = 6;
const CATHODE_B: usize = 7;
pub const JOIN: usize = 8;
pub const PLATE_B: usize = 9;
const SPEAKER: usize = 10;
const SUPPLY: usize = 11;

/// A gain stage, which also takes the speaker's signal, and a "cathodyne" that splits its output
/// into two: the halves of another 12DW7.
pub struct Inverter {
    pub circuit: Circuit,
    speaker: usize,
}

impl Inverter {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(11, rate);
        c.input(SIGNAL);
        c.supply(SUPPLY, INVERTER_VOLTS);
        let speaker = c.supply(SPEAKER, 0.0);
        // ANCHOR: inverter
        c.resistor(SIGNAL, GRID_A, 1_000.0);
        c.resistor(GRID_A, GROUND, 470_000.0);
        c.triode(T12AX7, GRID_A, PLATE_A, CATHODE_A);
        c.resistor(SUPPLY, PLATE_A, 220_000.0);
        c.capacitor(PLATE_A, GROUND, 120e-12);
        c.resistor(CATHODE_A, FOOT, 2_200.0);
        c.resistor(FOOT, GROUND, 220.0);
        // The speaker's signal comes back to the foot of the first cathode.
        c.resistor(SPEAKER, FOOT, 47_000.0);
        c.capacitor(SPEAKER, FOOT, 120e-12);
        c.capacitor(PLATE_A, GRID_B, 0.1e-6);
        c.resistor(GRID_B, JOIN, 1_000_000.0);
        c.triode(T12AU7, GRID_B, PLATE_B, CATHODE_B);
        c.resistor(SUPPLY, PLATE_B, 15_000.0);
        c.resistor(CATHODE_B, JOIN, 1_000.0);
        c.resistor(JOIN, GROUND, 15_000.0);
        // ANCHOR_END: inverter
        c.settle(0.0);
        Inverter {
            circuit: c,
            speaker,
        }
    }

    pub fn halves(&self) -> (f64, f64) {
        (self.circuit.voltage(PLATE_B), self.circuit.voltage(JOIN))
    }
}

const DRIVER_IN: usize = 1;
const DRIVER_GRID: usize = 2;
const DRIVER_CATHODE: usize = 3;
pub const DRIVER_PLATE: usize = 4;
const DRIVER_RAIL: usize = 5;
/// What the follower after each driver stage passes on of its swing.
const FOLLOWS: f64 = 0.95;
/// How far above its resting signal a follower can push the output tubes' grids: from the bias
/// to just past zero volts, where they start to draw more current than it can give.
const HEADROOM: f64 = -SVT_POWER.bias() + 2.0;

/// One side's driver stage: half a 12BH7. The other half follows it, holding the output tubes'
/// grids with a low resistance, and is taken as ideal.
pub fn driver(rate: f64, from_volts: f64) -> Circuit {
    let mut c = Circuit::new(5, rate);
    c.input(DRIVER_IN);
    c.supply(DRIVER_RAIL, DRIVER_VOLTS);
    // ANCHOR: driver
    c.capacitor(DRIVER_IN, DRIVER_GRID, 0.1e-6);
    c.resistor(DRIVER_GRID, GROUND, 470_000.0);
    c.triode(DRIVER_TUBE, DRIVER_GRID, DRIVER_PLATE, DRIVER_CATHODE);
    c.resistor(DRIVER_RAIL, DRIVER_PLATE, 47_000.0);
    c.resistor(DRIVER_CATHODE, GROUND, 1_800.0);
    // ANCHOR_END: driver
    c.settle(from_volts);
    c
}

const DRIVER_TUBE: Triode = T12BH7;

pub struct Svt {
    rate: f64,
    pub input: Circuit,
    pub tone: Tone,
    pub inverter: Inverter,
    drivers: [Circuit; 2],
    /// The most each follower can put out.
    ceiling: [f64; 2],
    power: PushPull,
    mid: Svf,
    /// How much the mid-range filter adds of what it picks out.
    lift: f64,
    /// The speaker's signal on its way back, and how fast it follows.
    back: f64,
    follows: f64,
}

impl Svt {
    pub fn new(rate: f64) -> Self {
        let input = input(rate);
        let tone = Tone::new(rate);
        let inverter = Inverter::new(rate);
        let (a, b) = inverter.halves();
        let drivers = [driver(rate, a), driver(rate, b)];
        let [one, two] = [0, 1].map(|i| FOLLOWS * drivers[i].voltage(DRIVER_PLATE));
        let power = PushPull::new(SVT_POWER, rate, one, two);
        let mut amp = Svt {
            rate,
            input,
            tone,
            inverter,
            drivers,
            ceiling: [one, two].map(|rest| rest + HEADROOM),
            power,
            mid: Svf::default(),
            lift: 0.0,
            back: 0.0,
            follows: 1.0 - (-TAU * FEEDBACK_HZ / rate).exp(),
        };
        amp.set(0.4, 0.5, 0.5, 0.5);
        amp
    }

    /// All from 0 to 1. The mid-range control is flat at 0.5.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64, middle: f64) {
        self.tone.set(volume, treble, bass);
        self.lift = 10.0_f64.powf(MID_DB * (2.0 * middle - 1.0) / 20.0) - 1.0;
    }

    pub fn supply_volts(&self) -> f64 {
        self.power.supply_volts()
    }

    pub fn screen_volts(&self) -> f64 {
        self.power.screen_volts()
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, about ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.input.advance(volts);
        self.tone.circuit.advance(self.input.voltage(OUT));
        let toned = self.tone.circuit.voltage(TONED);
        let band = self.mid.advance(toned, MID_HZ, MID_Q, self.rate).band / MID_Q;
        self.inverter
            .circuit
            .advance(RECOVERY * (toned + self.lift * band));
        let (a, b) = self.inverter.halves();
        self.drivers[0].advance(a);
        self.drivers[1].advance(b);
        let [one, two] = [0, 1].map(|i| {
            // A follower passes on a little less than the whole swing.
            (FOLLOWS * self.drivers[i].voltage(DRIVER_PLATE)).min(self.ceiling[i])
        });
        let out = self.power.advance(one, two);
        // ANCHOR: loop
        // Back to the first cathode a sample later, through what the transformer can pass. The
        // drivers turn both halves upside down, so it is taken the other way up from the
        // other amps to oppose the input.
        let speaker = -self.power.swing() / TURNS;
        self.back = flush(self.back + self.follows * (speaker - self.back));
        self.inverter
            .circuit
            .set_supply(self.inverter.speaker, self.back);
        // ANCHOR_END: loop
        out
    }
}
