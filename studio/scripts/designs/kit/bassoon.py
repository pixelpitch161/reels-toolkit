"""BASSOON: red-brown maple joints with silver keys. Boot joint (tubes 1-6, the widest, bottom right, silver cap 0 and ring 7),
the tall long and bass joint (8-14 + 16-22, silver ring 15, ivory bell ring 23 at the top), the short wing joint beside it
(24-28, silver ring 29) carrying the silver bocal (65, cork 66) with its reed (71, red thread 68), three wing finger holes
(30-32), a black hand rest on the boot (34), silver rods and key cups. The fighter colour is green."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'BASSOON'
COL = (30.0, 130.0, 76.0); DARK = (14.0, 70.0, 40.0)
GREEN = (36.0, 150.0, 84.0); GREEN_D = (16.0, 88.0, 48.0); GREEN_L = (120.0, 210.0, 150.0); MINT = (190.0, 236.0, 200.0)
LIME = (160.0, 220.0, 70.0); JADE = (0.0, 120.0, 100.0)
MAPLE = (132.0, 60.0, 50.0); MAPLE_L = (176.0, 96.0, 66.0); RED = (196.0, 40.0, 44.0)
SILVER = (214.0, 216.0, 226.0); NICKEL = (178.0, 182.0, 196.0); GOLD = (226.0, 178.0, 70.0)
BLACK = (24.0, 22.0, 26.0); WHITE = (244.0, 242.0, 236.0); IVORY = (232.0, 226.0, 210.0); CREAM = (240.0, 228.0, 200.0)
_m = load(NAME); _F = _m['faces']
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
BOOT = [1, 2, 3, 4, 5, 6]; BOOT_CAP = [0]; BOOT_RING = [7]
LONG = [8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 21, 22]; LONG_RING = [15]; BELL_RING = [23]
WING = [24, 25, 26, 27, 28]; WING_RING = [29]
WOOD = BOOT + LONG + WING; RINGS = BOOT_CAP + BOOT_RING + LONG_RING + WING_RING
BOCAL = [65]; CORK = [66]; THREAD = [68]; REED = [71]; HOLES = [30, 31, 32]; REST = [34]
CUPS = [44, 45, 46, 47, 48, 56, 57, 60, 61, 67]
CUP_TOPS = [i for i in range(len(_F)) if _rgb(i) == (224, 226, 233)]
RODS = [33, 35, 38, 41, 49, 53, 58, 59, 62]
BELL_TOP = [340]
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
B0 = np.array([0.40, -0.82]); B1 = np.array([-0.40, 0.82]); AXV = (B1 - B0) / np.linalg.norm(B1 - B0) ** 2


def v_of(p):
    """0 at the foot of the boot, 1 at the bell rim."""
    return float((np.asarray(p)[:2] - B0) @ AXV)


def job(): return Job(NAME)


def en(col, c, hi=None):
    """Enamel in four baked tones round the tube (gloss strip, face, side, shadow)."""
    if c.lit > 0.88: t = hi or (mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def tubes(j, sel, col, ds=0.025, nk=1):
    """Paint tubes; col is a colour or fn(cell) (None leaves it; Flat used as is; a tuple becomes enamel)."""
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, ds=ds, nk=nk)


def faces(j, idx, col):
    """Recolour loose faces keeping their light by normal."""
    for i in idx:
        r = col(CENTRE[i], i) if callable(col) else col
        if r is None: continue
        lit = float(np.array(_F[i]['n']) @ GLOSS)
        k = 1.12 if lit > 0.88 else 1.0 if lit > 0.3 else 0.86 if lit > -0.2 else 0.68
        j.face(i, shade(r, k), emit=True, spec=0.0)


def keys(j, col):
    """Key cups and their tops."""
    tubes(j, CUPS, col); faces(j, CUP_TOPS, col)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
