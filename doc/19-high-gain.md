# High-gain head

In the 1980s the sound of distortion moved from the output tubes into the preamp. The Marshall
JCM800 2203 puts one stage more in front than the [British stack](11-british-stack.md), a gain
knob between the first two, and a "master volume" after them all: as much distortion as you like,
at any loudness. This is the American version, with 6550 output tubes, into four 12-inch speakers.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="jcm800">
<button type="button" class="start">Start sound</button>
<p>
<label>Plug in <select data-control="2">
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">your recording</option>
<option value="4">bench tone</option>
<option value="5">bass guitar</option>
</select></label>
<label>Recording <input type="file" class="recording" accept="audio/*"></label>
</p>
<p>
<label>Preamp gain <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Master <input type="range" data-control="18" min="0" max="1" step="0.05" value="0.25"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Presence <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
</p>
<p>
<label>Pickup strength <input type="range" data-control="3" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="10">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
<label>Your own speaker (impulse response) <input type="file" class="impulse" accept="audio/*,.wav"></label>
<label>Room level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

## Compare

[Guitar World's account](https://www.guitarworld.com/features/the-secrets-behind-zakk-wyldes-guitar-tone-on-ozzy-osbournes-no-more-tears)
of Ozzy Osbourne's "No More Tears" (1991) lists two JCM800 2203 heads with 6550 tubes for Zakk
Wylde. It is the writer's statement, with no interview quoted for it. Wylde also had an overdrive
pedal in front and a chorus, so the [signal chain](13-signal-chain.md) comes closer than this page.

<div class="clip" data-video="CprfjfN5PRs" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=CprfjfN5PRs">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="jcm800-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="220"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.1"> <output></output> V</label>
<label>Preamp gain <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Master <input type="range" data-control="18" min="0" max="1" step="0.05" value="0.15"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### The cold clipper

Each tube stage clips when driven hard enough. Here the second one is built to clip early and
lopsidedly:

```rust,ignore
{{#include ../crates/dsp/src/jcm.rs:clipper}}
```

### Master volume

```rust,ignore
{{#include ../crates/dsp/src/jcm.rs:master}}
```

Turn the master up and the output tubes start to clip too, as on the
[British stack](11-british-stack.md), whose inverter and transformer this amp shares.

## What is simpler than the real thing

- Only the "high sensitivity" input is here.
- The resting voltages are within 20% of five printed on the
  [drawing](https://www.drtube.com/schematics/marshall/2203u.gif). Its figure at the second tube's
  plate (220 V) does not fit the others it prints, and the model has about 290 V there.
- The circuits agree with the circuit simulator [ngspice](https://ngspice.sourceforge.io/).
  Nothing has been compared with a real amp.
- The speakers are modelled by hand unless you load your own.

> **Danger.** A real valve amp holds hundreds of volts, even unplugged. Do not open one.

## Exercises

1. With the input at 0.1 V, turn the gain up from 0.1 and watch which harmonics appear first.
2. Change the clipper's 10 kΩ to 1.5 kΩ. What happens to the lopsidedness, and to the sound?
3. Set the gain low and the master high, then the reverse. Which distortion is which?
