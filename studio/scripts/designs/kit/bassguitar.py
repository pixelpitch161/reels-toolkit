"""BASS GUITAR: a flat ultraviolet body (top faces painted (150,0,255), sides and back (82,0,140)) with a white
pickguard (144-168), chrome bridge (169-195), black pickups (196-207), a maple neck and headstock (top (232,196,132),
sides (190,148,90)), fret lines, chrome tuners and strings. The body lies tilted, facing the viewer along NF; `where`
gives each body cell u along the neck (0 at the bottom edge .. 1 at the horn tips), w across, e from the outline.
The fighter colour is ultraviolet, the same as the body today."""
from paint import *
from rend import *
from electric import _paint_poly, PCell
from ukulele import show as _show
import ukulele as _U

NAME = 'BASS GUITAR'
COL = (150.0, 0.0, 255.0); DARK = (82.0, 0.0, 140.0)
UV = (150.0, 0.0, 255.0); UV_D = (82.0, 0.0, 140.0); UV_L = (200.0, 140.0, 255.0); LILAC = (214.0, 186.0, 246.0)
MAGENTA = (230.0, 40.0, 200.0); NAVY = (24.0, 30.0, 70.0)
BLACK = (22.0, 20.0, 26.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 230.0, 200.0); PEARL = (238.0, 236.0, 228.0)
CHROME = (206.0, 210.0, 222.0); GOLD = (232.0, 186.0, 80.0); MAPLE = (232.0, 196.0, 132.0); TORT_D = (60.0, 26.0, 14.0); TORT_L = (150.0, 76.0, 30.0)
_m = load(NAME); _F = _m['faces']
NF = np.array([-0.48, 0.31, 0.82]); NF = NF / np.linalg.norm(NF)
_U0 = np.array([1.0, 1.0, 0.3]); UA = _U0 - (_U0 @ NF) * NF; UA /= np.linalg.norm(UA); WA = np.cross(NF, UA)
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
TOP = [i for i in range(len(_F)) if _rgb(i) == (150, 0, 255) and np.array(_F[i]['n']) @ NF > 0.8]
SIDES = [i for i in range(len(_F)) if _rgb(i) in ((150, 0, 255), (82, 0, 140)) and i not in TOP]
GUARD = list(range(144, 169)); BRIDGE = list(range(169, 196)); PICKUPS = list(range(196, 208))
METAL = [i for i in range(len(_F)) if _rgb(i) in ((150, 154, 166), (214, 218, 228), (200, 202, 210))]
MAPLE_T = [i for i in range(len(_F)) if _rgb(i) == (232, 196, 132)]; MAPLE_S = [i for i in range(len(_F)) if _rgb(i) == (190, 148, 90)]
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}

_tp = np.array([p for i in TOP for p in _F[i]['P']])
_uu = _tp @ UA; _ww = _tp @ WA
U_MIN, U_MAX = float(_uu.min()), float(_uu.max()); W_MID = float((_ww.min() + _ww.max()) / 2)
_edge = np.array([[p @ UA, p @ WA] for i in SIDES for p in [np.array(q) for q in _F[i]['P']] if abs(np.array(_F[i]['n']) @ NF) < 0.5])
HEAD_U = float(max(CENTRE[i] @ UA for i in MAPLE_T)) - 0.3


class Pt:
    __slots__ = ('u', 'w', 'e', 'v', 'x', 'y')


def where(x, y, z):
    q = np.array([x, y, z]); p = Pt(); p.x = x; p.y = y
    p.u = float(q @ UA); p.w = float(q @ WA) - W_MID; p.v = (p.u - U_MIN) / (U_MAX - U_MIN)
    p.e = float(np.sqrt(((_edge - [p.u, p.w + W_MID]) ** 2).sum(1)).min()) if len(_edge) else 1.0
    return p


def job(): return Job(NAME)


def flat(col, k=1.0):
    return Flat(shade(col.rgb, k), emit=col.emit) if isinstance(col, Flat) else shade(col, k)


def put(j, idx, col):
    if isinstance(col, Flat): j.face(idx, col.rgb, emit=col.emit)
    else: j.face(idx, col)


def body(j, f, sides=None, cell=0.028):
    """Body top from f(p) (or one colour); the sides take `sides` or the body colour at their edge, in shade."""
    if not callable(f):
        put(j, TOP, f); put(j, SIDES, flat(sides if sides is not None else f, 0.62)); return
    j.paint_poly(TOP, lambda c: f(where(c.x, c.y, c.z)), cell)
    if sides is not None: put(j, SIDES, flat(sides, 0.62))
    else:
        for i in SIDES:
            c = CENTRE[i]; r = f(where(*c))
            if r is not None: put(j, i, flat(r, 0.62))


def guard(j, f, cell=0.02):
    if isinstance(f, (tuple, Flat)): put(j, GUARD, f); return
    j.paint_poly(GUARD, lambda c: f(where(c.x, c.y, c.z)), cell)


def head(j, col):
    """A matching headstock: the maple faces past HEAD_U."""
    for i in MAPLE_T + MAPLE_S:
        if CENTRE[i] @ UA > HEAD_U: put(j, i, col if i in MAPLE_T else flat(col, 0.7))


def glow(c): return Flat(c, emit=True)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
