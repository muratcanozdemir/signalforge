//! Three amps of one family. The Fender Bassman 5F6-A; Marshall's JTM45, which copied it; and
//! the Marshall 1959 "Plexi" that grew out of that. Each has the bright channel, a cathode
//! follower driving the tone controls, a two-tube phase inverter with feedback from the speaker,
//! and output tubes in push-pull. Values from their schematics.

use crate::circuit::{Circuit, GROUND};
use crate::power::{BASSMAN_POWER, JTM45_POWER, PLEXI_POWER, PushPull, Stage};
use crate::tubes::{T12AX7, T12AY7, Triode};

/// How the presence control keeps highs out of the feedback.
#[derive(Clone, Copy)]
pub enum Presence {
    /// A 5 kΩ pot under the tail, with a capacitor from its wiper.
    Pot,
    /// A fixed 4.7 kΩ under the tail, with a capacitor and a variable resistor beside it, of
    /// this many ohms at most.
    Beside(f64),
}

/// The parts that differ.
#[derive(Clone, Copy)]
pub struct Design {
    first: Triode,
    first_volts: f64,
    /// Ohms and farads under the first cathode.
    first_cathode: (f64, f64),
    coupling: f64,
    bright: f64,
    mix: f64,
    /// A capacitor across the mixing resistor, or zero.
    mix_bypass: f64,
    second_volts: f64,
    second_cathode: f64,
    /// A capacitor across that, or zero.
    second_bypass: f64,
    treble: f64,
    slope: f64,
    shelf: f64,
    inverter_volts: f64,
    feedback: f64,
    presence: Presence,
    /// The transformer: half the primary's swing for each volt at the feedback tap.
    turns: f64,
    pub power: Stage,
}

// ANCHOR: designs
pub const BASSMAN: Design = Design {
    first: T12AY7,
    first_volts: 325.0,
    // Half of a shared 820 Ω and 250 µF, as in the Deluxe.
    first_cathode: (1_640.0, 125e-6),
    coupling: 0.02e-6,
    bright: 100e-12,
    mix: 270_000.0,
    mix_bypass: 0.0,
    second_volts: 325.0,
    second_cathode: 820.0,
    second_bypass: 0.0,
    treble: 250e-12,
    slope: 56_000.0,
    shelf: 0.02e-6,
    inverter_volts: 385.0,
    feedback: 27_000.0,
    presence: Presence::Pot,
    turns: 22.9, // 4 kΩ to 2 Ω
    power: BASSMAN_POWER,
};

/// The copy: a hotter first tube, and feedback from the 16 Ω tap, nearly three times as much.
pub const JTM45: Design = Design {
    first: T12AX7,
    first_volts: 320.0,
    second_volts: 320.0,
    bright: 500e-12,
    treble: 270e-12,
    inverter_volts: 365.0,
    turns: 10.2, // 6.6 kΩ to 16 Ω
    power: JTM45_POWER,
    ..BASSMAN
};

