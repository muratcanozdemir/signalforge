//! An FM electric piano in the manner of the DX7's "E.Piano": three pairs of sines per note.

use crate::envelope::Envelope;
use crate::fm::{Pair, index_limit};
use crate::instrument::{Controls, Instrument, frequency};

pub const VOICES: usize = 16;

const BRIGHTNESS: usize = 0;
const TINE: usize = 1;
const SUSTAIN: usize = 2;
const SHIMMER: usize = 3;
const TREMOLO: usize = 4;
const VOLUME: usize = 5;

#[derive(Clone, Copy, Default)]
struct Voice {
    note: u8,
    held: bool,
    hz: f64,
    velocity: f64,
    /// Overall loudness.
    amp: Envelope,
    /// Brightness of the body, which fades sooner than the loudness.
    bite: Envelope,
    /// The tine, which is gone in a fraction of a second.
    tine: Envelope,
    body: Pair,
    twin: Pair,
    strike: Pair,
}

pub struct Piano {
    sample_rate: f64,
    voices: [Voice; VOICES],
    controls: Controls<6>,
    wobble: f64,
}

impl Piano {
    pub fn new(sample_rate: f64) -> Self {
        Piano {
            sample_rate,
            voices: [Voice::default(); VOICES],
            controls: Controls::new([
                (0.0, 2.0, 1.0),  // brightness: how hard the modulators push
                (0.0, 1.0, 0.5),  // tine: the short metallic attack
                (0.2, 3.0, 1.0),  // sustain: multiplies how long notes ring
                (0.0, 20.0, 4.0), // shimmer: detuning between the two bodies, cents
                (0.0, 1.0, 0.3),  // tremolo depth
                (0.0, 1.0, 0.5),  // volume
            ]),
            wobble: 0.0,
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.amp.active()).count()
    }
}

impl Instrument for Piano {
    // ANCHOR: voice
    fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        // The same note again takes its own voice; otherwise a silent one, else the quietest
        // released one. A voice just struck has no level yet, but its key is down: without
        // that, each note of a chord would take the voice of the one before.
        let loudness =
            |v: &Voice| v.amp.level() + f64::from(u8::from(v.held && v.amp.active())) * 2.0;
        let slot = self
            .voices
            .iter()
            .position(|v| v.note == note && v.amp.active())
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| {
                        loudness(&self.voices[a]).total_cmp(&loudness(&self.voices[b]))
                    })
                    .unwrap_or(0)
            });
        let rate = self.sample_rate;
        let sustain = self.controls.get(SUSTAIN);
        let voice = &mut self.voices[slot];
        voice.note = note;
        voice.held = true;
        voice.hz = frequency(note);
        voice.velocity = velocity.min(1.0);
        // High strings die sooner than low ones.
        let ring = sustain * 8.0 * (220.0 / voice.hz).sqrt();
        voice.amp.strike(ring, rate);
        voice.bite.strike(ring * 0.35, rate);
        voice.tine.strike(0.12, rate);
    }

    fn note_off(&mut self, note: u8) {
        let rate = self.sample_rate;
        for voice in self.voices.iter_mut().filter(|v| v.held && v.note == note) {
            voice.held = false;
            voice.amp.damp(0.25, rate);
        }
    }

    fn set(&mut self, control: usize, value: f64) {
        self.controls.set(control, value);
    }

    fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let brightness = self.controls.get(BRIGHTNESS);
        let tine_level = self.controls.get(TINE);
        let detune = 2.0_f64.powf(self.controls.get(SHIMMER) / 1200.0);
        let mut sum = 0.0;
        for v in self.voices.iter_mut().filter(|v| v.amp.active()) {
            let (amp, bite, tine) = (v.amp.advance(), v.bite.advance(), v.tine.advance());
            let step = v.hz / rate;

            // Body: modulator at the note's own frequency. Harder playing means a higher
            // index, so more harmonics, not only more volume.
            let index = (brightness * v.velocity * v.velocity * (0.3 + 1.4 * bite))
                .min(index_limit(v.hz, v.hz, rate));
            let body = v.body.advance(step, step, index);
            let twin = v.twin.advance(step * detune, step * detune, index * 0.7);

            // Tine: modulator 14 times higher, which gives the metallic "tink".
            let ping =
                (brightness * 1.2 * v.velocity * tine).min(index_limit(v.hz, 14.0 * v.hz, rate));
            let strike = v.strike.advance(step, 14.0 * step, ping);

            let tines = tine_level * tine * strike;
            sum += v.velocity * amp * (0.5 * (body + twin) + tines);
        }
        // ANCHOR_END: voice
        self.wobble = (self.wobble + 5.0 / rate).fract();
        let tremolo = 1.0
            - self.controls.get(TREMOLO)
                * 0.5
                * (1.0 - (std::f64::consts::TAU * self.wobble).cos());
        0.7 * self.controls.get(VOLUME) * tremolo * sum
    }
}
