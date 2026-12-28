//! The nonlinear circuits against ngspice, a circuit simulator written by other people.
//!
//! The netlists here are typed out from the component values, not generated from the Rust, so that
//! a wrong connection shows up as well as a wrong solver. They need `ngspice` on the path:
//! `cargo test --release --test spice -- --ignored --nocapture`

use std::f64::consts::TAU;
use std::fmt::Write;
use std::process::Command;

use dsp::deluxe::{Front, Inverter};
use dsp::head::{Head, PLEXI};
use dsp::overdrive::Clipper;
use dsp::power::{DELUXE, PushPull};
use dsp::tubes::{P6V6, T12AX7, T12AY7, Triode};

const RATE: f64 = 192_000.0;

/// A sine source from ground to `node`.
fn sine(node: &str, offset: f64, size: f64, hz: f64) -> String {
    format!("Vin {node} 0 SIN({offset} {size} {hz})\n")
}

/// ln(1 + eˣ), safe for large x.
fn softplus(x: &str) -> String {
    format!("(({x}) > 30 ? ({x}) : ln(1 + exp({x})))")
}

/// The current into a grid, as in `tubes::grid`.
fn grid_current(name: &str, grid: &str, cathode: &str) -> String {
    let vg = format!("V({grid},{cathode})");
    let soft = softplus(&format!("{vg} / 0.1"));
    format!("B{name}g {grid} {cathode} I = {vg} < -1 ? 0 : 0.1 * {soft} / 2000\n")
}

/// Koren's triode.
fn triode(name: &str, t: Triode, grid: &str, plate: &str, cathode: &str) -> String {
    let (vg, vp) = (
        format!("V({grid},{cathode})"),
        format!("V({plate},{cathode})"),
    );
    let inner = format!(
        "{} * (1 / {} + {vg} / sqrt({} + {vp} * {vp}))",
        t.kp, t.mu, t.kvb
    );
    let e1 = format!("({vp} / {} * {})", t.kp, softplus(&inner));
    format!(
        "B{name}p {plate} {cathode} I = {vp} > 0 ? 2 * pow({e1}, {}) / {} : 0\n{}",
        t.ex,
        t.kg1,
        grid_current(name, grid, cathode)
    )
}

