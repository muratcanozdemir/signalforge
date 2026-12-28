//! A clean electric guitar: each string is a delay line that feeds itself (Karplus and Strong),
//! listened to by a pickup at one place along it.

use crate::delay::Delay;
use crate::instrument::{Controls, Instrument, frequency};

pub const STRINGS: usize = 6;
/// The lowest note a string can hold: a low C, below a guitar's E.
const LOWEST_HZ: f64 = 60.0;

const PICK: usize = 0;
const PICKUP: usize = 1;
const BRIGHTNESS: usize = 2;
const SUSTAIN: usize = 3;
const VOLUME: usize = 4;

struct Voice {
    line: Delay,
    note: u8,
    held: bool,
    /// Samples in one period, or 0 before the first pluck.
    period: f64,
    /// The last value through the loss filter.
    last: f64,
    /// How long ago it was plucked, in samples.
    age: u64,
}

pub struct Guitar {
    sample_rate: f64,
    controls: Controls<5>,
    strings: [Voice; STRINGS],
    seed: u32,
}

impl Guitar {
    pub fn new(sample_rate: f64) -> Self {
        let longest = (sample_rate / LOWEST_HZ) as usize + 2;
        Guitar {
            sample_rate,
            controls: Controls::new([
                (0.05, 0.5, 0.15), // where the string is picked, as a fraction from the bridge
                (0.05, 0.5, 0.2),  // where the pickup listens
                (0.0, 1.0, 0.7),   // brightness
                (0.3, 10.0, 4.0),  // sustain, seconds
                (0.0, 1.0, 0.6),   // volume
            ]),
            strings: std::array::from_fn(|_| Voice {
                line: Delay::new(longest),
                note: 0,
                held: false,
                period: 0.0,
                last: 0.0,
                age: 0,
            }),
            seed: 0x9E37_79B9,
        }
    }
}

fn noise(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

impl Instrument for Guitar {
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        // The same note again, else a released string, else the one plucked longest ago.
        let slot = self
            .strings
            .iter()
            .position(|s| s.note == note && s.period > 0.0)
            .or_else(|| self.strings.iter().position(|s| !s.held && s.period == 0.0))
            .unwrap_or_else(|| {
                (0..STRINGS)
                    .max_by_key(|&i| (!self.strings[i].held, self.strings[i].age))
                    .unwrap_or(0)
            });
        let hz = frequency(note).max(LOWEST_HZ);
        let period = self.sample_rate / hz;
        let pick = self.controls.get(PICK);
        let soft = 1.0 - 0.8 * velocity.min(1.0);
        let string = &mut self.strings[slot];
        string.note = note;
        string.held = true;
        string.period = period;
        string.age = 0;
        string.last = 0.0;

        // ANCHOR: pluck
        // Fill one period with noise, softened for a gentle touch. Taking away a copy shifted
        // by the picking point removes the harmonics that have a still point there.
        let length = period.ceil() as usize + 1;
        let shift = ((pick * period).round() as usize).max(1);
        let start = self.seed;
        // The average is taken out, or the string would carry a constant offset.
        let mut smooth = 0.0;
        let mut mean = 0.0;
        for _ in 0..length {
            smooth += (noise(&mut self.seed) - smooth) * (1.0 - soft);
            mean += smooth / length as f64;
        }
        // Two runs of the same noise, the second starting `shift` samples late.
        let (mut now, mut late) = (start, start);
        let (mut a, mut b) = (0.0, 0.0);
        for n in 0..length {
            a += (noise(&mut now) - a) * (1.0 - soft);
            let mut other = 0.0;
            if n >= shift {
                b += (noise(&mut late) - b) * (1.0 - soft);
                other = b - mean;
            }
            string
                .line
                .push(velocity.min(1.0) * 0.5 * (a - mean - other));
        }
        // ANCHOR_END: pluck
    }

    fn note_off(&mut self, note: u8) {
        for string in self.strings.iter_mut().filter(|s| s.note == note) {
            string.held = false;
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let c = self.controls;
        let blend = 0.5 + 0.5 * c.get(BRIGHTNESS);
        let mut sum = 0.0;
        for s in self.strings.iter_mut().filter(|s| s.period > 0.0) {
            // ANCHOR: string
            // The loss filter mixes this sample with the one before, which delays by
            // (1 − blend) samples. The line is that much shorter, to stay in tune.
            let delayed = s.line.read(s.period - 1.0 - (1.0 - blend));
            let filtered = blend * delayed + (1.0 - blend) * s.last;
            s.last = delayed;
            // A finger on the string (key up) stops it in a tenth of a second.
            let ring = if s.held { c.get(SUSTAIN) } else { 0.1 };
            let gain = 0.001_f64.powf(s.period / (ring * rate));
            s.line.push(gain * filtered);
            // ANCHOR_END: string

            // ANCHOR: pickup
            // A pickup feels the two waves passing in opposite directions: the string now, less
            // the string as it was the time a wave takes to reach the bridge and return.
            let out = filtered - s.line.read(c.get(PICKUP) * s.period);
            // ANCHOR_END: pickup
            sum += out;
            s.age += 1;
            if !s.held && s.age as f64 > rate * 0.1 && out.abs() < 1e-5 && filtered.abs() < 1e-5 {
                s.period = 0.0;
            }
        }
        0.7 * c.get(VOLUME) * sum
    }
}
