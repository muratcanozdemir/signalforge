# Chime combo

The Vox AC30 is the other British sound: a combo from around 1960 that jangles. Its makers added a
circuit called **Top Boost**, with its own treble and bass controls, and that is the channel here.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="chime">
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
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Cut <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.2"> <output></output></label>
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

Play single strings and let them ring over one another.

## Compare

The Edge of U2 has long relied on
[an AC30 Top Boost of 1964](https://www.musicradar.com/news/u2-edge-interview-rig-tour-guitars).
*Pride (In the Name of Love)* (1984) is a well-known example of that playing. We could not confirm
which amplifier was on this particular recording. Its echoes come from a pedal that is not
modelled here, though the [signal chain](13-signal-chain.md) has a plain echo.

<div class="clip" data-video="IsJOkVwdaQQ" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=IsJOkVwdaQQ">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="chime-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="220"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="1" step="0.01" value="0.05"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Cut <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.2"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### Where the chime starts

The capacitor after the first valve is tiny, 500 pF. Most of the bass never reaches the volume
control.

```rust,ignore
{{#include ../crates/dsp/src/chime.rs:input}}
```

### Top Boost

A gain stage and a [cathode follower](10-tweed-bassman.md), then two controls wired unlike the
Fender's. Turning **treble** up mostly takes lows and middle away, so the balance tilts further
than the highs themselves rise.

```rust,ignore
{{#include ../crates/dsp/src/chime.rs:boost}}
```

### No feedback, and "cut"

Unlike the Bassman and the British stack, nothing comes back from the speaker. The amp is looser
and breaks up gradually, and the speaker's resonance and coil
come through in full. The one control after the preamp, **cut**, works backwards: more of it
means less treble.

```rust,ignore
{{#include ../crates/dsp/src/chime.rs:pair}}
```

### Output valves that run hot

Four small EL84s share a 50 Ω cathode resistor and draw a lot of current even when silent. The
drawing says 10 V across that resistor at rest, and the model finds about the same.

## What is simpler than the real thing

- The speakers are modelled by hand unless you load your own, and the transformer's figures are
  typical ones; see the [small combo](09-tweed-deluxe.md).
- The other channels, the tremolo and the vibrato are left out.
- The four EL84s are two doubled ones, from published model figures with the screen current
  set from the datasheet.
- The supply's behaviour is estimated, not from the drawing.
- The resting voltages fall within 20% of those on the makers'
  [drawings](https://www.drtube.com/vox/) OS/065 and OS/010.
- The preamp, phase inverter and output stage agree with the circuit simulator
  [ngspice](https://ngspice.sourceforge.io/) given the same valve formulas and the same
  simplifications. Nothing has been compared with a real amplifier.

**The real thing is dangerous.** Its supply is over 300 volts, and stays charged after the amp is
unplugged. This page is no guide to building or repairing one.

## Exercises

1. Make the 500 pF capacitor ten times bigger. What happens to the chime, and to distortion?
2. Compare this amp and the Plexi as you turn the volume up slowly. Which changes more suddenly?
3. Why does a capacitor *between* the two opposite signals remove treble, when a capacitor in
   series would pass it?
