/**
    chimera~: the CHIMERA physical-modeling voice as a Max object.

    A thin shell: every message goes to the Rust engine (crates/chimera-max) by name, and the
    perform routine asks it for samples. Send "help" to post the message list.
*/

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ext.h"
#include "ext_obex.h"
#include "z_dsp.h"
#include "jit.common.h"
#include "ext_dictobj.h"

typedef struct ChimeraHandle ChimeraHandle;
typedef struct ChimeraVideo ChimeraVideo;
extern ChimeraVideo* chimera_max_video_new(size_t w, size_t h);
extern void chimera_max_video_free(ChimeraVideo* v);
extern void chimera_max_video_mouse(ChimeraHandle* h, ChimeraVideo* v, double x, double y, unsigned down, unsigned shift, unsigned handles_shown);
extern void chimera_max_video_window(ChimeraVideo* v, double w, double h);
extern const unsigned char* chimera_max_video_draw(ChimeraHandle* h, ChimeraVideo* v, unsigned flags, size_t* w, size_t* hgt);
extern ChimeraHandle* chimera_max_new(double sample_rate);
extern void chimera_max_free(ChimeraHandle* h);
extern void chimera_max_set_sample_rate(ChimeraHandle* h, double sample_rate);
extern void chimera_max_render(ChimeraHandle* h, float* out, size_t n);
extern unsigned chimera_max_message(ChimeraHandle* h, const char* sel, const double* nums, size_t argc, const char* text, const char* full);
extern unsigned chimera_max_poll(ChimeraHandle* h);
extern void chimera_max_warm(void);
extern const char* chimera_max_text(ChimeraHandle* h);
extern const char* chimera_max_take_changes(ChimeraHandle* h);
extern void chimera_max_video_laser(ChimeraVideo* v, unsigned on);
extern unsigned chimera_max_video_laser_strokes(ChimeraVideo* v);
extern const char* chimera_max_video_laser_stroke(ChimeraVideo* v, unsigned i, float* rgba, const double** xy, size_t* n);

/* max/VERSION, passed in by max/build.sh */
#ifndef CHIMERA_MAX_VERSION
#define CHIMERA_MAX_VERSION "(unversioned build)"
#endif

#define MAX_ARGS 64
#define TEXT_CAP 1024

typedef struct _chimera {
    t_pxobject ob;
    ChimeraHandle* engine;
    float* scratch;
    long scratch_len;
    /* the 2D head: drawn on bang, out of the second outlet as a 4-plane char matrix */
    ChimeraVideo* video;
    long dim[2];
    void* matrix;
    t_symbol* matrix_name;
    void* video_out;
    /* every parameter that changes, as "name value", like vst~'s parameter outlet */
    void* params_out;
    /* the head's lines for chimera2laser~ (@laser) */
    void* laser_out;
    /* what the video draws besides the head (attributes, 1 on, 0 off) */
    long show_handles;
    long show_params;
    long show_text;
    long show_particles;
    long show_turbulence;
    long show_trails;
    long show_gaze;
    long show_expression;
    /* a vowel resets the mouth first */
    long autoreset;
    /* the window the mouse coordinates come from (jit.window's "size w h"); 0 0: the matrix's size */
    double window[2];
    /* while speaking: reports each word and the end, out of the parameter outlet */
    void* speech_clock;
    /* the laser: each frame's head out of the laser outlet (@laser), for chimera2laser~, as
       drawing data only: each line named, in body cm */
    long laser;
    /* a line's message, grown as needed */
    t_atom* laser_atoms;
    long laser_atoms_size;
} t_chimera;

/* how often a speaking voice is checked for its next word (ms) */
#define SPEECH_POLL_MS 10

static t_class* chimera_class = NULL;

