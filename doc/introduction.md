# Signalforge

Well-known synthesizer sounds, instruments, pedals and famous amps, built from scratch in Rust
and played in your browser. Each page plays first, then takes the sound apart, down to the maths.

The pages are **modelled on** the instruments they name. The synthesizers, pedals and amps have
not been measured against the hardware, and use none of its factory sounds. The instruments of
[the orchestra](27-woodwinds.md) are built from measurements of recordings.

This is the music branch of [Waveguide](https://muratcanozdemir.github.io/waveguide/), which
builds the telecommunications stack from the same signals. When a page needs Fourier series,
filters or sampling in more depth, it links there.

The part called [Put them together](13-signal-chain.md) chains them: that is how a sound of your
own gets made. [Match the sound](14-match-the-sound.md) turns that into a game.

The part called [The orchestra](27-woodwinds.md) has a page for each section:
[woodwinds](27-woodwinds.md), [brass](29-brass.md), [strings](30-strings.md) and
[percussion](31-percussion.md). It ends with
[the whole orchestra](32-full-orchestra.md) playing together.

On the pages with a guitar or bass guitar, **Plays** lets it play by itself, which sounds far more
like a player than computer keys do. **Stop playing** ends it.

Sound starts only when you press a button. Begin with the volume low.
