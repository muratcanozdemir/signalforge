use std::f64::consts::TAU;

use dsp::chime::Chime;
use dsp::deluxe::{Deluxe, Front, Inverter};
use dsp::fft::fft;
use dsp::guitar::Guitar;
use dsp::head::{BASSMAN, Design, Head, JTM45, PLEXI};
use dsp::instrument::Instrument;
use dsp::power::{BASSMAN_POWER, DELUXE, PushPull, VOX_POWER};
use dsp::rig::{Rig, TONE_SOURCE};
use dsp::tubes::{EL84, T12AX7, T12AY7};

const RATE: f64 = 192_000.0;

fn close(measured: f64, expected: f64, within: f64, what: &str) {
    assert!(
        (measured / expected - 1.0).abs() < within,
        "{what}: {measured:.2}, expected about {expected}"
    );
}

/// The resting voltages of a working 5E3, from Rob Robinette's "How the 5E3 Works".
#[test]
fn the_amp_rests_where_a_real_one_does() {
    let front = Front::new(RATE);
    let v = |node| front.circuit.voltage(node);
    close(
        250.0 - v(4),
        110.0,
        0.2,
        "drop across the first plate resistor",
    );
    close(
        250.0 - v(8),
        83.0,
        0.2,
        "drop across the second plate resistor",
    );
    let inverter = Inverter::new(RATE, v(8));
    close(
        250.0 - inverter.circuit.voltage(5),
        47.0,
        0.2,
        "drop across the inverter's plate resistor",
    );
    let power = PushPull::new(DELUXE, RATE, 200.0, 50.0);
    close(power.supply_volts(), 370.0, 0.05, "B+");
    close(power.screen_volts(), 295.0, 0.05, "screens");
    close(power.cathode_volts(), 19.0, 0.15, "output cathodes");
}

#[test]
fn triodes_pass_more_current_as_the_grid_rises() {
    for tube in [T12AX7, T12AY7] {
        assert!(tube.plate(-1.0, 150.0).amps > tube.plate(-2.0, 150.0).amps);
        // The slopes agree with small differences.
        let at = tube.plate(-1.5, 160.0);
        let grid = (tube.plate(-1.499, 160.0).amps - tube.plate(-1.501, 160.0).amps) / 0.002;
        let plate = (tube.plate(-1.5, 160.01).amps - tube.plate(-1.5, 159.99).amps) / 0.02;
        close(at.by_grid, grid, 0.001, "slope with grid");
        close(at.by_plate, plate, 0.001, "slope with plate");
    }
}

/// The swing of `signal`'s settled second half.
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
fn the_inverter_gives_two_equal_and_opposite_signals() {
    let mut inverter = Inverter::new(RATE, 170.0);
    let both: Vec<(f64, f64)> = (0..19_200)
        .map(|i| inverter.advance(170.0 + 5.0 * sine(i, 440.0)))
        .collect();
    let plate: Vec<f64> = both.iter().map(|p| p.0).collect();
    let cathode: Vec<f64> = both.iter().map(|p| p.1).collect();
    close(swing(&plate), swing(&cathode), 0.05, "equal halves");
    // It does not amplify.
    assert!(
        swing(&plate) > 3.5 && swing(&plate) < 5.0,
        "{}",
        swing(&plate)
    );
    let sum: Vec<f64> = both.iter().map(|p| p.0 + p.1).collect();
    assert!(swing(&sum) < 0.1 * swing(&plate), "{}", swing(&sum));
}

#[test]
fn the_supply_sags_when_driven_hard_and_recovers() {
    let mut power = PushPull::new(DELUXE, RATE, 200.0, 50.0);
    let idle = power.screen_volts();
    for i in 0..96_000 {
        let s = 19.0 * sine(i, 220.0);
        power.advance(200.0 + s, 50.0 - s);
    }
    let loud = power.screen_volts();
    assert!(loud < idle - 15.0, "{idle} {loud}");
    for _ in 0..96_000 {
        power.advance(200.0, 50.0);
    }
    assert!((power.screen_volts() - idle).abs() < 2.0);
}

