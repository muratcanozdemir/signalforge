//! The "blackface" Fender Deluxe Reverb (AB763), its vibrato channel: a scooped tone stack, a
//! spring reverb with its own driver and recovery tubes, a tremolo, and two 6V6 output tubes with
//! fixed bias. Values from the factory schematic.

use crate::flush::flush;
use std::f64::consts::TAU;

use crate::circuit::{Circuit, GROUND};
use crate::power::{DELUXE_REVERB_POWER, PushPull};
use crate::spring::Tank;
use crate::tubes::{T12AT7, T12AT7_PAIR, T12AX7};

const PREAMP_VOLTS: f64 = 280.0;
const INVERTER_VOLTS: f64 = 325.0;
/// The reverb driver's plate at rest, and what flows through it then.
const DRIVER_VOLTS: f64 = 415.0;
const DRIVER_AMPS: f64 = 0.004;
/// What the reverb transformer and tank look like to the driver, as a resistance.
const DRIVER_LOAD: f64 = 25_000.0;
/// Volts out of the tank for each volt of swing on the driver's plate.
const TANK_GAIN: f64 = 0.000_15;
/// Half the primary's swing for each volt at the speaker: 6.6 kΩ to 8 Ω.
const TURNS: f64 = 14.4;
/// Samples between moves of the tremolo's light-dependent resistor.
const TREMOLO_EVERY: usize = 64;

/// The first tube, the tone stack and the volume control.
pub struct Front {
    pub circuit: Circuit,
    treble: [usize; 2],
    bass: usize,
    volume: [usize; 2],
}

impl Front {
    const JACK: usize = 1;
    const GRID: usize = 2;
    const CATHODE: usize = 3;
    const PLATE: usize = 4;
    const RAIL: usize = 5;
    const TREBLE_TOP: usize = 6;
    const SLOPE: usize = 7;
    const TOP: usize = 8;
    const TREBLE_FOOT: usize = 9;
    const MIDDLE: usize = 10;
    pub const WIPER: usize = 11;

    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(11, rate);
        c.input(Self::JACK);
        c.supply(Self::RAIL, PREAMP_VOLTS);
        c.resistor(Self::JACK, Self::GRID, 34_000.0);
        c.triode(T12AX7, Self::GRID, Self::PLATE, Self::CATHODE);
        c.resistor(Self::RAIL, Self::PLATE, 100_000.0);
        c.resistor(Self::CATHODE, GROUND, 1_500.0);
        c.capacitor(Self::CATHODE, GROUND, 25e-6);
        // ANCHOR: stack
        c.capacitor(Self::PLATE, Self::TREBLE_TOP, 250e-12);
        c.resistor(Self::PLATE, Self::SLOPE, 100_000.0);
        let treble = [
            c.resistor(Self::TREBLE_TOP, Self::TOP, 125_000.0),
            c.resistor(Self::TOP, Self::TREBLE_FOOT, 125_000.0),
        ];
        c.capacitor(Self::SLOPE, Self::TREBLE_FOOT, 0.1e-6);
        let bass = c.resistor(Self::TREBLE_FOOT, Self::MIDDLE, 62_500.0);
        c.capacitor(Self::SLOPE, Self::MIDDLE, 0.047e-6);
        // No middle control: a fixed resistor.
        c.resistor(Self::MIDDLE, GROUND, 6_800.0);
        // ANCHOR_END: stack
        let volume = [
            c.resistor(Self::TOP, Self::WIPER, 750_000.0),
            c.resistor(Self::WIPER, GROUND, 250_000.0),
        ];
        c.capacitor(Self::TOP, Self::WIPER, 47e-12);
        c.settle(0.0);
        Front {
            circuit: c,
            treble,
            bass,
            volume,
        }
    }

    /// All from 0 to 1. The volume and bass pots have an audio taper.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64) {
        let c = &mut self.circuit;
        let at = volume * volume;
        c.set_resistor(self.volume[0], 1e6 * (1.0 - at) + 100.0);
        c.set_resistor(self.volume[1], 1e6 * at + 100.0);
        c.set_resistor(self.treble[0], 250_000.0 * (1.0 - treble) + 100.0);
        c.set_resistor(self.treble[1], 250_000.0 * treble + 100.0);
        c.set_resistor(self.bass, 250_000.0 * bass * bass + 100.0);
    }
}

