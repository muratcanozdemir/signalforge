# The whole orchestra

Everyone at once, in four pieces. The big one is Grieg's *In the Hall of the Mountain King*, from
the play *Peer Gynt*, at its full length: one short tune and its answer, going round for two and a
half minutes. A bassoon and some plucked basses creep in at the start; by the end, every player on
the stage is hammering, as fast as they can go.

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
<option value="5">Grieg: In the Hall of the Mountain King</option>
<option value="6">Beethoven: Ode to Joy</option>
<option value="7">Dvořák: Largo from the New World</option>
<option value="8">Offenbach: Can-can</option>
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

## In the Hall of the Mountain King

<div class="clip" data-video="V0XI_6syOIo" data-start="0" data-end="150">
<p><a href="https://www.youtube.com/watch?v=V0XI_6syOIo">Open the recording on YouTube</a></p>
</div>

The tune and its answer make 24 bars. Those go round three times, and then comes an ending of 16.

| When | Who plays | What changes |
|---|---|---|
| first time | plucked cellos and basses and the bassoon, then clarinet, oboe, cor anglais | low and quiet |
| second time | the strings take over, with flute and horns, and the timpani creep in | higher and fuller |
| third time | piccolo, trumpets, trombones, tuba, drums, cymbals | everyone, loud |
| ending | the tune twice more, three hammer blows to a bar, single blows, a timpani roll, and one last blow with the tam-tam | as loud and fast as it goes |

The tune hardly changes from first to last, only its place. The excitement is all in **how many**
play, **how high**, **how loud** and **how fast**.

## Ode to Joy

From the last movement of Beethoven's Ninth Symphony. In the recording, the tune first appears
about three minutes in.

<div class="clip" data-video="e6ENlstLDhM" data-start="0" data-end="360">
<p><a href="https://www.youtube.com/watch?v=e6ENlstLDhM">Open the recording on YouTube</a></p>
</div>

The same verse four times: cellos and basses alone, then violas and bassoon above them, then
violins and woodwinds, then everyone, with the tune in the trumpets. Beethoven builds it in the
same way, and then adds singers.

## Largo from the New World

The slow movement of Dvořák's Ninth Symphony, *From the New World*.

<div class="clip" data-video="bprw42vBUMg" data-start="587" data-end="737">
<p><a href="https://www.youtube.com/watch?v=bprw42vBUMg">Open the recording on YouTube</a></p>
</div>

Soft chords, then the cor anglais alone with the tune over muted-sounding strings. The violins take
it over, and the cor anglais has it back. It is the opposite of the Mountain King: nothing hurries,
and much of the stage is dark.

## Can-can

The *galop* from Offenbach's operetta *Orpheus in the Underworld*.

<div class="clip" data-video="5llmV5jNj_0" data-start="0" data-end="162">
<p><a href="https://www.youtube.com/watch?v=5llmV5jNj_0">Open the recording on YouTube</a></p>
</div>

Eight bars, played six times: violins, woodwinds, the xylophone, the brass, and then all of them
twice. Ours is much shorter than the whole dance, which has other tunes too.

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

- The arrangements are our own, and thinner than the composers' scores. The Largo and the can-can
  are only their best-known tunes.
- No one breathes, changes bow or watches the conductor: each part is exactly on time.
- A note is one fixed wave, so a long crescendo is a louder wave, not a changing one.
- The hall is the same wherever a player sits, and has no walls of any particular shape.
- The plucked strings are the bowed harmonics left to die.

Nobody has judged it by ear.

## Exercises

1. Silence the strings. Which of the four pieces suffers most?
2. Put the whole orchestra in the small room. What goes wrong?
3. Play the Mountain King at half speed. Why does the excitement drain away?
