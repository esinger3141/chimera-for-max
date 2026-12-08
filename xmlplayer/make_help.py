#!/usr/bin/env python3
"""Write xmlplayer's help patch (package/help/xmlplayer.maxhelp). Edit this file, not the patch:
`python3 xmlplayer/make_help.py`."""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
VERSION = "v" + open(os.path.join(HERE, "VERSION")).read().strip()
REPO = "https://github.com/esinger3141/chimera-for-max/tree/main/xmlplayer"
W, H = 860, 640


class Patch:
    def __init__(self):
        self.boxes = []
        self.lines = []
        self.n = 0

    def box(self, cls, rect, text=None, ins=1, outs=0, types=None, **kw):
        self.n += 1
        b = {"id": f"obj-{self.n}", "maxclass": cls, "patching_rect": [float(v) for v in rect],
             "numinlets": ins, "numoutlets": outs, "outlettype": types if types is not None else [""] * outs}
        if text is not None:
            b["text"] = text
        b.update(kw)
        self.boxes.append({"box": b})
        return b["id"]

    def obj(self, x, y, text, w=None, ins=1, outs=1, types=None, **kw):
        return self.box("newobj", [x, y, w or 9 + 7.2 * len(text), 22], text, ins, outs, types, **kw)

    def msg(self, x, y, text, w=None):
        return self.box("message", [x, y, w or 14 + 7.2 * len(text), 22], text, 2, 1)

    def comment(self, x, y, text, w=300, h=20, **kw):
        return self.box("comment", [x, y, w, h], text, 1, 0, [], **kw)

    def title(self, x, y, text, w=400):
        return self.comment(x, y, text, w, 22, fontface=1, fontsize=14.0)

    def wire(self, a, b, outlet=0, inlet=0):
        self.lines.append({"patchline": {"source": [a, outlet], "destination": [b, inlet]}})


def main():
    p = Patch()
    p.comment(15, 10, "xmlplayer", 130, 36, fontsize=26.0, fontface=1)
    p.comment(150, 18, VERSION + "  ·  plays MusicXML scores as notes, controllers, MIDI and text", 600, 20, fontsize=13.0)
    p.comment(15, 46, "Reads .musicxml, .xml and .mxl (MuseScore: File > Export > MusicXML) and plays every part "
              "on its MIDI channel, on Max's clock. " + REPO, 820, 36)

    xp = p.obj(15, 260, "xmlplayer @file xmlplayer-example.musicxml", w=330, ins=1, outs=5, types=["list", "list", "int", "", "int"])
    y = 96
    for row in [["read xmlplayer-example.musicxml", "read"], ["play", "play 3", "bang", "stop", "info"]]:
        x = 15
        for t in row:
            m = p.msg(x, y, t)
            p.wire(m, xp)
            x += 14 + 7.2 * len(t) + 10
        y += 28
    p.comment(15, y + 2, "read: no file opens a dialog. @file in the box reads its file as the patch opens (a missing "
              "file is only noted in the Max window). play [measure]: from the start or a measure as "
              "numbered. bang: play. info: the score's description.", 420, 50)
    y += 56
    x = 15
    for i, t in enumerate(["part 0", "part 1", "mono 1", "verse 2", "speed 0.5", "speed 1", "loop 1", "loop 0"]):
        if i == 4:
            x, y = 15, y + 28
        m = p.msg(x, y, t)
        p.wire(m, xp)
        x += 14 + 7.2 * len(t) + 8
    p.comment(15, 292, "Outlets, left to right: notes, controllers, raw MIDI, text, channel. The channel comes "
              "first (right to left) for each event.", 420, 36)

    # notes and channel to a synth
    p.title(15, 340, "Notes: pitch velocity (0 is note off)")
    no = p.obj(15, 368, "noteout", ins=3, outs=0, types=[])
    p.wire(xp, no, 0, 0)
    p.wire(xp, no, 4, 2)
    p.comment(80, 370, "pitch velocity, and the channel into its right inlet", 340)
    p.title(15, 400, "Controllers: value number (as ctlout takes them)")
    co = p.obj(15, 428, "ctlout", ins=3, outs=0, types=[])
    p.wire(xp, co, 1, 0)
    p.wire(xp, co, 4, 2)
    p.comment(70, 430, "from the part's volume and pan, pedal marks, and staff text cc 74 64", 360)
    p.title(15, 460, "Raw MIDI: bytes, for midiparse or midiout")
    mp = p.obj(15, 488, "midiparse", outs=8)
    p.wire(xp, mp, 2)
    pn = p.obj(15, 518, "print midiparse-notes")
    p.wire(mp, pn, 0)
    p.comment(180, 490, "notes, controllers and program changes, with their channel", 260, 36)

    x = 460
    p.title(x, 96, "Text: tell them apart with route", 380)
    p.comment(x, 120, "lyric <text> <single|begin|middle|end> <ms>: just before its note\n"
              "word <whole word, hel-lo>: before the word's first lyric\n"
              "text <staff text>, and param <name> <value> for each name-number pair in it\n"
              "measure <n>, tempo <bpm>, playing 1|0, program <n>\n"
              "on reading: title, parts <n>, part <n> <name> <channel>, measures <n>, length <s>, then done", 390, 100)
    rt = p.obj(x, 240, "route lyric word param text measure tempo playing done", w=380, outs=9)
    p.wire(xp, rt, 3)
    for i, label in enumerate(["lyric", "word", "param", "text", "measure", "tempo"]):
        yy = 274 + i * 28
        ps = p.obj(x, yy, "prepend set", w=80)
        m = p.msg(x + 90, yy, "", w=200)
        p.wire(rt, ps, i)
        p.wire(ps, m)
        p.comment(x + 300, yy + 2, label, 80)
    tg = p.box("toggle", [x, 444, 22, 22], None, 1, 1, ["int"], parameter_enable=0)
    p.wire(rt, tg, 6)
    p.comment(x + 28, 446, "playing", 80)
    bt = p.box("button", [x + 120, 444, 22, 22], None, 1, 1, ["bang"], parameter_enable=0)
    p.wire(rt, bt, 7)
    p.comment(x + 148, 446, "done: a file has been read", 200)
    pr = p.obj(x, 480, "print xmlplayer", outs=0)
    p.wire(rt, pr, 8)
    p.comment(x, 506, "Staff text in the file is a <direction> before the note: "
              "<direction><direction-type><words>jaw 1.2 cc 74 64</words></direction-type></direction>. "
              "Repeats are played straight through; grace notes are skipped. @mono 1 plays one note at a "
              "time (each part's first voice, a chord's first note): for a singer.", 390, 96)

    pat = {"fileversion": 1, "appversion": {"major": 9, "minor": 0, "revision": 0, "architecture": "x64", "modernui": 1},
           "classnamespace": "box", "rect": [80.0, 80.0, W, H], "gridsize": [15.0, 15.0], "default_fontsize": 12.0,
           "boxes": p.boxes, "lines": p.lines}
    out = os.path.join(HERE, "package", "help", "xmlplayer.maxhelp")
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"patcher": pat}, f, indent=1, ensure_ascii=False)
    print("wrote", out)


if __name__ == "__main__":
    main()
