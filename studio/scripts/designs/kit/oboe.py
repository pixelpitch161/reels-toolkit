"""OBOE: a slim black grenadilla body: top joint (tubes 6 + 9) with silver rings 7, 8, middle ring 38, lower joint (10),
bell ring 55 and the flared bell (11). The double reed sits at the top (cane 5, green thread 1-4, cork 0). Silver key
cups and rods. The fighter colour is olive."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'OBOE'
COL = (156.0, 176.0, 52.0); DARK = (90.0, 104.0, 24.0)
OLIVE = (156.0, 176.0, 52.0); OLIVE_D = (92.0, 108.0, 28.0); OLIVE_L = (206.0, 222.0, 120.0); LIME = (200.0, 240.0, 70.0)
MOSS = (70.0, 86.0, 30.0); AMBER = (220.0, 150.0, 40.0); ROSE = (96.0, 42.0, 34.0); NAVY = (30.0, 40.0, 76.0)
GRENADILLA = (30.0, 24.0, 28.0); BLACK = (20.0, 19.0, 22.0); SILVER = (214.0, 216.0, 226.0); NICKEL = (178.0, 182.0, 196.0)
GOLD = (232.0, 186.0, 80.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0)
_m = load(NAME); _F = _m['faces']
TOP = [6, 9]; LOWER = [10]; BELL = [11]; BODY = TOP + LOWER + BELL
RINGS = [7, 8, 38, 55]; THREAD = [1, 2, 3, 4]; REED = [5]; CORK = [0]
CUPS = [t.id for t in find_tubes(_m) if tuple(int(v) for v in t.rgb) == (171, 172, 180)]
B0 = np.array([0.38, -0.84]); B1 = np.array([-0.40, 0.76]); AXV = (B1 - B0) / np.linalg.norm(B1 - B0) ** 2


def v_of(p):
    """0 at the bell's rim, 1 at the top of the body."""
    return float((np.asarray(p)[:2] - B0) @ AXV)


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


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
