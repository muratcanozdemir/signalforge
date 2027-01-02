//! A small circuit solver: modified nodal analysis, the trapezoidal rule for capacitors, and
//! Newton's method for diodes and triodes.
//!
//! The linear parts are inverted once, and again only when a potentiometer moves. Each sample then
//! needs a matrix times a vector, and Newton's method on the voltages across those parts alone.

use crate::bjt::Bjt;
use crate::flush::flush;
use crate::jfet::Jfet;
use crate::tubes::{self, Triode};

/// The most unknowns (node voltages and source currents) a circuit may have.
const SIZE: usize = 16;
/// The most ports a circuit may have. A diode pair takes one and a triode two.
const PORTS: usize = 4;
/// The number of little steps a sample is split into when it cannot be solved in one.
const CREEP: usize = 64;
/// Node 0 is ground.
pub const GROUND: usize = 0;

/// A silicon signal diode, 1N914: saturation current, and emission coefficient × thermal voltage.
pub const DIODE_IS: f64 = 2.52e-9;
pub const DIODE_NVT: f64 = 1.752 * 0.025_85;

/// The currents through a two-port part, and how each changes with each port's voltage.
pub struct Current2 {
    pub amps: [f64; 2],
    pub slope: [[f64; 2]; 2],
}

#[derive(Clone, Copy)]
enum Device {
    /// Two diodes side by side, facing opposite ways. One port.
    Diodes,
    /// Two ports: grid to cathode, then plate to cathode.
    Triode(Triode),
    /// Two ports: gate to source, then drain to source.
    Jfet(Jfet),
    /// Two ports: base to emitter, then base to collector.
    Bjt(Bjt),
}

enum Element {
    /// A source that copies another part of the circuit: `gain` volts for each volt from `minus`
    /// up to `plus`, on top of `volts`. It is solved along with everything else, with no delay.
    Follower {
        node: usize,
        row: usize,
        plus: usize,
        minus: usize,
        gain: f64,
        volts: f64,
    },
    Resistor {
        a: usize,
        b: usize,
        ohms: f64,
    },
    Capacitor {
        a: usize,
        b: usize,
        farads: f64,
        volts: f64,
        amps: f64,
    },
    /// An ideal op-amp: drives `out` with whatever current makes its inputs equal.
    OpAmp {
        plus: usize,
        minus: usize,
        out: usize,
        row: usize,
    },
    /// A steady voltage from ground.
    Supply {
        node: usize,
        row: usize,
        volts: f64,
    },
    /// The signal coming in, as a voltage from ground.
    Input {
        node: usize,
        row: usize,
    },
}

pub struct Circuit {
    step: f64,
    rows: usize,
    elements: Vec<Element>,
    solution: [f64; SIZE],
    /// The inverse of the linear part, out of date if `stale`.
    inverse: [[f64; SIZE]; SIZE],
    stale: bool,
    devices: Vec<Device>,
    /// The nodes each port sits between. Its current flows from the first to the second.
    ports: [(usize, usize); PORTS],
    count: usize,
    /// The furthest each port's voltage may move in one Newton step.
    limit: [f64; PORTS],
    /// Ports that draw nothing below zero volts, and so may jump there as far as they like.
    open_below: [bool; PORTS],
    /// The last sample's port voltages with nothing drawn, to creep from if a sample is hard.
    open_before: [f64; PORTS],
    /// The voltage each node gives up for an amp through each port.
    spread: [[f64; PORTS]; SIZE],
    across: [f64; PORTS],
    /// And the sample before that, to guess the next from.
    before: [f64; PORTS],
    /// How many volts an amp through one port takes off another.
    k: [[f64; PORTS]; PORTS],
}

type Matrix = [[f64; SIZE]; SIZE];

/// Inverts the first `n` rows and columns by Gauss-Jordan elimination.
fn invert(mut m: Matrix, n: usize) -> Matrix {
    let mut inverse = [[0.0; SIZE]; SIZE];
    for (i, row) in inverse.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))
            .unwrap_or(col);
        m.swap(col, pivot);
        inverse.swap(col, pivot);
        let scale = 1.0 / m[col][col];
        for k in 0..n {
            m[col][k] *= scale;
            inverse[col][k] *= scale;
        }
        for row in (0..n).filter(|&row| row != col) {
            let factor = m[row][col];
            if factor != 0.0 {
                for k in 0..n {
                    m[row][k] -= factor * m[col][k];
                    inverse[row][k] -= factor * inverse[col][k];
                }
            }
        }
    }
    inverse
}

