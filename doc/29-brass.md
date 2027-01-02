# Brass

Four instruments whose players buzz their lips into a cup. The lips open and shut as the tube's
own waves push on them, and the harder they are blown the more sharply they snap, which is why
loud brass is so much **brighter** than soft brass.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="brass">
<button type="button" class="start">Start sound</button>
<p>
<label>Instrument <select class="instrument" data-control="0">
<option value="8">French horn</option>
<option value="9" selected>trumpet</option>
<option value="10">trombone</option>
<option value="11">tuba</option>
</select></label>
<label>Soft to loud <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Players <input type="range" data-control="2" min="1" max="8" step="1" value="1"> <output></output></label>
<label>Vibrato <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.15"> <output></output></label>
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

Move **Soft to loud** while a phrase plays. Press a key low down to play it harder, and a key
outside the instrument's range moves by octaves into it.

Copland's *Fanfare for the Common Man* is for brass and percussion alone.

<div class="clip" data-video="HKgk6G0lekQ" data-start="0" data-end="90">
<p><a href="https://www.youtube.com/watch?v=HKgk6G0lekQ">Open the recording on YouTube</a></p>
</div>

## Together

The *Promenade* from Mussorgsky's *Pictures at an Exhibition*: a trumpet alone, then horns,
trombone and tuba answering with it. The harmonies here are our own.

<div class="synth" data-instrument="ensemble">
<button type="button" class="start">Start sound</button>
<p>
<label>Plays <select class="plays" data-control="0">
<option value="0">nothing yet</option>
<option value="2">Promenade</option>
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

<div class="clip" data-video="UJFPHKKyW7I" data-start="0" data-end="90">
<p><a href="https://www.youtube.com/watch?v=UJFPHKKyW7I">Open the recording on YouTube</a></p>
</div>

## How the sound is made

As for the [woodwinds](27-woodwinds.md): the strength of each harmonic, measured from soft and
loud notes, drawn into a wave. Brass shows best why two measurements are needed. Between them a
harmonic grows evenly in decibels, the upper ones by far the most:

```rust,ignore
{{#include ../crates/dsp/src/orchestra/mod.rs:strength}}
```

While a note starts, the mix begins at the soft end and moves up, so that the upper harmonics
arrive last, as they do from a real horn.

The recordings are the
[University of Iowa's Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html),
made by Lawrence Fritts in an anechoic room and offered for any use. Only the measurements are
kept here, no recording.

## What is simpler than the real thing

- A note is one fixed wave, mixed between soft and loud.
- The spitting start of a hard-tongued note is not here.
- There are no mutes, and a trombone cannot slide from one note to the next.
- The horn's bell points backwards, and much of what an audience hears comes off the wall behind.
  The hall here is the same for every instrument.

Against recordings of notes not used in building them, the harmonics are off by about 1 dB in the
middle case. Nobody has judged them by ear.

## Exercises

1. Play a trumpet softly and loudly at the same pitch. Which harmonics change most?
2. The tuba's lowest notes have very little at their own pitch. Why do you still hear it?
3. Set **Players** to 4. What makes four horns sound unlike one loud horn?