/// Harmonics 2 to 10 over the fundamental, for a sine of `volts` into the jack.
fn distortion(volume: f64, volts: f64) -> (f64, f64) {
    const N: usize = 1 << 15;
    let mut amp = Deluxe::new(RATE);
    amp.set(volume, 0.6);
    // 20 cycles in the window.
    let hz = 20.0 * RATE / N as f64;
    let out: Vec<f64> = (0..3 * N)
        .map(|i| amp.advance(volts * sine(i, hz)))
        .collect();
    let mut re = out[2 * N..].to_vec();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let size = |k: usize| 2.0 * re[k].hypot(im[k]) / N as f64;
    let harmonics = (2..=10).map(|n| size(20 * n).powi(2)).sum::<f64>().sqrt();
    (size(20), harmonics / size(20))
}

#[test]
fn louder_is_dirtier() {
    let (quiet, clean) = distortion(0.3, 0.02);
    let (loud, dirty) = distortion(1.0, 0.3);
    assert!(quiet > 0.001 && loud > 3.0 * quiet, "{quiet} {loud}");
    assert!(clean < 0.08, "clean: {clean}");
    assert!(dirty > 0.2, "dirty: {dirty}");
    assert!(loud < 1.6, "the power stage limits: {loud}");
}

#[test]
fn an_idle_amp_is_silent_and_a_slammed_one_stays_finite() {
    let mut rig = Rig::deluxe(48_000.0);
    let idle = (0..4800).fold(0.0_f64, |m, _| m.max(rig.advance().abs()));
    assert!(idle < 1e-3, "{idle}");
    rig.set(0, 1.0);
    rig.set(3, 1e9);
    rig.set(5, 1.0);
    rig.set(2, TONE_SOURCE as f64);
    for _ in 0..24_000 {
        let out = rig.advance();
        assert!(out.is_finite() && out.abs() < 6.0, "{out}");
    }
}

#[test]
fn a_recording_is_played_in_a_loop() {
    let mut rig = Rig::deluxe(48_000.0);
    rig.set(2, 3.0);
    let room = rig.recording(100);
    for (i, x) in room.iter_mut().enumerate() {
        *x = (TAU as f32 * i as f32 / 100.0).sin() * 0.3;
    }
    let out = (0..9600).fold(0.0_f64, |m, _| m.max(rig.advance().abs()));
    assert!(out > 0.01, "{out}");
    assert_eq!(rig.recording(1 << 30).len(), 60 * 48_000);
}

/// The voltages written on Fender's schematic, which allows 20% either way.
#[test]
fn the_bassman_rests_where_its_schematic_says() {
    let amp = Head::new(BASSMAN, RATE);
    close(amp.input.circuit.voltage(4), 150.0, 0.2, "first plate");
    close(amp.tone.circuit.voltage(4), 180.0, 0.2, "second plate");
    close(amp.tone.circuit.voltage(5), 180.0, 0.2, "follower");
    let (a, b) = amp.inverter.plates();
    close(a, 235.0, 0.2, "inverter plate");
    close(b, 230.0, 0.2, "inverter other plate");
    // The sheet says 34, which cannot be squared with its own plate voltages: those mean 3.4 mA
    // through a tail of about 15 kΩ. So this one gets more room.
    close(
        amp.inverter.circuit.voltage(4),
        34.0,
        0.25,
        "inverter cathodes",
    );
    let power = PushPull::new(BASSMAN_POWER, RATE, a, b);
    close(power.supply_volts(), 432.0, 0.05, "B+");
    close(power.screen_volts(), 430.0, 0.05, "screens");
}

/// The size of `hz` in the second half of `out`, which holds a whole number of its cycles.
fn size_at(out: &[f64], hz: f64) -> f64 {
    let tail = &out[out.len() / 2..];
    let (mut re, mut im) = (0.0, 0.0);
    for (i, x) in tail.iter().enumerate() {
        let (s, c) = (TAU * hz * i as f64 / RATE).sin_cos();
        re += x * c;
        im += x * s;
    }
    2.0 * f64::hypot(re, im) / tail.len() as f64
}

