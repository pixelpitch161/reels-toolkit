"""SOPRILLO SAX: a tiny straight sax, seen leaning (mouthpiece top left, bell bottom right), a fat cone that fills the ball.
Faces: MOUTH 0-25 (black), LIG 26-55, CORK 56-65, OCTAVE 66-89, NECK_RING 90-99, BODY 100-195 (cone), RIM 196-203 (pale bell
band), THROAT 204, tone holes 205-394 (CUPS gold rings / PADS dark / PEARLS), side keys and RODS 395-613, THUMB 614-631.
`sq(x, y, z)` gives v 0 at the bell rim .. 1 at the neck, a the angle round (0 = toward the camera, + to the right)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'SOPRILLO SAX'
COL = (255.0, 255.0, 0.0); DARK = (128.0, 116.0, 0.0)
YEL = (255.0, 236.0, 0.0); YEL_D = (150.0, 132.0, 0.0); LEMON = (255.0, 250.0, 120.0); AMBER = (255.0, 176.0, 0.0)
GOLD = (212.0, 169.0, 100.0); GOLD_HI = (245.0, 210.0, 156.0); PEARL = (252.0, 242.0, 240.0)
BLACK = (22.0, 22.0, 24.0); WHITE = (246.0, 246.0, 242.0); SILVER = (214.0, 218.0, 226.0); ROPE = (196.0, 150.0, 90.0)
_m = load(NAME); _F = _m['faces']
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
MOUTH = list(range(0, 26)); LIG = list(range(26, 56)); CORK = list(range(56, 66)); OCTAVE = list(range(66, 90)); NECK_RING = list(range(90, 100))
BODY = list(range(100, 196)); RIM = list(range(196, 204)); THROAT = 204
HOLES = list(range(205, 395))
CUPS = [i for i in HOLES if _rgb(i) == (221, 186, 108)]; PADS = [i for i in HOLES if _rgb(i) == (86, 62, 40)]
PEARLS = [i for i in HOLES if _rgb(i) == (252, 242, 240)]
RODS = [i for i in list(range(66, 90)) + list(range(395, 614)) if _rgb(i) == (128, 79, 39)]
PLATES = [i for i in range(395, 614) if i not in RODS]; THUMB = list(range(614, 632))
KEYS = CUPS + PLATES + LIG
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
_bp = np.array([p for i in BODY + RIM for p in _F[i]['P']])
_c = _bp.mean(0); _u, _s, _vt = np.linalg.svd(_bp - _c); AX = _vt[0] if (_vt[0] @ np.array([-1.0, 1.0, 0.0])) > 0 else -_vt[0]
_h = (_bp - _c) @ AX; Y0, Y1 = float(_h.min()), float(_h.max()); AC = _c
FR = np.array([0.0, 0.0, 1.0]); FR = FR - (FR @ AX) * AX; FR /= np.linalg.norm(FR); RT = np.cross(AX, FR)
if RT[0] < 0: RT = -RT


class QPt:
    __slots__ = ('v', 'a', 'x', 'y', 'z', 'r')


def sq(x, y, z):
    p = QPt(); p.x, p.y, p.z = x, y, z; d = np.array([x, y, z]) - AC; h = float(d @ AX)
    p.v = (h - Y0) / (Y1 - Y0); d = d - h * AX; p.r = float(np.linalg.norm(d)); p.a = math.atan2(float(d @ RT), float(d @ FR)); return p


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
    """Paint the body (and rim) from f(p) (p from `sq`); tuple = lacquer, Flat as given, None leaves it."""
    def g(c):
        r = f(sq(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(parts or (BODY + RIM), g, cell)


def sax(j, body=None, rim=None, keys=None, pads=None, pearls=None, rods=None, neck=None):
    if body is not None: lac(j, BODY, body)
    if rim is not None: lac(j, RIM, rim)
    if keys is not None: lac(j, KEYS, keys)
    if pads is not None: lac(j, PADS, pads)
    if pearls is not None: put(j, PEARLS, pearls)
    if rods is not None: lac(j, RODS, rods)
    if neck is not None: lac(j, CORK + NECK_RING, neck)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