/// Adds a conductance between two nodes to the matrix.
fn conductance(m: &mut Matrix, a: usize, b: usize, siemens: f64) {
    if a != GROUND {
        m[a - 1][a - 1] += siemens;
    }
    if b != GROUND {
        m[b - 1][b - 1] += siemens;
    }
    if a != GROUND && b != GROUND {
        m[a - 1][b - 1] -= siemens;
        m[b - 1][a - 1] -= siemens;
    }
}

fn at(x: &[f64; SIZE], node: usize) -> f64 {
    if node == GROUND { 0.0 } else { x[node - 1] }
}

impl Circuit {
    /// A circuit of `nodes` nodes besides ground, numbered from 1, stepped `rate` times a second.
    pub fn new(nodes: usize, rate: f64) -> Self {
        Circuit {
            step: 1.0 / rate,
            rows: nodes,
            elements: Vec::new(),
            devices: Vec::new(),
            solution: [0.0; SIZE],
            inverse: [[0.0; SIZE]; SIZE],
            stale: true,
            ports: [(GROUND, GROUND); PORTS],
            count: 0,
            limit: [0.0; PORTS],
            open_below: [false; PORTS],
            open_before: [0.0; PORTS],
            spread: [[0.0; PORTS]; SIZE],
            across: [0.0; PORTS],
            before: [0.0; PORTS],
            k: [[0.0; PORTS]; PORTS],
        }
    }

    fn add(&mut self, element: Element) -> usize {
        self.elements.push(element);
        self.stale = true;
        self.elements.len() - 1
    }

    fn row(&mut self) -> usize {
        assert!(self.rows < SIZE, "circuit too large");
        self.rows += 1;
        self.rows - 1
    }

    /// Returns a handle by which [`Circuit::set_resistor`] can turn it, as a potentiometer.
    pub fn resistor(&mut self, a: usize, b: usize, ohms: f64) -> usize {
        self.add(Element::Resistor { a, b, ohms })
    }

    pub fn set_resistor(&mut self, handle: usize, value: f64) {
        if let Some(Element::Resistor { ohms, .. }) = self.elements.get_mut(handle) {
            let value = value.max(1.0);
            if *ohms != value {
                *ohms = value;
                self.stale = true;
            }
        }
    }

    pub fn capacitor(&mut self, a: usize, b: usize, farads: f64) {
        self.add(Element::Capacitor {
            a,
            b,
            farads,
            volts: 0.0,
            amps: 0.0,
        });
    }

    /// A port from `a` to `b`, starting its search at `start` volts. Its voltage moves at most
    /// `limit` in one step: too sharp a curve overshoots wildly.
    fn port(&mut self, a: usize, b: usize, limit: f64, start: f64) {
        assert!(self.count < PORTS, "too many nonlinear parts");
        self.ports[self.count] = (a, b);
        self.limit[self.count] = limit;
        self.across[self.count] = start;
        self.before[self.count] = start;
        self.count += 1;
        self.stale = true;
    }

    pub fn diodes(&mut self, a: usize, b: usize) {
        self.devices.push(Device::Diodes);
        self.port(a, b, 0.1, 0.0);
    }

    pub fn triode(&mut self, tube: Triode, grid: usize, plate: usize, cathode: usize) {
        self.devices.push(Device::Triode(tube));
        self.port(grid, cathode, 0.5, -1.0);
        self.port(plate, cathode, 20.0, 150.0);
    }

    /// An n-channel junction FET.
    pub fn jfet(&mut self, fet: Jfet, gate: usize, drain: usize, source: usize) {
        self.devices.push(Device::Jfet(fet));
        // Below zero the gate's diode is shut, and an overdriven gate swings volts that way.
        self.open_below[self.count] = true;
        self.port(gate, source, 0.1, -0.5);
        self.port(drain, source, 2.0, 5.0);
    }

    /// An NPN transistor.
    pub fn bjt(&mut self, transistor: Bjt, base: usize, collector: usize, emitter: usize) {
        self.devices.push(Device::Bjt(transistor));
        for (to, start) in [(emitter, 0.15), (collector, -1.0)] {
            self.open_below[self.count] = true;
            self.port(base, to, 0.05, start);
        }
    }

    /// A voltage source from ground. Returns a handle for [`Circuit::set_supply`].
    pub fn supply(&mut self, node: usize, volts: f64) -> usize {
        let row = self.row();
        self.add(Element::Supply { node, row, volts });
        self.elements.len() - 1
    }

