//! What the orchestra plays. The tunes are old and out of copyright, by Edvard Grieg, Modest
//! Mussorgsky and Johann Pachelbel, and one is made up here; the arrangements were all made for
//! these pages.
//!
//! A line is text: a note is its name and octave, `C#4`, and lasts one unit; `C#4:2` lasts two;
//! `[C3,E3]` is both at once; `r` is a rest; `@0.5` says how hard to play from there on. Bar lines
//! `|` are only for the reader.

pub struct Part {
    /// As the pages' lists number them.
    pub instrument: usize,
    pub players: usize,
    /// -1 is left, 1 is right.
    pub pan: f64,
    /// Semitones added to what is written.
    pub up: i8,
    /// One phrase after another.
    pub line: &'static [&'static str],
}

pub struct Piece {
    /// Units a minute at the start and at the end; between them the speed changes evenly.
    pub speed: (f64, f64),
    /// The share of its length each note is held: short for crisp playing.
    pub hold: f64,
    /// A few players are turned up, and a full stage down.
    pub level: f64,
    pub parts: &'static [Part],
}

const fn part(
    instrument: usize,
    players: usize,
    pan: f64,
    up: i8,
    line: &'static [&'static str],
) -> Part {
    Part {
        instrument,
        players,
        pan,
        up,
        line,
    }
}

const PICCOLO: usize = 0;
const FLUTE: usize = 1;
const OBOE: usize = 2;
const COR: usize = 3;
const CLARINET: usize = 4;
const BASS_CLARINET: usize = 5;
const BASSOON: usize = 6;
const CONTRABASSOON: usize = 7;
const HORN: usize = 8;
const TRUMPET: usize = 9;
const TROMBONE: usize = 10;
const TUBA: usize = 11;
const VIOLIN: usize = 12;
const VIOLA: usize = 13;
const CELLO: usize = 14;
const BASS: usize = 15;
const HARP: usize = 16;
const TIMPANI: usize = 17;
const SNARE: usize = 18;
const BASS_DRUM: usize = 19;
const CYMBAL: usize = 20;
const TAMTAM: usize = 21;
const TRIANGLE: usize = 22;
const GLOCKENSPIEL: usize = 24;
const XYLOPHONE: usize = 25;
const MARIMBA: usize = 26;
const BELLS: usize = 28;
const CELLO_PLUCKED: usize = 30;
const BASS_PLUCKED: usize = 31;

// Grieg, "Morning Mood" from Peer Gynt: bars of six eighths.
const MORNING: &str = "B5 G#5 F#5 E5 F#5 G#5 | B5 G#5 F#5 E5 F#5:0.5 G#5:0.5 F#5:0.5 G#5:0.5 \
                       | B5 G#5 B5 C#6 G#5 C#6 | B5 G#5 F#5 E5:3 |";
const REST4: &str = "r:24";
const MORNING_END: &str = "E5:12";
const PAD_HIGH: &str = "G#4:6 | G#4:6 | G#4:3 G#4:3 | F#4:3 G#4:3 |";
const PAD_MID: &str = "B3:6 | B3:6 | B3:3 E4:3 | D#4:3 B3:3 |";
const PAD_LOW: &str = "E3:6 | E3:6 | E3:3 C#3:3 | B2:3 E3:3 |";
const PAD_END: &str = "G#4:12";
const PAD_END_LOW: &str = "E3:12";

// Mussorgsky, "Promenade" from Pictures at an Exhibition: quarters, bars of five and six.
const WALK: &str = "G4 F4 A#4 C5:0.5 F5:0.5 D5 | C5:0.5 F5:0.5 D5 A#4 C5 G4 F4 |";
const REST_WALK: &str = "r:11";
const WALK_TWO: &str = "D#4 D4 D4 F4:0.5 C5:0.5 A#4 | A4:0.5 C5:0.5 A#4 G4 F4 D#4 D4 |";
const WALK_THREE: &str = "A#3 A#3 G3 A3:0.5 A3:0.5 F3 | F3:0.5 A3:0.5 F3 D3 C4 A#3 A#3 |";
const WALK_BASS: &str = "D#2 A#1 G2 F2:0.5 F2:0.5 A#1 | F2:0.5 F2:0.5 A#1 G2 F2 D#2 A#1 |";

