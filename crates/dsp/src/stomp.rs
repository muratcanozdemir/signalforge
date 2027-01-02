//! Three pedals to step on: a wah, in the manner of the Dunlop Cry Baby, a fuzz, the Dallas
//! Arbiter Fuzz Face, and a phaser, in the manner of the MXR Phase 90.

use std::f64::consts::{PI, TAU};

use crate::bjt::{GERMANIUM_FIRST, GERMANIUM_SECOND};
use crate::cabinet::{Cabinet, FOUR_TWELVES};
use crate::circuit::{Circuit, GROUND};
use crate::flush::flush;
use crate::guitar::Guitar;
use crate::instrument::{Controls, Instrument};
use crate::resample::Oversampler;
use crate::svf::Svf;

/// The wah's coil and capacitor, as in the Cry Baby.
const HENRIES: f64 = 0.5;
const FARADS: f64 = 10e-9;
/// How many times over the transistor makes the capacitor look bigger with the heel down.
const MILLER: f64 = 24.0;

// ANCHOR: wah
/// Where the wah's peak is with the treadle at `toe`: 0 heel down, 1 toe down.
pub fn wah_frequency(toe: f64) -> f64 {
    // A transistor pulls the far end of the capacitor the opposite way, by as much as the
    // treadle's pot lets it. The capacitor then takes that many times more charge, and looks
    // that many times bigger. This is Miller's effect.
    let farads = FARADS * (1.0 + MILLER * (1.0 - toe));
    1.0 / (TAU * (HENRIES * farads).sqrt())
}

#[derive(Default)]
pub struct Wah {
    filter: Svf,
    /// Where the treadle has got to, and where a foot rocking it is in its turn.
    toe: f64,
    rocking: f64,
}

impl Wah {
    /// A sharp peak, about eight times as loud as what goes in.
    pub fn advance(&mut self, input: f64, toe: f64, sample_rate: f64) -> f64 {
        const Q: f64 = 5.0;
        let band = self
            .filter
            .advance(input, wah_frequency(toe), Q, sample_rate)
            .band;
        8.0 / Q * band
    }
    // ANCHOR_END: wah

    /// Under a foot: rocked `rock` times a second, or moved towards `treadle` if `rock` is 0.
    pub fn under_foot(&mut self, input: f64, treadle: f64, rock: f64, sample_rate: f64) -> f64 {
        let wanted = if rock > 0.0 {
            self.rocking = (self.rocking + rock / sample_rate).fract();
            0.5 - 0.5 * (TAU * self.rocking).cos()
        } else {
            treadle
        };
        // A foot cannot jump.
        // Heel down, the way there shrinks for ever.
        self.toe = flush(self.toe + (wanted - self.toe) * 60.0 / sample_rate);
        self.advance(input, self.toe, sample_rate)
    }
}

/// The corner of each phaser stage: 24 kΩ and 47 nF with the transistor shut, and higher as it
/// opens and takes resistance away.
const LOWEST: f64 = 141.0;
const HIGHEST: f64 = 1_600.0;

pub struct Phaser {
    sample_rate: f64,
    /// Where the slow triangle wave is in its turn, 0 to 1.
    turn: f64,
    /// Each stage's last input and output.
    stages: [(f64, f64); 4],
    out: f64,
}

impl Phaser {
    pub fn new(sample_rate: f64) -> Self {
        Phaser {
            sample_rate,
            turn: 0.0,
            stages: [(0.0, 0.0); 4],
            out: 0.0,
        }
    }

    /// Four stages with their corner at `hz`, mixed half and half with what went in.
    pub fn at(&mut self, input: f64, hz: f64, feedback: f64) -> f64 {
        // ANCHOR: phaser
        // An all-pass stage passes every pitch at full strength, and only delays it: not at all
        // for low ones, by half a turn for high ones, by a quarter turn at its corner.
        let g = (PI * hz / self.sample_rate).tan();
        let a = (g - 1.0) / (g + 1.0);
        let mut x = input + feedback * self.out;
        for (last_in, last_out) in &mut self.stages {
            let y = flush(a * x + *last_in - a * *last_out);
            (*last_in, *last_out) = (x, y);
            x = y;
        }
        self.out = x;
        // Where the four together come out half a turn behind, they cancel what went in.
        0.5 * (input + x)
        // ANCHOR_END: phaser
    }

    /// With the corner swept up and down `speed` times a second.
    pub fn advance(&mut self, input: f64, speed: f64, feedback: f64) -> f64 {
        self.turn = (self.turn + speed / self.sample_rate).fract();
        let triangle = 1.0 - (2.0 * self.turn - 1.0).abs();
        let hz = LOWEST * (HIGHEST / LOWEST).powf(triangle);
        self.at(input, hz, feedback)
    }
}

