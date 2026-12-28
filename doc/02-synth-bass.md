# Fat synth bass

The bass of 1970s funk and most of what came after: the Minimoog synthesizer. Two saw waves a
little out of tune, a square wave an octave below, and a filter that snaps shut after each note.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="bass">
<button type="button" class="start">Start sound</button>
<p>
<label>Cutoff <input type="range" data-control="0" min="40" max="4000" step="10" value="120"> <output></output> Hz</label>
<label>Resonance <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.45"> <output></output></label>
<label>Filter sweep <input type="range" data-control="2" min="0" max="6" step="0.25" value="3.5"> <output></output> octaves</label>
<label>Sweep decay <input type="range" data-control="3" min="0.03" max="2" step="0.01" value="0.25"> <output></output> s</label>
<label>Sub <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.7"> <output></output></label>
<label>Detune <input type="range" data-control="5" min="0" max="30" step="1" value="8"> <output></output> cents</label>
<label>Glide <input type="range" data-control="6" min="0" max="0.5" step="0.01" value="0.05"> <output></output> s</label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Play from <kbd>a</kbd> to <kbd>;</kbd>, or click the keys. Only one note sounds at a time, as on
the original. Hold one key and press another to slide between them.

## Compare

Parliament's *Flash Light* (1977) has one of the best-known synth bass lines. Bernie Worrell
played it on
[several Minimoogs together, by most accounts](https://en.wikipedia.org/wiki/Flash_Light_(song)),
so expect it to be thicker than this one.

<div class="clip" data-video="E5uH1JFcaq8" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=E5uH1JFcaq8">Open the recording on YouTube</a></p>
</div>

## Take it apart

### The filter

A saw wave holds every harmonic, the $n$th at $1/n$ of the first. A **low-pass filter** keeps the
ones below its **cutoff** and weakens those above.

<div class="synth" data-instrument="filter-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="1" min="40" max="1000" step="5" value="110"> <output></output> Hz</label>
<label>Cutoff <input type="range" data-control="2" min="40" max="8000" step="10" value="800"> <output></output> Hz</label>
<label>Feedback <input type="range" data-control="3" min="0" max="3.8" step="0.1" value="0"> <output></output></label>
</p>
</div>

The squares are the predicted harmonics: the saw's, times the filter's gain.

1. **Sweep the cutoff** from high to low. The wave rounds off and the tone darkens.
2. **Raise the feedback.** The harmonic at the cutoff sticks out, the "wow" of a synth sweep.
3. **Watch the lowest line** as you do. It gets quieter: feedback costs bass, on the Moog too.

### Why this filter

Four identical one-pole stages in a row, each $1/(1 + s/\omega_c)$, fall at 24 dB an octave.
Feeding the output back to the input, inverted and multiplied by $k$, gives

$$H(s) = \frac{1}{(1 + s/\omega_c)^4 + k}$$

At $\omega = \omega_c$ each stage turns the phase by 45°, so four turn it by 180° and the inverted
feedback arrives in step with the input. Each stage also shrinks the signal by $\sqrt 2$, four
by 4. So at $k = 4$ the loop gain is exactly one and the filter is an oscillator. At 0 Hz the gain
is $1/(1+k)$: the lost bass.

```rust,ignore
{{#include ../crates/dsp/src/ladder.rs:ladder}}
```

The `tanh` stands for the transistors, which saturate. It is why a resonant ladder sounds round
rather than harsh, and why the self-oscillation does not grow without end.

### The sharp waves

A saw jumps once a cycle. Computed naively, the harmonics above half the sample rate fold back as
notes that do not belong. Rounding the two samples beside each jump removes most of them:

```rust,ignore
{{#include ../crates/dsp/src/osc.rs:blep}}
```

### The snap

The **envelope** opens the filter by some octaves when a key is struck, then lets it fall. Short
decay gives a plucked funk bass; long decay gives a slow "waow". The filter moves, not the volume.

For how filters are designed, see Waveguide's chapter on [filtering](https://muratcanozdemir.github.io/waveguide/05-filtering.html).

## What is simpler than the real thing

The oscillators are ideal shapes and never drift, the envelope is our own, and the filter has one
`tanh` where the circuit saturates in every stage.

## Exercises

1. Set resonance to 1 and sweep to 0. Which pitch does the filter sing, and why?
2. With detune 0, what happens to the movement in the sound? At 8 cents and 55 Hz, how often do
   the two saws cancel?
3. Why does the sub oscillator use a square and not a saw? Look at which harmonics each has.
4. Move the `tanh` out of the code. What breaks at resonance 1?
