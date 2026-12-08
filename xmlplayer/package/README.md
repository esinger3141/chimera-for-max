# xmlplayer for Max (v0.1 beta)

`xmlplayer` plays a MusicXML score in Max: every part's notes on its MIDI channel, with the
score's tempo, dynamics, MIDI setup, lyrics and staff text, timed on Max's scheduler. Its output
is plain Max data, so it can drive anything: `noteout`, a synth, a sampler, Jitter, or the voice
`chimera~` (through `chimera.xmlsing`, in the chimera package).

(c) 2026 Eric Singer. MIT License. Source: https://github.com/esinger3141/chimera-for-max/tree/main/xmlplayer

## Install

Copy this folder (`xmlplayer`) into `~/Documents/Max 9/Packages/` and restart Max. On macOS the
first time, if Max says the object is damaged, run `xattr -dr com.apple.quarantine` on the folder.

## Messages

| Message | |
|---|---|
| `read [file]` | read a `.musicxml`, `.xml` or `.mxl` file (no file: a dialog); posts a summary |
| `play [measure]`, `bang` | play from the start, or from a measure as the score numbers it |
| `stop` | stop; every sounding note gets its note-off |
| `info` | send the score's description out of the text outlet |

Attributes: `@file` (the score: `xmlplayer @file song.musicxml` reads it as the patch opens, and
setting it later reads the new file; a file that isn't there is noted in the Max window and nothing
is loaded; blank, it does nothing), `@part` (0 every part, or one), `@verse` (which line of lyrics), `@mono` (1: one
note at a time, each part's first voice and the first note of each chord, as a singer needs),
`@speed` (1 the written tempo), `@loop`.

Playing from a measure first sends what the score has set before it: controllers, programs,
parameters, tempo.

## Outlets, left to right

1. **notes**: `pitch velocity`, velocity 0 for note off (as `noteout` takes them)
2. **controllers**: `value number` (as `ctlout` takes them): from the part's MIDI volume and pan,
   pedal marks, and `cc <number> <value>` in staff text
3. **raw MIDI**: bytes, one int each, for `midiparse` or `midiout`: notes, controllers, programs
4. **text**, told apart with `route`:
   - `lyric <text> <single|begin|middle|end> <ms>`: just before its note; `ms` is the note's length
   - `word <whole word>`: before a word's first syllable (`hel-lo` for hel- lo)
   - `text <staff text>`, and `param <name> <value>` for each name-number pair in it
     (`jaw 1.2 breathiness 0.4` gives `param jaw 1.2`, `param breathiness 0.4`)
   - `measure <n>`, `tempo <bpm>`, `playing 1|0`, `program <n>`
   - after a file is read: `title`, `parts <n>`, `part <n> <name> <channel>`, `measures <n>`,
     `length <s>`, then `done` (`info` sends the same, without `done`)
5. **channel**: the MIDI channel (1-16) of the event that comes next out of the other outlets.
   Each event's channel goes out first (Max's right-to-left order).

At one moment, the order is: measure, tempo, controllers, text, a note-off for a pitch that
starts again, then each note-on (its word and lyric just before it), then the other note-offs.
So a note that follows another with no rest starts before the previous one ends (legato), and a
repeated pitch ends before it starts again.

## Staff text

Write it in MuseScore as Staff Text (Ctrl/Cmd-T), or in the file as a `<direction>` before the note:

```xml
<direction placement="above">
  <direction-type><words>jaw 1.2 breathiness 0.4 cc 74 64</words></direction-type>
</direction>
```

## Not handled

Repeats and jumps (the score plays straight through), grace notes, and timewise MusicXML
(MuseScore exports partwise).
