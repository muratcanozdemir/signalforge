//! A solid-state bass head in the manner of the Gallien-Krueger 800RB: op-amps for the gain and a
//! four-band tone control, one field-effect transistor to grow harmonics, and a big transistor
//! power amplifier. Preamp values from the factory service manual; full-range mode.

use crate::circuit::{Circuit, GROUND};
use crate::jfet::J113;

/// The preamp's two supply rails.
const RAIL_VOLTS: f64 = 15.0;
/// What the zener diodes across the boost control allow.
const ZENER_VOLTS: f64 = 8.9;
/// The voltage into the power amplifier that drives it flat out.
const FULL_VOLTS: f64 = 2.0;
/// Stands for a closed switch and an open one.
const CLOSED: f64 = 1.0;
const OPEN: f64 = 1e9;

fn switch(on: bool) -> f64 {
    if on { CLOSED } else { OPEN }
}

/// The input stage: eleven times, or less of the bass with "lo cut".
struct Input {
    circuit: Circuit,
    lo_cut: usize,
}

const IN_OUT: usize = 5;

impl Input {
    fn new(rate: f64) -> Self {
        const JACK: usize = 1;
        const AFTER: usize = 2;
        const PLUS: usize = 3;
        const MINUS: usize = 4;
        const COUPLED: usize = 6;
        const FOOT: usize = 7;
        let mut c = Circuit::new(7, rate);
        c.input(JACK);
        c.resistor(JACK, AFTER, 12_000.0);
        c.capacitor(AFTER, PLUS, 0.1e-6);
        c.resistor(PLUS, GROUND, 1_000_000.0);
        c.capacitor(PLUS, GROUND, 100e-12);
        c.op_amp(PLUS, MINUS, IN_OUT);
        c.resistor(IN_OUT, MINUS, 33_000.0);
        c.capacitor(IN_OUT, MINUS, 560e-12);
        c.capacitor(MINUS, COUPLED, 10e-6);
        c.capacitor(COUPLED, FOOT, 0.22e-6);
        // The switch shorts the small capacitor, unless the bass is to be cut.
        let lo_cut = c.resistor(COUPLED, FOOT, CLOSED);
        c.resistor(FOOT, GROUND, 3_300.0);
        c.settle(0.0);
        Input { circuit: c, lo_cut }
    }
}

/// The volume control, the two voicing switches and a second gain stage.
struct Voicing {
    circuit: Circuit,
    volume: [usize; 2],
    hi_boost: usize,
    /// The mid contour switch: straight through, or by way of the filter.
    through: usize,
    contoured: usize,
}

const VOICE_OUT: usize = 8;

impl Voicing {
    fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const WIPER: usize = 2;
        const BRIGHT: usize = 3;
        const BEHIND: usize = 4;
        const AFTER: usize = 5;
        const PLUS: usize = 6;
        const MINUS: usize = 7;
        const NOTCH_IN: usize = 9;
        const NOTCH_MID: usize = 10;
        const NOTCH_MINUS: usize = 11;
        const NOTCH_OUT: usize = 12;
        const NOTCHED: usize = 13;
        let mut c = Circuit::new(13, rate);
        c.input(FROM);
        let volume = [
            c.resistor(FROM, WIPER, 25_000.0),
            c.resistor(WIPER, GROUND, 25_000.0),
        ];
        // "Hi boost": a small capacitor that takes treble past the volume control.
        c.capacitor(FROM, BRIGHT, 0.01e-6);
        c.resistor(WIPER, BEHIND, 5_600.0);
        c.resistor(BRIGHT, BEHIND, 470_000.0);
        let hi_boost = c.resistor(BRIGHT, BEHIND, OPEN);
        c.capacitor(WIPER, AFTER, 3.3e-6);
        // ANCHOR: contour
        // "Mid contour": an inverting stage whose own feedback hollows out the middle.
        c.resistor(AFTER, NOTCH_IN, 12_000.0);
        c.capacitor(NOTCH_IN, NOTCH_MID, 4.7e-9);
        c.capacitor(NOTCH_MID, NOTCH_MINUS, 4.7e-9);
        c.resistor(NOTCH_IN, NOTCH_MINUS, 120_000.0);
        c.resistor(NOTCH_MID, NOTCH_OUT, 33_000.0);
        c.resistor(NOTCH_MINUS, NOTCH_OUT, 220_000.0);
        c.capacitor(NOTCH_MINUS, NOTCH_OUT, 560e-12);
        c.op_amp(GROUND, NOTCH_MINUS, NOTCH_OUT);
        c.capacitor(NOTCH_OUT, NOTCHED, 0.22e-6);
        c.resistor(NOTCHED, GROUND, 220_000.0);
        // ANCHOR_END: contour
        let through = c.resistor(AFTER, PLUS, CLOSED);
        let contoured = c.resistor(NOTCHED, PLUS, OPEN);
        c.resistor(PLUS, GROUND, 33_000.0);
        c.op_amp(PLUS, MINUS, VOICE_OUT);
        c.resistor(VOICE_OUT, MINUS, 22_000.0);
        c.capacitor(VOICE_OUT, MINUS, 100e-12);
        c.resistor(MINUS, GROUND, 4_700.0);
        c.settle(0.0);
        Voicing {
            circuit: c,
            volume,
            hi_boost,
            through,
            contoured,
        }
    }
}