/// The "Plexi": the bright channel now loses bass from the start, and there is far more power.
pub const PLEXI: Design = Design {
    first: T12AX7,
    first_volts: 260.0,
    first_cathode: (2_700.0, 0.68e-6),
    coupling: 0.0022e-6,
    bright: 5_000e-12,
    mix: 470_000.0,
    mix_bypass: 470e-12,
    second_volts: 275.0,
    second_cathode: 820.0,
    second_bypass: 0.68e-6,
    treble: 470e-12,
    slope: 33_000.0,
    shelf: 0.022e-6,
    inverter_volts: 320.0,
    feedback: 100_000.0,
    presence: Presence::Beside(22_000.0),
    turns: 7.3, // 1.7 kΩ to 8 Ω
    power: PLEXI_POWER,
};
/// The phase inverter and transformer of the JCM800 2203: the Plexi's, with a smaller presence
/// control. Only those parts of the design are used.
pub const JCM800: Design = Design {
    presence: Presence::Beside(5_000.0),
    ..PLEXI
};
// ANCHOR_END: designs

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

    fn new(of: &Design, rate: f64) -> Self {
        const JACK: usize = 1;
        const GRID: usize = 2;
        const CATHODE: usize = 3;
        const TOP: usize = 5;
        const WIPER: usize = 6;
        const RAIL: usize = 8;
        let mut c = Circuit::new(8, rate);
        c.input(JACK);
        c.supply(RAIL, of.first_volts);
        c.resistor(JACK, GRID, 34_000.0);
        c.triode(of.first, GRID, Self::PLATE, CATHODE);
        c.resistor(RAIL, Self::PLATE, 100_000.0);
        c.resistor(CATHODE, GROUND, of.first_cathode.0);
        c.capacitor(CATHODE, GROUND, of.first_cathode.1);
        c.capacitor(Self::PLATE, TOP, of.coupling);
        let up = c.resistor(TOP, WIPER, 500_000.0);
        let down = c.resistor(WIPER, GROUND, 500_000.0);
        c.capacitor(TOP, WIPER, of.bright);
        // Two resistors mix the channels. The other channel is turned right down, so its one
        // goes to ground.
        c.resistor(WIPER, Self::MIX, of.mix);
        c.resistor(Self::MIX, GROUND, of.mix);
        if of.mix_bypass > 0.0 {
            c.capacitor(WIPER, Self::MIX, of.mix_bypass);
        }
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
    fn new(of: &Design, rate: f64) -> Self {
        let mut c = Circuit::new(12, rate);
        c.input(FROM);
        c.supply(RAIL, of.second_volts);
        // ANCHOR: follower
        // The first circuit's output, through the resistance it appears to have.
        let source = c.resistor(FROM, GRID, 135_000.0);
        c.triode(T12AX7, GRID, PLATE, CATHODE);
        c.resistor(RAIL, PLATE, 100_000.0);
        c.resistor(CATHODE, GROUND, of.second_cathode);
        if of.second_bypass > 0.0 {
            c.capacitor(CATHODE, GROUND, of.second_bypass);
        }
        // The follower: no voltage gain, but it can push the tone controls without sagging.
        c.triode(T12AX7, PLATE, RAIL, FOLLOWER);
        c.resistor(FOLLOWER, GROUND, 100_000.0);
        // ANCHOR_END: follower
        // ANCHOR: stack
        c.capacitor(FOLLOWER, TREBLE_TOP, of.treble);
        c.resistor(FOLLOWER, SLOPE, of.slope);
        let treble = [
            c.resistor(TREBLE_TOP, OUT, 125_000.0),
            c.resistor(OUT, TREBLE_FOOT, 125_000.0),
        ];
        c.capacitor(SLOPE, TREBLE_FOOT, of.shelf);
        let bass = c.resistor(TREBLE_FOOT, MID_TOP, 250_000.0);
        c.capacitor(SLOPE, MID_WIPER, of.shelf);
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
    pub(crate) speaker: usize,
    presence: [usize; 2],
    kind: Presence,
}

impl Inverter {
    pub(crate) fn new(of: &Design, rate: f64) -> Self {
        let mut c = Circuit::new(11, rate);
        c.input(SIGNAL);
        c.supply(SUPPLY, of.inverter_volts);
        // The speaker's voltage: what the output stage will make of the two plates, as part of
        // this circuit so that the loop closes without a delay.
        let speaker = c.follower(SPEAKER, PLATE_A, PLATE_B, 0.0);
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
        c.resistor(SPEAKER, TAIL, of.feedback);
        let presence = match of.presence {
            Presence::Pot => {
                let pot = [
                    c.resistor(TAIL, KNOB, 3_500.0),
                    c.resistor(KNOB, GROUND, 1_500.0),
                ];
                c.capacitor(KNOB, GROUND, 0.1e-6);
                pot
            }
            Presence::Beside(_) => {
                let fixed = c.resistor(TAIL, GROUND, 4_700.0);
                c.capacitor(TAIL, KNOB, 0.1e-6);
                [fixed, c.resistor(KNOB, GROUND, 15_000.0)]
            }
        };
        // ANCHOR_END: pair
        c.settle(0.0);
        Inverter {
            circuit: c,
            speaker,
            presence,
            kind: of.presence,
        }
    }

    pub(crate) fn set_presence(&mut self, presence: f64) {
        let [one, two] = self.presence;
        match self.kind {
            Presence::Pot => {
                self.circuit
                    .set_resistor(one, 5_000.0 * (1.0 - presence) + 50.0);
                self.circuit.set_resistor(two, 5_000.0 * presence + 50.0);
            }
            Presence::Beside(ohms) => {
                self.circuit
                    .set_resistor(two, ohms * (1.0 - presence) + 50.0);
            }
        }
    }

    pub fn plates(&self) -> (f64, f64) {
        (self.circuit.voltage(PLATE_A), self.circuit.voltage(PLATE_B))
    }
}

pub struct Head {
    design: Design,
    pub input: Input,
    pub tone: Tone,
    pub inverter: Inverter,
    power: PushPull,
    /// Speaker volts for each volt between the inverter's plates, when playing quietly.
    loop_gain: f64,
    /// The same, or zero with the loop opened.
    feedback: f64,
}

impl Head {
    pub fn new(design: Design, rate: f64) -> Self {
        let input = Input::new(&design, rate);
        let tone = Tone::new(&design, rate);
        let inverter = Inverter::new(&design, rate);
        let (a, b) = inverter.plates();
        let power = PushPull::new(design.power, rate, a, b);
        let mut amp = Head {
            design,
            input,
            tone,
            inverter,
            power,
            // Wired so that it opposes the signal.
            loop_gain: -power.gain(a, b) / design.turns,
            feedback: 0.0,
        };
        amp.set_feedback(true);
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
        let mix = self.design.mix;
        self.tone
            .circuit
            .set_resistor(self.tone.source, (mix + wiper) * mix / (2.0 * mix + wiper));
        self.tone.set(treble, bass, middle);
        self.inverter.set_presence(presence);
    }

    /// Opens the feedback loop, to hear what it does.
    pub fn set_feedback(&mut self, on: bool) {
        let gain = if on { self.loop_gain } else { 0.0 };
        let inverter = &mut self.inverter;
        inverter.circuit.set_gain(inverter.speaker, gain);
        self.feedback = gain;
        self.close_loop(0.0);
    }

    /// Tells the circuit where the speaker's voltage will be if the plates stay put, leaving it to
    /// work out the change that their moving makes.
    fn close_loop(&mut self, speaker: f64) {
        let (a, b) = self.inverter.plates();
        let off = speaker - self.feedback * (a - b);
        self.inverter.circuit.set_supply(self.inverter.speaker, off);
    }

    // ANCHOR: loop
    pub fn advance(&mut self, volts: f64) -> f64 {
        self.input.circuit.advance(volts);
        self.tone
            .circuit
            .advance(self.input.circuit.voltage(Input::MIX));
        self.inverter
            .circuit
            .advance(self.tone.circuit.voltage(OUT));
        let (a, b) = self.inverter.plates();
        let out = self.power.advance(a, b);
        // The inverter cannot be solved together with the output stage, so it is given a guess
        // at the speaker: where the load is heading by itself, plus this sample's small-signal
        // response. With the output stage clipping the guess is wrong, but by less each sample.
        if self.feedback != 0.0 {
            self.close_loop(-self.power.coming() / self.design.turns);
        }
        out
    }
    // ANCHOR_END: loop
}
