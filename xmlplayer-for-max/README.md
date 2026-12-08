# xmlplayer for Max

A Max object that plays MusicXML scores (from MuseScore, Finale, Sibelius, Dorico...) as notes,
controllers, raw MIDI and text: lyrics with their syllables and lengths, staff text as
`name value` parameters, measures and tempo. Every part plays on its MIDI channel, on Max's
clock. It was made to let the voice [chimera~](https://github.com/esinger3141/chimera-for-max)
sing scores, but it stands alone and can drive anything.

**Use it:** copy [`package/`](package) into `~/Documents/Max 9/Packages/` as `xmlplayer`
(prebuilt for macOS, universal, and 64-bit Windows), restart Max, and open the help. Messages,
attributes and outlets: [package/README.md](package/README.md).

## Build

Needs Rust (with `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, and
`x86_64-pc-windows-gnu` with `brew install mingw-w64` for Windows) and the
[Max SDK](https://github.com/Cycling74/max-sdk-base) (`MAX_SDK`, default
`~/Documents/max-sdk/max-sdk-base`).

```sh
./build.sh --package   # build, and copy into package/externals
./build.sh --install   # build, and install into ~/Documents/Max 9/Packages/xmlplayer
cargo test             # the score reader and the player
python3 make_help.py   # write package/help/xmlplayer.maxhelp (edit the script, not the patch)
```

- `src/score.rs`: MusicXML to a timeline of events (in seconds at the written tempo)
- `src/lib.rs`: the player (play, stop, speed, loop, chasing settings) and its C ABI
- `xmlplayer.c`: the Max object: a clock on Max's scheduler, and the five outlets

(c) 2026 Eric Singer. MIT License.
