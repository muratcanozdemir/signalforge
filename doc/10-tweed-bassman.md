# Big tweed combo

The Fender Bassman, circuit 5F6-A, was built in the late 1950s for bass players. Guitarists took
it over. It is louder and firmer than the [small one](09-tweed-deluxe.md), has the three tone
controls that most amps since have copied, and was the starting point for
[Marshall's first amplifier](https://en.wikipedia.org/wiki/Fender_Bassman).

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="bassman">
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Presence <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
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

The title track of Buddy Guy's *Damn Right, I've Got the Blues* (1991). Guitar World reports that
Guy
[plugged a Stratocaster straight into a 1958 tweed Bassman](https://www.guitarworld.com/features/the-secrets-behind-buddy-guys-tone-on-damn-right-ive-got-the-blues)
with no effects, using the bright channel, which is the one computed here. The article gives the
settings as everything near the top except the bass, set low. Try volume 1, treble 0.9, middle 1,
bass 0.15 and presence 1.

<div class="clip" data-video="QUKC-RHuJhQ" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=QUKC-RHuJhQ">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="bassman-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="220"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.05"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

The valves are the same kind of thing as in the [small combo](09-tweed-deluxe.md). Three ideas are
new.

### The cathode follower

A valve whose output is taken from its cathode gives no extra voltage, but it can drive a heavy
load. It is wired straight to the plate before it, and when that stage is pushed, the follower
squashes the tops of the wave in a soft way that players like.

```rust,ignore
{{#include ../crates/dsp/src/head.rs:follower}}
```

### The tone stack

Three pots and three capacitors, with no valve of their own. The small capacitor carries the
treble; the two larger ones shape bass and middle. The controls pull on one another, and even with
all three at the middle there is a dip in the mids.

```rust,ignore
{{#include ../crates/dsp/src/head.rs:stack}}
```

### Feedback from the speaker

Two valves share a "tail" resistor. One gets the signal; the other gets a sample of what the
speaker is doing. The pair amplifies the difference, so the amp corrects its own errors: less
gain, but firmer and cleaner until it runs out. **Presence** removes high frequencies from the
sample, and what is not fed back comes out louder.

```rust,ignore
{{#include ../crates/dsp/src/head.rs:pair}}
```

The speaker loads this amp as it does the [small one](09-tweed-deluxe.md), and here the loop
fights back: where the speaker would make the voltage rise, the feedback holds it down.

A loop like this cannot wait. If the speaker's signal arrives even one sample late, an amp with
much feedback starts to sing by itself. So the inverter's circuit is solved together with a
stand-in for the output stage: a guess at where the speaker's voltage is heading, and how much
the inverter will move it.

```rust,ignore
{{#include ../crates/dsp/src/head.rs:loop}}
```

### A stiffer power supply

The output valves have a fixed negative voltage on their grids instead of a cathode resistor, and
the supply has a lower resistance and more than twice the reservoir. It sags less, so notes hit
harder.

For what a frequency response can say about a tone stack, and why it cannot describe distortion, see Waveguide's chapter on [linear time-invariant systems](https://muratcanozdemir.github.io/waveguide/04-lti-systems.html).

## What is simpler than the real thing

- The speakers are modelled by hand unless you load your own; see the
  [small combo](09-tweed-deluxe.md) for them and for the transformer and speaker load.
- In the feedback loop the output stage is taken to respond as it does when quiet, and corrected
  a sample later.
- The normal channel is left out, apart from the resistor it hangs on the bright one.
- The valve figures are published typical ones.
- The resting voltages are checked against
  [the maker's schematic](https://robrobinette.com/images/Guitar/Bassman/5F6A_Annotated_Fender_Schematic.pdf)
  and fall within its 20%, except at the phase inverter's cathodes: about 42 V here against 34 V
  printed. The schematic's own plate voltages imply more than 34 V there.
- The preamp, phase inverter (with the feedback loop open) and output stage agree with the circuit
  simulator [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas and the same
  simplifications. The closed loop has not been run in it, and nothing has been compared with a
  real amplifier.

**The real thing is dangerous.** This amp's supply is over 400 volts, and it can stay charged
after it is unplugged. This page is no guide to building or repairing one.

## Exercises

1. With the middle control at 0 and then at 1, find which pitches change. What is the middle
   capacitor doing in each case?
2. Compare the presence control at 0 and 1 with a quiet note, then with the volume full. Why does
   it do less when the amp is flat out?
3. Make `dropper` and `rectifier` in `BASSMAN_POWER` the same as in `DELUXE`. What changes?
4. Change the slope resistor from 56 kΩ to 33 kΩ, as British amps did. What happens to the mids?
