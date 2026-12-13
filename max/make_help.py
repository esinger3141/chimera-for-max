#!/usr/bin/env python3
"""Write the chimera~ help patch (max/chimera/help/chimera~.maxhelp): one tab per topic, each with
the banner. Edit this file, not the patch: `python3 max/make_help.py`.

One chimera~ (in the basic tab) plays every tab: the others send to it with [s ---chimera], and
its outlets go out as ---video and ---params (--- is unique to each open copy of the patch).
"""

import json
import os

REPO = "https://github.com/esinger3141/chimera-for-max"
ORIGINAL = "https://github.com/jamesondh/chimera-vocal-synth"
DESCRIPTION = (
    "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that "
    "speaks, sings and holds vowels in real time. Sound from the left outlet, the 2D head as a "
    "Jitter matrix from the middle one, every parameter that changes from the right."
)
VERSION = "v" + open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "VERSION")).read().strip()
CREDIT = "Ported by Eric Singer from CHIMERA by Jameson Hodge"

W, H = 840, 660
BANNER_H = 118
TOP = BANNER_H + 14

BG = [0.075, 0.09, 0.125, 1.0]
CYAN = [0.42, 0.82, 1.0, 1.0]
WHITE = [0.94, 0.95, 0.97, 1.0]
LINK = [0.55, 0.78, 1.0, 1.0]


class Patch:
    def __init__(self):
        self.boxes = []
        self.lines = []
        self.n = 0

    def box(self, cls, rect, text=None, ins=1, outs=0, types=None, **kw):
        self.n += 1
        b = {
            "id": f"obj-{self.n}",
            "maxclass": cls,
            "patching_rect": [float(v) for v in rect],
            "numinlets": ins,
            "numoutlets": outs,
            "outlettype": types if types is not None else [""] * outs,
        }
        if text is not None:
            b["text"] = text
        b.update(kw)
        self.boxes.append({"box": b})
        return b["id"]

    def obj(self, x, y, text, w=None, ins=1, outs=1, types=None, **kw):
        return self.box("newobj", [x, y, w or 9 + 7.2 * len(text), 22], text, ins, outs, types, **kw)

    def msg(self, x, y, text, w=None, **kw):
        return self.box("message", [x, y, w or 14 + 7.2 * len(text), 22], text, 2, 1, **kw)

    def comment(self, x, y, text, w=300, h=20, **kw):
        return self.box("comment", [x, y, w, h], text, 1, 0, [], **kw)

    def title(self, x, y, text, w=400):
        return self.comment(x, y, text, w, 22, fontface=1, fontsize=14.0)

    def toggle(self, x, y):
        return self.box("toggle", [x, y, 22, 22], None, 1, 1, ["int"], parameter_enable=0)

    def flonum(self, x, y, lo=None, hi=None, w=62):
        kw = {"format": 6}
        if lo is not None:
            kw["minimum"] = lo
            kw["maximum"] = hi
        return self.box("flonum", [x, y, w, 22], None, 1, 2, ["", "bang"], parameter_enable=0, **kw)

    def wire(self, a, b, outlet=0, inlet=0, hidden=True):
        """Cords are hidden (the patch shows boxes only; unlock it to see them)."""
        line = {"source": [a, outlet], "destination": [b, inlet]}
        if hidden:
            line["hidden"] = 1
        self.lines.append({"patchline": line})

    def link(self, x, y, label, url, w):
        """A clickable line of text that opens `url` in the browser."""
        b = self.box(
            "textbutton", [x, y, w, 18], label, 1, 3, ["", "", "int"],
            fontsize=12.0, bgcolor=BG, bgovercolor=[0.12, 0.15, 0.21, 1.0],
            textcolor=LINK, textovercolor=WHITE, border=0, rounded=0.0, align=0, parameter_enable=0,
        )
        t = self.obj(x, y, "t b", outs=1, types=["bang"], hidden=1)
        m = self.msg(x, y, f";max launchbrowser {url}", hidden=1)
        self.wire(b, t)
        self.wire(t, m)

    def banner(self):
        self.box("panel", [0, 0, W, BANNER_H], None, 1, 0, [], bgcolor=BG, border=0, rounded=0, background=1)
        self.comment(14, 8, "chimera~", 200, 40, fontsize=30.0, fontface=1, textcolor=CYAN)
        self.comment(160, 14, VERSION + "  ·  a physical-modeling voice, with a 2D head for Jitter", 560, 20, fontsize=14.0, textcolor=WHITE)
        self.comment(14, 46, DESCRIPTION, W - 28, 36, fontsize=12.0, textcolor=WHITE)
        self.comment(14, 84, "chimera~", 66, 18, fontsize=12.0, fontface=1, textcolor=WHITE)
        self.link(78, 84, REPO, REPO, 330)
        self.comment(14, 100, CREDIT, 340, 18, fontsize=12.0, textcolor=WHITE)
        self.link(345, 100, ORIGINAL, ORIGINAL, 330)

    def patcher(self, rect, showontab):
        return {
            "fileversion": 1,
            "appversion": {"major": 9, "minor": 0, "revision": 0, "architecture": "x64", "modernui": 1},
            "classnamespace": "box",
            "rect": rect,
            "gridsize": [15.0, 15.0],
            "default_fontsize": 12.0,
            "showontab": showontab,
            "boxes": self.boxes,
            "lines": self.lines,
        }


