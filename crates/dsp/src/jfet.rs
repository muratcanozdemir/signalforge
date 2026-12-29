//! A junction field-effect transistor, by Shockley's square law.

use crate::tubes::Current;

/// The gate voltage that shuts it off, and how fast current grows above that.
#[derive(Clone, Copy)]
pub struct Jfet {
    pub pinch_off: f64,
    pub beta: f64,
}

/// The J113 of the GK 800RB's boost stage, fitted to the factory manual's figures: the source
/// rests 0.6 V above the gate and the stage amplifies about twelve times.
pub const J113: Jfet = Jfet {
    pinch_off: -1.13,
    beta: 4.6e-3,
};

/// The 2SK117 of the JC-120's preamp, its "GR" grade.
pub const K117: Jfet = Jfet {
    pinch_off: -0.8,
    beta: 6e-3,
};

impl Jfet {
    // ANCHOR: jfet
    /// Drain current for gate and drain voltages measured from the source.
    pub fn drain(&self, vg: f64, vd: f64) -> Current {
        // Source and drain are alike: turned round, the gate is measured from the other end.
        if vd < 0.0 {
            let turned = self.drain(vg - vd, -vd);
            return Current {
                amps: -turned.amps,
                by_grid: -turned.by_grid,
                by_plate: turned.by_grid + turned.by_plate,
            };
        }
        let over = vg - self.pinch_off;
        if over <= 0.0 {
            Current::default()
        } else if vd < over {
            // The channel is still open end to end, and behaves like a resistor.
            Current {
                amps: self.beta * vd * (2.0 * over - vd),
                by_grid: 2.0 * self.beta * vd,
                by_plate: 2.0 * self.beta * (over - vd),
            }
        } else {
            Current {
                amps: self.beta * over * over,
                by_grid: 2.0 * self.beta * over,
                by_plate: 0.0,
            }
        }
    }
    // ANCHOR_END: jfet
}
