//! What the orchestra plays. The tunes are old and out of copyright, by Edvard Grieg, Modest
//! Mussorgsky, Johann Pachelbel, Ludwig van Beethoven, Antonin Dvorak and Jacques Offenbach, and one is made up here; the arrangements were all made for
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
// The ending: three hard blows to a bar, then single ones, going between the home chord and the
// one that leads to it. A player takes one or two notes of a chord, numbered from the bottom, so
// that there are few enough notes for all of them to start together.
const HAMMER_1: &str =
    "B3 r B3 r B3 r r:2 | F#3 r F#3 r F#3 r r:2 | B3 r B3 r B3 r r:2 | F#3 r F#3 r F#3 r r:2 |";
const BLOWS_1: &str = "B3:1 r:3 B3:1 r:3 | F#3:1 r:3 B3:1 r:3 | r:8 | B3:8 |";
const HAMMER_2: &str =
    "D4 r D4 r D4 r r:2 | A#3 r A#3 r A#3 r r:2 | D4 r D4 r D4 r r:2 | A#3 r A#3 r A#3 r r:2 |";
const BLOWS_2: &str = "D4:1 r:3 D4:1 r:3 | A#3:1 r:3 D4:1 r:3 | r:8 | D4:8 |";
const HAMMER_3: &str = "F#4 r F#4 r F#4 r r:2 | C#4 r C#4 r C#4 r r:2 | F#4 r F#4 r F#4 r r:2 | C#4 r C#4 r C#4 r r:2 |";
const BLOWS_3: &str = "F#4:1 r:3 F#4:1 r:3 | C#4:1 r:3 F#4:1 r:3 | r:8 | F#4:8 |";
const HAMMER_4: &str =
    "B4 r B4 r B4 r r:2 | F#4 r F#4 r F#4 r r:2 | B4 r B4 r B4 r r:2 | F#4 r F#4 r F#4 r r:2 |";
const BLOWS_4: &str = "B4:1 r:3 B4:1 r:3 | F#4:1 r:3 B4:1 r:3 | r:8 | B4:8 |";
const HAMMER_12: &str = "[B3,D4] r [B3,D4] r [B3,D4] r r:2 | [F#3,A#3] r [F#3,A#3] r [F#3,A#3] r r:2 | [B3,D4] r [B3,D4] r [B3,D4] r r:2 | [F#3,A#3] r [F#3,A#3] r [F#3,A#3] r r:2 |";
const BLOWS_12: &str =
    "[B3,D4]:1 r:3 [B3,D4]:1 r:3 | [F#3,A#3]:1 r:3 [B3,D4]:1 r:3 | r:8 | [B3,D4]:8 |";
const HAMMER_34: &str = "[F#4,B4] r [F#4,B4] r [F#4,B4] r r:2 | [C#4,F#4] r [C#4,F#4] r [C#4,F#4] r r:2 | [F#4,B4] r [F#4,B4] r [F#4,B4] r r:2 | [C#4,F#4] r [C#4,F#4] r [C#4,F#4] r r:2 |";
const BLOWS_34: &str =
    "[F#4,B4]:1 r:3 [F#4,B4]:1 r:3 | [C#4,F#4]:1 r:3 [F#4,B4]:1 r:3 | r:8 | [F#4,B4]:8 |";
const HAMMER_13: &str = "[B3,F#4] r [B3,F#4] r [B3,F#4] r r:2 | [F#3,C#4] r [F#3,C#4] r [F#3,C#4] r r:2 | [B3,F#4] r [B3,F#4] r [B3,F#4] r r:2 | [F#3,C#4] r [F#3,C#4] r [F#3,C#4] r r:2 |";
const BLOWS_13: &str =
    "[B3,F#4]:1 r:3 [B3,F#4]:1 r:3 | [F#3,C#4]:1 r:3 [B3,F#4]:1 r:3 | r:8 | [B3,F#4]:8 |";
const HAMMER_LOW: &str =
    "B1 r B1 r B1 r r:2 | F#1 r F#1 r F#1 r r:2 | B1 r B1 r B1 r r:2 | F#1 r F#1 r F#1 r r:2 |";
const HAMMER_TIMPANI: &str =
    "B2 r B2 r B2 r r:2 | F#2 r F#2 r F#2 r r:2 | B2 r B2 r B2 r r:2 | F#2 r F#2 r F#2 r r:2 |";
const HAMMER_KIT: &str =
    "C4 r C4 r C4 r r:2 | C4 r C4 r C4 r r:2 | C4 r C4 r C4 r r:2 | C4 r C4 r C4 r r:2 |";
