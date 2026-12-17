"""VIOLA: the body is strips of arched top quads (left and right halves, a lighter crest strip on the right), ribs with
a pale edge line and the back (faces 0-337). F-holes (338-357), neck (358-369), fingerboard (370-376), nut (377-382),
pegbox (383-388, hollow 389-394), scroll (395-424 in three shades), four pegs (425-496: black with a grey thumb end),
bridge (497-503), tailpiece (504-507), four silver fine tuners (508-531) and a black chinrest on the lower left
(532-554). Red-brown varnished wood; the fighter colour is teal."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'VIOLA'
COL = (36.0, 200.0, 176.0); DARK = (14.0, 108.0, 94.0)
TEAL = COL; TEAL_D = (14.0, 120.0, 104.0); TEAL_L = (150.0, 240.0, 222.0); DEEP = (8.0, 52.0, 50.0)
WOOD = (128.0, 52.0, 30.0); WOOD_L = (164.0, 78.0, 40.0); AMBER = (190.0, 110.0, 50.0)
BLACK = (20.0, 18.0, 22.0); WHITE = (244.0, 242.0, 236.0); CREAM = (236.0, 224.0, 196.0); GOLD = (214.0, 176.0, 84.0)
SILVER = (206.0, 208.0, 218.0); EBONY = (26.0, 22.0, 24.0); CORAL = (240.0, 120.0, 96.0)
_m = load(NAME); _F = _m['faces']
_body = range(0, 338)
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
TOP = [i for i in _body if _F[i]['n'][2] > 0.5]; BACK = [i for i in _body if _F[i]['n'][2] < -0.5]
EDGE = [i for i in _body if i not in TOP and i not in BACK and _rgb(i) == (186, 120, 64)]
RIBS = [i for i in _body if i not in TOP and i not in BACK and i not in EDGE]
CREST = {i for i in TOP if _rgb(i) == (164, 78, 40)}
FHOLES = list(range(338, 358)); NECK = list(range(358, 370)); FB = list(range(370, 377)); NUT = list(range(377, 383))
PEGBOX = list(range(383, 389)); PEG_IN = list(range(389, 395)); SCROLL = list(range(395, 425))
PEGS = list(range(425, 497)); THUMBS = [i for i in PEGS if _rgb(i) == (56, 48, 52)]
BRIDGE = list(range(497, 504)); TAIL = list(range(504, 508)); TUNERS = list(range(508, 532)); CHIN = list(range(532, 555))
YB, YT = -1.10, 0.295

_pts = {}
for i in TOP:
    for p in _F[i]['P']:
        y = round(p[1], 3); _pts[y] = max(_pts.get(y, 0.0), abs(p[0]))
_ys = sorted(_pts); _R = [(_pts[y], y) for y in _ys]
_poly = [(-x, y) for x, y in reversed(_R)] + _R; _poly = [_poly[-1]] + _poly
_SA = np.array(_poly[:-1]); _SB = np.array(_poly[1:]); _SD = _SB - _SA; _SL = np.maximum((_SD ** 2).sum(1), 1e-12)
_FL = sorted([tuple(np.array(_F[i]['P']).mean(0)[:2]) for i in [338] + list(range(340, 346)) + [339]], key=lambda q: -q[1])


class Pt:
    __slots__ = ('x', 'y', 'e', 'v', 'f')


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


def body(j, f, ribs=None, back=None, edge=None, cell=0.014):
    """The top from f(p) (p: x, y, e from the edge, v 0 bottom .. 1 shoulders, f distance from the nearer f-hole).
    The crest strip keeps a slight highlight. ribs: a colour, or a function of p (shaded); back follows ribs unless given.
    edge: the pale line round the top of the ribs."""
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
    if edge is not None: j.face(EDGE, edge)


def head(j, col):
    j.face(SCROLL + PEGBOX, col)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
