//! A drum machine in the manner of the TR-808: every drum is an oscillator or noise, filtered,
//! with its own decay, played by a sixteen-step sequencer.

use std::f64::consts::TAU;

use crate::instrument::{Controls, Instrument};
use crate::osc::square;
use crate::svf::Svf;

pub const STEPS: usize = 16;
/// Controls from this number on set the steps: each is a sum of one bit per drum.
pub const FIRST_STEP: usize = 16;

pub const KICK: u8 = 1;
pub const SNARE: u8 = 2;
pub const CLOSED_HAT: u8 = 4;
pub const OPEN_HAT: u8 = 8;
pub const CLAP: u8 = 16;
pub const COWBELL: u8 = 32;

const RUN: usize = 0;
const TEMPO: usize = 1;
const KICK_DECAY: usize = 2;
const KICK_TUNE: usize = 3;
const SNAPPY: usize = 4;
const HAT_DECAY: usize = 5;
const VOLUME: usize = 6;

/// The six square waves whose clashing makes the hats' metal.
const METAL: [f64; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

pub struct Drums {
    sample_rate: f64,
    controls: Controls<7>,
    pattern: [u8; STEPS],
    index: usize,
    clock: f64,
    started: bool,
    /// Seconds since each drum was last struck, or forever.
    kick: f64,
    snare: f64,
    closed: f64,
    open: f64,
    clap: f64,
    cowbell: f64,
    kick_phase: f64,
    snare_phases: [f64; 2],
    metal: [f64; 6],
    seed: u32,
    snare_filter: Svf,
    hat_band: Svf,
    hat_high: Svf,
    clap_filter: Svf,
    bell_filter: Svf,
}

/// A value falling from 1, by 60 dB in `seconds`, at `time` after the strike.
fn fall(time: f64, seconds: f64) -> f64 {
    (-6.908 * time / seconds).exp()
}

impl Drums {
    pub fn new(sample_rate: f64) -> Self {
        Drums {
            sample_rate,
            controls: Controls::new([
                (0.0, 1.0, 1.0),     // running
                (60.0, 200.0, 94.0), // tempo, beats a minute
                (0.1, 3.0, 0.8),     // kick decay, seconds
                (35.0, 90.0, 50.0),  // kick pitch, Hz
                (0.0, 1.0, 0.6),     // snare noise
                (0.02, 0.3, 0.05),   // closed hat decay, seconds
                (0.0, 1.0, 0.6),     // volume
            ]),
            pattern: [0; STEPS],
            index: 0,
            clock: 0.0,
            started: false,
            kick: f64::INFINITY,
            snare: f64::INFINITY,
            closed: f64::INFINITY,
            open: f64::INFINITY,
            clap: f64::INFINITY,
            cowbell: f64::INFINITY,
            kick_phase: 0.0,
            snare_phases: [0.0; 2],
            metal: [0.0; 6],
            seed: 0x2545_F491,
            snare_filter: Svf::default(),
            hat_band: Svf::default(),
            hat_high: Svf::default(),
            clap_filter: Svf::default(),
            bell_filter: Svf::default(),
        }
    }

    /// White noise from −1 to 1, by shifting and mixing the bits of the last value.
    fn noise(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        f64::from(self.seed) / f64::from(u32::MAX) * 2.0 - 1.0
    }

    /// Strikes the drums whose bits are set.
    pub fn strike(&mut self, drums: u8) {
        if drums & KICK != 0 {
            self.kick = 0.0;
            self.kick_phase = 0.0;
        }
        if drums & SNARE != 0 {
            self.snare = 0.0;
        }
        if drums & CLOSED_HAT != 0 {
            // One hat: closing it stops the open sound.
            self.closed = 0.0;
            self.open = f64::INFINITY;
        }
        if drums & OPEN_HAT != 0 {
            self.open = 0.0;
        }
        if drums & CLAP != 0 {
            self.clap = 0.0;
        }
        if drums & COWBELL != 0 {
            self.cowbell = 0.0;
        }
    }

    fn sequence(&mut self) {
        let length = self.sample_rate * 60.0 / self.controls.get(TEMPO) / 4.0;
        if !self.started {
            self.started = true;
            self.index = 0;
            self.clock = 0.0;
            self.strike(self.pattern[0]);
        } else if self.clock >= length {
            self.clock -= length;
            self.index = (self.index + 1) % STEPS;
            self.strike(self.pattern[self.index]);
        }
        self.clock += 1.0;
    }
}

impl Instrument for Drums {
    fn set(&mut self, control: usize, value: f64) {
        match control.checked_sub(FIRST_STEP) {
            Some(i) if i < STEPS && (0.0..64.0).contains(&value) => self.pattern[i] = value as u8,
            Some(_) => {}
            None => self.controls.set(control, value),
        }
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let c = self.controls;
        if c.get(RUN) >= 0.5 {
            self.sequence();
        } else {
            self.started = false;
        }
        let tick = 1.0 / rate;

        // ANCHOR: kick
        // A sine that starts high and drops fast to its pitch: the thump, then the boom.
        let hz = c.get(KICK_TUNE) * (1.0 + 3.0 * fall(self.kick, 0.04));
        self.kick_phase = (self.kick_phase + hz / rate).fract();
        let kick = (TAU * self.kick_phase).sin() * fall(self.kick, c.get(KICK_DECAY));
        // ANCHOR_END: kick

        // ANCHOR: snare
        let mut body = 0.0;
        for (phase, hz) in self.snare_phases.iter_mut().zip([180.0, 330.0]) {
            *phase = (*phase + hz / rate).fract();
            body += (TAU * *phase).sin();
        }
        let hiss = self.noise();
        let rattle = self.snare_filter.advance(hiss, 1800.0, 0.7, rate).high;
        let snare =
            0.35 * body * fall(self.snare, 0.12) + c.get(SNAPPY) * rattle * fall(self.snare, 0.25);
        // ANCHOR_END: snare

        // ANCHOR: hat
        let mut metal = 0.0;
        for (phase, hz) in self.metal.iter_mut().zip(METAL) {
            let step = hz / rate;
            metal += square(*phase, step) / 6.0;
            *phase = (*phase + step).fract();
        }
        let band = self.hat_band.advance(metal, 10_000.0, 1.5, rate).band;
        let bright = self.hat_high.advance(band, 7000.0, 0.7, rate).high;
        let hat = 2.0 * bright * (fall(self.closed, c.get(HAT_DECAY)) + fall(self.open, 0.6));
        // ANCHOR_END: hat

        // ANCHOR: clap
        // Three quick bursts, as of several hands, then a tail.
        let bursts = if self.clap < 0.03 {
            fall(self.clap % 0.01, 0.012)
        } else {
            fall(self.clap - 0.03, 0.2)
        };
        let clap = 1.5 * self.clap_filter.advance(hiss, 1100.0, 2.0, rate).band * bursts;
        // ANCHOR_END: clap

        // The cowbell is two of the hats' squares through a band-pass.
        let pair = square(self.metal[4], 540.0 / rate) + square(self.metal[5], 800.0 / rate);
        let bell =
            0.3 * self.bell_filter.advance(pair, 800.0, 3.0, rate).band * fall(self.cowbell, 0.4);

        for time in [
            &mut self.kick,
            &mut self.snare,
            &mut self.closed,
            &mut self.open,
            &mut self.clap,
            &mut self.cowbell,
        ] {
            *time += tick;
        }
        c.get(VOLUME) * (0.8 * kick + 0.5 * snare + 0.35 * hat + 0.4 * clap + 0.35 * bell)
    }
}