def sender(p, x, y):
    return p.obj(x, y, "s ---chimera")


def rows(p, x, y, params, out, step=26):
    """A labelled number box per parameter, each into [prepend name] and on to `out`; the boxes
    follow the right outlet (vowels, drags, notes), through [route] (its cords hidden)."""
    names = [n for n, *_ in params]
    r = p.obj(x + 330, y - 30, "r ---params", outs=1)
    rt = p.obj(x + 420, y - 30, "route " + " ".join(names), w=120, outs=len(names) + 1, hidden=1)
    for i, (name, lo, hi, unit) in enumerate(params):
        yy = y + i * step
        p.comment(x, yy + 2, name, 90)
        f = p.flonum(x + 92, yy, lo, hi)
        pre = p.obj(x + 160, yy, "prepend " + name, w=130)
        p.comment(x + 296, yy + 2, unit, 150)
        p.wire(f, pre)
        p.wire(pre, out, hidden=True)
        p.wire(rt, f, outlet=i, hidden=True)
    p.wire(r, rt, hidden=True)


def basic():
    p = Patch()
    p.banner()
    p.title(15, TOP, "Hold a vowel: pick one, then open the breath")
    x = 15
    for t in ["vowel a", "vowel i", "vowel u", "vowel ə", "reset"]:
        m = p.msg(x, TOP + 28, t)
        x += 14 + 7.2 * len(t) + 8
    gate1 = p.msg(15, TOP + 60, "gate 1")
    gate0 = p.msg(75, TOP + 60, "gate 0")
    p.comment(135, TOP + 62, "gate: the breath (0 silent, 1 full)", 260)
    send1 = sender(p, 15, TOP + 230)
    x = 15
    for b in p.boxes:
        if b["box"]["maxclass"] == "message":
            p.wire(b["box"]["id"], send1)

    p.title(15, TOP + 100, "Sing: play the keyboard (note <pitch> <velocity>)")
    k = p.box("kslider", [15, TOP + 126, 336, 53], None, 2, 2, ["int", "int"], parameter_enable=0)
    pk = p.obj(15, TOP + 190, "pack 0 0")
    p.wire(k, pk, 0, 0)
    p.wire(k, pk, 1, 1)
    p.wire(pk, send1)
    p.comment(90, TOP + 192, "a list is a note (velocity 0 releases it); gate 0 stops", 300)

    p.title(15, TOP + 275, "Speak (more in the speech tab)")
    s1 = p.msg(15, TOP + 301, 'speak "Hello, I am chimera."')
    s2 = sender(p, 15, TOP + 335)
    p.wire(s1, s2)
    p.title(15, TOP + 375, "Bodies")
    x = 15
    s3 = sender(p, 15, TOP + 435)
    for t in ["body male", "body female", "body child", "body 0.5 0.3"]:
        m = p.msg(x, TOP + 401, t)
        p.wire(m, s3)
        x += 14 + 7.2 * len(t) + 8
    p.comment(15, TOP + 462, "body <female 0..1> <child 0..1>: the airway's size, between a man's, a woman's and a child's. "
              "Arguments set it at load: [chimera~ body female @trails 0]", 400, 50)

    # the engine
    ex = 470
    p.title(ex, TOP, "The object (plays every tab)", 340)
    r = p.obj(ex, TOP + 28, "r ---chimera")
    hp = p.msg(ex + 100, TOP + 28, "help")
    p.comment(ex + 145, TOP + 30, "post every message", 200)
    c = p.obj(ex, TOP + 70, "chimera~", w=160, ins=1, outs=3, types=["signal", "jit_matrix", ""])
    p.wire(r, c)
    p.wire(hp, c)
    g = p.obj(ex, TOP + 110, "*~ 0.5", outs=1, types=["signal"], ins=2)
    p.wire(c, g)
    dac = p.box("ezdac~", [ex, TOP + 145, 45, 45], None, 2, 0, [])
    p.wire(g, dac)
    p.wire(g, dac, 0, 1)
    p.comment(ex + 55, TOP + 155, "audio on/off", 120)
    v = p.obj(ex + 75, TOP + 110, "s ---video", ins=1, outs=0, types=[])
    p.wire(c, v, 1)
    pr = p.obj(ex + 155, TOP + 110, "s ---params", ins=1, outs=0, types=[])
    p.wire(c, pr, 2)
    lb = p.obj(ex + 180, TOP + 28, "loadbang", outs=1, types=["bang"])
    dm = p.msg(ex + 250, TOP + 28, "dump")
    p.wire(lb, dm)
    p.wire(dm, c)
    p.comment(ex, TOP + 205, "Left outlet: the voice. Middle: the head, as a jit_matrix, each time chimera~ gets a bang "
              "(video tab). Right: every parameter that changes, as <name> <value> (outlet tab).", 350, 66)
    p.comment(ex, TOP + 280, "The other tabs send to this chimera~ with [s ---chimera]; in your own patch, "
              "connect message boxes straight into its inlet.", 350, 50)
    return p


