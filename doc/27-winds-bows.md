# Clarinet, flute and violin

A plucked or struck note starts dying at once. These three go on for as long as you feed them,
with breath or bow, and that feeding is what makes their sound.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

Each plays one note at a time: the last key pressed. Hold a key and press another to slur.

## Clarinet

<div class="synth" data-instrument="clarinet">
<button type="button" class="start">Start sound</button>
<p>
<label>Breath <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Vibrato <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.2"> <output></output></label>
<label>Breath noise <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

The rising wail that opens Gershwin's *Rhapsody in Blue* is the best-known clarinet solo of all.

<div class="clip" data-video="4jVh5cZ_ZvM" data-start="0" data-end="25">
<p><a href="https://www.youtube.com/watch?v=4jVh5cZ_ZvM">Open the recording on YouTube</a></p>
</div>

## Flute

<div class="synth" data-instrument="flute">
<button type="button" class="start">Start sound</button>
<p>
<label>Breath <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Breath noise <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Debussy's *Prélude à l'après-midi d'un faune* begins with a flute alone.

<div class="clip" data-video="tjEdr3MuXTE" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=tjEdr3MuXTE">Open the recording on YouTube</a></p>
</div>

## Violin

<div class="synth" data-instrument="violin">
<button type="button" class="start">Start sound</button>
<p>
<label>Bow speed <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bow force <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bow place (bridge to fingerboard) <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.25"> <output></output></label>
<label>Vibrato <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

The *Méditation* from Massenet's *Thaïs* is a violin solo from start to end.

<div class="clip" data-video="718UdiQh0CQ" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=718UdiQh0CQ">Open the recording on YouTube</a></p>
</div>

## Take it apart

All three are a wave going to and fro in a tube or along a string, which a
[delay line](07-plucked-guitar.md) does with no effort: what is put in comes out later. What is new
is the other end, where something **nonlinear** decides, sample by sample, what to send back. It
turns a steady push into a swing that keeps itself going.

### The reed

A clarinet is a tube shut at the mouth and open at the bell. A wave comes back from the bell
upside down, and takes two trips to repeat, so the tube is only a quarter of a wavelength long and
rings at the **odd** harmonics. The reed is a flap over the mouth end: the more the pressure
outside exceeds that inside, the nearer it shuts.

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:reed}}
```

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:clarinet}}
```

### The jet

A flute has no reed. The player blows a thin jet across a hole, and the wave in the tube pushes
that jet into the hole and out of it. The jet takes a moment to cross, and that delay decides
which of the tube's pitches wins.

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:jet}}
```

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:flute}}
```

### The bow

Rosin makes a bow **stick and slip**. It carries the string along, the string's own pull grows
until it breaks free and flies back, and the bow catches it again, once every period. Friction is
strong while the two move together and weak once they slide:

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:bow}}
```

The bow touches part of the way along, so there are two delay lines, one to each end:

```rust,ignore
{{#include ../crates/dsp/src/wind.rs:violin}}
```

The method is set out in Julius Smith's
[Physical Audio Signal Processing](https://ccrma.stanford.edu/~jos/pasp/), and the three models
follow those of Perry Cook's
[Synthesis ToolKit](https://github.com/thestk/stk).

## What is simpler than the real thing

- There are no finger holes: each note is a tube or string of its own length.
- The clarinet's and flute's tubes lose treble by one simple filter.
- The violin's body is four resonances, where a real one has hundreds.
- The tuning is nudged to land within 15 cents; the physics alone would leave the flute sharper.

None has been compared with an instrument.

## Exercises

1. Why is a clarinet's lowest note an octave below a flute of the same length?
2. Bow very hard and very slowly. What happens, and why?
3. Move the bow towards the bridge. What grows in the spectrum?
4. Make the reed a straight line, with no limits. Does the note still start?
