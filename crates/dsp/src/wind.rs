//! Three instruments that are kept sounding: a clarinet, a flute and a violin, each a wave
//! going round a delay line with something at one end that feeds it. The methods are those of
//! Julius Smith and Perry Cook, as in Cook's Synthesis ToolKit.

use std::f64::consts::TAU;

use crate::delay::Delay;
use crate::flush::flush;
use crate::instrument::{Controls, Instrument, frequency};

/// The lowest note the delay lines have room for, Hz.
const LOWEST: f64 = 50.0;

/// Controls 0 to 3 of all three, and the violin's fifth.
const PRESSURE: usize = 0;
const VIBRATO: usize = 1;
/// Breath noise for the two winds, and where the bow touches for the violin.
const COLOUR: usize = 2;
const VOLUME: usize = 3;
const FORCE: usize = 4;

/// What the three players share: which keys are down, how hard they blow or bow, their vibrato
/// and an unsteady breath. They play one note at a time, and the latest key wins.
struct Player {
    sample_rate: f64,
    controls: Controls<5>,
    keys: Vec<u8>,
    note: u8,
    velocity: f64,
    /// The breath or bow now, on its way to where it should be.
    effort: f64,
    vibrato: f64,
    noise: u32,
}

impl Player {
    fn new(sample_rate: f64, starts: [f64; 5]) -> Self {
        Player {
            sample_rate,
            controls: Controls::new(starts.map(|start| (0.0, 1.0, start))),
            // Room for every key, so that playing never allocates.
            keys: Vec::with_capacity(128),
            note: 69,
            velocity: 0.0,
            effort: 0.0,
            vibrato: 0.0,
            noise: 0x1234_5678,
        }
    }

    /// Whether a new breath or stroke starts.
    fn press(&mut self, note: u8, velocity: f64) {
        self.keys.retain(|&k| k != note);
        if self.keys.len() < self.keys.capacity() {
            self.keys.push(note);
        }
        self.note = note;
        self.velocity = velocity.min(1.0);
    }

    fn lift(&mut self, note: u8) {
        self.keys.retain(|&k| k != note);
        if let Some(&last) = self.keys.last() {
            self.note = last;
        }
    }

    /// The effort, which rises over `rise` seconds and falls over `fall`, and the vibrato, a
    /// share either side of 1.
    fn step(&mut self, rise: f64, fall: f64) -> (f64, f64) {
        let wanted = if self.keys.is_empty() {
            0.0
        } else {
            self.velocity
        };
        let seconds = if wanted > self.effort { rise } else { fall };
        self.effort = flush(self.effort + (wanted - self.effort) / (seconds * self.sample_rate));
        self.vibrato = (self.vibrato + 5.5 / self.sample_rate).fract();
        let wave = (TAU * self.vibrato).sin();
        (self.effort, 1.0 + 0.05 * self.controls.get(VIBRATO) * wave)
    }

    /// Between -1 and 1.
    fn noise(&mut self) -> f64 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        f64::from(self.noise) / f64::from(u32::MAX) * 2.0 - 1.0
    }

    fn period(&self) -> f64 {
        self.sample_rate / frequency(self.note).max(LOWEST)
    }
}

/// The keys of all three go to the player.
macro_rules! keys {
    () => {
        fn note_on(&mut self, note: u8, velocity: f64) {
            if !velocity.is_finite() || velocity <= 0.0 {
                return self.note_off(note);
            }
            self.player.press(note, velocity);
        }

        fn note_off(&mut self, note: u8) {
            self.player.lift(note);
        }

        fn set(&mut self, control: usize, value: f64) {
            self.player.controls.set(control, value);
        }
    };
}

// ANCHOR: reed
/// How much of the wave coming back the reed turns round again, by how much higher the pressure
/// is in the bore than in the mouth. More mouth pressure pushes the reed towards shut.
pub fn reed(difference: f64) -> f64 {
    (0.7 - 0.3 * difference).clamp(-1.0, 1.0)
}
// ANCHOR_END: reed

pub struct Clarinet {
    player: Player,
    bore: Delay,
    /// The wave last at the bell.
    last: f64,
    out: f64,
}

impl Clarinet {
    pub fn new(sample_rate: f64) -> Self {
        Clarinet {
            player: Player::new(sample_rate, [0.6, 0.2, 0.3, 0.5, 0.5]),
            bore: Delay::new((sample_rate / LOWEST) as usize),
            last: 0.0,
            out: 0.0,
        }
    }
}

impl Instrument for Clarinet {
    keys!();

    fn advance(&mut self) -> f64 {
        let (effort, wobble) = self.player.step(0.03, 0.04);
        let harder = self.player.controls.get(PRESSURE);
        let hiss = 0.3 * self.player.controls.get(COLOUR) * self.player.noise();
        // Too little breath and the reed never starts.
        let mouth = effort.sqrt() * (0.6 + 0.4 * harder) * (1.0 + hiss * 0.2) * wobble;
        // ANCHOR: clarinet
        // The bore is half a period long: the wave goes to the bell and back, coming back
        // upside down, and takes two such trips to repeat. The bell lets the treble out, so
        // what returns is smoothed.
        let arriving = self.bore.read(0.5 * self.player.period() - 1.5);
        let back = -0.95 * 0.5 * (arriving + self.last);
        self.last = flush(arriving);
        // At the mouthpiece the reed decides what goes down the bore.
        let difference = back - mouth;
        self.bore.push(mouth + difference * reed(difference));
        // ANCHOR_END: clarinet
        // The pressure has a steady part, which is not sound.
        let sound = arriving - self.out;
        self.out = flush(self.out + (arriving - self.out) * 0.002);
        0.6 * self.player.controls.get(VOLUME) * sound
    }
}

