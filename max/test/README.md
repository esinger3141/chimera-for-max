# chimera~ score test

A patch that sings a MusicXML score: `xmlplayer` plays it, `chimera.xmlsing` turns what it
sends into `chimera~`'s `lyric`, `word` and `sing` messages, and `chimera~` sings.

1. Install both packages: `max/build.sh --install` here, and `./build.sh --install` in
   [xmlplayer-for-max](https://github.com/esinger3141/xmlplayer-for-max) (or copy its `package/`
   folder into Max's Packages as `xmlplayer`).
2. Open `chimera-test.maxpat`, turn audio on, click `play`.

`chimera-song.musicxml` is an original tune that uses each feature: a word per note, a word
over two notes (lit-tle), a melisma, several syllables on one note (beautiful, good-night), a
tie across the bar, and staff text that sets the voice (`breathiness 0.2 vibratoDepth 30`,
`jaw 1.4 brightness 0.5`). The same file is in both packages' help folders; a test checks they
match.

To try your own score, put its `.musicxml`, `.xml` or `.mxl` here and change `@file`
in the xmlplayer box, or click `read` for a dialog. `@part 1` picks the part that sings. Staff text is a
`<direction>` before the note:

```xml
<direction placement="above">
  <direction-type><words>jaw 1.2 breathiness 0.4</words></direction-type>
</direction>
```