    /// A source that follows `gain` times the voltage from `minus` to `plus`.
    pub fn follower(&mut self, node: usize, plus: usize, minus: usize, gain: f64) -> usize {
        let row = self.row();
        self.add(Element::Follower {
            node,
            row,
            plus,
            minus,
            gain,
            volts: 0.0,
        });
        self.elements.len() - 1
    }

    pub fn set_gain(&mut self, handle: usize, to: f64) {
        if let Some(Element::Follower { gain, .. }) = self.elements.get_mut(handle) {
            *gain = to;
            self.stale = true;
        }
    }

    /// Moves a source, which costs nothing: the matrix does not change.
    pub fn set_supply(&mut self, handle: usize, to: f64) {
        if let Some(Element::Supply { volts, .. } | Element::Follower { volts, .. }) =
            self.elements.get_mut(handle)
        {
            *volts = to;
        }
    }

    pub fn op_amp(&mut self, plus: usize, minus: usize, out: usize) {
        let row = self.row();
        self.add(Element::OpAmp {
            plus,
            minus,
            out,
            row,
        });
    }

    pub fn input(&mut self, node: usize) {
        let row = self.row();
        self.add(Element::Input { node, row });
    }

    pub fn voltage(&self, node: usize) -> f64 {
        if node == GROUND {
            0.0
        } else {
            self.solution[node - 1]
        }
    }

    /// Builds and inverts the matrix of the linear parts.
    /// At `rest`, with nothing changing, capacitors pass no current.
    fn prepare(&mut self, rest: bool) {
        let mut m: Matrix = [[0.0; SIZE]; SIZE];
        // A hair of leakage, so that no node is left floating while capacitors are open. It has
        // to be tiny: 1 GΩ here moved an inverter's resting plate by a volt. The rows that hold
        // currents have none.
        for (i, row) in m.iter_mut().enumerate() {
            row[i] = 1e-12;
        }
        for element in &self.elements {
            if let Element::OpAmp { row, .. }
            | Element::Input { row, .. }
            | Element::Supply { row, .. }
            | Element::Follower { row, .. } = *element
            {
                m[row][row] = 0.0;
            }
        }
        // ANCHOR: stamp
        for element in &self.elements {
            match *element {
                Element::Resistor { a, b, ohms } => conductance(&mut m, a, b, 1.0 / ohms),
                // Trapezoidal rule: over one step a capacitor looks like a resistor beside a
                // current source that remembers the last step.
                Element::Capacitor { a, b, farads, .. } => {
                    if !rest {
                        conductance(&mut m, a, b, 2.0 * farads / self.step);
                    }
                }
                Element::Follower {
                    node,
                    row,
                    plus,
                    minus,
                    gain,
                    ..
                } => {
                    if node != GROUND {
                        m[node - 1][row] += 1.0;
                        m[row][node - 1] += 1.0;
                    }
                    if plus != GROUND {
                        m[row][plus - 1] -= gain;
                    }
                    if minus != GROUND {
                        m[row][minus - 1] += gain;
                    }
                }
                Element::OpAmp {
                    plus,
                    minus,
                    out,
                    row,
                } => {
                    if out != GROUND {
                        m[out - 1][row] += 1.0;
                    }
                    if plus != GROUND {
                        m[row][plus - 1] += 1.0;
                    }
                    if minus != GROUND {
                        m[row][minus - 1] -= 1.0;
                    }
                }
                Element::Input { node, row } | Element::Supply { node, row, .. } => {
                    m[node - 1][row] += 1.0;
                    m[row][node - 1] += 1.0;
                }
            }
        }
        // ANCHOR_END: stamp
        self.inverse = invert(m, self.rows);
        for (port, &(a, b)) in self.ports[..self.count].iter().enumerate() {
            for row in 0..self.rows {
                let from = |node: usize| {
                    if node == GROUND {
                        0.0
                    } else {
                        self.inverse[row][node - 1]
                    }
                };
                self.spread[row][port] = from(a) - from(b);
            }
        }
        for (p, &(a, b)) in self.ports[..self.count].iter().enumerate() {
            for q in 0..self.count {
                let of = |node: usize| {
                    if node == GROUND {
                        0.0
                    } else {
                        self.spread[node - 1][q]
                    }
                };
                self.k[p][q] = of(a) - of(b);
            }
        }
        // The matrix built for rest is no use for moving.
        self.stale = rest;
    }

