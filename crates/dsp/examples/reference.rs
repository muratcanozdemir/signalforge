//! Prints the samples that the wasm build must reproduce, for `piano`, `bass`, `acid`, `pad`, `organ`, `drums`, `guitar`, `overdrive` `tweed`, `bassman`, `jtm45`, `plexi`, `chime`, `b15`, `svt`, `gk`, `blackface`, `jcm800`, `jc120`, `voice`, `tract`, `vocoder`, `pedals`, `echobox`, `rhodes`, `clavinet`, `clarinet`, `flute`, `violin` or `chain`.

use dsp::acid::{Acid, FIRST_STEP};
use dsp::bass::Bass;
use dsp::chain::{self, Chain};
use dsp::drums::{self, Drums};
use dsp::guitar::Guitar;
use dsp::instrument::Instrument;
use dsp::keys::{Clavinet, Rhodes};
use dsp::orchestra::ensemble::{self as band, Ensemble};
use dsp::orchestra::{self as orch, Orchestra};
use dsp::organ::Organ;
use dsp::output::limit;
use dsp::overdrive::Overdrive;
use dsp::pad::Pad;
use dsp::piano::Piano;
use dsp::rig::Rig;
use dsp::stomp::Pedals;
use dsp::tape::EchoBox;
use dsp::tract::Tract;
use dsp::vocoder::Vocoder;
use dsp::voice::Voice;
use dsp::wind::{Clarinet, Flute, Violin};

/// The instrument of that name, with something to play.
fn instrument(name: &str) -> Box<dyn Instrument> {
    const RATE: f64 = 48_000.0;
    match name {
        // A sequencer: the note is one step of its pattern, not a key.
        "acid" => {
            let mut acid = Acid::new(RATE);
            acid.set(FIRST_STEP, 36.0);
            Box::new(acid)
        }
        "pad" => {
            let mut pad = Pad::new(RATE);
            pad.note_on(60, 0.8);
            Box::new(pad)
        }
        "organ" => {
            let mut organ = Organ::new(RATE);
            organ.note_on(60, 0.8);
            Box::new(organ)
        }
        "drums" => {
            let mut drums = Drums::new(RATE);
            drums.set(drums::FIRST_STEP, f64::from(drums::KICK | drums::SNARE));
            Box::new(drums)
        }
        "guitar" => {
            let mut guitar = Guitar::new(RATE);
            guitar.note_on(52, 0.8);
            Box::new(guitar)
        }
        "overdrive" => {
            let mut pedal = Overdrive::new(RATE);
            pedal.note_on(52, 0.8);
            Box::new(pedal)
        }
        "bassman" => {
            let mut rig = Rig::bassman(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "jtm45" => {
            let mut rig = Rig::jtm45(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "plexi" => {
            let mut rig = Rig::plexi(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "chime" => {
            let mut rig = Rig::chime(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "b15" => {
            let mut rig = Rig::portaflex(RATE);
            rig.note_on(40, 0.8);
            Box::new(rig)
        }
        "svt" => {
            let mut rig = Rig::svt(RATE);
            rig.note_on(40, 0.8);
            Box::new(rig)
        }
        "gk" => {
            let mut rig = Rig::gk(RATE);
            rig.note_on(40, 0.8);
            Box::new(rig)
        }
        "blackface" => {
            let mut rig = Rig::blackface(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "jcm800" => {
            let mut rig = Rig::jcm(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "jc120" => {
            let mut rig = Rig::jc(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "voice" => {
            let mut voice = Voice::new(RATE);
            voice.note_on(52, 0.8);
            Box::new(voice)
        }
        "tract" => {
            let mut tract = Tract::new(RATE);
            tract.note_on(52, 0.8);
            Box::new(tract)
        }
        "vocoder" => {
            let mut vocoder = Vocoder::new(RATE);
            vocoder.note_on(52, 0.8);
            Box::new(vocoder)
        }
        "pedals" => {
            let mut pedals = Pedals::new(RATE);
            // All three in: wah rocking, fuzz and phaser.
            for (control, value) in [(0, 1.0), (2, 2.0), (3, 1.0), (7, 1.0)] {
                pedals.set(control, value);
            }
            pedals.note_on(52, 0.8);
            Box::new(pedals)
        }
        "echobox" => {
            let mut rig = EchoBox::new(RATE);
            rig.set(0, 1.0);
            // The head close in, so that an echo is among the samples compared.
            rig.set(4, 0.05);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "rhodes" => {
            let mut rhodes = Rhodes::new(RATE);
            rhodes.note_on(60, 0.8);
            Box::new(rhodes)
        }
        "clavinet" => {
            let mut clavinet = Clavinet::new(RATE);
            clavinet.note_on(52, 0.8);
            Box::new(clavinet)
        }
        "clarinet" => {
            let mut clarinet = Clarinet::new(RATE);
            clarinet.note_on(69, 0.8);
            Box::new(clarinet)
        }
        "flute" => {
            let mut flute = Flute::new(RATE);
            flute.note_on(69, 0.8);
            Box::new(flute)
        }
        "violin" => {
            let mut violin = Violin::new(RATE);
            violin.note_on(69, 0.8);
            Box::new(violin)
        }
        // A violin section, and a cymbal.
        "strings" | "cymbal" => {
            let mut orchestra = Orchestra::new(RATE);
            let which = std::env::args().nth(1).unwrap_or_default();
            if which == "strings" {
                orchestra.set(orch::INSTRUMENT, 12.0);
                orchestra.set(orch::SECTION, 8.0);
            } else {
                orchestra.set(orch::INSTRUMENT, 20.0);
            }
            orchestra.note_on(69, 0.8);
            Box::new(orchestra)
        }
        // The whole orchestra, from the start of its piece.
        "tutti" => {
            let mut all = Ensemble::new(RATE);
            all.set(band::ROOM, 1.0);
            all.set(band::PIECE, 5.0);
            Box::new(all)
        }
        "chain" => {
            let mut chain = Chain::new(RATE);
            // A heavy load: the overdrive, the AC30 and everything after it.
            for (control, value) in [
                (chain::PEDAL, 1.0),
                (chain::AMP, 5.0),
                (chain::CHORUS, 1.0),
                (chain::ROTARY, 2.0),
                (chain::TREMOLO, 0.5),
                (chain::ECHO, 0.5),
                (chain::REVERB, 0.5),
            ] {
                chain.set(control, value);
            }
            chain.note_on(52, 0.8);
            Box::new(chain)
        }
        "tweed" => {
            let mut rig = Rig::deluxe(RATE);
            rig.note_on(52, 0.8);
            Box::new(rig)
        }
        "bass" => {
            let mut bass = Bass::new(RATE);
            bass.note_on(36, 0.8);
            Box::new(bass)
        }
        _ => {
            let mut piano = Piano::new(RATE);
            piano.note_on(60, 0.8);
            Box::new(piano)
        }
    }
}

fn main() {
    let mut instrument = instrument(&std::env::args().nth(1).unwrap_or_default());
    for _ in 0..4096 {
        println!("{}", limit(instrument.advance_stereo().0) as f32);
    }
}