def speech():
    p = Patch()
    p.banner()
    s = sender(p, 15, TOP + 470)
    p.title(15, TOP, "speak <text>: the words appear at the lips (video tab)")
    msgs = [
        'speak "Hello, can you hear me?"',
        "speak I have 3 cats",
        'speak "The quick brown fox jumps over the lazy dog."',
        "stop",
    ]
    y = TOP + 28
    for t in msgs:
        p.wire(p.msg(15, y, t), s)
        y += 28
    p.comment(15, y + 2, "Quote text with commas: a bare comma ends a Max message. Numbers are read as words. "
              "No gate needed: speech brings its own breath, at the current f0 and body. stop cuts it off.", 400, 50)

    p.title(15, TOP + 200, "Type something and press return")
    te = p.box("textedit", [15, TOP + 226, 330, 24], "", 1, 4, ["", "int", "", ""], keymode=1, lines=1,
               parameter_enable=0)
    rt = p.obj(15, TOP + 262, "route text", outs=2)
    ts = p.obj(15, TOP + 292, "tosymbol")
    ps = p.obj(15, TOP + 322, "prepend speak")
    p.wire(te, rt)
    p.wire(rt, ts, 0)
    p.wire(rt, ts, 1)
    p.wire(ts, ps)
    p.wire(ps, s)

    p.title(15, TOP + 365, "IPA")
    p.wire(p.msg(15, TOP + 391, "speakipa həˈloʊ wɝld"), s)
    p.wire(p.msg(190, TOP + 391, "speakipa ˈtʃɪmərə"), s)
    p.comment(15, TOP + 418, "phrases split at | . ? !", 300)

    x = 450
    p.title(x, TOP, "Speed and language", 300)
    f = p.flonum(x, TOP + 28, 0.25, 4.0)
    pr = p.obj(x + 70, TOP + 28, "prepend rate")
    p.wire(f, pr)
    p.wire(pr, s)
    p.comment(x + 165, TOP + 30, "0.25..4, 1 is normal", 170)
    for i, t in enumerate(["rate 0.6", "rate 1", "rate 1.6"]):
        p.wire(p.msg(x + i * 75, TOP + 58, t), s)
    y = TOP + 100
    for t, say in [("lang en", "speak Good morning"), ("lang tr", "speak günaydın dünya"), ("lang fi", "speak hyvää huomenta")]:
        p.wire(p.msg(x, y, t), s)
        p.wire(p.msg(x + 70, y, say), s)
        y += 28
    p.comment(x, y + 2, "English, Turkish or Finnish. Accented letters are written at the lips as plain ones.", 340, 36)

    p.title(x, TOP + 230, "What it is saying (right outlet)", 340)
    r = p.obj(x, TOP + 258, "r ---params")
    ro = p.obj(x, TOP + 288, "route speaking word", outs=3)
    p.wire(r, ro)
    t = p.toggle(x, TOP + 320)
    p.wire(ro, t, 0)
    p.comment(x + 28, TOP + 321, "speaking", 80)
    pw = p.obj(x + 120, TOP + 320, "prepend set")
    p.wire(ro, pw, 1)
    wm = p.msg(x + 120, TOP + 352, "", w=200)
    p.wire(pw, wm)
    p.comment(x, TOP + 384, "speaking 1 when it starts, word <w> for each word, speaking 0 at the end.", 340, 36)
    return p


