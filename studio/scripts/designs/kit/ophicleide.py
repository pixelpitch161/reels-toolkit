"""OPHICLEIDE: a tall keyed bugle. The wide conical bell (tube 0) rises to the rim at y 0.9 (its inside and rim are loose
faces 132-180), the narrow branch (1) runs up beside it, joined at the bottom by the U-bend (4-9, silver rings 8/9),
the crook (11-16) loops over to the mouthpiece (17-18) on the left. Thirteen big keys stand on the body: each is an
olive tone-hole chimney, a black pad, a pale brass cup, a rod and a silver hinge. Tarnished brass; the fighter colour is
a dark olive gold, the colour of the chimneys."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'OPHICLEIDE'
COL = (120.0, 104.0, 0.0); DARK = (70.0, 60.0, 0.0)
OLIVE = (118.0, 104.0, 2.0); OLIVE_D = (74.0, 64.0, 0.0); OLIVE_L = (172.0, 158.0, 36.0); MOSS = (90.0, 100.0, 20.0)
BRASS = (240.0, 186.0, 84.0); BRASS_L = (250.0, 216.0, 130.0); OLD = (168.0, 142.0, 34.0)
SILVER = (214.0, 216.0, 206.0); NICKEL = (178.0, 182.0, 196.0); GOLD = (236.0, 192.0, 80.0); COPPER = (196.0, 106.0, 60.0)
BLACK = (24.0, 22.0, 20.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0); IVORY = (236.0, 226.0, 200.0)
VERDIGRIS = (90.0, 170.0, 150.0); NAVY = (30.0, 40.0, 76.0); CRIMSON = (140.0, 20.0, 30.0)
_m = load(NAME); _F = _m['faces']; _T = find_tubes(_m)
def _rgb(t): return tuple(int(v) for v in t.rgb)
BELL = [0]; BRANCH = [1]; BOW = [4, 5, 6, 7]; BOW_RINGS = [8, 9]; CROOK = [11, 12, 13, 14, 15, 16]; LEAD = [2, 3]
MOUTH = [17, 18]
CHIMNEYS = [t.id for t in _T if t.id >= 30 and _rgb(t) == (120, 104, 0)]
PADS = [t.id for t in _T if _rgb(t) == (34, 26, 18)]
CUPS = [t.id for t in _T if t.id >= 30 and _rgb(t) == (228, 202, 120)]
RODS = [t.id for t in _T if _rgb(t) == (190, 160, 60)] + [19, 20]
HINGES = [t.id for t in _T if t.id >= 30 and _rgb(t) == (214, 216, 206)]
BODY = BELL + BRANCH + BOW + CROOK + LEAD
_cov = set()
for _t in _T: _cov |= set(range(_t.i0, _t.i1))
LOOSE = [i for i in range(len(_F)) if i not in _cov]
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
MOUTHFACES = [i for i in range(132, 181)]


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

PLATES = [i for i in LOOSE if tuple(int(v) for v in _F[i]['rgb']) == (255, 238, 168)]
RIM = [i for i in MOUTHFACES if tuple(int(v) for v in _F[i]['rgb']) in ((232, 192, 96), (204, 170, 66))]
THROAT = [i for i in MOUTHFACES if i not in RIM]
METAL_LOOSE = [i for i in LOOSE if i not in PLATES + MOUTHFACES and tuple(int(v) for v in _F[i]['rgb']) in ((228, 202, 120), (190, 160, 60), (214, 216, 206))]
BODY_LOOSE = [i for i in LOOSE if i not in PLATES + MOUTHFACES + METAL_LOOSE and tuple(int(v) for v in _F[i]['rgb']) in ((120, 104, 0), (60, 50, 0), (168, 142, 34))]
