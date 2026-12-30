# Vocal tract

The last page set its resonances by hand. Here they come from a shape. The throat and mouth are
one bent tube about 17 cm long, and widening or narrowing it in places is most of what making a
vowel is.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="tract">
<button type="button" class="start">Start sound</button>
<p>Shapes:
<button type="button" data-shape="1.1, 2.3, 8.0, 5.2, 1.3, 0.5, 0.5, 3.7">ee</button>
<button type="button" data-shape="1.2, 1.9, 4.6, 5.5, 3.1, 2.5, 4.2, 4.8">eh</button>
<button type="button" data-shape="1.8, 0.5, 0.3, 1.7, 4.0, 7.8, 7.4, 5.4">ah</button>
<button type="button" data-shape="2.0, 0.3, 0.3, 0.9, 2.3, 7.2, 4.0, 1.0">aw</button>
<button type="button" data-shape="4.5, 2.1, 6.9, 1.0, 0.4, 2.5, 6.0, 0.4">oo</button>
</p>
<p>
<label>Length <input type="range" data-control="8" min="13" max="20" step="0.5" value="17.5"> <output></output> cm</label>
<label>Effort <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato <input type="range" data-control="10" min="0" max="100" step="5" value="40"> <output></output> cents</label>
<label>Breath <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.15"> <output></output></label>
<label>Volume <input type="range" data-control="12" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
</p>
<p>
<label>Sings <select class="plays" data-control="13">
<option value="0">your keys only</option>
<option value="1">Daisy Bell</option>
<option value="2">the five vowels</option>
</select></label>
</p>
<details>
<summary>Areas of the tube, in cm², from the folds to the lips</summary>
<p>
<label>1 <input type="range" data-control="0" min="0.2" max="8" step="0.1" value="1.8"> <output></output></label>
<label>2 <input type="range" data-control="1" min="0.2" max="8" step="0.1" value="0.5"> <output></output></label>
<label>3 <input type="range" data-control="2" min="0.2" max="8" step="0.1" value="0.3"> <output></output></label>
<label>4 <input type="range" data-control="3" min="0.2" max="8" step="0.1" value="1.7"> <output></output></label>
<label>5 <input type="range" data-control="4" min="0.2" max="8" step="0.1" value="4.0"> <output></output></label>
<label>6 <input type="range" data-control="5" min="0.2" max="8" step="0.1" value="7.8"> <output></output></label>
<label>7 <input type="range" data-control="6" min="0.2" max="8" step="0.1" value="7.4"> <output></output></label>
<label>8 <input type="range" data-control="7" min="0.2" max="8" step="0.1" value="5.4"> <output></output></label>
</p>
</details>
</div>

The picture above the tube is the same shape, bent to where it lies in a head: the shaded part is
air, narrow where the tongue comes close and wide where it falls away.

Hold a key, then drag the tube. The five buttons jump to shapes that sound roughly like each
vowel, and so do the number keys **1** to **5**, which work while a note is held. With **Hold
note** ticked a key stays down until it or another is pressed, which leaves a finger free for the
vowels.

**Sings** lets the tube sing by itself, a vowel to each syllable: the opening of Harry Dacre's
*Daisy Bell* (1892), or the five vowels up and down a chord. A shape you set meanwhile lasts until
the next syllable. The other controls work throughout.

## Compare

In 1961 at Bell Labs, John Kelly and Carol Lochbaum made an IBM computer sing *Daisy Bell* with a
tube model of this kind, over an accompaniment by Max Mathews. It is
[said to be the first computer to sing](https://www.guinnessworldrecords.com/world-records/454935-first-song-performed-using-computer-speech-synthesis).
No upload by its owner was found, so no clip is embedded here.

## Take it apart

### A tube in pieces

Cut the tube into short equal sections, each as long as sound travels in one sample: about 7 mm
at 48,000 samples a second, so 24 of them make 17.5 cm. In each section there is one wave going
towards the lips and one coming back.

### A change of width

Where a section of area $A_k$ meets one of area $A_{k+1}$, part of each wave turns back. For
pressure waves the share is

$$r_k = \frac{A_k - A_{k+1}}{A_k + A_{k+1}},$$

nothing where the widths match, and nearly all at a nearly closed gap. With $f$ the wave arriving
from the folds' side and $b$ the one arriving from the lips' side, what leaves is
$f + r(f - b)$ onwards and $b + r(f - b)$ back. That takes one multiplication for each junction.

At the folds the tube is nearly closed, and returning waves turn round there. At the lips it
opens to the room: low frequencies turn back upside down, and high ones mostly get out.

What is heard is the flow through the lips, $f - b$ there. The singers' buzz is the *change* in
the flow from the folds, which already counts what lips do on the way out to the room. Count it
twice and the high frequencies drown the first two resonances, so that every vowel sounds like a
thin "ee". A last gentle roll-off above 3 kHz stands for the soft walls of a real throat.

```rust,ignore
{{#include ../crates/dsp/src/tract.rs:tube}}
```

### Where the vowels come from

A uniform tube closed at one end and open at the other holds a quarter of a wave, three quarters,
five quarters and so on: for 17.5 cm, about 500, 1500 and 2500 Hz. That is a neutral "uh".
Narrowing the tube where a resonance's pressure swings most raises that resonance, and narrowing
it where the air moves most lowers it. Each vowel is a different set of such pushes and pulls.

Waveguide's [voice call](https://muratcanozdemir.github.io/waveguide/capstone-voice.html) goes the
other way: **linear prediction** listens to speech and finds a filter that would have made it,
which can be read as a tube like this one, and sends that instead of the sound.

## What is simpler than the real thing

The tube is straight and has no nose, tongue tip or teeth, so it makes vowels only. Its walls are
rigid, and one filter stands in for what they soak up. The areas are set at eight places. They
were fitted to the vowels' resonances, not measured from a person. Length changes in steps of one
section. The folds are not affected by the waves that come back to them, as real ones are a
little.

## Exercises

1. Make the tube uniform and read the resonances off the spectrum. Then halve its length with
   pencil and paper: where would they go?
2. Starting uniform, narrow only the lips. Which way does the first resonance move? Narrow only
   next to the folds. Which way now?
3. Why does a tube with all areas doubled sound the same?
4. What must change in the program to add a nose?
