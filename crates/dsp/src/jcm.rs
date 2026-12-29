//! A high-gain head in the manner of the Marshall JCM800 2203: three stages of distortion in a
//! row, then a tone stack and a "master volume" before a 100 W output stage. Values from the
//! drawing of the American version, with 6550 output tubes.

use crate::circuit::{Circuit, GROUND};
use crate::head::{Inverter, JCM800};
use crate::power::{JCM800_POWER, PushPull};
use crate::tubes::T12AX7;

const FIRST_VOLTS: f64 = 320.0;
const SECOND_VOLTS: f64 = 300.0;

/// The first two tubes, with the gain control between them.
pub struct Gain {
    pub circuit: Circuit,
    up: usize,
    down: usize,
}

impl Gain {
    const JACK: usize = 1;
    const GRID: usize = 2;
    const CATHODE: usize = 3;
    pub const PLATE: usize = 4;
    const RAIL: usize = 5;
    const COUPLED: usize = 6;
    const TOP: usize = 7;
    pub const WIPER: usize = 8;
    const CATHODE2: usize = 9;
    pub const PLATE2: usize = 10;

    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(10, rate);
        c.input(Self::JACK);
        c.supply(Self::RAIL, FIRST_VOLTS);
        c.resistor(Self::JACK, Self::GRID, 68_000.0);
        c.triode(T12AX7, Self::GRID, Self::PLATE, Self::CATHODE);
        c.resistor(Self::RAIL, Self::PLATE, 100_000.0);
        c.resistor(Self::CATHODE, GROUND, 2_700.0);
        c.capacitor(Self::CATHODE, GROUND, 0.68e-6);
        c.capacitor(Self::PLATE, Self::COUPLED, 0.022e-6);
        c.resistor(Self::COUPLED, Self::TOP, 470_000.0);
        c.capacitor(Self::COUPLED, Self::TOP, 470e-12);
        let up = c.resistor(Self::TOP, Self::WIPER, 500_000.0);
        let down = c.resistor(Self::WIPER, GROUND, 500_000.0);
        c.capacitor(Self::TOP, Self::WIPER, 0.001e-6);
        // ANCHOR: clipper
        // The "cold clipper". So large a cathode resistor, with no capacitor, leaves the tube
        // nearly off at rest: one half of the wave is cut off long before the other.
        c.triode(T12AX7, Self::WIPER, Self::PLATE2, Self::CATHODE2);
        c.resistor(Self::RAIL, Self::PLATE2, 100_000.0);
        c.resistor(Self::CATHODE2, GROUND, 10_000.0);
        // ANCHOR_END: clipper
        c.settle(0.0);
        Gain {
            circuit: c,
            up,
            down,
        }
    }

    /// From 0 to 1, with an audio taper.
    pub fn set(&mut self, gain: f64) {
        let at = gain * gain;
        self.circuit.set_resistor(self.up, 1e6 * (1.0 - at) + 100.0);
        self.circuit.set_resistor(self.down, 1e6 * at + 100.0);
    }
}

/// The third tube, the cathode follower and the tone stack.
pub struct Tone {
    pub circuit: Circuit,
    treble: [usize; 2],
    bass: usize,
    middle: [usize; 2],
}

impl Tone {
    const FROM: usize = 1;
    const COUPLED: usize = 2;
    pub const GRID: usize = 3;
    const CATHODE: usize = 4;
    pub const PLATE: usize = 5;
    const RAIL: usize = 6;
    pub const FOLLOWER: usize = 7;
    const TREBLE_TOP: usize = 8;
    const SLOPE: usize = 9;
    pub const OUT: usize = 10;
    const TREBLE_FOOT: usize = 11;
    const MID_TOP: usize = 12;
    const MID_WIPER: usize = 13;
    const FED: usize = 14;