const IN: usize = 1;
const BASE: usize = 2;
const FIRST: usize = 3;
const SECOND: usize = 4;
const TAP: usize = 5;
const BATTERY: usize = 6;
const EMITTER: usize = 7;
const WIPER: usize = 8;
const PICKUP: usize = 9;
const OUT: usize = 10;
const KNOB: usize = 11;
/// The guitar's own volume pot, in ohms.
const POT: f64 = 250_000.0;

/// The Fuzz Face's two transistors and the few parts round them.
pub struct FuzzCircuit {
    pub circuit: Circuit,
    above: usize,
    below: usize,
    /// The guitar's volume pot: from the pickup to its wiper, and from there to ground.
    over_wiper: usize,
    under_wiper: usize,
}

impl FuzzCircuit {
    pub fn new(rate: f64) -> Self {
        // ANCHOR: fuzz
        let mut c = Circuit::new(11, rate);
        c.input(IN);
        // The guitar is part of the circuit, for the fuzz loads it heavily: its pickup's own
        // resistance, and its volume pot, here turned right up.
        c.resistor(IN, PICKUP, 6_800.0);
        let over_wiper = c.resistor(PICKUP, KNOB, 1.0);
        let under_wiper = c.resistor(KNOB, GROUND, POT);
        c.capacitor(KNOB, BASE, 2.2e-6);
        // Two transistors, the first's collector wired straight to the second's base.
        c.bjt(GERMANIUM_FIRST, BASE, FIRST, GROUND);
        c.resistor(BATTERY, FIRST, 33_000.0);
        c.bjt(GERMANIUM_SECOND, FIRST, SECOND, EMITTER);
        c.resistor(SECOND, TAP, 8_200.0);
        c.resistor(TAP, BATTERY, 470.0);
        c.supply(BATTERY, 9.0);
        // The one resistor that sets where both rest: from the second's emitter back to the
        // first's base.
        c.resistor(EMITTER, BASE, 100_000.0);
        // The fuzz knob, 1 kΩ, with a big capacitor from its wiper to ground.
        let above = c.resistor(EMITTER, WIPER, 500.0);
        let below = c.resistor(WIPER, GROUND, 500.0);
        c.capacitor(WIPER, GROUND, 20e-6);
        // Only a small share of the swing is taken out.
        c.capacitor(TAP, OUT, 0.01e-6);
        c.resistor(OUT, GROUND, 500_000.0);
        // ANCHOR_END: fuzz
        c.settle(0.0);
        FuzzCircuit {
            circuit: c,
            above,
            below,
            over_wiper,
            under_wiper,
        }
    }

    /// The guitar's volume knob, 0 to 1. Turned down, it puts resistance between the pickup and
    /// the pedal.
    pub fn set_volume(&mut self, volume: f64) {
        // An audio taper: half way round is a quarter of the resistance.
        let share = volume * volume;
        self.circuit
            .set_resistor(self.over_wiper, POT * (1.0 - share));
        self.circuit.set_resistor(self.under_wiper, POT * share);
    }

    /// 0 to 1. At 1 the capacitor takes all the emitter's signal to ground, and the gain is
    /// everything the second transistor has.
    pub fn set_fuzz(&mut self, fuzz: f64) {
        self.circuit
            .set_resistor(self.above, 1_000.0 * (1.0 - fuzz));
        self.circuit.set_resistor(self.below, 1_000.0 * fuzz);
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        self.circuit.advance(volts);
        self.circuit.voltage(OUT)
    }
}

const TIMES: usize = 4;

/// The fuzz running fast enough for its harmonics. It gives out about one unit at full tilt.
pub struct Fuzz {
    over: Oversampler,
    circuit: FuzzCircuit,
}

impl Fuzz {
    pub fn new(sample_rate: f64) -> Self {
        Fuzz {
            over: Oversampler::new(TIMES),
            circuit: FuzzCircuit::new(sample_rate * TIMES as f64),
        }
    }

    pub fn set(&mut self, fuzz: f64) {
        self.circuit.set_fuzz(fuzz);
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.circuit.set_volume(volume);
    }

    pub fn advance(&mut self, volts: f64) -> f64 {
        let circuit = &mut self.circuit;
        2.0 * self.over.advance(volts, |v| circuit.advance(v))
    }
}

