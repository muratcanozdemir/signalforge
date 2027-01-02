# The whole orchestra

Everyone at once: Grieg's *In the Hall of the Mountain King*, from the play *Peer Gynt*. It is one
short tune, told seven times. A bassoon creeps in at the start; by the end, every player
on the stage, as fast as they can go.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

Press **Start sound**, then **Start playing**. Headphones help: the players are spread from left to
right as they sit.

<div class="synth" data-instrument="ensemble">
<button type="button" class="start">Start sound</button>
<p>
<label>Plays <select class="plays" data-control="0">
<option value="0">nothing yet</option>
<option value="5">In the Hall of the Mountain King</option>
</select></label>
<label>Room <select data-control="8">
<option value="0">a small room</option>
<option value="1" selected>a concert hall</option>
</select></label>
<label>Echo <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Speed <input type="range" data-control="7" min="0.5" max="1.5" step="0.05" value="1"> <output></output></label>
<label>Volume <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
</p>
<p>
<label>Woodwinds <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Brass <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Strings <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Percussion <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
</p>
</div>

Turn a family down to hear what the others are doing underneath it.

<div class="clip" data-video="V0XI_6syOIo" data-start="0" data-end="150">
<p><a href="https://www.youtube.com/watch?v=V0XI_6syOIo">Open the recording on YouTube</a></p>
</div>

## What to listen for

| Time round | Who comes in | What changes |
|---|---|---|
| 1 | bassoon, over plucked cellos and basses | low and quiet |
| 2 | clarinet, violas | the tune moves up |
| 3 | oboe and cor anglais | the second half of the tune, on another step of the scale |
| 4 | second violins, bass clarinet | the strings take over |
| 5 | first violins, flute, horns, timpani | louder, higher |
| 6 | piccolo, trumpets, trombones, tuba, contrabassoon, drums, triangle | nearly everyone |
| 7 | cymbals, and a tam-tam at the very end | as loud and fast as it goes, into hammer blows and a roll |

Nothing in the tune changes from first to last but its place. The excitement is all in **how
many** play, **how high**, **how loud** and **how fast**.

## How it works

The score is text, a line for each desk, and a conductor reads it:

```rust,ignore
{{#include ../crates/dsp/src/orchestra/ensemble.rs:read}}
```

Each note goes to one of eighty voices of the same instruments as on the section pages:
[woodwinds](27-woodwinds.md), [brass](29-brass.md), [strings](30-strings.md) and
[percussion](31-percussion.md). Players start a thousandth of a second or so apart, as real ones
do. Each family's place on the stage sets how much goes left and right.

A room does the rest. The small rooms of the section pages send their first echo back at once and
are quiet again within a second. A concert hall waits longer, because its walls are far off, and
rings for two and a half:

```rust,ignore
{{#include ../crates/dsp/src/orchestra/mod.rs:room}}
```

## What is simpler than the real thing

- The arrangement is our own, and smaller than Grieg's score.
- No one breathes, changes bow or watches the conductor: each part is exactly on time.
- A note is one fixed wave, so a long crescendo is a louder wave, not a changing one.
- The hall is the same wherever a player sits, and has no walls of any particular shape.
- The plucked strings are the bowed harmonics left to die.

Nobody has judged it by ear.

## Exercises

1. Silence the strings. Which of the seven times round suffers most?
2. Put the whole orchestra in the small room. What goes wrong?
3. Play it at half speed. Why does the excitement drain away?
