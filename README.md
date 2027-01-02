# Signalforge

Well-known synthesizer sounds, instruments, pedals and famous amps, built from scratch in Rust
and playable in the browser.

**Read and play:** <https://muratcanozdemir.github.io/signalforge/>

## Pages

| Page | What you get |
|---|---|
| [FM electric piano](https://muratcanozdemir.github.io/signalforge/01-electric-piano.html) | the DX7-style electric piano, and the FM behind it |
| [Fat synth bass](https://muratcanozdemir.github.io/signalforge/02-synth-bass.html) | a Minimoog-style bass, and the ladder filter |
| [Acid line](https://muratcanozdemir.github.io/signalforge/03-acid-line.html) | a TB-303-style sequencer with accent and slide |
| [Warm pad](https://muratcanozdemir.github.io/signalforge/04-warm-pad.html) | a Juno-style polyphonic pad with its stereo chorus |
| [Drawbar organ](https://muratcanozdemir.github.io/signalforge/05-drawbar-organ.html) | a Hammond-style organ through a rotating speaker |
| [Drum machine](https://muratcanozdemir.github.io/signalforge/06-drum-machine.html) | an 808-style kit and sequencer, made without samples |
| [Plucked guitar](https://muratcanozdemir.github.io/signalforge/07-plucked-guitar.html) | a clean electric guitar from a string model and its pickup |
| [Rhodes and Clavinet](https://muratcanozdemir.github.io/signalforge/26-rhodes-clavinet.html) | two electric keyboards from their tines, strings and pickups |
| [Overdrive pedal](https://muratcanozdemir.github.io/signalforge/08-overdrive.html) | a Tube Screamer-style pedal, solved as a circuit |
| [Wah, fuzz and phaser](https://muratcanozdemir.github.io/signalforge/24-stompboxes.html) | Cry Baby, Fuzz Face and Phase 90-style pedals, the fuzz solved as a circuit |
| [Compressor and tape echo](https://muratcanozdemir.github.io/signalforge/25-compressor-echo.html) | a Dyna Comp-style compressor and an echo that works like a loop of tape |
| [Small tweed combo](https://muratcanozdemir.github.io/signalforge/09-tweed-deluxe.html) | a Fender Deluxe 5E3-style valve amp, with your own recordings if you like |
| [Big tweed combo](https://muratcanozdemir.github.io/signalforge/10-tweed-bassman.html) | a Fender Bassman 5F6-A-style amp, with its three tone controls and speaker feedback |
| [British stack](https://muratcanozdemir.github.io/signalforge/11-british-stack.html) | Marshall JTM45 and "Plexi"-style heads |
| [Chime combo](https://muratcanozdemir.github.io/signalforge/12-chime.html) | a Vox AC30 Top Boost-style amp |
| [Blackface combo](https://muratcanozdemir.github.io/signalforge/18-blackface.html) | a Fender Deluxe Reverb-style amp: scooped tone, spring reverb and tremolo |
| [High-gain head](https://muratcanozdemir.github.io/signalforge/19-high-gain.html) | a Marshall JCM800 2203-style head: three stages of distortion and a master volume |
| [Solid-state clean combo](https://muratcanozdemir.github.io/signalforge/20-jazz-chorus.html) | a Roland JC-120-style amp: transistor preamp and stereo chorus |
| [Singing voice](https://muratcanozdemir.github.io/signalforge/21-singing-voice.html) | vowels made from a buzz and a few resonances, and a talk box for the guitar |
| [Vocal tract](https://muratcanozdemir.github.io/signalforge/22-vocal-tract.html) | a throat and mouth to reshape by hand, as a tube that waves run along |
| [Vocoder](https://muratcanozdemir.github.io/signalforge/23-vocoder.html) | the robot voice: speech's shape on a synthesizer's sound, with your own recordings if you like |
| [Woodwinds](https://muratcanozdemir.github.io/signalforge/27-woodwinds.html) | piccolo to contrabassoon, and working models of a reed and a jet |
| [Brass](https://muratcanozdemir.github.io/signalforge/29-brass.html) | horn, trumpet, trombone and tuba, brighter the harder they blow |
| [Strings](https://muratcanozdemir.github.io/signalforge/30-strings.html) | violin, viola, cello and bass sections, harp, and a working model of the bow |
| [Percussion](https://muratcanozdemir.github.io/signalforge/31-percussion.html) | timpani, drums, cymbals, mallets and bells, and the celesta |
| [The whole orchestra](https://muratcanozdemir.github.io/signalforge/32-full-orchestra.html) | Grieg's Mountain King at full length, Beethoven, Dvořák and Offenbach, on a concert-hall stage |
| [Signal chain](https://muratcanozdemir.github.io/signalforge/13-signal-chain.html) | an instrument, the pedal, any of the amps and effects in one line, to make a sound of your own |
| [Match the sound](https://muratcanozdemir.github.io/signalforge/14-match-the-sound.html) | a game: rebuild a hidden sound with the chain, and get a score |
| [Measure your speaker](https://muratcanozdemir.github.io/signalforge/28-measure-speaker.html) | play a rising tone through your own cabinet, and hear the amps through it |
| [Studio bass combo](https://muratcanozdemir.github.io/signalforge/15-bass-combo.html) | an Ampeg B-15-style valve bass amp, with a bass guitar to play it |
| [Big bass head](https://muratcanozdemir.github.io/signalforge/16-big-bass-head.html) | an Ampeg SVT-style 300-watt head with six output tubes |
| [Solid-state bass head](https://muratcanozdemir.github.io/signalforge/17-solid-state-bass.html) | a Gallien-Krueger 800RB-style head: op-amps, a transistor boost and four tone bands |

The guitar and the bass guitar can play by themselves. The amps drive a modelled speaker, and
each amp page can instead load a cabinet impulse response of your own, which stays in your browser.
You can measure one with the page made for that.

The pages are modelled on the instruments they name. The synthesizers, pedals and amps have not
been measured against the hardware, and use none of its factory sounds. The orchestra's
instruments are built from measurements of the
[University of Iowa's Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html); no
recording is included. Product names belong to their owners.

## Layout

- `doc/`: the book (mdBook source); `doc/demo/` holds the player, the worklet and the styles
- `crates/dsp/`: the sound, in plain Rust with no dependencies
- `crates/web/`: the functions the browser calls
- `scripts/`: the build and the checks, and `measure_orchestra.py`, which made the orchestra's tables

## Build

Needs Rust (the toolchain file picks the version), mdBook, mdbook-katex, Node 22 or later,
Google Chrome for the browser check, and ngspice for the circuit comparison.

```sh
cargo test                        # the sound, against closed forms
cargo test --release -p dsp --test spice -- --ignored  # circuits against ngspice
scripts/build.sh                  # the book and the wasm module, into book/
node scripts/test_wasm.mjs        # wasm against native, and speed
node scripts/check_demos.mjs      # plays every page in headless Chrome
node scripts/check_readme.mjs     # the README lists every page of the book
python3 -m http.server -d book    # then open http://localhost:8000
```

## Licence

Code: [MIT](LICENSE). Book text: [CC BY 4.0](LICENSE-book).
