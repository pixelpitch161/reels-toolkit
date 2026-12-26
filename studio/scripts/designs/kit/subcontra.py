"""SUB-CONTRABASS SAX: a giant folded sax standing on a stand: the tall left tube with its U-bend at the top, the bow at the
bottom, the right tube rising to a bell that opens toward the camera, top right. Faces: TUBE = dark lacquer quads (0-600 minus
the bell's inside), BELL_IN 276-335 (gold inside of the flare), THROAT 336-348, MOUTH 601-642, BANDS 643-806 (gold rings),
KEYS (gold cups and touches), RODS (166,122,48), PEARLS, STAND 1222-1308. Its fighter colour (34,32,40) IS its black
lacquer, so designs bring back the brass a real one is made of, plus silver, white and copper.
`tube(j, f)`: f(p) with p.x, p.y, p.h (0 bottom .. 1 top), p.bell (0 .. 1 up the bell's outside, else 0)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'SUB-CONTRABASS SAX'
COL = (34.0, 32.0, 40.0); DARK = (14.0, 13.0, 18.0)
GRAPH = (34.0, 32.0, 40.0); GRAPH_L = (78.0, 76.0, 92.0); BLACK = (16.0, 15.0, 20.0)
BRASS = (230.0, 172.0, 62.0); BRASS_HI = (250.0, 214.0, 120.0); SILVER = (206.0, 210.0, 222.0); WHITE = (244.0, 242.0, 236.0)
COPPER = (198.0, 112.0, 62.0); CREAM = (236.0, 222.0, 190.0); NAVY = (24.0, 36.0, 80.0)
_m = load(NAME); _F = _m['faces']
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
_D = {(34, 32, 40), (70, 68, 84), (120, 118, 140)}
TUBE = [i for i in range(601) if _rgb(i) in _D]
BELL_IN = list(range(276, 336)); THROAT = list(range(336, 349)); MOUTH = list(range(601, 643)); BANDS = list(range(643, 807))
_G = {(230, 172, 62), (250, 214, 120), (244, 204, 104)}
KEYS = [i for i in range(807, 1222) if _rgb(i) in _G]; RODS = [i for i in range(807, 1222) if _rgb(i) == (166, 122, 48)]
PEARLS = [i for i in range(807, 1222) if _rgb(i) in ((248, 248, 240), (226, 212, 182))]
STAND = list(range(1222, len(_F)))
_tp = np.array([p for i in TUBE for p in _F[i]['P']]); Y0, Y1 = float(_tp[:, 1].min()), float(_tp[:, 1].max())


class ZPt:
    __slots__ = ('x', 'y', 'z', 'h', 'bell')


def zp(x, y, z):
    p = ZPt(); p.x, p.y, p.z = x, y, z; p.h = (y - Y0) / (Y1 - Y0)
    p.bell = max(0.0, min(1.0, (y - 0.35) / 0.55)) if x > 0.12 and y > 0.35 else 0.0; return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)


def en(col, lit):
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.35 if sum(col) > 300 else 0.2)
    elif lit > 0.4: t = col
    elif lit > -0.15: t = shade(col, 0.8)
    else: t = shade(col, 0.6)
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


def tube(j, f, cell=0.02):
    """Paint the lacquered tube from f(p); tuple = lacquer, Flat as given, None keeps it."""
    def g(c):
        r = f(zp(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(TUBE, g, cell)


def sax(j, body=None, bell=None, bands=None, keys=None, rods=None, mouth=None, stand=None, pearls=None):
    if body is not None: lac(j, TUBE, body)
    if bell is not None: lac(j, BELL_IN, bell)
    if bands is not None: lac(j, BANDS, bands)
    if keys is not None: lac(j, KEYS, keys)
    if rods is not None: lac(j, RODS, rods)
    if mouth is not None: lac(j, MOUTH, mouth)
    if stand is not None: lac(j, STAND, stand)
    if pearls is not None: put(j, PEARLS, pearls)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
