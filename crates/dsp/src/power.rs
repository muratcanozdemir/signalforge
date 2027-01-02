//! The output stage: two tubes pushing and pulling on a transformer with a loudspeaker behind it,
//! fed by a supply that sags.

use crate::flush::flush;
use std::f64::consts::TAU;

use crate::tubes::{P6L6, P6V6, Pentode, THREE_6550, TWO_6550, TWO_EL34, TWO_EL84, grid};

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
    /// Where the dropper hangs, as a share of the supply.
    tap: f64,
    /// The plate swing that counts as full scale.
    full: f64,
    /// Below this the transformer's inductance is too little to hold the load up.
    pub transformer_hz: f64,
    /// Where the speaker in its box resonates.
    pub speaker_hz: f64,
    /// A big stage: followers drive the grids directly, with no capacitor to charge, and diodes
    /// stop the plates going below zero when the transformer kicks back.
    direct: bool,
}

impl Stage {
    pub const fn bias(&self) -> f64 {
        self.bias
    }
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
    tap: 1.0,
    full: 300.0,
    transformer_hz: 45.0,
    speaker_hz: 115.0,
    direct: false,
};

/// An AB763 Deluxe Reverb: the same pair of 6V6 tubes as the 5E3, now with fixed bias, a stiffer
/// rectifier, a choke and twice the reservoir.
pub const DELUXE_REVERB_POWER: Stage = Stage {
    bias: -35.0,
    cathode: None,
    load: 1_650.0,
    unloaded: 430.0,
    rectifier: 200.0,
    reservoir: 32e-6,
    dropper: 600.0,
    preamp: 0.01,
    full: 360.0,
    transformer_hz: 40.0,
    speaker_hz: 95.0,
    ..DELUXE
};

/// A JCM800 2203 as sold in America: four 6550s, silicon rectifiers and fixed bias.
pub const JCM800_POWER: Stage = Stage {
    tube: TWO_6550,
    coupling: 0.022e-6,
    leak: 150_000.0,
    bias: -50.0,
    load: 425.0,
    ..PLEXI_POWER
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
    tap: 1.0,
    full: 400.0,
    transformer_hz: 30.0,
    speaker_hz: 95.0,
    direct: false,
};

/// A JTM45: KT66 tubes, here taken to be like the 6L6 they are close to.
pub const JTM45_POWER: Stage = Stage {
    load: 1_650.0,
    reservoir: 32e-6,
    speaker_hz: 125.0,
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
    tap: 1.0,
    full: 450.0,
    transformer_hz: 20.0,
    speaker_hz: 125.0,
    direct: false,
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
    tap: 1.0,
    full: 270.0,
    transformer_hz: 40.0,
    speaker_hz: 105.0,
    direct: false,
};

/// A B-15NC: 6L6GC tubes biased by a shared cathode resistor, a low-loss valve rectifier and a
/// transformer made to pass low notes.
pub const PORTAFLEX_POWER: Stage = Stage {
    tube: P6L6,
    coupling: 0.022e-6,
    leak: 270_000.0,
    bias: 0.0,
    cathode: Some((250.0, 50e-6)),
    load: 2_250.0,
    unloaded: 465.0,
    rectifier: 150.0,
    reservoir: 40e-6,
    dropper: 1_750.0,
    preamp: 0.008,
    tap: 1.0,
    full: 370.0,
    transformer_hz: 22.0,
    speaker_hz: 60.0,
    direct: false,
};

