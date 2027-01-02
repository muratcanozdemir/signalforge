//! The nonlinear circuits against ngspice, a circuit simulator written by other people.
//!
//! The netlists here are typed out from the component values, not generated from the Rust, so that
//! a wrong connection shows up as well as a wrong solver. They need `ngspice` on the path:
//! `cargo test --release --test spice -- --ignored --nocapture`

use std::f64::consts::TAU;
use std::fmt::Write;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use dsp::blackface;
use dsp::chime::Chime;
use dsp::deluxe::{Front, Inverter};
use dsp::gk::{Gk, Knobs, START};
use dsp::head::{BASSMAN, Design, Head, JTM45, PLEXI};
use dsp::jc;
use dsp::jcm;
use dsp::overdrive::Clipper;
use dsp::portaflex;
use dsp::power::{
    BASSMAN_POWER, DELUXE, DELUXE_REVERB_POWER, JCM800_POWER, JTM45_POWER, PLEXI_POWER,
    PORTAFLEX_POWER, PushPull, SVT_POWER, Stage, VOX_POWER,
};
use dsp::stomp::FuzzCircuit;
use dsp::svt;
use dsp::tubes::{
    P6L6, P6V6, Pentode, T6SL7, T12AT7, T12AT7_PAIR, T12AU7, T12AX7, T12AY7, T12BH7, THREE_6550,
    TWO_6550, TWO_EL34, TWO_EL84, Triode,
};

const RATE: f64 = 192_000.0;

/// A sine source from ground to `node`.
fn sine(node: &str, offset: f64, size: f64, hz: f64) -> String {
    format!("Vin {node} 0 SIN({offset} {size} {hz})\n")
}

