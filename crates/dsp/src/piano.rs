//! An FM electric piano in the manner of the DX7's "E.Piano": three pairs of sines per note.

use crate::envelope::Envelope;
use crate::fm::{Pair, index_limit};

pub const VOICES: usize = 16;

#[derive(Clone, Copy)]
pub enum Control {
    /// How hard the modulators push: 0 is pure sines, 1 the normal sound.
    Brightness,
    /// Level of the short metallic attack.
    Tine,
    /// Multiplies how long notes ring.
    Sustain,
    /// Detuning between the two bodies of a note, in cents.
    Shimmer,
    /// Depth of the amplitude wobble, 0 to 1.
    Tremolo,
    Volume,
}

impl Control {
    pub const ALL: [Control; 6] = [
        Control::Brightness,
        Control::Tine,
        Control::Sustain,
        Control::Shimmer,
        Control::Tremolo,
        Control::Volume,
    ];

    fn range(self) -> (f64, f64) {
        match self {
            Control::Brightness => (0.0, 2.0),
            Control::Tine => (0.0, 1.0),
            Control::Sustain => (0.2, 3.0),
            Control::Shimmer => (0.0, 20.0),
            Control::Tremolo | Control::Volume => (0.0, 1.0),
        }
    }
}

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
    controls: [f64; Control::ALL.len()],
    wobble: f64,
}

/// The frequency of a MIDI note number, with A4 (69) at 440 Hz.
pub fn frequency(note: u8) -> f64 {
    440.0 * 2.0_f64.powf((f64::from(note) - 69.0) / 12.0)
}

impl Piano {
    pub fn new(sample_rate: f64) -> Self {
        Piano {
            sample_rate,
            voices: [Voice::default(); VOICES],
            controls: [1.0, 0.5, 1.0, 4.0, 0.3, 0.5],
            wobble: 0.0,
        }
    }

    pub fn set(&mut self, control: Control, value: f64) {
        if value.is_finite() {
            let (low, high) = control.range();
            self.controls[control as usize] = value.clamp(low, high);
        }
    }

    fn get(&self, control: Control) -> f64 {
        self.controls[control as usize]
    }

    /// `velocity` is how hard the key was struck, above 0 and at most 1.
    pub fn note_on(&mut self, note: u8, velocity: f64) {
        if !velocity.is_finite() || velocity <= 0.0 {
            return self.note_off(note);
        }
        // The same note again takes its own voice; otherwise the quietest one.
        let slot = self
            .voices
            .iter()
            .position(|v| v.note == note && v.amp.active())
            .unwrap_or_else(|| {
                (0..VOICES)
                    .min_by(|&a, &b| {
                        let level = |i: usize| self.voices[i].amp.level();
                        level(a).total_cmp(&level(b))
                    })
                    .unwrap_or(0)
            });
        let rate = self.sample_rate;
        let sustain = self.get(Control::Sustain);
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

    pub fn note_off(&mut self, note: u8) {
        let rate = self.sample_rate;
        for voice in self.voices.iter_mut().filter(|v| v.held && v.note == note) {
            voice.held = false;
            voice.amp.damp(0.25, rate);
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.amp.active()).count()
    }

    // ANCHOR: voice
    /// The next sample. It can exceed ±1 on big chords: see [`crate::output::limit`].
    pub fn advance(&mut self) -> f64 {
        let rate = self.sample_rate;
        let brightness = self.get(Control::Brightness);
        let tine_level = self.get(Control::Tine);
        let detune = 2.0_f64.powf(self.get(Control::Shimmer) / 1200.0);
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
            - self.get(Control::Tremolo)
                * 0.5
                * (1.0 - (std::f64::consts::TAU * self.wobble).cos());
        0.7 * self.get(Control::Volume) * tremolo * sum
    }
}
