/**
    xmlplayer: plays a MusicXML score in Max.

    A thin shell over the Rust player (src/lib.rs): this keeps the time with a clock on Max's
    scheduler and sends out what the player says is due. Outlets, left to right:
      notes      pitch velocity (velocity 0: note off), like noteout's list
      ctrl       value controller, like ctlout's list
      raw MIDI   bytes, one int each, for midiparse or midiout
      text       messages: lyric, word, text, param, measure, tempo, playing, program, and the
                 score's description (title, parts, part, measures, length), then done, after
                 each file is read
      channel    the MIDI channel (1..16) of what comes next out of the other outlets
*/

#include <stdio.h>
#include <string.h>

#include "ext.h"
#include "ext_obex.h"

typedef struct XmlPlayer XmlPlayer;
typedef struct {
    unsigned kind;
    unsigned ch;
    int a;
    int b;
    unsigned argc;
} XpEvent;
extern XmlPlayer* xmlplayer_new(void);
extern void xmlplayer_free(XmlPlayer* h);
extern unsigned xmlplayer_read(XmlPlayer* h, const char* path);
extern unsigned xmlplayer_options(XmlPlayer* h, int part, int verse, int mono);
extern unsigned xmlplayer_play(XmlPlayer* h, double now, const char* from);
extern void xmlplayer_stop(XmlPlayer* h);
extern void xmlplayer_speed(XmlPlayer* h, double now, double speed);
extern void xmlplayer_loop(XmlPlayer* h, int on);
extern void xmlplayer_info(XmlPlayer* h);
extern double xmlplayer_poll(XmlPlayer* h, double now);
extern unsigned xmlplayer_pop(XmlPlayer* h, XpEvent* out);
extern const char* xmlplayer_arg(XmlPlayer* h, unsigned i, double* num);
extern const char* xmlplayer_text(XmlPlayer* h);

/* xmlplayer/VERSION, passed in by build.sh */
#ifndef XMLPLAYER_VERSION
#define XMLPLAYER_VERSION "(unversioned build)"
#endif

#define MAX_TEXT_ARGS 64

typedef struct _xmlplayer {
    t_object ob;
    XmlPlayer* player;
    void* clock;
    void* notes_out;
    void* ctrl_out;
    void* midi_out;
    void* text_out;
    void* channel_out;
    /* the score file (@file, or the last read): read when set, at instantiation too */
    t_symbol* file;
    long part;
    long verse;
    long mono;
    long loop;
    double speed;
} t_xmlplayer;

static t_class* xmlplayer_class = NULL;

static double xmlplayer_now(void)
{
    double now = 0;
    clock_getftime(&now);
    return now;
}

/* a reply from the player: 1 an error, 2 something to post */
static void xmlplayer_report(t_xmlplayer* x, unsigned code)
{
    if (code == 1) {
        object_error((t_object*)x, "%s", xmlplayer_text(x->player));
    } else if (code == 2) {
        object_post((t_object*)x, "%s", xmlplayer_text(x->player));
    }
}

static void xmlplayer_midi(t_xmlplayer* x, int a, int b, int c, int n)
{
    outlet_int(x->midi_out, a);
    outlet_int(x->midi_out, b);
    if (n > 2) {
        outlet_int(x->midi_out, c);
    }
}

