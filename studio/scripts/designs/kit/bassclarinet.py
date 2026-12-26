"""BASS CLARINET: a long black body (lower joint tube 0, upper joint tube 1, middle ring 2, top ring 3 with caps 4-5,
bottom rings 6-8) with an upturned silver bell at the foot (tube 16, rim 17, which faces up and to the left), a curved
silver neck at the top (tube 9) to the black mouthpiece (13) with its ligature (12, 14, 15), a floor peg (79-80),
silver key cups and long rods. The fighter colour is slate blue."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'BASS CLARINET'
COL = (110.0, 132.0, 170.0); DARK = (60.0, 72.0, 100.0)
SLATE = (110.0, 132.0, 170.0); SLATE_D = (62.0, 76.0, 110.0); SLATE_L = (176.0, 192.0, 222.0); STEEL = (90.0, 110.0, 150.0)
NAVY = (30.0, 40.0, 76.0); ICE = (214.0, 228.0, 248.0); COBALT = (40.0, 90.0, 200.0)
EBONY = (30.0, 26.0, 30.0); BLACK = (20.0, 19.0, 22.0); SILVER = (214.0, 216.0, 226.0); NICKEL = (178.0, 182.0, 196.0)
GOLD = (230.0, 184.0, 80.0); COPPER = (196.0, 110.0, 70.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0)
_m = load(NAME); _F = _m['faces']
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
LOWER = [0]; UPPER = [1]; BODY = [0, 1]
MID_RING = [2]; TOP_RING = [3, 4, 5]; FOOT_RING = [6, 7, 8]; RINGS = MID_RING + TOP_RING + FOOT_RING
NECK = [9]; LIG = [12, 14, 15]; MOUTH = [13]
BELL = [16]; RIM = [17]; PEG = [79]; PEG_TIP = [80]
CUPS = [t.id for t in find_tubes(_m) if tuple(int(v) for v in t.rgb) == (171, 172, 180)]
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
B0 = np.array([-0.32, -0.71]); B1 = np.array([0.34, 0.79]); AXV = (B1 - B0) / np.linalg.norm(B1 - B0) ** 2


def v_of(p):
    """0 at the foot of the body, 1 at the top ring."""
    return float((np.asarray(p)[:2] - B0) @ AXV)


def job(): return Job(NAME)


def en(col, c, hi=None):
    if c.lit > 0.88: t = hi or (mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def tubes(j, sel, col, ds=0.025, nk=1, side='out'):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, ds=ds, nk=nk, side=side)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
