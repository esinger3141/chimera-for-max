# xmlplayer

A Max object that plays MusicXML scores as notes, controllers, raw MIDI and text. It stands
alone: nothing here depends on CHIMERA. How to use it: [package/README.md](package/README.md).

- `src/score.rs`: MusicXML → a timeline of events (in seconds at the written tempo)
- `src/lib.rs`: the player (play, stop, speed, loop, chasing settings) and its C ABI
- `xmlplayer.c`: the Max object: a clock on Max's scheduler, and the five outlets
- `build.sh`: builds `xmlplayer.mxo` (macOS universal) and `xmlplayer.mxe64` (Windows, with
  mingw-w64); `--package` copies them into `package/externals`, `--install` into Max's Packages
- `make_help.py`: writes `package/help/xmlplayer.maxhelp` (edit it, not the patch)

Test: `cargo test -p xmlplayer`. Version: `VERSION`.
