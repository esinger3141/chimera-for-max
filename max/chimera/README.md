# chimera~ for Max (v0.1 beta)

chimera~ v0.1 beta [https://github.com/esinger3141/chimera-for-max](https://github.com/esinger3141/chimera-for-max)
Ported by Eric Singer from CHIMERA by Jameson Hodge [https://github.com/jamesondh/chimera-vocal-synth](https://github.com/jamesondh/chimera-vocal-synth)

`chimera~` is a physical-modeling voice for Max. It simulates an airway (lungs, vocal folds,
tongue, lips and nose) that speaks, sings and holds vowels in real time.

- **Left outlet:** the voice (audio).
- **Second outlet:** a 2D head as a Jitter matrix, for `jit.window`. You can drag the tongue, jaw,
  lips, soft palate and larynx in the window, and spoken words appear at the lips.
- **Third outlet:** every parameter that changes, as `<name> <value>`.
- **Fourth outlet:** the head's lines as vector strokes for a laser projector (see
  [Laser output](#laser-output)); they can also go straight to a host and port as JSON.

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
| laser | vector strokes for a laser projector: the outlet, the socket, the layers |
| beats | beatbox sounds |
| outlet | the parameter outlet, `dump`, and control over OSC (`udpreceive`) |

Send `help` to `chimera~` to print every message in the Max window, and `version` to print its
release. To change the release, edit `max/VERSION` and rebuild.

## Singing a score

`chimera~` sings note by note from three messages, so anything can give it lyrics and notes:

| Message | |
|---|---|
| `lyric <text> [single\|begin\|middle\|end] [ms]` | the next note's syllable; a word of several syllables ("beautiful", "good-night") is all sung within that note (`ms`: the note's length) |
| `word <whole word>` | `hel-lo`: read whole, so it sounds as the dictionary says it, then given out one syllable per begin/middle/end lyric |
| `sing <midi> <velocity>` | a note; velocity 0 ends it. A note with no lyric carries the previous vowel on to its pitch; a note while another is held is sung legato |

While it sings, the third outlet sends `word <syllable>`, which also shows at the lips.

To sing a MusicXML score, use `xmlplayer` (its own package: [xmlplayer-for-max](https://github.com/esinger3141/xmlplayer-for-max), also in `xmlplayer-for-max/` here)
with the abstraction `chimera.xmlsing` (in this package's `patchers`):

```
[xmlplayer @part 1 @mono 1]
 |  (notes)    (text)   (channel)
[chimera.xmlsing]
 |
[chimera~]
```

`xmlplayer` reads `.musicxml`, `.xml` or `.mxl` (MuseScore: File > Export > MusicXML) and plays it
on Max's clock; `chimera.xmlsing` turns its notes into `sing`, its `lyric` and `word` into the
same, and its `param jaw 1.2` (from staff text) into `jaw 1.2`. `chimera.xmlsing 2` sings only
MIDI channel 2. The help's score tab and `max/test/` show it with a sample song.

Staff text that names parameters sets them at that point in the score: `jaw 1.2 breathiness 0.4`
(also `jaw=1.2, breathiness: 0.4`). Any message name with a number works. In the file, staff text
is a `<direction>` before the note:

```xml
<direction placement="above">
  <direction-type><words>jaw 1.2 breathiness 0.4</words></direction-type>
</direction>
```

While a vowel is sung, the lyric shapes the mouth, so staff text moves the jaw, tongue and lips
only a little. The source settings (breathiness, tension, fry, roughness, brightness, drift)
apply in full, as do `vibratoDepth` and the parts of the mouth vowels leave alone (velum, larynx).

## Laser output

Each `bang` that draws the head can also give its lines as vector strokes, for laser software
that optimises and draws them. Nothing is recorded unless one of these is on:

- `@laserout 1`: each frame comes out of the fourth outlet as a Max dictionary (`dict.view`
  shows it; `dict.serialize` turns it into JSON text).
- `@lasersend 1`: each frame goes as JSON to `@laserhost` (default `127.0.0.1`) and `@laserport`
  (default `9000`), over `@laserproto udp` (one datagram a frame, 65,507 bytes at most) or
  `tcp` (each frame followed by a newline; it reconnects once a second while the receiver is
  away). Sending runs on its own thread, and a frame the network can't take yet is dropped, so
  Max never waits.

Which lines are recorded is set by layer, each `1` or `0`, independently of what the screen shows:

| Attribute | Default | Lines | Size with "ah" |
|---|---|---|---|
| `@laserhead` | 1 | skull, face, neck, nose, palate, larynx, skin, airway walls, teeth, vocal folds | 44 strokes, ~22 KB |
| `@lasermouth` | 1 | tongue, jaw, both lips, soft palate | 6 strokes, ~6 KB |
| `@lasertext` | 1 | the words at the lips, as Hershey strokes | ~12 strokes a word |
| `@laserairway` | 0 | the airway's cross-sections | 49 strokes, ~6 KB |
| `@laserfibres` | 0 | the tongue's fibres, clipped to the tongue | 17 strokes, ~6 KB |
| `@laserhandles` | 0 | the drag handles | 30 strokes, ~8 KB |
| `@laserreadouts` | 0 | formants, numbers and slots (text) | 187 strokes, ~36 KB |
| `@lasertrails` | 0 | the afterglow of the tongue, jaw and lips | 12 strokes, ~9 KB |
| `@laserparticles` | 0 | airflow streaks (two-point lines) | ~170 strokes, ~21 KB |
| `@laserturbulence` | 0 | sparks at the noise source (one-point strokes) | 30 strokes, ~3 KB |

All layers together make about 120 KB a frame, too big for UDP: use TCP for that.

Each frame is one JSON object:

```json
{"format":"chimera-laser","version":1,"frame":812,"time":27.0667,"aspect":1.3333,
 "strokes":[
  {"layer":"mouth","color":[0.357,0.890,0.506],"alpha":1.000,"width":0.0050,
   "points":[[0.0710,-0.1023],[0.0806,-0.0961], ...]},
  ...]}
```

- `points` are `[x, y]` in -1..1 with y up; the matrix's longer side spans -1..1, so at 640 × 480
  x runs -1..1 and y -0.75..0.75 (`aspect` is width / height). A closed outline ends on its first
  point. A stroke with one point is a dot.
- `color` is red, green, blue in 0..1; `alpha` (0..1) is the line's brightness on screen: fading
  words and trails are dimmer. `width` is the screen line's width, in the same units as the points.
- `frame` counts frames drawn, and `time` is the head's clock in seconds.
- Strokes come in drawing order and aren't joined or reordered: the laser software does that.
- Left out: the glow, the black outline behind text, and the white core of the brightest lines.
  They're screen effects only.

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
