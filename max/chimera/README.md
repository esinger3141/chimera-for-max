# chimera~ for Max

chimera~ [https://github.com/esinger3141/chimera-vocal-synth](https://github.com/esinger3141/chimera-vocal-synth)
Derived by Eric Singer from CHIMERA by Jameson Hodge [https://github.com/jamesondh/chimera-vocal-synth](https://github.com/jamesondh/chimera-vocal-synth)

`chimera~` is a physical-modeling voice for Max. It simulates an airway (lungs, vocal folds,
tongue, lips and nose) that speaks, sings and holds vowels in real time.

- **Left outlet:** the voice (audio).
- **Middle outlet:** a 2D head as a Jitter matrix, for `jit.window`. You can drag the tongue, jaw,
  lips, soft palate and larynx in the window, and spoken words appear at the lips.
- **Right outlet:** every parameter that changes, as `<name> <value>`.

This folder is a Max package: the object, its help patch, and this README.

## Requirements

- Max 9 (Max 8 may work, but it hasn't been tried).
- A Mac with Apple silicon (M1 or later), on macOS 11 or later. Intel Macs and Windows aren't
  supported yet.

## Install

1. Get this folder (`max/chimera` in the repository). Either:
   - download the repository: **Code → Download ZIP** on GitHub, unzip it, and find
     `max/chimera`; or
   - clone it: `git clone https://github.com/esinger3141/chimera-vocal-synth.git`.
2. Quit Max.
3. Copy the `chimera` folder into `~/Documents/Max 9/Packages/`, so that you have
   `~/Documents/Max 9/Packages/chimera/externals/chimera~.mxo`.
4. If you downloaded a ZIP, macOS has marked the object as downloaded from the internet and may
   refuse to load it ("chimera~.mxo can't be opened" or "bad object"). The object isn't signed by
   an identified developer, so clear the mark once in Terminal:

   ```sh
   xattr -dr com.apple.quarantine ~/Documents/Max\ 9/Packages/chimera
   ```

   A `git clone` doesn't need this.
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
| beats | beatbox sounds |
| outlet | the parameter outlet, `dump`, and control over OSC (`udpreceive`) |

Send `help` to `chimera~` to print every message in the Max window.

## Build it yourself

You need Rust (`rustup`), Xcode's command-line tools, and the Max SDK
([max-sdk-base](https://github.com/Cycling74/max-sdk-base)). From the repository's root:

```sh
MAX_SDK=/path/to/max-sdk-base max/build.sh --install   # build and install into Max 9's Packages
max/build.sh --package                                 # update this folder's chimera~.mxo
python3 max/make_help.py                               # regenerate the help patch
```

## License

MIT; see [LICENSE](LICENSE). CHIMERA is © 2026 Jameson Hodge.