    /// Each port's current at voltages `v`, and how it changes with each of them.
    fn devices<const P: usize>(&self, v: &[f64; P]) -> ([f64; P], [[f64; P]; P]) {
        let mut amps = [0.0; P];
        let mut slope = [[0.0; P]; P];
        let mut p = 0;
        for device in &self.devices {
            match *device {
                Device::Diodes => {
                    let exponent = (v[p] / DIODE_NVT).clamp(-40.0, 40.0);
                    let (up, down) = (exponent.exp(), (-exponent).exp());
                    amps[p] = DIODE_IS * (up - down);
                    slope[p][p] = DIODE_IS / DIODE_NVT * (up + down);
                    p += 1;
                }
                Device::Triode(tube) => {
                    let (into_grid, by_grid) = tubes::grid(v[p]);
                    let plate = tube.plate(v[p], v[p + 1]);
                    (amps[p], slope[p][p]) = (into_grid, by_grid);
                    amps[p + 1] = plate.amps;
                    slope[p + 1][p] = plate.by_grid;
                    slope[p + 1][p + 1] = plate.by_plate;
                    p += 2;
                }
                Device::Bjt(transistor) => {
                    let now = transistor.currents(v[p], v[p + 1]);
                    for i in 0..2 {
                        amps[p + i] = now.amps[i];
                        slope[p + i][p] = now.slope[i][0];
                        slope[p + i][p + 1] = now.slope[i][1];
                    }
                    p += 2;
                }
                Device::Jfet(fet) => {
                    // The gate is a diode to the channel.
                    let exponent = (v[p] / DIODE_NVT).clamp(-40.0, 40.0);
                    amps[p] = DIODE_IS * (exponent.exp() - 1.0);
                    slope[p][p] = DIODE_IS / DIODE_NVT * exponent.exp();
                    let drain = fet.drain(v[p], v[p + 1]);
                    amps[p + 1] = drain.amps;
                    slope[p + 1][p] = drain.by_grid;
                    slope[p + 1][p + 1] = drain.by_plate;
                    p += 2;
                }
            }
        }
        (amps, slope)
    }

    /// Solves for the node voltages, given the sources in `known`.
    fn solve(&mut self, known: &[f64; SIZE], tries: usize) -> [f64; SIZE] {
        // The answer as it would be with the nonlinear parts taken out.
        let n = self.rows;
        let mut x = [0.0; SIZE];
        for (value, row) in x.iter_mut().zip(&self.inverse).take(n) {
            *value = row.iter().zip(known).take(n).map(|(a, b)| a * b).sum();
        }

        match self.count {
            0 => {}
            1 => self.newton::<1>(&mut x, tries),
            2 => self.newton::<2>(&mut x, tries),
            3 => self.newton::<3>(&mut x, tries),
            _ => self.newton::<4>(&mut x, tries),
        }
        x
    }

    /// Newton's steps from `v` towards the voltages that agree with `open`. Gives the currents
    /// there, and whether it got there.
    fn iterate<const P: usize>(
        &self,
        open: &[f64; P],
        v: &mut [f64; P],
        tries: usize,
    ) -> ([f64; P], bool) {
        let mut amps = [0.0; P];
        for _ in 0..tries {
            let slope;
            (amps, slope) = self.devices(v);
            let mut matrix = [[0.0; P]; P];
            let mut error = [0.0; P];
            for p in 0..P {
                error[p] = v[p] - open[p];
                matrix[p][p] = 1.0;
                for r in 0..P {
                    error[p] += self.k[p][r] * amps[r];
                    for q in 0..P {
                        matrix[p][q] += self.k[p][r] * slope[r][q];
                    }
                }
            }
            let change = solve(matrix, error);
            let mut done = true;
            let mut taken = [0.0; P];
            for p in 0..P {
                taken[p] = change[p].clamp(-self.limit[p], self.limit[p]);
                // Where nothing is drawn there is no curve to overshoot: go straight there, but
                // stop at zero on the way up.
                if self.open_below[p] && v[p] < 0.0 {
                    let to = v[p] - change[p];
                    taken[p] = v[p] - to.min(0.0);
                    if to > 0.0 && v[p] > -self.limit[p] {
                        taken[p] = change[p].clamp(-self.limit[p], self.limit[p]);
                    }
                }
                v[p] -= taken[p];
                done &= change[p].abs() < 2e-3 * self.limit[p];
            }
            // Follow the tangent for this last small step too, rather than evaluate again.
            for p in 0..P {
                for q in 0..P {
                    amps[p] -= slope[p][q] * taken[q];
                }
            }
            if done {
                return (amps, true);
            }
        }
        (amps, false)
    }

