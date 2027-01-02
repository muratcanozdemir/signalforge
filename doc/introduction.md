# Signalforge

Well-known synthesizer sounds, instruments, pedals and famous amps, built from scratch in Rust
and played in your browser. Each page plays first, then takes the sound apart, down to the maths.

The pages are **modelled on** the instruments they name. They have not been measured against the
hardware, and they use none of its factory sounds.

This is the music branch of [Waveguide](https://muratcanozdemir.github.io/waveguide/), which
builds the telecommunications stack from the same signals. When a page needs Fourier series,
filters or sampling in more depth, it links there.

The part called [Put them together](13-signal-chain.md) chains them: that is how a sound of your
own gets made. [Match the sound](14-match-the-sound.md) turns that into a game.

On the pages with a guitar or bass guitar, **Plays** lets it play by itself, which sounds far more
like a player than computer keys do. **Stop playing** ends it.

Sound starts only when you press a button. Begin with the volume low.
