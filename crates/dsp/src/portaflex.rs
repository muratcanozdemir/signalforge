//! A studio bass combo in the manner of the Ampeg B-15NC: octal 6SL7 valves, a bass and a treble
//! control between two gain stages, a "paraphase" inverter with feedback from the speaker, and a
//! pair of 6L6 biased by a shared cathode resistor. Values from a redrawing of Ampeg's sheet 1164;
//! one channel of the two.

use crate::circuit::{Circuit, GROUND};
use crate::power::{PORTAFLEX_POWER, PushPull};
use crate::tubes::T6SL7;

/// The two supply rails behind the screens, worked back from the sheet's voltages.
const PREAMP_VOLTS: f64 = 365.0;
const DRIVER_VOLTS: f64 = 363.0;
/// The transformer: half the primary's swing for each volt at the 16 Ω tap, for 9 kΩ.
const TURNS: f64 = 11.86;

// First circuit.
const JACK: usize = 1;
const GRID: usize = 2;
const CATHODE: usize = 3;
pub const PLATE: usize = 4;
const STACK: usize = 5;
const BASS_TOP: usize = 6;
const BASS_WIPER: usize = 7;
const BASS_FOOT: usize = 8;
const TREBLE_TOP: usize = 9;
const TREBLE_WIPER: usize = 10;
const TREBLE_FOOT: usize = 11;
const CATHODE2: usize = 12;
pub const PLATE2: usize = 13;
const RAIL: usize = 14;

/// The first tube, the tone controls and the second gain stage.
pub struct Front {
    pub circuit: Circuit,
    bass: [usize; 2],
    treble: [usize; 2],
}

impl Front {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(14, rate);
        c.input(JACK);
        c.supply(RAIL, PREAMP_VOLTS);
        c.resistor(JACK, GRID, 120_000.0);
        c.resistor(GRID, GROUND, 5_600_000.0);
        c.triode(T6SL7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 470_000.0);
        c.resistor(CATHODE, GROUND, 2_200.0);
        c.capacitor(PLATE, STACK, 0.022e-6);
        // ANCHOR: stack
        // Bass: a capacitor across each half of the pot, so that it only matters to low notes.
        c.resistor(STACK, BASS_TOP, 220_000.0);
        c.capacitor(BASS_TOP, BASS_WIPER, 1e-9);
        c.capacitor(BASS_WIPER, BASS_FOOT, 10e-9);
        let bass = [
            c.resistor(BASS_TOP, BASS_WIPER, 500_000.0),
            c.resistor(BASS_WIPER, BASS_FOOT, 500_000.0),
        ];
        c.resistor(BASS_FOOT, GROUND, 22_000.0);
        c.resistor(BASS_WIPER, GROUND, 270_000.0);
        c.resistor(BASS_WIPER, TREBLE_WIPER, 120_000.0);
        // Treble: a pot between two small capacitors, which only high notes get through.
        c.capacitor(STACK, TREBLE_TOP, 470e-12);
        let treble = [
            c.resistor(TREBLE_TOP, TREBLE_WIPER, 500_000.0),
            c.resistor(TREBLE_WIPER, TREBLE_FOOT, 500_000.0),
        ];
        c.capacitor(TREBLE_FOOT, GROUND, 4.7e-9);
        // ANCHOR_END: stack
        c.triode(T6SL7, TREBLE_WIPER, PLATE2, CATHODE2);
        c.resistor(RAIL, PLATE2, 470_000.0);
        c.resistor(CATHODE2, GROUND, 5_600.0);
        c.settle(0.0);
        Front {
            circuit: c,
            bass,
            treble,
        }
    }

    /// Both from 0 to 1. The pots have an audio taper.
    pub fn set(&mut self, treble: f64, bass: f64) {
        for (pot, turned) in [(self.bass, bass), (self.treble, treble)] {
            let at = turned * turned;
            self.circuit.set_resistor(pot[0], 1e6 * (1.0 - at) + 100.0);
            self.circuit.set_resistor(pot[1], 1e6 * at + 100.0);
        }
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(PLATE2)
    }
}

// Second circuit: the volume control.
const FROM: usize = 1;
const BEHIND: usize = 2;
const TOP: usize = 3;
const WIPER: usize = 4;
const MIX: usize = 5;

pub struct Volume {
    pub circuit: Circuit,
    pot: [usize; 2],
}

impl Volume {
    fn new(rate: f64, from_volts: f64) -> Self {
        let mut c = Circuit::new(5, rate);
        c.input(FROM);
        // The second plate and its load, seen as a resistance.
        c.resistor(FROM, BEHIND, 235_000.0);
        c.capacitor(BEHIND, TOP, 0.022e-6);
        let pot = [
            c.resistor(TOP, WIPER, 500_000.0),
            c.resistor(WIPER, GROUND, 500_000.0),
        ];
        c.capacitor(TOP, WIPER, 500e-12);
        // The mixing resistor, and the other channel's, turned right down.
        c.resistor(WIPER, MIX, 270_000.0);
        c.resistor(MIX, GROUND, 270_000.0);
        c.settle(from_volts);
        Volume { circuit: c, pot }
    }

