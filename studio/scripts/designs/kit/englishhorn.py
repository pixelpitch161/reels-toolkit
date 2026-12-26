"""ENGLISH HORN: a long dark wood body (tube 3) ending at the bottom right in a pear-shaped bulb bell (tube 0, rim
rings 1-2). Rings 4, 5, 6 band the body; the bent bocal (8, 9) and the reed (mauve thread 10, cane 12) sit at the top
left. Its keywork is already a pinkish silver (rods by rgb (200,168,176), cups (168,138,148)). The fighter colour is
dusk mauve."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'ENGLISH HORN'
COL = (144.0, 80.0, 96.0); DARK = (84.0, 40.0, 52.0)
MAUVE = (176.0, 96.0, 118.0); MAUVE_D = (104.0, 52.0, 66.0); MAUVE_L = (222.0, 160.0, 178.0); ORCHID = (200.0, 110.0, 170.0)
PLUM = (70.0, 30.0, 50.0); WOOD = (44.0, 32.0, 40.0); WOOD_L = (92.0, 64.0, 60.0); ROSEWOOD = (110.0, 48.0, 36.0)
BLACK = (20.0, 19.0, 22.0); SILVER = (214.0, 216.0, 226.0); NICKEL = (178.0, 182.0, 196.0); PINK_SILVER = (200.0, 168.0, 176.0)
GOLD = (232.0, 186.0, 80.0); ROSE_GOLD = (226.0, 150.0, 128.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0)
NAVY = (30.0, 40.0, 76.0); SAGE = (130.0, 160.0, 120.0); DUSK = (60.0, 50.0, 110.0)
_m = load(NAME); _F = _m['faces']; _T = find_tubes(_m)
BELL = [0]; BODY = [3]; ALL = BELL + BODY; RINGS = [1, 2, 4, 5, 6]; BOCAL = [8, 9]; THREAD = [10]; REED = [12]
CUPS = [t.id for t in _T if tuple(int(v) for v in t.rgb) == (168, 138, 148)]
RODS = [t.id for t in _T if tuple(int(v) for v in t.rgb) == (200, 168, 176) and t.id not in RINGS + BOCAL]
B0 = np.array([0.43, -0.84]); B1 = np.array([-0.2, 0.62]); AXV = (B1 - B0) / np.linalg.norm(B1 - B0) ** 2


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
