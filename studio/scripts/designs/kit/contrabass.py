"""CONTRABASS (double bass): the body is strips of arched top quads (left and right halves, a lighter crest strip on the
right), ribs with a pale edge line and the back (faces 0-401), sloping shoulders up to the neck. F-holes (402-421), the
fingerboard (422 top, 423-427), neck (428-433), nut (434-439), pegbox (440-445, hollow 446-451), scroll (452-481), four
machine heads (gold plates and ivory keys, 482-541), bridge (542-554), tailpiece (555-558), saddle (559-564), endpin
collar (565-574) and endpin (575-590). Natural reddish-brown wood; the fighter colour is royal blue."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'CONTRABASS'
COL = (70.0, 110.0, 200.0); DARK = (30.0, 50.0, 110.0)
BLUE = COL; BLUE_D = (34.0, 58.0, 130.0); BLUE_L = (150.0, 186.0, 255.0); NAVY = (18.0, 26.0, 60.0)
WOOD = (138.0, 60.0, 30.0); WOOD_L = (172.0, 90.0, 46.0); RIBC = (96.0, 42.0, 22.0); BACKC = (112.0, 50.0, 26.0)
BLACK = (20.0, 18.0, 22.0); WHITE = (244.0, 242.0, 236.0); CREAM = (236.0, 224.0, 196.0); GOLD = (214.0, 176.0, 84.0)
EBONY = (26.0, 22.0, 24.0)
_m = load(NAME); _F = _m['faces']
_body = range(0, 402)
TOP = [i for i in _body if _F[i]['n'][2] > 0.5]; BACK = [i for i in _body if _F[i]['n'][2] < -0.5]
RIBS = [i for i in _body if i not in TOP and i not in BACK]
CREST = {i for i in TOP if tuple(int(v) for v in _F[i]['rgb']) == (172, 90, 46)}
FHOLES = list(range(402, 422)); FB = list(range(422, 428)); NECK = list(range(428, 434)); NUT = list(range(434, 440))
PEGBOX = list(range(440, 446)); PEG_IN = list(range(446, 452)); SCROLL = list(range(452, 482))
TUNERS = list(range(482, 542)); PLATES = [i for i in TUNERS if tuple(int(v) for v in _F[i]['rgb']) == (214, 176, 84)]
KEYS = [i for i in TUNERS if i not in PLATES]
BRIDGE = list(range(542, 555)); TAIL = list(range(555, 559)); SADDLE = list(range(559, 565)); COLLAR = list(range(565, 575))
ENDPIN = list(range(575, 591))
YB, YT = -1.03, 0.33

_pts = {}
for i in TOP:
    for p in _F[i]['P']:
        y = round(p[1], 3); _pts[y] = max(_pts.get(y, 0.0), abs(p[0]))
_ys = sorted(_pts); _R = [(_pts[y], y) for y in _ys]
_poly = [(-x, y) for x, y in reversed(_R)] + _R; _poly = [_poly[-1]] + _poly
_SA = np.array(_poly[:-1]); _SB = np.array(_poly[1:]); _SD = _SB - _SA; _SL = np.maximum((_SD ** 2).sum(1), 1e-12)
# the f-holes' centre lines (left one; the right mirrors it)
_FL = sorted([tuple(np.array(_F[i]['P']).mean(0)[:2]) for i in range(402, 410)], key=lambda q: -q[1])


class Pt:
    __slots__ = ('x', 'y', 'e', 'v', 'f', 'crest')


def where(x, y):
    p = Pt(); p.x = x; p.y = y
    q = np.array([x, y]); t = np.clip(((q - _SA) * _SD).sum(1) / _SL, 0, 1)
    p.e = float(np.sqrt((((_SA + _SD * t[:, None]) - q) ** 2).sum(1)).min()); p.v = (y - YB) / (YT - YB)
    ax = -abs(x); best = 9.0
    for (x0, y0), (x1, y1) in zip(_FL, _FL[1:]):
        dx, dy = x1 - x0, y1 - y0; l2 = dx * dx + dy * dy or 1e-9
        tt = max(0.0, min(1.0, ((ax - x0) * dx + (y - y0) * dy) / l2))
        best = min(best, math.hypot(ax - x0 - tt * dx, y - y0 - tt * dy))
    p.f = best
    return p


def width(y): return float(np.interp(y, _ys, [_pts[v] for v in _ys]))


def job(): return Job(NAME)


def body(j, f, ribs=None, back=None, cell=0.014):
    """The top from f(p) (p: x, y, e from the edge, v 0 bottom .. 1 shoulders, f distance from the nearer f-hole).
    The crest strip keeps a slight highlight. ribs: a colour, or a function of p (shaded); back follows ribs unless given."""
    def ft(c):
        r = f(where(c.x, c.y))
        if r is None or c.fi not in CREST: return r
        return Flat(shade(r.rgb, 1.12), emit=r.emit) if isinstance(r, Flat) else shade(r, 1.12)
    j.paint_quads(TOP, ft, cell)
    def shd(col, k): return Flat(shade(col.rgb, k), emit=col.emit) if isinstance(col, Flat) else shade(col, k)
    if ribs is not None:
        if isinstance(ribs, tuple): j.face(RIBS, shade(ribs, 0.72))
        else: j.paint_quads(RIBS, lambda c: shd(ribs(where(c.x, c.y)), 0.72), 0.03)
        if back is None and isinstance(ribs, tuple): back = ribs
    if back is not None: j.face(BACK, shade(back, 0.8))


def head(j, col, plates=None):
    j.face(SCROLL + PEGBOX, col)
    if plates is not None: j.face(PLATES, plates)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