// ANCHOR: jet
/// The jet of air at the flute's blow hole: how much goes into the tube, by how far the wave
/// in the tube has pushed it aside.
pub fn jet(aside: f64) -> f64 {
    (aside * (aside * aside - 1.0)).clamp(-1.0, 1.0)
}
// ANCHOR_END: jet

pub struct Flute {
    player: Player,
    bore: Delay,
    /// The time the jet takes to cross the hole.
    crossing: Delay,
    low: f64,
    steady: (f64, f64),
}

impl Flute {
    pub fn new(sample_rate: f64) -> Self {
        Flute {
            player: Player::new(sample_rate, [0.5, 0.4, 0.3, 0.5, 0.5]),
            bore: Delay::new((1.6 * sample_rate / LOWEST) as usize),
            crossing: Delay::new((sample_rate / LOWEST) as usize),
            low: 0.0,
            steady: (0.0, 0.0),
        }
    }
}

impl Instrument for Flute {
    keys!();

    fn advance(&mut self) -> f64 {
        let (effort, wobble) = self.player.step(0.05, 0.06);
        let harder = self.player.controls.get(PRESSURE);
        let hiss = self.player.controls.get(COLOUR) * self.player.noise();
        let breath = effort.sqrt() * (0.9 + 0.3 * harder) * (1.0 + 0.25 * hiss) * wobble;
        // The tube is half as long again as the note's period, and speaks at the resonance that
        // gives the note. The last hair, 1.2%, makes up for the jet pulling it sharp.
        let long = 1.5 * 1.012 * self.player.period();
        // ANCHOR: flute
        // The wave coming back down the tube, with the treble it has lost.
        let follow = 0.4;
        let arriving = self.bore.read(long - 1.0 - (1.0 - follow) / follow);
        self.low = flush(self.low + (-arriving - self.low) * follow);
        // Its steady part is taken out.
        let (last_in, last_out) = self.steady;
        let back = flush(self.low - last_in + 0.995 * last_out);
        self.steady = (self.low, back);
        // The jet leaves the lips, and arrives at the far edge of the hole a little later.
        self.crossing.push(breath - 0.5 * back);
        let there = self.crossing.read(0.32 * long);
        self.bore.push(jet(there) + 0.5 * back);
        // ANCHOR_END: flute
        self.player.controls.get(VOLUME) * 0.35 * back
    }
}

// ANCHOR: bow
/// How much of the difference between bow and string the friction makes up: all of it while
/// they move nearly together, which is sticking, and little once they slide.
pub fn grip(difference: f64, force: f64) -> f64 {
    let slope = 5.0 - 4.0 * force;
    (difference.abs() * slope + 0.75).powi(-4).clamp(0.01, 0.98)
}
// ANCHOR_END: bow

/// The violin body's resonances: pitch, sharpness and strength.
const BODY: [(f64, f64, f64); 4] = [
    (280.0, 10.0, 1.4),
    (460.0, 12.0, 1.0),
    (550.0, 10.0, 0.8),
    (2_500.0, 3.0, 0.9),
];

pub struct Violin {
    player: Player,
    /// The string on the finger's side of the bow, and on the bridge's.
    neck: Delay,
    bridge: Delay,
    low: f64,
    body: [crate::svf::Svf; 4],
}

impl Violin {
    pub fn new(sample_rate: f64) -> Self {
        Violin {
            player: Player::new(sample_rate, [0.5, 0.4, 0.25, 0.5, 0.5]),
            neck: Delay::new((sample_rate / LOWEST) as usize),
            bridge: Delay::new((sample_rate / LOWEST) as usize),
            low: 0.0,
            body: Default::default(),
        }
    }
}

impl Instrument for Violin {
    keys!();

    fn advance(&mut self) -> f64 {
        let rate = self.player.sample_rate;
        let (effort, wobble) = self.player.step(0.06, 0.08);
        let force = self.player.controls.get(FORCE);
        let speed = (0.03 + 0.15 * self.player.controls.get(PRESSURE) + 0.05 * effort)
            * effort.min(0.2)
            * 5.0;
        // From close to the bridge to a fifth of the way along.
        let place = 0.06 + 0.24 * self.player.controls.get(COLOUR);
        // Vibrato is the finger rocking, which changes the length of the string.
        let period = self.player.period() / (1.0 + (wobble - 1.0) * 0.2);
        // ANCHOR: violin
        // Both ends send the wave back upside down; the bridge takes some treble with it.
        let follow = 0.45;
        let round = period - 2.0 - (1.0 - follow) / follow;
        let from_bridge = self.bridge.read(round * place);
        let from_neck = self.neck.read(round * (1.0 - place));
        self.low = flush(self.low + (from_bridge - self.low) * follow);
        let bridge = -0.95 * self.low;
        let nut = -from_neck;
        // The bow grips the string, or slides past it.
        let difference = speed - (bridge + nut);
        let push = if effort > 1e-6 {
            difference * grip(difference, force)
        } else {
            0.0
        };
        self.neck.push(bridge + push);
        self.bridge.push(nut + push);
        // ANCHOR_END: violin
        // What reaches the bridge shakes the body, which has pitches of its own.
        let mut sound = 0.4 * from_bridge;
        for ((hz, q, strength), filter) in BODY.into_iter().zip(&mut self.body) {
            sound += strength / q * filter.advance(from_bridge, hz, q, rate).band;
        }
        self.player.controls.get(VOLUME) * sound
    }
}
