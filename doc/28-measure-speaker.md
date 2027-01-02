# Measure your speaker

The speaker colours an amp's sound as much as the circuit does, and the ones built into these
pages are drawn by hand. Here you can put your own in their place: any cabinet, combo, radio or
tin can that you can play a sound through.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Measure it

1. Download the test tone, five seconds of a rising sine.
2. Play it through the speaker, starting **quietly**, while a microphone records. A phone will
   do. Put it a few centimetres from the cone, and keep the room quiet.
3. Give the recording back below.

A sine at full volume can damage a speaker or your ears, and the top of the sweep is the part to
watch. To measure a guitar cabinet by itself, play the tone through a clean power amplifier, not
through a guitar amp's own input, or you measure the amp too. Turn off any automatic gain or
noise removal on the recorder.

Nothing leaves your browser.

<div class="synth" data-instrument="measure">
<button type="button" class="start">Start sound</button>
<p>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Tone <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="10">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

The guitar goes through the [small tweed](09-tweed-deluxe.md) into the speaker you measured.
**Download the response** gives a short WAV file that the "Your own speaker" button on the amp
pages and in the [signal chain](13-signal-chain.md) takes, as does most other guitar software.

This page is a tool, so it has no recording to compare with.

## Take it apart

A speaker in a box is, near enough, **linear**: twice the signal in gives twice the sound out,
and two sounds at once do not disturb each other. Such a thing is described completely by what
it does to a single click, its **impulse response**. Any sound is a row of clicks, so the output
is the sum of that response shifted and scaled for each: a **convolution**.

A single click is a poor thing to measure with, being over before it has carried any energy. A
slow **sweep** visits every pitch for a while:

```rust,ignore
{{#include ../crates/dsp/src/measure.rs:sweep}}
```

In frequency, convolution is multiplication: $Y(f) = H(f)\,X(f)$, where $X$ is the sweep, $Y$
the recording and $H$ the speaker. So divide:

$$
H(f) = \frac{Y(f)\,\overline{X(f)}}{|X(f)|^2}
$$

and turn the result back into a response in time. The fast Fourier transform does both
directions; see Waveguide on the
[Fourier transform](https://muratcanozdemir.github.io/waveguide/03-fourier-transform.html).

```rust,ignore
{{#include ../crates/dsp/src/measure.rs:divide}}
```

The sweep is exponential, each octave taking as long as the last, for a reason set out in Angelo
Farina's *Simultaneous measurement of impulse response and distortion with a swept-sine
technique* (Audio Engineering Society, 2000). A speaker pushed hard also
distorts, and with this sweep the distortion lands **before** the click after dividing, where it
is cut away.

The amps then convolve their output with the response, as on their own pages:

```rust,ignore
{{#include ../crates/dsp/src/cabinet.rs:convolve}}
```

## What this does not tell you

- The response holds the microphone, the room's first reflections and the playing device too.
- Only 43 ms are kept, so a room's echo is cut, and the deepest bass is a little uncertain.
- A speaker's distortion, and its heating at high volume, are not in a linear response.
- The load the speaker puts on a valve amp is a matter of electricity, not sound, and stays the
  built-in amp's.
- A recorder whose clock differs from the player's smears the highest pitches slightly.

## Exercises

1. Measure the same speaker with the microphone at the middle of the cone and at its edge.
2. Why can the division go wrong at pitches the sweep never played?
3. Measure your speaker twice and subtract the responses. What is left?
4. Sweep down instead of up. Where does the distortion land now?
