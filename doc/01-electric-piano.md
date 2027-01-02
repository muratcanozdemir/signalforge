# FM electric piano

The electric piano of countless 1980s ballads: the "E.Piano" sound of the Yamaha DX7 digital
synthesizer. It is made of six sine waves per note, and nothing else.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/demo.js"></script>

## Play it

<div class="synth" data-instrument="piano">
<button type="button" class="start">Start sound</button>
<p>
<label>Brightness <input type="range" data-control="0" min="0" max="2" step="0.05" value="1"> <output></output></label>
<label>Tine <input type="range" data-control="1" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
<label>Sustain <input type="range" data-control="2" min="0.2" max="3" step="0.1" value="1"> <output></output></label>
<label>Shimmer <input type="range" data-control="3" min="0" max="20" step="0.5" value="4"> <output></output> cents</label>
<label>Tremolo <input type="range" data-control="4" min="0" max="1" step="0.05" value="0.3"> <output></output></label>
<label>Volume <input type="range" data-control="5" min="0" max="1" step="0.05" value="0.5"> <output></output></label>
</p>
</div>

Click the keys (lower on a key is louder), or play from <kbd>a</kbd> to <kbd>;</kbd> on your
keyboard. Play softly, then hard: the note gets brighter, not only louder.

## Compare

The opening of Whitney Houston's *Greatest Love of All* (1985) is a well-known example of this
kind of sound.
[Reverb Machine](https://reverbmachine.com/blog/exploring-the-yamaha-dx7-pt2/) lists it with the
ballads tied to the DX7 patch, and notes a debate about which of them used the DX7, a modified
Rhodes piano, or both.
The [Rhodes](26-rhodes-clavinet.md) has a page of its own.

<div class="clip" data-video="YohL_QJhFaw" data-start="0" data-end="8">
<p><a href="https://www.youtube.com/watch?v=YohL_QJhFaw&t=0s">Open the recording on YouTube</a></p>
</div>

## Take it apart

One sine, the **modulator**, pushes the phase of another, the **carrier**. The **index** says how
hard it pushes.

<div class="synth" data-instrument="fm-bench">
<button type="button" class="start">Start the tone</button>
<p>
<label>Carrier <input type="range" data-control="1" min="100" max="1000" step="10" value="400"> <output></output> Hz</label>
<label>Modulator ÷ carrier <input type="range" data-control="2" min="0.25" max="14" step="0.25" value="1"> <output></output></label>
<label>Index <input type="range" data-control="3" min="0" max="8" step="0.1" value="1"> <output></output></label>
</p>
</div>

Try these:

1. **Index 0.** One line in the spectrum: a plain sine.
2. **Raise the index slowly.** New lines appear, evenly spaced, and the tone brightens. This is
   what striking a key harder does.
3. **Ratio 1, then 2.** At 1 every harmonic is there. At 2 only the odd ones: a hollower sound.
4. **Ratio 3.5.** The lines no longer fit one pitch, and it sounds like a bell.
5. **Ratio 14, index low.** A faint high partial beside the fundamental: the tine.

## Why the lines appear

The tone is

$$y(t) = \sin\big(2\pi f_c t + I \sin 2\pi f_m t\big)$$

with carrier frequency $f_c$, modulator frequency $f_m$ and index $I$. It can be
rewritten exactly as a sum of ordinary sines:

$$y(t) = \sum_{n=-\infty}^{\infty} J_n(I)\, \sin\big(2\pi (f_c + n f_m) t\big)$$

So there is a line at every $f_c + n f_m$, and its height is $J_n(I)$, the Bessel function
of the first kind. The squares in the plot above are those predictions. A line that would fall
below 0 Hz comes back at the positive frequency with its sign flipped, where it adds to or cancels
whatever is there.

$J_n(I)$ is tiny once $n$ exceeds $I + 1$, so the tone is about
$2 (I + 1) f_m$ wide. This is **Carson's rule**, the same one that sets the width of an FM
radio station. Lines above half the sample rate would fold back as wrong notes, so the code lowers
the index of high notes until they fit.

## From two sines to a piano

Each note runs three carrier and modulator pairs:

| Pair | Ratio | What it does |
|---|---|---|
| Body | 1 | The tone. Its index follows the velocity squared, and fades as the note rings |
| Twin | 1, a few cents sharp | Beats slowly against the body: the shimmer |
| Tine | 14 | The metallic attack, gone in a tenth of a second |

The pair is only this:

```rust,ignore
{{#include ../crates/dsp/src/fm.rs:pair}}
```

and the voices are mixed like this:

```rust,ignore
{{#include ../crates/dsp/src/piano.rs:voice}}
```

Note that the code moves the *phase* of the carrier, which is what the DX7 does too. "FM" is the
usual name.

For what a sine and its phase are, see Waveguide's chapter on [signals and complex numbers](https://muratcanozdemir.github.io/waveguide/01-signals-and-complex-numbers.html).

## Exercises

1. At which index does the carrier line first vanish? Find it by ear and plot, then look up the
   first zero of $J_0$.
2. With ratio 1, why can the second line be weaker than you expect from $J_1(I)$ alone?
3. Set brightness to 0 on the piano. What is left, and why does it still sound struck?
4. Change the tine ratio in `piano.rs` from 14 to 3.5. What does the instrument turn into?
