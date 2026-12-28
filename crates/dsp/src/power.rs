//! The output stage: two tubes pushing and pulling on a transformer, fed by a supply that sags.

use crate::tubes::{P6L6, P6V6, Pentode, TWO_EL34, TWO_EL84, grid};

/// What sets one amp's output stage apart from another's.
#[derive(Clone, Copy)]
pub struct Stage {
    pub tube: Pentode,
    coupling: f64,
    leak: f64,
    /// The voltage the grids' leak resistors return to: below ground for "fixed bias".
    bias: f64,
    /// A resistor shared by both cathodes, with its capacitor, or `None` to ground them.
    cathode: Option<(f64, f64)>,
    /// The transformer's load on each tube: a quarter of the resistance plate to plate.
    load: f64,
    /// The supply with nothing drawn, what the rectifier loses per amp, and its reservoir.
    unloaded: f64,
    rectifier: f64,
    reservoir: f64,
    /// What feeds the screens, and the current the preamp takes through it.
    dropper: f64,
    preamp: f64,
    /// The plate swing that counts as full scale.
    full: f64,
}

/// A 5E3: 6V6 tubes biased by a shared cathode resistor, and a soft valve rectifier.
pub const DELUXE: Stage = Stage {
    tube: P6V6,
    coupling: 0.1e-6,
    leak: 220_000.0,
    bias: 0.0,
    cathode: Some((250.0, 25e-6)),
    load: 2_000.0,
    unloaded: 440.0,
    rectifier: 850.0,
    reservoir: 16e-6,
    dropper: 8_200.0,
    preamp: 0.004,
    full: 300.0,
};

/// A 5F6-A: 6L6-type tubes with fixed bias, a stiffer rectifier and much more reservoir.
pub const BASSMAN_POWER: Stage = Stage {
    tube: P6L6,
    coupling: 0.1e-6,
    leak: 220_000.0,
    bias: -48.0,
    cathode: None,
    load: 1_050.0,
    unloaded: 460.0,
    rectifier: 180.0,
    reservoir: 40e-6,
    // The choke and the screen resistors.
    dropper: 500.0,
    preamp: 0.01,
    full: 400.0,
};

/// A JTM45: KT66 tubes, here taken to be like the 6L6 they are close to.
pub const JTM45_POWER: Stage = Stage {
    load: 1_650.0,
    reservoir: 32e-6,
    ..BASSMAN_POWER
};

/// A 100 W "Plexi": four EL34s, silicon rectifiers that barely sag, and small coupling
/// capacitors.
pub const PLEXI_POWER: Stage = Stage {
    tube: TWO_EL34,
    coupling: 0.022e-6,
    leak: 220_000.0,
    bias: -40.0,
    cathode: None,
    load: 425.0,
    unloaded: 500.0,
    rectifier: 60.0,
    reservoir: 50e-6,
    dropper: 200.0,
    preamp: 0.012,
    full: 450.0,
};

/// An AC30: four EL84s biased by one small cathode resistor, running hot.
pub const VOX_POWER: Stage = Stage {
    tube: TWO_EL84,
    coupling: 0.1e-6,
    leak: 220_000.0,
    bias: 0.0,
    cathode: Some((50.0, 250e-6)),
    load: 1_000.0,
    unloaded: 370.0,
    rectifier: 150.0,
    reservoir: 16e-6,
    dropper: 200.0,
    preamp: 0.006,
    full: 270.0,
};

/// One output tube with the capacitor that brings it its signal.
#[derive(Clone, Copy)]
struct Side {
    /// Volts across the coupling capacitor.
    held: f64,
    grid: f64,
}

impl Side {
    // ANCHOR: blocking
    /// The grid sits behind a capacitor. Driven past the cathode, it draws current, which charges
    /// the capacitor and pushes the tube's bias colder until the charge leaks away.
    fn advance(&mut self, stage: &Stage, signal: f64, cathode: f64, step: f64) {
        let step_over_c = step / stage.coupling;
        let mut v = self.grid;
        for _ in 0..8 {
            // The capacitor's charge after this step must agree with the grid voltage it leaves.
            let (amps, slope) = grid(v - cathode);
            let into = (v - stage.bias) / stage.leak + amps;
            let error = v - (signal - self.held - step_over_c * into);
            let change = error / (1.0 + step_over_c * (1.0 / stage.leak + slope));
            v -= change.clamp(-5.0, 5.0);
            if change.abs() < 1e-4 {
                break;
            }
        }
        self.held = signal - v;
        self.grid = v;
    }
    // ANCHOR_END: blocking
}

