# Solid-state bass head

In 1983 Gallien-Krueger brought out the 800RB: 300 watts of transistors, a tone control with four
bands, and one transistor set aside to sound a little like a valve. This is its full-range mode,
into four 10-inch speakers.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="gk">
<button type="button" class="start">Start sound</button>
<p>
<label>Plug in <select data-control="2">
<option value="5">bass guitar</option>
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">your recording</option>
</select></label>
<label>Recording <input type="file" class="recording" accept="audio/*"></label>
</p>
<p>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.55"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Hi-mid <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Lo-mid <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Boost <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
</p>
<p>
<label>Lo cut (out, in) <input type="range" data-control="12" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Mid contour (out, in) <input type="range" data-control="13" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Hi boost (out, in) <input type="range" data-control="14" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
<p>
<label>Pickup strength <input type="range" data-control="3" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="10">
<option value="0">your keys only</option>
<option value="1">roots and fifths</option>
<option value="2">walking line</option>
<option value="3">riff</option>
</select></label>
<label>Your own speaker (impulse response) <input type="file" class="impulse" accept="audio/*,.wav"></label>
<label>Room level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

## Compare

Flea of the Red Hot Chili Peppers is
[listed as using an 800RB from 1989 to 1995](https://en.wikipedia.org/wiki/Flea_(musician)). "Give
It Away" (1991) falls in those years, but **no source we found says that this amp is on the
record**: take it as the sound of the period, not of this box.

<div class="clip" data-video="Mr_uHJPUlO8" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=Mr_uHJPUlO8">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="gk-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="200"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="0.2" step="0.002" value="0.02"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Boost <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Mid contour (out, in) <input type="range" data-control="13" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### An op-amp instead of a valve

An op-amp has two inputs and drives its output to wherever makes them equal. Its gain is then set
by two resistors alone, and it is clean until it reaches its supply. A tone band is a pot between
the input and the output, with capacitors that let it act on only some pitches:

```rust,ignore
{{#include ../crates/dsp/src/gk.rs:mid}}
```

"Mid contour" is one more stage, whose feedback takes the middle out:

```rust,ignore
{{#include ../crates/dsp/src/gk.rs:contour}}
```

### The boost transistor

A junction field-effect transistor passes a current that grows as the square of its gate voltage
above "pinch-off":

$$
I_D = \beta\,(V_{GS} - V_P)^2
$$

A square is not a straight line. One half of a wave is stretched and the other squashed, which
adds the even harmonics that valve stages are liked for. Turn **Boost** up and watch the spectrum.

```rust,ignore
{{#include ../crates/dsp/src/jfet.rs:jfet}}
```

```rust,ignore
{{#include ../crates/dsp/src/gk.rs:boost}}
```

### Power

A transistor power amplifier needs no transformer, and it feeds back so much of its output that
the speaker hardly disturbs it. It is clean up to its supply voltage and then stops dead:

```rust,ignore
{{#include ../crates/dsp/src/gk.rs:power}}
```

## Checked against the factory manual

The values are from Gallien-Krueger's
[service manual](https://el34world.com/charts/Schematics/files/Gallien_krueger/Gallien_krueger_800rb_sm1.pdf),
which lists what a meter should read with 2 mV at 200 Hz going in. The model's readings are within
20% of each. The transistor's two figures are not in the manual: they are chosen so that its
resting voltage and gain come out as printed.

## What is simpler than the real thing

- Op-amps are ideal: they never reach their supply.
- The power amplifier is only the line above. The real one has two, for woofers and a horn, with a
  crossover between them; this is the full-range setting.
- The preamp agrees with the circuit simulator [ngspice](https://ngspice.sourceforge.io/) given
  the same transistor law. Nothing has been compared with a real amp.
- The speakers are modelled by hand unless you load your own.

## Exercises

1. With a quiet tone, move **Boost** from 0.2 to 1 and watch the second harmonic.
2. Play the riff with the contour in and out. Where did the middle go?
3. Change the source's 100 Ω resistor to 1 kΩ. What happens to the gain, and to the distortion?