fn bassman_gain(knobs: [f64; 5], feedback: bool, hz: f64, volts: f64) -> f64 {
    let mut amp = Head::new(BASSMAN, RATE);
    let [volume, treble, bass, middle, presence] = knobs;
    amp.set(volume, treble, bass, middle, presence);
    amp.set_feedback(feedback);
    let out: Vec<f64> = (0..38_400)
        .map(|i| amp.advance(volts * sine(i, hz)))
        .collect();
    size_at(&out, hz) / volts
}

#[test]
fn each_tone_control_moves_its_own_part_of_the_range() {
    let at =
        |treble, bass, middle, hz| bassman_gain([0.4, treble, bass, middle, 0.3], true, hz, 0.01);
    assert!(at(1.0, 0.5, 0.5, 4000.0) > 2.0 * at(0.0, 0.5, 0.5, 4000.0));
    assert!(at(0.5, 1.0, 0.5, 100.0) > 1.5 * at(0.5, 0.1, 0.5, 100.0));
    assert!(at(0.5, 0.5, 1.0, 600.0) > 1.3 * at(0.5, 0.5, 0.0, 600.0));
}

#[test]
fn feedback_tames_the_gain_and_presence_gives_back_the_highs() {
    let at =
        |feedback, presence, hz| bassman_gain([0.3, 0.5, 0.5, 0.5, presence], feedback, hz, 0.01);
    let (closed, open) = (at(true, 0.0, 1000.0), at(false, 0.0, 1000.0));
    assert!(
        open > 1.3 * closed && open < 8.0 * closed,
        "{open} {closed}"
    );
    assert!(at(true, 1.0, 5000.0) > 1.2 * at(true, 0.0, 5000.0));
}

#[test]
fn a_cranked_bassman_stays_steady() {
    let mut amp = Head::new(BASSMAN, RATE);
    amp.set(1.0, 1.0, 1.0, 1.0, 1.0);
    for i in 0..38_400 {
        let out = amp.advance(0.5 * sine(i, 220.0));
        assert!(out.is_finite() && out.abs() < 2.0, "{i}: {out}");
    }
    // And falls quiet again: the loop does not sing by itself.
    let rest = (0..192_000)
        .map(|_| amp.advance(0.0).abs())
        .skip(180_000)
        .fold(0.0, f64::max);
    assert!(rest < 0.01, "{rest}");
}

#[test]
fn the_tone_stack_dips_in_the_middle() {
    let at = |hz| bassman_gain([0.4, 0.5, 0.5, 0.5, 0.3], true, hz, 0.01);
    let (low, middle, high) = (at(100.0), at(500.0), at(4000.0));
    assert!(middle < low && middle < high, "{low} {middle} {high}");
}

/// Voltages from Rob Robinette's annotated 1959 preamp schematic.
#[test]
fn the_plexi_rests_where_its_schematic_says() {
    let amp = Head::new(PLEXI, RATE);
    close(amp.input.circuit.voltage(4), 200.0, 0.2, "first plate");
    close(amp.tone.circuit.voltage(4), 160.0, 0.2, "second plate");
    close(amp.tone.circuit.voltage(5), 162.0, 0.2, "follower");
    let (a, b) = amp.inverter.plates();
    close(a, 225.0, 0.2, "inverter plate");
    // The sheet has this triode drawing a quarter more than its twin. Two identical model tubes
    // share more evenly, so this one gets more room.
    close(b, 175.0, 0.25, "inverter other plate");
    close(
        amp.inverter.circuit.voltage(4),
        37.5,
        0.2,
        "inverter cathodes",
    );
}

fn harmonics(design: Design, volume: f64, volts: f64) -> (f64, f64) {
    let mut amp = Head::new(design, RATE);
    amp.set(volume, 0.5, 0.5, 0.5, 0.3);
    let out: Vec<f64> = (0..38_400)
        .map(|i| amp.advance(volts * sine(i, 220.0)))
        .collect();
    let first = size_at(&out, 220.0);
    let rest = (2..=10)
        .map(|n| size_at(&out, 220.0 * n as f64).powi(2))
        .sum::<f64>()
        .sqrt();
    (first, rest / first)
}