/// An SVT: six 6550 with fixed bias, screens at half the plates' voltage from a tap on the
/// supply, and silicon rectifiers into a big reservoir. Followers drive the grids directly, which
/// is a "coupling capacitor" too large to matter and no blocking.
pub const SVT_POWER: Stage = Stage {
    tube: THREE_6550,
    coupling: 1.0,
    leak: 47_000.0,
    bias: -38.0,
    cathode: None,
    load: 475.0,
    unloaded: 660.0,
    rectifier: 25.0,
    reservoir: 50e-6,
    dropper: 300.0,
    preamp: 0.02,
    tap: 0.5,
    full: 580.0,
    transformer_hz: 20.0,
    speaker_hz: 70.0,
    direct: true,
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
        // Driven by followers there is no capacitor to charge: the grid goes where it is put.
        if stage.direct {
            self.grid = signal - self.held;
            return;
        }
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

// ANCHOR: parts
/// A resistor, coil or capacitor over one time step: its voltage is `r` times its current plus
/// what its past leaves behind. That is the trapezoidal rule, as in `circuit.rs`.
#[derive(Clone, Copy, Default)]
struct Part {
    r: f64,
    /// -1 for a coil, 1 for a capacitor, 0 for a resistor.
    memory: f64,
    volts: f64,
    amps: f64,
}

impl Part {
    fn resistor(ohms: f64) -> Self {
        Part {
            r: ohms,
            ..Part::default()
        }
    }

    fn coil(henries: f64, step: f64) -> Self {
        Part {
            r: 2.0 * henries / step,
            memory: -1.0,
            ..Part::default()
        }
    }

    fn capacitor(farads: f64, step: f64) -> Self {
        Part {
            r: step / (2.0 * farads),
            memory: 1.0,
            ..Part::default()
        }
    }

    fn past(&self) -> f64 {
        // A capacitor keeps its voltage, and a coil pushes to keep its current.
        self.memory * (self.volts + self.r * self.amps)
    }

    fn take(&mut self, volts: f64) {
        self.amps = flush((volts - self.past()) / self.r);
        self.volts = flush(volts);
    }
}
// ANCHOR_END: parts

/// Parts side by side, seen as one: its `r`, and what its past leaves behind.
fn beside<const N: usize>(parts: &[Part; N]) -> (f64, f64) {
    let conductance: f64 = parts.iter().map(|p| 1.0 / p.r).sum();
    let past: f64 = parts.iter().map(|p| p.past() / p.r).sum();
    (1.0 / conductance, past / conductance)
}

// ANCHOR: speaker
/// What an 8 ohm guitar speaker looks like from its terminals.
#[derive(Clone, Copy)]
struct Speaker {
    /// The voice coil's wire.
    wire: Part,
    /// The coil's inductance, which the iron around it damps.
    coil: [Part; 2],
    /// The cone on its suspension, seen through the motor: a tuned circuit.
    cone: [Part; 3],
}

impl Speaker {
    /// `scale` is how many times the speaker's ohms the transformer makes them look.
    fn new(hz: f64, scale: f64, step: f64) -> Self {
        // Ohms at the terminals: the wire's, the peak's, and how sharp the peak is.
        const WIRE: f64 = 6.4;
        const PEAK: f64 = 45.0;
        const Q: f64 = 4.0;
        let w = TAU * hz;
        Speaker {
            wire: Part::resistor(WIRE * scale),
            coil: [Part::coil(1e-3 * scale, step), Part::resistor(40.0 * scale)],
            cone: [
                Part::resistor(PEAK * scale),
                Part::coil(PEAK * scale / (w * Q), step),
                Part::capacitor(Q / (w * PEAK * scale), step),
            ],
        }
    }

    /// The whole speaker as one part.
    fn as_one(&self) -> (f64, f64) {
        let (coil, coil_past) = beside(&self.coil);
        let (cone, cone_past) = beside(&self.cone);
        (self.wire.r + coil + cone, coil_past + cone_past)
    }

    fn take(&mut self, amps: f64) {
        let (coil, coil_past) = beside(&self.coil);
        let (cone, cone_past) = beside(&self.cone);
        self.wire.take(self.wire.r * amps);
        for part in &mut self.coil {
            part.take(coil * amps + coil_past);
        }
        for part in &mut self.cone {
            part.take(cone * amps + cone_past);
        }
    }
}
// ANCHOR_END: speaker

/// The output transformer, seen from one half of its primary, with the speaker across it.
#[derive(Clone, Copy)]
struct Load {
    /// The primary's own inductance, which shunts the bass past the speaker.
    primary: Part,
    speaker: Speaker,
    henries: f64,
    /// Volt-seconds in the core, and where it begins to saturate.
    flux: f64,
    knee: f64,
    step: f64,
}

impl Load {
    fn new(of: &Stage, step: f64) -> Self {
        let henries = of.load / (TAU * of.transformer_hz);
        Load {
            primary: Part::coil(henries, step),
            speaker: Speaker::new(of.speaker_hz, of.load / 8.0, step),
            henries,
            // Full swing at 50 Hz is as much as the iron will take.
            flux: 0.0,
            knee: of.full / (TAU * 50.0),
            step,
        }
    }

    // ANCHOR: core
    /// What the core draws beyond a perfect coil's share, once it nears saturation.
    fn saturation(&self) -> f64 {
        let over = (self.flux / self.knee).clamp(-1.6, 1.6);
        self.flux / self.henries * over.powi(8)
    }
    // ANCHOR_END: core

    /// Seen from the tubes: the primary's voltage is `r` times the current in, plus `rest`.
    fn as_one(&self) -> (f64, f64) {
        let (speaker, past) = self.speaker.as_one();
        let conductance = 1.0 / speaker + 1.0 / self.primary.r;
        let sources = past / speaker + self.primary.past() / self.primary.r - self.saturation();
        (1.0 / conductance, sources / conductance)
    }

    /// Moves on one step with `volts` on the primary.
    fn take(&mut self, volts: f64) {
        let (speaker, past) = self.speaker.as_one();
        self.speaker.take((volts - past) / speaker);
        // The flux is the sum of the voltage over time.
        self.flux += 0.5 * self.step * (volts + self.primary.volts);
        // A winding has some resistance, which stops a steady current building up for ever.
        self.flux = flush(self.flux * (1.0 - self.step * 20.0));
        self.primary.take(volts);
    }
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
    transformer: Load,
    /// What the two tubes' difference last put into the transformer.
    drive: f64,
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
            transformer: Load::new(&of, 1.0 / rate),
            drive: 0.0,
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

    /// Half the voltage across the transformer's primary, in volts: what the speaker gets, times
    /// the turns.
    pub fn swing(&self) -> f64 {
        self.swing
    }

    /// Where the swing is heading next if the tubes' currents stay as they are.
    /// Output pentodes behave nearly as current sources, so this is a close guess.
    pub fn coming(&self) -> f64 {
        let (ohms, past) = self.transformer.as_one();
        past + ohms * self.drive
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
        let tube = self.of.tube;

        // ANCHOR: load
        // One plate falls as the other rises, by `swing`, which is what the two currents'
        // difference makes across the transformer and the speaker behind it. Solve for it with
        // Newton's method.
        let (ohms, past) = self.transformer.as_one();
        let rest = self.supply - self.cathode;
        let mut plates = [0.0; 2];
        let (ea, eb) = (tube.emission(one, vs), tube.emission(two, vs));
        // A plate collects at most π/2 times what is let through, so the answer lies between
        // these. The error only rises with `u`, so each try narrows them. A Newton step that
        // would leave them, or is not at least halving the step before, is replaced by halving
        // the gap: on the sharp knee Newton can bounce from side to side for ever.
        let mut low = past - ohms * eb * 1.6;
        let mut high = past + ohms * ea * 1.6;
        let mut u = self.swing.clamp(low, high);
        let mut last = high - low;
        for _ in 0..50 {
            let (ia, ga) = tube.collect(ea, rest - u);
            let (ib, gb) = tube.collect(eb, rest + u);
            plates = [ia, ib];
            let error = u - past - ohms * (ia - ib);
            if error > 0.0 {
                high = u;
            } else {
                low = u;
            }
            let slope = 1.0 + ohms * (ga + gb);
            let mut next = u - error / slope;
            if !(low..=high).contains(&next) || (2.0 * error).abs() > (last * slope).abs() {
                next = 0.5 * (low + high);
            }
            let change = next - u;
            u = next;
            last = change;
            if change.abs() < 1e-3 {
                break;
            }
        }
        // The kick of a coil when both sides let go has nowhere to stop in this model; diodes,
        // where the stage has them, hold each plate at or above zero.
        if self.of.direct {
            u = u.clamp(-rest.max(0.0), rest.max(0.0));
        }
        self.swing = flush(u);
        self.drive = flush(plates[0] - plates[1]);
        self.transformer.take(u);
        // ANCHOR_END: load

        // ANCHOR: sag
        // Loud playing draws more current. The rectifier cannot keep up without losing voltage,
        // so the supply dips and recovers: notes bloom.
        let screens = tube.screen(one, vs) + tube.screen(two, vs);
        let tubes = plates[0] + plates[1] + screens;
        let dropper = (self.of.tap * self.supply - self.screen) / self.of.dropper;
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
