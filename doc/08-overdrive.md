# Overdrive pedal

The small green box in front of a great many amplifiers: the Ibanez TS808 Tube Screamer. It is the
first page built the way the amps will be: from the circuit, solved sample by sample.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="overdrive">
<button type="button" class="start">Start sound</button>
<p>
<label>Drive <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Tone <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Level <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Pedal (off, on) <input type="range" data-control="3" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="4">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

The [plucked guitar](07-plucked-guitar.md) is plugged in. Play one note, then two together, and
switch the pedal off and on.

## Compare

The opening of Stevie Ray Vaughan's *Texas Flood* (1983) is often tied to this pedal.
[Vintage Guitar](https://www.vintageguitar.com/17590/ibanez-tube-screamer/) says so, but it is
disputed: other research holds that Vaughan's released recordings do not have a TS808 on them.
What you hear is also a large tube amp turned up.

<div class="clip" data-video="rklid5N3sI8" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=rklid5N3sI8">Open the recording on YouTube</a></p>
</div>

## Take it apart

Feed it a plain sine and watch the wave.

<div class="synth" data-instrument="overdrive-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="1" min="80" max="2000" step="10" value="440"> <output></output> Hz</label>
<label>Input <input type="range" data-control="2" min="0.01" max="1" step="0.01" value="0.1"> <output></output> V</label>
<label>Drive <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Tone <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

1. **Input 0.01 V.** Still nearly a sine.
2. **Raise the input.** The tops round off, and odd harmonics appear: clipping.
3. **Pitch 80 Hz, then 1000 Hz**, at the same input. The low note clips far less.

### The clipping stage

An **op-amp** drives its output however it must to make its two inputs equal. Here the output
comes back to the minus input through a resistor, so the gain is $1 + Z_f / Z_g$: the feedback
impedance over the impedance to ground.

Two **diodes** sit across the feedback resistor. Below about half a volt they barely conduct. Above
it they conduct ferociously, the feedback impedance collapses, and the gain falls towards one. So
the wave is squeezed, not cut off, and the clean signal is still underneath: the output is the
input **plus** the voltage across the diodes.

The capacitor to ground makes $Z_g$ large at low frequencies, so bass is amplified, and clipped,
much less than the middle. That is the pedal's famous "mid hump", and why chords stay clear.

```rust,ignore
{{#include ../crates/dsp/src/overdrive.rs:netlist}}
```

### Solving the circuit

The program writes Kirchhoff's current law at every node: what flows in flows out. That gives one
linear equation per node. A capacitor, over one small step of time, behaves like a resistor beside
a current source:

```rust,ignore
{{#include ../crates/dsp/src/circuit.rs:stamp}}
```

The linear equations change only when a knob moves, so they are solved once and kept. That leaves
the diodes. A diode is not linear: its current depends on its voltage, and its voltage on its
current. **Newton's method** guesses the voltage, replaces the curve with the tangent there,
solves, and repeats. Only the diode voltage takes part, which makes it quick:

```rust,ignore
{{#include ../crates/dsp/src/circuit.rs:newton}}
```

### Running faster than the sound

Clipping makes harmonics far above what 48,000 samples a second can hold, and they fold back as
wrong notes. So the clipper runs four times as fast, and a filter removes the excess before the
rate is brought down:

```rust,ignore
{{#include ../crates/dsp/src/resample.rs:oversample}}
```

For why harmonics above half the sample rate come back as wrong notes, see Waveguide's chapter on [sampling](https://muratcanozdemir.github.io/waveguide/06-sampling.html).

## What is simpler than the real thing

The op-amp is ideal, the input and output buffer transistors are left out, and the diode values are
typical ones. The clipping stage is checked against its own equations, solved another way, and
against the circuit simulator [ngspice](https://ngspice.sourceforge.io/). It has not been compared
with a pedal.

## Exercises

1. What is the gain for tiny signals at 1 kHz with drive at 0, and at 1?
2. Remove one diode. What happens to the spectrum, and why?
3. Set oversampling to 1 and play a high note hard. Find an aliased line.
4. Why does the tone control barely change a low note?