/// One of the two middle bands: a boost or cut around the pitch its capacitors set.
struct Mid {
    circuit: Circuit,
    pot: [usize; 2],
}

const MID_OUT: usize = 7;

impl Mid {
    /// `coupled` puts a capacitor in front; `across` and `tap` set the pitch.
    fn new(rate: f64, coupled: bool, across: f64, tap: f64, damp: f64) -> Self {
        const FROM: usize = 1;
        const IN: usize = 2;
        const NEAR: usize = 3;
        const FAR: usize = 4;
        const WIPER: usize = 5;
        const MINUS: usize = 6;
        const SERIES: usize = 8;
        let mut c = Circuit::new(8, rate);
        c.input(FROM);
        if coupled {
            c.capacitor(FROM, IN, 0.1e-6);
        } else {
            c.resistor(FROM, IN, 1.0);
        }
        // ANCHOR: mid
        // The pot sits between the input and the output, and its wiper reaches the op-amp
        // through a capacitor: it boosts or cuts only where the capacitors let it.
        c.resistor(IN, NEAR, 12_000.0);
        c.resistor(MID_OUT, FAR, 12_000.0);
        c.capacitor(NEAR, FAR, across);
        c.resistor(NEAR, SERIES, 47_000.0);
        let pot = [
            c.resistor(SERIES, WIPER, 25_000.0),
            c.resistor(WIPER, FAR, 25_000.0),
        ];
        c.capacitor(WIPER, MINUS, tap);
        c.resistor(IN, MINUS, 470_000.0);
        c.resistor(MID_OUT, MINUS, 470_000.0);
        if damp > 0.0 {
            c.capacitor(MID_OUT, MINUS, damp);
        }
        c.op_amp(GROUND, MINUS, MID_OUT);
        // ANCHOR_END: mid
        c.settle(0.0);
        Mid { circuit: c, pot }
    }
}

/// Bass and treble, around one op-amp.
struct Ends {
    circuit: Circuit,
    bass: [usize; 2],
    treble: [usize; 2],
}

const ENDS_OUT: usize = 6;

