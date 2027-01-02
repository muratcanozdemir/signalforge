# Wah, fuzz and phaser

Three pedals, each with a sound you would know in a second: the Dunlop Cry Baby wah, the Dallas
Arbiter Fuzz Face and the MXR Phase 90.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play them

<div class="synth" data-instrument="pedals">
<button type="button" class="start">Start sound</button>
<fieldset>
<legend>Wah</legend>
<label>Wah (out, in) <input type="range" data-control="0" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Treadle (heel to toe) <input type="range" data-control="1" min="0" max="1" step="0.01" value="0.5"> <output></output></label>
<label>Rock it by itself (0 = by hand) <input type="range" data-control="2" min="0" max="5" step="0.1" value="0"> <output></output> Hz</label>
</fieldset>
<fieldset>
<legend>Fuzz</legend>
<label>Fuzz pedal (out, in) <input type="range" data-control="3" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Fuzz <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
<label>Guitar's volume <input type="range" data-control="5" min="0" max="1" step="0.01" value="1"> <output></output></label>
<label>Level <input type="range" data-control="6" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</fieldset>
<fieldset>
<legend>Phaser</legend>
<label>Phaser (out, in) <input type="range" data-control="7" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Speed <input type="range" data-control="8" min="0.05" max="8" step="0.05" value="0.8"> <output></output> Hz</label>
<label>Feedback <input type="range" data-control="9" min="0" max="0.7" step="0.05" value="0"> <output></output></label>
</fieldset>
<p>
<label>Speaker (off, on) <input type="range" data-control="10" min="0" max="1" step="1" value="1"> <output></output></label>
<label>Plays <select class="plays" data-control="11">
<option value="0">your keys only</option>
<option value="1">strummed chords</option>
<option value="2">picked arpeggio</option>
<option value="3">lead line</option>
</select></label>
</p>
</div>

The [plucked guitar](07-plucked-guitar.md) goes through the wah, then the fuzz, then the phaser,
into a big closed speaker. The fuzz starts switched in.

## Compare

**Fuzz.** *Purple Haze* (1967) is often credited to a Fuzz Face, though accounts of which boxes
were used differ, and the solo goes through an octave device that is not modelled here.

<div class="clip" data-video="WGoDaYjdfSg" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=WGoDaYjdfSg">Open the recording on YouTube</a></p>
</div>

**Wah.** *Voodoo Child (Slight Return)* (1968) opens with one of the best-known wah parts there is.
A Vox wah is usually named, of which the Cry Baby is a copy.

<div class="clip" data-video="L7UMubmfbH0" data-start="0" data-end="30">
<p><a href="https://www.youtube.com/watch?v=L7UMubmfbH0">Open the recording on YouTube</a></p>
</div>

**Phaser.** *Ain't Talkin' 'bout Love* (1978): the Phase 90 is
[closely associated with Eddie Van Halen](https://www.guitarplayer.com/gear/mxr-phase-90-phaser-pedal),
and the slow whoosh on the opening figure is usually put down to it.

<div class="clip" data-video="qtwBFz6lfrY" data-start="0" data-end="20">
<p><a href="https://www.youtube.com/watch?v=qtwBFz6lfrY">Open the recording on YouTube</a></p>
</div>

## Take the fuzz apart

Feed it a plain sine.

<div class="synth" data-instrument="fuzz-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Pitch <input type="range" data-control="1" min="80" max="2000" step="10" value="220"> <output></output> Hz</label>
<label>Input <input type="range" data-control="2" min="0.002" max="1" step="0.002" value="0.05"> <output></output> V</label>
<label>Fuzz <input type="range" data-control="3" min="0" max="1" step="0.05" value="0.8"> <output></output></label>
</p>
</div>

1. **Input 0.002 V, fuzz 0.** Nearly a sine. Turn the fuzz up: much louder, and no longer one.
2. **Input 0.05 V.** Already flattened, and not alike top and bottom: even harmonics as well as odd.
3. **Input 0.5 V.** Close to a square wave of uneven halves.

A **transistor** is two diodes back to back, sharing a very thin middle layer: the base. Push a
small current into the base and a current many times larger flows from collector to emitter,
because what sets out across one diode mostly carries straight on through the other. Ebers and
Moll wrote that down:

```rust,ignore
{{#include ../crates/dsp/src/bjt.rs:bjt}}
```

The Fuzz Face is two of them and hardly anything else:

```rust,ignore
{{#include ../crates/dsp/src/stomp.rs:fuzz}}
```

The first amplifies about as much as it can, and drives the second directly. Nothing would hold
them steady except the 100 kΩ resistor from the second's emitter back to the first's base: if the
second passes more current, its emitter rises, that turns the first on harder, and the first's
collector pulls the second back down. This **feedback** sets where both rest, which the
[solver](08-overdrive.md) finds before the first sample.

The fuzz knob does not touch the signal's path. It moves a large capacitor along the 1 kΩ under
the second transistor. Resistance left unbridged there makes the emitter follow the base, which
takes gain away.

The same pedal is famous for two habits, and both come out of the circuit:

- **It loads the guitar.** Its input is a low resistance, so the pickup's own resistance matters.
- **It cleans up.** Turn the guitar's volume down and the fuzz all but goes: the guitar's own volume
  pot, now standing between pickup and pedal, starves its input. Try it above.

## The wah

A coil and a capacitor together resonate, at

$$
f = \frac{1}{2\pi\sqrt{LC}}
$$

With $L$ = 500 mH and $C$ = 10 nF that is 2,251 Hz. The trick is that the treadle changes the
capacitor without a variable capacitor. A transistor pulls the far end of it the opposite way to
the near end, by as much as the treadle's pot allows, so it takes more charge for each volt and
looks many times larger than it is. Heel down it looks 25 times larger, and the peak falls five
times, to 450 Hz.

```rust,ignore
{{#include ../crates/dsp/src/stomp.rs:wah}}
```

A peak that moves like that is what a mouth does from "oo" to "ah": see
[the singing voice](21-singing-voice.md).

## The phaser

An **all-pass** filter changes no level at all, only timing: low pitches come through on time,
high ones half a turn late. Four in a row are a whole two turns late at the top, and pass through
half a turn and one and a half on the way. Added to the untouched sound, those two pitches cancel:
two **notches**. A slow triangle wave opens and shuts transistors that stand in for each stage's
resistor, and the notches sweep up and down.

```rust,ignore
{{#include ../crates/dsp/src/stomp.rs:phaser}}
```

Each stage turns $2\arctan(f/f_c)$, so the notches sit at $f_c \tan(\pi/8)$ and
$f_c \tan(3\pi/8)$: about 0.41 and 2.4 times the corner, and always the same ratio apart.

## What is simpler than the real thing

- The fuzz is checked against the circuit simulator [ngspice](https://ngspice.sourceforge.io/),
  with typical germanium figures. It is mirrored to NPN, does not drift with temperature or leak,
  and sees the pickup as a resistance only, without its coil.
- The wah is not solved as a circuit. It is a resonant filter put where the coil and capacitor
  say, with a fixed sharpness and height.
- The phaser's transistors are taken to sweep its corner evenly between 141 Hz and 1.6 kHz.
  Their own distortion is left out.

None of the three has been compared with a pedal.

## Exercises

1. What ratio of frequencies separates the phaser's two notches?
2. Put the wah after the fuzz in `stomp.rs` instead of before. Why does it sound so different?
3. Raise the 33 kΩ resistor in the fuzz to 68 kΩ. Where does the second collector rest now?
4. Add two more all-pass stages. How many notches are there?
