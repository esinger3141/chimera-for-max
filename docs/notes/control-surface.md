# CHIMERA control surface: notes for external control and a Max object

Working notes (not upstream docs), kept up to date as the work goes. Last updated 2026-12-02.

## How the engine is driven

`chimera::engine::Engine` (`crates/chimera/src/engine.rs`) is the whole instrument: one human
voice, the creatures and the beatbox sequencer. It takes commands between `render` calls and
renders mono `f32` in 128-sample sub-blocks (output does not depend on the host's block size).
It does no I/O. Nothing allocates while rendering, except a body or creature switch (that rebuilds
the airway network: do it off the audio thread with `Engine::prepare_voice` + `install_voice`).

The engine is driven at three levels:

1. **Direct, continuous control** (a performer's knobs): articulators, source, gate, bend. This is
   what an external controller wants.
2. **Gestures**: timed target trajectories (`schedule`), which is what speech, song and beats become.
3. **High-level front ends** that make gestures: text to speech (`planner`), lyrics plus notes to
   song (`sing`, `control::singer::Singer` for live MIDI), beat patterns (`BeatPlayer`).

There are already two C ABIs over it:
- `crates/chimera-wasm/src/lib.rs`: `engine_new`, `engine_render`, `engine_set_artic`,
  `engine_set_source`, `engine_set_gate`, `engine_set_body`, `engine_schedule`, `engine_release`,
  `engine_set_beat`, `engine_beat_hit`, `engine_set_creature`, `engine_creature_param`,
  `engine_play_call`, telemetry... Plain `extern "C"`, numbers and pointers only.
- `crates/chimera-wasm/src/api.rs`: `chimera_call(json)` for the non-real-time work (text to
  phonemes, planning speech/song, the catalogue of every constant).

The plugin (`crates/chimera-plugin/`, nih-plug, CLAP/VST3/AU) wraps the engine in `Core`
(`core.rs`, no nih-plug types) with MIDI, lyrics and modes.

## Parameters

### Body (rebuilds the airway, so it is not real-time)
| name | range | meaning |
|---|---|---|
| female | 0..1 | male to female |
| child | 0..1 | adult to child |

### Articulators (17, `ArticKey` order; `engine_set_artic`, NaN = unchanged)
Each follows its target as a critically damped second-order system at the given speed.
| # | key | min | max | neutral | speed Hz | meaning |
|--:|---|--:|--:|--:|--:|---|
| 0 | jaw | -0.1 | 2.6 | 0.6 | 10 | jaw opening at the incisors (cm) |
| 1 | tbX | 1.0 | 4.8 | 2.9 | 12 | tongue body centre, x (cm, forward) |
| 2 | tbY | 4.8 | 9.2 | 6.85 | 12 | tongue body centre, y (cm, up) |
| 3 | ttX | 3.5 | 8.0 | 6.45 | 13 | tongue tip x (cm) |
| 4 | ttY | 5.0 | 10.8 | 7.3 | 13 | tongue tip y (cm) |
| 5 | ttCurl | 0 | 1 | 0 | 9 | retroflex curl |
| 6 | root | -1 | 1 | 0 | 9 | tongue root advance (+) / retraction (−), cm |
| 7 | lipAp | -0.4 | 2.4 | 0.7 | 11 | lip aperture (cm; negative = compressed) |
| 8 | lipProt | -0.2 | 1.5 | 0.2 | 11 | lip protrusion (cm) |
| 9 | lipWidth | 0 | 1 | 0.5 | 11 | 0 rounded … 1 spread |
| 10 | labiodental | 0 | 1 | 0 | 10 | lower lip to upper teeth (f, v) |
| 11 | velum | -0.25 | 1.4 | -0.15 | 12 | velopharyngeal port area (cm²): nasality |
| 12 | larynx | -1.6 | 1.6 | 0 | 8 | larynx height (cm, + raised) |
| 13 | epilarynx | 0 | 1 | 0 | 6 | epilaryngeal narrowing (twang) |
| 14 | ventricular | 0 | 1 | 0 | 6 | ventricular-fold narrowing (growl) |
| 15 | lateral | 0 | 1 | 0 | 10 | lateral channel (/l/) |
| 16 | dorsum | 0 | 1 | 0 | 9 | dorsum depression (clicks) |

Plus `tipFree` (bool): the tongue tip rests behind the lower teeth and follows jaw and tongue body
(ttX/ttY are then ignored). Vowel targets per body are in `catalog().vowelTargets`.

### Voice source (`engine_set_source`, this order, NaN = unchanged)
| # | key | default | meaning |
|--:|---|--:|---|
| 0 | f0 | 110 (body default) | pitch, Hz |
| 1 | glide | 0.06 | pitch glide time constant, s |
| 2 | pressure | 7.2 | lung pressure, cmH₂O (negative = ingressive) |
| 3 | breathiness | 0.15 | 0..1 |
| 4 | tension | 0.5 | 0 lax … 1 pressed |
| 5 | fry | 0 | vocal fry 0..1 |
| 6 | roughness | 0.1 | jitter/shimmer/period doubling 0..1 |
| 7 | vibratoDepth | 0 | cents |
| 8 | vibratoRate | 6 | Hz |
| 9 | drift | 5 | random pitch drift, cents |
| 10 | voiced | 1 | 0 = whisper |
| 11 | brightness | 0.25 | 0 dark … 1 bright |

### Performance
| call | meaning |
|---|---|
| gate(level) | the performer's breath, 0..1 (silence at 0) |
| bend(ratio) | pitch-bend multiplier on f0 |
| stopSpeech / release(tag) | end scheduled gestures (all, or a held note's) |

### Gesture channels (only inside scheduled gestures)
The 17 articulators, then abduction (cm²), closure 0..1, breath (pressure multiplier), f0 (Hz),
vibrato (cents).

### Beatbox
Sounds: `B` kick, `t` hi-hat, `tss` open hat, `Pf` snare, `K` rimshot, `^K` inward snare,
`!` tongue click, `P!` lip pop, `kch` crash, `m` hum. Pattern of steps (sound, MIDI note, accent),
bpm, swing, play/stop, one-shot hit.

### Creatures (replace the human voice while active)
Each has named params (index order as listed) and calls; the full set is in `catalog().creatures`.
- songbird: pitch 400–9000 Hz, interval −12..12 st, voices, drive, tension, pressure 0.1–2 kPa,
  purity, oec 0.05–2 cm³, gape. Calls: trill, chirps, buzz…
- seal: pitch 40–6000 Hz, pulseRate 2–60 Hz, pulse, duty, bright, rough, pressure 2–25, mouth.
  Call: zap…
- alligator: pitch 12–120 Hz, chaos, pressure 3–40, mouth, nostrils, hiss. Calls: growl, dance…
- elephant: mode (rumble ↔ trumpet), pitch 8–45 Hz, lipPitch 150–900 Hz, pressure 3–45, trunk, chaos.

### High level (not real-time; they make gestures)
Speak text (English, Turkish, Finnish, IPA, …), sing lyrics on MIDI notes (`Singer::note_on/off`),
whole songs (`planSong`).

### The plugin's 13 host parameters (a subset)
output gain, vibrato depth, vibrato rate, breath, pressed, bright, breathy, rough, fry, glide,
ring, restart lyrics, MPE. Plus MIDI: notes, velocity (breath), bend, pressure, CC 74.
No articulators, so it can't drive the mouth directly.

## Getting this into Max: options

No C++ translation is needed. Rust compiles to a static library with a C ABI (this repo already
does exactly that for the browser), and a Max external is C, so the external links the Rust
library and calls `engine_*` from its perform routine.

1. **Now, no code**: load the built plugin in Max with `[vst~]` (VST3 or AU) and drive it with
   MIDI and its 13 parameters. Can't reach the articulators.
2. **Socket server** (`chimera serve`, proposed): a native process that runs the engine with an
   audio output and listens for OSC over UDP on localhost (Max talks to it with
   `[udpsend 127.0.0.1 <port>]`). Every parameter above gets an address (`/artic/jaw 1.2`,
   `/source/f0 220`, `/gate 1`, `/body 1 0`, `/speak "hello"`, `/note 60 100`…). Separate
   process, its own audio device.
3. **A native Max external `chimera~`**: a new crate built as a `staticlib` with the C ABI above,
   plus a small C file against the Max SDK (or Rust directly, through the `max-sys`/`median`
   crates). Max messages map one-to-one onto the same addresses as option 2, and the audio goes
   into Max's signal chain. This is the real target. Option 2's command table carries over as is.

## Status (2026-12-02): `chimera~` v1, audio only

- Max SDK: `~/Documents/max-sdk` (examples) and `~/Documents/max-sdk/max-sdk-base` (headers,
  frameworks). No Xcode here, only the command line tools, so `max/build.sh` calls clang directly
  (links with `-undefined dynamic_lookup`, exports only `_ext_main`, ad hoc signature). arm64 only:
  a universal build needs `rustup target add x86_64-apple-darwin` and a `lipo` step.
- `crates/chimera-max`: staticlib, `Chimera` = `Mutex<Engine>` + the performer's settings (so a
  sample-rate change rebuilds the engine and re-applies them). Every message name lives in
  `Chimera::message`; the C file `max/chimera~.c` only converts atoms. Built with
  `--profile plugin` (panic = unwind) and every entry point catches panics.
- Messages: the 17 articulators, `tipFree`, `neutral`, `vowel <ipa>`, `vowels`, the 12 source
  params, `gate`, `bend <semitones>`, `note <midi> <vel>` (mono, also a bare list), `beat <id>
  [accent]`, `stop`, `body`, `help`. OSC addresses are matched by their last part, so
  `[udpreceive 7400] → [chimera~]` works with `/chimera/jaw 1.2`.
- `max/build.sh --install` puts it in `~/Documents/Max 9/Packages/chimera/` with
  `max/chimera~.maxhelp` (generated by a script; untested in Max at time of writing).
- Not yet: speech and lyrics (they need the G2P dictionary loaded), creatures, the beat
  sequencer, video. Tested: `cargo test -p chimera-max` (note on/off level, every name accepted,
  body and sample-rate switches). Not tested: loading in Max itself.

## Status (2026-12-04): video outlet

- The right outlet of `chimera~` sends a 4-plane char `jit_matrix` (ARGB) of the 2D head on each
  `bang`; `dim w h` sets its size (default 640×480). Help patch: toggle → `[qmetro 33]` →
  `chimera~` → `[jit.window]`.
- `crates/chimera-max/src/head2d.rs` is a Rust port of the web view's `profile.ts` and
  `anatomy.ts` draw: head, airway walls, tongue (with fibres), jaw, lips, velum, cross-sections lit
  by pressure (amber), glow pass. Left out: handles, readouts, airflow particles, turbulence
  sparks, afterglow, the eye's gaze and the face's expression (brow, lids, puffed cheeks).
- It has its own tract model; per frame it takes the voice's telemetry under the engine lock
  (a copy), then draws on Max's main thread: 4.6 ms for 640×480 (release build, M-series).
- Look at it without Max: `cargo run --release -p chimera-max --example head_png -- out.ppm a`,
  then `sips -s format png out.ppm --out out.png`.
- The C side uses gensym() for Jitter symbols rather than `_jit_sym_*`, and links the SDK's
  JitterAPI framework (Max ships it in Max.app/Contents/Frameworks).
- Not tested in Max itself.

## Status (2026-12-04): video extras

- Seven attributes on `chimera~`, each 1 (default) or 0: `handles`, `readouts`, `particles`,
  `turbulence`, `trails`, `gaze`, `expression` (bits 1..64 of `head2d::Flags`).
- Text: Hershey Simplex strokes (`src/hershey_data.rs`, public domain, transcribed from Paul
  Bourke's table; `src/hershey.rs` draws labels and the IPA vowels as `ipaGlyph` does, æ and œ as
  overlapped letters). Labels get the web's black halo.
- Readouts need formants: the renderer keeps its own `HumanAirway` (body × sample rate) and runs
  the transfer function every 4th frame, as AnatomyView does. Tongue slot = nearest calibrated
  vowel of the nearest preset body (the web blends bodies).
- Cost, 640×480 release: 3.9 ms bare, 4.6 ms with everything (readouts +0.4, the rest ≤ 0.1 each).
- Not ported: calipers, petting, the 3D head's nod/tilt, double-click on the tip (use `tipFree 1`).

## Status (2026-12-04): dragging the handles

- `jit.window`'s right outlet into `chimera~`: `mouse x y button cmd shift …` drags, `mouseidle`
  (with `@idlemouse 1`) highlights the handle under the pointer, `mouseidleout` clears it.
  `size w h` (the reply to `getsize`) maps window coordinates onto the matrix when they differ.
- `Video::mouse` (lib.rs) ports AnatomyView.tsx: 22 CSS px hit radius; tongue → tbX/tbY via
  `un_p`; tip → ttX/ttY and tipFree 0; jaw, lips (shift: width), velum, larynx relative to the
  targets at the press. Handles can be grabbed only while `handles` is 1.
- The layout and handle positions come from the last drawn frame (`Head2d::view`), so dragging
  needs the video running (bangs).
- Test: `dragging_handles_moves_the_articulators` (jaw opens on a downward drag, a 2× window
  maps, hidden handles can't be grabbed). Not tested in Max.

## Fixed (2026-12-04): `vowel` left the soft palate open

A vowel target sets 11 of the 17 articulators (no velum, labiodental, epilarynx, ventricular,
lateral, dorsum). `vowel` now fills those with NEUTRAL, as the web's vowel pad does
(analysis.ts `?? NEUTRAL[k]`); before, a velum opened by a drag stayed open and "u" (lips nearly
shut) came out as a nasal hum. Test: `a_vowel_resets_what_it_does_not_set`.

## Status (2026-12-04): reset, autoreset, render attributes, change outlet

- `reset` (alias `neutral`): all 17 articulators to NEUTRAL, tipFree 1. `@autoreset` (default 1,
  category Voice): `vowel` does that first, then sets its 11 keys; 0: `vowel` sets only its keys.
  Decided with the user: only `vowel` triggers it (not notes, so a dragged shape survives playing),
  and it resets the mouth only. Voice settings that also persist and can spoil a vowel, not reset:
  voiced 0 (whisper), pressure (negative = ingressive), fry, roughness, breathiness, tension,
  brightness, glide, vibrato, drift, bend.
- `@renderparams` (default 0) replaces `@readouts`: the formants column, the tract numbers and the
  four slots. `@rendertext` (default 1, Flags::TEXT = 128): the words at the lips. Drawn
  since speech (below).
- Third outlet: every parameter change as `name value` (`body f c`), from messages, vowels, reset,
  notes (f0, gate), body switches (body, f0) and drags; only real changes; `dump` sends all 33.
  Not reported: articulators moving towards their targets, beat gestures (they don't change
  parameters), attributes.
- Test: `changes_are_reported_once_from_messages_vowels_and_bodies`, and the drag test checks the
  drag's report.

## Status (2026-12-04): speech

- `speak <text>` (English via the embedded CMUdict, 1 MB, loaded once when the first chimera~ is
  made: 51 ms), `speakipa <ipa>`, `rate <0.25–4>`, `lang en|tr|fi`, `stop` cuts it. The text is
  every argument as written (the C side builds `full`, so `3` stays a number word); commas must be
  quoted (`speak "Hello, can you hear me?"`), since a bare comma splits a Max message. No gate
  needed: the plan breathes for itself. Plans at the current f0 and body; scheduled with lead
  0.03 s, replacing whatever was playing.
- Third outlet: `speaking 1`, `word <text>` per word, `speaking 0` at the end (or on `stop`).
  A Max clock polls every 10 ms while speaking (`chimera_max_poll`); `dump` also gives rate, lang.
- `@rendertext`: mouthWords.ts ported (the word at the lips, white Hershey capitals; it shrinks
  and flies up and away over 0.45 s when the next starts; under the chin when there's no room;
  dotted line from the lips). Accented Latin letters fold to their base letter; IPA (speakipa) shows as
  far as Simplex has glyphs. 4.8 ms a 640×480 frame with everything on.
- Tests: `speaking_reports_its_words_and_its_end`, `english_words_are_planned_in_order`,
  `ipa_and_other_languages_plan_too`, `spoken_words_are_written_at_the_lips_only_with_rendertext`.
  Not tested in Max.