/// ln(1 + eˣ), safe for large x.
fn softplus(x: &str) -> String {
    format!("(({x}) > 30 ? ({x}) : ln(1 + exp(min(({x}), 30))))")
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
    // Numbered, because tests run side by side and several may use the same name.
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let run = RUNS.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "signalforge-spice-{}-{run}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    let (step, stop) = (1.0 / RATE, samples as f64 / RATE);
    let wanted = nodes.iter().fold(String::new(), |mut all, n| {
        let _ = write!(all, " v({n})");
        all
    });
    // The speaker's coil with plates hitting zero is more than ngspice can step through at the
    // tightest setting, and so is the 6SL7's very sharp formula (Kp 1725) in a long preamp.
    let tolerance = if netlist.contains("Lcoil") || netlist.contains("/ 1735.2") {
        "reltol=1e-4 itl4=200"
    } else if netlist.contains("Rret") {
        // Two triodes around 3.3 MΩ: at 1e-6 the step size shrinks to nothing.
        "reltol=1e-5"
    } else {
        "reltol=1e-6"
    };
    let deck = format!(
        "{name}\n{netlist}.options {tolerance} method=trap\n.control\n\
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
    assert!(
        !String::from_utf8_lossy(&run.stderr).contains("aborted")
            && !String::from_utf8_lossy(&run.stdout).contains("aborted"),
        "{name}: the simulation gave up"
    );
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

/// What differs between the three heads, typed out again from the schematics' values.
struct Values {
    name: &'static str,
    design: Design,
    first: Triode,
    first_volts: f64,
    first_cathode: (&'static str, &'static str),
    coupling: &'static str,
    bright: &'static str,
    mix: f64,
    mix_bypass: Option<&'static str>,
    second_volts: f64,
    second_bypass: Option<&'static str>,
    treble: &'static str,
    slope: &'static str,
    shelf: &'static str,
    inverter_volts: f64,
    feedback: &'static str,
    /// What is under the tail, with the presence control at 0.3.
    presence: &'static str,
}

const PRESENCE_POT: &str = "Rp1 tail knob 3550\nRp2 knob 0 1550\nCp knob 0 0.1u\n";

const BASSMAN_VALUES: Values = Values {
    name: "bassman",
    design: BASSMAN,
    first: T12AY7,
    first_volts: 325.0,
    first_cathode: ("1640", "125u"),
    coupling: "0.02u",
    bright: "100p",
    mix: 270_000.0,
    mix_bypass: None,
    second_volts: 325.0,
    second_bypass: None,
    treble: "250p",
    slope: "56k",
    shelf: "0.02u",
    inverter_volts: 385.0,
    feedback: "27k",
    presence: PRESENCE_POT,
};

const JTM45_VALUES: Values = Values {
    name: "jtm45",
    design: JTM45,
    first: T12AX7,
    first_volts: 320.0,
    bright: "500p",
    second_volts: 320.0,
    treble: "270p",
    inverter_volts: 365.0,
    ..BASSMAN_VALUES
};

const PLEXI_VALUES: Values = Values {
    name: "plexi",
    design: PLEXI,
    first: T12AX7,
    first_volts: 260.0,
    first_cathode: ("2700", "0.68u"),
    coupling: "0.0022u",
    bright: "5000p",
    mix: 470_000.0,
    mix_bypass: Some("470p"),
    second_volts: 275.0,
    second_bypass: Some("0.68u"),
    treble: "470p",
    slope: "33k",
    shelf: "0.022u",
    inverter_volts: 320.0,
    feedback: "100k",
    presence: "Rfix tail 0 4700\nCp tail knob 0.1u\nRp knob 0 15450\n",
};

/// A head's preamp and phase inverter, one circuit at a time, with the controls as `Head::new`
/// leaves them: volume 0.4, tone controls halfway, presence 0.3 and the feedback loop open.
fn head(of: &Values) {
    let n = 4000;
    let hz = 440.0;
    let mut amp = Head::new(of.design, RATE);
    amp.set_feedback(false);
    let name = of.name;

    // The first tube, volume control and mixing resistors.
    let size = 1.0;
    let bypass = of
        .mix_bypass
        .map_or(String::new(), |c| format!("Cm wiper mix {c}\n"));
    let netlist = format!(
        "{}Vrail rail 0 {}\nRin jack grid 34k\n{}R1 rail plate 100k\nRk cathode 0 {}\n\
         Ck cathode 0 {}\nCc plate top {}\nRup top wiper 840100\nRdown wiper 0 160100\n\
         Cb top wiper {}\nRm1 wiper mix {}\nRm2 mix 0 {}\n{bypass}",
        sine("jack", 0.0, size, hz),
        of.first_volts,
        triode("1", of.first, "grid", "plate", "cathode"),
        of.first_cathode.0,
        of.first_cathode.1,
        of.coupling,
        of.bright,
        of.mix,
        of.mix,
    );
    let theirs = spice(&format!("{name}-input"), &netlist, &["plate", "mix"], n);
    let [plate, mix] = ours(n, 0.0, size, hz, |v| {
        amp.input.circuit.advance(v);
        [amp.input.circuit.voltage(4), amp.input.circuit.voltage(7)]
    });
    check(&format!("{name} first plate"), &plate, &theirs[0], 0.005);
    check(&format!("{name} mixer"), &mix, &theirs[1], 0.005);

    // The second stage, cathode follower and tone stack. In front of them is the resistance that
    // the first circuit appears to have: (mix + wiper) beside mix.
    let size = 3.0;
    let (above, below) = (30_000.0 + 1e6 * 0.84, 1e6 * 0.16);
    let wiper = above * below / (above + below);
    let source = (of.mix + wiper) * of.mix / (2.0 * of.mix + wiper);
    let bypass = of
        .second_bypass
        .map_or(String::new(), |c| format!("Ck cathode 0 {c}\n"));
    let netlist = format!(
        "{}Vrail rail 0 {}\nRs from grid {source}\n{}R1 rail plate 100k\nRk cathode 0 820\n\
         {bypass}{}Rf follower 0 100k\nCt follower ttop {}\nRsl follower slope {}\n\
         Rt1 ttop out 125.1k\nRt2 out tfoot 125.1k\nC1 slope tfoot {}\nRb tfoot mtop 250.1k\n\
         C2 slope mwiper {}\nRm1 mtop mwiper 12.6k\nRm2 mwiper 0 12.6k\n",
        sine("from", 0.0, size, hz),
        of.second_volts,
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "plate", "rail", "follower"),
        of.treble,
        of.slope,
        of.shelf,
        of.shelf,
    );
    let theirs = spice(&format!("{name}-tone"), &netlist, &["follower", "out"], n);
    let [follower, out] = ours(n, 0.0, size, hz, |v| {
        amp.tone.circuit.advance(v);
        [amp.tone.circuit.voltage(5), amp.tone.circuit.voltage(9)]
    });
    check(&format!("{name} follower"), &follower, &theirs[0], 0.005);
    check(&format!("{name} tone stack"), &out, &theirs[1], 0.005);

    // The long-tailed pair, its speaker held still.
    let size = 10.0;
    let netlist = format!(
        "{}Vrail rail 0 {}\nVspeaker speaker 0 0\nCin from ga 0.02u\nRga ga join 1meg\n\
         Rgb gb join 1meg\nCgb gb tail 0.1u\n{}{}Ra rail pa 82k\nRb rail pb 100k\nCx pa pb 47p\n\
         Rk cathodes join 470\nRt join tail 10k\nRfb speaker tail {}\n{}",
        sine("from", 0.0, size, hz),
        of.inverter_volts,
        triode("1", T12AX7, "ga", "pa", "cathodes"),
        triode("2", T12AX7, "gb", "pb", "cathodes"),
        of.feedback,
        of.presence,
    );
    let theirs = spice(&format!("{name}-pair"), &netlist, &["pa", "pb"], n);
    // `Head::new` turns the presence control after settling. Where that moves the tail's resting
    // voltage, a capacitor takes some tenths of a second to follow, and ngspice starts at rest.
    for _ in 0..(3.0 * RATE) as usize {
        amp.inverter.circuit.advance(0.0);
    }
    let [a, b] = ours(n, 0.0, size, hz, |v| {
        amp.inverter.circuit.advance(v);
        let (a, b) = amp.inverter.plates();
        [a, b]
    });
    check(&format!("{name} pair, first plate"), &a, &theirs[0], 0.005);
    check(&format!("{name} pair, second plate"), &b, &theirs[1], 0.005);
}

#[test]
#[ignore = "needs ngspice"]
fn bassman_preamp_and_inverter() {
    head(&BASSMAN_VALUES);
}

#[test]
#[ignore = "needs ngspice"]
fn jtm45_preamp_and_inverter() {
    head(&JTM45_VALUES);
}

#[test]
#[ignore = "needs ngspice"]
fn plexi_preamp_and_inverter() {
    head(&PLEXI_VALUES);
}

/// The AC30's three circuits, with the controls as `Chime::new` leaves them: volume, treble and
/// bass halfway, "cut" at 0.
#[test]
#[ignore = "needs ngspice"]
fn chime_preamp_and_inverter() {
    let (n, hz) = (4000, 440.0);
    let mut amp = Chime::new(RATE);

    let size = 1.0;
    let netlist = format!(
        "{}Vrail rail 0 290\nRin jack grid 34k\n{}R1 rail plate 220k\nRk cathode 0 3000\n\
         Ck cathode 0 12.5u\nCc plate top 500p\nRup top wiper 375.1k\nRdown wiper 0 125.1k\n\
         Cb top wiper 100p\n",
        sine("jack", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
    );
    let theirs = spice("chime-input", &netlist, &["plate", "wiper"], n);
    let [plate, wiper] = ours(n, 0.0, size, hz, |v| {
        amp.input.circuit.advance(v);
        [amp.input.circuit.voltage(4), amp.input.circuit.voltage(6)]
    });
    check("chime first plate", &plate, &theirs[0], 0.005);
    check("chime volume wiper", &wiper, &theirs[1], 0.005);

    let size = 2.0;
    let (up, down) = (375_100.0, 125_100.0);
    let source = up * down / (up + down) + 1_000.0;
    let netlist = format!(
        "{}Vrail rail 0 290\nRs from grid {source}\n{}R1 rail plate 100k\nRk cathode 0 1500\n\
         Ck cathode 0 25u\n{}Rf follower 0 56k\nCt follower ttop 50p\nRt1 ttop out 750.1k\n\
         Rt2 out foot 250.1k\nRsl follower middle 100k\nC1 foot middle 0.022u\n\
         C2 middle bwiper 0.022u\nRb1 foot bwiper 250.1k\nRb2 bwiper 0 750.1k\nRb3 bwiper 0 10k\n\
         Rm1 out mix 220k\nRm2 mix 0 220k\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "plate", "rail", "follower"),
    );
    let theirs = spice("chime-boost", &netlist, &["follower", "mix"], n);
    let [follower, mix] = ours(n, 0.0, size, hz, |v| {
        amp.boost.circuit.advance(v);
        [amp.boost.circuit.voltage(5), amp.boost.circuit.voltage(12)]
    });
    check("chime follower", &follower, &theirs[0], 0.005);
    check("chime tone controls", &mix, &theirs[1], 0.005);

    let size = 5.0;
    let netlist = format!(
        "{}Vrail rail 0 290\nCin from ga 0.047u\nRga ga join 1meg\nRgb gb join 1meg\n\
         Cgb gb 0 0.047u\n{}{}Ra rail pa 100k\nRb rail pb 100k\nRk cathodes join 1200\n\
         Rt join 0 47k\nRcut pa between 250.5k\nCcut between pb 0.0047u\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "ga", "pa", "cathodes"),
        triode("2", T12AX7, "gb", "pb", "cathodes"),
    );
    let theirs = spice("chime-pair", &netlist, &["pa", "pb"], n);
    let [a, b] = ours(n, 0.0, size, hz, |v| {
        amp.inverter.circuit.advance(v);
        let (a, b) = amp.inverter.plates();
        [a, b]
    });
    check("chime pair, first plate", &a, &theirs[0], 0.005);
    check("chime pair, second plate", &b, &theirs[1], 0.005);
}

/// An output stage's values, typed out again.
struct Output {
    name: &'static str,
    stage: Stage,
    tube: Pentode,
    coupling: &'static str,
    leak: &'static str,
    /// Where the grid leak resistors return to.
    bias: f64,
    /// The shared cathode resistor and capacitor, if the cathodes are not grounded.
    cathode: Option<(&'static str, &'static str)>,
    load: f64,
    unloaded: f64,
    rectifier: f64,
    reservoir: &'static str,
    dropper: f64,
    preamp: f64,
    /// Where the dropper hangs, as a share of the supply.
    tap: f64,
    /// Where the transformer gives up the bass, and where the speaker resonates.
    transformer_hz: f64,
    speaker_hz: f64,
    /// The full plate swing.
    full: f64,
}

/// The transformer with an 8 ohm speaker across it, between node `u` and ground.
fn load(of: &Output) -> String {
    let scale = of.load / 8.0;
    let w = TAU * of.speaker_hz;
    let henries = of.load / (TAU * of.transformer_hz);
    let knee = of.full / (TAU * 50.0);
    format!(
        "Bflux 0 flux I = V(u) - 20 * V(flux)\nCflux flux 0 1\n\
         Lp u 0 {henries}\nBsat u 0 I = V(flux) / {henries} * pow(min(abs(V(flux)) / {knee}, 1.6), 8)\n\
         Rwire u m1 {}\nLcoil m1 m2 {}\nRiron m1 m2 {}\n\
         Rcone m2 0 {}\nLcone m2 0 {}\nCcone m2 0 {}\n",
        6.4 * scale,
        1e-3 * scale,
        40.0 * scale,
        45.0 * scale,
        45.0 * scale / (w * 4.0),
        4.0 / (w * 45.0 * scale),
    )
}

const DELUXE_OUTPUT: Output = Output {
    name: "deluxe",
    stage: DELUXE,
    tube: P6V6,
    coupling: "0.1u",
    leak: "220k",
    bias: 0.0,
    cathode: Some(("250", "25u")),
    load: 2_000.0,
    unloaded: 440.0,
    rectifier: 850.0,
    reservoir: "16u",
    dropper: 8_200.0,
    preamp: 0.004,
    tap: 1.0,
    transformer_hz: 45.0,
    speaker_hz: 115.0,
    full: 300.0,
};

const BASSMAN_OUTPUT: Output = Output {
    name: "bassman",
    stage: BASSMAN_POWER,
    tube: P6L6,
    coupling: "0.1u",
    leak: "220k",
    bias: -48.0,
    cathode: None,
    load: 1_050.0,
    unloaded: 460.0,
    rectifier: 180.0,
    reservoir: "40u",
    dropper: 500.0,
    preamp: 0.01,
    tap: 1.0,
    transformer_hz: 30.0,
    speaker_hz: 95.0,
    full: 400.0,
};

const JTM45_OUTPUT: Output = Output {
    name: "jtm45",
    stage: JTM45_POWER,
    load: 1_650.0,
    reservoir: "32u",
    speaker_hz: 125.0,
    ..BASSMAN_OUTPUT
};

const PLEXI_OUTPUT: Output = Output {
    name: "plexi",
    stage: PLEXI_POWER,
    tube: TWO_EL34,
    coupling: "0.022u",
    leak: "220k",
    bias: -40.0,
    cathode: None,
    load: 425.0,
    unloaded: 500.0,
    rectifier: 60.0,
    reservoir: "50u",
    dropper: 200.0,
    preamp: 0.012,
    tap: 1.0,
    transformer_hz: 20.0,
    speaker_hz: 125.0,
    full: 450.0,
};

const CHIME_OUTPUT: Output = Output {
    name: "chime",
    stage: VOX_POWER,
    tube: TWO_EL84,
    coupling: "0.1u",
    leak: "220k",
    bias: 0.0,
    cathode: Some(("50", "250u")),
    load: 1_000.0,
    unloaded: 370.0,
    rectifier: 150.0,
    reservoir: "16u",
    dropper: 200.0,
    preamp: 0.006,
    tap: 1.0,
    transformer_hz: 40.0,
    speaker_hz: 105.0,
    full: 270.0,
};

/// Two output tubes (or pairs), their coupling capacitors, the cathodes, the transformer with its
/// speaker and the sagging supply.
fn output_stage(of: &Output, size: f64) {
    let (hz, n) = (440.0, 8000);
    let (a, b) = (200.0, 50.0);
    let t = of.tube;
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
    let cathode = of
        .cathode
        .map_or("Vk k 0 0\n".to_owned(), |(ohms, farads)| {
            format!("Bk 0 k I = V(i1) + V(i2) + V(s1) + V(s2)\nRk k 0 {ohms}\nCk k 0 {farads}\n")
        });
    let netlist = format!(
        "Va a 0 SIN({a} {size} {hz})\nVb b 0 SIN({b} {} {hz})\nVbias bias 0 {}\nC1 a g1 {}\n\
         R1 g1 bias {}\nC2 b g2 {}\nR2 g2 bias {}\n{}{}\
         Bu 0 u I = V(i1) - V(i2)\n{}\
         Bcharge 0 supply I = V(supply) < {} ? ({} - V(supply)) / {} : 0\n\
         Bdrawn supply 0 I = V(i1) + V(i2) + (V(tap) - V(screen)) / {}\nEtap tap 0 supply 0 {}\nRdrop tap screen {}\n\
         Bscreen screen 0 I = V(s1) + V(s2) + {}\nCs supply 0 {}\nCsc screen 0 {}\n{cathode}",
        -size,
        of.bias,
        of.coupling,
        of.leak,
        of.coupling,
        of.leak,
        tube("1", "g1", '-'),
        tube("2", "g2", '+'),
        load(of),
        of.unloaded,
        of.unloaded,
        of.rectifier,
        of.dropper,
        of.tap,
        of.dropper,
        of.preamp,
        of.reservoir,
        of.reservoir,
    );
    let theirs = spice(
        &format!("output-{size}"),
        &netlist,
        &["u", "supply", "screen", "k"],
        n,
    );
    let mut stage = PushPull::new(of.stage, RATE, a, b);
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
    // Hard driven, the two part briefly at the sharp knee of the plates' curves.
    let within = if size > 20.0 { 0.02 } else { 0.01 };
    check(
        &format!("{} transformer swing", of.name),
        &out[0],
        &theirs[0],
        within,
    );
    for (what, column) in [("supply", 1), ("screens", 2), ("cathodes", 3)] {
        let worst = out[column]
            .iter()
            .zip(&theirs[column])
            // Against the supply, since grounded cathodes rest at nothing.
            .fold(0.0_f64, |w, (a, b)| {
                let scale = if column == 3 && of.cathode.is_none() {
                    of.unloaded
                } else {
                    *b
                };
                w.max(((a - b) / scale).abs())
            });
        println!(
            "{} {what}: worst {:.3}% of its voltage",
            of.name,
            100.0 * worst
        );
        assert!(worst < 0.02, "{} {what}", of.name);
    }
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_output_stage_playing_softly() {
    output_stage(&DELUXE_OUTPUT, 5.0);
}

#[test]
#[ignore = "needs ngspice"]
fn deluxe_output_stage_driven_hard() {
    output_stage(&DELUXE_OUTPUT, 60.0);
}

#[test]
#[ignore = "needs ngspice"]
fn bassman_output_stage_playing_softly() {
    output_stage(&BASSMAN_OUTPUT, 10.0);
}

#[test]
#[ignore = "needs ngspice"]
fn bassman_output_stage_driven_hard() {
    output_stage(&BASSMAN_OUTPUT, 100.0);
}

#[test]
#[ignore = "needs ngspice"]
fn jtm45_output_stage_playing_softly() {
    output_stage(&JTM45_OUTPUT, 10.0);
}

#[test]
#[ignore = "needs ngspice"]
fn jtm45_output_stage_driven_hard() {
    output_stage(&JTM45_OUTPUT, 100.0);
}

#[test]
#[ignore = "needs ngspice"]
fn plexi_output_stage_playing_softly() {
    output_stage(&PLEXI_OUTPUT, 8.0);
}

#[test]
#[ignore = "needs ngspice"]
fn plexi_output_stage_driven_hard() {
    output_stage(&PLEXI_OUTPUT, 80.0);
}

#[test]
#[ignore = "needs ngspice"]
fn chime_output_stage_playing_softly() {
    output_stage(&CHIME_OUTPUT, 3.0);
}

#[test]
#[ignore = "needs ngspice"]
fn chime_output_stage_driven_hard() {
    output_stage(&CHIME_OUTPUT, 30.0);
}

/// The B-15's circuits, with the controls as `Portaflex::new` leaves them: volume 0.4, tone
/// controls halfway and the feedback loop's source held still.
#[test]
#[ignore = "needs ngspice"]
fn portaflex_preamp_and_inverter() {
    let n = 4000;
    let hz = 440.0;
    let size = 0.5;
    // Halfway on an audio-taper pot leaves a quarter of it below the wiper.
    let netlist = format!(
        "{}Vrail rail 0 365\nRin jack grid 120k\nRg grid 0 5.6meg\n{}R1 rail plate 470k\n\
         Rk cathode 0 2200\nCc plate stack 0.022u\nRs stack btop 220k\nC2 btop bwiper 0.001u\n\
         C3 bwiper bfoot 0.01u\nRbu btop bwiper 750.1k\nRbd bwiper bfoot 250.1k\n\
         R8 bfoot 0 22k\nR9 bwiper 0 270k\nR10 bwiper twiper 120k\nC4 stack ttop 470p\n\
         Rtu ttop twiper 750.1k\nRtd twiper tfoot 250.1k\nC5 tfoot 0 0.0047u\n{}\
         R11 rail plate2 470k\nR12 cathode2 0 5600\n",
        sine("jack", 0.0, size, hz),
        triode("1", T6SL7, "grid", "plate", "cathode"),
        triode("2", T6SL7, "twiper", "plate2", "cathode2"),
    );
    let theirs = spice("b15-front", &netlist, &["twiper", "plate2"], n);
    let mut front = portaflex::Front::new(RATE);
    front.set(0.5, 0.5);
    // The tone controls were turned after settling: give the capacitors time to follow.
    for _ in 0..(3.0 * RATE) as usize {
        front.advance(0.0);
    }
    let [wiper, plate] = ours(n, 0.0, size, hz, |v| {
        front.advance(v);
        [
            front.circuit.voltage(10),
            front.circuit.voltage(portaflex::PLATE2),
        ]
    });
    check("b15 tone controls", &wiper, &theirs[0], 0.005);
    check("b15 second plate", &plate, &theirs[1], 0.005);

    let size = 0.6;
    let netlist = format!(
        "{}Vrail rail 0 363\nVspeaker speaker 0 0\n{}{}Ra rail pa 47k\nRb rail pb 47k\n\
         Rbus from ga 150k\nR29 pa between 470k\nR30 between pb 510k\nC15 between gb 0.022u\nR27 gb 0 470k\n\
         R24 ka kb 220\nR28 kb 0 1000\nC16 kb 0 25u\nRfb speaker ka 10k\n\
         C17 pa oa 0.022u\nR32 oa 0 270k\nC18 pb ob 0.022u\nR34 ob 0 270k\n",
        sine("from", 0.0, size, hz),
        triode("1", T6SL7, "ga", "pa", "ka"),
        triode("2", T6SL7, "gb", "pb", "kb"),
    );
    let theirs = spice("b15-paraphase", &netlist, &["pa", "pb"], n);
    let mut inverter = portaflex::Inverter::new(RATE);
    let [a, b] = ours(n, 0.0, size, hz, |v| {
        inverter.circuit.advance(v);
        let (a, b) = inverter.plates();
        [a, b]
    });
    check("b15 inverter, first plate", &a, &theirs[0], 0.005);
    check("b15 inverter, second plate", &b, &theirs[1], 0.005);
}

const PORTAFLEX_OUTPUT: Output = Output {
    name: "b15",
    stage: PORTAFLEX_POWER,
    tube: P6L6,
    coupling: "0.022u",
    leak: "270k",
    bias: 0.0,
    cathode: Some(("250", "50u")),
    load: 2_250.0,
    unloaded: 465.0,
    rectifier: 150.0,
    reservoir: "40u",
    dropper: 1_750.0,
    preamp: 0.008,
    tap: 1.0,
    transformer_hz: 22.0,
    speaker_hz: 60.0,
    full: 370.0,
};

#[test]
#[ignore = "needs ngspice"]
fn portaflex_output_stage_playing_softly() {
    output_stage(&PORTAFLEX_OUTPUT, 5.0);
}

#[test]
#[ignore = "needs ngspice"]
fn portaflex_output_stage_driven_hard() {
    output_stage(&PORTAFLEX_OUTPUT, 60.0);
}

/// The SVT's circuits, with the controls as `Svt::new` leaves them: volume 0.4, tone controls
/// halfway and no feedback.
#[test]
#[ignore = "needs ngspice"]
fn svt_preamp_inverter_and_driver() {
    let (n, hz) = (4000, 440.0);
    let size = 0.5;
    let netlist = format!(
        "{}Vrail rail 0 300\nRin jack grid 47k\nRg grid 0 5.6meg\n{}R1 rail plate 220k\n\
         Rk cathode 0 3300\n{}Rf follower 0 47k\nCc follower out 0.1u\nRo out 0 100k\n",
        sine("jack", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AU7, "plate", "rail", "follower"),
    );
    let theirs = spice("svt-input", &netlist, &["follower", "out"], n);
    let mut first = svt::input(RATE);
    let [follower, out] = ours(n, 0.0, size, hz, |v| {
        first.advance(v);
        [first.voltage(svt::FOLLOWER), first.voltage(svt::OUT)]
    });
    check("svt follower", &follower, &theirs[0], 0.005);
    check("svt first stage out", &out, &theirs[1], 0.005);

    // Volume is linear; the tone pots, at a half turn of an audio taper, have a quarter below.
    let size = 3.0;
    let netlist = format!(
        "{}Vrail rail 0 300\nCv from top 0.1u\nRvu top wiper 600.1k\nRvd wiper 0 400.1k\n{}\
         R1 rail plate 47k\nRk cathode 0 1500\nCc plate stack 0.1u\nRs stack btop 220k\n\
         C2 btop bwiper 0.001u\nC3 bwiper bfoot 0.01u\nRbu btop bwiper 750.1k\n\
         Rbd bwiper bfoot 250.1k\nR8 bfoot 0 22k\nR10 bwiper twiper 120k\nC4 stack ttop 47p\n\
         Rtu ttop twiper 750.1k\nRtd twiper tfoot 250.1k\nC5 tfoot 0 470p\n\
         Co twiper toned 0.01u\nRo toned 0 1meg\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AU7, "wiper", "plate", "cathode"),
    );
    let theirs = spice("svt-tone", &netlist, &["plate", "toned"], n);
    let mut tone = svt::Tone::new(RATE);
    tone.set(0.4, 0.5, 0.5);
    for _ in 0..(3.0 * RATE) as usize {
        tone.circuit.advance(0.0);
    }
    let [plate, toned] = ours(n, 0.0, size, hz, |v| {
        tone.circuit.advance(v);
        [
            tone.circuit.voltage(svt::PLATE2),
            tone.circuit.voltage(svt::TONED),
        ]
    });
    check("svt second plate", &plate, &theirs[0], 0.005);
    check("svt tone controls", &toned, &theirs[1], 0.005);

    let size = 1.0;
    let netlist = format!(
        "{}Vrail rail 0 400\nVspeaker speaker 0 0\nRin from ga 1k\nRg ga 0 470k\n{}\
         R1 rail pa 220k\nC1 pa 0 120p\nRk ka foot 2200\nRf foot 0 220\nRfb speaker foot 47k\n\
         Cfb speaker foot 120p\nCc pa gb 0.1u\nRgb gb join 1meg\n{}R2 rail pb 15k\n\
         Rk2 kb join 1000\nRt join 0 15k\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "ga", "pa", "ka"),
        triode("2", T12AU7, "gb", "pb", "kb"),
    );
    let theirs = spice("svt-inverter", &netlist, &["pb", "join"], n);
    let mut inverter = svt::Inverter::new(RATE);
    let [b, join] = ours(n, 0.0, size, hz, |v| {
        inverter.circuit.advance(v);
        let (b, join) = inverter.halves();
        [b, join]
    });
    check("svt inverter plate", &b, &theirs[0], 0.005);
    check("svt inverter cathode side", &join, &theirs[1], 0.005);

    let (size, rest) = (8.0, 100.0);
    let netlist = format!(
        "{}Vrail rail 0 350\nC1 from grid 0.1u\nRg grid 0 470k\n{}R1 rail plate 47k\n\
         Rk cathode 0 1800\n",
        sine("from", rest, size, hz),
        triode("1", T12BH7, "grid", "plate", "cathode"),
    );
    let theirs = spice("svt-driver", &netlist, &["plate"], n);
    let mut driver = svt::driver(RATE, rest);
    let [plate] = ours(n, rest, size, hz, |v| {
        driver.advance(v);
        [driver.voltage(svt::DRIVER_PLATE)]
    });
    check("svt driver plate", &plate, &theirs[0], 0.005);
}

const SVT_OUTPUT: Output = Output {
    name: "svt",
    stage: SVT_POWER,
    tube: THREE_6550,
    coupling: "1",
    leak: "47k",
    bias: -38.0,
    cathode: None,
    load: 475.0,
    unloaded: 660.0,
    rectifier: 25.0,
    reservoir: "50u",
    dropper: 300.0,
    preamp: 0.02,
    tap: 0.5,
    transformer_hz: 20.0,
    speaker_hz: 70.0,
    full: 580.0,
};

#[test]
#[ignore = "needs ngspice"]
fn svt_output_stage_playing_softly() {
    output_stage(&SVT_OUTPUT, 3.0);
}

#[test]
#[ignore = "needs ngspice"]
fn svt_output_stage_driven_hard() {
    output_stage(&SVT_OUTPUT, 25.0);
}

/// The whole solid-state preamp, with every voicing switch in, the volume halfway and the boost
/// full, driven until the transistor clips. Op-amps are ideal and the switches plain resistors.
fn gk(size: f64) {
    let (hz, n) = (440.0, 4000);
    let op = |name: &str, plus: &str, minus: &str, out: &str| {
        format!("E{name} {out} 0 {plus} {minus} 1e7\n")
    };
    let mid = |x: &str, from: &str, out: &str, across: &str, tap: &str| {
        format!(
            "Ra{x} {from} near{x} 12k\nRb{x} {out} far{x} 12k\nCa{x} near{x} far{x} {across}\n\
             Rs{x} near{x} s{x} 47k\nRu{x} s{x} w{x} 25010\nRd{x} w{x} far{x} 25010\n\
             Ct{x} w{x} m{x} {tap}\nRi{x} {from} m{x} 470k\nRf{x} {out} m{x} 470k\n{}",
            op(x, "0", &format!("m{x}"), out),
        )
    };
    let netlist = format!(
        "{}Rj jack a 12k\nC2 a plus 0.1u\nR4 plus 0 1meg\nC6 plus 0 100p\n{}R5 o1 minus 33k\n\
         C7 o1 minus 560p\nC11 minus c 10u\nC25 c foot 0.22u\nRlo c foot 1\nR24 foot 0 3.3k\n\
         Rvu o1 wiper 37510\nRvd wiper 0 12510\nC26 o1 bright 0.01u\nR28 wiper behind 5.6k\n\
         R29 bright behind 470k\nRhi bright behind 1\nC21 wiper after 3.3u\n\
         R12 after nin 12k\nC14 nin nmid 4.7n\nC15 nmid nm 4.7n\nR13 nin nm 120k\n\
         R16 nmid nout 33k\nR19 nm nout 220k\nC20 nm nout 560p\n{}C23 nout notched 0.22u\n\
         R22 notched 0 220k\nRthrough after p2 1e9\nRcont notched p2 1\nR27 p2 0 33k\n{}\
         R32 o2 m2 22k\nC31 o2 m2 100p\nR30 m2 0 4.7k\nRhm o2 hin 1\n{}Clm himid lin 0.1u\n\
         {}C49 lomid ml 47p\n\
         Rbn lomid bn 5.6k\nRbf ends bf 5.6k\nCb bn bf 0.1u\nRbs bn bs 22k\n\
         Rbu bs bw 25010\nRbd bw bf 25010\nRbm bw em 47k\nRtn lomid tn 5.6k\n\
         Rtf ends tf 5.6k\nRtu tn tw 25010\nRtd tw tf 25010\nCt tw em 2.2n\n{}\
         C61 ends s1 0.22u\nR63 s1 s2 4.7k\nR73 s2 top 12k\nRpu top gate 10\n\
         Rpd gate r81 50010\nR81 r81 0 5.6k\nR42 gate 0 220k\n\
         Vup up 0 15\nVdown down 0 -15\nRd up drain 4.7k\nRss source down 12k\n\
         Cs source bypass 10u\nRbp bypass 0 100\nCo drain out 0.22u\nRl out 0 15k\n\
         Bj drain source I = V(gate,source) <= -1.13 ? 0 : (V(drain,source) < \
         V(gate,source) + 1.13 ? 4.6e-3 * V(drain,source) * (2 * (V(gate,source) + 1.13) - \
         V(drain,source)) : 4.6e-3 * (V(gate,source) + 1.13) * (V(gate,source) + 1.13))\n\
         Dg gate source d\n.model d D(IS=2.52e-9 N={})\n",
        sine("jack", 0.0, size, hz),
        op("1", "plus", "minus", "o1"),
        op("n", "0", "nm", "nout"),
        op("2", "p2", "m2", "o2"),
        mid("h", "hin", "himid", "2.2n", "2.2n"),
        mid("l", "lin", "lomid", "0.01u", "0.01u"),
        op("e", "0", "em", "ends"),
        1.752 * 0.025_85 / 0.025_865
    );
    let theirs = spice(
        &format!("gk-{size}"),
        &netlist,
        &["ends", "drain", "out"],
        n,
    );
    let mut amp = Gk::new(RATE);
    amp.set(Knobs {
        boost: 1.0,
        lo_cut: false,
        contour: true,
        hi_boost: true,
        ..START
    });
    // The switches were thrown after settling: give the capacitors time to follow.
    for _ in 0..(3.0 * RATE) as usize {
        amp.preamp(0.0);
    }
    let [ends, drain, out] = ours(n, 0.0, size, hz, |v| {
        let l = amp.preamp(v);
        [l.ends, l.drain, l.out]
    });
    // The first samples carry what is left of the 3.3 and 10 uF capacitors settling.
    check("gk tone controls", &ends, &theirs[0], 0.01);
    check("gk transistor", &drain, &theirs[1], 0.01);
    check("gk preamp out", &out, &theirs[2], 0.01);
}

#[test]
#[ignore = "needs ngspice"]
fn gk_preamp_playing_softly() {
    gk(0.002);
}

#[test]
#[ignore = "needs ngspice"]
fn gk_preamp_driven_hard() {
    gk(0.05);
}

/// The blackface's first tube, tone stack and volume, then the tubes either side of the reverb's
/// return, with the knobs halfway and nothing coming back from the springs.
#[test]
#[ignore = "needs ngspice"]
fn blackface_preamp() {
    let (n, hz) = (4000, 440.0);
    for size in [0.05, 1.0] {
        let netlist = format!(
            "{}Vrail rail 0 280\nRin jack grid 34k\n{}R1 rail plate 100k\nRk cathode 0 1500\n\
             Ck cathode 0 25u\nC1 plate ttop 250p\nR2 plate slope 100k\nRtu ttop top 125.1k\n\
             Rtd top tfoot 125.1k\nC2 slope tfoot 0.1u\nRb tfoot middle 62.6k\n\
             C3 slope middle 0.047u\nRm middle 0 6.8k\nRvu top wiper 750.1k\n\
             Rvd wiper 0 250.1k\nC4 top wiper 47p\n",
            sine("jack", 0.0, size, hz),
            triode("1", T12AX7, "grid", "plate", "cathode"),
        );
        let name = format!("blackface-front-{size}");
        let theirs = spice(&name, &netlist, &["plate", "wiper"], n);
        let mut front = blackface::Front::new(RATE);
        front.set(0.5, 0.5, 0.5);
        for _ in 0..(3.0 * RATE) as usize {
            front.circuit.advance(0.0);
        }
        let [plate, wiper] = ours(n, 0.0, size, hz, |v| {
            front.circuit.advance(v);
            [
                front.circuit.voltage(4),
                front.circuit.voltage(blackface::Front::WIPER),
            ]
        });
        check("blackface first plate", &plate, &theirs[0], 0.01);
        check("blackface volume wiper", &wiper, &theirs[1], 0.01);
    }
    for size in [0.3, 5.0] {
        let netlist = format!(
            "{}Vrail rail 0 280\nRs from grid 200.1k\n{}R1 rail plate 100k\n\
             Rk cathode 0 1640\nCk cathode 0 12.5u\nCc plate split 0.02u\n\
             C5 split send 500p\nRs1 send 0 1meg\nRd split grid2 3.3meg\nCd split grid2 10p\n\
             Rret 0 grid2 470k\nRgl grid2 0 220k\n{}R2 rail plate2 100k\n\
             Rk2 cathode2 0 1640\nCk2 cathode2 0 12.5u\nCo plate2 join 0.1u\n\
             Rtr join 0 1g\nRmix join out 220k\nRoth out 0 260k\n",
            sine("from", 0.0, size, hz),
            triode("1", T12AX7, "grid", "plate", "cathode"),
            triode("2", T12AX7, "grid2", "plate2", "cathode2"),
        );
        let name = format!("blackface-mixer-{size}");
        let theirs = spice(&name, &netlist, &["send", "out"], n);
        let mut mixer = blackface::Mixer::new(RATE);
        mixer.set_volume(0.5);
        let [send, out] = ours(n, 0.0, size, hz, |v| {
            mixer.advance(v, 0.0);
            [
                mixer.circuit.voltage(blackface::Mixer::SEND),
                mixer.circuit.voltage(blackface::Mixer::OUT),
            ]
        });
        check("blackface reverb send", &send, &theirs[0], 0.01);
        // Driven hard, ngspice's very first steps differ: it has no earlier step to go on. From
        // the third sample the two agree.
        check("blackface mixer out", &out[2..], &theirs[1][2..], 0.01);
    }
}

/// The two tubes around the springs, and the phase inverter with the loop open.
#[test]
#[ignore = "needs ngspice"]
fn blackface_reverb_tubes_and_inverter() {
    let (n, hz) = (4000, 440.0);
    let size = 5.0;
    let netlist = format!(
        "{}Vrail rail 0 515\n{}R1 rail plate 25k\nRk cathode 0 2200\nCk cathode 0 25u\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AT7_PAIR, "from", "plate", "cathode"),
    );
    let theirs = spice("blackface-driver", &netlist, &["plate"], n);
    let mut driver = blackface::Driver::new(RATE);
    let [plate] = ours(n, 0.0, size, hz, |v| {
        driver.circuit.advance(v);
        [driver.circuit.voltage(blackface::Driver::PLATE)]
    });
    check("blackface reverb driver", &plate, &theirs[0], 0.01);

    let size = 0.3;
    let netlist = format!(
        "{}Vrail rail 0 280\n{}R1 rail plate 100k\nRk cathode 0 1640\nCk cathode 0 12.5u\n\
         Cc plate top 0.003u\nRu top wiper 50.01k\nRd wiper 0 50.01k\nRl wiper 0 620k\n",
        sine("grid", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
    );
    let theirs = spice("blackface-recovery", &netlist, &["wiper"], n);
    let mut recovery = blackface::Recovery::new(RATE);
    recovery.set(0.5);
    let [wiper] = ours(n, 0.0, size, hz, |v| {
        recovery.circuit.advance(v);
        [recovery.circuit.voltage(blackface::Recovery::WIPER)]
    });
    check("blackface recovery", &wiper, &theirs[0], 0.01);

    for size in [1.0, 20.0] {
        let netlist = format!(
            "{}Vrail rail 0 325\nRs signal in 125k\nC1 in ga 0.001u\nRa ga join 1meg\n\
             Rb gb join 1meg\nC2 gb tail 0.1u\n{}{}R1 rail pa 82k\nR2 rail pb 100k\n\
             Rk cathodes join 470\nRt join tail 22k\nRf 0 tail 820\nRg tail 0 47\n",
            sine("signal", 0.0, size, hz),
            triode("1", T12AT7, "ga", "pa", "cathodes"),
            triode("2", T12AT7, "gb", "pb", "cathodes"),
        );
        let name = format!("blackface-inverter-{size}");
        let theirs = spice(&name, &netlist, &["pa", "pb"], n);
        let mut inverter = blackface::Inverter::new(RATE);
        let [a, b] = ours(n, 0.0, size, hz, |v| {
            inverter.circuit.advance(v);
            let (a, b) = inverter.plates();
            [a, b]
        });
        check("blackface inverter a", &a, &theirs[0], 0.01);
        check("blackface inverter b", &b, &theirs[1], 0.01);
    }
}

const BLACKFACE_OUTPUT: Output = Output {
    name: "blackface",
    stage: DELUXE_REVERB_POWER,
    tube: P6V6,
    coupling: "0.1u",
    leak: "220k",
    bias: -35.0,
    cathode: None,
    load: 1_650.0,
    unloaded: 430.0,
    rectifier: 200.0,
    reservoir: "32u",
    dropper: 600.0,
    preamp: 0.01,
    tap: 1.0,
    transformer_hz: 40.0,
    speaker_hz: 95.0,
    full: 360.0,
};

#[test]
#[ignore = "needs ngspice"]
fn blackface_output_stage_playing_softly() {
    output_stage(&BLACKFACE_OUTPUT, 5.0);
}

#[test]
#[ignore = "needs ngspice"]
fn blackface_output_stage_driven_hard() {
    output_stage(&BLACKFACE_OUTPUT, 50.0);
}

/// The JCM800's three gain stages, follower and tone stack, with the knobs where `Jcm::new`
/// leaves them: gain 0.6, tone controls halfway.
fn jcm_preamp(size: f64) {
    let (n, hz) = (4000, 440.0);
    let netlist = format!(
        "{}Vrail rail 0 320\nRin jack grid 68k\n{}R1 rail plate 100k\nRk cathode 0 2700\n\
         Ck cathode 0 0.68u\nC1 plate coupled 0.022u\nRs coupled top 470k\nCs coupled top 470p\n\
         Rgu top wiper 640.1k\nRgd wiper 0 360.1k\nCb top wiper 0.001u\n{}\
         R2 rail plate2 100k\nRk2 cathode2 0 10k\n",
        sine("jack", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "wiper", "plate2", "cathode2"),
    );
    let name = format!("jcm-gain-{size}");
    let theirs = spice(&name, &netlist, &["plate", "plate2"], n);
    let mut gain = jcm::Gain::new(RATE);
    gain.set(0.6);
    for _ in 0..(3.0 * RATE) as usize {
        gain.circuit.advance(0.0);
    }
    let [first, second] = ours(n, 0.0, size, hz, |v| {
        gain.circuit.advance(v);
        [
            gain.circuit.voltage(jcm::Gain::PLATE),
            gain.circuit.voltage(jcm::Gain::PLATE2),
        ]
    });
    check("jcm first plate", &first, &theirs[0], 0.01);
    check("jcm cold clipper", &second[2..], &theirs[1][2..], 0.02);

    // The second half is driven by what a clipping tube would send it.
    let size = 60.0 * size;
    let netlist = format!(
        "{}Vrail rail 0 300\nRs from fed 80k\nC1 fed coupled 0.022u\nRm coupled grid 470k\n\
         Cm coupled grid 470p\nRg grid 0 470k\n{}R1 rail plate 100k\nRk cathode 0 820\n{}\
         Rf follower 0 100k\nCt follower ttop 500p\nRsl follower slope 33k\n\
         Rtu ttop out 125.1k\nRtd out tfoot 125.1k\nC2 slope tfoot 0.022u\n\
         Rb tfoot mtop 250.1k\nC3 slope mwiper 0.022u\nRmu mtop mwiper 12.6k\n\
         Rmd mwiper 0 12.6k\nRmv out 0 1meg\n",
        sine("from", 0.0, size, hz),
        triode("1", T12AX7, "grid", "plate", "cathode"),
        triode("2", T12AX7, "plate", "rail", "follower"),
    );
    let name = format!("jcm-tone-{size}");
    let theirs = spice(&name, &netlist, &["follower", "out"], n);
    let mut tone = jcm::Tone::new(RATE);
    tone.set(0.5, 0.5, 0.5);
    for _ in 0..(3.0 * RATE) as usize {
        tone.circuit.advance(0.0);
    }
    let [follower, out] = ours(n, 0.0, size, hz, |v| {
        tone.circuit.advance(v);
        [
            tone.circuit.voltage(jcm::Tone::FOLLOWER),
            tone.circuit.voltage(jcm::Tone::OUT),
        ]
    });
    check("jcm follower", &follower[2..], &theirs[0][2..], 0.02);
    check("jcm tone stack", &out[2..], &theirs[1][2..], 0.02);
}

#[test]
#[ignore = "needs ngspice"]
fn jcm_preamp_playing_softly() {
    jcm_preamp(0.02);
}

#[test]
#[ignore = "needs ngspice"]
fn jcm_preamp_driven_hard() {
    jcm_preamp(1.0);
}

const JCM_OUTPUT: Output = Output {
    name: "jcm",
    stage: JCM800_POWER,
    tube: TWO_6550,
    coupling: "0.022u",
    leak: "150k",
    bias: -50.0,
    cathode: None,
    load: 425.0,
    unloaded: 500.0,
    rectifier: 60.0,
    reservoir: "50u",
    dropper: 200.0,
    preamp: 0.012,
    tap: 1.0,
    transformer_hz: 20.0,
    speaker_hz: 125.0,
    full: 450.0,
};

#[test]
#[ignore = "needs ngspice"]
fn jcm_output_stage_playing_softly() {
    output_stage(&JCM_OUTPUT, 5.0);
}

#[test]
#[ignore = "needs ngspice"]
fn jcm_output_stage_driven_hard() {
    output_stage(&JCM_OUTPUT, 60.0);
}

/// The square law of `jfet::Jfet` for a 2SK117, with its gate diode.
fn k117(name: &str, gate: &str, drain: &str, source: &str) -> String {
    let (vg, vd) = (
        format!("V({gate},{source})"),
        format!("V({drain},{source})"),
    );
    format!(
        "B{name} {drain} {source} I = {vg} <= -0.8 ? 0 : ({vd} < {vg} + 0.8 ? \
         6e-3 * {vd} * (2 * ({vg} + 0.8) - {vd}) : 6e-3 * ({vg} + 0.8) * ({vg} + 0.8))\n\
         D{name} {gate} {source} d\n"
    )
}

/// The JC-120's four transistors and the tone stack between them, with the bright switch in.
fn jc_preamp(size: f64) {
    let (n, hz) = (4000, 440.0);
    let diode = format!(
        ".model d D(IS=2.52e-9 N={})\n",
        1.752 * 0.025_85 / 0.025_865
    );
    let netlist = format!(
        "{}Vrail rail 0 30\nR1 jack after 33k\nC1 after gate 0.033u\nR3 gate bias 1meg\n\
         R2 rail bias 1meg\nR4 bias 0 22k\n{}R6 rail drain 15k\nR7 source 0 1.5k\n\
         Cf gate drain 47p\n{}R8 out 0 10k\n{diode}",
        sine("jack", 0.0, size, hz),
        k117("1", "gate", "drain", "source"),
        k117("2", "drain", "rail", "out"),
    );
    let name = format!("jc-input-{size}");
    let theirs = spice(&name, &netlist, &["drain", "out"], n);
    let mut input = jc::Input::new(RATE);
    let [drain, out] = ours(n, 0.0, size, hz, |v| {
        input.circuit.advance(v);
        [
            input.circuit.voltage(jc::Input::DRAIN),
            input.circuit.voltage(jc::Input::OUT),
        ]
    });
    check("jc first drain", &drain[2..], &theirs[0][2..], 0.01);
    check("jc follower", &out[2..], &theirs[1][2..], 0.01);

    let size = 4.0 * size;
    let netlist = format!(
        "{}Ro source from 200\nC2 from in 0.1u\nR12 in 0 1meg\nR10 in slope 18k\n\
         C3 in ttop 1500p\nRtu ttop tw 25.01k\nRtd tw tfoot 25.01k\nC4 slope tfoot 0.47u\n\
         Rb tfoot mtop 25.01k\nC5 slope mtop 0.15u\nRm mtop mfoot 2.51k\nR11 mfoot 0 100\n\
         Rvu tw wiper 50.01k\nRvd wiper 0 50.01k\nRsw tw br 1\nRbr br bfoot 22k\n\
         C6 bfoot wiper 1500p\n",
        sine("source", 0.0, size, hz),
    );
    let name = format!("jc-tone-{size}");
    let theirs = spice(&name, &netlist, &["wiper"], n);
    let mut tone = jc::Tone::new(RATE);
    tone.set(0.5, 0.5, 0.5, 0.5, true);
    for _ in 0..(3.0 * RATE) as usize {
        tone.circuit.advance(0.0);
    }
    let [wiper] = ours(n, 0.0, size, hz, |v| {
        tone.circuit.advance(v);
        [tone.circuit.voltage(jc::Tone::WIPER)]
    });
    check("jc tone stack", &wiper[2..], &theirs[0][2..], 0.01);

    let size = size / 8.0;
    let netlist = format!(
        "{}Vrail rail 0 30\nR13 from after 1k\nC1 after gate 0.033u\nR16 gate bias 1meg\n\
         R14 rail bias 1meg\nR9 bias 0 33k\n{}R17 rail drain1 15k\nR18 source1 0 1.5k\n\
         C8 gate drain1 47p\nC10 drain1 gate2 0.033u\nR23 gate2 bias2 100k\n\
         R24a rail bias2 1meg\nR24 bias2 0 27k\n{}R26 rail drain 15k\nR27 source2 0 1.2k\n\
         C11 gate2 drain 47p\nC12 drain coupled 0.033u\nR29 coupled out 100k\n\
         R33 out 0 100k\n{diode}",
        sine("from", 0.0, size, hz),
        k117("1", "gate", "drain1", "source1"),
        k117("2", "gate2", "drain", "source2"),
    );
    let name = format!("jc-recovery-{size}");
    let theirs = spice(&name, &netlist, &["drain", "out"], n);
    let mut recovery = jc::Recovery::new(RATE);
    let [drain, out] = ours(n, 0.0, size, hz, |v| {
        recovery.circuit.advance(v);
        [
            recovery.circuit.voltage(jc::Recovery::DRAIN),
            recovery.circuit.voltage(jc::Recovery::OUT),
        ]
    });
    check("jc last drain", &drain[2..], &theirs[0][2..], 0.02);
    check("jc preamp out", &out[2..], &theirs[1][2..], 0.02);
}

#[test]
#[ignore = "needs ngspice"]
fn jc_preamp_playing_softly() {
    jc_preamp(0.02);
}

#[test]
#[ignore = "needs ngspice"]
fn jc_preamp_driven_hard() {
    jc_preamp(1.0);
}

#[test]
#[ignore = "needs ngspice"]
fn fuzz_face() {
    let (size, hz, n) = (0.05, 220.0, 4000);
    // ngspice takes the heat voltage from its own temperature: the emission coefficient makes
    // up the difference.
    let heat = 0.025_85 / 0.025_865;
    let netlist = format!(
        "{}Rp in pickup 6800\nRt pickup knob 1\nRb2 knob 0 250k\nC1 knob base 2.2u\nQ1 first base 0 one\nR1 supply first 33k\n\
         Q2 second first emitter two\nR2 second tap 8200\nR3 tap supply 470\nVs supply 0 9\n\
         Rf emitter base 100k\nRa emitter wiper 200\nRb wiper 0 800\nCf wiper 0 20u\n\
         Co tap out 0.01u\nRv out 0 500k\n\
         .model one NPN(IS=2e-7 BF=70 BR=5 NF={heat} NR={heat})\n\
         .model two NPN(IS=2e-7 BF=120 BR=5 NF={heat} NR={heat})\n",
        sine("in", 0.0, size, hz),
    );
    let theirs = spice("fuzz", &netlist, &["out", "second"], n);
    let mut fuzz = FuzzCircuit::new(RATE);
    fuzz.set_fuzz(0.8);
    // The knob moved the resting point: let it settle before either starts.
    fuzz.circuit.settle(0.0);
    let [out, second] = ours(n, 0.0, size, hz, |v| {
        fuzz.advance(v);
        [fuzz.circuit.voltage(10), fuzz.circuit.voltage(4)]
    });
    check("fuzz output", &out, &theirs[0], 0.02);
    check("fuzz second collector", &second, &theirs[1], 0.02);
}