const REST_VERSE: &str = "r:192";
const GONG: &str = "r:24 @0.9 C4:8";
const BEAT: &str = "B2:2 F#2:2 B2:2 F#2:2 | C#3:2 C#3:2 C3:2 C3:2 \
                    | B2:2 F#2:2 B2:2 F#2:2 | D3:2 A2:2 D3:2 A2:2 |";
const BEAT_B: &str = "F#2:2 C#3:2 F#2:2 C#3:2 | F#2:2 C#3:2 F#2:2 C#3:2 \
                      | F#2:2 C#3:2 F#2:2 C#3:2 | F#2:2 C#3:2 F#2 F#2 F#2 F#2 |";
const OFFBEAT: &str =
    "r:2 C4:2 r:2 C4 C4 | r:2 C4:2 r:2 C4 C4 | r:2 C4:2 r:2 C4 C4 | r:2 C4:2 C4 C4 C4 C4 |";
const CRASH: &str = "C4:8 | r:8 | C4:8 | r:8 |";
const DOWNBEAT: &str = "C4:4 C4:4 | C4:4 C4:4 | C4:4 C4:4 | C4:4 C4:4 |";
// The end: blows with gaps between, and a roll into the last.
const BLOWS_LOW: &str = "B1 r:3 B1 r:3 | F#1 r:3 B1 r:3 | r:8 | B1:8 |";
const ROLL: &str = "B2 r:3 B2 r:3 | F#2 r:3 B2 r:3 | \
                    @0.4 B2:0.5 B2:0.5 B2:0.5 B2:0.5 @0.55 B2:0.5 B2:0.5 B2:0.5 B2:0.5 \
                    @0.7 B2:0.5 B2:0.5 B2:0.5 B2:0.5 @0.85 B2:0.5 B2:0.5 B2:0.5 B2:0.5 | @1 B2:8 |";
const FINAL: &str = "C4 r:3 C4 r:3 | C4 r:3 C4 r:3 | r:8 | @1 C4:8 |";

// Beethoven, "Ode to Joy" from the Ninth Symphony: quarters, bars of four, a verse of sixteen.
const JOY: &str = "F#4 F#4 G4 A4 | A4 G4 F#4 E4 | D4 D4 E4 F#4 | F#4:1.5 E4:0.5 E4:2 \
                   | F#4 F#4 G4 A4 | A4 G4 F#4 E4 | D4 D4 E4 F#4 | E4:1.5 D4:0.5 D4:2 \
                   | E4 E4 F#4 D4 | E4 F#4:0.5 G4:0.5 F#4 D4 | E4 F#4:0.5 G4:0.5 F#4 E4 | D4 E4 A3:2 \
                   | F#4 F#4 G4 A4 | A4 G4 F#4 E4 | D4 D4 E4 F#4 | E4:1.5 D4:0.5 D4:2 |";
const JOY_BASS: &str = "D3:2 A2:2 | A2:4 | D3:4 | A2:4 | D3:2 A2:2 | A2:4 | D3:4 | A2:2 D3:2 \
                        | A2:2 D3:2 | A2:2 D3:2 | A2:2 D3:2 | E3:2 A2:2 | D3:2 A2:2 | A2:4 | D3:4 | A2:2 D3:2 |";
const JOY_CHORDS: &str = "[F#3,A3,D4]:2 [E3,A3,C#4]:2 | [E3,A3,C#4]:4 | [F#3,A3,D4]:4 | [E3,A3,C#4]:4 \
    | [F#3,A3,D4]:2 [E3,A3,C#4]:2 | [E3,A3,C#4]:4 | [F#3,A3,D4]:4 | [E3,A3,C#4]:2 [F#3,A3,D4]:2 \
    | [E3,A3,C#4]:2 [F#3,A3,D4]:2 | [E3,A3,C#4]:2 [F#3,A3,D4]:2 | [E3,A3,C#4]:2 [F#3,A3,D4]:2 \
    | [E3,G#3,B3]:2 [E3,A3,C#4]:2 | [F#3,A3,D4]:2 [E3,A3,C#4]:2 | [E3,A3,C#4]:4 | [F#3,A3,D4]:4 \
    | [E3,A3,C#4]:2 [F#3,A3,D4]:2 |";
const VERSE: &str = "r:64";
const JOY_END: &str = "D4:2 D4:2 D4:4";
const JOY_END_BASS: &str = "D3:2 D3:2 D3:4";
const JOY_END_CHORDS: &str = "[F#3,A3,D4]:2 [F#3,A3,D4]:2 [F#3,A3,D4]:4";
const JOY_BEAT: &str = "C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 \
                        | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 | C4:4 |";
