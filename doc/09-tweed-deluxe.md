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

Start with volume near 0.3 and pick notes, then turn it to 0.8 and hit two strings together.
**Plays** makes the guitar strum or pick by itself, which leaves your hands for the knobs. It repeats until you press **Stop playing**.

A recording should be a **dry** one, straight from an instrument. It stays in your browser, and
the first minute is played round and round.

The built-in speakers are drawn by hand. **Your own speaker** takes an impulse response instead,
and you can [measure one](28-measure-speaker.md).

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

The two valves pull a transformer's primary in turn, and behind the transformer is the speaker.
How far the voltage swings depends on what the speaker does with the current, so the two are
solved together at every sample.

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

### The speaker as a load

A speaker is not a resistor. At the bass note where its cone resonates it takes little current for
a lot of voltage, and higher up its coil does the same. A valve like these gives out current more
than it gives out voltage, so the amp pushes harder at exactly those pitches, and clips
differently there.

Each part of the speaker is a resistor, coil or capacitor, turned into one step's arithmetic:

```rust,ignore
{{#include ../crates/dsp/src/power.rs:parts}}
```

```rust,ignore
{{#include ../crates/dsp/src/power.rs:speaker}}
```

The transformer adds its own inductance, which lets the lowest notes slip past the speaker, and an
iron core that can only hold so much:

```rust,ignore
{{#include ../crates/dsp/src/power.rs:core}}
```

### What the microphone hears

A guitar speaker is far from an even loudspeaker. Its cone breaks up into patterns that make a row
of sharp peaks and dips, and it gives up near 5 kHz. Each cabinet here is ten such peaks and dips,
a box resonance, a steep fall, and two late copies of the sound: from the back of an open box, or
off its edges.

```rust,ignore
{{#include ../crates/dsp/src/cabinet.rs:cabinet}}
```

These curves are typed in by hand. To hear a measured cabinet, load an **impulse response** of one:
a recording of what comes back from a single click. Every sample of the amp's output then sets off
a copy of that recording, and they add up. This is **convolution**, and it gives exactly the
cabinet, microphone and position that were measured. Your file stays in your browser; use one
without any speaker impedance added, because the amp here already has it.

```rust,ignore
{{#include ../crates/dsp/src/cabinet.rs:convolve}}
```

Why one click is enough to know everything a cabinet does is the subject of Waveguide's chapter on
[linear time-invariant systems](https://muratcanozdemir.github.io/waveguide/04-lti-systems.html).
It holds for the speaker only as long as it does not distort.

## What is simpler than the real thing

Read this before trusting your ears over a real one.

- The built-in speakers and microphone are modelled by hand, not measured from any.
- The speaker's figures are typical ones. Its cone's breakup is in the sound but not in the load.
- The transformer's losses at high pitches are left out. They lie above where the speaker gives up.
- A speaker does not distort here, and the room around it is silent.
- The second channel's controls, which interact with the first on a real 5E3, are left out, and
  the tone control is simplified.
- The valve figures are published typical ones, not measured from any tube.
- The preamp, phase inverter and output stage, with its transformer and speaker load, agree with
  the circuit simulator [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas
  and the same simplifications. That checks the wiring and the arithmetic, not the formulas.
  Nothing has been compared with a real amplifier. The resting voltages are checked against
  [published ones](https://robrobinette.com/How_The_5E3_Deluxe_Works.htm).

**The real thing is dangerous.** A valve amplifier holds several hundred volts, and its
capacitors can stay charged after it is unplugged. This page is no guide to building or repairing
one.

## Exercises

1. Put a 12AX7 in place of the 12AY7. How much sooner does it distort?
2. The cathodyne's gain is just under 1 on each side. Why can it not be more?
3. Raise `rectifier` in `DELUXE` and listen to a chord. What changes, and over what time?
4. Why do the two output valves cancel each other's even harmonics?
