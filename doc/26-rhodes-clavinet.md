# Rhodes and Clavinet

Two keyboards from the years before the DX7, in which something solid really does vibrate: the
Fender Rhodes, all bell and bark, and the Hohner Clavinet, all snap.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play the Rhodes

<div class="synth" data-instrument="rhodes">
<button type="button" class="start">Start sound</button>
<p>
<label>Voicing (tine off centre) <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.35"> <output></output></label>
<label>Bell <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato depth <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato speed <input type="range" data-control="3" min="0.5" max="10" step="0.5" value="4"> <output></output> Hz</label>
<label>Volume <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Play softly, then hard: a soft note is round, a hard one barks. Set the voicing to 0 and the note
jumps up an octave.

*Just the Way You Are* (1977) has Billy Joel on a Fender Rhodes. The swirl on it is
[a phase shifter](https://www.songfacts.com/facts/billy-joel/just-the-way-you-are): see
[wah, fuzz and phaser](24-stompboxes.md).

<div class="clip" data-video="HaA3YZ6QdJU" data-start="0" data-end="25">
<p><a href="https://www.youtube.com/watch?v=HaA3YZ6QdJU">Open the recording on YouTube</a></p>
</div>

## Play the Clavinet

<div class="synth" data-instrument="clavinet">
<button type="button" class="start">Start sound</button>
<p>
<label>Pickups <select data-control="0">
<option value="0">neck</option>
<option value="1">bridge</option>
<option value="2" selected>both</option>
<option value="3">both, against each other</option>
</select></label>
<label>Brilliance <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Mute <input type="range" data-control="2" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Play short, repeated low notes. Then try the four pickup settings on one note.

*Superstition* (1972): Stevie Wonder's riff is the best-known Clavinet there is.

<div class="clip" data-video="ftdZ363R9kQ" data-start="0" data-end="25">
<p><a href="https://www.youtube.com/watch?v=ftdZ363R9kQ">Open the recording on YouTube</a></p>
</div>

## The Rhodes

Each key throws a hammer at a **tine**, a stiff steel wire held at one end. A **pickup**, a magnet
inside a coil, sits facing its free tip.

A bar held at one end does not ring in harmonics as a string does. Above its lowest pitch, its
next is 6.27 times as high. That odd one out dies quickly, and is the bell at the start of a note.

The tip changes how much of the magnet's flux passes through the coil: most when it is dead
centre, less to either side. The coil gives out a voltage as fast as that flux **changes**.

```rust,ignore
{{#include ../crates/dsp/src/keys.rs:pickup}}
```

The curve is what makes the sound:

- **Tine dead centre:** the flux peaks twice in every swing, once on the way each way. The note
  you hear is an octave up.
- **A little to one side:** it peaks once a swing. The note is there, with some octave on top.
- **Harder blow:** the tip travels further round the curve, whose bends add more harmonics. The
  sound does not only get louder, it changes.

The so-called vibrato of the "suitcase" model is no vibrato: it moves the sound from side to side,
so wear headphones.

## The Clavinet

Under each key is a small rubber-tipped **tangent**. It pushes its string down on to a metal
anvil, which sets it ringing and holds its end for as long as the key is down. Let go and yarn
wound through the string stops it at once.

The string is a [delay loop](07-plucked-guitar.md): a wave goes round it once in one period,
losing a little each time.

```rust,ignore
{{#include ../crates/dsp/src/keys.rs:string}}
```

There are two pickups under the strings. A pickup a quarter of the way along sits on a still point
of the fourth harmonic, so cannot hear it; one a tenth of the way along misses the tenth. Sound the
two against each other and what they share cancels, which leaves the thin, nasal setting.

## What is simpler than the real thing

- A tine and its tonebar are two linked pieces. Here only the tine moves, in two ways of ringing.
- The pickup's curve is a smooth hump of a convenient shape, not the field of a real pole.
- The Clavinet's strings are ideal: no stiffness, and the piece beyond the tangent is left out.
- Neither has its preamp, and neither has been compared with an instrument.

## Exercises

1. Which notes of the Rhodes have no bell, and why?
2. Replace the pickup's curve with a straight line. What is left of the difference between soft
   and hard?
3. Move the Clavinet's neck pickup to half way along. Which harmonics vanish?
4. Give the Clavinet's tangent a longer push. Why does the note get duller?
