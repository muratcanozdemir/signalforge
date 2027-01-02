//! Valve characteristics, after Norman Koren's formulas for SPICE, with commonly quoted values.

/// A triode's constants.
#[derive(Clone, Copy)]
pub struct Triode {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kp: f64,
    pub kvb: f64,
}

/// The first preamp tube of a tweed Deluxe.
pub const T12AY7: Triode = Triode {
    mu: 44.16,
    ex: 1.113,
    kg1: 1192.0,
    kp: 409.96,
    kvb: 300.0,
};
pub const T12AX7: Triode = Triode {
    mu: 100.0,
    ex: 1.4,
    kg1: 1060.0,
    kp: 600.0,
    kvb: 300.0,
};

/// The octal twin triode of the early Ampegs, from Koren's library.
pub const T6SL7: Triode = Triode {
    mu: 75.89,
    ex: 1.233,
    kg1: 1735.2,
    kp: 1725.27,
    kvb: 7.0,
};

/// The lower-gain cousin of the 12AX7, and half of a 12DW7.
pub const T12AU7: Triode = Triode {
    mu: 21.5,
    ex: 1.3,
    kg1: 1180.0,
    kp: 84.0,
    kvb: 300.0,
};
/// A driver triode, taken as a 12AU7 passing twice the current.
pub const T12BH7: Triode = Triode {
    kg1: 590.0,
    ..T12AU7
};

/// A triode between the other two in gain, that drives more current: inverters and reverbs.
pub const T12AT7: Triode = Triode {
    mu: 60.0,
    ex: 1.35,
    kg1: 460.0,
    kp: 300.0,
    kvb: 300.0,
};
/// Both halves of one side by side, passing twice the current.
pub const T12AT7_PAIR: Triode = Triode {
    kg1: 230.0,
    ..T12AT7
};

/// ln(1 + eᵃ) and its slope, without overflowing.
fn softplus(a: f64) -> (f64, f64) {
    if a > 30.0 {
        (a, 1.0)
    } else {
        let e = a.exp();
        (e.ln_1p(), e / (1.0 + e))
    }
}

/// xⁿ for positive x. In the browser this is much quicker than `powf`, which also handles every
/// awkward case.
fn power(x: f64, n: f64) -> f64 {
    if x > 0.0 { (n * x.ln()).exp() } else { 0.0 }
}

/// A current and how it changes with the grid and plate voltages.
#[derive(Clone, Copy, Default)]
pub struct Current {
    pub amps: f64,
    pub by_grid: f64,
    pub by_plate: f64,
}

impl Triode {
    // ANCHOR: triode
    /// Plate current for grid and plate voltages measured from the cathode.
    pub fn plate(&self, vg: f64, vp: f64) -> Current {
        if vp <= 0.0 {
            return Current::default();
        }
        let root = (self.kvb + vp * vp).sqrt();
        let (soft, slope) = softplus(self.kp * (1.0 / self.mu + vg / root));
        let e1 = vp / self.kp * soft;
        if e1 <= 0.0 {
            return Current::default();
        }
        let amps = 2.0 * power(e1, self.ex) / self.kg1;
        let by_e1 = self.ex * amps / e1;
        Current {
            amps,
            by_grid: by_e1 * vp * slope / root,
            by_plate: by_e1 * (soft / self.kp - slope * vg * vp * vp / (root * root * root)),
        }
    }
    // ANCHOR_END: triode
}

/// The current into a grid, and its slope. It flows once the grid nears the cathode's voltage, and
/// is what makes a hard-driven stage squash and recover slowly.
pub fn grid(vg: f64) -> (f64, f64) {
    // Well below the cathode the current is under a nanoamp.
    if vg < -1.0 {
        return (0.0, 0.0);
    }
    let (soft, slope) = softplus(vg / 0.1);
    (0.1 * soft / 2000.0, slope / 2000.0)
}

/// A beam tetrode or pentode's constants.
#[derive(Clone, Copy)]
pub struct Pentode {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kg2: f64,
    pub kp: f64,
    pub kvb: f64,
}

/// The bigger output tube of the Bassman (a 5881 is a kind of 6L6).
pub const P6L6: Pentode = Pentode {
    mu: 8.7,
    ex: 1.35,
    kg1: 1460.0,
    kg2: 4500.0,
    kp: 48.0,
    kvb: 12.0,
};

/// Two of the British EL34 side by side, as one: twice the current.
pub const TWO_EL34: Pentode = Pentode {
    mu: 11.0,
    ex: 1.35,
    kg1: 325.0,
    kg2: 2100.0,
    kp: 60.0,
    kvb: 24.0,
};

/// The small British output tube, from the figures in Koren's library, except `kg2`: theirs
/// gives a quarter of the screen current in the datasheet, so it is set from that.
pub const EL84: Pentode = Pentode {
    mu: 21.29,
    ex: 1.24,
    kg1: 401.7,
    kg2: 1155.0,
    kp: 111.04,
    kvb: 17.9,
};
/// Two side by side, as one.
pub const TWO_EL84: Pentode = Pentode {
    kg1: 200.85,
    kg2: 577.5,
    ..EL84
};

/// Two 6550 side by side, as one, with Koren's figures for one of them.
pub const TWO_6550: Pentode = Pentode {
    mu: 7.9,
    ex: 1.35,
    kg1: 890.0 / 2.0,
    kg2: 4200.0 / 2.0,
    kp: 60.0,
    kvb: 24.0,
};
/// Three of them.
pub const THREE_6550: Pentode = Pentode {
    mu: 7.9,
    ex: 1.35,
    kg1: 890.0 / 3.0,
    kg2: 4200.0 / 3.0,
    kp: 60.0,
    kvb: 24.0,
};

pub const P6V6: Pentode = Pentode {
    mu: 10.7,
    ex: 1.31,
    kg1: 1672.0,
    kg2: 4500.0,
    kp: 41.16,
    kvb: 12.7,
};

impl Pentode {
    /// The current the grids let through, for control grid `vg` and screen `vs`.
    pub fn emission(&self, vg: f64, vs: f64) -> f64 {
        if vs <= 0.0 {
            return 0.0;
        }
        let (soft, _) = softplus(self.kp * (1.0 / self.mu + vg / vs));
        2.0 * power(vs / self.kp * soft, self.ex) / self.kg1
    }

    /// How much of it the plate collects at `vp`, and the slope: below the "knee", not all.
    pub fn collect(&self, emission: f64, vp: f64) -> (f64, f64) {
        if vp <= 0.0 {
            return (0.0, 0.0);
        }
        let knee = vp / self.kvb;
        (
            emission * knee.atan(),
            emission / (self.kvb * (1.0 + knee * knee)),
        )
    }

    pub fn screen(&self, vg: f64, vs: f64) -> f64 {
        power(vs / self.mu + vg, self.ex) / self.kg2
    }
}
