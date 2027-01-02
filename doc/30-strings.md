# Strings

Violins, violas, cellos and double basses are bowed, and sit together in sections: many players on
the same notes, none quite together. That is the sound of an orchestra more than any other. The
harp sits with them, plucked.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="strings">
<button type="button" class="start">Start sound</button>
<p>
<label>Instrument <select class="instrument" data-control="0">
<option value="12" selected>violins</option>
<option value="13">violas</option>
<option value="14">cellos</option>
<option value="15">double basses</option>
<option value="16">harp</option>
</select></label>
<label>Soft to loud <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Players <input type="range" data-control="2" min="1" max="8" step="1" value="6"> <output></output></label>
<label>Vibrato <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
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

Set **Players** to 1 for a soloist. The harp has one player and no bow, so only the hall, the
volume and the tune apply to it.

Barber's *Adagio for Strings* is for strings alone.

<div class="clip" data-video="XXLLFukDsvw" data-start="0" data-end="90">
<p><a href="https://www.youtube.com/watch?v=XXLLFukDsvw">Open the recording on YouTube</a></p>
</div>

## Together

Pachelbel's *Canon*: one line, taken up by the first violins, then the second, then the violas,
each a turn later, over eight notes in the cellos and basses that go round and round. A harp
fills in.

<div class="synth" data-instrument="ensemble">
<button type="button" class="start">Start sound</button>
<p>
<label>Plays <select class="plays" data-control="0">
<option value="0">nothing yet</option>
<option value="3">Canon</option>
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

<div class="clip" data-video="TfbxBHshlqk" data-start="0" data-end="90">
<p><a href="https://www.youtube.com/watch?v=TfbxBHshlqk">Open the recording on YouTube</a></p>
</div>

## How the sound is made

Each bowed note is a wave with the strengths of harmonics measured from real notes, as for the
[woodwinds](27-woodwinds.md). A section is the same wave played several times over, each player a
few cents out of tune, with a vibrato of their own speed and a start a few hundredths of a second
apart. Their waves drift in and out of step, and the loudness shimmers. One player made louder
never does that.

The harp is not bowed, so it is not held: it is a set of harmonics that each ring and die, the
high ones first, and every third missing because the string is plucked a third of the way along.

The recordings are the
[University of Iowa's Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html),
made by Lawrence Fritts in an anechoic room and offered for any use. Only the measurements are
kept here, no recording. The harp was not recorded there, and its numbers are textbook ones.

## Take it apart: the bow

This model has no measurements. A wave goes to and fro along a string, and a bow feeds it. It
sounds less like a violin than the one above. Compare them.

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

The method follows Julius Smith's
[Physical Audio Signal Processing](https://ccrma.stanford.edu/~jos/pasp/) and Perry Cook's
[Synthesis ToolKit](https://github.com/thestk/stk).

## What is simpler than the real thing

- Vibrato moves the pitch and loudness, but not the colour, which a real violin's body changes as
  the pitch moves across its resonances.
- There is no plucking or trembling of the bow, and no sliding between notes.
- Each note is read from one string's recording; a player may choose another.
- The model's body is four resonances, where a real one has hundreds.

Against recordings of notes not used in building them, the harmonics of the violin and cello are
off by about 5 dB in the middle case. Nobody has judged them by ear.

## Exercises

1. Set **Players** to 1, then 2, then 8. When does it stop sounding like separate people?
2. Switch the vibrato off in a section. Does it still shimmer?
3. In the model, bow very hard and very slowly. What happens, and why?
