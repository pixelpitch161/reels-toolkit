"""TENOR SAX (same builder as the Bari and Alto Sax): the body tube (tube 0, from the bottom bow up to the top), the bow and bell
tube (tube 1), the bell flare (faces 352-543: outside and inside pairs), the neck (tube 11) and black mouthpiece (tube 13) with its ligature,
five rings (tubes 2-6), 19 key cups (dark pad, brass cap, button), pearl touches, key rods, the bell keyguard (GUARD)
and a bumper at the foot. Dark gold vintage lacquer; the fighter colour is orange."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'TENOR SAX'
COL = (230.0, 110.0, 30.0); DARK = (140.0, 60.0, 10.0)
ORANGE = (255.0, 120.0, 24.0); ORANGE_D = (196.0, 76.0, 14.0); ORANGE_L = (255.0, 184.0, 110.0); EMBER = (255.0, 214.0, 120.0)
BROWN = (70.0, 34.0, 14.0); TEAL = (30.0, 150.0, 150.0)
BRASS = (218.0, 156.0, 52.0); BRASS_L = (255.0, 210.0, 104.0); NICKEL = (178.0, 182.0, 196.0)
BLACK = (28.0, 26.0, 32.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0); GOLD = (240.0, 196.0, 90.0)
_m = load(NAME); _F = _m['faces']
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
BODY, BOW, NECK, MOUTH = 0, 1, 11, 13
RINGS = [2, 3, 4, 5, 6]
FLARE = list(range(352, 544)); FLARE_OUT = [i for i in FLARE if _rgb(i) == (218, 156, 52)]; FLARE_IN = [i for i in FLARE if i not in FLARE_OUT]
CUPS = [i for i in range(len(_F)) if _rgb(i) == (58, 34, 20)]                 # each cup: pad i..i+11, cap i+12..i+23, button i+24..
PADS = [k for i in CUPS for k in range(i, i + 12)]
CAPS = [k for i in CUPS for k in range(i + 12, i + 24)]
BUTTONS = [k for i in CUPS for k in range(i + 24, i + 34) if _rgb(k) in ((215, 168, 79), (122, 95, 44), (175, 137, 64))]
PEARL_ALL = [i for i in range(len(_F)) if _rgb(i) in ((185, 182, 174), (250, 246, 236), (129, 127, 121))]
GUARD = [i for i in range(len(_F)) if _rgb(i) in ((126, 90, 30), (88, 62, 21))]
RODS = [i for i in range(739, len(_F)) if _rgb(i) == (150, 100, 32)]
FOOT = list(range(611, 631))
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}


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
    """Recolour loose faces; col is a colour or fn(centre, i) keeping the face's own light and dark (scaled by its brass)."""
    for i in idx:
        r = col(CENTRE[i], i) if callable(col) else col
        if r is None: continue
        lit = float(np.array(_F[i]['n']) @ GLOSS)
        k = 1.12 if lit > 0.88 else 1.0 if lit > 0.3 else 0.86 if lit > -0.2 else 0.68
        j.face(i, shade(r, k), emit=True, spec=0.0)


def flare(j, out=None, inside=None):
    if out is not None: faces(j, FLARE_OUT, out)
    if inside is not None:
        for i in FLARE_IN:
            r = inside(CENTRE[i], i) if callable(inside) else inside
            if r is not None: j.face(i, shade(r, 0.78), emit=True, spec=0.0)


def cups(j, col): faces(j, CAPS + BUTTONS, col)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