    pub fn new(rate: f64) -> Self {
        let mut c = Circuit::new(14, rate);
        c.input(Self::FROM);
        c.supply(Self::RAIL, SECOND_VOLTS);
        // The second tube's plate, through the resistance it appears to have.
        c.resistor(Self::FROM, Self::FED, 80_000.0);
        c.capacitor(Self::FED, Self::COUPLED, 0.022e-6);
        c.resistor(Self::COUPLED, Self::GRID, 470_000.0);
        c.capacitor(Self::COUPLED, Self::GRID, 470e-12);
        c.resistor(Self::GRID, GROUND, 470_000.0);
        c.triode(T12AX7, Self::GRID, Self::PLATE, Self::CATHODE);
        c.resistor(Self::RAIL, Self::PLATE, 100_000.0);
        c.resistor(Self::CATHODE, GROUND, 820.0);
        c.triode(T12AX7, Self::PLATE, Self::RAIL, Self::FOLLOWER);
        c.resistor(Self::FOLLOWER, GROUND, 100_000.0);
        c.capacitor(Self::FOLLOWER, Self::TREBLE_TOP, 500e-12);
        c.resistor(Self::FOLLOWER, Self::SLOPE, 33_000.0);
        let treble = [
            c.resistor(Self::TREBLE_TOP, Self::OUT, 125_000.0),
            c.resistor(Self::OUT, Self::TREBLE_FOOT, 125_000.0),
        ];
        c.capacitor(Self::SLOPE, Self::TREBLE_FOOT, 0.022e-6);
        let bass = c.resistor(Self::TREBLE_FOOT, Self::MID_TOP, 250_000.0);
        c.capacitor(Self::SLOPE, Self::MID_WIPER, 0.022e-6);
        let middle = [
            c.resistor(Self::MID_TOP, Self::MID_WIPER, 12_500.0),
            c.resistor(Self::MID_WIPER, GROUND, 12_500.0),
        ];
        // The master volume, which the next stage reads without loading.
        c.resistor(Self::OUT, GROUND, 1e6);
        c.settle(0.0);
        Tone {
            circuit: c,
            treble,
            bass,
            middle,
        }
    }

    /// All from 0 to 1.
    pub fn set(&mut self, treble: f64, bass: f64, middle: f64) {
        let c = &mut self.circuit;
        c.set_resistor(self.treble[0], 250_000.0 * (1.0 - treble) + 100.0);
        c.set_resistor(self.treble[1], 250_000.0 * treble + 100.0);
        c.set_resistor(self.bass, 1e6 * bass * bass + 100.0);
        c.set_resistor(self.middle[0], 25_000.0 * (1.0 - middle) + 100.0);
        c.set_resistor(self.middle[1], 25_000.0 * middle + 100.0);
    }
}

pub struct Jcm {
    pub gain: Gain,
    pub tone: Tone,
    pub inverter: Inverter,
    power: PushPull,
    loop_gain: f64,
    master: f64,
}

impl Jcm {
    pub fn new(rate: f64) -> Self {
        let inverter = Inverter::new(&JCM800, rate);
        let (a, b) = inverter.plates();
        let power = PushPull::new(JCM800_POWER, rate, a, b);
        let mut amp = Jcm {
            gain: Gain::new(rate),
            tone: Tone::new(rate),
            // Wired so that it opposes the signal. The transformer is the Plexi's.
            loop_gain: -power.gain(a, b) / TURNS,
            inverter,
            power,
            master: 0.0,
        };
        let speaker = amp.inverter.speaker;
        amp.inverter.circuit.set_gain(speaker, amp.loop_gain);
        amp.close_loop(0.0);
        amp.set(0.6, 0.5, 0.5, 0.5, 0.3);
        amp.set_master(0.25);
        amp
    }

    /// All from 0 to 1.
    pub fn set(&mut self, gain: f64, treble: f64, bass: f64, middle: f64, presence: f64) {
        self.gain.set(gain);
        self.tone.set(treble, bass, middle);
        self.inverter.set_presence(presence);
    }

    /// From 0 to 1, with an audio taper.
    pub fn set_master(&mut self, master: f64) {
        self.master = master * master;
    }

    /// Tells the inverter where the speaker will be if the plates stay put.
    fn close_loop(&mut self, speaker: f64) {
        let (a, b) = self.inverter.plates();
        let off = speaker - self.loop_gain * (a - b);
        let handle = self.inverter.speaker;
        self.inverter.circuit.set_supply(handle, off);
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, about ±1 at full power.
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.gain.circuit.advance(volts);
        self.tone
            .circuit
            .advance(self.gain.circuit.voltage(Gain::PLATE2));
        // ANCHOR: master
        // After all the distortion: how loud, without changing how distorted.
        self.inverter
            .circuit
            .advance(self.master * self.tone.circuit.voltage(Tone::OUT));
        // ANCHOR_END: master
        let (a, b) = self.inverter.plates();
        let out = self.power.advance(a, b);
        self.close_loop(-self.power.coming() / TURNS);
        out
    }
}

/// Half the primary's swing for each volt at the speaker: 1.7 kΩ to 8 Ω.
const TURNS: f64 = 7.3;
