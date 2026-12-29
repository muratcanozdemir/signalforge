# Plucked guitar

A clean electric guitar, from a surprisingly small idea: a loop that remembers one period of
sound. From here on it is also what you play through the amps.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="guitar">
<button type="button" class="start">Start sound</button>
<p>
<label>Picking point <input type="range" data-control="0" min="0.05" max="0.5" step="0.01" value="0.15"> <output></output></label>
<label>Pickup place <input type="range" data-control="1" min="0.05" max="0.5" step="0.01" value="0.2"> <output></output></label>
<label>Brightness <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.7"> <output></output></label>
<label>Sustain <input type="range" data-control="3" min="0.3" max="10" step="0.1" value="4"> <output></output> s</label>
<label>Volume <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Tone <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Plays <select class="plays" data-control="6">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

Six strings, so six notes at once. Hold a key to let its string ring. Both places are measured
from the bridge, as a fraction of the string.

A key is not a hand. Set **Plays** to one of the three pieces to hear the strings strummed and
picked, then go on turning the knobs. The piece repeats until you press **Stop playing**.

## Compare

Dire Straits' *Sultans of Swing* (1978) is a famous clean Stratocaster, played with the fingers.
Which [pickup setting](https://guitarearo.substack.com/p/mark-knopfler-sultans-strat-not-out-of-phase)
made it is still argued over. It also has an amplifier and a player in it, and this page has neither.

<div class="clip" data-video="89Qg_gYqkys" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=89Qg_gYqkys">Open the recording on YouTube</a></p>
</div>

## Take it apart

### The string

A pluck sends a shape along the string. It reflects at one end, then the other, and is back after
one period. So the program keeps one period of samples in a **delay line** and feeds the end back
to the start. That is the whole of Karplus and Strong's 1983 method.

A real string loses its high harmonics first. Averaging each sample with the one before does the
same, a little on every trip.

A real string also swings in two planes, towards the top of the guitar and across it. They are not
quite the same length and do not die at the same rate, so here there are two loops to a string,
and the note slowly beats and changes as it rings.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:string}}
```

### Stiffness

A wire resists bending as well as being pulled straight, which pushes its high harmonics sharp. An
**all-pass** filter passes every frequency at the same strength but delays them differently. A few
in the loop let the high harmonics get round early. How strong they must be depends on the note,
so it is worked out at each pluck.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:stiffness}}
```

### The pluck

Let go of a plucked string and one side of it moves one way, the other side the other way, faster
on the short side. That shape, plus the scrape of the pick, fills the loop. The scrape is noise,
so no two plucks are alike. A gentle touch is smoothed more, and sounds duller.

Where you pick matters. A string plucked at its middle cannot sound its second harmonic, which
needs the middle to stay still. Try a **picking point** of 0.5, then 0.1.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:pluck}}
```

### The pickup

A magnetic pickup hears only the string above it. At a fraction $\beta$ from the bridge, harmonic
$n$ moves by $\sin(\pi n \beta)$, so every harmonic with $n\beta$ a whole number is silent there.
Near the bridge the sound is thin and bright, and towards the neck it is full and round. That is
what the switch on a guitar chooses.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:pickup}}
```

The magnet is not quite even-handed: it gives a little more for a string coming near than for one
going away, which adds some second harmonic.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:magnet}}
```

Then comes what gives an electric guitar much of its voice. The pickup is a coil of thousands of
turns, and with the capacitance of the cable it forms a resonance: a bump at a few kilohertz, and
a fall above it. **Tone** moves it.

```rust,ignore
{{#include ../crates/dsp/src/guitar.rs:coil}}
```

### The hand

The three pieces are lists of hand movements. A down-stroke meets the lowest string first and an
up-stroke the highest, a few thousandths of a second apart. Each stroke is a little late and a
little harder or softer than written.

```rust,ignore
{{#include ../crates/dsp/src/phrase.rs:phrases}}
```

For what a spectrum is, for sounds that do not repeat, see Waveguide's chapter on [the Fourier transform](https://muratcanozdemir.github.io/waveguide/03-fourier-transform.html).

## What is simpler than the real thing

No wood, no frets, no sliding or bending, no finger noise, and the strings do not excite one
another. The pickup's resonance is one fixed filter, not a coil loaded by the amp it is plugged
into. The figures for stiffness, the two planes and the magnet were chosen by ear and general
knowledge, not measured from a guitar.

## Exercises

1. Which harmonics vanish with the pickup at 0.2? Check on the spectrum.
2. Why must the delay line be shortened when the averaging is added?
3. Add two pickups and mix them. What is the "in-between" sound made of?
4. Set `SHARP_CENTS` to 0, then to 60. At which does it stop sounding like a guitar, and what
   does it sound like instead?
