//! A small tweed combo in the manner of the Fender Deluxe 5E3: two preamp circuits, a pair of 6V6
//! output tubes and the power supply that feeds them.

use crate::circuit::{Circuit, GROUND};
use crate::power::{DELUXE, PushPull};
use crate::tubes::{T12AX7, T12AY7};

/// The preamp's supply rail.
const PREAMP_VOLTS: f64 = 250.0;

// First circuit.
const JACK: usize = 1;
const GRID: usize = 2;
const CATHODE: usize = 3;
const PLATE: usize = 4;
const VOLUME_TOP: usize = 5;
const WIPER: usize = 6;
const CATHODE2: usize = 7;
const PLATE2: usize = 8;
const TONE: usize = 9;
const RAIL: usize = 10;

/// The first tube, the volume and tone controls, and the second gain stage.
pub struct Front {
    pub circuit: Circuit,
    volume_up: usize,
    volume_down: usize,
    tone: usize,
}

impl Front {
    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(10, rate);
        c.input(JACK);
        c.supply(RAIL, PREAMP_VOLTS);
        // ANCHOR: front
        // First stage: half a 12AY7. On the real amp the other half shares its 820 Ω cathode
        // resistor; for one half alone that is the same as twice the resistance and half the
        // capacitance.
        c.resistor(JACK, GRID, 34_000.0);
        c.triode(T12AY7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 100_000.0);
        c.resistor(CATHODE, GROUND, 1_640.0);
        c.capacitor(CATHODE, GROUND, 12.5e-6);
        // Coupling capacitor, volume pot, and the small "bright" capacitor across it.
        c.capacitor(PLATE, VOLUME_TOP, 0.1e-6);
        let volume_up = c.resistor(VOLUME_TOP, WIPER, 500_000.0);
        let volume_down = c.resistor(WIPER, GROUND, 500_000.0);
        c.capacitor(VOLUME_TOP, WIPER, 500e-12);
        // Tone: how freely the highs can leak away to ground.
        let tone = c.resistor(WIPER, TONE, 500_000.0);
        c.capacitor(TONE, GROUND, 4.7e-9);
        // Second stage: half a 12AX7.
        c.triode(T12AX7, WIPER, PLATE2, CATHODE2);
        c.resistor(RAIL, PLATE2, 100_000.0);
        c.resistor(CATHODE2, GROUND, 1_500.0);
        c.capacitor(CATHODE2, GROUND, 25e-6);
        // ANCHOR_END: front
        c.settle(0.0);
        Front {
            circuit: c,
            volume_up,
            volume_down,
            tone,
        }
    }

    /// Both from 0 to 1. The volume pot has an audio taper.
    pub fn set(&mut self, volume: f64, tone: f64) {
        let at = volume * volume;
        self.circuit.set_resistor(self.volume_up, 1e6 * (1.0 - at));
        self.circuit.set_resistor(self.volume_down, 1e6 * at);
        self.circuit.set_resistor(self.tone, 1_000.0 + 1e6 * tone);
    }

    /// Takes the jack's voltage and gives the second plate's.
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(PLATE2)
    }
}

// Second circuit: the phase inverter.
const FROM: usize = 1;
const PI_GRID: usize = 2;
const JOIN: usize = 3;
const PI_CATHODE: usize = 4;
const PI_PLATE: usize = 5;
const PI_RAIL: usize = 6;

/// The "cathodyne": one triode that gives the signal twice, the second copy upside down.
pub struct Inverter {
    pub circuit: Circuit,
}

impl Inverter {
    pub fn new(rate: f64, from_volts: f64) -> Self {
        let mut c = Circuit::new(6, rate);
        c.input(FROM);
        c.supply(PI_RAIL, PREAMP_VOLTS);
        // ANCHOR: inverter
        c.capacitor(FROM, PI_GRID, 0.022e-6);
        c.resistor(PI_GRID, JOIN, 1e6);
        c.triode(T12AX7, PI_GRID, PI_PLATE, PI_CATHODE);
        // The same resistance above and below, so both outputs swing equally.
        c.resistor(PI_RAIL, PI_PLATE, 56_000.0);
        c.resistor(PI_CATHODE, JOIN, 1_500.0);
        c.resistor(JOIN, GROUND, 56_000.0);
        // ANCHOR_END: inverter
        c.settle(from_volts);
        Inverter { circuit: c }
    }

    /// Gives the plate's voltage and the cathode's end of the output.
    pub fn advance(&mut self, volts: f64) -> (f64, f64) {
        self.circuit.advance(volts);
        (self.circuit.voltage(PI_PLATE), self.circuit.voltage(JOIN))
    }
}

pub struct Deluxe {
    front: Front,
    inverter: Inverter,
    power: PushPull,
}

impl Deluxe {
    pub fn new(rate: f64) -> Self {
        let front = Front::new(rate);
        let second_plate = front.circuit.voltage(PLATE2);
        let inverter = Inverter::new(rate, second_plate);
        let (a, b) = (
            inverter.circuit.voltage(PI_PLATE),
            inverter.circuit.voltage(JOIN),
        );
        Deluxe {
            front,
            inverter,
            power: PushPull::new(DELUXE, rate, a, b),
        }
    }

    pub fn set(&mut self, volume: f64, tone: f64) {
        self.front.set(volume, tone);
    }

    pub fn supply_volts(&self) -> f64 {
        self.power.supply_volts()
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, about ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        let (plate, join) = self.inverter.advance(self.front.advance(volts));
        self.power.advance(plate, join)
    }
}
