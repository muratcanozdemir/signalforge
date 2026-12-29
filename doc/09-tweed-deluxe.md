# Small tweed combo

A little amplifier from the late 1950s with one speaker and two knobs that matter: the Fender
Deluxe, circuit 5E3. Turned up, it stops being clean and starts to sing. Here the valves, the
resistors and the sagging power supply are all computed.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="tweed">
<button type="button" class="start">Start sound</button>
<p>
<label>Plug in <select data-control="2">
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">your recording</option>
</select></label>
<label>Recording <input type="file" class="recording" accept="audio/*"></label>
</p>
<p>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Tone <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Pickup strength <input type="range" data-control="3" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select data-control="10">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
<label>Your own speaker (impulse response) <input type="file" class="impulse" accept="audio/*,.wav"></label>
<label>Room level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Start with volume near 0.3 and pick notes, then turn it to 0.8 and hit two strings together.
A recording should be a **dry** one, straight from an instrument. It stays in your browser, and
the first minute is played round and round.

## Compare

A tweed Deluxe of 1959 has been
[the heart of Neil Young's live rig](https://www.guitarplayer.com/gear/amps/neil-young-the-fender-amp-behind-60-years-of-his-guitar-tone)
for close to 60 years. It does not have quite the output tubes computed here: replacements have
raised its power a little. *Cinnamon Girl* (1969) is a famous example of the player. Which
amplifiers were on that particular recording is not something we could confirm.

<div class="clip" data-video="jREf47BPe5w" data-start="0" data-end="15">
<p><a href="https://www.youtube.com/watch?v=jREf47BPe5w">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="tweed-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="220"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.05"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

With the speaker off you see the amplifier alone. Raise the input and watch the wave go from a
sine, to lopsided, to nearly square.

### The valve

A **triode** has a hot cathode that gives off electrons, a plate that collects them, and a grid
between, which holds them back the more negative it is. A volt on the grid does the work of dozens
of volts on the plate. That is the gain.

```rust,ignore
{{#include ../crates/dsp/src/tubes.rs:triode}}
```

### The preamp

Two gain stages with the volume and tone between them. Each is a valve, a **plate resistor** that
turns its changing current into a changing voltage, and a **cathode resistor** that holds the
cathode a little above the grid.

```rust,ignore
{{#include ../crates/dsp/src/deluxe.rs:front}}
```

The solver finds the resting voltages first. They are what a technician measures on the real amp,
and they come out close: about 110 V across the first plate resistor, 80 V across the second.

### The phase inverter

The two output valves must be driven opposite ways. One triode does it: what it pulls from its
plate resistor it pushes into an equal one under its cathode.

```rust,ignore
{{#include ../crates/dsp/src/deluxe.rs:inverter}}
```

### The output stage

```rust,ignore
{{#include ../crates/dsp/src/power.rs:load}}
```

Two effects here give the amp its feel. The first is **blocking**: a hard note charges the
capacitor in front of each output grid, and for a moment afterwards the valve is starved.

```rust,ignore
{{#include ../crates/dsp/src/power.rs:blocking}}
```

The second is **sag**: the supply's voltage falls under load and creeps back.

```rust,ignore
{{#include ../crates/dsp/src/power.rs:sag}}
```

### The speaker

```rust,ignore
{{#include ../crates/dsp/src/cabinet.rs:cabinet}}
```

## What is simpler than the real thing

Read this before trusting your ears over a real one.

- The output transformer is ideal. It has no inductance, saturation or leakage.
- The speaker is a few filters chosen by hand, and it does not load the output valves.
- The second channel's controls, which interact with the first on a real 5E3, are left out, and
  the tone control is simplified.
- The valve figures are published typical ones, not measured from any tube.
- The preamp, phase inverter and output stage agree with the circuit simulator
  [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas and the same
  simplifications. That checks the wiring and the arithmetic, not the formulas. Nothing has been
  compared with a real amplifier. The resting voltages are checked against
  [published ones](https://robrobinette.com/How_The_5E3_Deluxe_Works.htm).

**The real thing is dangerous.** A valve amplifier holds several hundred volts, and its
capacitors can stay charged after it is unplugged. This page is no guide to building or repairing
one.

## Exercises

1. Put a 12AX7 in place of the 12AY7. How much sooner does it distort?
2. The cathodyne's gain is just under 1 on each side. Why can it not be more?
3. Raise `RECTIFIER_OHMS` and listen to a chord. What changes, and over what time?
4. Why do the two output valves cancel each other's even harmonics?
