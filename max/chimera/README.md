# chimera~ for Max (v0.1 beta)

chimera~ v0.1 beta [https://github.com/esinger3141/chimera-for-max](https://github.com/esinger3141/chimera-for-max)
Ported by Eric Singer from CHIMERA by Jameson Hodge [https://github.com/jamesondh/chimera-vocal-synth](https://github.com/jamesondh/chimera-vocal-synth)

`chimera~` is a physical-modeling voice for Max. It simulates an airway (lungs, vocal folds,
tongue, lips and nose) that speaks, sings and holds vowels in real time.

- **Left outlet:** the voice (audio).
- **Middle outlet:** a 2D head as a Jitter matrix, for `jit.window`. You can drag the tongue, jaw,
  lips, soft palate and larynx in the window, and spoken words appear at the lips.
- **Right outlet:** every parameter that changes, as `<name> <value>`.

This folder is a Max package: the object, its help patch, and this README.

## Requirements

- Max 9 (Max 8 may work, but it hasn't been tried).
- macOS 11 or later, on Apple silicon or Intel (`chimera~.mxo` is universal), or
- 64-bit Windows 10 or 11 (`chimera~.mxe64`). The Windows build is cross-compiled on a Mac and
  hasn't been tried on Windows yet: please open an issue if it doesn't load.

## Install

1. Get this folder (`max/chimera` in the repository). Either:
   - download the repository: **Code → Download ZIP** on GitHub, unzip it, and find
     `max/chimera`; or
   - clone it: `git clone https://github.com/esinger3141/chimera-for-max.git`.
2. Quit Max.
3. Copy the `chimera` folder into Max's Packages folder:
   - Mac: `~/Documents/Max 9/Packages/`, so that you have
     `~/Documents/Max 9/Packages/chimera/externals/chimera~.mxo`;
   - Windows: `Documents\Max 9\Packages\`, so that you have
     `Documents\Max 9\Packages\chimera\externals\chimera~.mxe64`.
4. Mac only: if you downloaded a ZIP, macOS has marked the object as downloaded from the internet and may
   refuse to load it ("chimera~.mxo can't be opened" or "bad object"). The object isn't signed by
   an identified developer, so clear the mark once in Terminal:

   ```sh
   xattr -dr com.apple.quarantine ~/Documents/Max\ 9/Packages/chimera
   ```

   A `git clone` doesn't need this. On Windows, if Max reports the object can't be loaded,
   right-click `chimera~.mxe64` → Properties, tick **Unblock**, and restart Max.
5. Start Max, make a new object box, and type `chimera~`. The Max window shows the credit line.
   Option-click (or right-click → Open chimera~ Help) to open the help patch.

## Quick start

```
[vowel a(   [gate 1(   [speak "Hello, can you hear me?"(
      \        |        /
       [chimera~]
       |   |    \
   [*~ 0.5] |    [print]
       |   [jit.window]  <- bang chimera~ with [qmetro 33] to draw
   [ezdac~]
```

The help patch has a tab for each topic:

| Tab | What it covers |
|---|---|
| basic | vowels, the breath (`gate`), notes from a keyboard, bodies |
| speech | `speak`, `speakipa`, `rate`, `lang`, the words at the lips |
| sing | lyrics note by note: `lyric`, `word`, `sing`, from message boxes or a keyboard |
| voice | the source: pitch, pressure, breathiness, vibrato and more |
| mouth | all 17 articulators, the vowels, `reset`, `@autoreset` |
| video | drawing the head, dragging handles, what it draws |
| beats | beatbox sounds |
| outlet | the parameter outlet, `dump`, and control over OSC (`udpreceive`) |

Send `help` to `chimera~` to print every message in the Max window, and `version` to print its
release. To change the release, edit `max/VERSION` and rebuild.

## Singing lyrics

`chimera~` sings note by note from three messages, so anything can give it lyrics and notes (a
keyboard, a sequencer, a score player):

| Message | |
|---|---|
| `lyric <text> [single\|begin\|middle\|end] [ms]` | the next note's syllable; a word of several syllables ("beautiful", "good-night") is all sung within that note (`ms`: the note's length) |
| `word <whole word>` | `hel-lo`: read whole, so it sounds as the dictionary says it, then given out one syllable per begin/middle/end lyric |
| `sing <midi> <velocity>` | a note; velocity 0 ends it. A note with no lyric carries the previous vowel on to its pitch; a note while another is held is sung legato |

While it sings, the right outlet sends `word <syllable>`, which also shows at the lips. While a
vowel is sung, the lyric shapes the mouth, so the mouth messages move the jaw, tongue and lips only
a little; the source settings (breathiness, tension, fry, roughness, brightness, drift) apply in
full, as do `vibratoDepth` and the parts of the mouth vowels leave alone (velum, larynx).

## Build it yourself

On a Mac you need Rust (`rustup`, with the targets `aarch64-apple-darwin x86_64-apple-darwin
x86_64-pc-windows-gnu`), Xcode's command-line tools, `mingw-w64` for the Windows build
(`brew install mingw-w64`), and the Max SDK
([max-sdk-base](https://github.com/Cycling74/max-sdk-base)). One run builds both the Mac and the
Windows object. From the repository's root:

```sh
MAX_SDK=/path/to/max-sdk-base max/build.sh --install   # build and install into Max 9's Packages
max/build.sh --package                                 # update this folder's chimera~.mxo and .mxe64
python3 max/make_help.py                               # regenerate the help patch
```

## License

MIT; see [LICENSE](LICENSE). CHIMERA is © 2026 Jameson Hodge; chimera~ is © 2026 Eric Singer.