/* send out everything the player has queued: each event's channel first (right to left) */
static void xmlplayer_drain(t_xmlplayer* x)
{
    XpEvent e;
    t_atom atoms[MAX_TEXT_ARGS];
    while (xmlplayer_pop(x->player, &e)) {
        int ch = e.ch > 0 ? (int)e.ch - 1 : 0;
        if (e.kind == 3) {
            /* text: copy the arguments before anything goes out (a reply can come straight back) */
            long n = e.argc < MAX_TEXT_ARGS ? (long)e.argc : MAX_TEXT_ARGS;
            if (n == 0) {
                continue;
            }
            for (long i = 0; i < n; i++) {
                double num = 0;
                const char* s = xmlplayer_arg(x->player, (unsigned)i, &num);
                if (s) {
                    atom_setsym(atoms + i, gensym(s));
                } else if (num == (double)(t_atom_long)num) {
                    atom_setlong(atoms + i, (t_atom_long)num);
                } else {
                    atom_setfloat(atoms + i, num);
                }
            }
            if (e.ch > 0) {
                outlet_int(x->channel_out, e.ch);
            }
            if (atom_gettype(atoms) == A_SYM) {
                outlet_anything(x->text_out, atom_getsym(atoms), n - 1, atoms + 1);
            } else {
                outlet_list(x->text_out, NULL, n, atoms);
            }
            continue;
        }
        if (e.ch > 0) {
            outlet_int(x->channel_out, e.ch);
        }
        if (e.kind == 0) {
            if (e.b > 0) {
                xmlplayer_midi(x, 0x90 | ch, e.a, e.b, 3);
            } else {
                xmlplayer_midi(x, 0x80 | ch, e.a, 0, 3);
            }
            atom_setlong(atoms, e.a);
            atom_setlong(atoms + 1, e.b);
            outlet_list(x->notes_out, NULL, 2, atoms);
        } else if (e.kind == 1) {
            xmlplayer_midi(x, 0xB0 | ch, e.a, e.b, 3);
            /* value, controller: as ctlout takes them */
            atom_setlong(atoms, e.b);
            atom_setlong(atoms + 1, e.a);
            outlet_list(x->ctrl_out, NULL, 2, atoms);
        } else if (e.kind == 2) {
            xmlplayer_midi(x, 0xC0 | ch, e.a, 0, 2);
            atom_setlong(atoms, e.a);
            outlet_anything(x->text_out, gensym("program"), 1, atoms);
        }
    }
}

/* the clock: send what is due, and wait for the next */
static void xmlplayer_tick(t_xmlplayer* x)
{
    double wait = xmlplayer_poll(x->player, xmlplayer_now());
    xmlplayer_drain(x);
    if (wait >= 0) {
        clock_fdelay(x->clock, wait);
    } else {
        clock_unset(x->clock);
    }
}

/* read a score by name, on Max's search path or as a whole path. A file that isn't there is noted
   in the Max window, not an error. */
static void xmlplayer_load(t_xmlplayer* x, t_symbol* file)
{
    char name[MAX_PATH_CHARS];
    char full[MAX_PATH_CHARS];
    short vol = 0;
    t_fourcc type = 0;
    if (!file || file == gensym("")) {
        return;
    }
    strncpy_zero(name, file->s_name, MAX_PATH_CHARS);
    if (locatefile_extended(name, &vol, &type, NULL, 0) && path_frompathname(file->s_name, &vol, name)) {
        object_post((t_object*)x, "no file %s: no score loaded", file->s_name);
        return;
    }
    if (path_toabsolutesystempath(vol, name, full) != MAX_ERR_NONE) {
        object_post((t_object*)x, "no file %s: no score loaded", file->s_name);
        return;
    }
    clock_unset(x->clock);
    xmlplayer_report(x, xmlplayer_read(x->player, full));
    /* its description, then done (from the player) */
    xmlplayer_drain(x);
}

/* @file, deferred: the file named, if any */
static void xmlplayer_loadfile(t_xmlplayer* x, t_symbol* s, long argc, t_atom* argv)
{
    xmlplayer_load(x, x->file);
}

/* read [file], deferred (a dialog needs the main thread): the file named, or one chosen in a dialog */
static void xmlplayer_doread(t_xmlplayer* x, t_symbol* s, long argc, t_atom* argv)
{
    if (argc > 0 && atom_gettype(argv) == A_SYM && atom_getsym(argv) != gensym("")) {
        x->file = atom_getsym(argv);
        xmlplayer_load(x, x->file);
        return;
    }
    char name[MAX_PATH_CHARS];
    char full[MAX_PATH_CHARS];
    short vol = 0;
    t_fourcc type = 0;
    name[0] = 0;
    if (open_dialog(name, &vol, &type, NULL, 0)) {
        /* cancelled */
        return;
    }
    if (path_toabsolutesystempath(vol, name, full) != MAX_ERR_NONE) {
        object_error((t_object*)x, "read: can't open %s", name);
        return;
    }
    x->file = gensym(full);
    xmlplayer_load(x, x->file);
}

static void xmlplayer_readmsg(t_xmlplayer* x, t_symbol* s, long argc, t_atom* argv)
{
    defer(x, (method)xmlplayer_doread, s, (short)argc, argv);
}

/* @file <name>: read it after the patch has finished loading (so the outlets are connected).
   Blank: nothing, never a dialog (read with no name opens one). */
