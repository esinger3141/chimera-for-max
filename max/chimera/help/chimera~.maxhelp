{
 "patcher": {
  "fileversion": 1,
  "appversion": {
   "major": 9,
   "minor": 0,
   "revision": 0,
   "architecture": "x64",
   "modernui": 1
  },
  "classnamespace": "box",
  "rect": [
   80.0,
   80.0,
   840,
   686
  ],
  "gridsize": [
   15.0,
   15.0
  ],
  "default_fontsize": 12.0,
  "showontab": 0,
  "boxes": [
   {
    "box": {
     "id": "tab-basic",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      90.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p basic",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Hold a vowel: pick one, then open the breath",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          160.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel a"
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "message",
         "patching_rect": [
          87.4,
          160.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel i"
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "message",
         "patching_rect": [
          159.8,
          160.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel u"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "message",
         "patching_rect": [
          232.20000000000002,
          160.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ə"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "message",
         "patching_rect": [
          304.6,
          160.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "reset"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          192.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "gate 1"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "message",
         "patching_rect": [
          75.0,
          192.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "gate 0"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          135.0,
          194.0,
          260.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "gate: the breath (0 silent, 1 full)"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          362.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          232.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Sing: play the keyboard (note <pitch> <velocity>)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "kslider",
         "patching_rect": [
          15.0,
          258.0,
          336.0,
          53.0
         ],
         "numinlets": 2,
         "numoutlets": 2,
         "outlettype": [
          "int",
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          322.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "pack 0 0"
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "comment",
         "patching_rect": [
          90.0,
          324.0,
          300.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "a list is a note (velocity 0 releases it); gate 0 stops"
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          407.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Speak (more in the speech tab)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          433.0,
          215.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak \"Hello, I am chimera.\""
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          467.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          507.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Bodies",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          567.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          533.0,
          78.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "body male"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "message",
         "patching_rect": [
          101.8,
          533.0,
          93.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "body female"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "message",
         "patching_rect": [
          203.0,
          533.0,
          86.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "body child"
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "message",
         "patching_rect": [
          297.0,
          533.0,
          100.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "body 0.5 0.3"
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          594.0,
          400.0,
          50.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "body <female 0..1> <child 0..1>: the airway's size, between a man's, a woman's and a child's. Arguments set it at load: [chimera~ body female @trails 0]"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          132.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The object (plays every tab)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "newobj",
         "patching_rect": [
          470.0,
          160.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "message",
         "patching_rect": [
          570.0,
          160.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "help"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "comment",
         "patching_rect": [
          615.0,
          162.0,
          200.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "post every message"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "newobj",
         "patching_rect": [
          470.0,
          202.0,
          160.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 4,
         "outlettype": [
          "signal",
          "jit_matrix",
          "",
          ""
         ],
         "text": "chimera~"
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "newobj",
         "patching_rect": [
          470.0,
          242.0,
          52.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          "signal"
         ],
         "text": "*~ 0.5"
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "ezdac~",
         "patching_rect": [
          470.0,
          277.0,
          45.0,
          45.0
         ],
         "numinlets": 2,
         "numoutlets": 0,
         "outlettype": []
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "comment",
         "patching_rect": [
          525.0,
          287.0,
          120.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "audio on/off"
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "newobj",
         "patching_rect": [
          545.0,
          242.0,
          81.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "s ---video"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "newobj",
         "patching_rect": [
          625.0,
          242.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "s ---params"
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "newobj",
         "patching_rect": [
          715.0,
          242.0,
          81.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "s ---laser"
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "newobj",
         "patching_rect": [
          650.0,
          160.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "loadbang"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "message",
         "patching_rect": [
          720.0,
          160.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "dump"
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          337.0,
          350.0,
          80.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Left outlet: the voice. Second: the head, as a jit_matrix, each time chimera~ gets a bang (video tab). Third: every parameter that changes, as <name> <value> (outlet tab). Fourth: the strokes for a laser (laser tab)."
        }
       },
       {
        "box": {
         "id": "obj-51",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          412.0,
          350.0,
          50.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The other tabs send to this chimera~ with [s ---chimera]; in your own patch, connect message boxes straight into its inlet."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-8",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-12",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-14",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-20",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-25",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          1
         ],
         "destination": [
          "obj-25",
          1
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-25",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-28",
          0
         ],
         "destination": [
          "obj-29",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-32",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-33",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-34",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          0
         ],
         "destination": [
          "obj-42",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-42",
          0
         ],
         "destination": [
          "obj-43",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-42",
          0
         ],
         "destination": [
          "obj-43",
          1
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          1
         ],
         "destination": [
          "obj-45",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          2
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          3
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-48",
          0
         ],
         "destination": [
          "obj-49",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-49",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       }
      ]
     },
     "varname": "basic_tab"
    }
   },
   {
    "box": {
     "id": "tab-speech",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      115.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p speech",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          602.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "speak <text>: the words appear at the lips (video tab)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          160.0,
          237.20000000000002,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak \"Hello, can you hear me?\""
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          188.0,
          150.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak I have 3 cats"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          216.0,
          388.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak \"The quick brown fox jumps over the lazy dog.\""
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          244.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "stop"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          274.0,
          400.0,
          50.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Quote text with commas: a bare comma ends a Max message. Numbers are read as words. No gate needed: speech brings its own breath, at the current f0 and body. stop cuts it off."
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          332.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Type something and press return",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "textedit",
         "patching_rect": [
          15.0,
          358.0,
          330.0,
          24.0
         ],
         "numinlets": 1,
         "numoutlets": 4,
         "outlettype": [
          "",
          "int",
          "",
          ""
         ],
         "text": "",
         "keymode": 1,
         "lines": 1,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          394.0,
          81.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          ""
         ],
         "text": "route text"
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          424.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "tosymbol"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          454.0,
          102.60000000000001,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend speak"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          497.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "IPA",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          523.0,
          158.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speakipa həˈloʊ wɝld"
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "message",
         "patching_rect": [
          190.0,
          523.0,
          136.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speakipa ˈtʃɪmərə"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          550.0,
          300.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "phrases split at | . ? !"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          132.0,
          300.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Speed and language",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "flonum",
         "patching_rect": [
          450.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.25,
         "maximum": 4.0
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "newobj",
         "patching_rect": [
          520.0,
          160.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend rate"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "comment",
         "patching_rect": [
          615.0,
          162.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "0.25..4, 1 is normal"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "message",
         "patching_rect": [
          450.0,
          190.0,
          71.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "rate 0.6"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "message",
         "patching_rect": [
          525.0,
          190.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "rate 1"
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "message",
         "patching_rect": [
          600.0,
          190.0,
          71.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "rate 1.6"
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "message",
         "patching_rect": [
          450.0,
          232.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "lang en"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          232.0,
          143.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak Good morning"
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "message",
         "patching_rect": [
          450.0,
          260.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "lang tr"
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          260.0,
          158.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak günaydın dünya"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "message",
         "patching_rect": [
          450.0,
          288.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "lang fi"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          288.0,
          158.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "speak hyvää huomenta"
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          318.0,
          340.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "English, Turkish or Finnish. Accented letters are written at the lips as plain ones."
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          362.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "What it is saying (third outlet)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          390.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params"
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          420.0,
          145.8,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          ""
         ],
         "text": "route speaking word"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "toggle",
         "patching_rect": [
          450.0,
          452.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "comment",
         "patching_rect": [
          478.0,
          453.0,
          80.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "speaking"
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "newobj",
         "patching_rect": [
          570.0,
          452.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend set"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "message",
         "patching_rect": [
          570.0,
          484.0,
          200.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          516.0,
          340.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "speaking 1 when it starts, word <w> for each word, speaking 0 at the end."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-21",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          1
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-24",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-33",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-34",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-36",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-37",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-40",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-44",
          0
         ],
         "destination": [
          "obj-45",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-45",
          0
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-45",
          1
         ],
         "destination": [
          "obj-48",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-48",
          0
         ],
         "destination": [
          "obj-49",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-score",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      140.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p score",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          602.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Sing a MusicXML score",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          156.0,
          410.0,
          66.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~ reads the notes, rhythms, tempo and lyrics of a .musicxml, .xml or .mxl file (MuseScore: File > Export > MusicXML) and sings them by itself. Turn audio on (basic tab): the score keeps time by the voice."
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          228.0,
          201.20000000000002,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "read chimera-song.musicxml"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          230.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "the sample, next to this help file"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          256.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "read"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          258.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "choose a file"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          284.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "play"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          286.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "from the start"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          312.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "play 3"
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          314.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "from measure 3"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          340.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "stop"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          342.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "flonum",
         "patching_rect": [
          15.0,
          374.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.25,
         "maximum": 4.0
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "newobj",
         "patching_rect": [
          85.0,
          374.0,
          102.60000000000001,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend speed"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          210.0,
          376.0,
          220.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "speed: 1 the written tempo"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          412.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "part 1"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "message",
         "patching_rect": [
          85.0,
          412.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "part 2"
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "message",
         "patching_rect": [
          155.0,
          412.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "verse 1"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "message",
         "patching_rect": [
          225.0,
          412.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "verse 2"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          440.0,
          410.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "part: which part sings (default: the first with lyrics). verse: which line of lyrics."
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          132.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Lyrics",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          156.0,
          360.0,
          96.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "One syllable a note, as notation writes them (hel- lo), or whole words. A note with no lyric carries the vowel before it to its pitch. A note whose lyric has several syllables (\"beautiful\", \"good-night\") sings them all within the note. Ties make one long note; notes without a rest between them are sung legato."
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          260.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Staff text sets the voice",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          284.0,
          360.0,
          140.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Staff text that names parameters sets them where it stands: jaw 1.2 breathiness 0.4. Any message name with a number works (voice and mouth tabs); other text (dolce, Allegro) is ignored. In the file it is <direction><direction-type><words>jaw 1.2</words>... before the note. While a vowel is sung the lyric shapes the mouth: jaw, tongue and lips move only a little; the voice's settings (breathiness, tension, brightness...) and vibratoDepth apply fully."
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "comment",
         "patching_rect": [
          450.0,
          432.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "As it plays (third outlet)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          458.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          486.0,
          180.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 4,
         "outlettype": [
          "",
          "",
          "",
          ""
         ],
         "text": "route playing measure word"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "toggle",
         "patching_rect": [
          450.0,
          516.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "comment",
         "patching_rect": [
          476.0,
          518.0,
          60.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "playing"
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          546.0,
          80.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend set"
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "message",
         "patching_rect": [
          540.0,
          546.0,
          120.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "comment",
         "patching_rect": [
          670.0,
          548.0,
          80.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "measure"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "newobj",
         "patching_rect": [
          450.0,
          574.0,
          80.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend set"
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "message",
         "patching_rect": [
          540.0,
          574.0,
          120.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "comment",
         "patching_rect": [
          670.0,
          576.0,
          80.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "word"
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-20",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-27",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-32",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-40",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-40",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-40",
          1
         ],
         "destination": [
          "obj-43",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-43",
          0
         ],
         "destination": [
          "obj-44",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-40",
          2
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-46",
          0
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-voice",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      165.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p voice",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          602.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The source: lungs and vocal folds",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          136.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params"
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "newobj",
         "patching_rect": [
          435.0,
          136.0,
          120.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 15,
         "outlettype": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
         ],
         "text": "route f0 glide pressure breathiness tension fry roughness vibratoDepth vibratoRate drift voiced brightness gate bend",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          168.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "f0"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          166.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 50.0,
         "maximum": 1000.0
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          166.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend f0"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          168.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Hz, pitch"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          194.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "glide"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          192.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          192.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend glide"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          194.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "s, pitch glide time"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          220.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "pressure"
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          218.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -5.0,
         "maximum": 20.0
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          218.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend pressure"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          220.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "cmH2O, lungs (< 0 inhales)"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          246.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "breathiness"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          244.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          244.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend breathiness"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          246.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          272.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tension"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          270.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          270.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend tension"
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          272.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "vocal folds"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          298.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "fry"
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          296.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          296.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend fry"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          298.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "creak"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          324.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "roughness"
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          322.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          322.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend roughness"
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          324.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          350.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "vibratoDepth"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          348.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 200.0
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          348.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend vibratoDepth"
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          350.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "cents"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          376.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "vibratoRate"
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          374.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 12.0
        }
       },
       {
        "box": {
         "id": "obj-51",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          374.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend vibratoRate"
        }
       },
       {
        "box": {
         "id": "obj-52",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          376.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Hz"
        }
       },
       {
        "box": {
         "id": "obj-53",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          402.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "drift"
        }
       },
       {
        "box": {
         "id": "obj-54",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          400.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 50.0
        }
       },
       {
        "box": {
         "id": "obj-55",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          400.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend drift"
        }
       },
       {
        "box": {
         "id": "obj-56",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          402.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "cents, slow wander"
        }
       },
       {
        "box": {
         "id": "obj-57",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          428.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "voiced"
        }
       },
       {
        "box": {
         "id": "obj-58",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          426.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-59",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          426.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend voiced"
        }
       },
       {
        "box": {
         "id": "obj-60",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          428.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "0 whispers"
        }
       },
       {
        "box": {
         "id": "obj-61",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          454.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "brightness"
        }
       },
       {
        "box": {
         "id": "obj-62",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          452.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-63",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          452.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend brightness"
        }
       },
       {
        "box": {
         "id": "obj-64",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          454.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-65",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          480.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "gate"
        }
       },
       {
        "box": {
         "id": "obj-66",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          478.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-67",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          478.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend gate"
        }
       },
       {
        "box": {
         "id": "obj-68",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          480.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "breath on/off"
        }
       },
       {
        "box": {
         "id": "obj-69",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          506.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "bend"
        }
       },
       {
        "box": {
         "id": "obj-70",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          504.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -12.0,
         "maximum": 12.0
        }
       },
       {
        "box": {
         "id": "obj-71",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          504.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend bend"
        }
       },
       {
        "box": {
         "id": "obj-72",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          506.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "semitones"
        }
       },
       {
        "box": {
         "id": "obj-73",
         "maxclass": "comment",
         "patching_rect": [
          520.0,
          132.0,
          300.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Try",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-74",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          160.0,
          122.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vibratoDepth 60"
        }
       },
       {
        "box": {
         "id": "obj-75",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          186.0,
          114.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vibratoDepth 0"
        }
       },
       {
        "box": {
         "id": "obj-76",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          212.0,
          71.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "voiced 0"
        }
       },
       {
        "box": {
         "id": "obj-77",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          238.0,
          71.6,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "voiced 1"
        }
       },
       {
        "box": {
         "id": "obj-78",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          264.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "fry 0.8"
        }
       },
       {
        "box": {
         "id": "obj-79",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          290.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "fry 0"
        }
       },
       {
        "box": {
         "id": "obj-80",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          316.0,
          122.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "breathiness 0.7"
        }
       },
       {
        "box": {
         "id": "obj-81",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          342.0,
          129.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "breathiness 0.15"
        }
       },
       {
        "box": {
         "id": "obj-82",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          368.0,
          78.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "glide 0.3"
        }
       },
       {
        "box": {
         "id": "obj-83",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          394.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "f0 220"
        }
       },
       {
        "box": {
         "id": "obj-84",
         "maxclass": "message",
         "patching_rect": [
          520.0,
          420.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "f0 110"
        }
       },
       {
        "box": {
         "id": "obj-85",
         "maxclass": "comment",
         "patching_rect": [
          520.0,
          452.0,
          290.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "These stay set until you change them: reset and vowel move only the mouth."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-19",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-18",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          1
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-27",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          2
         ],
         "destination": [
          "obj-26",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          3
         ],
         "destination": [
          "obj-30",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-34",
          0
         ],
         "destination": [
          "obj-35",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          4
         ],
         "destination": [
          "obj-34",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-39",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          5
         ],
         "destination": [
          "obj-38",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-42",
          0
         ],
         "destination": [
          "obj-43",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-43",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          6
         ],
         "destination": [
          "obj-42",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-46",
          0
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-47",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          7
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-50",
          0
         ],
         "destination": [
          "obj-51",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-51",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          8
         ],
         "destination": [
          "obj-50",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-54",
          0
         ],
         "destination": [
          "obj-55",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-55",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          9
         ],
         "destination": [
          "obj-54",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-58",
          0
         ],
         "destination": [
          "obj-59",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-59",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          10
         ],
         "destination": [
          "obj-58",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-62",
          0
         ],
         "destination": [
          "obj-63",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-63",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          11
         ],
         "destination": [
          "obj-62",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-66",
          0
         ],
         "destination": [
          "obj-67",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-67",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          12
         ],
         "destination": [
          "obj-66",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-70",
          0
         ],
         "destination": [
          "obj-71",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-71",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          13
         ],
         "destination": [
          "obj-70",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-16",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-74",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-75",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-76",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-77",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-78",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-79",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-80",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-81",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-82",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-83",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-84",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-mouth",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      190.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p mouth",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          622.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          500.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The articulators (targets; each glides there at its own speed)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          136.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params"
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "newobj",
         "patching_rect": [
          435.0,
          136.0,
          120.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 18,
         "outlettype": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
         ],
         "text": "route jaw tbX tbY ttX ttY ttCurl root lipAp lipProt lipWidth labiodental velum larynx epilarynx ventricular lateral dorsum",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          168.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "jaw"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          166.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -0.1,
         "maximum": 2.6
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          166.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend jaw"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          168.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "cm open"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          194.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tbX"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          192.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 1.0,
         "maximum": 4.8
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          192.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend tbX"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          194.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue body, cm"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          220.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tbY"
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          218.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 4.8,
         "maximum": 9.2
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          218.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend tbY"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          220.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue body, cm"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          246.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "ttX"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          244.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 3.5,
         "maximum": 8.0
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          244.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend ttX"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          246.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue tip, cm"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          272.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "ttY"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          270.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 5.0,
         "maximum": 10.8
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          270.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend ttY"
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          272.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue tip, cm"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          298.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "ttCurl"
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          296.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          296.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend ttCurl"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          298.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "retroflex"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          324.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "root"
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          322.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -1.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          322.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend root"
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          324.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue root"
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          350.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lipAp"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          348.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -0.4,
         "maximum": 2.4
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          348.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lipAp"
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          350.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lip opening"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          376.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lipProt"
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          374.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -0.2,
         "maximum": 1.5
        }
       },
       {
        "box": {
         "id": "obj-51",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          374.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lipProt"
        }
       },
       {
        "box": {
         "id": "obj-52",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          376.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "rounding"
        }
       },
       {
        "box": {
         "id": "obj-53",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          402.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lipWidth"
        }
       },
       {
        "box": {
         "id": "obj-54",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          400.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-55",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          400.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lipWidth"
        }
       },
       {
        "box": {
         "id": "obj-56",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          402.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "spread"
        }
       },
       {
        "box": {
         "id": "obj-57",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          428.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "labiodental"
        }
       },
       {
        "box": {
         "id": "obj-58",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          426.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-59",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          426.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend labiodental"
        }
       },
       {
        "box": {
         "id": "obj-60",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          428.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lip to teeth"
        }
       },
       {
        "box": {
         "id": "obj-61",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          454.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "velum"
        }
       },
       {
        "box": {
         "id": "obj-62",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          452.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -0.25,
         "maximum": 1.4
        }
       },
       {
        "box": {
         "id": "obj-63",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          452.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend velum"
        }
       },
       {
        "box": {
         "id": "obj-64",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          454.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "soft palate: > 0 nasal"
        }
       },
       {
        "box": {
         "id": "obj-65",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          480.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "larynx"
        }
       },
       {
        "box": {
         "id": "obj-66",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          478.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": -1.6,
         "maximum": 1.6
        }
       },
       {
        "box": {
         "id": "obj-67",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          478.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend larynx"
        }
       },
       {
        "box": {
         "id": "obj-68",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          480.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "height"
        }
       },
       {
        "box": {
         "id": "obj-69",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          506.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "epilarynx"
        }
       },
       {
        "box": {
         "id": "obj-70",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          504.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-71",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          504.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend epilarynx"
        }
       },
       {
        "box": {
         "id": "obj-72",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          506.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "twang"
        }
       },
       {
        "box": {
         "id": "obj-73",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          532.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "ventricular"
        }
       },
       {
        "box": {
         "id": "obj-74",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          530.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-75",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          530.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend ventricular"
        }
       },
       {
        "box": {
         "id": "obj-76",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          532.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "false folds"
        }
       },
       {
        "box": {
         "id": "obj-77",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          558.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "lateral"
        }
       },
       {
        "box": {
         "id": "obj-78",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          556.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-79",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          556.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lateral"
        }
       },
       {
        "box": {
         "id": "obj-80",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          558.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "l-like"
        }
       },
       {
        "box": {
         "id": "obj-81",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          584.0,
          90.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "dorsum"
        }
       },
       {
        "box": {
         "id": "obj-82",
         "maxclass": "flonum",
         "patching_rect": [
          107.0,
          582.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6,
         "minimum": 0.0,
         "maximum": 1.0
        }
       },
       {
        "box": {
         "id": "obj-83",
         "maxclass": "newobj",
         "patching_rect": [
          175.0,
          582.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend dorsum"
        }
       },
       {
        "box": {
         "id": "obj-84",
         "maxclass": "comment",
         "patching_rect": [
          311.0,
          584.0,
          150.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-85",
         "maxclass": "comment",
         "patching_rect": [
          500.0,
          162.0,
          300.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Vowels",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-86",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel a"
        }
       },
       {
        "box": {
         "id": "obj-87",
         "maxclass": "message",
         "patching_rect": [
          552.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel e"
        }
       },
       {
        "box": {
         "id": "obj-88",
         "maxclass": "message",
         "patching_rect": [
          604.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel i"
        }
       },
       {
        "box": {
         "id": "obj-89",
         "maxclass": "message",
         "patching_rect": [
          656.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel o"
        }
       },
       {
        "box": {
         "id": "obj-90",
         "maxclass": "message",
         "patching_rect": [
          708.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel u"
        }
       },
       {
        "box": {
         "id": "obj-91",
         "maxclass": "message",
         "patching_rect": [
          760.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel y"
        }
       },
       {
        "box": {
         "id": "obj-92",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel æ"
        }
       },
       {
        "box": {
         "id": "obj-93",
         "maxclass": "message",
         "patching_rect": [
          552.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ø"
        }
       },
       {
        "box": {
         "id": "obj-94",
         "maxclass": "message",
         "patching_rect": [
          604.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel œ"
        }
       },
       {
        "box": {
         "id": "obj-95",
         "maxclass": "message",
         "patching_rect": [
          656.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɐ"
        }
       },
       {
        "box": {
         "id": "obj-96",
         "maxclass": "message",
         "patching_rect": [
          708.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɑ"
        }
       },
       {
        "box": {
         "id": "obj-97",
         "maxclass": "message",
         "patching_rect": [
          760.0,
          214.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɒ"
        }
       },
       {
        "box": {
         "id": "obj-98",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɔ"
        }
       },
       {
        "box": {
         "id": "obj-99",
         "maxclass": "message",
         "patching_rect": [
          552.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ə"
        }
       },
       {
        "box": {
         "id": "obj-100",
         "maxclass": "message",
         "patching_rect": [
          604.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɛ"
        }
       },
       {
        "box": {
         "id": "obj-101",
         "maxclass": "message",
         "patching_rect": [
          656.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɝ"
        }
       },
       {
        "box": {
         "id": "obj-102",
         "maxclass": "message",
         "patching_rect": [
          708.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɤ"
        }
       },
       {
        "box": {
         "id": "obj-103",
         "maxclass": "message",
         "patching_rect": [
          760.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɨ"
        }
       },
       {
        "box": {
         "id": "obj-104",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          266.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɪ"
        }
       },
       {
        "box": {
         "id": "obj-105",
         "maxclass": "message",
         "patching_rect": [
          552.0,
          266.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ɯ"
        }
       },
       {
        "box": {
         "id": "obj-106",
         "maxclass": "message",
         "patching_rect": [
          604.0,
          266.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ʊ"
        }
       },
       {
        "box": {
         "id": "obj-107",
         "maxclass": "message",
         "patching_rect": [
          656.0,
          266.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowel ʌ"
        }
       },
       {
        "box": {
         "id": "obj-108",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          298.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "vowels"
        }
       },
       {
        "box": {
         "id": "obj-109",
         "maxclass": "comment",
         "patching_rect": [
          560.0,
          300.0,
          200.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "post them all"
        }
       },
       {
        "box": {
         "id": "obj-110",
         "maxclass": "message",
         "patching_rect": [
          500.0,
          332.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "reset"
        }
       },
       {
        "box": {
         "id": "obj-111",
         "maxclass": "comment",
         "patching_rect": [
          550.0,
          334.0,
          250.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "the mouth to rest (also: neutral)"
        }
       },
       {
        "box": {
         "id": "obj-112",
         "maxclass": "toggle",
         "patching_rect": [
          500.0,
          366.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-113",
         "maxclass": "newobj",
         "patching_rect": [
          530.0,
          366.0,
          117.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend tipFree"
        }
       },
       {
        "box": {
         "id": "obj-114",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          368.0,
          180.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tip follows the tongue"
        }
       },
       {
        "box": {
         "id": "obj-115",
         "maxclass": "toggle",
         "patching_rect": [
          500.0,
          398.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-116",
         "maxclass": "newobj",
         "patching_rect": [
          530.0,
          398.0,
          131.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend autoreset"
        }
       },
       {
        "box": {
         "id": "obj-117",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          400.0,
          180.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "@autoreset"
        }
       },
       {
        "box": {
         "id": "obj-118",
         "maxclass": "newobj",
         "patching_rect": [
          740.0,
          332.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "loadbang"
        }
       },
       {
        "box": {
         "id": "obj-119",
         "maxclass": "message",
         "patching_rect": [
          740.0,
          360.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "set 1"
        }
       },
       {
        "box": {
         "id": "obj-120",
         "maxclass": "comment",
         "patching_rect": [
          500.0,
          430.0,
          320.0,
          64.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "@autoreset 1 (default): a vowel puts the whole mouth to rest first, then sets its shape. 0: a vowel moves only what it sets, so a dragged soft palate stays open."
        }
       },
       {
        "box": {
         "id": "obj-121",
         "maxclass": "comment",
         "patching_rect": [
          500.0,
          502.0,
          320.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The number boxes follow the third outlet, so vowels and drags move them too."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-19",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-18",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          1
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-27",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          2
         ],
         "destination": [
          "obj-26",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          3
         ],
         "destination": [
          "obj-30",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-34",
          0
         ],
         "destination": [
          "obj-35",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          4
         ],
         "destination": [
          "obj-34",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-39",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          5
         ],
         "destination": [
          "obj-38",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-42",
          0
         ],
         "destination": [
          "obj-43",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-43",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          6
         ],
         "destination": [
          "obj-42",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-46",
          0
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-47",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          7
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-50",
          0
         ],
         "destination": [
          "obj-51",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-51",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          8
         ],
         "destination": [
          "obj-50",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-54",
          0
         ],
         "destination": [
          "obj-55",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-55",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          9
         ],
         "destination": [
          "obj-54",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-58",
          0
         ],
         "destination": [
          "obj-59",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-59",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          10
         ],
         "destination": [
          "obj-58",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-62",
          0
         ],
         "destination": [
          "obj-63",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-63",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          11
         ],
         "destination": [
          "obj-62",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-66",
          0
         ],
         "destination": [
          "obj-67",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-67",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          12
         ],
         "destination": [
          "obj-66",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-70",
          0
         ],
         "destination": [
          "obj-71",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-71",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          13
         ],
         "destination": [
          "obj-70",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-74",
          0
         ],
         "destination": [
          "obj-75",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-75",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          14
         ],
         "destination": [
          "obj-74",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-78",
          0
         ],
         "destination": [
          "obj-79",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-79",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          15
         ],
         "destination": [
          "obj-78",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-82",
          0
         ],
         "destination": [
          "obj-83",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-83",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          16
         ],
         "destination": [
          "obj-82",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-16",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-86",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-87",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-88",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-89",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-90",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-91",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-92",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-93",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-94",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-95",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-96",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-97",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-98",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-99",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-100",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-101",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-102",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-103",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-104",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-105",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-106",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-107",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-108",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-110",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-112",
          0
         ],
         "destination": [
          "obj-113",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-113",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-115",
          0
         ],
         "destination": [
          "obj-116",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-116",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-118",
          0
         ],
         "destination": [
          "obj-119",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-119",
          0
         ],
         "destination": [
          "obj-112",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-119",
          0
         ],
         "destination": [
          "obj-115",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-video",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      215.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p video",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          330.0,
          272.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Draw the head: each bang draws a frame",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "toggle",
         "patching_rect": [
          15.0,
          160.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          192.0,
          73.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "qmetro 33"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "comment",
         "patching_rect": [
          45.0,
          161.0,
          200.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "on: 30 frames a second"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          242.0,
          81.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---video"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          272.0,
          300.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "jit_matrix",
          ""
         ],
         "text": "jit.window chimera @size 640 480 @idlemouse 1"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "message",
         "patching_rect": [
          110.0,
          242.0,
          64.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "getsize"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "newobj",
         "patching_rect": [
          180.0,
          242.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "loadbang"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          304.0,
          400.0,
          66.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "jit.window's right outlet back into chimera~ lets you drag the handles: the tongue, its tip, the jaw, the lips (shift-drag spreads them), the soft palate and the larynx. getsize tells chimera~ the window's size, so the mouse lands right when the window is resized."
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          382.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Size of the matrix",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          408.0,
          93.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "dim 640 480"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "message",
         "patching_rect": [
          115.0,
          408.0,
          100.4,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "dim 1280 960"
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "message",
         "patching_rect": [
          215.0,
          408.0,
          93.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "dim 320 240"
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          436.0,
          360.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "about 5 ms a frame at 640×480 with everything on"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          480.0,
          132.0,
          330.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "What it draws (attributes)",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "newobj",
         "patching_rect": [
          730.0,
          160.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "loadbang"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "message",
         "patching_rect": [
          730.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "set 1"
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "message",
         "patching_rect": [
          780.0,
          188.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "set 0"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          162.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          162.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend handles"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          164.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "drag points"
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          190.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          190.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend renderparams"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          192.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "formants, numbers"
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          218.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          218.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend rendertext"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          220.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "words at the lips"
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          246.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          246.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend particles"
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          248.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "airflow"
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          274.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          274.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend turbulence"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          276.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "noise sources"
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          302.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          302.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend trails"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          304.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "motion echoes"
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          330.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-51",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          330.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend gaze"
        }
       },
       {
        "box": {
         "id": "obj-52",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          332.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "eyes follow"
        }
       },
       {
        "box": {
         "id": "obj-53",
         "maxclass": "toggle",
         "patching_rect": [
          480.0,
          358.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-54",
         "maxclass": "newobj",
         "patching_rect": [
          510.0,
          358.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend expression"
        }
       },
       {
        "box": {
         "id": "obj-55",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          360.0,
          85.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "face moves"
        }
       },
       {
        "box": {
         "id": "obj-56",
         "maxclass": "comment",
         "patching_rect": [
          480.0,
          392.0,
          330.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Each is also an attribute of the object: [chimera~ @renderparams 1 @gaze 0]."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-16",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-19",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          1
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-20",
          0
         ],
         "destination": [
          "obj-19",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-21",
          0
         ],
         "destination": [
          "obj-20",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-25",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          0
         ],
         "destination": [
          "obj-30",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-32",
          0
         ],
         "destination": [
          "obj-33",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-33",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-32",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-36",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-36",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-35",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-39",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-39",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-38",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          0
         ],
         "destination": [
          "obj-42",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-42",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-44",
          0
         ],
         "destination": [
          "obj-45",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-45",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-44",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-47",
          0
         ],
         "destination": [
          "obj-48",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-48",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-50",
          0
         ],
         "destination": [
          "obj-51",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-51",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-50",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-53",
          0
         ],
         "destination": [
          "obj-54",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-54",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-53",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-laser",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      240.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p laser",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          602.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Vector strokes for a laser projector",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          156.0,
          410.0,
          50.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Each bang (video tab) also gives the frame's strokes: points in -1..1, y up, with colour, brightness and width, layer by layer. Turn the video on to see them flow."
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "newobj",
         "patching_rect": [
          330.0,
          212.0,
          66.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "loadbang"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "message",
         "patching_rect": [
          330.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "set 1"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "message",
         "patching_rect": [
          380.0,
          240.0,
          50.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "set 0"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "toggle",
         "patching_rect": [
          15.0,
          214.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "newobj",
         "patching_rect": [
          45.0,
          214.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserout"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          180.0,
          216.0,
          150.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "a dictionary out of the fourth outlet"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "toggle",
         "patching_rect": [
          15.0,
          254.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "newobj",
         "patching_rect": [
          45.0,
          254.0,
          130.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lasersend"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "comment",
         "patching_rect": [
          180.0,
          256.0,
          150.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "JSON to the host and port below"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          297.0,
          150.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "laserhost 127.0.0.1"
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          323.0,
          150.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "laserport 9000"
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          349.0,
          150.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "laserproto udp"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          375.0,
          150.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "laserproto tcp"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "comment",
         "patching_rect": [
          175.0,
          299.0,
          250.0,
          120.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "UDP: one datagram a frame (65507 bytes at most: about 30 KB with the default layers, 120 KB with all of them). TCP: each frame on its own line. Sending runs on its own thread and drops a frame rather than wait."
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          132.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Layers for the laser",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          162.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          162.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserhead"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          164.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "skull, face, neck, walls, teeth"
        }
       },
       {
        "box": {
         "id": "obj-34",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          188.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-35",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          188.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lasermouth"
        }
       },
       {
        "box": {
         "id": "obj-36",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          190.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue, jaw, lips, soft palate"
        }
       },
       {
        "box": {
         "id": "obj-37",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          214.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-38",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          214.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lasertext"
        }
       },
       {
        "box": {
         "id": "obj-39",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          216.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "words at the lips"
        }
       },
       {
        "box": {
         "id": "obj-40",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          240.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-41",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          240.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserairway"
        }
       },
       {
        "box": {
         "id": "obj-42",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          242.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "airway cross-sections"
        }
       },
       {
        "box": {
         "id": "obj-43",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          266.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-44",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          266.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserfibres"
        }
       },
       {
        "box": {
         "id": "obj-45",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          268.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "tongue fibres"
        }
       },
       {
        "box": {
         "id": "obj-46",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          292.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-47",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          292.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserhandles"
        }
       },
       {
        "box": {
         "id": "obj-48",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          294.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "drag handles"
        }
       },
       {
        "box": {
         "id": "obj-49",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          318.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-50",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          318.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserreadouts"
        }
       },
       {
        "box": {
         "id": "obj-51",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          320.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "formants, numbers"
        }
       },
       {
        "box": {
         "id": "obj-52",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          344.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-53",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          344.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend lasertrails"
        }
       },
       {
        "box": {
         "id": "obj-54",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          346.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "afterglow"
        }
       },
       {
        "box": {
         "id": "obj-55",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          370.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-56",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          370.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserparticles"
        }
       },
       {
        "box": {
         "id": "obj-57",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          372.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "airflow streaks"
        }
       },
       {
        "box": {
         "id": "obj-58",
         "maxclass": "toggle",
         "patching_rect": [
          470.0,
          396.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-59",
         "maxclass": "newobj",
         "patching_rect": [
          500.0,
          396.0,
          140.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend laserturbulence"
        }
       },
       {
        "box": {
         "id": "obj-60",
         "maxclass": "comment",
         "patching_rect": [
          645.0,
          398.0,
          170.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "sparks (points)"
        }
       },
       {
        "box": {
         "id": "obj-61",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          428.0,
          340.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A layer can go to the laser while hidden on screen, and the other way round."
        }
       },
       {
        "box": {
         "id": "obj-62",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          432.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "The frame, as Max sees it",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-63",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          458.0,
          81.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---laser"
        }
       },
       {
        "box": {
         "id": "obj-64",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          488.0,
          170.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          ""
         ],
         "text": "dict.unpack frame: time:"
        }
       },
       {
        "box": {
         "id": "obj-65",
         "maxclass": "number",
         "patching_rect": [
          15.0,
          518.0,
          60.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-66",
         "maxclass": "flonum",
         "patching_rect": [
          90.0,
          518.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6
        }
       },
       {
        "box": {
         "id": "obj-67",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          520.0,
          120.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "frame, time (s)"
        }
       },
       {
        "box": {
         "id": "obj-68",
         "maxclass": "dict.view",
         "patching_rect": [
          470.0,
          472.0,
          340.0,
          200.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": []
        }
       },
       {
        "box": {
         "id": "obj-69",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          550.0,
          400.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Each stroke: layer, color [r g b], alpha, width, points [[x y] ...]. dict.serialize turns the dictionary back into JSON text."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-17",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-18",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-20",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-20",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-19",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-22",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-25",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-28",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-32",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-32",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-34",
          0
         ],
         "destination": [
          "obj-35",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-35",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-34",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-37",
          0
         ],
         "destination": [
          "obj-38",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-38",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-37",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-40",
          0
         ],
         "destination": [
          "obj-41",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-41",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-40",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-43",
          0
         ],
         "destination": [
          "obj-44",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-44",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-43",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-46",
          0
         ],
         "destination": [
          "obj-47",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-47",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-46",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-49",
          0
         ],
         "destination": [
          "obj-50",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-50",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-49",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-52",
          0
         ],
         "destination": [
          "obj-53",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-53",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-52",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-55",
          0
         ],
         "destination": [
          "obj-56",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-56",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-55",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-58",
          0
         ],
         "destination": [
          "obj-59",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-59",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-58",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-63",
          0
         ],
         "destination": [
          "obj-64",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-64",
          0
         ],
         "destination": [
          "obj-65",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-64",
          1
         ],
         "destination": [
          "obj-66",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-63",
          0
         ],
         "destination": [
          "obj-68",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-beats",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      265.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p beats",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          332.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Beatbox sounds: beat <id> [accent]",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat B"
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "message",
         "patching_rect": [
          85.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat t"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "message",
         "patching_rect": [
          155.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat tss"
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "message",
         "patching_rect": [
          225.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat Pf"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "message",
         "patching_rect": [
          295.0,
          160.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat K"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          188.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat ^K"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "message",
         "patching_rect": [
          85.0,
          188.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat !"
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "message",
         "patching_rect": [
          155.0,
          188.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat P!"
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "message",
         "patching_rect": [
          225.0,
          188.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat kch"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "message",
         "patching_rect": [
          295.0,
          188.0,
          62.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat m"
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          232.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A pattern",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "toggle",
         "patching_rect": [
          15.0,
          258.0,
          22.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "int"
         ],
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "newobj",
         "patching_rect": [
          45.0,
          258.0,
          73.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "metro 150"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "newobj",
         "patching_rect": [
          45.0,
          288.0,
          88.2,
          22.0
         ],
         "numinlets": 3,
         "numoutlets": 4,
         "outlettype": [
          "",
          "",
          "",
          ""
         ],
         "text": "counter 0 7"
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "newobj",
         "patching_rect": [
          130.0,
          288.0,
          109.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 5,
         "outlettype": [
          "",
          "",
          "",
          "",
          ""
         ],
         "text": "select 0 2 4 6"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "message",
         "patching_rect": [
          130.0,
          318.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat B"
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "message",
         "patching_rect": [
          190.0,
          318.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat t"
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "message",
         "patching_rect": [
          250.0,
          318.0,
          57.2,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "beat K"
        }
       },
       {
        "box": {
         "id": "obj-33",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          367.0,
          400.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Turn on audio in the basic tab. A beat plays over whatever the voice is doing; stop ends it."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-15",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-17",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-18",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-20",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-21",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-22",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-26",
          0
         ],
         "destination": [
          "obj-27",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-27",
          0
         ],
         "destination": [
          "obj-28",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-28",
          0
         ],
         "destination": [
          "obj-29",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          0
         ],
         "destination": [
          "obj-30",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          1
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          2
         ],
         "destination": [
          "obj-32",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          3
         ],
         "destination": [
          "obj-31",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-30",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-31",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-32",
          0
         ],
         "destination": [
          "obj-13",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "tab-outlet",
     "maxclass": "newobj",
     "patching_rect": [
      10.0,
      290.0,
      80.0,
      22.0
     ],
     "numinlets": 0,
     "numoutlets": 0,
     "text": "p outlet",
     "patcher": {
      "fileversion": 1,
      "appversion": {
       "major": 9,
       "minor": 0,
       "revision": 0,
       "architecture": "x64",
       "modernui": 1
      },
      "classnamespace": "box",
      "rect": [
       0.0,
       26.0,
       840,
       660
      ],
      "gridsize": [
       15.0,
       15.0
      ],
      "default_fontsize": 12.0,
      "showontab": 1,
      "boxes": [
       {
        "box": {
         "id": "obj-1",
         "maxclass": "panel",
         "patching_rect": [
          0.0,
          0.0,
          840.0,
          118.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "border": 0,
         "rounded": 0,
         "background": 1
        }
       },
       {
        "box": {
         "id": "obj-2",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          8.0,
          200.0,
          40.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 30.0,
         "fontface": 1,
         "textcolor": [
          0.42,
          0.82,
          1.0,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-3",
         "maxclass": "comment",
         "patching_rect": [
          160.0,
          14.0,
          560.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "v0.1 beta  ·  a physical-modeling voice, with a 2D head for Jitter",
         "fontsize": 14.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-4",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          46.0,
          812.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "A physical-modeling voice: a simulated airway (lungs, vocal folds, tongue, lips, nose) that speaks, sings and holds vowels in real time. Outlets: sound, the 2D head (Jitter), parameter changes, and vector strokes for a laser.",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-5",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          84.0,
          66.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "chimera~",
         "fontsize": 12.0,
         "fontface": 1,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-6",
         "maxclass": "textbutton",
         "patching_rect": [
          78.0,
          84.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/esinger3141/chimera-for-max",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-7",
         "maxclass": "newobj",
         "patching_rect": [
          78.0,
          84.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-8",
         "maxclass": "message",
         "patching_rect": [
          78.0,
          84.0,
          482.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/esinger3141/chimera-for-max",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-9",
         "maxclass": "comment",
         "patching_rect": [
          14.0,
          100.0,
          340.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Ported by Eric Singer from CHIMERA by Jameson Hodge",
         "fontsize": 12.0,
         "textcolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ]
        }
       },
       {
        "box": {
         "id": "obj-10",
         "maxclass": "textbutton",
         "patching_rect": [
          345.0,
          100.0,
          330.0,
          18.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          "int"
         ],
         "text": "https://github.com/jamesondh/chimera-vocal-synth",
         "fontsize": 12.0,
         "bgcolor": [
          0.075,
          0.09,
          0.125,
          1.0
         ],
         "bgovercolor": [
          0.12,
          0.15,
          0.21,
          1.0
         ],
         "textcolor": [
          0.55,
          0.78,
          1.0,
          1.0
         ],
         "textovercolor": [
          0.94,
          0.95,
          0.97,
          1.0
         ],
         "border": 0,
         "rounded": 0.0,
         "align": 0,
         "parameter_enable": 0
        }
       },
       {
        "box": {
         "id": "obj-11",
         "maxclass": "newobj",
         "patching_rect": [
          345.0,
          100.0,
          30.6,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          "bang"
         ],
         "text": "t b",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-12",
         "maxclass": "message",
         "patching_rect": [
          345.0,
          100.0,
          496.40000000000003,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ";max launchbrowser https://github.com/jamesondh/chimera-vocal-synth",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-13",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          132.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Every parameter that changes, from the third outlet",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-14",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          160.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params"
        }
       },
       {
        "box": {
         "id": "obj-15",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          192.0,
          153.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "print chimera-params"
        }
       },
       {
        "box": {
         "id": "obj-16",
         "maxclass": "newobj",
         "patching_rect": [
          160.0,
          192.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "prepend set"
        }
       },
       {
        "box": {
         "id": "obj-17",
         "maxclass": "message",
         "patching_rect": [
          160.0,
          224.0,
          260.0,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": ""
        }
       },
       {
        "box": {
         "id": "obj-18",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          292.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-19",
         "maxclass": "message",
         "patching_rect": [
          15.0,
          262.0,
          42.8,
          22.0
         ],
         "numinlets": 2,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "dump"
        }
       },
       {
        "box": {
         "id": "obj-20",
         "maxclass": "comment",
         "patching_rect": [
          60.0,
          264.0,
          300.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "send them all (the Max window lists them)"
        }
       },
       {
        "box": {
         "id": "obj-21",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          324.0,
          400.0,
          66.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "<name> <value>, from messages, vowels, notes, bodies (body <female> <child>, and the new f0), drags and speech (speaking, word). Only real changes are sent, like vst~'s parameter outlet. Articulators gliding to their targets and beats are not reported."
        }
       },
       {
        "box": {
         "id": "obj-22",
         "maxclass": "comment",
         "patching_rect": [
          15.0,
          402.0,
          400.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Pick out one",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-23",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          428.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 3,
         "outlettype": [
          "",
          "",
          ""
         ],
         "text": "route jaw f0"
        }
       },
       {
        "box": {
         "id": "obj-24",
         "maxclass": "newobj",
         "patching_rect": [
          15.0,
          398.0,
          88.2,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "r ---params",
         "hidden": 1
        }
       },
       {
        "box": {
         "id": "obj-25",
         "maxclass": "flonum",
         "patching_rect": [
          15.0,
          458.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6
        }
       },
       {
        "box": {
         "id": "obj-26",
         "maxclass": "flonum",
         "patching_rect": [
          90.0,
          458.0,
          62.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 2,
         "outlettype": [
          "",
          "bang"
         ],
         "parameter_enable": 0,
         "format": 6
        }
       },
       {
        "box": {
         "id": "obj-27",
         "maxclass": "comment",
         "patching_rect": [
          165.0,
          460.0,
          260.0,
          20.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "jaw, f0: drag the jaw in the window"
        }
       },
       {
        "box": {
         "id": "obj-28",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          132.0,
          340.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "From other programs: OSC",
         "fontface": 1,
         "fontsize": 14.0
        }
       },
       {
        "box": {
         "id": "obj-29",
         "maxclass": "newobj",
         "patching_rect": [
          470.0,
          160.0,
          117.0,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "udpreceive 7400"
        }
       },
       {
        "box": {
         "id": "obj-30",
         "maxclass": "newobj",
         "patching_rect": [
          470.0,
          192.0,
          95.4,
          22.0
         ],
         "numinlets": 1,
         "numoutlets": 1,
         "outlettype": [
          ""
         ],
         "text": "s ---chimera"
        }
       },
       {
        "box": {
         "id": "obj-31",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          224.0,
          340.0,
          82.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Send OSC to localhost port 7400. The last part of the address is the message: /chimera/jaw 1.2, /chimera/vowel a, /chimera/speak \"hello there\", /chimera/gate 1. Any message in these tabs works."
        }
       },
       {
        "box": {
         "id": "obj-32",
         "maxclass": "comment",
         "patching_rect": [
          470.0,
          317.0,
          340.0,
          36.0
         ],
         "numinlets": 1,
         "numoutlets": 0,
         "outlettype": [],
         "text": "Every message: send help to chimera~ (basic tab), and read the Max window."
        }
       }
      ],
      "lines": [
       {
        "patchline": {
         "source": [
          "obj-6",
          0
         ],
         "destination": [
          "obj-7",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-7",
          0
         ],
         "destination": [
          "obj-8",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-10",
          0
         ],
         "destination": [
          "obj-11",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-11",
          0
         ],
         "destination": [
          "obj-12",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-14",
          0
         ],
         "destination": [
          "obj-15",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-14",
          0
         ],
         "destination": [
          "obj-16",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-16",
          0
         ],
         "destination": [
          "obj-17",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-19",
          0
         ],
         "destination": [
          "obj-18",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-24",
          0
         ],
         "destination": [
          "obj-23",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          0
         ],
         "destination": [
          "obj-25",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-23",
          1
         ],
         "destination": [
          "obj-26",
          0
         ],
         "hidden": 1
        }
       },
       {
        "patchline": {
         "source": [
          "obj-29",
          0
         ],
         "destination": [
          "obj-30",
          0
         ],
         "hidden": 1
        }
       }
      ]
     }
    }
   },
   {
    "box": {
     "id": "obj-1",
     "maxclass": "newobj",
     "patching_rect": [
      200.0,
      300.0,
      196.20000000000002,
      22.0
     ],
     "numinlets": 1,
     "numoutlets": 0,
     "outlettype": [],
     "text": "js helpstarter.js chimera~"
    }
   }
  ],
  "lines": [],
  "showrootpatcherontab": 0
 }
}