// Pachelbel's Canon: quarters, eight notes of two to a turn.
const GROUND: &str = "D3:2 A2:2 B2:2 F#2:2 | G2:2 D2:2 G2:2 A2:2 |";
const CANON_A: &str = "F#5:2 E5:2 D5:2 C#5:2 | B4:2 A4:2 B4:2 C#5:2 |";
const CANON_B: &str = "D5:2 C#5:2 B4:2 A4:2 | G4:2 F#4:2 G4:2 E4:2 |";
const CANON_C: &str = "D4 F#4 A4 G4 F#4 D4 F#4 E4 | D4 B3 D4 A4 G4 B4 A4 G4 |";
const TURN: &str = "r:16";
const CANON_END: &str = "D4:8";
const GROUND_END: &str = "D2:8";
const HARP_TURN: &str = "D3 A3 C#3 A3 B2 F#3 A2 F#3 | G2 D3 F#2 D3 G2 D3 A2 E3 |";

// A piece of the pages' own for the percussion: eighths, bars of eight.
const DRUM_SNARE: &str = "C4 C4:0.5 C4:0.5 C4 C4 C4 C4:0.5 C4:0.5 C4 C4 |";
const DRUM_BASS: &str = "@0.8 C4:4 @0.5 C4:4 |";
const DRUM_TIMPANI: &str = "A2:2 r:2 E3:2 r E3 | A2:2 r:2 E3 E3 A2:2 |";
const DRUM_MARIMBA: &str = "A3 E4 A4 E4 C4 E4 A4 E4 | G3 D4 G4 D4 B3 D4 G4 D4 |";
const DRUM_XYLOPHONE: &str = "A5 r C6 B5 A5 E5 G5 A5 | B5 r D6 C6 B5 G5 A5:2 |";
const DRUM_GLOCKENSPIEL: &str = "r:6 A6 E6 | r:6 B6 G6 |";
const DRUM_TRIANGLE: &str = "r:2 C4 r:3 C4 r |";
const BAR2: &str = "r:16";
const DRUM_END: &str = "@1 A2:8";
const DRUM_HIT: &str = "@1 C4:8";

// Grieg, "In the Hall of the Mountain King" from Peer Gynt: eighths, bars of eight.
const KING_A: &str = "B3 C#4 D4 E4 F#4 D4 F#4:2 | F4 C#4 F4:2 E4 C4 E4:2 \
                      | B3 C#4 D4 E4 F#4 D4 F#4 B4 | A4 F#4 D4 F#4 A4:4 |";
const KING_B: &str = "F#4 G#4 A#4 B4 C#5 A#4 C#5:2 | D5 A#4 D5:2 C#5 A#4 C#5:2 \
                      | F#4 G#4 A#4 B4 C#5 A#4 C#5:2 | D5 A#4 D5:2 C#5:4 |";
const STEP_A: &str = "B1:2 F#2:2 B1:2 F#2:2 | C#2:2 G#2:2 C2:2 G2:2 \
                      | B1:2 F#2:2 B1:2 F#2:2 | D2:2 A2:2 D2:2 A2:2 |";
const STEP_B: &str = "F#1:2 C#2:2 F#1:2 C#2:2 | A#1:2 F#2:2 F#1:2 C#2:2 \
                      | F#1:2 C#2:2 F#1:2 C#2:2 | A#1:2 F#2:2 F#1:2 C#2:2 |";
const CHORDS_A: &str = "r:2 [B3,D4,F#4] r r:2 [B3,D4,F#4] r | r:2 [C#4,F4,G#4] r r:2 [C4,E4,G4] r \
                        | r:2 [B3,D4,F#4] r r:2 [B3,D4,F#4] r | r:2 [A3,D4,F#4] r r:2 [A3,D4,F#4] r |";
const CHORDS_B: &str = "r:2 [A#3,C#4,F#4] r r:2 [A#3,C#4,F#4] r | r:2 [A#3,D4,F#4] r r:2 [A#3,C#4,F#4] r \
                        | r:2 [A#3,C#4,F#4] r r:2 [A#3,C#4,F#4] r | r:2 [A#3,D4,F#4] r r:2 [A#3,C#4,F#4] r |";
const REST32: &str = "r:32";
const BEAT: &str = "B2:2 F#2:2 B2:2 F#2:2 | C#3:2 C#3:2 C3:2 C3:2 \
                    | B2:2 F#2:2 B2:2 F#2:2 | D3:2 A2:2 D3:2 A2:2 |";
const BEAT_B: &str = "F#2:2 C#3:2 F#2:2 C#3:2 | F#2:2 C#3:2 F#2:2 C#3:2 \
                      | F#2:2 C#3:2 F#2:2 C#3:2 | F#2:2 C#3:2 F#2 F#2 F#2 F#2 |";
