use std::f64::consts::TAU;

use dsp::guitar::Guitar;
use dsp::instrument::Instrument;
use dsp::portaflex::{Front, Inverter, PLATE, PLATE_A, PLATE_B, PLATE2, Portaflex};

const RATE: f64 = 96_000.0;

fn close(measured: f64, expected: f64, within: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < within,
        "{what}: {measured:.2}, expected about {expected}"
    );
}

/// The voltages printed on Ampeg's sheet, taken with no signal.
#[test]
fn it_rests_near_the_sheets_voltages() {
    let front = Front::new(RATE);
    close(front.circuit.voltage(PLATE), 110.0, 0.2, "first plate");
    close(front.circuit.voltage(PLATE2), 175.0, 0.2, "second plate");
    let inverter = Inverter::new(RATE);
    let (a, b) = inverter.plates();
    close(a, 300.0, 0.1, "driver plate");
    close(b, 280.0, 0.1, "inverted plate");
    let amp = Portaflex::new(RATE);
    close(amp.supply_volts(), 440.0, 0.05, "B+");
    close(amp.cathode_volts(), 36.0, 0.15, "output cathodes");
}

/// The swing of the settled second half.
fn swing(signal: &[f64]) -> f64 {
    let tail = &signal[signal.len() / 2..];
    let (low, high) = tail
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
    (high - low) / 2.0
}

fn sine(i: usize, hz: f64) -> f64 {
    (TAU * hz * i as f64 / RATE).sin()
}

#[test]
fn the_paraphase_gives_two_nearly_equal_and_opposite_signals() {
    let mut inverter = Inverter::new(RATE);
    let both: Vec<(f64, f64)> = (0..48_000)
        .map(|i| {
            inverter.circuit.advance(0.2 * sine(i, 440.0));
            (
                inverter.circuit.voltage(PLATE_A),
                inverter.circuit.voltage(PLATE_B),
            )
        })
        .collect();
    let a: Vec<f64> = both.iter().map(|p| p.0).collect();
    let b: Vec<f64> = both.iter().map(|p| p.1).collect();
    close(swing(&b), swing(&a), 0.15, "the two halves");
    // Opposite: their sum swings far less than either.
    let sum: Vec<f64> = both.iter().map(|p| p.0 + p.1).collect();
    assert!(swing(&sum) < 0.3 * swing(&a), "{}", swing(&sum));
}

/// How large a quiet tone comes out.
fn gain(treble: f64, bass: f64, hz: f64) -> f64 {
    let mut amp = Portaflex::new(RATE);
    amp.set(0.3, treble, bass);
    for _ in 0..(2.0 * RATE) as usize {
        amp.advance(0.0);
    }
    let out: Vec<f64> = (0..48_000)
        .map(|i| amp.advance(0.02 * sine(i, hz)))
        .collect();
    swing(&out)
}

#[test]
fn each_tone_control_moves_its_own_end() {
    let bass = |hz| gain(0.5, 1.0, hz) / gain(0.5, 0.0, hz);
    let treble = |hz| gain(1.0, 0.5, hz) / gain(0.0, 0.5, hz);
    assert!(bass(60.0) > 3.0 && bass(60.0) > 2.0 * bass(3_000.0));
    assert!(treble(3_000.0) > 3.0 && treble(3_000.0) > 2.0 * treble(60.0));
}

#[test]
fn flat_out_it_stays_finite_and_falls_quiet() {
    let mut amp = Portaflex::new(RATE);
    amp.set(1.0, 1.0, 1.0);
    for i in 0..48_000 {
        let out = amp.advance(2.0 * sine(i, 55.0));
        // Short spikes well over full scale come as the tubes hand over; the limiter takes them.
        assert!(out.is_finite() && out.abs() < 20.0, "{out}");
    }
    let after: Vec<f64> = (0..192_000).map(|_| amp.advance(0.0)).collect();
    let end = after[182_400..].iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!(end < 0.01, "still making {end}");
}

#[test]
fn the_bass_guitars_low_strings_are_in_tune() {
    // E1, A1, D2 and G2: the open strings.
    for (note, hz) in [(28, 41.203), (33, 55.0), (38, 73.416), (43, 97.999)] {
        let mut bass = Guitar::bass(48_000.0);
        bass.note_on(note, 0.8);
        let out: Vec<f64> = (0..96_000).map(|_| bass.advance()).collect();
        // The pitch whose period the sound best repeats at, near the one expected.
        let period = 48_000.0 / hz;
        let like = |lag: usize| -> f64 { (24_000..72_000).map(|i| out[i] * out[i + lag]).sum() };
        let best = ((0.9 * period) as usize..(1.1 * period) as usize)
            .max_by(|&a, &b| like(a).total_cmp(&like(b)))
            .expect("a lag");
        close(48_000.0 / best as f64, hz, 0.006, "open string");
    }
}
