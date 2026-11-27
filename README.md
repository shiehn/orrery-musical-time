![Orrery](docs/images/musical-time.png)

# Orrery

**Musical time: tempo and meter, transports, bar, beat and sample maths, timed MIDI.**

Orrery is the component that turns sample frames into musical time and back, and is part of **Signals & Sorcery**,
an ecosystem of Rust audio components for building high-performance audio applications and DAWs.

**Status: In preparation: the code is being made ready for its first public release.** The core arithmetic
described under "What exists today" is written and tested in another repository, under a working crate name. The
parts under "What is planned" are not written yet. Names and signatures may change before the first release.

**Documentation:** [signalsandsorcery.com/components/orrery-musical-time](https://signalsandsorcery.com/components/orrery-musical-time/) · [all twelve components](https://signalsandsorcery.com/components/) · [for agents](https://signalsandsorcery.com/#for-agents) · [llms.txt](https://signalsandsorcery.com/llms.txt)

## What it does

An audio callback counts samples. Musicians count bars and beats. Almost every audio application has to translate
between the two, and almost every one writes its own version of it: what quarter note is this frame, where did the
current bar start, what should a plugin be told about the loop, when does this MIDI event land inside this block.
Orrery is that arithmetic as a small, dependency-free crate that a sequencer, a plugin host, a game's music system
and a full DAW engine can all share.

### What exists today

- **`Tempo`**: the tempo and meter a clock runs at (beats per minute, time signature), plus the musical position
  where the current meter's bar grid starts. That origin lets a clock with a meter change count bars from where the
  new meter began, not from zero.
- **`Transport`**: everything a block needs to know about musical time. That is: whether the clock is playing or
  looping, the position in quarter notes, seconds and samples, the tempo and time signature, the loop points, and the
  start of the current bar. It is built for a block from the clock's frame position, the loop range, the sample rate
  and the tempo. A looping clock wraps the position the way a DAW's play head jumps back at the loop end. Its flag
  bits say whether it is playing, looping or recording and which fields are valid, so a plugin host can fill a
  plugin's transport information from it.
- **`bar_start`**: the last whole bar at or before a position, counted from a meter's origin.
- **Note chasing offsets**: when playback starts (or loops) in the middle of a note, an instrument has to be sent
  that note again so it sounds. Orrery gives the small offset and end margin at a sample rate that make the chased
  note start cleanly and skip notes about to end.
- **`TimedMidi`**: a short MIDI message at a frame relative to the loop start.

Every function is pure and safe to call from the audio callback: no allocation, no lock, no system call. The hot
functions are `#[inline]` so callers in other crates pay nothing for the crate boundary. The crate has no
dependencies and no unsafe code. Inputs are defended: a non-finite or zero sample rate or tempo falls back to a sane
default instead of producing NaN.

### What is planned

- **A tempo map**: a sorted list of tempo points (steps first, then ramps), with frame to quarter-note conversion in
  both directions.
- **A meter map**: time signature changes at bar positions, and bar, beat and tick positions for display.
- **Many named transports** on one timeline, each with its own play state, position and loop range, for apps that run
  several clocks at once (two decks, a clip launcher beside an arrangement, a looper).
- **A `Clock` trait** with a real host clock and a fake clock for tests.
- **Quantisation helpers**: the next bar, beat or grid line after a position, for launching clips and scenes in time.
- **Richer events**: longer MIDI messages and MIDI 2.0 style per-note data, without forcing every user to pay for them.

## How it is used

```rust
// Illustrative sketch: the shape of today's types under their planned public names, not final.
use orrery::{Tempo, Transport};

let tempo = Tempo { bpm: 128.0, numerator: 4, denominator: 4, bar_origin_ppq: 0.0 };
let sample_rate = 48_000.0;

// The transport for a block starting at frame 96_000, looping over the first 8 bars, while playing.
let loop_frames = (8.0 * 4.0 * 60.0 / 128.0 * sample_rate) as u64;
let t = Transport::at(96_000, loop_frames, sample_rate, tempo, true);

assert!(t.is_playing());
println!("quarter note {:.3}, bar starts at {:.3}", t.ppq, t.bar_start_ppq);
```

A plugin host passes the same `Transport` to a plugin. A sequencer uses it to decide which events fall in the block.
A metronome uses `bar_start` to find the downbeat.

The planned tempo map will look like this:

```rust
// Illustrative sketch: planned, not written yet.
use orrery::{TempoMap, MeterMap};

let mut tempo = TempoMap::constant(120.0);
tempo.insert_step(Bars(17), 140.0);
tempo.insert_ramp(Bars(33)..Bars(41), 140.0, 90.0);

let ppq = tempo.frame_to_ppq(frame, sample_rate);
let back = tempo.ppq_to_frame(ppq, sample_rate);

let meter = MeterMap::new(4, 4).with_change(Bars(25), 7, 8);
let pos = meter.bar_beat_tick(ppq, 960);   // for a display: 25.3.480
```

## Design principles

- **Pure and callback-safe.** Plain data and pure functions. No threads, no I/O, no allocation on any path the audio
  thread reaches. The planned maps will be built on a control thread and read without allocating.
- **Exact and predictable.** A constant meter gives the plain `floor(ppq / bar) * bar` bit for bit, and the planned
  maps will be tested to round trip from frame to quarter note and back. Edge cases (positions before an origin, loop wraps,
  invalid inputs) are defined and tested, not left to chance.
- **No global state.** Every clock is a value you own.
- **No dependencies.** It should be cheap to add to anything, including a plugin or a game.
- **Headless.** It knows nothing about displays; the bar, beat and tick output is data for one.
- **Portable.** Pure Rust, so it builds anywhere Rust does: macOS, Windows and Linux. It's a natural fit for
  WebAssembly and Web Audio players, and a `no_std` build is a later exploration.

## How it fits

Orrery is in the bottom row of Signals & Sorcery, beside [Runecraft](https://github.com/shiehn/runecraft-audio-core).
It depends on nothing.

- [Summoner](https://github.com/shiehn/summoner-plugin-host) uses `Tempo`, `Transport` and the chase offsets to give
  hosted plugins the transport and to chase notes. It uses them today.
- [Procession](https://github.com/shiehn/procession-timeline-engine) will use the tempo and meter maps to decide what
  falls in each block.
- [Tapestry](https://github.com/shiehn/tapestry-session-model) will store a project's tempo and meter maps in Orrery's
  types.
- [Leyline](https://github.com/shiehn/leyline-audio-graph) and [Grimoire](https://github.com/shiehn/grimoire-daw-engine)
  will run one or more transports through it.

What Orrery deliberately doesn't do:

- **No scheduling.** Deciding which clip or note plays in a block is Procession's job. Orrery answers "what time is
  it", not "what happens now".
- **No clocks of its own.** It doesn't read the system clock or own a thread. A host clock will come in through a
  trait.
- **No MIDI I/O.** Talking to MIDI hardware is for crates such as midir.
- **No project data.** It doesn't know about tracks, clips or songs.

## The Signals & Sorcery components

Signals & Sorcery is an ecosystem of twelve Rust audio components ([signalsandsorcery.com](https://signalsandsorcery.com)). Each one is useful on its own, and together they
make a complete engine for audio applications and DAWs. Components meet at small published interfaces (traits, plain
data types, a wire protocol and documented file formats), never at each other's internals, so any one of them can be
replaced by another crate or by your own code.

| Component | Repository | Role | Status |
|---|---|---|---|
| [Runecraft](https://signalsandsorcery.com/components/runecraft-audio-core/) | [runecraft-audio-core](https://github.com/shiehn/runecraft-audio-core) | Shared contracts, realtime safety, process isolation and realtime-safe logging: the floor every other component stands on | In preparation |
| [Orrery](https://signalsandsorcery.com/components/orrery-musical-time/) | [orrery-musical-time](https://github.com/shiehn/orrery-musical-time) | Tempo and meter, transports, bar, beat and sample maths, timed MIDI | In preparation |
| [Summoner](https://signalsandsorcery.com/components/summoner-plugin-host/) | [summoner-plugin-host](https://github.com/shiehn/summoner-plugin-host) | Out-of-process VST3 and Audio Unit plugin hosting with crash isolation | In preparation |
| [Aethergate](https://signalsandsorcery.com/components/aethergate-audio-platform/) | [aethergate-audio-platform](https://github.com/shiehn/aethergate-audio-platform) | Audio devices (cpal, CoreAudio, a fake device for tests) and shared-memory meters | Planned |
| [Leyline](https://signalsandsorcery.com/components/leyline-audio-graph/) | [leyline-audio-graph](https://github.com/shiehn/leyline-audio-graph) | A realtime audio graph with delay compensation, and a compiler from an edit model to a graph | Planned |
| [Cantrips](https://signalsandsorcery.com/components/cantrips-audio-dsp/) | [cantrips-audio-dsp](https://github.com/shiehn/cantrips-audio-dsp) | Built-in mixer DSP: sampler, fader, pan, meters, compressor | Planned |
| [Scriptorium](https://signalsandsorcery.com/components/scriptorium-audio-media/) | [scriptorium-audio-media](https://github.com/shiehn/scriptorium-audio-media) | Decode and encode, a sample store, streaming voices, crash-safe recording | Planned |
| [Tapestry](https://signalsandsorcery.com/components/tapestry-session-model/) | [tapestry-session-model](https://github.com/shiehn/tapestry-session-model) | Tracks, clips, lanes and scenes; edits with undo; a crash-safe project store | Planned |
| [Procession](https://signalsandsorcery.com/components/procession-timeline-engine/) | [procession-timeline-engine](https://github.com/shiehn/procession-timeline-engine) | What plays in each block: regions, notes, automation, launches | Planned |
| [Grimoire](https://signalsandsorcery.com/components/grimoire-daw-engine/) | [grimoire-daw-engine](https://github.com/shiehn/grimoire-daw-engine) | The assembled engine and its headless JSON-RPC protocol | Planned |
| [Familiar](https://signalsandsorcery.com/components/familiar-plugin-sdk/) | [familiar-plugin-sdk](https://github.com/shiehn/familiar-plugin-sdk) | An SDK for plugins and panels that extend a Signals & Sorcery engine | Planned |
| [Glyphwork](https://signalsandsorcery.com/components/glyphwork-audio-ui/) | [glyphwork-audio-ui](https://github.com/shiehn/glyphwork-audio-ui) | Audio UI widgets: meters, knobs, faders, waveforms | Planned |

Dependencies point down, never up. A component may depend on components in the rows below it, never on one above
it, and most need far less than everything below them.

```text
Extend and display   Familiar, Glyphwork
The engine           Grimoire
Musical structure    Tapestry, Procession
Signal flow          Leyline
Sound and devices    Cantrips, Scriptorium, Aethergate, Summoner
The floor            Runecraft, Orrery
```

## Licence

MIT. See [LICENSE](LICENSE).
