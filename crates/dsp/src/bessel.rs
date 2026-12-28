//! Bessel functions of the first kind, which give the strength of each FM sideband.

use std::f64::consts::PI;

/// J_n(x) from its integral form, (1/π) ∫₀^π cos(nθ − x sin θ) dθ.
///
/// The trapezoidal rule is exact to rounding here for the small orders and indices used in audio.
pub fn j(n: i32, x: f64) -> f64 {
    const STEPS: u32 = 200;
    let f = |theta: f64| (f64::from(n) * theta - x * theta.sin()).cos();
    let inner: f64 = (1..STEPS)
        .map(|k| f(PI * f64::from(k) / f64::from(STEPS)))
        .sum();
    (inner + 0.5 * (f(0.0) + f(PI))) / f64::from(STEPS)
}
