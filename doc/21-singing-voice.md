# Singing voice

A buzz and three or four resonances are enough to say "ah". Move the resonances and it says "ee",
or "oo". Put the same resonances on a guitar and the guitar seems to talk.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="voice">
<button type="button" class="start">Start sound</button>
<p>
<label>First formant <input type="range" data-control="0" min="250" max="850" step="1" value="730"> <output></output> Hz</label>
<label>Second formant <input type="range" data-control="1" min="600" max="2500" step="1" value="1090"> <output></output> Hz</label>
<label>Formant scale <input type="range" data-control="2" min="0.8" max="1.5" step="0.01" value="1"> <output></output></label>
<label>Effort <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato <input type="range" data-control="4" min="0" max="100" step="5" value="40"> <output></output> cents</label>
<label>Vibrato speed <input type="range" data-control="5" min="3" max="8" step="0.1" value="5.5"> <output></output> Hz</label>
<label>Breath <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.15"> <output></output></label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
</p>
</div>

Hold a key to sing, and drag on the pad while you hold it. Several keys make a small choir, with
one mouth between them. A **formant scale** above 1 is a shorter throat, as a child has; below 1,
a longer one.

## Talk box

<div class="synth" data-instrument="talkbox">
<button type="button" class="start">Start sound</button>
<p>
<label>First formant <input type="range" data-control="0" min="250" max="850" step="1" value="730"> <output></output> Hz</label>
<label>Second formant <input type="range" data-control="1" min="600" max="2500" step="1" value="1090"> <output></output> Hz</label>
<label>Mouth moves <input type="range" data-control="9" min="0" max="4" step="0.1" value="1.6"> <output></output> times a second</label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Plays <select class="plays" data-control="10">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

With **Mouth moves** at 0 the mouth is yours: play a note and drag on the pad. Above 0 it opens to
the vowel you chose and closes to "oo" by itself.

## Compare

The crowd call and response that Freddie Mercury led at Live Aid in 1985 is nothing but a voice
on vowels.

<div class="clip" data-video="jGTkfNLRwTg" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=jGTkfNLRwTg">Open the recording on YouTube</a></p>
</div>

Peter Frampton's *Show Me the Way* (1975) is one of the best known
[talk box](https://www.guitarplayer.com/guitarists/how-peter-frampton-discovered-this-oddball-effect-and-overshadowed-the-man-who-pioneered-it)
records. A real talk box pipes the amplifier's sound up a tube into the player's mouth, and a
microphone picks up what comes out.

<div class="clip" data-video="UAynwzutk0A" data-start="0" data-end="40">
<p><a href="https://www.youtube.com/watch?v=UAynwzutk0A">Open the recording on YouTube</a></p>
</div>

## Take it apart

A voice is two things in a row, a **source** and a **filter**. The vocal folds in the throat open
and shut, once for each cycle of the pitch, and chop the air from the lungs into a buzz. The
throat and mouth above them resonate, and pass some of the buzz's harmonics much more strongly
than others. The pitch belongs to the folds and the vowel to the shape of the mouth, and each can
change without the other.

### The buzz

The folds open fairly slowly and snap shut. What matters for the sound is the flow of air,
and the lips radiate its rate of change. The sudden stop when they close is where most of the
high harmonics come from. **Effort** makes the closing faster: compare the spectrum at 0 and 1.

```rust,ignore
{{#include ../crates/dsp/src/voice.rs:glottis}}
```

### The formants

The mouth's resonances are called **formants**, and are numbered from the lowest. The first two
are nearly enough to tell one vowel from another. The first rises as the jaw opens, and the second
as the tongue moves forward, which is why the pad looks like a mouth seen from the left.

```rust,ignore
{{#include ../crates/dsp/src/voice.rs:vowels}}
```

Each formant is a two-pole resonator,

$$y_n = a x_n + b y_{n-1} + c y_{n-2},$$

with $r = e^{-\pi W / f_s}$ for a width of $W$ Hz, $b = 2r\cos(2\pi F / f_s)$, $c = -r^2$ and
$a = 1 - b - c$, which makes its gain at 0 Hz exactly one.

```rust,ignore
{{#include ../crates/dsp/src/voice.rs:resonator}}
```

They stand one after another, so that their gains multiply. That gets the relative strength of the
peaks about right with nothing to adjust.

```rust,ignore
{{#include ../crates/dsp/src/voice.rs:tract}}
```

### The singer

A machine holding one pitch exactly sounds like an organ. A singer's pitch swings a few times a
second, and the swing starts only once the note has settled. A little air escapes past the folds,
which is the breath. Turn **Vibrato** and **Breath** to 0 and listen to the voice become an
instrument.

```rust,ignore
{{#include ../crates/dsp/src/voice.rs:sing}}
```

High notes pose a problem. Their harmonics are far apart, and above the first formant the
fundamental would fall past the resonance and get weak. Trained sopranos open the mouth wider to
move the formant up with the pitch, and so does this one.

## What is simpler than the real thing

Only vowels: no consonants, and so no words. The formants have fixed widths, the nasal passage is
left out, and the folds neither jitter nor crack. The talk box has no tube and no microphone, only
the mouth's resonances on a clipped guitar.

## Exercises

1. Sing a low note and count the harmonics between the first two peaks. Do the same an octave up.
2. Why does "ee" sound thinner than "ah"? Look at where each has its first two formants.
3. With effort at 1, how much stronger is a harmonic near 3 kHz than with effort at 0?
4. Set the formant scale to 1.4 and play low notes. Does it sound like a child singing low, or
   like something else?
