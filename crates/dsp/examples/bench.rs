use dsp::deluxe::{Front, Inverter};
use dsp::power::PushPull;
use std::time::Instant;
fn main() {
    let rate = 96_000.0;
    let n = 96_000;
    let s = |i: usize| (std::f64::consts::TAU * 220.0 * i as f64 / rate).sin();
    let mut f = Front::new(rate);
    f.set(0.8, 0.6);
    let t = Instant::now();
    let mut x = 0.0;
    for i in 0..n {
        x += f.advance(0.3 * s(i));
    }
    println!(
        "front    {:.2} us/sample ({x:.0})",
        t.elapsed().as_secs_f64() / n as f64 * 1e6
    );
    let mut v = Inverter::new(rate, 170.0);
    let t = Instant::now();
    for i in 0..n {
        x += v.advance(170.0 + 30.0 * s(i)).0;
    }
    println!(
        "inverter {:.2} us/sample ({x:.0})",
        t.elapsed().as_secs_f64() / n as f64 * 1e6
    );
    let mut p = PushPull::new(rate, 200.0, 50.0);
    let t = Instant::now();
    for i in 0..n {
        x += p.advance(200.0 + 30.0 * s(i), 50.0 - 30.0 * s(i));
    }
    println!(
        "power    {:.2} us/sample ({x:.0})",
        t.elapsed().as_secs_f64() / n as f64 * 1e6
    );
}
