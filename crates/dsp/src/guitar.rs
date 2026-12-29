//! A clean electric guitar: each string is two delay lines that feed themselves (Karplus and
//! Strong), one for each plane it can swing in, listened to by a pickup at one place along it.

use std::f64::consts::TAU;

use crate::delay::Delay;
use crate::instrument::{Controls, Instrument, frequency};
use crate::phrase::{Act, PHRASES, Player};
use crate::svf::Svf;

pub const STRINGS: usize = 6;
/// The lowest note a string can hold: a low C, below a guitar's E.
const LOWEST_HZ: f64 = 60.0;

const PICK: usize = 0;
const PICKUP: usize = 1;
const BRIGHTNESS: usize = 2;
const SUSTAIN: usize = 3;
const VOLUME: usize = 4;
const TONE: usize = 5;
/// The control that sets the guitar playing by itself: 0 for not, else a phrase's number.
pub const PHRASE: usize = 6;

/// The all-passes that stand for a string's stiffness, and how sharp they make its fifteenth
/// harmonic, in cents.
const SECTIONS: usize = 4;
const SHARP_CENTS: f64 = 12.0;
/// How much the magnet favours one direction.
const MAGNET: f64 = 0.12;

/// The string swinging in one plane.
struct Plane {
    line: Delay,
    /// The last value through the loss filter.
    last: f64,
    /// Each all-pass's memory.
    stiff: [f64; SECTIONS],
}

struct Voice {
    planes: [Plane; 2],
    note: u8,
    held: bool,
    /// Samples in one period, or 0 before the first pluck.
    period: f64,
    /// The all-passes' coefficient for this note, and the delay they add at its pitch.
    stiffness: f64,
    stiff_delay: f64,
    /// How long ago it was plucked, in samples.
    age: u64,
}

pub struct Guitar {
    sample_rate: f64,
    controls: Controls<7>,
    strings: [Voice; STRINGS],
    seed: u32,
    player: Player,
    /// A very low note taken out: the magnet's curve leaves a steady part behind.
    steady: f64,
    pickup: Svf,
}

impl Guitar {
    pub fn new(sample_rate: f64) -> Self {
        let longest = (sample_rate / LOWEST_HZ) as usize + 2;
        let plane = || Plane {
            line: Delay::new(longest),
            last: 0.0,
            stiff: [0.0; SECTIONS],
        };
        Guitar {
            sample_rate,
            controls: Controls::new([
                (0.05, 0.5, 0.15), // where the string is picked, as a fraction from the bridge
                (0.05, 0.5, 0.2),  // where the pickup listens
                (0.0, 1.0, 0.7),   // brightness
                (0.3, 10.0, 4.0),  // sustain, seconds
                (0.0, 1.0, 0.6),   // volume
                (0.0, 1.0, 0.6),   // tone: where the pickup and its cable resonate
                (0.0, PHRASES.len() as f64, 0.0), // phrase
            ]),
            strings: std::array::from_fn(|_| Voice {
                planes: [plane(), plane()],
                note: 0,
                held: false,
                period: 0.0,
                stiffness: 0.0,
                stiff_delay: 0.0,
                age: 0,
            }),
            seed: 0x9E37_79B9,
            player: Player::default(),
            steady: 0.0,
            pickup: Svf::default(),
        }
    }

    /// Does what the phrase's hand does in this sample.
    fn play_phrase(&mut self) {
        let chosen = self.controls.get(PHRASE).round() as usize;
        let Some(phrase) = chosen.checked_sub(1).and_then(|i| PHRASES.get(i)) else {
            return;
        };
        match self.player.advance(phrase, self.sample_rate) {
            Some(Act::Keep(notes)) => {
                for string in &mut self.strings {
                    string.held &= notes.contains(&string.note);
                }
            }
            Some(Act::Pluck(note, force)) => self.note_on(note, force),
            None => {}
        }
    }
}

// ANCHOR: stiffness
/// The delay, in samples, of the all-pass (a + z⁻¹) / (1 + a z⁻¹) at `w` radians per sample.
fn allpass_delay(a: f64, w: f64) -> f64 {
    1.0 - 2.0 * (a * w.sin() / (1.0 + a * w.cos())).atan() / w
}

