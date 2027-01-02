//! Numbers that only ever decay, as a filter's do in silence, end up "subnormal": smaller than
//! the usual format holds at full precision. Processors work on those many times more slowly, and
//! WebAssembly has no way to switch that off, so silence would cost more than sound.

/// A value far too small to hear or to matter, made exactly zero. Everything that feeds itself
/// goes through this.
#[inline]
pub fn flush(x: f64) -> f64 {
    if x.abs() < 1e-30 { 0.0 } else { x }
}
