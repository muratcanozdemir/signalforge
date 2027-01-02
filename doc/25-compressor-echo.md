# Compressor and tape echo

Two effects that change not the tone of a note but its shape in time: the squeeze of the MXR Dyna
Comp, and the repeats of a tape echo like the Echoplex or Roland's Space Echo.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="echobox">
<button type="button" class="start">Start sound</button>
<fieldset>
<legend>Compressor</legend>
<label>Compressor (out, in) <input type="range" data-control="0" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Sensitivity <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Level <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</fieldset>
<fieldset>
<legend>Tape echo</legend>
<label>Echo level <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Head distance <input type="range" data-control="4" min="0.05" max="0.8" step="0.01" value="0.35"> <output></output> s</label>
<label>Repeats <input type="range" data-control="5" min="0" max="1.2" step="0.05" value="0.5"> <output></output></label>
<label>Wow and flutter <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
</fieldset>
<p>
<label>Speaker (off, on) <input type="range" data-control="7" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="8">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

1. **Slide the head distance while a note echoes.** The repeats swoop in pitch.
2. **Repeats above 1**, play one note, and wait. The echo feeds itself until the tape can take no
   more. Turn it down to stop it.
3. **Compressor in, echo level 0.** The start of each note is held back, and its tail comes up.

## Compare

**Tape echo.** *Mystery Train* (1955): the short "slapback" echo of Sun records, which Sam Phillips
made with tape machines rather than with an Echoplex.

<div class="clip" data-video="njw2oB8oRTs" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=njw2oB8oRTs">Open the recording on YouTube</a></p>
</div>

**Compressor.** *Walking on the Moon* (1979):
[Guitar World](https://www.guitarworld.com/features/mxr-dyna-comp-compressor-pedal) puts the
character of Andy Summers's chords down to the Dyna Comp. The long echoes are a tape echo's.

<div class="clip" data-video="zPwMdZOlPo8" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=zPwMdZOlPo8">Open the recording on YouTube</a></p>
</div>

## The compressor

A compressor turns itself down when the music gets loud. Here an amplifier starts with a large
gain, and a **detector** on its output fills a capacitor that takes the gain away:

$$
y = G x \left(1 - \frac{e}{e_{max}}\right)
$$

where $e$ follows the size of $y$. For a steady tone $e$ is near the peak of $y$, and solving the
two together gives $y = Gx / (1 + Gx/e_{max})$: about $Gx$ for small $x$, and never more than
$e_{max}$ for large. A quiet note is raised by all of $G$, a loud one hardly at all.

```rust,ignore
{{#include ../crates/dsp/src/tape.rs:compressor}}
```

The two speeds are the sound. The detector grabs in 4 ms, just after the pick, and lets go over a
second, so a note seems to swell as it dies.

## The tape echo

A loop of tape runs past a head that records and, further on, a head that plays. The delay is the
time the tape takes between them. A [digital echo](13-signal-chain.md) also delays, but four
things make tape sound like tape:

- **Moving the head bends the pitch**, as in any [Doppler shift](05-drawbar-organ.md): while the
  distance shrinks, the tape is read faster than it was written.
- **The motor is uneven.** A slow waver, *wow*, and a fast one, *flutter*, move the delay a little
  all the time.
- **Each trip loses treble and bass**, so repeats grow soft and distant.
- **Tape saturates.** It cannot be magnetised beyond a limit, and rounds off on the way there.
  That is why repeats above 1 howl instead of growing for ever.

```rust,ignore
{{#include ../crates/dsp/src/tape.rs:tape}}
```

The delay is seldom a whole number of samples, so the line is read between two of them:

```rust,ignore
{{#include ../crates/dsp/src/delay.rs:read}}
```

## What is simpler than the real thing

- The Dyna Comp's circuit is not solved. Its behaviour, a limiter with a fast attack and a slow
  release, is modelled, without the chip's own distortion or its change of tone.
- The tape's unevenness is two regular waves. Real wow and flutter wander.
- There is one play head. The Space Echo has three.
- Tape hiss and the electronics' colour are left out.

Neither has been compared with a unit.

## Exercises

1. At 120 beats a minute, what head distance puts a repeat on each half beat?
2. Why do repeats lose more treble the more of them there are?
3. Make the detector listen to the input instead of the output. What happens to loud notes?
4. Add a second play head at two thirds of the distance.