const JOY_HITS: &str = "C4:2 C4:2 C4:4";

// Dvorak, the Largo of the Symphony "From the New World": quarters, bars of four, written in C
// and played a semitone up, in D flat.
const LARGO: &str = "E4:1.5 G4:0.5 G4:2 | E4:1.5 D4:0.5 C4:2 | D4 E4 G4 E4 | D4:4 \
                     | E4:1.5 G4:0.5 G4:2 | E4:1.5 D4:0.5 C4:2 | D4 E4 D4:1.5 C4:0.5 | C4:4 |";
const LARGO_UPPER: &str = "E4:4 | E4:4 | D4:2 E4:2 | D4:4 | E4:4 | E4:4 | D4:2 F4:2 | E4:4 |";
const LARGO_MIDDLE: &str = "C4:4 | C4:4 | B3:2 C4:2 | B3:4 | C4:4 | C4:4 | A3:2 B3:2 | C4:4 |";
const LARGO_LOWER: &str = "G3:4 | G3:4 | G3:4 | G3:4 | G3:4 | A3:4 | F3:2 G3:2 | G3:4 |";
const LARGO_BASS: &str = "C3:4 | C3:4 | G2:2 C3:2 | G2:4 | C3:4 | A2:4 | F2:2 G2:2 | C3:4 |";
const LARGO_REST: &str = "r:32";
// Two bars of chords before, and two after.
const LARGO_IN: &str = "r:8";
const CHORAL_TOP: &str = "E4:4 | D4:4 |";
const CHORAL_MID: &str = "C4:4 | B3:4 |";
const CHORAL_LOW: &str = "G3:4 | G3:4 |";
const CHORAL_BASS: &str = "C2:4 | G1:4 |";
const LARGO_OUT: &str = "@0.2 E4:8";
const LARGO_OUT_MID: &str = "@0.2 C4:8";
const LARGO_OUT_LOW: &str = "@0.2 G3:8";
const LARGO_OUT_BASS: &str = "@0.2 C3:8";

// Offenbach, the can-can from Orpheus in the Underworld: eighths, bars of four.
const CANCAN: &str = "C4:4 | D4 F4 E4 D4 | G4:2 G4:2 | G4 A4 E4 F4 \
                      | D4:2 D4:2 | D4 F4 E4 D4 | C4 C5 B4 A4 | G4 F4 E4 D4 |";
const CANCAN_BASS: &str = "C3:2 G2:2 | G2:2 D3:2 | C3:2 G2:2 | C3:2 F2:2 \
                           | G2:2 D3:2 | G2:2 B2:2 | C3:2 F2:2 | G2:2 G2:2 |";
const CANCAN_OFF: &str = "r [E4,G4] r [E4,G4] | r [D4,G4] r [D4,G4] | r [E4,G4] r [E4,G4] \
    | r [E4,G4] r [F4,A4] | r [D4,G4] r [D4,G4] | r [D4,G4] r [D4,G4] | r [E4,G4] r [F4,A4] \
    | r [D4,G4] r [D4,G4] |";
const KICK: &str = "C4:2 C4:2 | C4:2 C4:2 | C4:2 C4:2 | C4:2 C4:2 \
                    | C4:2 C4:2 | C4:2 C4:2 | C4:2 C4:2 | C4:2 C4:2 |";
const SNAP: &str = "r C4 r C4 | r C4 r C4 | r C4 r C4 | r C4 r C4 \
                    | r C4 r C4 | r C4 r C4 | r C4 r C4 | r C4 C4:0.5 C4:0.5 C4 |";
