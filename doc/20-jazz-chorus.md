# Solid-state clean combo

In 1975 Roland put a chorus into a transistor amp and called it the JC-120 "Jazz Chorus". It has
no valves to distort and two 12-inch speakers, one of which can play the sound a few thousandths
of a second late.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

Use headphones or two speakers: the chorus is the difference between left and right.

<div class="synth" data-instrument="jc120">
<button type="button" class="start">Start sound</button>
<p>
<label>Plug in <select data-control="2">
<option value="0">guitar</option>
<option value="1">electric piano</option>
<option value="2">organ</option>
<option value="3">your recording</option>
<option value="4">bench tone</option>
<option value="5">bass guitar</option>
</select></label>
<label>Recording <input type="file" class="recording" accept="audio/*"></label>
</p>
<p>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.35"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bass <input type="range" data-control="7" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bright (out, in) <input type="range" data-control="14" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
<p>
<label>Effect <select data-control="19">
<option value="0">off</option>
<option value="1">vibrato</option>
<option value="2" selected>chorus</option>
</select></label>
<label>Vibrato speed <input type="range" data-control="16" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Vibrato depth <input type="range" data-control="17" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
<p>
<label>Pickup strength <input type="range" data-control="3" min="0" max="2" step="0.05" value="0.5"> <output></output> V</label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="10">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
<label>Your own speaker (impulse response) <input type="file" class="impulse" accept="audio/*,.wav"></label>
<label>Room level <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

## Compare

Alex Lifeson of Rush
[says in an interview](https://danepstein.substack.com/p/alex-lifeson-rush-hour) that a JC 120
came into the studio and that he "ended up using it quite a bit" on *A Farewell to Kings* (1977).
He does not say on which songs. "Closer to the Heart" is from that album.

<div class="clip" data-video="kyhW2v0NDM0" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=kyhW2v0NDM0">Open the recording on YouTube</a></p>
</div>

## Take it apart

<div class="synth" data-instrument="jc120-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="6" min="40" max="2000" step="10" value="440"> <output></output> Hz</label>
<label>Input <input type="range" data-control="3" min="0" max="2" step="0.02" value="0.2"> <output></output> V</label>
<label>Volume <input type="range" data-control="0" min="0" max="1" step="0.05" value="0.35"> <output></output></label>
<label>Treble <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Middle <input type="range" data-control="8" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Bright (out, in) <input type="range" data-control="14" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Speaker (off, on) <input type="range" data-control="4" min="0" max="1" step="1" value="0"> <output></output></label>
</p>
</div>

### Transistors instead of valves

The preamp uses field-effect transistors, which behave much like small valves on a low supply. The
tone stack between them is a relative of the [blackface's](18-blackface.md), with values scaled for
the lower resistances, and a middle control:

```rust,ignore
{{#include ../crates/dsp/src/jc.rs:stack}}
```

### The chorus

The same note twice, one copy a little late, sounds thicker. If the delay also changes, the late
copy's pitch drifts against the first. Here the two copies are not mixed in the amp: each has its
own speaker, and they meet in the room. **Vibrato** plays only the moving copy.

```rust,ignore
{{#include ../crates/dsp/src/jc.rs:chorus}}
```

## What is simpler than the real thing

- Only one channel's tone circuit is here, with the chorus after it. The amp's distortion and
  reverb are left out.
- The values are from [a hobbyist's drawing](https://juggbox.blog.jp/archives/24664983.html) of the
  early version. It gives 220 kΩ for the first transistor's bias resistor, which would leave that
  transistor no voltage to work with; the model uses 1 MΩ, as the two stages like it do. The
  supply voltage is not on the drawing and is taken as 30 V.
- The chorus's delay, speed and depth are chosen, not derived from the circuit. The drawing's
  oscillator values would make it far faster than a chorus.
- The power amplifier is only a gain with a hard limit.
- The preamp agrees with the circuit simulator [ngspice](https://ngspice.sourceforge.io/) given the
  same transistor law. Nothing has been compared with a real amp.
- The speakers are modelled by hand unless you load your own.

## Exercises

1. Switch between off and chorus with headphones on, then with one ear covered. What is lost?
2. Set the vibrato's depth to zero. What is left?
3. Turn **Middle** from one end to the other, and compare with the blackface's fixed scoop.
