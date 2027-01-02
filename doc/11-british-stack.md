# British stack

In the early 1960s a London shop run by Jim Marshall copied the [Fender Bassman](10-tweed-bassman.md)
and sold it as a "head", an amplifier without speakers, to stand on a closed box of them. Small
changes to the copy, and then larger ones, made the sound of British rock.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## The JTM45

<div class="synth" data-instrument="jtm45">
<button type="button" class="start">Start the JTM45</button>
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Presence <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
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

It is nearly the Bassman. The first valve has more gain, the bright capacitor is five times the
size and the treble one a little bigger, and the speaker's signal is fed back from a different winding of the
transformer: nearly **three times as much feedback**. So it stays cleaner and tighter than the
Bassman, and then breaks up more suddenly.

Eric Clapton's playing on *Blues Breakers* (1966) is so tied to Marshall's combo version of this
amp that the combo is [known by the album's name](https://en.wikipedia.org/wiki/Marshall_Bluesbreaker).

<div class="clip" data-video="t6v1nROcR9Y" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=t6v1nROcR9Y">Open the recording on YouTube</a></p>
</div>

## The "Plexi"

<div class="synth" data-instrument="plexi">
<button type="button" class="start">Start the Plexi</button>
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Presence <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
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

The 100 watt model 1959, nicknamed for its plastic front panel. The bright channel now throws bass
away from the very first valve and boosts treble around the volume control, the tone controls are
revalued, and four large output valves give far more power. Because little bass goes in, it can be
driven hard without turning to mud.

*Eruption* (1978) was [played through a 1968 Super Lead](https://en.wikipedia.org/wiki/Eruption_(instrumental)),
along with effects, a phaser and echoes. The [signal chain](13-signal-chain.md) has a
[phaser](24-stompboxes.md) and a [tape echo](25-compressor-echo.md).

<div class="clip" data-video="M4Czx8EWXb0" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=M4Czx8EWXb0">Open the recording on YouTube</a></p>
</div>

## Take it apart

The three amps are one circuit with three lists of parts. Here they are.

```rust,ignore
{{#include ../crates/dsp/src/head.rs:designs}}
```

Read them beside the [Bassman's page](10-tweed-bassman.md), which explains each stage.

- **First cathode.** A small capacitor under it, as in the Plexi, lets the valve amplify only the
  higher notes fully.
- **Coupling and bright capacitors.** Together they decide how much bass reaches the second valve,
  and so whether distortion is thick or sharp.
- **Slope resistor.** Lowering it from 56 kΩ to 33 kΩ moves the tone controls' dip up and makes it
  shallower: more middle.
- **Feedback.** More of it means less gain and a flatter, firmer sound, until the valves run out.

## What is simpler than the real thing

- The speakers are modelled by hand unless you load your own, and the transformers' figures are
  typical ones; see the [small combo](09-tweed-deluxe.md).
- KT66 valves are computed as the 6L6 they resemble. The Plexi's four EL34s are two doubled ones.
- The output stages' bias, supply and transformer ratios are typical figures, not from one amp.
  The Plexi's feedback is taken from the 8 Ω winding; its schematic is hard to read there.
- The normal channel is left out, apart from the resistor it hangs on the bright one.
- Plexi preamp voltages fall within 20% of
  [Rob Robinette's figures](https://robrobinette.com/How_the_Marshall_JCM800_Works.htm), except one
  inverter plate, 211 V against 175 V: the sheet's two matched triodes draw unequal currents.
  The JTM45 has no such check.
- Both heads' preamps, phase inverters (with the feedback loop open) and output stages agree with
  the circuit simulator [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas
  and the same simplifications. The closed loop has not been run in it, and nothing has been
  compared with a real amplifier.

**The real thing is dangerous.** These supplies are 400 to 500 volts, and stay charged after the
amp is unplugged. This page is no guide to building or repairing one.

## Exercises

1. Give the JTM45 the Bassman's feedback resistor. What is left of the difference?
2. Remove the Plexi's `bright` capacitor, then turn the volume low and high. When did it matter?
3. Why does a closed box of speakers have more thump than an open one?
4. Old Plexis have no master volume. What must a player do to get distortion, and what follows?