impl Ends {
    fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const BASS_NEAR: usize = 2;
        const BASS_FAR: usize = 3;
        const BASS_WIPER: usize = 4;
        const MINUS: usize = 5;
        const BASS_SERIES: usize = 7;
        const TREBLE_NEAR: usize = 8;
        const TREBLE_FAR: usize = 9;
        const TREBLE_WIPER: usize = 10;
        let mut c = Circuit::new(10, rate);
        c.input(FROM);
        c.resistor(FROM, BASS_NEAR, 5_600.0);
        c.resistor(ENDS_OUT, BASS_FAR, 5_600.0);
        c.capacitor(BASS_NEAR, BASS_FAR, 0.1e-6);
        c.resistor(BASS_NEAR, BASS_SERIES, 22_000.0);
        let bass = [
            c.resistor(BASS_SERIES, BASS_WIPER, 25_000.0),
            c.resistor(BASS_WIPER, BASS_FAR, 25_000.0),
        ];
        c.resistor(BASS_WIPER, MINUS, 47_000.0);
        c.resistor(FROM, TREBLE_NEAR, 5_600.0);
        c.resistor(ENDS_OUT, TREBLE_FAR, 5_600.0);
        let treble = [
            c.resistor(TREBLE_NEAR, TREBLE_WIPER, 25_000.0),
            c.resistor(TREBLE_WIPER, TREBLE_FAR, 25_000.0),
        ];
        c.capacitor(TREBLE_WIPER, MINUS, 2.2e-9);
        c.op_amp(GROUND, MINUS, ENDS_OUT);
        c.settle(0.0);
        Ends {
            circuit: c,
            bass,
            treble,
        }
    }
}

/// The boost control and the transistor behind it.
struct Boost {
    circuit: Circuit,
    pot: [usize; 2],
}

const GATE: usize = 4;
const SOURCE: usize = 6;
const DRAIN: usize = 8;
const BOOST_OUT: usize = 9;

impl Boost {
    fn new(rate: f64) -> Self {
        const FROM: usize = 1;
        const COUPLED: usize = 2;
        const TOP: usize = 3;
        const FOOT: usize = 5;
        const BYPASS: usize = 7;
        const UP: usize = 10;
        const DOWN: usize = 11;
        const LOOP: usize = 12;
        let mut c = Circuit::new(12, rate);
        c.input(FROM);
        c.supply(UP, RAIL_VOLTS);
        c.supply(DOWN, -RAIL_VOLTS);
        c.capacitor(FROM, COUPLED, 0.22e-6);
        // Out to the effects send and back again.
        c.resistor(COUPLED, LOOP, 4_700.0);
        c.resistor(LOOP, TOP, 12_000.0);
        // The pot from the top down to a fixed resistor; the gate takes the wiper.
        let pot = [
            c.resistor(TOP, GATE, 25_000.0),
            c.resistor(GATE, FOOT, 25_000.0),
        ];
        c.resistor(FOOT, GROUND, 5_600.0);
        c.resistor(GATE, GROUND, 220_000.0);
        // ANCHOR: boost
        c.jfet(J113, GATE, DRAIN, SOURCE);
        c.resistor(UP, DRAIN, 4_700.0);
        // The source is held up by current drawn to the negative rail, and tied to ground
        // through a capacitor for the signal.
        c.resistor(SOURCE, DOWN, 12_000.0);
        c.capacitor(SOURCE, BYPASS, 10e-6);
        c.resistor(BYPASS, GROUND, 100.0);
        c.capacitor(DRAIN, BOOST_OUT, 0.22e-6);
        c.resistor(BOOST_OUT, GROUND, 15_000.0);
        // ANCHOR_END: boost
        c.settle(0.0);
        Boost { circuit: c, pot }
    }
}

/// What the knobs and switches are set to. Knobs from 0 to 1.
#[derive(Clone, Copy)]
pub struct Knobs {
    pub volume: f64,
    pub treble: f64,
    pub hi_mid: f64,
    pub lo_mid: f64,
    pub bass: f64,
    pub boost: f64,
    pub lo_cut: bool,
    pub contour: bool,
    pub hi_boost: bool,
}

pub const START: Knobs = Knobs {
    volume: 0.5,
    treble: 0.5,
    hi_mid: 0.5,
    lo_mid: 0.5,
    bass: 0.5,
    boost: 0.4,
    lo_cut: false,
    contour: false,
    hi_boost: false,
};

pub struct Gk {
    input: Input,
    voicing: Voicing,
    hi_mid: Mid,
    lo_mid: Mid,
    ends: Ends,
    boost: Boost,
    pub knobs: Knobs,
}

