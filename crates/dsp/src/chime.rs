//! A British combo with chime, in the manner of the Vox AC30 with "Top Boost": a bright first
//! channel, a second stage with its own treble and bass controls, a phase inverter, and four
//! EL84s with no feedback from the speaker. Values from the maker's drawings OS/065 and OS/010.

use crate::circuit::{Circuit, GROUND};
use crate::power::{PushPull, VOX_POWER};
use crate::tubes::T12AX7;

/// The preamp's rail on the drawings.
const RAIL_VOLTS: f64 = 290.0;

// First circuit.
const JACK: usize = 1;
const GRID: usize = 2;
const CATHODE: usize = 3;
const PLATE: usize = 4;
const TOP: usize = 5;
const WIPER: usize = 6;
const RAIL: usize = 7;

/// The first valve of the "brilliant" channel and its volume control.
pub struct Input {
    pub circuit: Circuit,
    up: usize,
    down: usize,
}

impl Input {
    fn new(rate: f64) -> Self {
        let mut c = Circuit::new(7, rate);
        c.input(JACK);
        c.supply(RAIL, RAIL_VOLTS);
        // ANCHOR: input
        c.resistor(JACK, GRID, 34_000.0);
        c.triode(T12AX7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 220_000.0);
        // Half of a shared 1.5 kΩ and 25 µF.
        c.resistor(CATHODE, GROUND, 3_000.0);
        c.capacitor(CATHODE, GROUND, 12.5e-6);
        // A very small coupling capacitor: the bass is gone before the volume control.
        c.capacitor(PLATE, TOP, 500e-12);
        let up = c.resistor(TOP, WIPER, 250_000.0);
        let down = c.resistor(WIPER, GROUND, 250_000.0);
        c.capacitor(TOP, WIPER, 100e-12);
        // ANCHOR_END: input
        c.settle(0.0);
        Input {
            circuit: c,
            up,
            down,
        }
    }
}

// Second circuit.
const FROM: usize = 1;
const GRID2: usize = 2;
const CATHODE2: usize = 3;
const PLATE2: usize = 4;
const FOLLOWER: usize = 5;
const RAIL2: usize = 6;
const TREBLE_TOP: usize = 7;
const FOOT: usize = 8;
const MIDDLE: usize = 9;
const BASS_WIPER: usize = 10;
const OUT: usize = 11;
const MIX: usize = 12;

/// "Top Boost": a gain stage, a cathode follower and the two tone controls.
pub struct Boost {
    pub circuit: Circuit,
    source: usize,
    treble: [usize; 2],
    bass: [usize; 2],
}

impl Boost {
    fn new(rate: f64) -> Self {
        let mut c = Circuit::new(12, rate);
        c.input(FROM);
        c.supply(RAIL2, RAIL_VOLTS);
        // ANCHOR: boost
        let source = c.resistor(FROM, GRID2, 100_000.0);
        c.triode(T12AX7, GRID2, PLATE2, CATHODE2);
        c.resistor(RAIL2, PLATE2, 100_000.0);
        c.resistor(CATHODE2, GROUND, 1_500.0);
        c.capacitor(CATHODE2, GROUND, 25e-6);
        c.triode(T12AX7, PLATE2, RAIL2, FOLLOWER);
        c.resistor(FOLLOWER, GROUND, 56_000.0);
        // The tone controls. Treble and bass only, and unlike the Fender's.
        c.capacitor(FOLLOWER, TREBLE_TOP, 50e-12);
        let treble = [
            c.resistor(TREBLE_TOP, OUT, 500_000.0),
            c.resistor(OUT, FOOT, 500_000.0),
        ];
        c.resistor(FOLLOWER, MIDDLE, 100_000.0);
        c.capacitor(FOOT, MIDDLE, 0.022e-6);
        c.capacitor(MIDDLE, BASS_WIPER, 0.022e-6);
        let bass = [
            c.resistor(FOOT, BASS_WIPER, 250_000.0),
            c.resistor(BASS_WIPER, GROUND, 750_000.0),
        ];
        c.resistor(BASS_WIPER, GROUND, 10_000.0);
        // Mixed with the other channel, which is turned right down.
        c.resistor(OUT, MIX, 220_000.0);
        c.resistor(MIX, GROUND, 220_000.0);
        // ANCHOR_END: boost
        c.settle(0.0);
        Boost {
            circuit: c,
            source,
            treble,
            bass,
        }
    }

