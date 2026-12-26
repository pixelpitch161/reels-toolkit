"""BARITONE HORN: upright, the bell (tube 0, flare bands 1-5 lighter wine) rising on the right; the long bow loop (6)
and slides (23, 24, 27, 28, 31, 34 with silver ferrules) wrap behind; three valves (casings 8/13/18, bottom caps
9/14/19, silver top caps 10/15/20, pearl buttons 12/17/22), the silver mouthpiece (36) out to the right. The whole model
is painted wine like its fighter colour, so designs bring brass or silver back. Loose faces: (138,26,90) bell inside /
rim, (172,54,118), silver braces."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'BARITONE HORN'
COL = (100.0, 8.0, 64.0); DARK = (60.0, 4.0, 38.0)
WINE = (132.0, 14.0, 84.0); WINE_D = (84.0, 6.0, 52.0); WINE_L = (196.0, 80.0, 136.0); BERRY = (170.0, 20.0, 100.0)
BRASS = (230.0, 170.0, 72.0); BRASS_L = (244.0, 202.0, 110.0); SILVER = (214.0, 218.0, 228.0); NICKEL = (178.0, 182.0, 196.0)
GOLD = (236.0, 190.0, 80.0); ROSE = (226.0, 150.0, 128.0); COPPER = (196.0, 106.0, 60.0)
BLACK = (24.0, 22.0, 26.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0); PEARL = (246.0, 240.0, 226.0)
GUNMETAL = (70.0, 74.0, 84.0); NAVY = (30.0, 40.0, 76.0)
_m = load(NAME); _F = _m['faces']; _T = find_tubes(_m)
BELL = [0]; FLARE = [1, 2, 3, 4, 5]; RIM = [1, 2, 3]; BOW = [6]
CASINGS = [8, 13, 18]; BOTTOMS = [9, 14, 19]; CAPS = [10, 15, 20]; STEMS = [11, 16, 21]; BUTTONS = [12, 17, 22]
SLIDES = [7, 23, 24, 27, 28, 31, 34]; FERRULES = [25, 26, 29, 30, 32, 33]; MOUTHPIECE = [36]; ROD = [37]
TUBING = BELL + FLARE + BOW + SLIDES + CASINGS
_cov = set()
for _t in _T: _cov |= set(range(_t.i0, _t.i1))
LOOSE = [i for i in range(len(_F)) if i not in _cov]
def _by(rgb): return [i for i in LOOSE if tuple(int(v) for v in _F[i]['rgb']) == rgb]
INSIDE = _by((138, 26, 90)); MID = _by((172, 54, 118)) + _by((100, 8, 64)) + _by((30, 4, 20)) + _by((52, 4, 34))
BRACES = _by((214, 218, 228)) + _by((150, 154, 166))
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}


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
