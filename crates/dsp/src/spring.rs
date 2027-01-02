//! A spring reverb tank: two springs, each a delay that smears pitches apart on every trip.

use crate::flush::flush;
use crate::svf::Svf;

/// The springs run slower than the amp: they carry nothing above a few kilohertz.
const SPRING_RATE: f64 = 24_000.0;
/// The highest pitch a spring passes on.
const TOP_HZ: f64 = 4_000.0;
/// Seconds for a sound to travel down each spring and back.
const TRIPS: [f64; 2] = [0.033, 0.041];
/// Seconds for the ringing to fall by 60 dB.
const RINGING: f64 = 2.5;
/// How strongly a section of the chain holds high pitches back.
const DISPERSION: f64 = 0.6;
const SECTIONS: usize = 40;
/// Each section waits this many samples, which puts the most delay at 4 kHz.
const STRETCH: usize = 3;

struct Spring {
    line: Vec<f64>,
    at: usize,
    keep: f64,
    held: [[(f64, f64); STRETCH]; SECTIONS],
    turn: usize,
    low: f64,
}

impl Spring {
    fn new(trip: f64, rate: f64) -> Self {
        Spring {
            line: vec![0.0; (trip * rate) as usize],
            at: 0,
            keep: 10.0_f64.powf(-3.0 * trip / RINGING),
            held: [[(0.0, 0.0); STRETCH]; SECTIONS],
            turn: 0,
            low: 0.0,
        }
    }

    // ANCHOR: spring
    fn advance(&mut self, input: f64) -> f64 {
        // What set off one trip ago arrives, high pitches later than low ones: each section of
        // the chain passes every pitch at full strength but delays them unequally.
        let mut wave = self.line[self.at];
        for section in &mut self.held {
            let held = &mut section[self.turn];
            let (before_in, before_out) = *held;
            let out = DISPERSION * wave + before_in - DISPERSION * before_out;
            *held = (wave, flush(out));
            wave = out;
        }
        self.turn = (self.turn + 1) % STRETCH;
        // It reflects and sets off again, a little weaker and duller.
        self.low = flush(self.low + 0.7 * (wave - self.low));
        self.line[self.at] = flush(input + self.keep * self.low);
        self.at = (self.at + 1) % self.line.len();
        wave
    }
    // ANCHOR_END: spring
}

pub struct Tank {
    springs: [Spring; 2],
    /// Samples of the amp's to each one of the springs'.
    every: usize,
    count: usize,
    before: [Svf; 2],
    after: [Svf; 2],
    last: f64,
    next: f64,
    rate: f64,
}

impl Tank {
    pub fn new(rate: f64) -> Self {
        let every = ((rate / SPRING_RATE).round() as usize).max(1);
        Tank {
            springs: TRIPS.map(|trip| Spring::new(trip, rate / every as f64)),
            every,
            count: 0,
            before: [Svf::default(), Svf::default()],
            after: [Svf::default(), Svf::default()],
            last: 0.0,
            next: 0.0,
            rate,
        }
    }

    pub fn advance(&mut self, input: f64) -> f64 {
        let mut low = input;
        for filter in &mut self.before {
            low = filter.advance(low, TOP_HZ, 0.707, self.rate).low;
        }
        if self.count == 0 {
            self.last = self.next;
            self.next = 0.5 * self.springs.iter_mut().map(|s| s.advance(low)).sum::<f64>();
        }
        // A straight line from one of the springs' samples to the next, then smoothed.
        let share = self.count as f64 / self.every as f64;
        let mut out = self.last + share * (self.next - self.last);
        self.count = (self.count + 1) % self.every;
        for filter in &mut self.after {
            out = filter.advance(out, TOP_HZ, 0.707, self.rate).low;
        }
        out
    }
}
