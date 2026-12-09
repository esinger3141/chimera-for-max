# chimera~ for Max (v0.1 beta)

chimera~ v0.1 beta [https://github.com/esinger3141/chimera-for-max](https://github.com/esinger3141/chimera-for-max)
Ported by Eric Singer from CHIMERA by Jameson Hodge [https://github.com/jamesondh/chimera-vocal-synth](https://github.com/jamesondh/chimera-vocal-synth)

`chimera~` is a physical-modeling voice for Max. It simulates an airway (lungs, vocal folds,
tongue, lips and nose) that speaks, sings and holds vowels in real time.

- **Left outlet:** the voice (audio).
- **Second outlet:** a 2D head as a Jitter matrix, for `jit.window`. You can drag the tongue, jaw,
  lips, soft palate and larynx in the window, and spoken words appear at the lips.
- **Third outlet:** every parameter that changes, as `<name> <value>`.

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
| voice | the source: pitch, pressure, breathiness, vibrato and more |
| mouth | all 17 articulators, the vowels, `reset`, `@autoreset` |
| video | drawing the head, dragging handles, what it draws |
| laser | the head's lines out of the fourth outlet, for laser projectors (with chimera2laser~) |
| beats | beatbox sounds |
| outlet | the parameter outlet, `dump`, and control over OSC (`udpreceive`) |

Send `help` to `chimera~` to print every message in the Max window, and `version` to print its
release. To change the release, edit `max/VERSION` and rebuild.

## Laser output

With `@laser 1`, each `bang` that draws the head also sends its lines out of the fourth outlet,
for **chimera2laser~** (a separate package, chimera2laser-for-max), which sends them to the
bridge of the laser-chimera project (`chimera-laser`) for laser projectors:

```
[chimera~ @laser 1]
 |   |   |   |
 ~   matrix  changes   [chimera2laser~ @host 127.0.0.1]
```

Each frame is a `stroke` message per line, then `frame`:

- `stroke <name> <r> <g> <b> <alpha> <x> <y> <x> <y> ...`: one line, named as the browser names
  it (`tongue`, `upperLip`, `skull`, …, laserStrokes.ts → FLAT_STROKES), its colour (0 to 1) and
  brightness, and its points in body cm, y up (the head's own space, so the jit.matrix's size
  doesn't change it)
- `frame`: the frame is complete

Only drawing data goes out: the head's lines (skin, skull, eye, brain, spine, airway, teeth, vocal
folds, and the tongue, jaw, lips and velum with the tongue's fibres). Words, readouts, handles,
airflow, turbulence and afterglow are not sent. chimera2laser~ does the rest: what the lasers draw
of it, fitting it to the bridge's head, and the network. Keep the video running: the bridge
blanks the lasers after a second with no frame.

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