/// The all-passes' coefficient for a string of this period, and the delay they add at its pitch.
/// With a negative coefficient they delay low frequencies more than high ones, so high harmonics
/// get round early and sound sharp.
fn stiffness(period: f64) -> (f64, f64) {
    // Short strings have no room for the extra delay.
    if period <= 60.0 {
        return (0.0, 0.0);
    }
    let w = TAU / period;
    let high = w * 15.0_f64.min((0.5 * period).floor());
    // How many samples sooner the high harmonic must arrive.
    let wanted = period * (1.0 - 2.0_f64.powf(-SHARP_CENTS / 1200.0));
    let (mut weak, mut strong) = (0.0, -0.9);
    for _ in 0..24 {
        let a = 0.5 * (weak + strong);
        let sooner = SECTIONS as f64 * (allpass_delay(a, w) - allpass_delay(a, high));
        if sooner < wanted {
            weak = a;
        } else {
            strong = a;
        }
    }
    (weak, SECTIONS as f64 * allpass_delay(weak, w))
}
// ANCHOR_END: stiffness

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
        // No two plucks land in quite the same place.
        let pick = self.controls.get(PICK) * (1.0 + 0.1 * noise(&mut self.seed));
        // A gentle touch is duller.
        let hard = 0.1 + 0.75 * velocity.min(1.0);
        let string = &mut self.strings[slot];
        string.note = note;
        string.held = true;
        string.period = period;
        string.age = 0;
        (string.stiffness, string.stiff_delay) = stiffness(period);

        // ANCHOR: pluck
        // One period of the string's speed just after it is let go: one way along the short
        // side of the pick and the other way along the long side. On top goes the scrape of the
        // pick, which is noise, less a copy shifted by the picking point. The softer the touch,
        // the more the whole is smoothed.
        let length = period.ceil() as usize + 1;
        let shift = ((pick * period).round() as usize).max(1);
        let start = self.seed;
        let shape = |n: usize, now: &mut u32, late: &mut u32| {
            let side = if (n as f64) < pick * period {
                1.0 - pick
            } else {
                -pick
            };
            let mut scrape = noise(now);
            if n >= shift {
                scrape -= noise(late);
            }
            side + 0.3 * scrape
        };
        // Once through to find the average and where the smoothing ends up, as the period comes
        // round on itself. The average is taken out, or the string would carry an offset.
        let (mut now, mut late) = (start, start);
        let (mut smooth, mut mean) = (0.0, 0.0);
        for n in 0..length {
            smooth += (shape(n, &mut now, &mut late) - smooth) * hard;
            mean += smooth / length as f64;
        }
        self.seed = now;
        let (mut now, mut late) = (start, start);
        for n in 0..length {
            smooth += (shape(n, &mut now, &mut late) - smooth) * hard;
            let x = velocity.min(1.0) * 0.5 * (smooth - mean);
            for plane in &mut string.planes {
                plane.line.push(x);
            }
        }
        for plane in &mut string.planes {
            (plane.last, plane.stiff) = (0.0, [0.0; SECTIONS]);
        }
        // ANCHOR_END: pluck
    }

    fn note_off(&mut self, note: u8) {
        for string in self.strings.iter_mut().filter(|s| s.note == note) {
            string.held = false;
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        let before = self.controls.get(PHRASE);
        self.controls.set(control, value);
        // A change of phrase damps the strings and starts from the top.
        if self.controls.get(PHRASE) != before {
            self.player = Player::default();
            for string in &mut self.strings {
                string.held = false;
            }
        }
    }

    fn advance(&mut self) -> f64 {
        self.play_phrase();
        let rate = self.sample_rate;
        let c = self.controls;
        let blend = 0.5 + 0.5 * c.get(BRIGHTNESS);
        let mut sum = 0.0;
        for s in self.strings.iter_mut().filter(|s| s.period > 0.0) {
            let mut heard = 0.0;
            let mut loudest = 0.0_f64;
            // ANCHOR: string
            // Towards and away from the guitar's top the string is a touch longer, and dies
            // sooner. The two drift in and out of step, so the note is never quite still.
            for (plane, (length, lasting, share)) in s
                .planes
                .iter_mut()
                .zip([(1.0, 1.0, 0.65), (1.0007, 0.55, 0.35)])
            {
                let period = s.period * length;
                // The loss filter mixes this sample with the one before, which delays by
                // (1 − blend) samples. The line is that much shorter, and shorter again by what
                // the stiffness adds, to stay in tune.
                let delayed = plane
                    .line
                    .read(period - 1.0 - (1.0 - blend) - s.stiff_delay);
                let filtered = blend * delayed + (1.0 - blend) * plane.last;
                plane.last = delayed;
                // Stiffness: all-passes, which let high harmonics round a little sooner.
                let mut x = filtered;
                if s.stiffness != 0.0 {
                    for held in &mut plane.stiff {
                        let y = s.stiffness * x + *held;
                        *held = x - s.stiffness * y;
                        x = y;
                    }
                }
                // A finger on the string (key up) stops it in a tenth of a second.
                let ring = if s.held {
                    lasting * c.get(SUSTAIN)
                } else {
                    0.1
                };
                let gain = 0.001_f64.powf(period / (ring * rate));
                plane.line.push(gain * x);
                // ANCHOR_END: string

                // ANCHOR: pickup
                // A pickup feels the two waves passing in opposite directions: the string now,
                // less the string as it was the time a wave takes to reach the bridge and back.
                heard += share * (x - plane.line.read(c.get(PICKUP) * period));
                // ANCHOR_END: pickup
                loudest = loudest.max(x.abs());
            }
            // ANCHOR: magnet
            // The magnet pulls harder on a string that is near than on one that is far.
            sum += heard + MAGNET * heard * heard;
            // ANCHOR_END: magnet
            s.age += 1;
            if !s.held && s.age as f64 > rate * 0.1 && loudest < 1e-5 {
                s.period = 0.0;
            }
        }
        // ANCHOR: coil
        // The pickup's coil and the cable's capacitance ring together at a few kilohertz: much
        // of an electric guitar's voice. The tone control adds capacitance and lowers it.
        self.steady += (sum - self.steady) * TAU * 15.0 / rate;
        let hz = 1_500.0 * 3.0_f64.powf(c.get(TONE));
        let voiced = self.pickup.advance(sum - self.steady, hz, 1.8, rate).low;
        // ANCHOR_END: coil
        0.7 * c.get(VOLUME) * voiced
    }
}