    /// Takes off `x` what the `P` ports' currents do to it. The size is fixed when compiling,
    /// which makes the small loops here far quicker.
    fn newton<const P: usize>(&mut self, x: &mut [f64; SIZE], tries: usize) {
        // ANCHOR: newton
        // The parts draw currents that pull their own voltages down:
        //     v = open − K · i(v)
        // where `open` is the voltage with nothing drawn and K how much each amp takes off.
        // Newton's method follows the tangent of i(v) to the answer.
        let open: [f64; P] = std::array::from_fn(|p| {
            let (a, b) = self.ports[p];
            at(x, a) - at(x, b)
        });
        // Sound changes smoothly: start where the last two samples point.
        let mut v: [f64; P] = std::array::from_fn(|p| {
            let step = self.across[p] - self.before[p];
            self.across[p] + step.clamp(-self.limit[p], self.limit[p])
        });
        let (mut amps, converged) = self.iterate(&open, &mut v, tries);
        if !converged {
            // A jump too far for the tangents to follow. Start again from the last answer and
            // move there a little at a time, each step solved from the one before.
            v = std::array::from_fn(|p| self.across[p]);
            for step in 1..=CREEP {
                let share = step as f64 / CREEP as f64;
                let part = std::array::from_fn(|p| {
                    self.open_before[p] + share * (open[p] - self.open_before[p])
                });
                (amps, _) = self.iterate(&part, &mut v, tries);
            }
        }
        self.open_before[..P].copy_from_slice(&open.map(flush));
        self.before = self.across;
        self.across[..P].copy_from_slice(&v.map(flush));
        for (value, spread) in x.iter_mut().zip(&self.spread).take(self.rows) {
            for p in 0..P {
                *value -= spread[p] * amps[p];
            }
        }
        // ANCHOR_END: newton
    }

    /// The right-hand sides set by the signal and the supplies.
    fn sources(&self, input: f64) -> [f64; SIZE] {
        let mut known = [0.0; SIZE];
        for element in &self.elements {
            match *element {
                Element::Input { row, .. } => known[row] = input,
                Element::Supply { row, volts, .. } | Element::Follower { row, volts, .. } => {
                    known[row] = volts;
                }
                _ => {}
            }
        }
        known
    }

    /// Finds the voltages at which the circuit rests with `input` held, and charges the
    /// capacitors to match, as if it had been switched on long ago.
    pub fn settle(&mut self, input: f64) {
        self.prepare(true);
        let x = self.solve(&self.sources(input), 500);
        self.solution = x;
        self.before = self.across;
        for element in &mut self.elements {
            if let Element::Capacitor {
                a, b, volts, amps, ..
            } = element
            {
                *volts = at(&x, *a) - at(&x, *b);
                *amps = 0.0;
            }
        }
    }

    /// Moves time on by one step with `input` volts applied.
    pub fn advance(&mut self, input: f64) {
        if self.stale {
            self.prepare(false);
        }
        // The voltages and currents that are fixed before this sample is solved.
        let mut known = self.sources(flush(input));
        for element in &self.elements {
            if let Element::Capacitor {
                a,
                b,
                farads,
                volts,
                amps,
            } = *element
            {
                let current = 2.0 * farads / self.step * volts + amps;
                if a != GROUND {
                    known[a - 1] += current;
                }
                if b != GROUND {
                    known[b - 1] -= current;
                }
            }
        }
        let x = self.solve(&known, 30);
        self.solution = x;

        for element in &mut self.elements {
            if let Element::Capacitor {
                a,
                b,
                farads,
                volts,
                amps,
            } = element
            {
                let now = at(&x, *a) - at(&x, *b);
                let g = 2.0 * *farads / self.step;
                *amps = flush(g * (now - *volts) - *amps);
                *volts = flush(now);
            }
        }
    }
}

/// Solves a small system of equations by Gaussian elimination.
fn solve<const N: usize>(mut m: [[f64; N]; N], mut rhs: [f64; N]) -> [f64; N] {
    for col in 0..N {
        // A valve's gain sits off the diagonal and can dwarf it, so take the largest pivot.
        let mut pivot = col;
        for row in col + 1..N {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }
        m.swap(col, pivot);
        rhs.swap(col, pivot);
        for row in col + 1..N {
            let factor = m[row][col] / m[col][col];
            for k in col..N {
                m[row][k] -= factor * m[col][k];
            }
            rhs[row] -= factor * rhs[col];
        }
    }
    let mut x = [0.0; N];
    for row in (0..N).rev() {
        let mut rest = rhs[row];
        for k in row + 1..N {
            rest -= m[row][k] * x[k];
        }
        x[row] = rest / m[row][row];
    }
    x
}