/// The second tube, where the dry signal splits off to the reverb, and the tube after the point
/// where it comes back.
pub struct Mixer {
    pub circuit: Circuit,
    source: usize,
    back: usize,
    tremolo: usize,
}

impl Mixer {
    const FROM: usize = 1;
    const GRID: usize = 2;
    const CATHODE: usize = 3;
    const PLATE: usize = 4;
    const RAIL: usize = 5;
    const SPLIT: usize = 6;
    pub const SEND: usize = 7;
    const GRID2: usize = 8;
    const CATHODE2: usize = 9;
    const PLATE2: usize = 10;
    const JOIN: usize = 11;
    pub const OUT: usize = 12;
    const RETURN: usize = 13;

    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(13, rate);
        c.input(Self::FROM);
        c.supply(Self::RAIL, PREAMP_VOLTS);
        let back = c.supply(Self::RETURN, 0.0);
        let source = c.resistor(Self::FROM, Self::GRID, 190_000.0);
        c.triode(T12AX7, Self::GRID, Self::PLATE, Self::CATHODE);
        c.resistor(Self::RAIL, Self::PLATE, 100_000.0);
        // Half of a shared 820 Ω and 25 µF, here and below.
        c.resistor(Self::CATHODE, GROUND, 1_640.0);
        c.capacitor(Self::CATHODE, GROUND, 12.5e-6);
        c.capacitor(Self::PLATE, Self::SPLIT, 0.02e-6);
        // ANCHOR: split
        // To the reverb driver, through a capacitor small enough to keep the bass out of it.
        c.capacitor(Self::SPLIT, Self::SEND, 500e-12);
        c.resistor(Self::SEND, GROUND, 1e6);
        // Dry, through 3.3 MΩ: much weaker, so that the reverb has something to mix with.
        c.resistor(Self::SPLIT, Self::GRID2, 3_300_000.0);
        c.capacitor(Self::SPLIT, Self::GRID2, 10e-12);
        // Wet, from the reverb knob.
        c.resistor(Self::RETURN, Self::GRID2, 470_000.0);
        c.resistor(Self::GRID2, GROUND, 220_000.0);
        // ANCHOR_END: split
        c.triode(T12AX7, Self::GRID2, Self::PLATE2, Self::CATHODE2);
        c.resistor(Self::RAIL, Self::PLATE2, 100_000.0);
        c.resistor(Self::CATHODE2, GROUND, 1_640.0);
        c.capacitor(Self::CATHODE2, GROUND, 12.5e-6);
        c.capacitor(Self::PLATE2, Self::JOIN, 0.1e-6);
        // The tremolo pulls the signal down here.
        let tremolo = c.resistor(Self::JOIN, GROUND, 1e9);
        c.resistor(Self::JOIN, Self::OUT, 220_000.0);
        // The other channel, idle: its mixing resistor and what is behind it.
        c.resistor(Self::OUT, GROUND, 260_000.0);
        c.settle(0.0);
        Mixer {
            circuit: c,
            source,
            back,
            tremolo,
        }
    }

    /// The volume pot, seen from the second grid as a resistance.
    pub fn set_volume(&mut self, volume: f64) {
        let at = volume * volume;
        // The tone stack and plate look like about 250 kΩ above the pot.
        let above = 250_000.0 + 1e6 * (1.0 - at);
        let below = 1e6 * at;
        self.circuit
            .set_resistor(self.source, above * below / (above + below) + 100.0);
    }

    pub fn advance(&mut self, volts: f64, returned: f64) {
        self.circuit.set_supply(self.back, returned);
        self.circuit.advance(volts);
    }
}

/// The 12AT7 that shakes the springs, both halves side by side, into a transformer.
pub struct Driver {
    pub circuit: Circuit,
}

impl Driver {
    pub const PLATE: usize = 3;

