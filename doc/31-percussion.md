# Percussion

Everything that is struck or shaken. Some have a pitch, as the timpani and the mallet
instruments; others only a colour, as the cymbals and drums.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="percussion">
<button type="button" class="start">Start sound</button>
<p>
<label>Instrument <select class="instrument" data-control="0">
<option value="17" selected>timpani</option>
<option value="18">snare drum</option>
<option value="19">bass drum</option>
<option value="20">cymbal</option>
<option value="21">tam-tam</option>
<option value="22">triangle</option>
<option value="23">tambourine</option>
<option value="24">glockenspiel</option>
<option value="25">xylophone</option>
<option value="26">marimba</option>
<option value="27">vibraphone</option>
<option value="28">tubular bells</option>
<option value="29">celesta</option>
</select></label>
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

Press a key low down to hit harder. Drums and metals without a pitch answer to any key. Only the
vibraphone stops when you let go.


## Together

A short piece of our own, in which the players come in one after another.

<div class="synth" data-instrument="ensemble">
<button type="button" class="start">Start sound</button>
<p>
<label>Plays <select class="plays" data-control="0">
<option value="0">nothing yet</option>
<option value="4">the percussion piece</option>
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

Ravel's *Boléro* rests on a snare drum that plays one rhythm from beginning to end:

<div class="clip" data-video="fqfZz65xrtI" data-start="0" data-end="60">
<p><a href="https://www.youtube.com/watch?v=fqfZz65xrtI">Open the recording on YouTube</a></p>
</div>

## How the sound is made

A struck thing rings at a set of pitches of its own, its **modes**, each dying away at its own
rate. Here each mode is a point going round a circle that shrinks, which takes four
multiplications a sample. For a string or a tube of air the modes are whole multiples of the
lowest, and the ear hears one note. For a bar, a skin or a plate they are not.

A marimba's or xylophone's maker carves the bar from below until its second mode lands on a
whole number, three or four times the first. That is why they sound like notes and a plank does
not.

The glockenspiel, xylophone, marimba, vibraphone, cymbal, tam-tam, triangle and tambourine have
modes measured from recordings. The timpani, snare, bass drum, tubular bells and celesta have
textbook shapes with loudness and decay chosen by hand. The snare's wires and the shimmer of the
cymbal are noise.

The recordings are the
[University of Iowa's Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html),
made by Lawrence Fritts in an anechoic room and offered for any use. Only the measurements are
kept here, no recording.

## What is simpler than the real thing

- A cymbal or tam-tam struck hard passes energy from low modes to high ones, and blooms. Here each
  mode only dies.
- Where a thing is struck, and with what, changes which modes sound. Here there is one way.
- A roll is separate strokes, and a second stroke does not meet the first's ringing.

None has been judged by ear, and the textbook ones not against any recording.

## Exercises

1. Compare the marimba's spectrum with the glockenspiel's. Where is each one's second mode?
2. Why does a timpani have a clear pitch when a bass drum has none?
3. Strike the triangle softly, then hard. What changes besides the loudness?