/// The volts after each stage, for checking against the manual's test figures.
#[derive(Clone, Copy, Default)]
pub struct Levels {
    pub input: f64,
    pub voicing: f64,
    pub hi_mid: f64,
    pub lo_mid: f64,
    pub ends: f64,
    pub gate: f64,
    pub source: f64,
    pub drain: f64,
    pub out: f64,
}

/// A pot of `ohms` between two resistors: the part above the wiper, then the part below.
fn turn(circuit: &mut Circuit, pot: [usize; 2], ohms: f64, at: f64) {
    circuit.set_resistor(pot[0], ohms * (1.0 - at) + 10.0);
    circuit.set_resistor(pot[1], ohms * at + 10.0);
}

impl Gk {
    pub fn new(rate: f64) -> Self {
        let mut amp = Gk {
            input: Input::new(rate),
            voicing: Voicing::new(rate),
            hi_mid: Mid::new(rate, false, 2.2e-9, 2.2e-9, 0.0),
            lo_mid: Mid::new(rate, true, 0.01e-6, 0.01e-6, 47e-12),
            ends: Ends::new(rate),
            boost: Boost::new(rate),
            knobs: START,
        };
        amp.set(START);
        amp
    }

    pub fn set(&mut self, knobs: Knobs) {
        self.knobs = knobs;
        let v = &mut self.voicing;
        // The volume pot has an audio taper.
        turn(
            &mut v.circuit,
            v.volume,
            50_000.0,
            knobs.volume * knobs.volume,
        );
        v.circuit.set_resistor(v.hi_boost, switch(knobs.hi_boost));
        v.circuit.set_resistor(v.through, switch(!knobs.contour));
        v.circuit.set_resistor(v.contoured, switch(knobs.contour));
        self.input
            .circuit
            .set_resistor(self.input.lo_cut, switch(!knobs.lo_cut));
        // In the tone controls the wiper nearer the input means more.
        for (mid, at) in [
            (&mut self.hi_mid, knobs.hi_mid),
            (&mut self.lo_mid, knobs.lo_mid),
        ] {
            turn(&mut mid.circuit, mid.pot, 50_000.0, at);
        }
        let e = &mut self.ends;
        turn(&mut e.circuit, e.bass, 50_000.0, knobs.bass);
        turn(&mut e.circuit, e.treble, 50_000.0, knobs.treble);
        let b = &mut self.boost;
        turn(&mut b.circuit, b.pot, 50_000.0, knobs.boost);
    }

    /// Takes the jack's voltage through the preamp.
    pub fn preamp(&mut self, volts: f64) -> Levels {
        self.input.circuit.advance(volts);
        let input = self.input.circuit.voltage(IN_OUT);
        self.voicing.circuit.advance(input);
        let voicing = self.voicing.circuit.voltage(VOICE_OUT);
        self.hi_mid.circuit.advance(voicing);
        let hi_mid = self.hi_mid.circuit.voltage(MID_OUT);
        self.lo_mid.circuit.advance(hi_mid);
        let lo_mid = self.lo_mid.circuit.voltage(MID_OUT);
        self.ends.circuit.advance(lo_mid);
        let ends = self.ends.circuit.voltage(ENDS_OUT);
        let c = &mut self.boost.circuit;
        // The zeners across the control catch what the op-amps send.
        c.advance(ends.clamp(-ZENER_VOLTS, ZENER_VOLTS));
        Levels {
            input,
            voicing,
            hi_mid,
            lo_mid,
            ends,
            gate: c.voltage(GATE),
            source: c.voltage(SOURCE),
            drain: c.voltage(DRAIN),
            out: c.voltage(BOOST_OUT),
        }
    }

    /// Takes the jack's voltage and gives the loudspeaker's signal, ±1 at full power.
    // ANCHOR: power
    pub fn advance(&mut self, volts: f64) -> f64 {
        // A transistor amplifier with much feedback: clean until it meets its supply.
        (self.preamp(volts).out / FULL_VOLTS).clamp(-1.0, 1.0)
    }
    // ANCHOR_END: power
}