    pub fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const CATHODE: usize = 2;
        const RAIL: usize = 4;
        let mut c = Circuit::new(4, rate);
        c.input(FROM);
        // A transformer holds the plate at the supply voltage and yet loads the signal. A
        // resistor does the same if it hangs from a supply that much higher.
        c.supply(RAIL, DRIVER_VOLTS + DRIVER_AMPS * DRIVER_LOAD);
        c.triode(T12AT7_PAIR, FROM, Self::PLATE, CATHODE);
        c.resistor(RAIL, Self::PLATE, DRIVER_LOAD);
        c.resistor(CATHODE, GROUND, 2_200.0);
        c.capacitor(CATHODE, GROUND, 25e-6);
        c.settle(0.0);
        Driver { circuit: c }
    }
}

/// The tube that brings the tank's faint signal back up, and the reverb knob.
pub struct Recovery {
    pub circuit: Circuit,
    knob: [usize; 2],
}

impl Recovery {
    pub const WIPER: usize = 5;

    pub fn new(rate: f64) -> Self {
        const GRID: usize = 1;
        const CATHODE: usize = 2;
        const PLATE: usize = 3;
        const TOP: usize = 4;
        const RAIL: usize = 6;
        let mut c = Circuit::new(6, rate);
        c.input(GRID);
        c.supply(RAIL, PREAMP_VOLTS);
        c.triode(T12AX7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 100_000.0);
        c.resistor(CATHODE, GROUND, 1_640.0);
        c.capacitor(CATHODE, GROUND, 12.5e-6);
        c.capacitor(PLATE, TOP, 0.003e-6);
        let knob = [
            c.resistor(TOP, Self::WIPER, 50_000.0),
            c.resistor(Self::WIPER, GROUND, 50_000.0),
        ];
        // What the wiper feeds.
        c.resistor(Self::WIPER, GROUND, 620_000.0);
        c.settle(0.0);
        Recovery { circuit: c, knob }
    }

    pub fn set(&mut self, reverb: f64) {
        let c = &mut self.circuit;
        c.set_resistor(self.knob[0], 100_000.0 * (1.0 - reverb) + 10.0);
        c.set_resistor(self.knob[1], 100_000.0 * reverb + 10.0);
    }
}

/// The long-tailed pair, a 12AT7, with feedback from the speaker.
pub struct Inverter {
    pub circuit: Circuit,
    speaker: usize,
}

impl Inverter {
    const SIGNAL: usize = 1;
    const IN: usize = 2;
    const GRID_A: usize = 3;
    const GRID_B: usize = 4;
    const CATHODES: usize = 5;
    const PLATE_A: usize = 6;
    const PLATE_B: usize = 7;
    const JOIN: usize = 8;
    const TAIL: usize = 9;
    const SPEAKER: usize = 10;
    const SUPPLY: usize = 11;

    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(11, rate);
        c.input(Self::SIGNAL);
        c.supply(Self::SUPPLY, INVERTER_VOLTS);
        let speaker = c.follower(Self::SPEAKER, Self::PLATE_A, Self::PLATE_B, 0.0);
        // ANCHOR: pair
        c.resistor(Self::SIGNAL, Self::IN, 125_000.0);
        c.capacitor(Self::IN, Self::GRID_A, 0.001e-6);
        c.resistor(Self::GRID_A, Self::JOIN, 1e6);
        c.resistor(Self::GRID_B, Self::JOIN, 1e6);
        c.capacitor(Self::GRID_B, Self::TAIL, 0.1e-6);
        c.triode(T12AT7, Self::GRID_A, Self::PLATE_A, Self::CATHODES);
        c.triode(T12AT7, Self::GRID_B, Self::PLATE_B, Self::CATHODES);
        c.resistor(Self::SUPPLY, Self::PLATE_A, 82_000.0);
        c.resistor(Self::SUPPLY, Self::PLATE_B, 100_000.0);
        c.resistor(Self::CATHODES, Self::JOIN, 470.0);
        c.resistor(Self::JOIN, Self::TAIL, 22_000.0);
        c.resistor(Self::SPEAKER, Self::TAIL, 820.0);
        c.resistor(Self::TAIL, GROUND, 47.0);
        // ANCHOR_END: pair
        c.settle(0.0);
        Inverter {
            circuit: c,
            speaker,
        }
    }

    pub fn plates(&self) -> (f64, f64) {
        (
            self.circuit.voltage(Self::PLATE_A),
            self.circuit.voltage(Self::PLATE_B),
        )
    }
}