#[test]
fn the_plexi_breaks_up_long_before_the_others() {
    let [bassman, jtm45, plexi] = [BASSMAN, JTM45, PLEXI].map(|d| harmonics(d, 0.5, 0.1).1);
    assert!(
        plexi > 2.0 * bassman && plexi > 2.0 * jtm45,
        "{bassman} {jtm45} {plexi}"
    );
    // The JTM45's heavier feedback holds it cleaner than the Bassman at this level.
    assert!(jtm45 < bassman, "{bassman} {jtm45}");
}

#[test]
fn a_cranked_british_amp_stays_steady() {
    for design in [JTM45, PLEXI] {
        let mut amp = Head::new(design, RATE);
        amp.set(1.0, 1.0, 1.0, 1.0, 1.0);
        for i in 0..38_400 {
            let out = amp.advance(0.5 * sine(i, 220.0));
            // The speaker's coil and resonance lift the voltage above a resistor's.
            assert!(out.is_finite() && out.abs() < 3.0, "{i}: {out}");
        }
        let rest = (0..192_000)
            .map(|_| amp.advance(0.0).abs())
            .skip(180_000)
            .fold(0.0, f64::max);
        assert!(rest < 0.01, "{rest}");
    }
}

/// The page runs the amp at twice the sound card's rate. A feedback loop can ring there, at any
/// setting, while looking fine at a higher rate.
#[test]
fn no_head_rings_by_itself_at_the_rates_the_page_uses() {
    for (name, design) in [("bassman", BASSMAN), ("jtm45", JTM45), ("plexi", PLEXI)] {
        for rate in [88_200.0, 96_000.0] {
            for [volume, presence] in [[0.2, 0.0], [0.4, 0.3], [0.6, 0.4], [0.6, 1.0], [1.0, 1.0]] {
                let mut amp = Head::new(design, rate);
                amp.set(volume, 0.6, 0.5, 0.5, presence);
                for i in 0..(rate as usize / 10) {
                    amp.advance(0.1 * (TAU * 220.0 * i as f64 / rate).sin());
                }
                let out: Vec<f64> = (0..rate as usize).map(|_| amp.advance(0.0)).collect();
                // The quickest wiggle, after things have had time to settle.
                let step = out[out.len() * 3 / 4..]
                    .windows(2)
                    .fold(0.0_f64, |m, w| m.max((w[1] - w[0]).abs()));
                assert!(
                    step < 1e-3,
                    "{name} at {rate}, volume {volume}, presence {presence}: {step}"
                );
            }
        }
    }
}

/// Ringing under a note would show as a difference from the same amp run far faster.
#[test]
fn the_heads_sound_the_same_at_the_pages_rate_as_at_a_much_higher_one() {
    let play = |design, rate: f64, volume, volts: f64| {
        let mut amp = Head::new(design, rate);
        amp.set(volume, 0.6, 0.5, 0.5, 0.4);
        let out: Vec<f64> = (0..(rate / 5.0) as usize)
            .map(|i| amp.advance(volts * (TAU * 200.0 * i as f64 / rate).sin()))
            .collect();
        // The second half: twenty whole cycles. Harmonics 1, 3 and 5.
        let tail = &out[out.len() / 2..];
        [1.0, 3.0, 5.0].map(|n| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, x) in tail.iter().enumerate() {
                let (s, c) = (TAU * 200.0 * n * i as f64 / rate).sin_cos();
                re += x * c;
                im += x * s;
            }
            2.0 * f64::hypot(re, im) / tail.len() as f64
        })
    };
    for (name, design) in [("bassman", BASSMAN), ("jtm45", JTM45), ("plexi", PLEXI)] {
        for (volume, volts) in [(0.3, 0.05), (0.6, 0.3), (1.0, 0.5)] {
            let (page, fine) = (
                play(design, 96_000.0, volume, volts),
                play(design, 384_000.0, volume, volts),
            );
            for n in 0..3 {
                assert!(
                    (page[n] - fine[n]).abs() < 0.05 * fine[0],
                    "{name} volume {volume}: {page:?} {fine:?}"
                );
            }
        }
    }
}