/* send out the parameters that changed, one "name value..." message each */
static void chimera_output_changes(t_chimera* x)
{
    /* a copy: what this sends can come straight back in (a number box that follows the outlet)
       and take the next batch, which replaces the engine's string */
    const char* changes = chimera_max_take_changes(x->engine);
    size_t total = strlen(changes);
    if (total == 0) {
        return;
    }
    char* copy = (char*)sysmem_newptr((long)total + 1);
    if (!copy) {
        return;
    }
    memcpy(copy, changes, total + 1);
    const char* p = copy;
    char line[256];
    while (*p) {
        const char* nl = strchr(p, '\n');
        size_t len = nl ? (size_t)(nl - p) : strlen(p);
        if (len >= sizeof(line)) {
            len = sizeof(line) - 1;
        }
        memcpy(line, p, len);
        line[len] = 0;
        p += len;
        if (*p == '\n') {
            p++;
        }
        /* the name, then numbers (or words: "word hello", "lang en") */
        t_atom atoms[8];
        long n = 0;
        char* save = NULL;
        char* name = strtok_r(line, " ", &save);
        if (!name) {
            continue;
        }
        for (char* tok = strtok_r(NULL, " ", &save); tok && n < 8; tok = strtok_r(NULL, " ", &save)) {
            char* end = NULL;
            double v = strtod(tok, &end);
            if (end && end != tok && *end == 0) {
                atom_setfloat(atoms + n, v);
            } else {
                atom_setsym(atoms + n, gensym(tok));
            }
            n++;
        }
        outlet_anything(x->params_out, gensym(name), n, atoms);
    }
    sysmem_freeptr(copy);
}

/* while words are being spoken: send out each new word, and stop at the end */
static void chimera_speech_tick(t_chimera* x)
{
    unsigned more = chimera_max_poll(x->engine);
    chimera_output_changes(x);
    if (more) {
        clock_fdelay(x->speech_clock, SPEECH_POLL_MS);
    }
}

static void chimera_send(t_chimera* x, const char* sel, long argc, t_atom* argv)
{
    double nums[MAX_ARGS];
    char text[TEXT_CAP];
    /* every argument as written, numbers included: what speak says */
    char full[TEXT_CAP];
    size_t used = 0;
    size_t fused = 0;
    full[0] = 0;
    long n = argc < MAX_ARGS ? argc : MAX_ARGS;
    text[0] = 0;
    for (long i = 0; i < n; i++) {
        if (atom_gettype(argv + i) == A_SYM) {
            const char* s = atom_getsym(argv + i)->s_name;
            size_t len = strlen(s);
            nums[i] = NAN;
            if (used + len + 2 < TEXT_CAP) {
                if (used > 0) {
                    text[used++] = ' ';
                }
                memcpy(text + used, s, len);
                used += len;
                text[used] = 0;
            }
        } else {
            nums[i] = atom_getfloat(argv + i);
        }
        char word[256];
        if (atom_gettype(argv + i) == A_SYM) {
            snprintf(word, sizeof(word), "%s", atom_getsym(argv + i)->s_name);
        } else if (atom_gettype(argv + i) == A_LONG) {
            snprintf(word, sizeof(word), "%lld", (long long)atom_getlong(argv + i));
        } else {
            snprintf(word, sizeof(word), "%g", atom_getfloat(argv + i));
        }
        size_t wl = strlen(word);
        if (fused + wl + 2 < TEXT_CAP) {
            if (fused > 0) {
                full[fused++] = ' ';
            }
            memcpy(full + fused, word, wl);
            fused += wl;
            full[fused] = 0;
        }
    }
    unsigned code = chimera_max_message(x->engine, sel, nums, (size_t)n, text, full);
    chimera_output_changes(x);
    /* speech started (or is still going): follow its words */
    if (x->speech_clock && chimera_max_poll(x->engine)) {
        chimera_output_changes(x);
        clock_fdelay(x->speech_clock, SPEECH_POLL_MS);
    }
    if (code == 1) {
        object_error((t_object*)x, "%s", chimera_max_text(x->engine));
    } else if (code == 2) {
        // post line by line: the Max window shows one entry per post
        const char* p = chimera_max_text(x->engine);
        char line[512];
        while (*p) {
            const char* nl = strchr(p, '\n');
            size_t len = nl ? (size_t)(nl - p) : strlen(p);
            if (len >= sizeof(line)) {
                len = sizeof(line) - 1;
            }
            memcpy(line, p, len);
            line[len] = 0;
            object_post((t_object*)x, "%s", line);
            p += len;
            if (*p == '\n') {
                p++;
            }
        }
    }
}

static void chimera_anything(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    chimera_send(x, s->s_name, argc, argv);
}

/* a bare list "60 100" is a note */
static void chimera_list(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    chimera_send(x, "note", argc, argv);
}

static void chimera_assist(t_chimera* x, void* b, long m, long a, char* s)
{
    if (m == ASSIST_INLET) {
        strcpy(s, "messages: jaw 1.2, f0 220, gate 1, note 60 100, vowel a, body female, bang (video)... (send help)");
    } else if (a == 0) {
        strcpy(s, "(signal) the voice");
    } else if (a == 1) {
        strcpy(s, "(matrix) the 2D head, 4-plane char, on each bang");
    } else if (a == 2) {
        strcpy(s, "(anything) parameter changes: name value");
    } else {
        strcpy(s, "(anything) to chimera2laser~ (@laser 1): stroke <name> <r> <g> <b> <alpha> <x y ...>, frame");
    }
}

