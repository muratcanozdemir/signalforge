# Drawbar organ and rotating speaker

The organ of soul, gospel, jazz and rock: the Hammond, played through a Leslie, a cabinet in which
the speakers spin.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="organ">
<button type="button" class="start">Start sound</button>
<p>
<label>16′ <input type="range" data-control="0" min="0" max="8" step="1" value="8"> <output></output></label>
<label>5⅓′ <input type="range" data-control="1" min="0" max="8" step="1" value="8"> <output></output></label>
<label>8′ <input type="range" data-control="2" min="0" max="8" step="1" value="8"> <output></output></label>
<label>4′ <input type="range" data-control="3" min="0" max="8" step="1" value="0"> <output></output></label>
<label>2⅔′ <input type="range" data-control="4" min="0" max="8" step="1" value="0"> <output></output></label>
<label>2′ <input type="range" data-control="5" min="0" max="8" step="1" value="0"> <output></output></label>
<label>1⅗′ <input type="range" data-control="6" min="0" max="8" step="1" value="0"> <output></output></label>
<label>1⅓′ <input type="range" data-control="7" min="0" max="8" step="1" value="0"> <output></output></label>
<label>1′ <input type="range" data-control="8" min="0" max="8" step="1" value="0"> <output></output></label>
</p>
<p>
<label>Speaker (stop, slow, fast) <input type="range" data-control="9" min="0" max="2" step="1" value="1"> <output></output></label>
<label>Percussion <input type="range" data-control="10" min="0" max="1" step="1" value="0"> <output></output></label>
<label>Volume <input type="range" data-control="11" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Hold a chord, then move **speaker** between slow and fast and listen to it get there.

## Compare

Procol Harum's *A Whiter Shade of Pale* (1967), with Matthew Fisher on a Hammond, opens with one
of the best-known organ lines there is.
[The song's history](https://en.wikipedia.org/wiki/A_Whiter_Shade_of_Pale) gives the background.

<div class="clip" data-video="hxa6GUIkNac" data-start="0" data-end="25">
<p><a href="https://www.youtube.com/watch?v=hxa6GUIkNac">Open the recording on YouTube</a></p>
</div>

## Take it apart

### Building a tone from sines

Inside the organ, 91 toothed wheels spin beside magnets, and each gives one near-pure sine. A key
takes nine of them, and the nine **drawbars** set how much of each. This is **additive
synthesis**, and the reverse of a Fourier series: instead of finding the sines in a wave, you
choose them.

The bars are named after organ pipe lengths. 8′ is the pitch of the key; halving the length
doubles the frequency. 2⅔′ is the third harmonic and 1⅗′ the fifth.

Try these:

1. **Only 8′.** A plain sine.
2. **Add 4′, then 2⅔′, then 2′.** One harmonic at a time, the tone brightens. Watch the spectrum.
3. **16′, 5⅓′ and 8′ at full.** The classic rock and jazz setting.
4. **All nine at full.** The full church sound.

```rust,ignore
{{#include ../crates/dsp/src/organ.rs:drawbars}}
```

```rust,ignore
{{#include ../crates/dsp/src/organ.rs:mix}}
```

### The rotating speaker

A speaker coming towards you sounds higher, and going away lower: the **Doppler effect**. A horn
spinning at $f$ turns a second, with its mouth $r$ from the axle, moves towards you at up to
$2\pi f r$, so the pitch swings by a factor of $1 \pm 2\pi f r / c$. At the fast speed that is
about $\pm 2\%$, a third of a semitone.

It is also louder when it faces you. The highs go to the horn and the lows to a heavy drum, which
takes longer to change speed.

```rust,ignore
{{#include ../crates/dsp/src/leslie.rs:leslie}}
```

For why any repeating wave is a sum of sines, see Waveguide's chapter on [Fourier series](https://muratcanozdemir.github.io/waveguide/02-fourier-series.html).

## What is simpler than the real thing

The wheels here are pure and exactly tuned; the real ones are slightly off, leak into each other,
and are geared to close approximations of equal temperament. There is no cabinet, no valve
amplifier overdriving, and no vibrato circuit.

## Exercises

1. Every drawbar is a harmonic of the 16′ pitch: which harmonic is each? Which two are not
   harmonics of the 8′?
2. Check the 2% above from the radius in `leslie.rs`, taking sound at 343 m/s.
3. Why does the percussion sound only on the first key of a chord played smoothly?
4. Add the leakage: let each wheel bleed a little into its neighbours. What changes?