static t_max_err xmlplayer_file_set(t_xmlplayer* x, void* attr, long argc, t_atom* argv)
{
    x->file = argc > 0 && atom_gettype(argv) == A_SYM ? atom_getsym(argv) : gensym("");
    if (x->file != gensym("")) {
        defer_low(x, (method)xmlplayer_loadfile, NULL, 0, NULL);
    }
    return MAX_ERR_NONE;
}

/* play [measure]: from the start, or a measure as the score numbers it */
static void xmlplayer_playmsg(t_xmlplayer* x, t_symbol* s, long argc, t_atom* argv)
{
    char from[64];
    from[0] = 0;
    if (argc > 0) {
        if (atom_gettype(argv) == A_SYM) {
            strncpy_zero(from, atom_getsym(argv)->s_name, sizeof(from));
        } else {
            snprintf(from, sizeof(from), "%lld", (long long)atom_getlong(argv));
        }
    }
    clock_unset(x->clock);
    xmlplayer_report(x, xmlplayer_play(x->player, xmlplayer_now(), from));
    xmlplayer_tick(x);
}

static void xmlplayer_bang(t_xmlplayer* x)
{
    xmlplayer_playmsg(x, gensym("play"), 0, NULL);
}

static void xmlplayer_stopmsg(t_xmlplayer* x)
{
    clock_unset(x->clock);
    xmlplayer_stop(x->player);
    xmlplayer_drain(x);
}

static void xmlplayer_infomsg(t_xmlplayer* x)
{
    xmlplayer_info(x->player);
    xmlplayer_drain(x);
}

static void xmlplayer_apply_options(t_xmlplayer* x)
{
    if (x->player) {
        clock_unset(x->clock);
        xmlplayer_report(x, xmlplayer_options(x->player, (int)x->part, (int)x->verse, (int)x->mono));
        xmlplayer_drain(x);
    }
}

static t_max_err xmlplayer_long_set(t_xmlplayer* x, void* attr, long argc, t_atom* argv)
{
    if (argc < 1) {
        return MAX_ERR_NONE;
    }
    t_symbol* name = (t_symbol*)object_method(attr, gensym("getname"));
    long v = (long)atom_getlong(argv);
    if (name == gensym("part")) {
        x->part = v < 0 ? 0 : v;
    } else if (name == gensym("verse")) {
        x->verse = v < 1 ? 1 : v;
    } else if (name == gensym("mono")) {
        x->mono = v != 0;
    }
    xmlplayer_apply_options(x);
    return MAX_ERR_NONE;
}

static t_max_err xmlplayer_loop_set(t_xmlplayer* x, void* attr, long argc, t_atom* argv)
{
    if (argc > 0) {
        x->loop = atom_getlong(argv) != 0;
        xmlplayer_loop(x->player, (int)x->loop);
    }
    return MAX_ERR_NONE;
}

static t_max_err xmlplayer_speed_set(t_xmlplayer* x, void* attr, long argc, t_atom* argv)
{
    if (argc > 0) {
        double v = atom_getfloat(argv);
        x->speed = v < 0.01 ? 0.01 : v > 100 ? 100 : v;
        xmlplayer_speed(x->player, xmlplayer_now(), x->speed);
        /* the next event moved: wait for it anew */
        if (x->clock) {
            xmlplayer_tick(x);
        }
    }
    return MAX_ERR_NONE;
}

static void xmlplayer_assist(t_xmlplayer* x, void* b, long m, long a, char* s)
{
    if (m == ASSIST_INLET) {
        strcpy(s, "read [file] (no file: a dialog), play [measure], bang, stop, info; @file @part @verse @mono @speed @loop");
        return;
    }
    switch (a) {
    case 0:
        strcpy(s, "(list) notes: pitch velocity (0: off)");
        break;
    case 1:
        strcpy(s, "(list) controllers: value number");
        break;
    case 2:
        strcpy(s, "(int) raw MIDI bytes, for midiparse or midiout");
        break;
    case 3:
        strcpy(s, "(anything) lyric word text param measure tempo playing program; title parts part measures length done");
        break;
    default:
        strcpy(s, "(int) MIDI channel of what follows, 1-16");
        break;
    }
}