SOURCE = [
    ("f0", 50.0, 1000.0, "Hz, pitch"),
    ("glide", 0.0, 1.0, "s, pitch glide time"),
    ("pressure", -5.0, 20.0, "cmH2O, lungs (< 0 inhales)"),
    ("breathiness", 0.0, 1.0, ""),
    ("tension", 0.0, 1.0, "vocal folds"),
    ("fry", 0.0, 1.0, "creak"),
    ("roughness", 0.0, 1.0, ""),
    ("vibratoDepth", 0.0, 200.0, "cents"),
    ("vibratoRate", 0.0, 12.0, "Hz"),
    ("drift", 0.0, 50.0, "cents, slow wander"),
    ("voiced", 0.0, 1.0, "0 whispers"),
    ("brightness", 0.0, 1.0, ""),
    ("gate", 0.0, 1.0, "breath on/off"),
    ("bend", -12.0, 12.0, "semitones"),
]

ARTIC = [
    ("jaw", -0.1, 2.6, "cm open"),
    ("tbX", 1.0, 4.8, "tongue body, cm"),
    ("tbY", 4.8, 9.2, "tongue body, cm"),
    ("ttX", 3.5, 8.0, "tongue tip, cm"),
    ("ttY", 5.0, 10.8, "tongue tip, cm"),
    ("ttCurl", 0.0, 1.0, "retroflex"),
    ("root", -1.0, 1.0, "tongue root"),
    ("lipAp", -0.4, 2.4, "lip opening"),
    ("lipProt", -0.2, 1.5, "rounding"),
    ("lipWidth", 0.0, 1.0, "spread"),
    ("labiodental", 0.0, 1.0, "lip to teeth"),
    ("velum", -0.25, 1.4, "soft palate: > 0 nasal"),
    ("larynx", -1.6, 1.6, "height"),
    ("epilarynx", 0.0, 1.0, "twang"),
    ("ventricular", 0.0, 1.0, "false folds"),
    ("lateral", 0.0, 1.0, "l-like"),
    ("dorsum", 0.0, 1.0, ""),
]


