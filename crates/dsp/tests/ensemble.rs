use dsp::instrument::Instrument;
use dsp::orchestra::ensemble::{self as band, Ensemble, PIECES, read};

const RATE: f64 = 48_000.0;

#[test]
fn a_line_of_text_is_read() {
    let (notes, long) = read(&["@0.5 C4 | r:2 [E4,G4]:0.5", "C#5"], 12).unwrap();
    let got: Vec<_> = notes.iter().map(|n| (n.at, n.long, n.midi)).collect();
    assert_eq!(
        got,
        [
            (0.0, 1.0, 72),
            (3.0, 0.5, 76),
            (3.0, 0.5, 79),
            (3.5, 1.0, 85)
        ]
    );
    assert_eq!(long, 4.5);
    assert!(notes.iter().all(|n| n.force == 0.5));
    assert!(read(&["H4"], 0).is_none() && read(&["C4:x"], 0).is_none());
}

#[test]
fn every_part_of_a_piece_lasts_as_long_as_the_others_or_stops_at_a_join() {
    for (number, piece) in PIECES.iter().enumerate() {
        let lengths: Vec<f64> = piece
            .parts
            .iter()
            .map(|part| read(part.line, part.up).expect("a line that reads").1)
            .collect();
        let whole = lengths.iter().fold(0.0_f64, |a, &b| a.max(b));
        // A part may fall silent early, but only where a phrase of the piece ends.
        let phrase = [12.0, 1.0, 8.0, 8.0, 32.0, 8.0, 8.0, 8.0][number];
        for (part, long) in piece.parts.iter().zip(&lengths) {
            let off = (long / phrase - (long / phrase).round()).abs();
            assert!(off < 1e-9, "piece {number}, {}: {long}", part.instrument);
        }
        let full = lengths.iter().filter(|&&l| l == whole).count();
        assert!(
            2 * full > lengths.len(),
            "piece {number}: {lengths:?} of {whole}"
        );
    }
}

#[test]
fn every_piece_plays_within_bounds_and_stops_when_told() {
    for number in 1..=PIECES.len() {
        let mut o = Ensemble::new(RATE);
        o.set(band::PIECE, number as f64);
        let mut peak = 0.0_f64;
        for _ in 0..(6.0 * RATE) as usize {
            let (l, r) = o.advance_stereo();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.05 && peak < 2.0, "piece {number}: {peak}");
        assert!(o.stage().iter().any(|&l| l > 0.0));
        o.set(band::PIECE, 0.0);
        for _ in 0..(30.0 * RATE) as usize {
            o.advance_stereo();
        }
        let (l, r) = o.advance_stereo();
        assert!(l.abs() < 2e-3 && r.abs() < 2e-3, "piece {number}: {l} {r}");
    }
}

#[test]
fn a_family_can_be_silenced() {
    let mut o = Ensemble::new(RATE);
    o.set(band::PIECE, 2.0);
    // The second piece is for brass alone.
    o.set(band::FAMILIES + 1, 0.0);
    let loud = (0..96_000).map(|_| o.advance_stereo().0.abs());
    assert!(loud.fold(0.0, f64::max) < 1e-6);
}

#[test]
fn a_hall_rings_for_longer_than_a_room() {
    // A second after the players stop, what is left is the walls'.
    let tail = |room: f64| {
        let mut o = Ensemble::new(RATE);
        o.set(band::ROOM, room);
        o.set(band::PIECE, 2.0);
        for _ in 0..(3.0 * RATE) as usize {
            o.advance_stereo();
        }
        o.set(band::PIECE, 0.0);
        for _ in 0..(1.0 * RATE) as usize {
            o.advance_stereo();
        }
        (0..4800).fold(0.0_f64, |p, _| p.max(o.advance_stereo().0.abs()))
    };
    let (small, large) = (tail(0.0), tail(1.0));
    assert!(large > 5.0 * small, "{small} and {large}");
}