#[derive(Clone, Copy)]
pub struct PushPull {
    of: Stage,
    step: f64,
    sides: [Side; 2],
    cathode: f64,
    supply: f64,
    screen: f64,
    /// Half the voltage across the transformer's primary.
    swing: f64,
}

impl PushPull {
    /// `a` and `b` are the two signals' resting voltages.
    pub fn new(of: Stage, rate: f64, a: f64, b: f64) -> Self {
        let side = |signal: f64| Side {
            held: signal - of.bias,
            grid: of.bias,
        };
        let mut stage = PushPull {
            of,
            step: 1.0 / rate,
            sides: [side(a), side(b)],
            cathode: if of.cathode.is_some() { 19.0 } else { 0.0 },
            supply: 0.85 * of.unloaded,
            screen: 0.8 * of.unloaded,
            swing: 0.0,
        };
        // Let the bias and supply find their resting values before the first note.
        for _ in 0..(1.5 * rate) as usize {
            stage.advance(a, b);
        }
        stage
    }

    /// How far the swing moves at once for each volt the two signals move apart, from where the
    /// stage rests.
    pub fn gain(&self, a: f64, b: f64) -> f64 {
        const NUDGE: f64 = 0.5;
        let mut up = *self;
        let mut down = *self;
        up.advance(a + NUDGE, b - NUDGE);
        down.advance(a - NUDGE, b + NUDGE);
        (up.swing - down.swing) / (4.0 * NUDGE)
    }

    /// Half the voltage across the transformer's primary, in volts.
    pub fn swing(&self) -> f64 {
        self.swing
    }

    pub fn supply_volts(&self) -> f64 {
        self.supply
    }

    pub fn screen_volts(&self) -> f64 {
        self.screen
    }

    pub fn cathode_volts(&self) -> f64 {
        self.cathode
    }

    pub fn advance(&mut self, a: f64, b: f64) -> f64 {
        for (side, signal) in self.sides.iter_mut().zip([a, b]) {
            side.advance(&self.of, signal, self.cathode, self.step);
        }
        let [one, two] = [0, 1].map(|i| self.sides[i].grid - self.cathode);
        let vs = self.screen - self.cathode;
        let (tube, load) = (self.of.tube, self.of.load);

        // ANCHOR: load
        // One plate falls as the other rises, by `swing`, which is what the two currents'
        // difference makes across the transformer. Solve for it with Newton's method.
        let rest = self.supply - self.cathode;
        let mut u = self.swing;
        let mut plates = [0.0; 2];
        let (ea, eb) = (tube.emission(one, vs), tube.emission(two, vs));
        for _ in 0..20 {
            let (ia, ga) = tube.collect(ea, rest - u);
            let (ib, gb) = tube.collect(eb, rest + u);
            plates = [ia, ib];
            let change = (u - load * (ia - ib)) / (1.0 + load * (ga + gb));
            u -= change.clamp(-40.0, 40.0);
            if change.abs() < 1e-3 {
                break;
            }
        }
        self.swing = u;
        // ANCHOR_END: load

        // ANCHOR: sag
        // Loud playing draws more current. The rectifier cannot keep up without losing voltage,
        // so the supply dips and recovers: notes bloom.
        let screens = tube.screen(one, vs) + tube.screen(two, vs);
        let tubes = plates[0] + plates[1] + screens;
        let dropper = (self.supply - self.screen) / self.of.dropper;
        let charging = ((self.of.unloaded - self.supply) / self.of.rectifier).max(0.0);
        let drawn = plates[0] + plates[1] + dropper;
        self.supply += self.step / self.of.reservoir * (charging - drawn);
        self.screen += self.step / self.of.reservoir * (dropper - screens - self.of.preamp);
        if let Some((ohms, farads)) = self.of.cathode {
            self.cathode += self.step / farads * (tubes - self.cathode / ohms);
        }
        // ANCHOR_END: sag
        u / self.of.full
    }
}