const OFFBEAT: &str =
    "r:2 C4:2 r:2 C4 C4 | r:2 C4:2 r:2 C4 C4 | r:2 C4:2 r:2 C4 C4 | r:2 C4:2 C4 C4 C4 C4 |";
const CRASH: &str = "C4:8 | r:8 | C4:8 | r:8 |";
const DOWNBEAT: &str = "C4:4 C4:4 | C4:4 C4:4 | C4:4 C4:4 | C4:4 C4:4 |";
// The end: blows with gaps between, and a roll into the last.
const BLOWS: &str = "[B3,D4,F#4,B4]:1 r:3 [B3,D4,F#4,B4]:1 r:3 | [F#3,A#3,C#4,F#4]:1 r:3 [B3,D4,F#4,B4]:1 r:3 \
                     | r:8 | [B3,D4,F#4,B4]:8 |";
const BLOWS_LOW: &str = "B1 r:3 B1 r:3 | F#1 r:3 B1 r:3 | r:8 | B1:8 |";
const ROLL: &str = "B2 r:3 B2 r:3 | F#2 r:3 B2 r:3 | \
                    @0.4 B2:0.5 B2:0.5 B2:0.5 B2:0.5 @0.55 B2:0.5 B2:0.5 B2:0.5 B2:0.5 \
                    @0.7 B2:0.5 B2:0.5 B2:0.5 B2:0.5 @0.85 B2:0.5 B2:0.5 B2:0.5 B2:0.5 | @1 B2:8 |";
const FINAL: &str = "C4 r:3 C4 r:3 | C4 r:3 C4 r:3 | r:8 | @1 C4:8 |";

// ANCHOR: woodwinds
const WOODWINDS: &[Part] = &[
    // The flute sings, the oboe answers, and then both.
    part(
        FLUTE,
        1,
        -0.2,
        0,
        &["@0.7", MORNING, REST4, "@0.85", MORNING, MORNING_END],
    ),
    part(
        OBOE,
        1,
        0.15,
        0,
        &[REST4, "@0.7", MORNING, "@0.7", MORNING, "G#5:12"],
    ),
    part(
        CLARINET,
        1,
        -0.4,
        0,
        &[
            "@0.35", PAD_HIGH, PAD_HIGH, "@0.45", PAD_HIGH, "@0.4", PAD_END,
        ],
    ),
    part(
        CLARINET,
        1,
        -0.25,
        0,
        &["@0.35", PAD_MID, PAD_MID, "@0.45", PAD_MID, "@0.4 B3:12"],
    ),
    part(
        BASSOON,
        1,
        0.4,
        0,
        &[
            "@0.4",
            PAD_LOW,
            PAD_LOW,
            "@0.5",
            PAD_LOW,
            "@0.4",
            PAD_END_LOW,
        ],
    ),
];
// ANCHOR_END: woodwinds

const BRASS: &[Part] = &[
    // One trumpet walks in, and the others answer.
    part(
        TRUMPET,
        1,
        0.1,
        0,
        &["@0.75", WALK, "@0.7", WALK, WALK, "@0.9", WALK, "D5:6"],
    ),
    part(
        HORN,
        2,
        -0.45,
        0,
        &[
            REST_WALK, "@0.65", WALK_TWO, REST_WALK, "@0.8", WALK_TWO, "F4:6",
        ],
    ),
    part(
        TROMBONE,
        1,
        0.35,
        0,
        &[
            REST_WALK, "@0.6", WALK_THREE, REST_WALK, "@0.75", WALK_THREE, "A#3:6",
        ],
    ),
    part(
        TUBA,
        1,
        0.55,
        0,
        &[
            REST_WALK, "@0.6", WALK_BASS, REST_WALK, "@0.75", WALK_BASS, "A#1:6",
        ],
    ),
];

const STRINGS: &[Part] = &[
    // The same line, entering a turn apart, over eight notes that go round.
    part(
        VIOLIN,
        5,
        -0.6,
        0,
        &["@0.55", TURN, CANON_A, CANON_B, CANON_C, CANON_A, "F#4:8"],
    ),
    part(
        VIOLIN,
        5,
        -0.25,
        0,
        &["@0.5", TURN, TURN, CANON_A, CANON_B, CANON_C, "A4:8"],
    ),
    part(
        VIOLA,
        4,
        0.25,
        0,
        &["@0.5", TURN, TURN, TURN, CANON_A, CANON_B, CANON_END],
    ),
    part(
        CELLO,
        4,
        0.45,
        0,
        &["@0.55", GROUND, GROUND, GROUND, GROUND, GROUND, "D3:8"],
    ),
    part(
        BASS,
        3,
        0.6,
        0,
        &["@0.4", TURN, GROUND, GROUND, GROUND, GROUND, GROUND_END],
    ),
    part(
        HARP,
        1,
        -0.7,
        0,
        &[
            "@0.4",
            TURN,
            HARP_TURN,
            HARP_TURN,
            HARP_TURN,
            HARP_TURN,
            "[D3,A3,D4,F#4]:8",
        ],
    ),
];