/// The EL84 figures against its datasheet's usual operating point: 250 V on plate and screen and
/// -7.3 V on the grid give 48 mA to the plate and 5.5 mA to the screen.
#[test]
fn the_el84_matches_its_datasheet_roughly() {
    let (plate, _) = EL84.collect(EL84.emission(-7.3, 250.0), 250.0);
    close(plate, 0.048, 0.25, "plate amps");
    close(EL84.screen(-7.3, 250.0), 0.0055, 0.35, "screen amps");
}

/// Voltages written on the maker's drawings.
#[test]
fn the_chime_amp_rests_where_its_drawings_say() {
    let amp = Chime::new(RATE);
    let v = |c: &dsp::circuit::Circuit, node| c.voltage(node);
    close(v(&amp.input.circuit, 4), 170.0, 0.2, "first plate");
    close(v(&amp.boost.circuit, 4), 180.0, 0.2, "boost plate");
    close(v(&amp.boost.circuit, 5), 180.0, 0.2, "follower");
    let (a, b) = amp.inverter.plates();
    close(a, 230.0, 0.2, "inverter plate");
    close(b, 230.0, 0.2, "inverter other plate");
    close(v(&amp.inverter.circuit, 4), 56.5, 0.2, "inverter cathodes");
    let power = PushPull::new(VOX_POWER, RATE, a, b);
    close(power.cathode_volts(), 10.0, 0.2, "output cathodes");
}

fn chime_gain(treble: f64, bass: f64, cut: f64, hz: f64) -> f64 {
    let mut amp = Chime::new(RATE);
    amp.set(0.4, treble, bass, cut);
    let out: Vec<f64> = (0..38_400)
        .map(|i| amp.advance(0.01 * sine(i, hz)))
        .collect();
    size_at(&out, hz) / 0.01
}

#[test]
fn its_controls_do_what_their_names_say() {
    // Turning treble up mostly takes lows and mids away, so it is the balance that moves.
    let tilt = |treble| chime_gain(treble, 0.5, 0.0, 4000.0) / chime_gain(treble, 0.5, 0.0, 500.0);
    assert!(tilt(0.9) > 2.0 * tilt(0.2), "{} {}", tilt(0.9), tilt(0.2));
    assert!(chime_gain(0.5, 0.9, 0.0, 100.0) > 1.3 * chime_gain(0.5, 0.2, 0.0, 100.0));
    assert!(chime_gain(0.5, 0.5, 1.0, 4000.0) < 0.6 * chime_gain(0.5, 0.5, 0.0, 4000.0));
}

#[test]
fn a_cranked_chime_amp_stays_steady() {
    let mut amp = Chime::new(96_000.0);
    amp.set(1.0, 1.0, 1.0, 0.0);
    for i in 0..19_200 {
        let out = amp.advance(0.5 * sine(i, 220.0));
        // A speaker's resonance and coil lift the voltage above what a plain resistor would see.
        assert!(out.is_finite() && out.abs() < 3.0, "{i}: {out}");
    }
    let out: Vec<f64> = (0..96_000).map(|_| amp.advance(0.0)).collect();
    let rest = out[72_000..].iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!(rest < 0.01, "{rest}");
}

/// A loop that is near to ringing magnifies the smallest difference in what goes in. This needs a
/// rough signal, a plucked string, and the rate the page runs the amps at.
#[test]
fn a_hair_of_difference_going_in_stays_a_hair_coming_out() {
    let mut string = Guitar::new(48_000.0);
    string.note_on(52, 0.8);
    let dry: Vec<f64> = (0..2048).map(|_| 0.5 * string.advance()).collect();
    for (name, design) in [("bassman", BASSMAN), ("jtm45", JTM45), ("plexi", PLEXI)] {
        let (mut one, mut two) = (Head::new(design, 96_000.0), Head::new(design, 96_000.0));
        let apart = dry.iter().flat_map(|&v| [v, v]).fold(0.0_f64, |m, v| {
            m.max((one.advance(v) - two.advance(v * (1.0 + 1e-9))).abs())
        });
        assert!(apart < 1e-4, "{name}: {apart}");
    }
}
