//! A bipolar transistor, by Ebers and Moll's equations.

use crate::circuit::Current2;

/// The voltage heat gives an electron at room temperature.
const VT: f64 = 0.025_85;

/// An NPN transistor: saturation current, and current gain forwards and turned round.
#[derive(Clone, Copy)]
pub struct Bjt {
    pub saturation: f64,
    pub forward: f64,
    pub reverse: f64,
}

/// The germanium pair of an early Fuzz Face. The real ones are PNP, with the battery the other
/// way round: mirrored here, which sounds the same. Germanium leaks far more than silicon, and
/// so turns on at about 0.2 V rather than 0.6 V.
pub const GERMANIUM_FIRST: Bjt = Bjt {
    saturation: 2e-7,
    forward: 70.0,
    reverse: 5.0,
};
pub const GERMANIUM_SECOND: Bjt = Bjt {
    forward: 120.0,
    ..GERMANIUM_FIRST
};

impl Bjt {
    // ANCHOR: bjt
    /// The currents for the voltages from base to emitter and from base to collector: first the
    /// one that flows from base to emitter, then the one from base to collector.
    pub fn currents(&self, be: f64, bc: f64) -> Current2 {
        // Two diodes back to back, each of whose current mostly carries on through to the third
        // leg. That "mostly" is the whole of the transistor.
        let diode = |v: f64| {
            let e = (v / VT).clamp(-40.0, 40.0).exp();
            (self.saturation * (e - 1.0), self.saturation * e / VT)
        };
        let (along, by_be) = diode(be);
        let (back, by_bc) = diode(bc);
        let more = 1.0 + 1.0 / self.forward;
        let less = 1.0 + 1.0 / self.reverse;
        Current2 {
            amps: [more * along - back, less * back - along],
            slope: [[more * by_be, -by_bc], [-by_be, less * by_bc]],
        }
    }
    // ANCHOR_END: bjt
}