const CLASH: &str = "C4:8 | r:8 | C4:8 | r:8 |";
const ONCE: &str = "r:32";
const CANCAN_END: &str = "C5:2 G4:2 C5:4";
const CANCAN_END_BASS: &str = "C3:2 G2:2 C3:4";
const CANCAN_END_OFF: &str = "[E4,G4,C5]:2 [D4,G4,B4]:2 [E4,G4,C5]:4";
const CANCAN_HITS: &str = "C4:2 C4:2 C4:4";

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
/// The whole orchestra, at its full length of 88 bars. The tune and its answer go round three
/// times, quiet and low, then fuller, then with everyone, and faster all the way into the ending.
const KING: &[Part] = &[
    part(
        BASS_PLUCKED,
        1,
        0.65,
        0,
        &[
            "@0.3", STEP_A, "@0.35", STEP_A, "@0.4", STEP_B, STEP_B, "@0.45", STEP_A, STEP_A,
            "@0.5", STEP_A, "@0.55", STEP_A, "@0.6", STEP_B, "@0.65", STEP_B, STEP_A, "@0.7",
            STEP_A, "@0.8", STEP_A, STEP_A, "@0.85", STEP_B, STEP_B, "@0.9", STEP_A, "@0.95",
            STEP_A, "@1", STEP_A, STEP_A, REST32, REST32,
        ],
    ),
    part(
        CELLO_PLUCKED,
        1,
        0.4,
        -12,
        &[
            "@0.3", KING_A, REST32, "@0.4", KING_B, REST32, "@0.45", KING_A, REST32, REST_VERSE,
            REST_VERSE, REST32, REST32, REST32, REST32,
        ],
    ),
    part(
        CELLO_PLUCKED,
        1,
        0.45,
        12,
        &[
            REST32, "@0.35", STEP_A, REST32, "@0.4", STEP_B, REST32, "@0.45", STEP_A, "@0.5",
            STEP_A, "@0.55", STEP_A, "@0.6", STEP_B, "@0.65", STEP_B, STEP_A, "@0.7", STEP_A,
            REST_VERSE, REST32, REST32, REST32, REST32,
        ],
    ),
    part(
        BASSOON,
        1,
        0.2,
        -12,
        &[
            REST32, "@0.35", KING_A, REST32, "@0.4", KING_B, "@0.45", KING_A, KING_A, "@0.5",
            KING_A, "@0.55", KING_A, "@0.6", KING_B, "@0.65", KING_B, KING_A, "@0.7", KING_A,
            "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1",
            KING_A, KING_A, HAMMER_LOW, BLOWS_LOW,
        ],
    ),
    part(
        CLARINET,
        1,
        -0.25,
        0,
        &[
            REST32, REST32, "@0.4", KING_B, KING_B, "@0.45", KING_A, KING_A, "@0.5", KING_A,
            "@0.55", KING_A, "@0.6", KING_B, "@0.65", KING_B, KING_A, "@0.7", KING_A, "@0.8",
            KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1", KING_A,
            KING_A, HAMMER_2, BLOWS_2,
        ],
    ),
    part(
        OBOE,
        1,
        0.05,
        0,
        &[
            REST32, REST32, "@0.4", KING_B, KING_B, REST32, REST32, REST32, REST32, "@0.6", KING_B,
            "@0.65", KING_B, KING_A, "@0.7", KING_A, "@0.8", KING_A, KING_A, "@0.85", KING_B,
            KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1", KING_A, KING_A, HAMMER_3, BLOWS_3,
        ],
    ),
    part(
        COR,
        1,
        0.15,
        -12,
        &[
            REST32, REST32, "@0.4", KING_B, KING_B, REST32, REST32, REST32, REST32, "@0.6", KING_B,
            "@0.65", KING_B, REST32, REST32, "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B,
            "@0.9", KING_A, "@0.95", KING_A, REST32, REST32, REST32, REST32,
        ],
    ),
    part(
        BASS_CLARINET,
        1,
        0.1,
        -24,
        &[
            REST32, REST32, REST32, REST32, "@0.45", KING_A, KING_A, REST32, REST32, "@0.6",
            KING_B, "@0.65", KING_B, KING_A, "@0.7", KING_A, "@0.8", KING_A, KING_A, REST32,
            REST32, REST32, REST32, REST32, REST32, REST32, REST32,
        ],
    ),
    part(
        VIOLA,
        4,
        0.3,
        0,
        &[
            REST_VERSE, "@0.5", CHORDS_A, "@0.55", CHORDS_A, "@0.6", CHORDS_B, "@0.65", CHORDS_B,
            CHORDS_A, "@0.7", CHORDS_A, "@0.8", CHORDS_A, CHORDS_A, "@0.85", CHORDS_B, CHORDS_B,
            "@0.9", CHORDS_A, "@0.95", CHORDS_A, "@1", KING_A, KING_A, HAMMER_2, BLOWS_2,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.6,
        12,
        &[
            REST_VERSE, REST32, REST32, "@0.6", KING_B, "@0.65", KING_B, KING_A, "@0.7", KING_A,
            "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1",
            KING_A, KING_A, HAMMER_4, BLOWS_4,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.35,
        0,
        &[
            REST_VERSE, "@0.5", KING_A, "@0.55", KING_A, "@0.6", KING_B, "@0.65", KING_B, KING_A,
            "@0.7", KING_A, "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A,
            "@0.95", KING_A, "@1", KING_A, KING_A, HAMMER_3, BLOWS_3,
        ],
    ),
    part(
        FLUTE,
        1,
        -0.15,
        12,
        &[
            REST_VERSE, REST32, REST32, "@0.6", KING_B, "@0.65", KING_B, KING_A, "@0.7", KING_A,
            "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1",
            KING_A, KING_A, HAMMER_4, BLOWS_4,
        ],
    ),
    part(
        PICCOLO,
        1,
        -0.05,
        24,
        &[
            REST_VERSE, REST_VERSE, "@0.8", KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9",
            KING_A, "@0.95", KING_A, "@1", KING_A, KING_A, HAMMER_4, BLOWS_4,
        ],
    ),
    part(
        CELLO,
        4,
        0.5,
        -12,
        &[
            REST_VERSE, REST32, REST32, REST32, REST32, "@0.65", KING_A, "@0.7", KING_A, "@0.8",
            KING_A, KING_A, "@0.85", KING_B, KING_B, "@0.9", KING_A, "@0.95", KING_A, "@1", KING_A,
            KING_A, HAMMER_1, BLOWS_1,
        ],
    ),
    part(
        BASS,
        3,
        0.65,
        0,
        &[
            REST_VERSE, REST32, REST32, "@0.6", STEP_B, "@0.65", STEP_B, STEP_A, "@0.7", STEP_A,
            "@0.8", STEP_A, STEP_A, "@0.85", STEP_B, STEP_B, "@0.9", STEP_A, "@0.95", STEP_A, "@1",
            STEP_A, STEP_A, HAMMER_LOW, BLOWS_LOW,
        ],
    ),
    part(
        CONTRABASSOON,
        1,
        0.35,
        0,
        &[
            REST_VERSE, REST32, REST32, REST32, REST32, "@0.65", STEP_A, "@0.7", STEP_A, "@0.8",
            STEP_A, STEP_A, "@0.85", STEP_B, STEP_B, "@0.9", STEP_A, "@0.95", STEP_A, "@1", STEP_A,
            STEP_A, HAMMER_LOW, BLOWS_LOW,
        ],
    ),
    part(
        HORN,
        2,
        -0.4,
        0,
        &[
            REST_VERSE, "@0.5", CHORDS_A, "@0.55", CHORDS_A, "@0.6", CHORDS_B, "@0.65", CHORDS_B,
            CHORDS_A, "@0.7", CHORDS_A, "@0.8", CHORDS_A, CHORDS_A, "@0.85", CHORDS_B, CHORDS_B,
            "@0.9", CHORDS_A, "@0.95", CHORDS_A, "@1", CHORDS_A, CHORDS_A, HAMMER_12, BLOWS_12,
        ],
    ),
    part(
        TRUMPET,
        2,
        0.15,
        0,
        &[
            REST_VERSE, REST_VERSE, "@0.8", CHORDS_A, CHORDS_A, "@0.85", CHORDS_B, CHORDS_B,
            "@0.9", KING_A, "@0.95", KING_A, "@1", KING_A, KING_A, HAMMER_34, BLOWS_34,
        ],
    ),
    part(
        TROMBONE,
        2,
        0.35,
        -12,
        &[
            REST_VERSE, REST_VERSE, "@0.8", CHORDS_A, CHORDS_A, "@0.85", CHORDS_B, CHORDS_B,
            "@0.9", CHORDS_A, "@0.95", CHORDS_A, "@1", CHORDS_A, CHORDS_A, HAMMER_13, BLOWS_13,
        ],
    ),
    part(
        TUBA,
        1,
        0.5,
        0,
        &[
            REST_VERSE, REST_VERSE, "@0.8", STEP_A, STEP_A, "@0.85", STEP_B, STEP_B, "@0.9",
            STEP_A, "@0.95", STEP_A, "@1", STEP_A, STEP_A, HAMMER_LOW, BLOWS_LOW,
        ],
    ),
    part(
        TIMPANI,
        1,
        -0.15,
        0,
        &[
            REST_VERSE,
            REST32,
            REST32,
            REST32,
            REST32,
            "@0.65",
            BEAT,
            "@0.7",
            BEAT,
            "@0.8",
            BEAT,
            BEAT,
            "@0.85",
            BEAT_B,
            BEAT_B,
            "@0.9",
            BEAT,
            "@0.95",
            BEAT,
            "@1",
            BEAT,
            BEAT,
            HAMMER_TIMPANI,
            ROLL,
        ],
    ),
    part(
        BASS_DRUM,
        1,
        0.3,
        0,
        &[
            REST_VERSE, REST_VERSE, "@0.8", DOWNBEAT, DOWNBEAT, "@0.85", DOWNBEAT, DOWNBEAT,
            "@0.9", DOWNBEAT, "@0.95", DOWNBEAT, "@1", DOWNBEAT, DOWNBEAT, HAMMER_KIT, FINAL,
        ],
    ),
    part(
        SNARE,
        1,
        0.1,
        0,
        &[
            REST_VERSE, REST_VERSE, "@0.8", OFFBEAT, OFFBEAT, "@0.85", OFFBEAT, OFFBEAT, "@0.9",
            OFFBEAT, "@0.95", OFFBEAT, "@1", OFFBEAT, OFFBEAT, HAMMER_KIT, FINAL,
        ],
    ),
    part(
        CYMBAL,
        1,
        0.25,
        0,
        &[
            REST_VERSE, REST_VERSE, "@0.8", CRASH, REST32, "@0.85", CRASH, REST32, "@0.9", CRASH,
            "@0.95", CRASH, "@1", CRASH, CRASH, HAMMER_KIT, FINAL,
        ],
    ),
    part(
        TRIANGLE,
        1,
        -0.5,
        0,
        &[
            REST_VERSE, REST32, REST32, "@0.6", OFFBEAT, "@0.65", OFFBEAT, OFFBEAT, "@0.7",
            OFFBEAT, "@0.8", OFFBEAT, OFFBEAT, "@0.85", OFFBEAT, OFFBEAT, "@0.9", OFFBEAT, "@0.95",
            OFFBEAT, REST32, REST32, REST32, REST32,
        ],
    ),
    part(
        TAMTAM,
        1,
        0.45,
        0,
        &[
            REST_VERSE, REST_VERSE, REST_VERSE, REST32, REST32, REST32, GONG,
        ],
    ),
];
// ANCHOR_END: king

/// A verse four times: low strings alone, then more, then everyone.
const ODE: &[Part] = &[
    part(
        CELLO,
        4,
        0.45,
        -12,
        &[
            "@0.3",
            JOY,
            "@0.4",
            JOY_BASS,
            "@0.55",
            JOY_BASS,
            "@0.9",
            JOY_BASS,
            JOY_END_BASS,
        ],
    ),
    part(
        BASS,
        3,
        0.65,
        -12,
        &[
            "@0.3",
            JOY,
            "@0.4",
            JOY_BASS,
            "@0.55",
            JOY_BASS,
            "@0.9",
            JOY_BASS,
            JOY_END_BASS,
        ],
    ),
    part(
        VIOLA,
        4,
        0.25,
        0,
        &[
            VERSE,
            "@0.45",
            JOY,
            "@0.45",
            JOY_CHORDS,
            "@0.8",
            JOY_CHORDS,
            JOY_END_CHORDS,
        ],
    ),
    part(
        BASSOON,
        1,
        0.35,
        -12,
        &[
            VERSE,
            "@0.5",
            JOY,
            "@0.5",
            JOY_BASS,
            "@0.8",
            JOY_BASS,
            JOY_END_BASS,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.6,
        12,
        &[VERSE, VERSE, "@0.65", JOY, "@0.95", JOY, JOY_END],
    ),
    part(
        VIOLIN,
        5,
        -0.3,
        0,
        &[VERSE, VERSE, "@0.55", JOY, "@0.9", JOY, JOY_END],
    ),
    part(
        CLARINET,
        1,
        -0.3,
        0,
        &[
            VERSE,
            VERSE,
            "@0.4",
            JOY_CHORDS,
            "@0.8",
            JOY_CHORDS,
            JOY_END_CHORDS,
        ],
    ),
    part(
        OBOE,
        1,
        0.1,
        12,
        &[VERSE, VERSE, "@0.5", JOY, "@0.85", JOY, JOY_END],
    ),
    part(
        FLUTE,
        1,
        -0.15,
        24,
        &[VERSE, VERSE, VERSE, "@0.75", JOY, JOY_END],
    ),
    part(
        PICCOLO,
        1,
        -0.05,
        24,
        &[VERSE, VERSE, VERSE, "@0.6", JOY, JOY_END],
    ),
    part(
        TRUMPET,
        2,
        0.15,
        0,
        &[VERSE, VERSE, VERSE, "@0.95", JOY, JOY_END],
    ),
    part(
        HORN,
        2,
        -0.45,
        0,
        &[
            VERSE,
            VERSE,
            "@0.35",
            JOY_CHORDS,
            "@0.8",
            JOY_CHORDS,
            JOY_END_CHORDS,
        ],
    ),
    part(
        TROMBONE,
        2,
        0.35,
        0,
        &[VERSE, VERSE, VERSE, "@0.75", JOY_CHORDS, JOY_END_CHORDS],
    ),
    part(
        TUBA,
        1,
        0.5,
        -12,
        &[VERSE, VERSE, VERSE, "@0.8", JOY_BASS, JOY_END_BASS],
    ),
    part(
        TIMPANI,
        1,
        -0.15,
        0,
        &[VERSE, VERSE, VERSE, "@0.8", JOY_BASS, "@1", JOY_END_BASS],
    ),
    part(
        BASS_DRUM,
        1,
        0.3,
        0,
        &[VERSE, VERSE, VERSE, "@0.6", JOY_BEAT, JOY_HITS],
    ),
    part(
        CYMBAL,
        1,
        0.25,
        0,
        &[VERSE, VERSE, VERSE, "r:60", "@0.8 C4:4", "r:4 @1 C4:4"],
    ),
];

/// The cor anglais sings, the violins take it over, and the cor anglais has it back.
const NEW_WORLD: &[Part] = &[
    part(
        COR,
        1,
        0.15,
        1,
        &[
            LARGO_IN,
            "@0.6",
            LARGO,
            LARGO_REST,
            "@0.45",
            LARGO,
            LARGO_OUT_MID,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.6,
        1,
        &[
            LARGO_IN,
            "@0.2",
            LARGO_UPPER,
            "@0.55",
            LARGO,
            "@0.2",
            LARGO_UPPER,
            LARGO_OUT,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.3,
        1,
        &[
            LARGO_IN,
            "@0.2",
            LARGO_MIDDLE,
            "@0.4",
            LARGO_UPPER,
            "@0.2",
            LARGO_MIDDLE,
            LARGO_OUT_MID,
        ],
    ),
    part(
        VIOLA,
        4,
        0.25,
        1,
        &[
            LARGO_IN,
            "@0.2",
            LARGO_LOWER,
            "@0.35",
            LARGO_MIDDLE,
            "@0.2",
            LARGO_LOWER,
            LARGO_OUT_LOW,
        ],
    ),
    part(
        CELLO,
        4,
        0.45,
        1,
        &[
            LARGO_IN,
            "@0.25",
            LARGO_BASS,
            "@0.4",
            LARGO_BASS,
            "@0.2",
            LARGO_BASS,
            LARGO_OUT_BASS,
        ],
    ),
    part(
        BASS,
        3,
        0.65,
        -11,
        &[
            LARGO_IN,
            "@0.2",
            LARGO_BASS,
            "@0.35",
            LARGO_BASS,
            "@0.2",
            LARGO_BASS,
            LARGO_OUT_BASS,
        ],
    ),
    part(
        FLUTE,
        1,
        -0.2,
        13,
        &[LARGO_IN, LARGO_REST, "@0.4", LARGO, LARGO_REST, LARGO_OUT],
    ),
    part(
        CLARINET,
        1,
        -0.3,
        1,
        &[
            "@0.35",
            CHORAL_TOP,
            LARGO_REST,
            "@0.35",
            LARGO_LOWER,
            LARGO_REST,
            LARGO_OUT_LOW,
        ],
    ),
    part(
        BASSOON,
        1,
        0.35,
        1,
        &[
            "@0.35",
            CHORAL_LOW,
            LARGO_REST,
            "@0.35",
            LARGO_BASS,
            LARGO_REST,
            LARGO_OUT_BASS,
        ],
    ),
    part(
        HORN,
        2,
        -0.45,
        1,
        &[
            "@0.4",
            CHORAL_MID,
            LARGO_REST,
            "@0.3",
            LARGO_LOWER,
            LARGO_REST,
            LARGO_OUT_LOW,
        ],
    ),
    part(
        TROMBONE,
        2,
        0.35,
        1,
        &[
            "@0.35", CHORAL_LOW, LARGO_REST, LARGO_REST, LARGO_REST, "r:8",
        ],
    ),
    part(
        TUBA,
        1,
        0.5,
        1,
        &[
            "@0.35",
            CHORAL_BASS,
            LARGO_REST,
            LARGO_REST,
            LARGO_REST,
            "r:8",
        ],
    ),
    part(
        TIMPANI,
        1,
        -0.15,
        1,
        &[LARGO_IN, LARGO_REST, LARGO_REST, LARGO_REST, "@0.25 C3:8"],
    ),
];

/// Eight bars, six times, filling up.
const GALOP: &[Part] = &[
    part(
        VIOLIN,
        5,
        -0.6,
        0,
        &[
            "@0.4", CANCAN, ONCE, "@0.65", CANCAN, ONCE, "@0.9", CANCAN, CANCAN, CANCAN_END,
        ],
    ),
    part(
        VIOLIN,
        5,
        -0.3,
        0,
        &[
            "@0.35", CANCAN_OFF, CANCAN_OFF, "@0.55", CANCAN, CANCAN_OFF, "@0.85", CANCAN, CANCAN,
            CANCAN_END,
        ],
    ),
    part(
        VIOLA,
        4,
        0.25,
        -12,
        &[
            "@0.4",
            CANCAN_OFF,
            CANCAN_OFF,
            CANCAN_OFF,
            "@0.6",
            CANCAN_OFF,
            "@0.8",
            CANCAN_OFF,
            CANCAN_OFF,
            CANCAN_END_OFF,
        ],
    ),
    part(
        CELLO_PLUCKED,
        1,
        0.45,
        0,
        &[
            "@0.6",
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_BASS,
            "@0.85",
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_END_BASS,
        ],
    ),
    part(
        BASS_PLUCKED,
        1,
        0.65,
        -12,
        &[
            "@0.6",
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_BASS,
            "@0.9",
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_END_BASS,
        ],
    ),
    part(
        FLUTE,
        1,
        -0.15,
        12,
        &[
            ONCE, "@0.65", CANCAN, ONCE, ONCE, "@0.85", CANCAN, CANCAN, CANCAN_END,
        ],
    ),
    part(
        OBOE,
        1,
        0.05,
        0,
        &[
            ONCE, "@0.65", CANCAN, ONCE, ONCE, "@0.8", CANCAN, CANCAN, CANCAN_END,
        ],
    ),
    part(
        CLARINET,
        1,
        -0.3,
        0,
        &[
            ONCE,
            "@0.65",
            CANCAN,
            "@0.4",
            CANCAN_OFF,
            CANCAN_OFF,
            "@0.7",
            CANCAN_OFF,
            CANCAN_OFF,
            CANCAN_END_OFF,
        ],
    ),
    part(
        PICCOLO,
        1,
        -0.05,
        24,
        &[ONCE, ONCE, ONCE, ONCE, "@0.65", CANCAN, CANCAN, CANCAN_END],
    ),
    part(
        XYLOPHONE,
        1,
        0.5,
        24,
        &[
            ONCE, ONCE, "@0.7", CANCAN, ONCE, ONCE, "@0.9", CANCAN, CANCAN_END,
        ],
    ),
    part(
        TRUMPET,
        2,
        0.15,
        0,
        &[
            ONCE, ONCE, ONCE, "@0.85", CANCAN, ONCE, "@0.9", CANCAN, CANCAN_END,
        ],
    ),
    part(
        HORN,
        2,
        -0.45,
        -12,
        &[
            ONCE,
            ONCE,
            "@0.4",
            CANCAN_OFF,
            CANCAN_OFF,
            "@0.75",
            CANCAN_OFF,
            CANCAN_OFF,
            CANCAN_END_OFF,
        ],
    ),
    part(
        TROMBONE,
        2,
        0.35,
        -12,
        &[
            ONCE,
            ONCE,
            ONCE,
            "@0.85",
            CANCAN,
            "@0.75",
            CANCAN_OFF,
            CANCAN_OFF,
            CANCAN_END_OFF,
        ],
    ),
    part(
        TUBA,
        1,
        0.5,
        -12,
        &[
            ONCE,
            ONCE,
            ONCE,
            "@0.75",
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_BASS,
            CANCAN_END_BASS,
        ],
    ),
    part(
        BASS_DRUM,
        1,
        0.3,
        0,
        &[
            ONCE,
            ONCE,
            ONCE,
            "@0.65",
            KICK,
            "@0.8",
            KICK,
            KICK,
            CANCAN_HITS,
        ],
    ),
    part(
        SNARE,
        1,
        0.1,
        0,
        &[
            ONCE,
            ONCE,
            "@0.4",
            SNAP,
            "@0.55",
            SNAP,
            "@0.7",
            SNAP,
            SNAP,
            CANCAN_HITS,
        ],
    ),
    part(
        CYMBAL,
        1,
        0.25,
        0,
        &[ONCE, ONCE, ONCE, ONCE, "@0.75", CLASH, CLASH, CANCAN_HITS],
    ),
];

/// Numbered from 1 in the pages' lists.
pub const PIECES: [Piece; 8] = [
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
        speed: (200.0, 400.0),
        hold: 0.8,
        level: 0.85,
        parts: KING,
    },
    Piece {
        speed: (126.0, 138.0),
        hold: 0.94,
        level: 0.8,
        parts: ODE,
    },
    Piece {
        speed: (52.0, 52.0),
        hold: 0.99,
        level: 1.4,
        parts: NEW_WORLD,
    },
    Piece {
        speed: (290.0, 350.0),
        hold: 0.78,
        level: 0.8,
        parts: GALOP,
    },
];
