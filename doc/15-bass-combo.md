# Studio bass combo

The Ampeg B-15 Portaflex, from 1960 on, was a bass amp that lived in recording studios: a small
valve amp on a closed box with one 15-inch speaker. This page is the B-15NC of the mid-1960s,
with a bass guitar to plug into it.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="b15">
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

Small computer and phone speakers hardly reproduce the lowest notes: use headphones.

## Compare

Aerosmith's "Walk This Way" (1975). The engineer, Jay Messina, is reported to have told *Mix* that the bass went
through a B-15, recorded both with a microphone and straight from the amp, as
[Guitar Center's history of the amp](https://www.guitarcenter.com/riffs/gear-tips/amplifiers--effects/history-of-the-ampeg-b-15-portaflex-bass-amp)
also relates. So what you hear is the amp mixed with a more direct sound, among a loud band.

<div class="clip" data-video="4c8O2n1Gfto" data-start="0" data-end="25">
<p><a href="https://www.youtube.com/watch?v=4c8O2n1Gfto">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="b15-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="80"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.05"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### The bass guitar

It is the [plucked guitar](07-plucked-guitar.md)'s string and pickup, with four strings tuned an
octave lower, the lowest at 41 Hz. A finger is softer and quieter against the string than a pick,
so the pluck is smoothed more and has less scrape.

### Bass and treble

Unlike the [big tweed](10-tweed-bassman.md)'s three controls, these two work at the ends of the
range and leave each other nearly alone. A capacitor across each half of the bass pot lets high
notes past it whatever its setting; the treble pot sits between capacitors too small to pass low
ones.

```rust,ignore
{{#include ../crates/dsp/src/portaflex.rs:stack}}
```

### The paraphase inverter

The output valves need two copies of the signal, one upside down. Here one triode amplifies the
signal, and a second amplifies what is left when the two plates are compared across a pair of
nearly equal resistors. If the second copy were too large, the leftover would change sign and pull
it back, so the two settle close to equal.

```rust,ignore
{{#include ../crates/dsp/src/portaflex.rs:paraphase}}
```

The speaker's voltage returns to the first cathode, the same
[feedback](10-tweed-bassman.md#feedback-from-the-speaker) as in the bigger amps.

For what a filter does to a signal, see Waveguide's chapter on
[linear time-invariant systems](https://muratcanozdemir.github.io/waveguide/04-lti-systems.html).

## What is simpler than the real thing

- One channel of the two is modelled; the other is there as the resistor it hangs on the first.
- The values come from a
  [redrawing of Ampeg's factory sheet](https://github.com/TheAnalogMaker/circuit-codex/tree/main/amps/b15nc),
  itself marked as a draft. Some of the sheet's figures are hard to read.
- The sheet gives no figure for the output transformer. It is taken as 9 kΩ plate to plate, the
  usual load for two 6L6 biased this way. The pots' tapers are assumed too.
- Plate and supply voltages at rest are within 20% of the sheet's.
- The preamp, inverter and output stage agree with the circuit simulator
  [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas and simplifications.
  The closed feedback loop has not been run in it, and nothing has been compared with a real amp.
- The speaker is modelled by hand unless you load your own.

**The real thing is dangerous.** This amp's supply is over 400 volts, and it can stay charged
after it is unplugged. This page is no guide to building or repairing one.

## Exercises

1. Set the bass control at 0 and at 1 and play the lowest string. How much does it change, and
   does it change the highest?
2. Change the 510 kΩ resistor in the inverter to 470 kΩ. What happens to the two copies' sizes?
3. Remove the capacitor from the output valves' cathode resistor in `PORTAFLEX_POWER`. What do
   you hear?