    /// Both pots have an audio taper.
    fn set(&mut self, treble: f64, bass: f64) {
        let (t, b) = (treble * treble, bass * bass);
        let c = &mut self.circuit;
        c.set_resistor(self.treble[0], 1e6 * (1.0 - t) + 100.0);
        c.set_resistor(self.treble[1], 1e6 * t + 100.0);
        c.set_resistor(self.bass[0], 1e6 * b + 100.0);
        c.set_resistor(self.bass[1], 1e6 * (1.0 - b) + 100.0);
    }
}

// Third circuit.
const SIGNAL: usize = 1;
const GRID_A: usize = 2;
const GRID_B: usize = 3;
const CATHODES: usize = 4;
const PLATE_A: usize = 5;
const PLATE_B: usize = 6;
const JOIN: usize = 7;
const BETWEEN: usize = 8;
const SUPPLY: usize = 9;

/// The long-tailed pair, with the "cut" control across its outputs.
pub struct Inverter {
    pub circuit: Circuit,
    cut: usize,
}

impl Inverter {
    fn new(rate: f64) -> Self {
        let mut c = Circuit::new(9, rate);
        c.input(SIGNAL);
        c.supply(SUPPLY, RAIL_VOLTS);
        // ANCHOR: pair
        c.capacitor(SIGNAL, GRID_A, 0.047e-6);
        c.resistor(GRID_A, JOIN, 1e6);
        c.resistor(GRID_B, JOIN, 1e6);
        c.capacitor(GRID_B, GROUND, 0.047e-6);
        c.triode(T12AX7, GRID_A, PLATE_A, CATHODES);
        c.triode(T12AX7, GRID_B, PLATE_B, CATHODES);
        c.resistor(SUPPLY, PLATE_A, 100_000.0);
        c.resistor(SUPPLY, PLATE_B, 100_000.0);
        c.resistor(CATHODES, JOIN, 1_200.0);
        c.resistor(JOIN, GROUND, 47_000.0);
        // "Cut": a capacitor between the two opposite signals. What is high enough to pass
        // through it cancels.
        let cut = c.resistor(PLATE_A, BETWEEN, 250_000.0);
        c.capacitor(BETWEEN, PLATE_B, 0.0047e-6);
        // ANCHOR_END: pair
        c.settle(0.0);
        Inverter { circuit: c, cut }
    }

    pub fn plates(&self) -> (f64, f64) {
        (self.circuit.voltage(PLATE_A), self.circuit.voltage(PLATE_B))
    }
}

pub struct Chime {
    pub input: Input,
    pub boost: Boost,
    pub inverter: Inverter,
    power: PushPull,
}

impl Chime {
    pub fn new(rate: f64) -> Self {
        let inverter = Inverter::new(rate);
        let (a, b) = inverter.plates();
        let mut amp = Chime {
            input: Input::new(rate),
            boost: Boost::new(rate),
            inverter,
            power: PushPull::new(VOX_POWER, rate, a, b),
        };
        amp.set(0.5, 0.5, 0.5, 0.0);
        amp
    }

    /// All from 0 to 1. More `cut` takes more treble away.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64, cut: f64) {
        let at = volume * volume;
        let (up, down) = (500_000.0 * (1.0 - at) + 100.0, 500_000.0 * at + 100.0);
        self.input.circuit.set_resistor(self.input.up, up);
        self.input.circuit.set_resistor(self.input.down, down);
        let source = up * down / (up + down) + 1_000.0;
        self.boost.circuit.set_resistor(self.boost.source, source);
        self.boost.set(treble, bass);
        let resistance = 250_000.0 * (1.0 - cut) * (1.0 - cut) + 500.0;
        self.inverter
            .circuit
            .set_resistor(self.inverter.cut, resistance);
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.input.circuit.advance(volts);
        self.boost
            .circuit
            .advance(self.input.circuit.voltage(WIPER));
        self.inverter
            .circuit
            .advance(self.boost.circuit.voltage(MIX));
        let (a, b) = self.inverter.plates();
        self.power.advance(a, b)
    }
}
