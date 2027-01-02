# Woodwinds

Eight instruments that are blown: through a hole, as the flutes; against one reed, as the
clarinets; or through two, as the oboes and bassoons. In an orchestra they usually play one to a
part, so that each colour is heard on its own.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="woodwinds">
<button type="button" class="start">Start sound</button>
<p>
<label>Instrument <select class="instrument" data-control="0">
<option value="0">piccolo</option>
<option value="1" selected>flute</option>
<option value="2">oboe</option>
<option value="3">cor anglais</option>
<option value="4">clarinet</option>
<option value="5">bass clarinet</option>
<option value="6">bassoon</option>
<option value="7">contrabassoon</option>
</select></label>
<label>Soft to loud <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Players <input type="range" data-control="2" min="1" max="8" step="1" value="1"> <output></output></label>
<label>Vibrato <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.35"> <output></output></label>
<label>Breath or bow noise <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Hall <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.35"> <output></output></label>
<label>Volume <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Plays <select class="plays" data-control="7">
<option value="0">your keys only</option>
<option value="1">a tune</option>
<option value="2">a leaping figure</option>
<option value="3">long notes</option>
</select></label>
</p>
</div>

**Soft to loud** is how hard the player blows, which changes the colour and not only the loudness.
Press a key low down to play it harder. A key outside the instrument's range moves by octaves into
it. **Players** puts several on the same notes.

Britten wrote *The Young Person's Guide to the Orchestra* to show each instrument in turn, the
woodwinds first.

<div class="clip" data-video="waP1N446Zb0" data-start="0" data-end="180">
<p><a href="https://www.youtube.com/watch?v=waP1N446Zb0">Open the recording on YouTube</a></p>
</div>

## Together

Grieg's *Morning Mood* passes one tune between flute and oboe over held chords from the
clarinets and bassoon. It is arranged here for those five players, in a small room.

<div class="synth" data-instrument="ensemble">
<button type="button" class="start">Start sound</button>
<p>
<label>Plays <select class="plays" data-control="0">
<option value="0">nothing yet</option>
<option value="1">Morning Mood</option>
</select></label>
<label>Room <select data-control="8">
<option value="0" selected>a small room</option>
<option value="1">a concert hall</option>
</select></label>
<label>Echo <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Speed <input type="range" data-control="7" min="0.5" max="1.5" step="0.05" value="1"> <output></output></label>
<label>Volume <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
</p>
</div>

Hear an orchestra play it:

<div class="clip" data-video="xs3WFkrblRM" data-start="0" data-end="60">
<p><a href="https://www.youtube.com/watch?v=xs3WFkrblRM">Open the recording on YouTube</a></p>
</div>

## How the sound is made

A held note repeats, and anything that repeats is a sum of **harmonics**: sines at once, twice,
three times the pitch, and so on. How strong each is makes most of the difference between a
clarinet and an oboe. Here those strengths were measured from recordings of each instrument,
every few notes, soft and loud.

```rust,ignore
{{#include ../crates/dsp/src/orchestra/mod.rs:strength}}
```

At a key press the harmonics are drawn into one turn of a wave, which is then read round and round
at the note's pitch:

```rust,ignore
{{#include ../crates/dsp/src/orchestra/mod.rs:wave}}
```

The rest is the player: a start as quick as the recording's, the upper harmonics arriving after
the lower, a vibrato that comes in once the note has settled, and a little breath.

The recordings are the
[University of Iowa's Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html),
made by Lawrence Fritts in an anechoic room and offered for any use. Only the measurements are
kept here, no recording. The piccolo reads the flute's measurements an octave down, and the cor anglais and
contrabassoon read the oboe's and bassoon's a fifth up, which moves their resonances lower: these
three are relatives' sounds, not their own.

## Take it apart: the physics

Measurements say what an instrument sounds like, not why. These two models do the opposite: a wave
goes to and fro in a tube, which a [delay line](07-plucked-guitar.md) does with no effort, and at
the other end something **nonlinear** decides what to send back. They sound less like the real
thing than the instruments above. Compare them.

### Clarinet model

<div class="synth" data-instrument="clarinet">
<button type="button" class="start">Start sound</button>
<p>
<label>Breath <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Vibrato <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.2"> <output></output></label>
<label>Breath noise <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

### Flute model

<div class="synth" data-instrument="flute">
<button type="button" class="start">Start sound</button>
<p>
<label>Breath <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Breath noise <input type="range" data-control="2" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Volume <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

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

The method is set out in Julius Smith's
[Physical Audio Signal Processing](https://ccrma.stanford.edu/~jos/pasp/), and the models follow
those of Perry Cook's [Synthesis ToolKit](https://github.com/thestk/stk).

## What is simpler than the real thing

- A note is one fixed wave, mixed between soft and loud. A real one shifts all the time.
- The start of a real note has noises and wrong pitches of its own, which are not here.
- The instrument's resonances are only those the measured notes happen to show.
- There are no slurs, tongued notes or trills as a player would shape them.
- In the models there are no finger holes, and each tube loses treble by one simple filter.

Against recordings of notes that were not used in building them, the harmonics of the flute,
oboe, clarinet and bassoon are off by 3 to 4 dB in the middle case. Nobody has judged them by ear.

## Exercises

1. Why is a clarinet's lowest note an octave below a flute of the same length?
2. Compare the clarinet and the oboe in the spectrum. Which harmonics does the clarinet lack?
3. Set **Soft to loud** to 0, then 1, and watch the spectrum.
4. In the reed model, make the reed a straight line with no limits. Does the note still start?