static void* xmlplayer_new_obj(t_symbol* s, long argc, t_atom* argv)
{
    t_xmlplayer* x = (t_xmlplayer*)object_alloc(xmlplayer_class);
    if (!x) {
        return NULL;
    }
    x->player = NULL;
    x->part = 0;
    x->verse = 1;
    x->mono = 0;
    x->loop = 0;
    x->speed = 1.0;
    x->file = gensym("");
    x->clock = NULL;
    /* outlets are made right to left */
    x->channel_out = intout(x);
    x->text_out = outlet_new(x, NULL);
    x->midi_out = intout(x);
    x->ctrl_out = listout(x);
    x->notes_out = listout(x);
    x->player = xmlplayer_new();
    if (!x->player) {
        object_error((t_object*)x, "could not start");
        return NULL;
    }
    x->clock = clock_new(x, (method)xmlplayer_tick);
    attr_args_process(x, (short)argc, argv);
    return x;
}

static void xmlplayer_free_obj(t_xmlplayer* x)
{
    if (x->clock) {
        clock_unset(x->clock);
        object_free(x->clock);
    }
    if (x->player) {
        xmlplayer_free(x->player);
    }
}

void ext_main(void* r)
{
    t_class* c = class_new("xmlplayer", (method)xmlplayer_new_obj, (method)xmlplayer_free_obj, (long)sizeof(t_xmlplayer), 0L, A_GIMME, 0);
    class_addmethod(c, (method)xmlplayer_readmsg, "read", A_GIMME, 0);
    class_addmethod(c, (method)xmlplayer_playmsg, "play", A_GIMME, 0);
    class_addmethod(c, (method)xmlplayer_bang, "bang", 0);
    class_addmethod(c, (method)xmlplayer_stopmsg, "stop", 0);
    class_addmethod(c, (method)xmlplayer_infomsg, "info", 0);
    class_addmethod(c, (method)xmlplayer_assist, "assist", A_CANT, 0);

    CLASS_ATTR_SYM(c, "file", 0, t_xmlplayer, file);
    CLASS_ATTR_LABEL(c, "file", 0, "MusicXML file, read when set (.musicxml, .xml, .mxl)");
    CLASS_ATTR_ACCESSORS(c, "file", NULL, xmlplayer_file_set);
    CLASS_ATTR_STYLE(c, "file", 0, "file");
    CLASS_ATTR_SAVE(c, "file", 0);
    CLASS_ATTR_LONG(c, "part", 0, t_xmlplayer, part);
    CLASS_ATTR_LABEL(c, "part", 0, "Part to play (0: every part)");
    CLASS_ATTR_ACCESSORS(c, "part", NULL, xmlplayer_long_set);
    CLASS_ATTR_SAVE(c, "part", 0);
    CLASS_ATTR_LONG(c, "verse", 0, t_xmlplayer, verse);
    CLASS_ATTR_LABEL(c, "verse", 0, "Line of lyrics (1: the first)");
    CLASS_ATTR_ACCESSORS(c, "verse", NULL, xmlplayer_long_set);
    CLASS_ATTR_SAVE(c, "verse", 0);
    CLASS_ATTR_LONG(c, "mono", 0, t_xmlplayer, mono);
    CLASS_ATTR_STYLE_LABEL(c, "mono", 0, "onoff", "One line per part: its first voice, the first note of each chord");
    CLASS_ATTR_ACCESSORS(c, "mono", NULL, xmlplayer_long_set);
    CLASS_ATTR_SAVE(c, "mono", 0);
    CLASS_ATTR_LONG(c, "loop", 0, t_xmlplayer, loop);
    CLASS_ATTR_STYLE_LABEL(c, "loop", 0, "onoff", "Play again from the start at the end");
    CLASS_ATTR_ACCESSORS(c, "loop", NULL, xmlplayer_loop_set);
    CLASS_ATTR_SAVE(c, "loop", 0);
    CLASS_ATTR_DOUBLE(c, "speed", 0, t_xmlplayer, speed);
    CLASS_ATTR_LABEL(c, "speed", 0, "Speed (1: the written tempo)");
    CLASS_ATTR_ACCESSORS(c, "speed", NULL, xmlplayer_speed_set);
    CLASS_ATTR_SAVE(c, "speed", 0);

    class_register(CLASS_BOX, c);
    xmlplayer_class = c;
    post("xmlplayer " XMLPLAYER_VERSION " https://github.com/esinger3141/chimera-for-max (xmlplayer/)");
}
