//! Loudspeakers in their cabinets, heard by a microphone close in front.
//!
//! The built-in ones are models typed in by hand from the general shape of published speaker
//! curves, not measured from any speaker. A measured impulse response can be loaded in their
//! place.

use crate::flush::flush;
use std::f64::consts::PI;

use crate::delay::Delay;

/// A bump or a dip: where, how narrow and how many decibels.
type Band = (f64, f64, f64);

const BANDS: usize = 10;

/// What one cabinet does to the sound.
#[derive(Clone, Copy)]
pub struct Voice {
    /// The box's resonance. Below it the cone moves little air.
    low_cut: f64,
    low_q: f64,
    bands: [Band; BANDS],
    /// Where the cone gives up.
    top: f64,
    /// The same sound again by a longer way: milliseconds later, and how strong. Negative for
    /// what comes round from the back of the cone.
    reflections: [(f64, f64); 2],
    /// Brings the cabinets to about the same loudness.
    gain: f64,
}

// ANCHOR: voices
/// A small open box with one 12-inch speaker.
pub const ONE_TWELVE: Voice = Voice {
    low_cut: 80.0,
    low_q: 1.1,
    bands: [
        (115.0, 2.0, 4.0),
        (420.0, 1.2, -4.0),
        (800.0, 3.0, 2.0),
        (1_150.0, 5.0, -4.0),
        (1_700.0, 3.0, 3.0),
        (2_350.0, 4.0, 7.0),
        (2_900.0, 8.0, -6.0),
        (3_450.0, 5.0, 5.0),
        (4_100.0, 7.0, -5.0),
        (4_700.0, 6.0, 3.0),
    ],
    top: 5_200.0,
    // Open at the back.
    reflections: [(0.29, 0.22), (1.9, -0.28)],
    gain: 0.6,
};
/// A bigger one with four 10-inch speakers: fuller below, brighter above.
pub const FOUR_TENS: Voice = Voice {
    low_cut: 65.0,
    low_q: 1.0,
    bands: [
        (95.0, 1.8, 4.0),
        (450.0, 1.0, -3.0),
        (950.0, 4.0, 2.5),
        (1_350.0, 5.0, -3.0),
        (2_000.0, 3.0, 3.0),
        (2_750.0, 3.5, 7.0),
        (3_350.0, 8.0, -6.0),
        (3_900.0, 5.0, 4.0),
        (4_600.0, 7.0, -5.0),
        (5_200.0, 6.0, 3.0),
    ],
    top: 5_800.0,
    reflections: [(0.45, 0.24), (2.3, -0.18)],
    gain: 0.65,
};
/// The closed box of four 12-inch speakers that stood under a British head.
pub const FOUR_TWELVES: Voice = Voice {
    low_cut: 90.0,
    low_q: 1.6,
    bands: [
        (125.0, 2.2, 5.0),
        (400.0, 1.1, -3.0),
        (700.0, 3.0, 2.0),
        (1_100.0, 4.0, -3.0),
        (1_550.0, 3.0, 3.0),
        (2_150.0, 3.5, 6.0),
        (2_700.0, 7.0, -5.0),
        (3_200.0, 5.0, 4.0),
        (3_800.0, 7.0, -6.0),
        (4_300.0, 6.0, 2.0),
    ],
    top: 4_700.0,
    // Closed: only the neighbouring speaker and the box's edge.
    reflections: [(0.62, 0.2), (1.1, 0.12)],
    gain: 0.55,
};
/// An open box with two 12-inch speakers of the old British kind, with a bright, forward top.
pub const TWO_TWELVES: Voice = Voice {
    low_cut: 80.0,
    low_q: 1.1,
    bands: [
        (105.0, 2.0, 3.5),
        (500.0, 1.1, -3.0),
        (900.0, 3.0, 2.0),
        (1_300.0, 5.0, -3.0),
        (2_100.0, 2.5, 4.0),
        (3_000.0, 3.0, 7.0),
        (3_600.0, 8.0, -5.0),
        (4_300.0, 5.0, 5.0),
        (5_100.0, 7.0, -6.0),
        (5_600.0, 6.0, 3.0),
    ],
    top: 6_300.0,
    reflections: [(0.38, 0.2), (2.1, -0.25)],
    gain: 0.45,
};
/// A closed box with one 15-inch bass speaker: deep, and with little top.
pub const ONE_FIFTEEN: Voice = Voice {
    low_cut: 55.0,
    low_q: 1.2,
    bands: [
        (80.0, 1.6, 4.0),
        (250.0, 1.0, -2.0),
        (500.0, 2.0, -2.0),
        (900.0, 3.0, 1.5),
        (1_300.0, 4.0, -2.0),
        (1_800.0, 3.0, 3.0),
        (2_300.0, 4.0, -3.0),
        (2_700.0, 4.0, 3.0),
        (3_200.0, 6.0, -4.0),
        (3_600.0, 6.0, 2.0),
    ],
    top: 3_800.0,
    reflections: [(0.8, 0.18), (1.5, 0.1)],
    gain: 0.6,
};
/// A tall closed box with eight 10-inch speakers: tight below, with more bite than the 15.
pub const EIGHT_TENS: Voice = Voice {
    low_cut: 60.0,
    low_q: 1.0,
    bands: [
        (90.0, 1.5, 3.0),
        (300.0, 1.0, -1.5),
        (700.0, 2.0, -2.0),
        (1_200.0, 3.0, 1.5),
        (1_700.0, 4.0, -2.0),
        (2_300.0, 3.0, 3.5),
        (2_900.0, 4.0, -3.0),
        (3_500.0, 4.0, 3.0),
        (4_100.0, 6.0, -4.0),
        (4_600.0, 6.0, 2.0),
    ],
    top: 4_800.0,
    reflections: [(0.5, 0.2), (1.2, 0.14)],
    gain: 0.55,
};
/// A closed bass box with four 10-inch speakers and a little horn's worth of top.
pub const BASS_FOUR_TENS: Voice = Voice {
    low_cut: 50.0,
    low_q: 1.0,
    bands: [
        (85.0, 1.5, 3.0),
        (280.0, 1.0, -1.5),
        (650.0, 2.0, -1.5),
        (1_300.0, 3.0, 1.0),
        (1_900.0, 4.0, -1.5),
        (2_600.0, 3.0, 3.0),
        (3_300.0, 4.0, -2.0),
        (4_200.0, 4.0, 3.0),
        (5_200.0, 5.0, -3.0),
        (6_000.0, 5.0, 2.0),
    ],
    top: 7_000.0,
    reflections: [(0.45, 0.2), (1.1, 0.12)],
    gain: 0.6,
};
// ANCHOR_END: voices

