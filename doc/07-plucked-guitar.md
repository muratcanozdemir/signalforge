# Plucked guitar

A clean electric guitar, from a surprisingly small idea: a loop that remembers one period of
sound. From here on it is also what you play through the amps.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="guitar">
<button type="button" class="start">Start sound</button>
<p>
<label>Picking point <input type="range" data-control="0" min="0.05" max="0.5" step="0.01" value="0.15"> <output></output></label>
<label>Pickup place <input type="range" data-control="1" min="0.05" max="0.5" step="0.01" value="0.2"> <output></output></label>
<label>Brightness <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.7"> <output></output></label>
<label>Sustain <input type="range" data-control="3" min="0.3" max="10" step="0.1" value="4"> <output></output> s</label>
<label>Volume <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Tone <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Plays <select data-control="6">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

Six strings, so six notes at once. Hold a key to let its string ring. Both places are measured
from the bridge, as a fraction of the string.

## Compare

Dire Straits' *Sultans of Swing* (1978) is a famous clean Stratocaster, played with the fingers.
Which [pickup setting](https://guitarearo.substack.com/p/mark-knopfler-sultans-strat-not-out-of-phase)
made it is still argued over. It also has an amplifier and a player in it, and this page has neither.

<div class="clip" data-video="89Qg_gYqkys" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=89Qg_gYqkys">Open the recording on YouTube</a></p>
</div>

## Take it apart

### The string

A pluck sends a shape along the string. It reflects at one end, then the other, and is back after
one period. So the program keeps one period of samples in a **delay line** and feeds the end back
to the start. That is the whole of Karplus and Strong's 1983 method.

A real string loses its high harmonics first. Averaging each sample with the one before does the
same, a little on every trip.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:string}}
```

### The pluck

The loop starts full of noise: every harmonic at once, which the loop then sorts out, keeping only
those that fit a whole number of times.

Where you pick matters. A string plucked at its middle cannot sound its second harmonic, which
needs the middle to stay still. Try a **picking point** of 0.5, then 0.1.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:pluck}}
```

### The pickup

A magnetic pickup hears only the string above it. At a fraction $\beta$ from the bridge, harmonic
$n$ moves by $\sin(\pi n \beta)$, so every harmonic with $n\beta$ a whole number is silent there.
Near the bridge the sound is thin and bright, and towards the neck it is full and round. That is
what the switch on a guitar chooses.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:pickup}}
```

For what a spectrum is, for sounds that do not repeat, see Waveguide's chapter on [the Fourier transform](https://muratcanozdemir.github.io/waveguide/03-fourier-transform.html).

## What is simpler than the real thing

No pickup coil resonance, no wood, no string stiffness, no sliding or bending, and the strings do
not excite one another.

## Exercises

1. Which harmonics vanish with the pickup at 0.2? Check on the spectrum.
2. Why must the delay line be shortened when the averaging is added?
3. Add two pickups and mix them. What is the "in-between" sound made of?
4. Give the string stiffness with an all-pass filter in the loop. How does the pitch of the upper
   harmonics change?