const PERCUSSION: &[Part] = &[
    // The players come in one by one.
    part(
        TIMPANI,
        1,
        -0.2,
        0,
        &[
            "@0.6",
            DRUM_TIMPANI,
            DRUM_TIMPANI,
            DRUM_TIMPANI,
            DRUM_TIMPANI,
            DRUM_END,
        ],
    ),
    part(
        MARIMBA,
        1,
        -0.5,
        0,
        &[
            BAR2,
            "@0.6",
            DRUM_MARIMBA,
            DRUM_MARIMBA,
            DRUM_MARIMBA,
            "@1 A3:8",
        ],
    ),
    part(
        SNARE,
        1,
        0.15,
        0,
        &[
            BAR2, "@0.35", DRUM_SNARE, DRUM_SNARE, "@0.55", DRUM_SNARE, DRUM_SNARE, "@0.7",
            DRUM_SNARE, DRUM_SNARE, DRUM_HIT,
        ],
    ),
    part(
        BASS_DRUM,
        1,
        0.4,
        0,
        &[
            BAR2, DRUM_BASS, DRUM_BASS, DRUM_BASS, DRUM_BASS, DRUM_BASS, DRUM_BASS, DRUM_HIT,
        ],
    ),
    part(
        XYLOPHONE,
        1,
        0.5,
        0,
        &[
            BAR2,
            BAR2,
            "@0.7",
            DRUM_XYLOPHONE,
            DRUM_XYLOPHONE,
            "@1 A5:8",
        ],
    ),
    part(
        GLOCKENSPIEL,
        1,
        -0.7,
        0,
        &[BAR2, BAR2, BAR2, "@0.5", DRUM_GLOCKENSPIEL, "@0.8 A6:8"],
    ),
    part(
        TRIANGLE,
        1,
        0.65,
        0,
        &[
            BAR2,
            BAR2,
            "@0.4",
            DRUM_TRIANGLE,
            DRUM_TRIANGLE,
            DRUM_TRIANGLE,
            DRUM_TRIANGLE,
            DRUM_HIT,
        ],
    ),
    part(CYMBAL, 1, 0.3, 0, &[BAR2, BAR2, BAR2, BAR2, DRUM_HIT]),
    part(BELLS, 1, -0.1, 0, &[BAR2, BAR2, BAR2, BAR2, "@0.8 A4:8"]),
];

