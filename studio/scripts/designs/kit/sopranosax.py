"""SOPRANO SAX: a straight soprano standing upright (axis y, mouthpiece at the top, bell at the bottom, pearl keys on
the front +z). Faces: MOUTH 0-25, LIG 26-35 (+ knobs 36-55), CORK 56-63, NECK 64-79, RING 80-89, OCTAVE 90-105,
BODY 106-185 (cone, 10 rings x 8), BELL 186-217 (flare, two-sided), RIM 218-225, THROAT 226, pearl touches
227-346 (CUPS_P gold cups / PEARLS), FINS 347-348, RODS 349-508, CUPS 509-558, FELTS 559-588.
`sp(x, y, z)` gives v 0 at the bell rim .. 1 at the top of the neck, a the angle round (0 = front, + to the right)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'SOPRANO SAX'
COL = (0.0, 232.0, 16.0); DARK = (0.0, 104.0, 12.0)
GREEN = (0.0, 232.0, 16.0); GREEN_D = (0.0, 104.0, 12.0); LIME = (170.0, 255.0, 120.0); MINT = (200.0, 255.0, 200.0)
GOLD = (212.0, 169.0, 100.0); GOLD_HI = (245.0, 210.0, 156.0); BRASS = (226.0, 180.0, 96.0); PEARL = (252.0, 242.0, 240.0)
BLACK = (22.0, 22.0, 24.0); WHITE = (246.0, 246.0, 242.0); SILVER = (214.0, 218.0, 226.0); YELLOW = (255.0, 214.0, 40.0)
_m = load(NAME); _F = _m['faces']
MOUTH = list(range(0, 26)); LIG = list(range(26, 56)); CORK = list(range(56, 64)); NECK = list(range(64, 80)); RING = list(range(80, 90))
OCTAVE = list(range(90, 106)); BODY = list(range(106, 186)); BELL = list(range(186, 218)); RIM = list(range(218, 226)); THROAT = 226
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
PEARLS = [i for i in range(227, 347) if _rgb(i) == (252, 242, 240)]; CUPS_P = [i for i in range(227, 347) if i not in PEARLS]
FINS = [347, 348]; RODS = list(range(349, 509)); CUPS = list(range(509, 559)); FELTS = list(range(559, 589))
KEYS = CUPS_P + CUPS + FINS + OCTAVE
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
_bp = np.array([p for i in BODY + BELL + NECK for p in _F[i]['P']])
_c = _bp.mean(0); _u, _s, _vt = np.linalg.svd(_bp - _c); AX = _vt[0] if _vt[0][1] > 0 else -_vt[0]   # along, toward the top
_h = (_bp - _c) @ AX; Y0, Y1 = float(_h.min()), float(_h.max()); AC = _c
FR = np.array([0.0, 0.0, 1.0]); FR = FR - (FR @ AX) * AX; FR /= np.linalg.norm(FR); RT = np.cross(AX, FR)
if RT[0] < 0: RT = -RT


class SPt:
    __slots__ = ('v', 'a', 'x', 'y', 'z')


def sp(x, y, z):
    p = SPt(); p.x, p.y, p.z = x, y, z; d = np.array([x, y, z]) - AC; h = float(d @ AX)
    p.v = (h - Y0) / (Y1 - Y0); d = d - h * AX; p.a = math.atan2(float(d @ RT), float(d @ FR)); return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)
EN = glow


def en(col, lit):
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.35 if sum(col) > 300 else 0.22)
    elif lit > 0.4: t = col
    elif lit > -0.15: t = shade(col, 0.82)
    else: t = shade(col, 0.62)
    return Flat(t, emit=True, spec=0.0)


def put(j, idx, col):
    for i in ([idx] if isinstance(idx, int) else idx):
        r = col(CENTRE[i]) if callable(col) else col
        if r is None: continue
        if isinstance(r, Flat): j.face(i, r.rgb, emit=r.emit, spec=r.spec)
        else: j.face(i, r)


def lac(j, idx, col):
    for i in ([idx] if isinstance(idx, int) else idx):
        r = col(CENTRE[i]) if callable(col) else col
        if r is None: continue
        f = en(r, float(np.array(_F[i]['n']) @ GLOSS)); j.face(i, f.rgb, emit=True, spec=0.0)


def tube(j, f, parts=None, cell=0.02):
    """Paint body, bell and neck from f(p) (p from `sp`); tuple = lacquer, Flat as given, None leaves it."""
    def g(c):
        r = f(sp(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(parts or (NECK + BODY + BELL), g, cell)


def sax(j, body=None, bell=None, neck=None, keys=None, pearls=None, rods=None, rim=None):
    if body is not None: lac(j, BODY, body)
    if bell is not None: lac(j, BELL, bell)
    if neck is not None: lac(j, NECK, neck)
    if keys is not None: lac(j, KEYS, keys)
    if pearls is not None: put(j, PEARLS, pearls)
    if rods is not None: lac(j, RODS, rods)
    if rim is not None: lac(j, RIM, rim)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