const WAH: usize = 0;
const TREADLE: usize = 1;
const ROCK: usize = 2;
const FUZZ: usize = 3;
const FUZZ_AMOUNT: usize = 4;
const VOLUME: usize = 5;
const LEVEL: usize = 6;
const PHASER: usize = 7;
const SPEED: usize = 8;
const FEEDBACK: usize = 9;
const CABINET: usize = 10;
/// What the guitar plays by itself.
const PHRASE: usize = 11;

/// The three in a row, with a guitar before them and a speaker after.
pub struct Pedals {
    sample_rate: f64,
    controls: Controls<12>,
    guitar: Guitar,
    wah: Wah,
    fuzz: Fuzz,
    phaser: Phaser,
    cabinet: Cabinet,
}

impl Pedals {
    pub fn new(sample_rate: f64) -> Self {
        let mut pedals = Pedals {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 0.0),  // wah in
                (0.0, 1.0, 0.5),  // treadle
                (0.0, 5.0, 0.0),  // rocked by itself, times a second
                (0.0, 1.0, 0.0),  // fuzz in
                (0.0, 1.0, 0.8),  // fuzz
                (0.0, 1.0, 1.0),  // the guitar's volume knob
                (0.0, 1.0, 0.5),  // fuzz level
                (0.0, 1.0, 0.0),  // phaser in
                (0.05, 8.0, 0.8), // phaser speed, Hz
                (0.0, 0.7, 0.0),  // phaser feedback
                (0.0, 1.0, 1.0),  // speaker in
                (0.0, 3.0, 0.0),  // phrase
            ]),
            guitar: Guitar::new(sample_rate),
            wah: Wah::default(),
            fuzz: Fuzz::new(sample_rate),
            phaser: Phaser::new(sample_rate),
            cabinet: Cabinet::new(FOUR_TWELVES, sample_rate),
        };
        pedals.fuzz.set(0.8);
        pedals
    }
}

impl Instrument for Pedals {
    fn note_on(&mut self, note: u8, velocity: f64) {
        self.guitar.note_on(note, velocity);
    }

    fn note_off(&mut self, note: u8) {
        self.guitar.note_off(note);
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        match control {
            VOLUME => self.fuzz.set_volume(self.controls.get(VOLUME)),
            FUZZ_AMOUNT => self.fuzz.set(self.controls.get(FUZZ_AMOUNT)),
            PHRASE => self.guitar.set(crate::guitar::PHRASE, value),
            _ => {}
        }
    }

    fn advance(&mut self) -> f64 {
        let c = self.controls;
        let rate = self.sample_rate;
        let mut x = self.guitar.advance();
        // With the fuzz in, the volume pot is part of its circuit; without, it only turns down.
        if c.get(FUZZ) < 0.5 {
            x *= c.get(VOLUME) * c.get(VOLUME);
        }
        if c.get(WAH) >= 0.5 {
            x = self.wah.under_foot(x, c.get(TREADLE), c.get(ROCK), rate);
        }
        // A pedal that is out is not run: its capacitors stay as they were.
        if c.get(FUZZ) >= 0.5 {
            x = 2.0 * c.get(LEVEL) * self.fuzz.advance(x);
        }
        if c.get(PHASER) >= 0.5 {
            x = self.phaser.advance(x, c.get(SPEED), c.get(FEEDBACK));
        }
        if c.get(CABINET) >= 0.5 {
            x = self.cabinet.advance(x);
        }
        x
    }
}

/// A steady sine into the fuzz, to watch what it does to one.
pub struct FuzzBench {
    sample_rate: f64,
    controls: Controls<4>,
    phase: f64,
    level: f64,
    fuzz: Fuzz,
}

impl FuzzBench {
    pub fn new(sample_rate: f64) -> Self {
        let mut bench = FuzzBench {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),       // on
                (80.0, 2000.0, 220.0), // pitch, Hz
                (0.002, 1.0, 0.05),    // input, volts
                (0.0, 1.0, 0.8),       // fuzz
            ]),
            phase: 0.0,
            level: 0.0,
            fuzz: Fuzz::new(sample_rate),
        };
        bench.fuzz.set(0.8);
        bench
    }
}

impl Instrument for FuzzBench {
    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
        self.fuzz.set(self.controls.get(3));
    }

    fn advance(&mut self) -> f64 {
        let [on, hz, volts] = [0, 1, 2].map(|i| self.controls.get(i));
        self.level += (on - self.level) * 50.0 / self.sample_rate;
        self.phase = (self.phase + hz / self.sample_rate).fract();
        let out = self.fuzz.advance(volts * (TAU * self.phase).sin());
        0.3 * self.level * out
    }
}