// ANCHOR: king
/// The whole orchestra. The tune goes round seven times, each louder, higher and fuller than the
/// last, and faster all the way.
const KING: &[Part] = &[
    // Bassoons first, low and quiet, over plucked cellos and basses.
    part(
        BASSOON,
        1,
        0.2,
        -12,
        &[
            "@0.5", KING_A, REST32, KING_B, "@0.55", KING_A, "@0.75", KING_A, KING_B, "@0.9",
            KING_A, BLOWS_LOW,
        ],
    ),
    part(
        BASS_PLUCKED,
        1,
        0.65,
        0,
        &[
            "@0.6", STEP_A, STEP_A, STEP_B, STEP_A, "@0.75", STEP_A, STEP_B, "@0.9", STEP_A,
        ],
    ),
    part(
        CELLO_PLUCKED,
        1,
        0.45,
        12,
        &[
            "@0.5", STEP_A, STEP_A, STEP_B, STEP_A, "@0.7", STEP_A, STEP_B, "@0.85", STEP_A,
        ],
    ),
    // Then clarinets, then oboes with the second half of the tune.
    part(
        CLARINET,
        1,
        -0.25,
        0,
        &[
            REST32, "@0.55", KING_A, REST32, REST32, "@0.7", KING_A, KING_B, "@0.85", KING_A, BLOWS,
        ],
    ),
    part(
        OBOE,
        1,
        0.05,
        0,
        &[
            REST32, REST32, "@0.65", KING_B, REST32, "@0.7", KING_A, "@0.8", KING_B, "@0.9", KING_A,
        ],
    ),
    part(COR, 1, 0.15, -12, &[REST32, REST32, "@0.55", KING_B]),
    part(
        BASS_CLARINET,
        1,
        0.1,
        -24,
        &[REST32, REST32, REST32, "@0.5", KING_A, "@0.65", KING_A],
    ),
    part(
        VIOLA,
        4,
        0.3,
        0,
        &[
            REST32, "@0.4", CHORDS_A, CHORDS_B, CHORDS_A, "@0.6", CHORDS_A, CHORDS_B, "@0.75",
            CHORDS_A,
        ],
    ),
    // The violins take the tune an octave up, and the flutes join them.
    part(
        VIOLIN,
        5,
        -0.6,
        12,
        &[
            REST32, REST32, REST32, REST32, "@0.7", KING_A, "@0.85", KING_B, "@1", KING_A, BLOWS,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.35,
        0,
        &[
            REST32, REST32, REST32, "@0.45", KING_A, "@0.7", KING_A, "@0.85", KING_B, "@1", KING_A,
            BLOWS,
        ],
    ),
    part(
        FLUTE,
        1,
        -0.15,
        12,
        &[
            REST32, REST32, REST32, REST32, "@0.6", KING_A, "@0.8", KING_B, "@1", KING_A, BLOWS,
        ],
    ),
    part(
        PICCOLO,
        1,
        -0.05,
        24,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.7", KING_B, "@0.9", KING_A,
        ],
    ),
    part(
        CELLO,
        4,
        0.5,
        -12,
        &[
            REST32, REST32, REST32, REST32, "@0.7", KING_A, "@0.85", KING_B, "@1", KING_A, BLOWS,
        ],
    ),
    part(
        BASS,
        3,
        0.65,
        0,
        &[
            REST32, REST32, REST32, REST32, "@0.6", STEP_A, "@0.75", STEP_B, "@0.9", STEP_A,
            BLOWS_LOW,
        ],
    ),
    part(
        CONTRABASSOON,
        1,
        0.35,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.7", STEP_B, "@0.85", STEP_A, BLOWS_LOW,
        ],
    ),
    // The brass last.
    part(
        HORN,
        2,
        -0.4,
        0,
        &[
            REST32, REST32, REST32, REST32, "@0.55", CHORDS_A, "@0.7", CHORDS_B, "@0.85", CHORDS_A,
            BLOWS,
        ],
    ),
    part(
        TRUMPET,
        2,
        0.15,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.6", CHORDS_B, "@0.9", KING_A, BLOWS,
        ],
    ),
    part(
        TROMBONE,
        2,
        0.35,
        -12,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.65", CHORDS_B, "@0.85", CHORDS_A, BLOWS,
        ],
    ),
    part(
        TUBA,
        1,
        0.5,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.7", STEP_B, "@0.9", STEP_A, BLOWS_LOW,
        ],
    ),
    part(
        TIMPANI,
        1,
        -0.15,
        0,
        &[
            REST32, REST32, REST32, REST32, "@0.45", BEAT, "@0.65", BEAT_B, "@0.85", BEAT, ROLL,
        ],
    ),
    part(
        BASS_DRUM,
        1,
        0.3,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.6", DOWNBEAT, "@0.85", DOWNBEAT, FINAL,
        ],
    ),
    part(
        SNARE,
        1,
        0.1,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.45", OFFBEAT, "@0.7", OFFBEAT, FINAL,
        ],
    ),
    part(
        CYMBAL,
        1,
        0.25,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, REST32, "@0.8", CRASH, FINAL,
        ],
    ),
    part(
        TRIANGLE,
        1,
        -0.5,
        0,
        &[
            REST32, REST32, REST32, REST32, REST32, "@0.4", OFFBEAT, OFFBEAT,
        ],
    ),
    part(
        TAMTAM,
        1,
        0.45,
        0,
        &[
            REST32,
            REST32,
            REST32,
            REST32,
            REST32,
            REST32,
            REST32,
            "r:24 @0.9 C4:8",
        ],
    ),
];
// ANCHOR_END: king

/// Numbered from 1 in the pages' lists.
pub const PIECES: [Piece; 5] = [
    Piece {
        speed: (150.0, 150.0),
        hold: 0.98,
        level: 1.8,
        parts: WOODWINDS,
    },
    Piece {
        speed: (88.0, 88.0),
        hold: 0.97,
        level: 1.5,
        parts: BRASS,
    },
    Piece {
        speed: (68.0, 68.0),
        hold: 0.99,
        level: 1.8,
        parts: STRINGS,
    },
    Piece {
        speed: (224.0, 224.0),
        hold: 0.9,
        level: 1.6,
        parts: PERCUSSION,
    },
    Piece {
        speed: (200.0, 390.0),
        hold: 0.8,
        level: 0.75,
        parts: KING,
    },
];