static void chimera_free_matrix(t_chimera* x)
{
    if (x->matrix) {
        jit_object_unregister(x->matrix);
        jit_object_free(x->matrix);
        x->matrix = NULL;
    }
}

/* the video's size: [dim 640 480] */
static void chimera_dim(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    if (argc < 2) {
        object_error((t_object*)x, "dim: expects width and height");
        return;
    }
    long w = atom_getlong(argv), h = atom_getlong(argv + 1);
    if (w < 16 || h < 16 || w > 4096 || h > 4096) {
        object_error((t_object*)x, "dim: width and height must be 16 to 4096");
        return;
    }
    x->dim[0] = w;
    x->dim[1] = h;
    if (x->video) {
        chimera_max_video_free(x->video);
        x->video = NULL;
    }
    chimera_free_matrix(x);
}

/*
   jit.window's mouse, from its right outlet: "mouse x y button cmd shift capslock option ctrl"
   while pressed (and once on release), "mouseidle ..." for a hover with @idlemouse 1
*/
static void chimera_mouse(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    if (!x->video || argc < 3) {
        return;
    }
    unsigned down = s == gensym("mouse") && atom_getlong(argv + 2) != 0;
    unsigned shift = argc > 4 && atom_getlong(argv + 4) != 0;
    chimera_max_video_mouse(x->engine, x->video, atom_getfloat(argv), atom_getfloat(argv + 1), down, shift, x->show_handles ? 1 : 0);
    chimera_output_changes(x);
}

/* the pointer left the window: no hover */
static void chimera_mouseidleout(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    if (x->video) {
        chimera_max_video_mouse(x->engine, x->video, -1e6, -1e6, 0, 0, 0);
    }
}

/* the window's size, so its mouse coordinates map onto the matrix: send jit.window "getsize" */
static void chimera_size(t_chimera* x, t_symbol* s, long argc, t_atom* argv)
{
    if (argc < 2) {
        return;
    }
    x->window[0] = atom_getfloat(argv);
    x->window[1] = atom_getfloat(argv + 1);
    if (x->video) {
        chimera_max_video_window(x->video, x->window[0], x->window[1]);
    }
}

/* bang: draw the head as it is now and send it out as a jit_matrix */
/* after a frame: its lines out of the laser outlet, then frame:
   stroke <name> <r> <g> <b> <alpha> <x> <y> <x> <y> ... (body cm, y up) */
static void chimera_laser_frame(t_chimera* x)
{
    if (!x->laser) {
        return;
    }
    unsigned count = chimera_max_video_laser_strokes(x->video);
    for (unsigned i = 0; i < count; i++) {
        float rgba[4];
        const double* xy = NULL;
        size_t n = 0;
        const char* name = chimera_max_video_laser_stroke(x->video, i, rgba, &xy, &n);
        if (!name) {
            continue;
        }
        long argc = 5 + (long)n;
        if (argc > x->laser_atoms_size) {
            t_atom* grown = (t_atom*)sysmem_resizeptr(x->laser_atoms, (t_ptr_size)(argc * (long)sizeof(t_atom)));
            if (!grown) {
                return;
            }
            x->laser_atoms = grown;
            x->laser_atoms_size = argc;
        }
        t_atom* a = x->laser_atoms;
        atom_setsym(a, gensym(name));
        for (int k = 0; k < 4; k++) {
            atom_setfloat(a + 1 + k, rgba[k]);
        }
        for (size_t k = 0; k < n; k++) {
            atom_setfloat(a + 5 + k, xy[k]);
        }
        outlet_anything(x->laser_out, gensym("stroke"), argc, a);
    }
    outlet_anything(x->laser_out, gensym("frame"), 0, NULL);
}

