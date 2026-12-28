use dsp::chorus::Chorus;
use dsp::delay::Delay;
use dsp::instrument::Instrument;
use dsp::osc::pulse;
use dsp::pad::{Pad, VOICES};

const RATE: f64 = 48_000.0;

fn peak(pad: &mut Pad, seconds: f64) -> f64 {
    (0..(seconds * RATE) as usize).fold(0.0, |m, _| {
        let (l, r) = pad.advance_stereo();
        assert!(l.is_finite() && r.is_finite());
        m.max(l.abs()).max(r.abs())
    })
}

#[test]
fn delay_reads_the_past_and_between_samples() {
    let mut line = Delay::new(8);
    for x in 0..20 {
        line.push(f64::from(x));
    }
    assert_eq!(line.read(0.0), 19.0);
    assert_eq!(line.read(3.0), 16.0);
    assert_eq!(line.read(2.5), 16.5);
    assert_eq!(line.read(100.0), 11.0);
}

#[test]
fn chorus_echoes_within_its_range_and_differs_between_sides() {
    let mut chorus = Chorus::new(RATE);
    let echoes: Vec<(f64, f64)> = (0..480)
        .map(|n| chorus.advance(f64::from(u8::from(n == 0)), 1))
        .collect();
    let first = |side: fn(&(f64, f64)) -> f64| {
        1 + echoes[1..]
            .iter()
            .position(|e| side(e).abs() > 0.1)
            .unwrap()
    };
    let (left, right) = (first(|e| e.0), first(|e| e.1));
    // 1.66 ms and 5.35 ms at 48 kHz.
    assert!(
        (79..90).contains(&left) && (245..258).contains(&right),
        "{left} {right}"
    );
    assert_eq!(Chorus::new(RATE).advance(0.5, 0), (0.5, 0.5));
}

#[test]
fn pulse_has_no_average_at_any_width() {
    for width in [0.1, 0.5, 0.8] {
        let mean: f64 = (0..4800)
            .map(|n| pulse((f64::from(n) / 48.0).fract(), 1.0 / 48.0, width))
            .sum::<f64>()
            / 4800.0;
        assert!(mean.abs() < 0.03, "width {width}: {mean}");
    }
}

#[test]
fn a_chord_swells_and_dies_away() {
    let mut pad = Pad::new(RATE);
    for note in [48, 55, 64] {
        pad.note_on(note, 0.8);
    }
    let start = peak(&mut pad, 0.05);
    peak(&mut pad, 0.5);
    let full = peak(&mut pad, 0.2);
    assert!(full > 2.0 * start, "{start} {full}");
    for note in [48, 55, 64] {
        pad.note_off(note);
    }
    peak(&mut pad, 2.0);
    assert_eq!(pad.active_voices(), 0);
}

#[test]
fn six_voices_at_most_and_extremes_stay_sensible() {
    let mut pad = Pad::new(RATE);
    for control in 0..9 {
        pad.set(control, 1e12);
    }
    for note in 30..90 {
        pad.note_on(note, 1.0);
        assert!(peak(&mut pad, 0.01) < 4.0);
    }
    assert_eq!(pad.active_voices(), VOICES);
}
