"""BASS TRUMPET: lacquered brass lying on its side, bell to the right. The bell tube (tube 0) tapers from the flare
(the flare's rim bands are tubes 1-5) back to the valves; the long wraps (6, 8) and slides (9, 10) loop behind; the
mouthpipe (17) runs from the silver mouthpiece (15, 16) on the left; four piston valves (casings 18/23/28/33, silver caps
19/24/29/34, buttons 20/25/30/35, valve slides 21/26/31/36), silver braces and rods, a wooden thumb ring (46).
The fighter colour is a blazing orange red."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'BASS TRUMPET'
COL = (255.0, 72.0, 0.0); DARK = (150.0, 40.0, 0.0)
FIRE = (255.0, 72.0, 0.0); FIRE_D = (176.0, 40.0, 8.0); FIRE_L = (255.0, 150.0, 80.0); EMBER = (255.0, 200.0, 90.0)
RED = (200.0, 24.0, 24.0); CRIMSON = (130.0, 14.0, 20.0)
BRASS = (230.0, 166.0, 78.0); BRASS_L = (240.0, 196.0, 110.0); SILVER = (212.0, 214.0, 224.0); NICKEL = (178.0, 182.0, 196.0)
BLACK = (24.0, 22.0, 26.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0); GUNMETAL = (70.0, 74.0, 84.0)
COPPER = (196.0, 106.0, 60.0); STEEL = (60.0, 90.0, 140.0)
_m = load(NAME); _F = _m['faces']
BELL = [0]; FLARE = [1, 2, 3, 4, 5]; RIM = [1, 2]
WRAP = [6, 8]; SLIDES = [9, 10]; MOUTHPIPE = [17]; LEAD = [11, 12, 13, 7]
MOUTHPIECE = [15, 16]
CASINGS = [18, 23, 28, 33]; CAPS = [19, 24, 29, 34]; BUTTONS = [20, 25, 30, 35]; VSLIDES = [21, 26, 31, 36]
RODS = [22, 27, 32, 37, 38, 39, 40, 41, 42, 43, 44, 45, 14]
THUMB = [46]
TUBING = BELL + FLARE + WRAP + SLIDES + MOUTHPIPE + [12, 13, 7] + CASINGS + VSLIDES
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
RIM_FACES = list(range(208, 241))


def job(): return Job(NAME)


def en(col, c, hi=None):
    if c.lit > 0.88: t = hi or (mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def tubes(j, sel, col, ds=0.025, nk=1):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, ds=ds, nk=nk)


def faces(j, idx, col):
    for i in idx:
        r = col(CENTRE[i], i) if callable(col) else col
        if r is None: continue
        lit = float(np.array(_F[i]['n']) @ GLOSS)
        k = 1.12 if lit > 0.88 else 1.0 if lit > 0.3 else 0.86 if lit > -0.2 else 0.68
        j.face(i, shade(r, k), emit=True, spec=0.0)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