static void chimera_bang(t_chimera* x)
{
    if (!x->video) {
        x->video = chimera_max_video_new((size_t)x->dim[0], (size_t)x->dim[1]);
        if (!x->video) {
            return;
        }
        chimera_max_video_window(x->video, x->window[0], x->window[1]);
    }
    size_t w = 0, h = 0;
    /* bits as head2d::Flags has them */
    unsigned flags = (x->show_handles ? 1 : 0) | (x->show_params ? 2 : 0) | (x->show_particles ? 4 : 0) | (x->show_turbulence ? 8 : 0) | (x->show_trails ? 16 : 0) | (x->show_gaze ? 32 : 0) | (x->show_expression ? 64 : 0) | (x->show_text ? 128 : 0);
    /* on or off before the frame is drawn: the laser records the head's lines as it draws */
    chimera_max_video_laser(x->video, x->laser ? 1 : 0);
    const unsigned char* img = chimera_max_video_draw(x->engine, x->video, flags, &w, &h);
    if (!img) {
        return;
    }
    /* right to left: the laser's lines before the picture */
    chimera_laser_frame(x);
    if (!x->matrix) {
        t_jit_matrix_info info;
        jit_matrix_info_default(&info);
        info.type = gensym("char");
        info.planecount = 4;
        info.dimcount = 2;
        info.dim[0] = (long)w;
        info.dim[1] = (long)h;
        x->matrix = jit_object_new(gensym("jit_matrix"), &info);
        if (!x->matrix) {
            object_error((t_object*)x, "could not make the video matrix");
            return;
        }
        x->matrix_name = jit_symbol_unique();
        x->matrix = jit_object_register(x->matrix, x->matrix_name);
    }
    t_ptr_int lock = (t_ptr_int)jit_object_method(x->matrix, gensym("lock"), 1);
    t_jit_matrix_info info;
    char* data = NULL;
    jit_object_method(x->matrix, gensym("getinfo"), &info);
    jit_object_method(x->matrix, gensym("getdata"), &data);
    if (data && info.dim[0] == (long)w && info.dim[1] == (long)h) {
        for (size_t row = 0; row < h; row++) {
            memcpy(data + row * info.dimstride[1], img + row * w * 4, w * 4);
        }
    }
    jit_object_method(x->matrix, gensym("lock"), lock);
    t_atom a;
    atom_setsym(&a, x->matrix_name);
    outlet_anything(x->video_out, gensym("jit_matrix"), 1, &a);
}

static void chimera_perform64(t_chimera* x, t_object* dsp64, double** ins, long numins, double** outs, long numouts, long sampleframes, long flags, void* userparam)
{
    double* out = outs[0];
    if (!x->scratch || sampleframes > x->scratch_len) {
        memset(out, 0, sizeof(double) * sampleframes);
        return;
    }
    chimera_max_render(x->engine, x->scratch, (size_t)sampleframes);
    for (long i = 0; i < sampleframes; i++) {
        out[i] = x->scratch[i];
    }
}

static void chimera_dsp64(t_chimera* x, t_object* dsp64, short* count, double samplerate, long maxvectorsize, long flags)
{
    chimera_max_set_sample_rate(x->engine, samplerate);
    if (maxvectorsize > x->scratch_len) {
        if (x->scratch) {
            sysmem_freeptr(x->scratch);
        }
        x->scratch = (float*)sysmem_newptrclear(sizeof(float) * maxvectorsize);
        x->scratch_len = x->scratch ? maxvectorsize : 0;
    }
    object_method(dsp64, gensym("dsp_add64"), x, chimera_perform64, 0, NULL);
}

static void* chimera_new(t_symbol* s, long argc, t_atom* argv)
{
    t_chimera* x = (t_chimera*)object_alloc(chimera_class);
    if (!x) {
        return NULL;
    }
    dsp_setup((t_pxobject*)x, 0);
    /* outlets are made right to left: signal, matrix, parameter changes, laser */
    x->laser_out = outlet_new(x, NULL);
    x->params_out = outlet_new(x, NULL);
    x->video_out = outlet_new(x, "jit_matrix");
    outlet_new(x, "signal");
    x->scratch = NULL;
    x->scratch_len = 0;
    x->video = NULL;
    x->dim[0] = 640;
    x->dim[1] = 480;
    x->matrix = NULL;
    x->matrix_name = NULL;
    x->show_handles = 1;
    x->show_params = 0;
    x->show_text = 1;
    x->autoreset = 1;
    x->show_particles = 1;
    x->show_turbulence = 1;
    x->show_trails = 1;
    x->show_gaze = 1;
    x->show_expression = 1;
    x->window[0] = 0;
    x->window[1] = 0;
    x->speech_clock = NULL;
    x->laser = 0;
    x->laser_atoms = NULL;
    x->laser_atoms_size = 0;
    x->engine = chimera_max_new(sys_getsr() > 0 ? sys_getsr() : 48000.0);
    if (!x->engine) {
        object_error((t_object*)x, "could not start the engine");
        return NULL;
    }
    x->speech_clock = clock_new(x, (method)chimera_speech_tick);
    /* creation arguments before any @attribute are a message: [chimera~ body female @trails 0] */
    long plain = attr_args_offset((short)argc, argv);
    if (plain > 0 && atom_gettype(argv) == A_SYM) {
        chimera_send(x, atom_getsym(argv)->s_name, plain - 1, argv + 1);
    }
    attr_args_process(x, (short)argc, argv);
    return x;
}

