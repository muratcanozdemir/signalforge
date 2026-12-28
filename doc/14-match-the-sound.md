# Match the sound

Six sounds, each made with the [signal chain](13-signal-chain.md) with its knobs hidden. Listen,
build your own chain, and see how close you get.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play

<div class="synth game">
<button type="button" class="start">Start the game</button>
<p>
<label>Target <select class="round">
<option value="0">1. Bright and clean</option>
<option value="1">2. Warm and ragged</option>
<option value="2">3. Down at the beach</option>
<option value="3">4. Stadium lead</option>
<option value="4">5. Sunday spin</option>
<option value="5">6. Deep space</option>
</select></label>
<button type="button" data-play="target" disabled>Play the target</button>
<button type="button" data-play="mine" disabled>Play mine and score it</button>
<button type="button" class="answer" disabled>Show the answer</button>
</p>
<p><output class="result" aria-live="polite"></output></p>
<fieldset>
<legend>1. Instrument</legend>
<label>Play <select data-control="0">
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">synth bass</option>
<option value="4">pad</option>
</select></label>
<label>Strength <input type="range" data-control="1" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
</fieldset>
<fieldset>
<legend>2. Overdrive pedal</legend>
<label>Pedal (out, in) <input type="range" data-control="2" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Drive <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Tone <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</fieldset>
<fieldset>
<legend>3. Amp and speaker</legend>
<label>Amp <select data-control="6">
<option value="0">none</option>
<option value="1" selected>small tweed</option>
<option value="2">big tweed</option>
<option value="3">JTM45</option>
<option value="4">Plexi</option>
<option value="5">chime</option>
</select></label>
<label>Volume <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.4"> <output></output></label>
<label>Treble <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.6"> <output></output></label>
<label>Bass <input type="range" data-control="9" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="10" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Presence or cut <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="12" min="0" max="1" step="1" value="1"> <output></output></label>
</fieldset>
<fieldset>
<legend>4. Effects</legend>
<label>Chorus <select data-control="13">
<option value="0">off</option>
<option value="1">I</option>
<option value="2">II</option>
</select></label>
<label>Rotating speaker <select data-control="14">
<option value="0">off</option>
<option value="1">slow</option>
<option value="2">fast</option>
</select></label>
<label>Tremolo depth <input type="range" data-control="15" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Tremolo speed <input type="range" data-control="16" min="1" max="12" step="0.5" value="5"> <output></output> Hz</label>
<label>Echo level <input type="range" data-control="17" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Echo time <input type="range" data-control="18" min="0.05" max="1" step="0.01" value="0.35"> <output></output> s</label>
<label>Echo repeats <input type="range" data-control="19" min="0" max="0.9" step="0.05" value="0.35"> <output></output></label>
<label>Reverb level <input type="range" data-control="20" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label>Reverb time <input type="range" data-control="21" min="0.3" max="4" step="0.1" value="1.5"> <output></output> s</label>
</fieldset>
</div>

1. Press **Play the target** as often as you like.
2. Set the controls. They do the same here as on the [signal chain](13-signal-chain.md), where you
   can try them while playing keys.
3. **Play mine and score it** plays your chain with the same notes. A score of 80 counts as a match.

Each round takes a moment to work out. Both sounds are played equally loud, so level does not
count. The targets need no more than five stages at once, and the early ones only an amp. Best
scores stay in your browser.

## How the score works

Each sound is cut into frames of a few hundredths of a second, and each frame's spectrum into 24
bands of equal musical width. The level of every band of every frame, in decibels under the
loudest, makes a picture of the sound. The score compares two pictures point by point. If they are
\\( d \\) decibels apart on average,

$$
\text{score} = 100\, e^{-d / 5}
$$

The hint comes from a few summaries of the same pictures: the balance of treble and bass, how much
sound is left near the end, and how much it changes from frame to frame.

```rust,ignore
{{#include ../crates/dsp/src/game.rs:judge}}
```

For what a spectrum is, see Waveguide's chapter on
[Fourier series](https://muratcanozdemir.github.io/waveguide/02-fourier-series.html).

**A score is not an ear.** The pictures ignore phase, and count a difference you can hardly hear
the same as one you cannot miss. Two sounds can score well and still feel different. Trust your
ears first.

## The targets

The answers are in the code, for anyone who would rather read than listen.

<details>
<summary>Show the code</summary>

```rust,ignore
{{#include ../crates/dsp/src/game.rs:targets}}
```

</details>

## Exercises

1. Match target 3 with a different amp. How high can you get, and what gives it away?
2. Which scores higher against target 4: the right echo with the wrong amp, or the reverse?
3. Find two settings that sound different to you and score above 90 against each other. What did
   the pictures miss?
