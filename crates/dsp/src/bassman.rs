//! A big tweed combo in the manner of the Fender Bassman 5F6-A: the bright channel, a cathode
//! follower driving the tone controls, a two-tube phase inverter with feedback from the speaker,
//! and a pair of 6L6-type output tubes. Values from the maker's schematic.

use crate::circuit::{Circuit, GROUND};
use crate::power::{BASSMAN, PushPull};
use crate::tubes::{T12AX7, T12AY7};

const PREAMP_VOLTS: f64 = 325.0;
const INVERTER_VOLTS: f64 = 385.0;

/// The first tube and the volume control.
pub struct Input {
    pub circuit: Circuit,
    up: usize,
    down: usize,
}

impl Input {
    pub const PLATE: usize = 4;
    /// Where the second tube's grid would connect.
    const MIX: usize = 7;

    fn new(rate: f64) -> Self {
        const JACK: usize = 1;
        const GRID: usize = 2;
        const CATHODE: usize = 3;
        const TOP: usize = 5;
        const WIPER: usize = 6;
        const RAIL: usize = 8;
        let mut c = Circuit::new(8, rate);
        c.input(JACK);
        c.supply(RAIL, PREAMP_VOLTS);
        c.resistor(JACK, GRID, 34_000.0);
        c.triode(T12AY7, GRID, Self::PLATE, CATHODE);
        c.resistor(RAIL, Self::PLATE, 100_000.0);
        // Half of a shared 820 Ω and 250 µF, as in the Deluxe.
        c.resistor(CATHODE, GROUND, 1_640.0);
        c.capacitor(CATHODE, GROUND, 125e-6);
        c.capacitor(Self::PLATE, TOP, 0.02e-6);
        let up = c.resistor(TOP, WIPER, 500_000.0);
        let down = c.resistor(WIPER, GROUND, 500_000.0);
        c.capacitor(TOP, WIPER, 100e-12);
        // Two 270 kΩ resistors mix the channels. The other channel is turned right down, so its
        // one goes to ground.
        c.resistor(WIPER, Self::MIX, 270_000.0);
        c.resistor(Self::MIX, GROUND, 270_000.0);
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
const GRID: usize = 2;
const CATHODE: usize = 3;
const PLATE: usize = 4;
const FOLLOWER: usize = 5;
const RAIL: usize = 6;
const TREBLE_TOP: usize = 7;
const SLOPE: usize = 8;
const OUT: usize = 9;
const TREBLE_FOOT: usize = 10;
const MID_TOP: usize = 11;
const MID_WIPER: usize = 12;

/// The second gain stage, the cathode follower and the tone stack.
pub struct Tone {
    pub circuit: Circuit,
    source: usize,
    treble: [usize; 2],
    bass: usize,
    middle: [usize; 2],
}

impl Tone {
    fn new(rate: f64) -> Self {
        let mut c = Circuit::new(12, rate);
        c.input(FROM);
        c.supply(RAIL, PREAMP_VOLTS);
        // ANCHOR: follower
        // The first circuit's output, through the resistance it appears to have.
        let source = c.resistor(FROM, GRID, 135_000.0);
        c.triode(T12AX7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 100_000.0);
        c.resistor(CATHODE, GROUND, 820.0);
        // The follower: no voltage gain, but it can push the tone controls without sagging.
        c.triode(T12AX7, PLATE, RAIL, FOLLOWER);
        c.resistor(FOLLOWER, GROUND, 100_000.0);
        // ANCHOR_END: follower
        // ANCHOR: stack
        c.capacitor(FOLLOWER, TREBLE_TOP, 250e-12);
        c.resistor(FOLLOWER, SLOPE, 56_000.0);
        let treble = [
            c.resistor(TREBLE_TOP, OUT, 125_000.0),
            c.resistor(OUT, TREBLE_FOOT, 125_000.0),
        ];
        c.capacitor(SLOPE, TREBLE_FOOT, 0.02e-6);
        let bass = c.resistor(TREBLE_FOOT, MID_TOP, 250_000.0);
        c.capacitor(SLOPE, MID_WIPER, 0.02e-6);
        let middle = [
            c.resistor(MID_TOP, MID_WIPER, 12_500.0),
            c.resistor(MID_WIPER, GROUND, 12_500.0),
        ];
        // ANCHOR_END: stack
        c.settle(0.0);
        Tone {
            circuit: c,
            source,
            treble,
            bass,
            middle,
        }
    }

    fn set(&mut self, treble: f64, bass: f64, middle: f64) {
        let c = &mut self.circuit;
        c.set_resistor(self.treble[0], 250_000.0 * (1.0 - treble) + 100.0);
        c.set_resistor(self.treble[1], 250_000.0 * treble + 100.0);
        // The bass pot has an audio taper.
        c.set_resistor(self.bass, 1e6 * bass * bass + 100.0);
        c.set_resistor(self.middle[0], 25_000.0 * (1.0 - middle) + 100.0);
        c.set_resistor(self.middle[1], 25_000.0 * middle + 100.0);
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
const TAIL: usize = 8;
const KNOB: usize = 9;
const SPEAKER: usize = 10;
const SUPPLY: usize = 11;

/// The "long-tailed pair": two triodes sharing what flows through their cathodes, so that what
/// one gains the other loses. The speaker's signal comes back to the second one's grid.
pub struct Inverter {
    pub circuit: Circuit,
    speaker: usize,
    presence: [usize; 2],
}

impl Inverter {
    fn new(rate: f64) -> Self {
        let mut c = Circuit::new(11, rate);
        c.input(SIGNAL);
        c.supply(SUPPLY, INVERTER_VOLTS);
        let speaker = c.supply(SPEAKER, 0.0);
        // ANCHOR: pair
        c.capacitor(SIGNAL, GRID_A, 0.02e-6);
        c.resistor(GRID_A, JOIN, 1e6);
        c.resistor(GRID_B, JOIN, 1e6);
        c.capacitor(GRID_B, TAIL, 0.1e-6);
        c.triode(T12AX7, GRID_A, PLATE_A, CATHODES);
        c.triode(T12AX7, GRID_B, PLATE_B, CATHODES);
        c.resistor(SUPPLY, PLATE_A, 82_000.0);
        c.resistor(SUPPLY, PLATE_B, 100_000.0);
        c.capacitor(PLATE_A, PLATE_B, 47e-12);
        c.resistor(CATHODES, JOIN, 470.0);
        c.resistor(JOIN, TAIL, 10_000.0);
        // Negative feedback from the speaker. The presence control shunts its highs away, and
        // what is not fed back comes out louder.
        c.resistor(SPEAKER, TAIL, 27_000.0);
        let presence = [
            c.resistor(TAIL, KNOB, 3_500.0),
            c.resistor(KNOB, GROUND, 1_500.0),
        ];
        c.capacitor(KNOB, GROUND, 0.1e-6);
        // ANCHOR_END: pair
        c.settle(0.0);
        Inverter {
            circuit: c,
            speaker,
            presence,
        }
    }

    fn set_presence(&mut self, presence: f64) {
        self.circuit
            .set_resistor(self.presence[0], 5_000.0 * (1.0 - presence) + 50.0);
        self.circuit
            .set_resistor(self.presence[1], 5_000.0 * presence + 50.0);
    }

    pub fn plates(&self) -> (f64, f64) {
        (self.circuit.voltage(PLATE_A), self.circuit.voltage(PLATE_B))
    }
}

/// The transformer's turns: primary half-swing volts per volt at the speaker's 2 Ω.
const TURNS: f64 = 22.9;

pub struct Bassman {
    pub input: Input,
    pub tone: Tone,
    pub inverter: Inverter,
    power: PushPull,
    /// The speaker's signal on its way back, a sample late and short of the very top.
    back: f64,
    smooth: f64,
    feedback: bool,
}

impl Bassman {
    pub fn new(rate: f64) -> Self {
        let input = Input::new(rate);
        let tone = Tone::new(rate);
        let inverter = Inverter::new(rate);
        let (a, b) = inverter.plates();
        let mut amp = Bassman {
            input,
            tone,
            inverter,
            power: PushPull::new(BASSMAN, rate, a, b),
            back: 0.0,
            // A real transformer's limit, here about 15 kHz. It also keeps the loop steady.
            smooth: 1.0 - (-std::f64::consts::TAU * 15_000.0 / rate).exp(),
            feedback: true,
        };
        amp.set(0.4, 0.5, 0.5, 0.5, 0.3);
        amp
    }

    /// All from 0 to 1.
    pub fn set(&mut self, volume: f64, treble: f64, bass: f64, middle: f64, presence: f64) {
        let at = volume * volume;
        self.input
            .circuit
            .set_resistor(self.input.up, 1e6 * (1.0 - at) + 100.0);
        self.input
            .circuit
            .set_resistor(self.input.down, 1e6 * at + 100.0);
        // The plate and its load look like about 30 kΩ behind the volume pot.
        let above = 30_000.0 + 1e6 * (1.0 - at);
        let below = 1e6 * at;
        let wiper = above * below / (above + below);
        self.tone.circuit.set_resistor(
            self.tone.source,
            (270_000.0 + wiper) * 270_000.0 / (540_000.0 + wiper),
        );
        self.tone.set(treble, bass, middle);
        self.inverter.set_presence(presence);
    }

    /// Opens the feedback loop, to hear what it does.
    pub fn set_feedback(&mut self, on: bool) {
        self.feedback = on;
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.input.circuit.advance(volts);
        self.tone
            .circuit
            .advance(self.input.circuit.voltage(Input::MIX));
        let inverter = &mut self.inverter;
        let back = if self.feedback { self.back } else { 0.0 };
        inverter.circuit.set_supply(inverter.speaker, back);
        inverter.circuit.advance(self.tone.circuit.voltage(OUT));
        let (a, b) = inverter.plates();
        let out = self.power.advance(a, b);
        // Wired so that it opposes the signal.
        let speaker = -self.power.swing() / TURNS;
        self.back += self.smooth * (speaker - self.back);
        out
    }
}
