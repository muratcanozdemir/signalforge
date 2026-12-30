# Vocoder

The robot voice. A synthesizer plays the notes, and speech decides how loud each part of its
spectrum is from moment to moment, so the synthesizer seems to say the words.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="vocoder">
<button type="button" class="start">Start sound</button>
<p>
<label>Speaker <select data-control="0">
<option value="0">the built-in talker</option>
<option value="1">your recording</option>
</select></label>
<label>Recording <input type="file" class="recording" data-source="1" accept="audio/*"></label>
</p>
<p>
<label>Bands <input type="range" data-control="1" min="4" max="24" step="1" value="16"> <output></output></label>
<label>Wave (saw, pulse) <input type="range" data-control="2" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Hiss <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Smoothing <input type="range" data-control="4" min="2" max="200" step="1" value="20"> <output></output> ms</label>
<label>Shift <input type="range" data-control="5" min="-12" max="12" step="1" value="0"> <output></output> semitones</label>
<label>Speech heard <input type="range" data-control="6" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Plays <select class="plays" data-control="8">
<option value="0">your keys only</option>
<option value="1">minor chords</option>
<option value="2">major chords</option>
<option value="3">low drone</option>
</select></label>
</p>
</div>

Hold a few keys, or set **Plays**. The built-in talker speaks nonsense syllables. For real words,
record yourself with any recorder and choose the file: it is read in your browser and goes
nowhere. Up to a minute is used, and it repeats.

Turn **Speech heard** up to hear what is being said to the machine.

## Compare

Kraftwerk's *The Robots* (1978) is one of the best known vocoder voices.

<div class="clip" data-video="SGex55Sxi6A" data-start="0" data-end="60">
<p><a href="https://www.youtube.com/watch?v=SGex55Sxi6A">Open the recording on YouTube</a></p>
</div>

## Take it apart

Homer Dudley built the first vocoder at Bell Labs in the 1930s, to send speech down a telephone
line in less room. The loudness of a few bands changes slowly, far more slowly than the sound
itself, so it is cheap to send. The far end makes a buzz of its own and shapes it. Musicians took
the same machine and fed it a chord in place of the buzz.

### Two rows of filters

The speech and the synthesizer each go through a bank of band-pass filters with the same
centres, spaced by equal ratios from 150 Hz to 7 kHz. Each filter is the one that rings the drums
of the [drum machine](06-drum-machine.md), used twice over for steeper sides.

```rust,ignore
{{#include ../crates/dsp/src/vocoder.rs:band}}
```

### The loudness of each

The speech in each band is made positive and smoothed, which follows its loudness. That figure
then turns the synthesizer's band up and down.

```rust,ignore
{{#include ../crates/dsp/src/vocoder.rs:vocode}}
```

Set **Bands** to 4 and then 24. With four, you can tell that something is speaking. With more,
there is enough shape in the spectrum to tell vowels apart. Now raise **Smoothing**: the
loudness follows too slowly, and the syllables run into one another.

### What has no pitch

An "s" or an "f" is hiss, with its energy high up. A saw wave has little there, so noise is added
to the synthesizer in the bands above 3 kHz. Set **Hiss** to 0 and listen to the consonants go.

### The built-in talker

With no recording, the speaker is the singer of [page 21](21-singing-voice.md) saying syllables
in one flat note, each with a burst of noise in front where a consonant would be.

```rust,ignore
{{#include ../crates/dsp/src/vocoder.rs:talker}}
```

Waveguide's [voice call](https://muratcanozdemir.github.io/waveguide/capstone-voice.html) sends
speech the way Dudley meant to, with a modern way of describing its shape.

## What is simpler than the real thing

Studio vocoders have better filters and often a switch that hears whether the speech is voiced.
Here the hiss is mixed in all the time. There is no microphone input, so you cannot talk into it
live.

## Exercises

1. Why must the bands be spaced by equal ratios rather than equal steps?
2. Set **Shift** to 12. What happens to the vowels, and why does the pitch not change?
3. Every other band is turned upside down before they are added. Take that out: what happens to a
   sound that falls between two bands?
4. How many numbers a second would it take to send sixteen band levels, and how does that compare
   with the speech itself?
