use dsp::chain::*;
use dsp::game::{Hint, TARGETS, judge, render, settings, start};

/// Lower than in the browser, to keep the test quick.
const RATE: f64 = 24_000.0;

#[test]
fn every_target_can_be_matched_and_is_not_matched_at_the_start() {
    for (n, target) in TARGETS.iter().enumerate() {
        let right = settings(target);
        let sound = render(target, &right, RATE);
        let exact = judge(&sound, &render(target, &right, RATE), RATE);
        assert!(
            exact.score > 99.9 && exact.hint == Hint::Close,
            "{n}: {exact:?}"
        );
        // The right instrument, and nothing else done.
        let mut untouched = start();
        untouched[SOURCE] = right[SOURCE];
        let verdict = judge(&sound, &render(target, &untouched, RATE), RATE);
        assert!(verdict.score < 80.0, "{n}: {verdict:?}");
    }
}

#[test]
fn nearer_scores_higher_and_the_hint_points_the_right_way() {
    let target = &TARGETS[1];
    let right = settings(target);
    let sound = render(target, &right, RATE);
    let with = |control: usize, value: f64| {
        let mut mine = right;
        mine[control] = value;
        judge(&sound, &render(target, &mine, RATE), RATE)
    };
    let near = with(VOLUME, right[VOLUME] - 0.05);
    let far = with(VOLUME, right[VOLUME] - 0.4);
    assert!(near.score > far.score + 10.0, "{near:?} {far:?}");
    // Treble all the way up.
    assert_eq!(with(TREBLE, 1.0).hint, Hint::TooBright);
}
