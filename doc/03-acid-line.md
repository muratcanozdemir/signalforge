# Acid line

The squelching, sliding bass of acid house: the Roland TB-303, a small bass sequencer that sold
poorly and was then found by dance music.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="acid" data-pattern="36 36~ 48! 0 36 39~ 36 0 48! 36 34~ 46 36! 0 43~ 36!">
<button type="button" class="start">Start the pattern</button>
<p>
<label>Tempo <input type="range" data-control="1" min="60" max="200" step="1" value="126"> <output></output></label>
<label>Cutoff <input type="range" data-control="2" min="60" max="2000" step="10" value="300"> <output></output> Hz</label>
<label>Resonance <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Env mod <input type="range" data-control="4" min="0" max="5" step="0.25" value="3"> <output></output> octaves</label>
<label>Decay <input type="range" data-control="5" min="0.03" max="1.5" step="0.01" value="0.25"> <output></output> s</label>
<label>Accent <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.7"> <output></output></label>
<label>Square wave <input type="range" data-control="7" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Volume <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Move **cutoff** and **resonance** while it runs: that is how the instrument is played. Change the
notes, accents and slides in the grid. The pattern is our own.

## Compare

Phuture's *Acid Tracks* (1987) is
[often called the first acid house record](https://en.wikipedia.org/wiki/Acid_Tracks), and it is
a TB-303 being twisted for twelve minutes.

<div class="clip" data-video="kPFZJ32gRAQ" data-start="0" data-end="45">
<p><a href="https://www.youtube.com/watch?v=kPFZJ32gRAQ">Open the recording on YouTube</a></p>
</div>

## Take it apart

It is less than the [synth bass](02-synth-bass.md): one oscillator, the same kind of filter. The
character comes from how the notes are driven.

### Slide

A step marked **slide** keeps its note held into the next one. The pitch glides there and the
envelope is **not** struck again, so two notes become one bent one. Turn off every slide and hear
how stiff the line gets.

```rust,ignore
{{#include ../crates/dsp/src/acid.rs:step}}
```

### Accent

An **accent** does three things at once: the note is louder, its filter sweep is short and sharp,
and it leaves a little extra charge that raises the cutoff. The charge drains over about a tenth
of a second, so accents close together stack up and climb. Put accents on four steps in a row.

```rust,ignore
{{#include ../crates/dsp/src/acid.rs:accent}}
```

### The clock

Sixteen steps make a bar, so a step lasts $60 / (4 \times \text{tempo})$ seconds. The sequencer
counts samples inside the audio loop, so its timing does not depend on how busy the page is.

## What is simpler than the real thing

The TB-303's filter is a **diode** ladder, whose stages load one another, and it sounds thinner
and more nasal than the transistor ladder used here. The accent and slide circuits are described
by their behaviour, not simulated.

## Exercises

1. With env mod at 0, what is left of the accent?
2. A slide from a low note to a high one takes the same time as a small one. Which sounds faster?
3. At 126 beats a minute, how many samples at 48 kHz is one step, and why is it not an integer?
4. Implement the diode ladder's loading between stages, and compare the resonance.