def sing():
    p = Patch()
    p.banner()
    s = sender(p, 15, TOP + 330)
    p.title(15, TOP, "Sing lyrics note by note: lyric, word, sing")
    p.comment(15, TOP + 24, "lyric gives the next note its syllable; sing <pitch> <velocity> sings it (velocity 0 "
              "releases). Click down the column: each line is one note. Turn audio on (basic tab).", 410, 52)
    steps = [("word hel-lo", "a word over two notes, read whole"),
             ("lyric hel begin, sing 60 90", ""),
             ("lyric lo end, sing 64 90, sing 60 0", "a note while one is held: legato"),
             ("sing 67 90, sing 64 0", "no lyric: the vowel carries on"),
             ("sing 67 0", ""),
             ("lyric beautiful 900, sing 62 90", "every syllable within one note (900 ms)"),
             ("sing 62 0", ""),
             ("stop", "")]
    y = TOP + 84
    for t, what in steps:
        m = p.msg(15, y, t)
        p.wire(m, s)
        if what:
            p.comment(290, y + 2, what, 165)
        y += 28
    p.comment(15, TOP + 360, "While it sings, the right outlet sends word <syllable>, which also shows at the lips.", 410, 36)

    x = 470
    p.title(x, TOP, "From a keyboard", 340)
    k = p.box("kslider", [x, TOP + 26, 336, 53], None, 2, 2, ["int", "int"], parameter_enable=0)
    pk = p.obj(x, TOP + 90, "pack 0 0")
    ps = p.obj(x, TOP + 120, "prepend sing", w=90)
    p.wire(k, pk, 0, 0)
    p.wire(k, pk, 1, 1)
    p.wire(pk, ps)
    s2 = sender(p, x, TOP + 150)
    p.wire(ps, s2)
    y = TOP + 190
    for t in ["lyric la", "lyric moon", "lyric twin begin", "lyric kle end"]:
        p.wire(p.msg(x, y, t), s2)
        y += 26
    p.comment(x + 130, TOP + 192, "click a lyric, then play a key: each key sings the lyric given before it, "
              "or carries the last vowel on", 210, 66)
    p.comment(x, TOP + 300, "Anything that sends lyric and sing can make chimera~ sing: a sequencer, a coll, or "
              "a score player.", 340, 36)
    return p


def voice():
    p = Patch()
    p.banner()
    s = sender(p, 15, TOP + 470)
    p.title(15, TOP, "The source: lungs and vocal folds")
    rows(p, 15, TOP + 34, SOURCE, s, step=26)
    x = 520
    p.title(x, TOP, "Try", 300)
    y = TOP + 28
    for t in ["vibratoDepth 60", "vibratoDepth 0", "voiced 0", "voiced 1", "fry 0.8", "fry 0",
              "breathiness 0.7", "breathiness 0.15", "glide 0.3", "f0 220", "f0 110"]:
        p.wire(p.msg(x, y, t), s)
        y += 26
    p.comment(x, y + 6, "These stay set until you change them: reset and vowel move only the mouth.", 290, 36)
    return p