/// The tremolo's oscillator, its neon lamp and the resistor that the lamp lights.
struct Tremolo {
    speed: f64,
    intensity: f64,
    phase: f64,
    /// How brightly the resistor still "sees" the lamp: it answers quickly and forgets slowly.
    lit: f64,
    count: usize,
    rate: f64,
}

impl Tremolo {
    // ANCHOR: tremolo
    /// The resistance to ground this sample, when it is time to move it.
    fn advance(&mut self) -> Option<f64> {
        self.count = (self.count + 1) % TREMOLO_EVERY;
        if self.count != 0 {
            return None;
        }
        let step = TREMOLO_EVERY as f64 / self.rate;
        self.phase = (self.phase + self.speed * step) % 1.0;
        // The lamp lights only near the top of each swing.
        let lamp = (((TAU * self.phase).sin() - 0.2) / 0.8).max(0.0);
        let seconds = if lamp > self.lit { 0.008 } else { 0.03 };
        self.lit = flush(self.lit + (lamp - self.lit) * (step / seconds).min(1.0));
        let conductance = self.intensity * self.lit / 20_000.0;
        Some(1.0 / conductance.max(1e-9))
    }
    // ANCHOR_END: tremolo
}

pub struct Blackface {
    pub front: Front,
    pub mixer: Mixer,
    pub driver: Driver,
    tank: Tank,
    pub recovery: Recovery,
    pub inverter: Inverter,
    power: PushPull,
    tremolo: Tremolo,
    loop_gain: f64,
    driver_rest: f64,
}

impl Blackface {
    pub fn new(rate: f64) -> Self {
        let driver = Driver::new(rate);
        let inverter = Inverter::new(rate);
        let (a, b) = inverter.plates();
        let power = PushPull::new(DELUXE_REVERB_POWER, rate, a, b);
        let mut amp = Blackface {
            front: Front::new(rate),
            mixer: Mixer::new(rate),
            driver_rest: driver.circuit.voltage(Driver::PLATE),
            driver,
            tank: Tank::new(rate),
            recovery: Recovery::new(rate),
            tremolo: Tremolo {
                speed: 5.0,
                intensity: 0.0,
                phase: 0.0,
                lit: 0.0,
                count: 0,
                rate,
            },
            // Wired so that it opposes the signal.
            loop_gain: -power.gain(a, b) / TURNS,
            inverter,
            power,
        };
        let inverter = &mut amp.inverter;
        inverter.circuit.set_gain(inverter.speaker, amp.loop_gain);
        amp.close_loop(0.0);
        amp.set(0.4, 0.5, 0.5);
        amp.set_effects(0.3, 0.5, 0.0);
        amp
    }

    /// All from 0 to 1.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64) {
        self.front.set(volume, treble, bass);
        self.mixer.set_volume(volume);
    }

    /// All from 0 to 1.
    pub fn set_effects(&mut self, reverb: f64, speed: f64, intensity: f64) {
        self.recovery.set(reverb);
        self.tremolo.speed = 3.0 + 7.0 * speed;
        self.tremolo.intensity = intensity;
    }

    /// Tells the inverter where the speaker will be if the plates stay put.
    fn close_loop(&mut self, speaker: f64) {
        let (a, b) = self.inverter.plates();
        let off = speaker - self.loop_gain * (a - b);
        self.inverter.circuit.set_supply(self.inverter.speaker, off);
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, about ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.front.circuit.advance(volts);
        let returned = self.recovery.circuit.voltage(Recovery::WIPER);
        if let Some(ohms) = self.tremolo.advance() {
            self.mixer.circuit.set_resistor(self.mixer.tremolo, ohms);
        }
        self.mixer
            .advance(self.front.circuit.voltage(Front::WIPER), returned);
        self.driver
            .circuit
            .advance(self.mixer.circuit.voltage(Mixer::SEND));
        let shake = self.driver.circuit.voltage(Driver::PLATE) - self.driver_rest;
        self.recovery
            .circuit
            .advance(self.tank.advance(shake * TANK_GAIN));
        self.inverter
            .circuit
            .advance(self.mixer.circuit.voltage(Mixer::OUT));
        let (a, b) = self.inverter.plates();
        let out = self.power.advance(a, b);
        self.close_loop(-self.power.coming() / TURNS);
        out
    }
}
