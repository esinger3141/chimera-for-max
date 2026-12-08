# chimera~ score test

A patch to try `chimera~` singing a MusicXML score, and a sample song to start from.

1. Install the package (`max/build.sh --install`) or put `max/chimera` in Max's search path.
2. Open `chimera-test.maxpat`, turn audio on, click `play`.

`chimera-song.musicxml` is an original tune that uses each feature: a word per note, a word
over two notes (lit-tle), a melisma, several syllables on one note (beautiful, good-night), a
tie across the bar, and staff text that sets the voice (`breathiness 0.2 vibratoDepth 30`,
`jaw 1.4 brightness 0.5`). The same file is in the help folder; a test checks they match.

To try your own score, put its `.musicxml`, `.xml` or `.mxl` here and change the `read`
message, or click `read` for a dialog. Staff text is a `<direction>` before the note:

```xml
<direction placement="above">
  <direction-type><words>jaw 1.2 breathiness 0.4</words></direction-type>
</direction>
```