/// A second-order filter, as its difference equation.
#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    held: [f64; 2],
}

#[derive(Clone, Copy)]
enum Shape {
    Peak(f64),
    High,
    Low,
}

impl Biquad {
    /// Robert Bristow-Johnson's cookbook formulas.
    fn new(shape: Shape, hz: f64, q: f64, sample_rate: f64) -> Self {
        // Well below half the sample rate, where the formulas hold.
        let w = 2.0 * PI * hz.min(0.45 * sample_rate) / sample_rate;
        let (sin, cos) = w.sin_cos();
        let alpha = sin / (2.0 * q);
        let (b, a0, a) = match shape {
            Shape::Peak(db) => {
                let g = 10.0_f64.powf(db / 40.0);
                (
                    [1.0 + alpha * g, -2.0 * cos, 1.0 - alpha * g],
                    1.0 + alpha / g,
                    [-2.0 * cos, 1.0 - alpha / g],
                )
            }
            Shape::High => (
                [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
                1.0 + alpha,
                [-2.0 * cos, 1.0 - alpha],
            ),
            Shape::Low => (
                [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0],
                1.0 + alpha,
                [-2.0 * cos, 1.0 - alpha],
            ),
        };
        Biquad {
            b: b.map(|x| x / a0),
            a: a.map(|x| x / a0),
            held: [0.0; 2],
        }
    }

    fn advance(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.held[0];
        self.held[0] = flush(self.b[1] * x - self.a[0] * y + self.held[1]);
        self.held[1] = flush(self.b[2] * x - self.a[1] * y);
        y
    }
}

pub struct Cabinet {
    low_cut: Biquad,
    bands: [Biquad; BANDS],
    roll_off: [Biquad; 2],
    path: Delay,
    /// Each reflection's delay in samples, and strength.
    reflections: [(f64, f64); 2],
    gain: f64,
}

impl Cabinet {
    pub fn new(voice: Voice, sample_rate: f64) -> Self {
        let new = |shape, hz, q| Biquad::new(shape, hz, q, sample_rate);
        let reflections = voice
            .reflections
            .map(|(ms, gain)| (ms * 1e-3 * sample_rate, gain));
        Cabinet {
            low_cut: new(Shape::High, voice.low_cut, voice.low_q),
            bands: voice.bands.map(|(hz, q, db)| new(Shape::Peak(db), hz, q)),
            // Two sections that together make a fourth-order Butterworth low-pass.
            roll_off: [0.541, 1.307].map(|q| new(Shape::Low, voice.top, q)),
            path: Delay::new((4e-3 * sample_rate) as usize),
            reflections,
            gain: voice.gain,
        }
    }

