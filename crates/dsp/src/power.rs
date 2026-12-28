//! The output stage: two 6V6 tubes pushing and pulling on a transformer, biased by a shared
//! cathode resistor, and fed by a supply that sags.

use crate::tubes::{P6V6, grid};

const COUPLING: f64 = 0.1e-6;
const GRID_LEAK: f64 = 220_000.0;
const CATHODE_OHMS: f64 = 250.0;
const CATHODE_FARADS: f64 = 25e-6;
/// The transformer's load on each tube: a quarter of the 8 kΩ plate to plate.
const LOAD: f64 = 2_000.0;
/// The supply with nothing drawn, and what the valve rectifier loses per amp.
const UNLOADED: f64 = 440.0;
const RECTIFIER_OHMS: f64 = 850.0;
const RESERVOIR: f64 = 16e-6;
/// The dropper feeding the screens, and the current the preamp takes through it.
const SCREEN_OHMS: f64 = 8_200.0;
const PREAMP_AMPS: f64 = 0.004;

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
    fn advance(&mut self, signal: f64, cathode: f64, step: f64) {
        let mut v = self.grid;
        for _ in 0..8 {
            // The capacitor's charge after this step must agree with the grid voltage it leaves.
            let (amps, slope) = grid(v - cathode);
            let into = v / GRID_LEAK + amps;
            let error = v - (signal - self.held - step / COUPLING * into);
            let change = error / (1.0 + step / COUPLING * (1.0 / GRID_LEAK + slope));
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

pub struct PushPull {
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
    pub fn new(rate: f64, a: f64, b: f64) -> Self {
        let mut stage = PushPull {
            step: 1.0 / rate,
            sides: [Side { held: a, grid: 0.0 }, Side { held: b, grid: 0.0 }],
            cathode: 19.0,
            supply: 370.0,
            screen: 295.0,
            swing: 0.0,
        };
        // Let the bias and supply find their resting values before the first note.
        for _ in 0..(0.5 * rate) as usize {
            stage.advance(a, b);
        }
        stage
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
            side.advance(signal, self.cathode, self.step);
        }
        let [one, two] = [0, 1].map(|i| self.sides[i].grid - self.cathode);
        let vs = self.screen - self.cathode;

        // ANCHOR: load
        // One plate falls as the other rises, by `swing`, which is what the two currents'
        // difference makes across the transformer. Solve for it with Newton's method.
        let rest = self.supply - self.cathode;
        let mut u = self.swing;
        let mut plates = [0.0; 2];
        let (ea, eb) = (P6V6.emission(one, vs), P6V6.emission(two, vs));
        for _ in 0..20 {
            let (ia, ga) = P6V6.collect(ea, rest - u);
            let (ib, gb) = P6V6.collect(eb, rest + u);
            plates = [ia, ib];
            let change = (u - LOAD * (ia - ib)) / (1.0 + LOAD * (ga + gb));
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
        let screens = P6V6.screen(one, vs) + P6V6.screen(two, vs);
        let tubes = plates[0] + plates[1] + screens;
        let dropper = (self.supply - self.screen) / SCREEN_OHMS;
        let charging = ((UNLOADED - self.supply) / RECTIFIER_OHMS).max(0.0);
        let drawn = plates[0] + plates[1] + dropper;
        self.supply += self.step / RESERVOIR * (charging - drawn);
        self.screen += self.step / RESERVOIR * (dropper - screens - PREAMP_AMPS);
        self.cathode += self.step / CATHODE_FARADS * (tubes - self.cathode / CATHODE_OHMS);
        // ANCHOR_END: sag
        u / 300.0
    }
}
