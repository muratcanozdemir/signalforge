# Signal chain

The sounds people remember are seldom one box. A guitar goes into a pedal, the pedal into an amp,
and something is done to what comes out. Here the pieces of the earlier pages stand in one line.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="chain">
<button type="button" class="start">Start sound</button>
<fieldset>
<legend>1. Instrument</legend>
<label>Play <select data-control="0">
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">synth bass</option>
<option value="4">pad</option>
<option value="5">your recording</option>
<option value="6">bass guitar</option>
<option value="7">singing voice</option>
</select></label>
<label>Recording <input type="file" class="recording" data-source="5" accept="audio/*"></label>
<label>Strength <input type="range" data-control="1" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
<label>Guitar or bass plays <select class="plays" data-control="23">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line or riff</option>
</select></label>
</fieldset>
<fieldset>
<legend>2. Pedals</legend>
<label>Compressor (out, in) <input type="range" data-control="32" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Sensitivity <input type="range" data-control="33" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Wah (out, in) <input type="range" data-control="24" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Treadle (heel to toe) <input type="range" data-control="25" min="0" max="1" step="0.01" value="0.5"> <output></output></label>
<label>Rock it by itself (0 = by hand) <input type="range" data-control="26" min="0" max="5" step="0.1" value="0"> <output></output> Hz</label>
<label>Fuzz pedal (out, in) <input type="range" data-control="27" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Fuzz <input type="range" data-control="28" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Fuzz level <input type="range" data-control="29" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Phaser (out, in) <input type="range" data-control="30" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Phaser speed <input type="range" data-control="31" min="0.05" max="8" step="0.05" value="0.8"> <output></output> Hz</label>
</fieldset>
<fieldset>
<legend>3. Overdrive pedal</legend>
<label>Pedal (out, in) <input type="range" data-control="2" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Drive <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Tone <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</fieldset>
<fieldset>
<legend>4. Amp and speaker</legend>
<label>Amp <select data-control="6">
<option value="0">none</option>
<option value="1" selected>small tweed</option>
<option value="2">big tweed</option>
<option value="3">JTM45</option>
<option value="4">Plexi</option>
<option value="5">chime</option>
<option value="6">studio bass</option>
<option value="7">big bass head</option>
<option value="8">solid-state bass</option>
<option value="9">blackface</option>
<option value="10">high gain</option>
<option value="11">solid-state clean</option>
</select></label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Bass <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="10" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Presence or cut <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="12" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Your own speaker (impulse response) <input type="file" class="impulse" accept="audio/*,.wav"></label>
</fieldset>
<fieldset>
<legend>5. Effects</legend>
<label>Chorus <select data-control="13">
<option value="0">off</option>
<option value="1">I</option>
<option value="2">II</option>
</select></label>
<label>Rotating speaker <select data-control="14">
<option value="0">off</option>
<option value="1">slow</option>
<option value="2">fast</option>
</select></label>
<label>Tremolo depth <input type="range" data-control="15" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Tremolo speed <input type="range" data-control="16" min="1" max="12" step="0.5" value="5"> <output></output> Hz</label>
<label>Echo <select data-control="34">
<option value="0">digital</option>
<option value="1">tape</option>
</select></label>
<label>Echo level <input type="range" data-control="17" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Echo time <input type="range" data-control="18" min="0.05" max="1" step="0.01" value="0.35"> <output></output> s</label>
<label>Echo repeats <input type="range" data-control="19" min="0" max="0.9" step="0.05" value="0.35"> <output></output></label>
<label>Reverb level <input type="range" data-control="20" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Reverb time <input type="range" data-control="21" min="0.3" max="4" step="0.1" value="1.5"> <output></output> s</label>
<label>Room level <input type="range" data-control="22" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</fieldset>
</div>

Knobs an amp does not have do nothing: the small tweed has only volume and one tone control, here
called treble; the valve bass amps have no presence, and the studio one no middle; on the solid-state head middle and presence are its two middle bands; the chime has no middle, and the blackface has neither middle nor presence. On the high-gain head volume is the preamp gain, and its master volume stays where its page starts it. The solid-state clean amp comes without its own chorus here. The blackface keeps its spring reverb where its page starts it, and has no tremolo. The solid-state head's boost is left where it starts too, with its three switches out, and its hi-mid starts below flat: set presence to 0.5 for flat. On the chime the last knob is "cut", which takes treble
away.

## Four places to start

| Sound | Settings |
|---|---|
| Clean and wide | guitar, chime, volume 0.3, chorus I, reverb level 0.3 |
| Pushed lead | guitar, pedal in with drive 0.7, Plexi, volume 0.6, echo level 0.4, echo time 0.38 s |
| Surf | guitar, big tweed, volume 0.3, tremolo depth 0.4, reverb level 0.6, reverb time 2.5 s |
| Spinning organ | organ, small tweed, volume 0.5, rotating speaker fast |

A chain has no reference recording: it is for sounds of your own. To test your ear against a set
sound, [play the matching game](14-match-the-sound.md).

## Take it apart

### The order

```rust,ignore
{{#include ../crates/dsp/src/chain.rs:chain}}
```

The [wah, fuzz and phaser](24-stompboxes.md) and the
[compressor and tape echo](25-compressor-echo.md) have pages of their own. The compressor, wah and
fuzz go first, next to the guitar, and the phaser after the overdrive.

Order matters where a stage bends the wave. The pedals and the amp distort, so what goes into them
decides what comes out: a chord into distortion grows new notes between the old ones. Echo and
reverb only add delayed copies, and come after, so that the copies stay clean.

### Tremolo

A tremolo multiplies the sound by a slow wave of depth $d$ and frequency $f$:

$$
y(t) = \left(1 - \frac{d}{2}\bigl(1 - \cos 2\pi f t\bigr)\right) x(t)
$$

```rust,ignore
{{#include ../crates/dsp/src/fx.rs:tremolo}}
```

### Echo

An echo adds the sound of $T$ seconds ago, fed back with gain $g < 1$, so the
$n$th repeat has $g^{n-1}$ of the first's size:

```rust,ignore
{{#include ../crates/dsp/src/fx.rs:echo}}
```

### Reverb

A room returns thousands of echoes. Schroeder's trick is four delays that feed themselves, of
lengths that share no simple ratio, followed by two "all-pass" filters that smear each echo into
many without colouring it. A loop of $N$ samples that must fade by 60 dB in
$t_{60}$ seconds needs the gain

$$
g = 10^{-3 N / (t_{60} f_s)}
$$

```rust,ignore
{{#include ../crates/dsp/src/fx.rs:reverb}}
```

## What is simpler than the real thing

- A pedal's output and an amp's input load each other. Here each stage hands the next a voltage.
- One built-in speaker goes with each amp. An impulse response of your own takes the place of
  whichever it is, but the load the amp's valves feel stays that amp's. You can
  [measure one](28-measure-speaker.md).
- Tremolo, reverb and the digital echo are plain effects, not models of any unit. Old amps had
  spring reverb, which sounds different.

## Exercises

1. Put the reverb's level up with the amp at none, then on the Plexi. Why would a reverb in front
   of a distorting amp turn to mud?
2. Set the echo time so that repeats fall between your notes, at a steady four notes a second.
3. Make all four comb lengths 30 ms in `fx.rs`. What does the reverb sound like, and why?