static void chimera_free(t_chimera* x)
{
    dsp_free((t_pxobject*)x);
    if (x->speech_clock) {
        object_free(x->speech_clock);
    }
    chimera_free_matrix(x);
    if (x->video) {
        chimera_max_video_free(x->video);
    }
    chimera_max_free(x->engine);
    if (x->scratch) {
        sysmem_freeptr(x->scratch);
    }
    if (x->laser_atoms) {
        sysmem_freeptr(x->laser_atoms);
    }
}

/* @autoreset: kept here for the inspector, and told to the engine */
static t_max_err chimera_autoreset_set(t_chimera* x, void* attr, long argc, t_atom* argv)
{
    if (argc > 0) {
        x->autoreset = atom_getlong(argv) != 0;
        double v = x->autoreset ? 1.0 : 0.0;
        chimera_max_message(x->engine, "autoreset", &v, 1, "", NULL);
    }
    return MAX_ERR_NONE;
}

void ext_main(void* r)
{
    t_class* c = class_new("chimera~", (method)chimera_new, (method)chimera_free, (long)sizeof(t_chimera), 0L, A_GIMME, 0);
    class_addmethod(c, (method)chimera_anything, "anything", A_GIMME, 0);
    class_addmethod(c, (method)chimera_list, "list", A_GIMME, 0);
    class_addmethod(c, (method)chimera_bang, "bang", 0);
    class_addmethod(c, (method)chimera_dim, "dim", A_GIMME, 0);
    class_addmethod(c, (method)chimera_mouse, "mouse", A_GIMME, 0);
    class_addmethod(c, (method)chimera_mouse, "mouseidle", A_GIMME, 0);
    class_addmethod(c, (method)chimera_mouseidleout, "mouseidleout", A_GIMME, 0);
    class_addmethod(c, (method)chimera_size, "size", A_GIMME, 0);
    class_addmethod(c, (method)chimera_dsp64, "dsp64", A_CANT, 0);
    class_addmethod(c, (method)chimera_assist, "assist", A_CANT, 0);

#define CHIMERA_ONOFF(name, field, text, dflt, category)        \
    CLASS_ATTR_LONG(c, name, 0, t_chimera, field);              \
    CLASS_ATTR_STYLE_LABEL(c, name, 0, "onoff", text);          \
    CLASS_ATTR_FILTER_CLIP(c, name, 0, 1);                      \
    CLASS_ATTR_DEFAULT_SAVE(c, name, 0, dflt);                  \
    CLASS_ATTR_CATEGORY(c, name, 0, category)
    CHIMERA_ONOFF("handles", show_handles, "Handles on the articulators", "1", "Video");
    CHIMERA_ONOFF("renderparams", show_params, "Formants, numbers and slots", "0", "Video");
    CHIMERA_ONOFF("rendertext", show_text, "Words sung or spoken at the lips", "1", "Video");
    CHIMERA_ONOFF("particles", show_particles, "Airflow streaks", "1", "Video");
    CHIMERA_ONOFF("turbulence", show_turbulence, "Turbulence sparks", "1", "Video");
    CHIMERA_ONOFF("trails", show_trails, "Afterglow of tongue, jaw and lips", "1", "Video");
    CHIMERA_ONOFF("gaze", show_gaze, "Wandering eye", "1", "Video");
    CHIMERA_ONOFF("expression", show_expression, "Brows, blinks, puffed cheeks", "1", "Video");
    CHIMERA_ONOFF("autoreset", autoreset, "A vowel resets the mouth first", "1", "Voice");
    CLASS_ATTR_ACCESSORS(c, "autoreset", NULL, chimera_autoreset_set);
    CHIMERA_ONOFF("laser", laser, "The head's lines out of the laser outlet, for chimera2laser~", "0", "Laser");
#undef CHIMERA_ONOFF

    class_dspinit(c);
    class_register(CLASS_BOX, c);
    post("chimera~ " CHIMERA_MAX_VERSION " https://github.com/esinger3141/chimera-for-max");
    post("Ported by Eric Singer from CHIMERA by Jameson Hodge https://github.com/jamesondh/chimera-vocal-synth");
    /* read the pronouncing dictionary now, not on the first "speak" */
    chimera_max_warm();
    chimera_class = c;
}
