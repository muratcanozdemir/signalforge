# Warm pad

The soft, wide chords of 1980s pop: the Roland Juno-60, a six-voice synthesizer with one
oscillator a voice and a chorus that hides how little that is.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="pad">
<button type="button" class="start">Start sound</button>
<p>
<label>Cutoff <input type="range" data-control="0" min="60" max="8000" step="20" value="900"> <output></output> Hz</label>
<label>Resonance <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.15"> <output></output></label>
<label>Filter sweep <input type="range" data-control="2" min="0" max="4" step="0.25" value="1"> <output></output> octaves</label>
<label>Attack <input type="range" data-control="3" min="0.002" max="3" step="0.002" value="0.4"> <output></output> s</label>
<label>Release <input type="range" data-control="4" min="0.02" max="5" step="0.02" value="1.2"> <output></output> s</label>
<label>Pulse movement <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Sub <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Chorus (off, I, II) <input type="range" data-control="7" min="0" max="2" step="1" value="1"> <output></output></label>
<label>Volume <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Hold several keys: up to six notes sound at once. Use headphones or two speakers to hear the width.

## Compare

Cyndi Lauper's *Time After Time* (1983) rests on a Juno-60 pad. Rob Hyman, who wrote the song with
Lauper, [has said it started with that pad](https://americansongwriter.com/3-songs-that-use-the-juno-60-the-synthesizer-that-made-80s-pop-music-sound-magical/).

<div class="clip" data-video="7wBgcalM4c4" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=7wBgcalM4c4">Open the recording on YouTube</a></p>
</div>

## Take it apart

### One oscillator that moves

A **pulse wave** is high for part of each cycle and low for the rest. The part is its **width**. At
a half it is a square; narrower, it turns thin and nasal. A slow oscillator moving the width keeps
a held chord from standing still.

```rust,ignore
{{#include ../crates/dsp/src/pad.rs:pwm}}
```

Set **pulse movement** to 0, then 1.

### The chorus

Set **chorus** to off and hold a chord, then switch to I. The dry sound is mixed with a copy of
itself delayed by a few thousandths of a second, and the delay swings slowly.

A changing delay changes pitch. If the delay is $d(t)$, the copy is $x(t - d(t))$, and its
frequency is multiplied by $1 - d'(t)$. Here $d$ swings by about 3.7 ms, up and down once in two
seconds in mode I, so $d' \approx \pm 0.0037$: about 6 cents sharp, then flat. Two slightly
different pitches beat, which we hear as thickness.

The left and right copies swing **opposite** ways, so one side is sharp while the other is flat.
That is the width.

```rust,ignore
{{#include ../crates/dsp/src/chorus.rs:chorus}}
```

A delay rarely falls on a whole sample, so the line is read between two:

```rust,ignore
{{#include ../crates/dsp/src/delay.rs:read}}
```

## What is simpler than the real thing

The original delays the sound in an analogue "bucket brigade" chip, which adds its own filtering
and hiss. Here the delay is clean. The swing speeds and lengths are the commonly quoted ones, not
measured. The Juno's high-pass filter is left out.

## Exercises

1. Mix a sine with a copy delayed by a fixed 2 ms. Which frequencies vanish?
2. Work out the pitch swing for mode II.
3. Give both sides the same swing. What is left of the effect?
4. Six voices each have their own filter. What would one shared filter sound like?
