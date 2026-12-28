use dsp::acid::{Acid, FIRST_STEP, STEPS, Step};
use dsp::instrument::{Instrument, frequency};

const RATE: f64 = 48_000.0;
/// At 120 beats a minute a sixteenth note is 6000 samples.
const STEP: usize = 6000;

fn acid(steps: &[u16]) -> Acid {
    let mut acid = Acid::new(RATE);
    acid.set(1, 120.0);
    for (i, &code) in steps.iter().enumerate() {
        acid.set(FIRST_STEP + i, f64::from(code));
    }
    acid
}

fn play(acid: &mut Acid, samples: usize) -> f64 {
    (0..samples).fold(0.0, |peak, _| peak.max(acid.advance().abs()))
}

#[test]
fn a_step_is_a_note_and_two_flags() {
    let step = Step::from_code(36 + 128 + 256);
    assert_eq!(
        step,
        Step {
            note: 36,
            accent: true,
            slide: true
        }
    );
    assert_eq!(Step::from_code(0), Step::default());
}

#[test]
fn notes_and_rests_fall_on_the_beat() {
    let mut acid = acid(&[36, 0, 48]);
    assert!(play(&mut acid, STEP) > 0.05);
    play(&mut acid, STEP / 2);
    assert!(
        play(&mut acid, STEP / 2) < 1e-3,
        "the second step is a rest"
    );
    play(&mut acid, STEP / 4);
    assert_eq!(acid.pitch(), frequency(48));
}

#[test]
fn the_pattern_repeats_every_sixteen_steps() {
    let mut acid = acid(&[36]);
    play(&mut acid, STEPS * STEP);
    assert!(play(&mut acid, STEP / 2) > 0.05);
}

#[test]
fn a_slide_glides_without_striking_again() {
    let mut slid = acid(&[36 + 256, 48]);
    play(&mut slid, STEP);
    let before = slid.envelope();
    play(&mut slid, 200);
    assert!(slid.envelope() < before, "no new strike");
    assert!(slid.pitch() > frequency(36) && slid.pitch() < frequency(48));
    let mut plain = acid(&[36, 48]);
    play(&mut plain, STEP + 200);
    assert!(plain.envelope() > before);
    assert_eq!(plain.pitch(), frequency(48));
}

#[test]
fn accents_are_louder() {
    let soft = play(&mut acid(&[36]), STEP);
    let hard = play(&mut acid(&[36 + 128]), STEP);
    assert!(hard > 1.2 * soft, "{soft} {hard}");
}

#[test]
fn stopping_silences_and_bad_values_do_nothing() {
    let mut acid = acid(&[36, 36]);
    acid.set(FIRST_STEP + STEPS, 40.0);
    acid.set(FIRST_STEP, f64::NAN);
    assert!(play(&mut acid, STEP) > 0.05);
    acid.set(0, 0.0);
    play(&mut acid, STEP);
    assert!(play(&mut acid, STEP) < 1e-3);
}