    // ANCHOR: cabinet
    pub fn advance(&mut self, input: f64) -> f64 {
        let mut y = self.low_cut.advance(input);
        for band in &mut self.bands {
            y = band.advance(y);
        }
        for stage in &mut self.roll_off {
            y = stage.advance(y);
        }
        // Sound that went the long way round adds to the direct sound at some pitches and
        // takes from it at others.
        self.path.push(y);
        for (delay, strength) in self.reflections {
            y += strength * self.path.read(delay);
        }
        self.gain * y
    }
    // ANCHOR_END: cabinet
}

/// The longest impulse response kept, in samples: 43 ms at 48 kHz. A close-miked cabinet has
/// died away well before that.
pub const TAPS: usize = 2048;

/// A measured cabinet: each output sample is the last samples in, weighted by the response.
pub struct Impulse {
    /// The response as loaded, then scaled.
    raw: Vec<f32>,
    taps: Box<[f32; TAPS]>,
    /// The last inputs, newest first, written twice so that any `TAPS` of them lie in a row.
    past: Box<[f32; 2 * TAPS]>,
    at: usize,
    length: usize,
    fresh: bool,
    sample_rate: f64,
}

impl Impulse {
    pub fn new(sample_rate: f64) -> Self {
        Impulse {
            raw: Vec::new(),
            taps: Box::new([0.0; TAPS]),
            past: Box::new([0.0; 2 * TAPS]),
            at: 0,
            length: 0,
            fresh: false,
            sample_rate,
        }
    }

    /// Makes room for a response of `samples` at the sound's own rate, to be filled by the
    /// caller. None at all takes it out again.
    pub fn room(&mut self, samples: usize) -> &mut [f32] {
        self.raw = vec![0.0; samples.min(TAPS)];
        self.past.fill(0.0);
        self.length = 0;
        self.fresh = true;
        &mut self.raw
    }

    /// Scales the response so that a cabinet neither shouts nor whispers, whatever level it was
    /// recorded at.
    fn prepare(&mut self) {
        self.fresh = false;
        self.taps.fill(0.0);
        let clean = |x: f32| if x.is_finite() { f64::from(x) } else { 0.0 };
        let energy: f64 = self.raw.iter().map(|&x| clean(x) * clean(x)).sum();
        if energy <= 0.0 {
            return;
        }
        // A cabinet passes about the lowest 5 kHz, and should pass that at about its own level.
        let scale = (10_000.0 / self.sample_rate / energy).sqrt();
        for (tap, &x) in self.taps.iter_mut().zip(&self.raw) {
            *tap = (scale * clean(x)) as f32;
        }
        self.length = self.raw.len();
    }

    /// The sound through the loaded response, or `None` if there is none.
    // ANCHOR: convolve
    pub fn advance(&mut self, input: f64) -> Option<f64> {
        if self.fresh {
            self.prepare();
        }
        if self.length == 0 {
            return None;
        }
        self.at = if self.at == 0 { TAPS - 1 } else { self.at - 1 };
        let x = input as f32;
        self.past[self.at] = x;
        self.past[self.at + TAPS] = x;
        let used = self.length.next_multiple_of(8);
        let recent = &self.past[self.at..self.at + used];
        // Eight sums side by side, which the compiler can do at once.
        let mut sums = [0.0_f32; 8];
        let (taps, past) = (self.taps[..used].as_chunks::<8>(), recent.as_chunks::<8>());
        for (taps, past) in taps.0.iter().zip(past.0) {
            for i in 0..8 {
                sums[i] += taps[i] * past[i];
            }
        }
        Some(f64::from(sums.iter().sum::<f32>()))
    }
    // ANCHOR_END: convolve
}
