# Blackface combo

Fender's amps of 1963 to 1967 had black control panels, and the sound that goes with them: little
middle, glassy highs, a spring reverb and a tremolo. This is the vibrato channel of the Deluxe
Reverb, circuit AB763, into one 12-inch speaker.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="blackface">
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Reverb <input type="range" data-control="15" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Tremolo speed <input type="range" data-control="16" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Tremolo intensity <input type="range" data-control="17" min="0" max="1" step="0.05" value="0"> <output></output></label>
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

Stevie Ray Vaughan's "Lenny" comes from *Texas Flood* (1983). Vaughan is well known for using
blackface Fenders, among them a pair of Vibroverbs, which are relatives of this amp. **No source
we checked says which amp is on this song**, and none ties it to a Deluxe Reverb: listen for the
family sound, not for this box.

<div class="clip" data-video="4yB1Pj2r5s4" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=4yB1Pj2r5s4">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="blackface-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="440"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.1"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Reverb <input type="range" data-control="15" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Tremolo intensity <input type="range" data-control="17" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### The scoop

The tone stack is the one in the Bassman's family, moved: it hangs straight off the first tube's
plate, and the middle control has become a fixed 6.8 kΩ. What is left is a dip in the middle that
no knob removes.

```rust,ignore
{{#include ../crates/dsp/src/blackface.rs:stack}}
```

### Splitting and mixing

After the second tube the signal goes two ways. One goes through 3.3 MΩ, which wastes most of it.
The other drives the springs, comes back through two more tubes and joins the first at the next
grid. **Reverb** sets only how much comes back.

```rust,ignore
{{#include ../crates/dsp/src/blackface.rs:split}}
```

### The spring

A wave takes a few hundredths of a second to travel down a spring, and high pitches and low ones
do not travel equally fast. So a click comes back as a short chirp, then again, more smeared each
time. The model is a delay line with a chain of "all-pass" filters, which change when each pitch
arrives but not how strong it is:

```rust,ignore
{{#include ../crates/dsp/src/spring.rs:spring}}
```

### Tremolo

An oscillator lights a small neon lamp, the lamp shines on a resistor whose resistance falls in
light, and that resistor pulls the signal to ground. Nothing in the signal's path oscillates.

```rust,ignore
{{#include ../crates/dsp/src/blackface.rs:tremolo}}
```

### The inverter and the output

A 12AT7 long-tailed pair with feedback from the speaker, then two 6V6 tubes with a fixed negative
voltage on their grids, unlike the [tweed Deluxe](09-tweed-deluxe.md), which lets a cathode resistor
set it. The same tubes stay cleaner and louder.

```rust,ignore
{{#include ../crates/dsp/src/blackface.rs:pair}}
```

## What is simpler than the real thing

- The springs are two delay lines. Their times, ringing and loudness are chosen by ear and from
  typical figures, not measured from a tank, and the transformer that drives them is a resistor.
- The tremolo's lamp and light-dependent resistor are a guess at their behaviour, and the
  intensity pot is wired more simply.
- The other channel is idle: it appears only as a load.
- The circuits agree with the circuit simulator [ngspice](https://ngspice.sourceforge.io/), and
  the resting voltages are within 20% of those on Fender's schematic. Nothing has been compared
  with a real amp.
- The speaker is modelled by hand unless you load your own.

> **Danger.** A real valve amp holds hundreds of volts, even unplugged. Do not open one.

## Exercises

1. With the tone at 500 Hz, turn **Bass** and **Treble** down. How much is left?
2. Turn **Reverb** up and pick one short note. Count the echoes.
3. Set `DISPERSION` to 0. What does the spring sound like now?
4. Raise the volume with intensity up. Does the tremolo still go as deep once the amp clips?