    fn set(&mut self, volume: f64) {
        let at = volume * volume;
        self.circuit
            .set_resistor(self.pot[0], 1e6 * (1.0 - at) + 100.0);
        self.circuit.set_resistor(self.pot[1], 1e6 * at + 100.0);
    }

    fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(MIX)
    }
}

// Third circuit.
const SIGNAL: usize = 1;
const CATHODE_A: usize = 2;
const CATHODE_B: usize = 3;
pub const PLATE_A: usize = 4;
pub const PLATE_B: usize = 5;
const BETWEEN: usize = 6;
const GRID_B: usize = 7;
const SPEAKER: usize = 8;
const SUPPLY: usize = 9;
const OUT_A: usize = 10;
const OUT_B: usize = 11;
const GRID_A: usize = 12;

/// The "paraphase" inverter: one triode amplifies the signal, and a second amplifies, upside
/// down, what is left when the two plates are compared.
pub struct Inverter {
    pub circuit: Circuit,
    speaker: usize,
}

impl Inverter {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(12, rate);
        c.input(SIGNAL);
        c.supply(SUPPLY, DRIVER_VOLTS);
        let speaker = c.follower(SPEAKER, PLATE_A, PLATE_B, 0.0);
        // The mixing bus is no stiff source: once the grid draws current, this holds it back.
        c.resistor(SIGNAL, GRID_A, 150_000.0);
        // ANCHOR: paraphase
        c.triode(T6SL7, GRID_A, PLATE_A, CATHODE_A);
        c.triode(T6SL7, GRID_B, PLATE_B, CATHODE_B);
        c.resistor(SUPPLY, PLATE_A, 47_000.0);
        c.resistor(SUPPLY, PLATE_B, 47_000.0);
        // Two nearly equal resistors from plate to plate. Where they meet, the two signals all
        // but cancel; what is left is what the second triode amplifies.
        c.resistor(PLATE_A, BETWEEN, 470_000.0);
        c.resistor(BETWEEN, PLATE_B, 510_000.0);
        c.capacitor(BETWEEN, GRID_B, 0.022e-6);
        c.resistor(GRID_B, GROUND, 470_000.0);
        // The cathodes, stacked, and the speaker's signal fed back to the upper one.
        c.resistor(CATHODE_A, CATHODE_B, 220.0);
        c.resistor(CATHODE_B, GROUND, 1_000.0);
        c.capacitor(CATHODE_B, GROUND, 25e-6);
        c.resistor(SPEAKER, CATHODE_A, 10_000.0);
        // ANCHOR_END: paraphase
        // What the output tubes' coupling capacitors and grid resistors draw from the plates.
        for (plate, out) in [(PLATE_A, OUT_A), (PLATE_B, OUT_B)] {
            c.capacitor(plate, out, 0.022e-6);
            c.resistor(out, GROUND, 270_000.0);
        }
        c.settle(0.0);
        Inverter {
            circuit: c,
            speaker,
        }
    }

    pub fn plates(&self) -> (f64, f64) {
        (self.circuit.voltage(PLATE_A), self.circuit.voltage(PLATE_B))
    }
}

pub struct Portaflex {
    pub front: Front,
    pub volume: Volume,
    pub inverter: Inverter,
    power: PushPull,
    /// Speaker volts for each volt between the inverter's plates, when playing quietly.
    loop_gain: f64,
}

impl Portaflex {
    pub fn new(rate: f64) -> Self {
        let front = Front::new(rate);
        let volume = Volume::new(rate, front.circuit.voltage(PLATE2));
        let inverter = Inverter::new(rate);
        let (a, b) = inverter.plates();
        let power = PushPull::new(PORTAFLEX_POWER, rate, a, b);
        let mut amp = Portaflex {
            front,
            volume,
            inverter,
            power,
            loop_gain: -power.gain(a, b) / TURNS,
        };
        let inverter = &mut amp.inverter;
        inverter.circuit.set_gain(inverter.speaker, amp.loop_gain);
        amp.close_loop(0.0);
        amp.set(0.4, 0.5, 0.5);
        amp
    }

    /// All from 0 to 1.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64) {
        self.volume.set(volume);
        self.front.set(treble, bass);
    }

    pub fn supply_volts(&self) -> f64 {
        self.power.supply_volts()
    }

    pub fn cathode_volts(&self) -> f64 {
        self.power.cathode_volts()
    }

    /// As in the other amps with feedback: see `head.rs`.
    fn close_loop(&mut self, speaker: f64) {
        let (a, b) = self.inverter.plates();
        let off = speaker - self.loop_gain * (a - b);
        self.inverter.circuit.set_supply(self.inverter.speaker, off);
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, about ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        let second = self.front.advance(volts);
        let mixed = self.volume.advance(second);
        self.inverter.circuit.advance(mixed);
        let (a, b) = self.inverter.plates();
        let out = self.power.advance(a, b);
        self.close_loop(-self.power.coming() / TURNS);
        out
    }
}
