# Big bass head

The Ampeg SVT of 1969 was built to be heard in an arena: a 300-watt valve head, six large output
tubes, and tall closed boxes of eight 10-inch speakers. Plug the bass guitar in.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="svt">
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Mid-range <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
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

The mid-range control does nothing at 0.5. Use headphones: small speakers hardly reproduce the
lowest notes.

## Compare

The Rolling Stones took the first SVT prototypes on their 1969 American tour, and
[played all their guitars and basses through them](https://en.wikipedia.org/wiki/Ampeg). *Get Yer
Ya-Ya's Out!* was recorded on that tour, so this is very probably the sound of those prototypes,
though the source does not speak of the album itself, and the whole band was on them.

<div class="clip" data-video="n5unQhz2-I8" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=n5unQhz2-I8">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="svt-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="80"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.05"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Mid-range <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### Power

Loudness comes from voltage and current together. Here the plates sit at about 650 volts and three
tubes stand side by side on each side of the transformer. The screens hang from a tap halfway up
the supply. The supply has solid-state rectifiers and a large reservoir, so it hardly sags: the
amp stays clean and hits at once, where the [small tweed](09-tweed-deluxe.md) gives way.

### Driving the output tubes

Six grids are a heavy load, so two more stages stand between the inverter and the output: a gain
stage on each side, and a follower that holds the grids directly, with no coupling capacitor.
The inverter is the "cathodyne" of the small tweed.

```rust,ignore
{{#include ../crates/dsp/src/svt.rs:inverter}}
```

```rust,ignore
{{#include ../crates/dsp/src/svt.rs:driver}}
```

### Bass and treble

The same kind of network as in the [studio combo](15-bass-combo.md). The treble control's small
capacitor puts its reach high, above a few kilohertz.

```rust,ignore
{{#include ../crates/dsp/src/svt.rs:stack}}
```

### Feedback

```rust,ignore
{{#include ../crates/dsp/src/svt.rs:loop}}
```

The other amps solve their inverter together with a guess at the speaker. With this much power and
clipping, that guess swung wildly from one sample to the next, so here the speaker's signal simply
arrives a sample late, through a filter for what the transformer can pass.

## What is simpler than the real thing

- The values are from a hobbyist's drawings, not Ampeg's own sheet:
  [preamp](https://www.drtube.com/schematics/ampeg/svtpre-jp.gif) (1972) and
  [power amplifier](https://www.drtube.com/schematics/ampeg/svt6550-jp.gif) (1970). Channel one
  only, without its "ultra low" and "ultra high" switches.
- **The mid-range is not the real circuit.** The amp uses a tapped coil inside a feedback loop,
  with a three-way switch for its pitch. Here it is one peak or dip at 800 Hz, and the stages
  around it are a fixed gain.
- The drawings give no supply voltages, output transformer load or tube figures for the drivers.
  650 volts, 1.9 kΩ plate to plate, and a 12BH7 taken as a 12AU7 passing twice the current are
  assumptions, as are the tone pots' tapers and the bias.
- The driver followers are ideal, and diodes hold the output plates above zero volts.
- The preamp, inverter, drivers and output stage agree with the circuit simulator
  [ngspice](https://ngspice.sourceforge.io/) given the same formulas and simplifications. The
  closed feedback loop has not been run in it, and nothing has been compared with a real amp.
- The speakers are modelled by hand unless you load your own.

**The real thing is dangerous.** This amp's supply is well over 600 volts, and it can stay charged
after it is unplugged. This page is no guide to building or repairing one.

## Exercises

1. Turn the volume up here and on the [studio combo](15-bass-combo.md). Which starts to distort
   sooner, and why?
2. Change `tap` in `SVT_POWER` from 0.5 to 0.7. What happens to the power and the supply?
3. Set `FEEDBACK_HZ` to 500. What changes, and at which pitches?