/// Runs `netlist` and returns the voltages of `nodes` at each of the first `samples` steps of
/// `RATE`, starting one step in, as `Circuit::advance` does.
fn spice(name: &str, netlist: &str, nodes: &[&str], samples: usize) -> Vec<Vec<f64>> {
    let dir = std::env::temp_dir().join(format!("signalforge-spice-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let (step, stop) = (1.0 / RATE, samples as f64 / RATE);
    let wanted = nodes.iter().fold(String::new(), |mut all, n| {
        let _ = write!(all, " v({n})");
        all
    });
    let deck = format!(
        "{name}\n{netlist}.options reltol=1e-6 method=trap\n.control\n\
         tran {step:e} {stop:e} 0 {:e}\nlinearize\nset wr_singlescale\nwrdata out.data{wanted}\n\
         .endc\n.end\n",
        step / 8.0
    );
    std::fs::write(dir.join("deck.cir"), deck).expect("netlist written");
    let run = Command::new("ngspice")
        .args(["-b", "deck.cir"])
        .current_dir(&dir)
        .output()
        .expect("ngspice runs: is it installed?");
    let data = std::fs::read_to_string(dir.join("out.data")).unwrap_or_else(|e| {
        panic!(
            "{name}: no output ({e})\n{}\n{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    std::fs::remove_dir_all(&dir).expect("scratch directory removed");
    let rows: Vec<Vec<f64>> = data
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|x| x.parse().expect("a number"))
                .collect()
        })
        .collect();
    assert!(rows.len() > samples, "{name}: only {} rows", rows.len());
    (1..=nodes.len())
        .map(|column| rows[1..=samples].iter().map(|r| r[column]).collect())
        .collect()
}

/// The largest and the root-mean-square difference, as fractions of how far the reference swings
/// either side of its middle.
fn check(what: &str, ours: &[f64], theirs: &[f64], within: f64) {
    let (low, high) = theirs
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
    let swing = (high - low) / 2.0;
    let (mut worst, mut squares) = (0.0_f64, 0.0);
    for (a, b) in ours.iter().zip(theirs) {
        worst = worst.max((a - b).abs());
        squares += (a - b) * (a - b);
    }
    let rms = (squares / theirs.len() as f64).sqrt();
    println!(
        "{what}: swing {swing:.3} V, worst {:.3}%, rms {:.3}%",
        100.0 * worst / swing,
        100.0 * rms / swing
    );
    assert!(worst < within * swing, "{what}: differs by {worst} V");
}

/// Our samples of what `step` returns for a sine input.
fn ours<const N: usize>(
    samples: usize,
    offset: f64,
    size: f64,
    hz: f64,
    mut step: impl FnMut(f64) -> [f64; N],
) -> [Vec<f64>; N] {
    let mut out: [Vec<f64>; N] = std::array::from_fn(|_| Vec::with_capacity(samples));
    for i in 1..=samples {
        let now = step(offset + size * (TAU * hz * i as f64 / RATE).sin());
        for (column, value) in out.iter_mut().zip(now) {
            column.push(value);
        }
    }
    out
}

#[test]
#[ignore = "needs ngspice"]
fn diode_clipper() {
    let (size, hz, n) = (0.3, 440.0, 2000);
    let vt = 0.025_865;
    let netlist = format!(
        "{}Eop out 0 in minus 1e6\nR1 minus join 4700\nC1 join 0 0.047u\nRf out minus 301k\n\
         Cf out minus 51p\nD1 out minus d\nD2 minus out d\n.model d D(IS=2.52e-9 N={})\n",
        sine("in", 0.0, size, hz),
        1.752 * 0.025_85 / vt
    );
    let theirs = spice("clipper", &netlist, &["out"], n);
    let mut clipper = Clipper::new(RATE);
    clipper.set_drive(0.5);
    let [out] = ours(n, 0.0, size, hz, |v| [clipper.advance(v)]);
    // Nearly all step size: at four times the rate the difference falls to under 0.1%.
    check("clipper output", &out, &theirs[0], 0.015);
}

/// The 5E3's first tube, controls and second stage, with the controls halfway.
fn front(size: f64) {
    let (hz, n) = (440.0, 4000);
    let netlist = format!(
        "{}Vrail rail 0 250\nRin jack grid 34k\n{}R1 rail plate 100k\nRk cathode 0 1640\n\
         Ck cathode 0 12.5u\nCc plate top 0.1u\nRup top wiper 750k\nRdown wiper 0 250k\n\
         Cb top wiper 500p\nRt wiper tone 501k\nCt tone 0 4.7n\n{}R2 rail plate2 100k\n\
         Rk2 cathode2 0 1500\nCk2 cathode2 0 25u\n",
        sine("jack", 0.0, size, hz),
        triode("1", T12AY7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "wiper", "plate2", "cathode2"),
    );
    let theirs = spice(&format!("front-{size}"), &netlist, &["plate", "plate2"], n);
    let mut front = Front::new(RATE);
    front.set(0.5, 0.5);
    let [plate, plate2] = ours(n, 0.0, size, hz, |v| {
        front.advance(v);
        [front.circuit.voltage(4), front.circuit.voltage(8)]
    });
    check("first plate", &plate, &theirs[0], 0.005);
    check("second plate", &plate2, &theirs[1], 0.005);
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_preamp_playing_softly() {
    front(0.1);
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_preamp_driven_hard() {
    front(2.0);
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_phase_inverter() {
    let (hz, n, size) = (440.0, 4000, 30.0);
    let from = {
        let front = Front::new(RATE);
        front.circuit.voltage(8)
    };
    let netlist = format!(
        "{}Vrail rail 0 250\nCin from grid 0.022u\nRg grid join 1meg\n{}Rp rail plate 56k\n\
         Rk cathode join 1500\nRt join 0 56k\n",
        sine("from", from, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
    );
    let theirs = spice("inverter", &netlist, &["plate", "join"], n);
    let mut inverter = Inverter::new(RATE, from);
    let [plate, join] = ours(n, from, size, hz, |v| {
        let (plate, join) = inverter.advance(v);
        [plate, join]
    });
    check("inverter plate", &plate, &theirs[0], 0.005);
    check("inverter cathode side", &join, &theirs[1], 0.005);
}

/// The Plexi's second stage, cathode follower and tone stack, with its controls as `Head::new`
/// leaves them.
#[test]
#[ignore = "needs ngspice"]
fn plexi_follower_and_tone_stack() {
    let (hz, n, size) = (440.0, 4000, 3.0);
    let mut head = Head::new(PLEXI, RATE);
    // The source resistance for volume 0.4: (mix + wiper) beside mix.
    let (above, below) = (30_000.0 + 1e6 * 0.84, 1e6 * 0.16);
    let wiper = above * below / (above + below);
    let source = (470_000.0 + wiper) * 470_000.0 / (940_000.0 + wiper);
    let netlist = format!(
        "{}Vrail rail 0 275\nRs from grid {source}\n{}R1 rail plate 100k\nRk cathode 0 820\n\
         Ck cathode 0 0.68u\n{}Rf follower 0 100k\nCt follower ttop 470p\nRsl follower slope 33k\n\
         Rt1 ttop out 125.1k\nRt2 out tfoot 125.1k\nC1 slope tfoot 0.022u\nRb tfoot mtop 250.1k\n\
         C2 slope mwiper 0.022u\nRm1 mtop mwiper 12.6k\nRm2 mwiper 0 12.6k\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "plate", "rail", "follower"),
    );
    let theirs = spice("tone", &netlist, &["follower", "out"], n);
    let [follower, out] = ours(n, 0.0, size, hz, |v| {
        head.tone.circuit.advance(v);
        [head.tone.circuit.voltage(5), head.tone.circuit.voltage(9)]
    });
    check("follower", &follower, &theirs[0], 0.005);
    check("tone stack output", &out, &theirs[1], 0.005);
}

/// The Plexi's long-tailed pair with the feedback loop open.
#[test]
#[ignore = "needs ngspice"]
fn plexi_long_tailed_pair() {
    let (hz, n, size) = (440.0, 4000, 10.0);
    let mut head = Head::new(PLEXI, RATE);
    head.set_feedback(false);
    // Presence at 0.3: the 22 kΩ variable resistor is at 0.7 of its travel.
    let netlist = format!(
        "{}Vrail rail 0 320\nVspeaker speaker 0 0\nCin from ga 0.02u\nRga ga join 1meg\n\
         Rgb gb join 1meg\nCgb gb tail 0.1u\n{}{}Ra rail pa 82k\nRb rail pb 100k\nCx pa pb 47p\n\
         Rk cathodes join 470\nRt join tail 10k\nRfb speaker tail 100k\nRfix tail 0 4700\n\
         Cp tail knob 0.1u\nRp knob 0 15450\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "ga", "pa", "cathodes"),
        triode("2", T12AX7, "gb", "pb", "cathodes"),
    );
    let theirs = spice("pair", &netlist, &["pa", "pb"], n);
    let [a, b] = ours(n, 0.0, size, hz, |v| {
        head.inverter.circuit.advance(v);
        let (a, b) = head.inverter.plates();
        [a, b]
    });
    check("first plate", &a, &theirs[0], 0.005);
    check("second plate", &b, &theirs[1], 0.005);
}

/// The 5E3's output stage: two 6V6, their coupling capacitors, the shared cathode resistor, the
/// transformer as an ideal load and the sagging supply.
fn output_stage(size: f64) {
    let (hz, n) = (440.0, 8000);
    let (a, b) = (200.0, 50.0);
    let t = P6V6;
    let tube = |name: &str, grid: &str, sign: char| {
        let vg = format!("V({grid},k)");
        let vs = "V(screen,k)".to_owned();
        // The plate falls by `u` on one side and rises on the other.
        let vp = format!("(V(supply,k) {sign} V(u))");
        let inner = format!("{} * (1 / {} + {vg} / {vs})", t.kp, t.mu);
        let emission = format!(
            "(2 * pow({vs} / {} * {}, {}) / {})",
            t.kp,
            softplus(&inner),
            t.ex,
            t.kg1
        );
        let plate = format!(
            "B{name} i{name} 0 V = {vp} > 0 ? {emission} * atan({vp} / {}) : 0\n",
            t.kvb
        );
        let drive = format!("({vs} / {} + {vg})", t.mu);
        let screen = format!(
            "B{name}s s{name} 0 V = {drive} > 0 ? pow({drive}, {}) / {} : 0\n",
            t.ex, t.kg2
        );
        format!("{plate}{screen}{}", grid_current(name, grid, "k"))
    };
    let netlist = format!(
        "Va a 0 SIN({a} {size} {hz})\nVb b 0 SIN({b} {} {hz})\nC1 a g1 0.1u\nR1 g1 0 220k\n\
         C2 b g2 0.1u\nR2 g2 0 220k\n{}{}\
         Bu u 0 V = 2000 * (V(i1) - V(i2))\n\
         Bcharge 0 supply I = V(supply) < 440 ? (440 - V(supply)) / 850 : 0\n\
         Bdrawn supply 0 I = V(i1) + V(i2)\nRdrop supply screen 8200\n\
         Bscreen screen 0 I = V(s1) + V(s2) + 0.004\nCs supply 0 16u\nCsc screen 0 16u\n\
         Bk 0 k I = V(i1) + V(i2) + V(s1) + V(s2)\nRk k 0 250\nCk k 0 25u\n",
        -size,
        tube("1", "g1", '-'),
        tube("2", "g2", '+'),
    );
    let theirs = spice(
        &format!("output-{size}"),
        &netlist,
        &["u", "supply", "screen", "k"],
        n,
    );
    let mut stage = PushPull::new(DELUXE, RATE, a, b);
    let mut i = 0;
    let mut out = [vec![], vec![], vec![], vec![]];
    for _ in 0..n {
        i += 1;
        let s = size * (TAU * hz * f64::from(i) / RATE).sin();
        stage.advance(a + s, b - s);
        let now = [
            stage.swing(),
            stage.supply_volts(),
            stage.screen_volts(),
            stage.cathode_volts(),
        ];
        for (column, value) in out.iter_mut().zip(now) {
            column.push(value);
        }
    }
    check("transformer swing", &out[0], &theirs[0], 0.01);
    for (what, column) in [("supply", 1), ("screens", 2), ("cathodes", 3)] {
        let worst = out[column]
            .iter()
            .zip(&theirs[column])
            .fold(0.0_f64, |w, (a, b)| w.max((a / b - 1.0).abs()));
        println!("{what}: worst {:.3}% of its voltage", 100.0 * worst);
        assert!(worst < 0.02, "{what}");
    }
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_output_stage_playing_softly() {
    output_stage(5.0);
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_output_stage_driven_hard() {
    output_stage(60.0);
}