def mouth():
    p = Patch()
    p.banner()
    s = sender(p, 15, TOP + 490)
    p.title(15, TOP, "The articulators (targets; each glides there at its own speed)", 500)
    rows(p, 15, TOP + 34, ARTIC, s, step=26)
    x = 500
    p.title(x, TOP + 30, "Vowels", 300)
    names = "a e i o u y æ ø œ ɐ ɑ ɒ ɔ ə ɛ ɝ ɤ ɨ ɪ ɯ ʊ ʌ".split()
    for i, n in enumerate(names):
        p.wire(p.msg(x + (i % 6) * 52, TOP + 56 + (i // 6) * 26, "vowel " + n, w=50), s)
    vs = p.msg(x, TOP + 166, "vowels")
    p.wire(vs, s)
    p.comment(x + 60, TOP + 168, "post them all", 200)
    rs = p.msg(x, TOP + 200, "reset")
    p.wire(rs, s)
    p.comment(x + 50, TOP + 202, "the mouth to rest (also: neutral)", 250)
    tf = p.toggle(x, TOP + 234)
    ptf = p.obj(x + 30, TOP + 234, "prepend tipFree")
    p.wire(tf, ptf)
    p.wire(ptf, s)
    p.comment(x + 145, TOP + 236, "tip follows the tongue", 180)
    ar = p.toggle(x, TOP + 266)
    par = p.obj(x + 30, TOP + 266, "prepend autoreset")
    p.wire(ar, par)
    p.wire(par, s)
    p.comment(x + 145, TOP + 268, "@autoreset", 180)
    lb = p.obj(x + 240, TOP + 200, "loadbang", outs=1, types=["bang"])
    one = p.msg(x + 240, TOP + 228, "set 1")
    p.wire(lb, one)
    p.wire(one, tf, hidden=True)
    p.wire(one, ar, hidden=True)
    p.comment(x, TOP + 298, "@autoreset 1 (default): a vowel puts the whole mouth to rest first, then sets its shape. "
              "0: a vowel moves only what it sets, so a dragged soft palate stays open.", 320, 64)
    p.comment(x, TOP + 370, "The number boxes follow the right outlet, so vowels and drags move them too.", 320, 36)
    return p


ATTRS = [
    ("handles", 1, "drag points"),
    ("renderparams", 0, "formants, numbers"),
    ("rendertext", 1, "words at the lips"),
    ("particles", 1, "airflow"),
    ("turbulence", 1, "noise sources"),
    ("trails", 1, "motion echoes"),
    ("gaze", 1, "eyes follow"),
    ("expression", 1, "face moves"),
]


def video():
    p = Patch()
    p.banner()
    s = sender(p, 330, TOP + 140)
    p.title(15, TOP, "Draw the head: each bang draws a frame")
    t = p.toggle(15, TOP + 28)
    qm = p.obj(15, TOP + 60, "qmetro 33", ins=2)
    p.wire(t, qm)
    p.wire(qm, s)
    p.comment(45, TOP + 29, "on: 30 frames a second", 200)
    r = p.obj(15, TOP + 110, "r ---video")
    win = p.obj(15, TOP + 140, "jit.window chimera @size 640 480 @idlemouse 1", w=300, outs=2, types=["jit_matrix", ""])
    p.wire(r, win)
    p.wire(win, s, 1)
    gs = p.msg(110, TOP + 110, "getsize")
    p.wire(gs, win)
    lb = p.obj(180, TOP + 110, "loadbang", outs=1, types=["bang"])
    p.wire(lb, gs)
    p.comment(15, TOP + 172, "jit.window's right outlet back into chimera~ lets you drag the handles: the tongue, its tip, "
              "the jaw, the lips (shift-drag spreads them), the soft palate and the larynx. getsize tells chimera~ "
              "the window's size, so the mouse lands right when the window is resized.", 400, 66)
    x = 15
    y = TOP + 250
    p.title(x, y, "Size of the matrix")
    for i, tx in enumerate(["dim 640 480", "dim 1280 960", "dim 320 240"]):
        p.wire(p.msg(x + i * 100, y + 26, tx), s)
    p.comment(x, y + 54, "about 5 ms a frame at 640×480 with everything on", 360)

    x = 480
    p.title(x, TOP, "What it draws (attributes)", 330)
    lb2 = p.obj(x + 250, TOP + 28, "loadbang", outs=1, types=["bang"])
    on = p.msg(x + 250, TOP + 56, "set 1")
    off = p.msg(x + 300, TOP + 56, "set 0")
    p.wire(lb2, on)
    p.wire(lb2, off)
    for i, (name, dflt, what) in enumerate(ATTRS):
        y = TOP + 30 + i * 28
        tg = p.toggle(x, y)
        pre = p.obj(x + 30, y, "prepend " + name, w=130)
        p.comment(x + 165, y + 2, what, 85)
        p.wire(tg, pre)
        p.wire(pre, s, hidden=True)
        p.wire(on if dflt else off, tg, hidden=True)
    p.comment(x, TOP + 260, "Each is also an attribute of the object: [chimera~ @renderparams 1 @gaze 0].", 330, 36)
    return p


def beats():
    p = Patch()
    p.banner()
    s = sender(p, 15, TOP + 200)
    p.title(15, TOP, "Beatbox sounds: beat <id> [accent]")
    ids = ["B", "t", "tss", "Pf", "K", "^K", "!", "P!", "kch", "m"]
    for i, b in enumerate(ids):
        p.wire(p.msg(15 + (i % 5) * 70, TOP + 28 + (i // 5) * 28, "beat " + b, w=62), s)
    p.title(15, TOP + 100, "A pattern")
    t = p.toggle(15, TOP + 126)
    m = p.obj(45, TOP + 126, "metro 150", ins=2)
    c = p.obj(45, TOP + 156, "counter 0 7", ins=3, outs=4)
    sel = p.obj(130, TOP + 156, "select 0 2 4 6", outs=5, ins=2)
    p.wire(t, m)
    p.wire(m, c)
    p.wire(c, sel)
    b1 = p.msg(130, TOP + 186, "beat B")
    b2 = p.msg(190, TOP + 186, "beat t")
    b3 = p.msg(250, TOP + 186, "beat K")
    p.wire(sel, b1, 0)
    p.wire(sel, b2, 1)
    p.wire(sel, b3, 2)
    p.wire(sel, b2, 3)
    for b in (b1, b2, b3):
        p.wire(b, s)
    p.comment(15, TOP + 235, "Turn on audio in the basic tab. A beat plays over whatever the voice is doing; stop ends it.", 400, 36)
    return p


def outlet():
    p = Patch()
    p.banner()
    p.title(15, TOP, "Every parameter that changes, from the right outlet")
    r = p.obj(15, TOP + 28, "r ---params")
    pr = p.obj(15, TOP + 60, "print chimera-params")
    ps = p.obj(160, TOP + 60, "prepend set")
    last = p.msg(160, TOP + 92, "", w=260)
    p.wire(r, pr)
    p.wire(r, ps)
    p.wire(ps, last)
    s = sender(p, 15, TOP + 160)
    dm = p.msg(15, TOP + 130, "dump")
    p.wire(dm, s)
    p.comment(60, TOP + 132, "send them all (the Max window lists them)", 300)
    p.comment(15, TOP + 192, "<name> <value>, from messages, vowels, notes, bodies (body <female> <child>, and the new f0), "
              "drags and speech (speaking, word). Only real changes are sent, like vst~'s parameter outlet. "
              "Articulators gliding to their targets and beats are not reported.", 400, 66)

    p.title(15, TOP + 270, "Pick out one")
    ro = p.obj(15, TOP + 296, "route jaw f0", outs=3)
    r2 = p.obj(15, TOP + 266 + 0, "r ---params", hidden=1)
    p.wire(r2, ro, hidden=True)
    f1 = p.flonum(15, TOP + 326)
    f2 = p.flonum(90, TOP + 326)
    p.wire(ro, f1, 0)
    p.wire(ro, f2, 1)
    p.comment(165, TOP + 328, "jaw, f0: drag the jaw in the window", 260)

    x = 470
    p.title(x, TOP, "From other programs: OSC", 340)
    u = p.obj(x, TOP + 28, "udpreceive 7400")
    s2 = sender(p, x, TOP + 60)
    p.wire(u, s2)
    p.comment(x, TOP + 92, "Send OSC to localhost port 7400. The last part of the address is the message: "
              "/chimera/jaw 1.2, /chimera/vowel a, /chimera/speak \"hello there\", /chimera/gate 1. "
              "Any message in these tabs works.", 340, 82)
    p.comment(x, TOP + 185, "Every message: send help to chimera~ (basic tab), and read the Max window.", 340, 36)
    return p


def main():
    root = Patch()
    tabs = [("basic", basic()), ("speech", speech()), ("sing", sing()), ("voice", voice()), ("mouth", mouth()),
            ("video", video()), ("beats", beats()), ("outlet", outlet())]
    for i, (name, tab) in enumerate(tabs):
        b = {
            "id": f"tab-{name}",
            "maxclass": "newobj",
            "patching_rect": [10.0, 90.0 + 25 * i, 80.0, 22.0],
            "numinlets": 0,
            "numoutlets": 0,
            "text": f"p {name}",
            "patcher": tab.patcher([0.0, 26.0, W, H], 1),
        }
        if name == "basic":
            b["varname"] = "basic_tab"
        root.boxes.append({"box": b})
    root.obj(200, 300, "js helpstarter.js chimera~", outs=0)
    pat = root.patcher([80.0, 80.0, W, H + 26], 0)
    pat["showrootpatcherontab"] = 0
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "chimera", "help", "chimera~.maxhelp")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"patcher": pat}, f, indent=1, ensure_ascii=False)
    print("wrote", out)


if __name__ == "__main__":
    main()
