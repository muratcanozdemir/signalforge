//! A struck-string envelope: a quick rise, an exponential fall, and a faster fall on key release.

/// Level below which a note is inaudible and its voice is free again.
const SILENT: f64 = 1e-4;
/// Seconds taken to reach full level. Zero would click.
const ATTACK: f64 = 0.002;

#[derive(Clone, Copy, Default)]
pub struct Envelope {
    level: f64,
    rise: f64,
    fall: f64,
    release: f64,
    rising: bool,
}

/// The factor per sample that falls by 60 dB in `seconds`.
fn per_sample(seconds: f64, sample_rate: f64) -> f64 {
    0.001_f64.powf(1.0 / (seconds * sample_rate))
}

impl Envelope {
    /// Starts from the present level, so that striking a sounding note again does not click.
    pub fn strike(&mut self, decay: f64, sample_rate: f64) {
        self.rise = 1.0 / (ATTACK * sample_rate);
        self.fall = per_sample(decay, sample_rate);
        self.release = self.fall;
        self.rising = true;
    }

    /// The key came up: the damper falls.
    pub fn damp(&mut self, seconds: f64, sample_rate: f64) {
        self.release = self.fall.min(per_sample(seconds, sample_rate));
        self.fall = self.release;
        self.rising = false;
    }

    pub fn advance(&mut self) -> f64 {
        if self.rising {
            self.level += self.rise;
            if self.level >= 1.0 {
                self.level = 1.0;
                self.rising = false;
            }
        } else {
            self.level *= self.fall;
            if self.level < SILENT {
                self.level = 0.0;
            }
        }
        self.level
    }

    pub fn level(&self) -> f64 {
        self.level
    }

    pub fn active(&self) -> bool {
        self.rising || self.level > 0.0
    }
}
