# Drum machine

The booming kick and ticking hats of electro, hip hop and much of pop since: the Roland TR-808.
It holds no recordings. Every drum is made, on the spot, from oscillators, noise and filters.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="drums" data-kick="x..x......x....." data-snare="................" data-closed-hat="x.x.x.x.x.x.x.x." data-open-hat="..............x." data-clap="....x.......x..." data-cowbell="................">
<button type="button" class="start">Start the pattern</button>
<p>
<label>Tempo <input type="range" data-control="1" min="60" max="200" step="1" value="94"> <output></output></label>
<label>Kick decay <input type="range" data-control="2" min="0.1" max="3" step="0.05" value="0.8"> <output></output> s</label>
<label>Kick pitch <input type="range" data-control="3" min="35" max="90" step="1" value="50"> <output></output> Hz</label>
<label>Snare noise <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Hat decay <input type="range" data-control="5" min="0.02" max="0.3" step="0.01" value="0.05"> <output></output> s</label>
<label>Volume <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
</p>
</div>

Tick boxes while it runs. A deep kick needs headphones or a speaker with some bass. The pattern
is our own.

## Compare

Marvin Gaye's *Sexual Healing* (1982) opens on a TR-808:
[MusicRadar takes its groove apart](https://www.musicradar.com/tuition/tech/get-the-groove-of-marvin-gayes-sexual-healing-530149).

<div class="clip" data-video="9LxPoJ4QoSk" data-start="0" data-end="15">
<p><a href="https://www.youtube.com/watch?v=9LxPoJ4QoSk">Open the recording on YouTube</a></p>
</div>

## Take it apart

### The kick

A sine wave that starts several times too high and drops to its pitch in a few hundredths of a
second, while its level falls slowly. The drop is the thump; what is left is the boom.

```rust,ignore
{{#include ../crates/dsp/src/drums.rs:kick}}
```

Turn **kick decay** up to 3 seconds and you have the bass line of a great many records.

### The snare and the clap

A snare is a skin and a set of wires against it: two tones for the skin, and **noise**, every
frequency at once, high-passed for the wires. A clap is noise too, struck three times in thirty
milliseconds, as several hands would.

```rust,ignore
{{#include ../crates/dsp/src/drums.rs:snare}}
```

```rust,ignore
{{#include ../crates/dsp/src/drums.rs:clap}}
```

### The hats

Six square waves at pitches with no simple relation make a clash of partials that reads as metal.
Filters keep only the top of it. The open and closed hat are the same sound with different decays.

```rust,ignore
{{#include ../crates/dsp/src/drums.rs:hat}}
```

### The filter

One small circuit of two integrators gives low-pass, band-pass and high-pass at once.

```rust,ignore
{{#include ../crates/dsp/src/svf.rs:svf}}
```

## What is simpler than the real thing

The 808's kick and cowbell come from resonant circuits struck by a pulse, with their own slight
changes of pitch and level. Here the shapes are written directly. The toms, cymbal, rimshot and
accent are left out.

## Exercises

1. Make the kick by striking the `Svf` with a single sample and a high `q`, as the hardware does.
2. Replace the six squares with noise. What makes the hats sound less like metal?
3. Add a swing control that delays every second step.
4. How many steps a second go by at 94 beats a minute, at four steps to a beat?
