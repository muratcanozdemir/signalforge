//! A small circuit solver: modified nodal analysis, the trapezoidal rule for capacitors, and
//! Newton's method for diodes.
//!
//! The linear parts are inverted once, and again only when a potentiometer moves. Each sample then
//! needs a matrix times a vector, and Newton's method on the diode voltages alone.

/// The most unknowns (node voltages and source currents) a circuit may have.
const SIZE: usize = 16;
/// The most diode pairs a circuit may have.
const PORTS: usize = 4;
/// Node 0 is ground.
pub const GROUND: usize = 0;

/// A silicon signal diode, 1N914: saturation current, and emission coefficient × thermal voltage.
pub const DIODE_IS: f64 = 2.52e-9;
pub const DIODE_NVT: f64 = 1.752 * 0.025_85;

enum Element {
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
    /// The nodes each diode pair sits between.
    ports: [(usize, usize); PORTS],
    count: usize,
    /// The voltage each node gives up for an amp through each port.
    spread: [[f64; PORTS]; SIZE],
    across: [f64; PORTS],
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
            solution: [0.0; SIZE],
            inverse: [[0.0; SIZE]; SIZE],
            stale: true,
            ports: [(GROUND, GROUND); PORTS],
            count: 0,
            spread: [[0.0; PORTS]; SIZE],
            across: [0.0; PORTS],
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

    pub fn diodes(&mut self, a: usize, b: usize) {
        assert!(self.count < PORTS, "too many diodes");
        self.ports[self.count] = (a, b);
        self.count += 1;
        self.stale = true;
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
    fn prepare(&mut self) {
        let mut m: Matrix = [[0.0; SIZE]; SIZE];
        // ANCHOR: stamp
        for element in &self.elements {
            match *element {
                Element::Resistor { a, b, ohms } => conductance(&mut m, a, b, 1.0 / ohms),
                // Trapezoidal rule: over one step a capacitor looks like a resistor beside a
                // current source that remembers the last step.
                Element::Capacitor { a, b, farads, .. } => {
                    conductance(&mut m, a, b, 2.0 * farads / self.step);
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
                Element::Input { node, row } => {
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
        self.stale = false;
    }

    /// Moves time on by one step with `input` volts applied.
    pub fn advance(&mut self, input: f64) {
        if self.stale {
            self.prepare();
        }
        // The currents and voltages that are fixed before this sample is solved.
        let mut known = [0.0; SIZE];
        for element in &self.elements {
            match *element {
                Element::Capacitor {
                    a,
                    b,
                    farads,
                    volts,
                    amps,
                } => {
                    let current = 2.0 * farads / self.step * volts + amps;
                    if a != GROUND {
                        known[a - 1] += current;
                    }
                    if b != GROUND {
                        known[b - 1] -= current;
                    }
                }
                Element::Input { row, .. } => known[row] = input,
                _ => {}
            }
        }
        // The answer as it would be with the diodes taken out.
        let n = self.rows;
        let mut x = [0.0; SIZE];
        for (value, row) in x.iter_mut().zip(&self.inverse).take(n) {
            *value = row.iter().zip(&known).take(n).map(|(a, b)| a * b).sum();
        }

        // ANCHOR: newton
        // The diodes draw a current that pulls their own voltage down:
        //     v = open − K · i(v)
        // where `open` is the voltage with no diodes and K how much an amp takes off it.
        // Newton's method follows the tangent of i(v) to the answer, from the last sample's.
        let ports = self.count;
        let mut v = self.across;
        let mut current = [0.0; PORTS];
        for _ in 0..50 {
            let mut error = [[0.0; PORTS + 1]; PORTS];
            for p in 0..ports {
                let (a, b) = self.ports[p];
                error[p][PORTS] = v[p] - (at(&x, a) - at(&x, b));
                error[p][p] = 1.0;
            }
            for q in 0..ports {
                let exponent = (v[q] / DIODE_NVT).clamp(-40.0, 40.0);
                let (up, down) = (exponent.exp(), (-exponent).exp());
                current[q] = DIODE_IS * (up - down);
                let slope = DIODE_IS / DIODE_NVT * (up + down);
                for p in 0..ports {
                    error[p][PORTS] += self.k[p][q] * current[q];
                    error[p][q] += self.k[p][q] * slope;
                }
            }
            let change = solve(error, ports);
            let mut moved = 0.0_f64;
            for p in 0..ports {
                // A tangent to an exponential overshoots wildly: limit each move.
                v[p] -= change[p].clamp(-0.1, 0.1);
                moved = moved.max(change[p].abs());
            }
            if moved < 1e-6 {
                break;
            }
        }
        self.across = v;
        for q in 0..ports {
            let exponent = (v[q] / DIODE_NVT).clamp(-40.0, 40.0);
            current[q] = DIODE_IS * (exponent.exp() - (-exponent).exp());
            for (value, spread) in x.iter_mut().zip(&self.spread).take(n) {
                *value -= spread[q] * current[q];
            }
        }
        // ANCHOR_END: newton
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
                *amps = g * (now - *volts) - *amps;
                *volts = now;
            }
        }
    }
}

/// Solves the first `n` of the small equations, with right-hand sides in the last column.
fn solve(mut m: [[f64; PORTS + 1]; PORTS], n: usize) -> [f64; PORTS] {
    // The diagonal is at least 1 and dominates, so no rows need exchanging.
    for col in 0..n {
        for row in col + 1..n {
            let factor = m[row][col] / m[col][col];
            for k in col..=PORTS {
                m[row][k] -= factor * m[col][k];
            }
        }
    }
    let mut x = [0.0; PORTS];
    for row in (0..n).rev() {
        let known: f64 = (row + 1..n).map(|k| m[row][k] * x[k]).sum();
        x[row] = (m[row][PORTS] - known) / m[row][row];
    }
    x
}
