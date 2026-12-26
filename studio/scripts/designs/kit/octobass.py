"""OCTOBASS: the giant bass, standing, its carved body (wood faces 0-225, rows of quads in dark/mid/light browns), the long
neck and scroll (wood faces above y 0.2), black f-holes, fingerboard and tailpiece (DARKS), the bridge (BRIDGE), silver strings
and lever rods (SILVER), gold lever arms and foot pedals (GOLD_P), brass side levers (LEVERS), the base block (BASE).
Its fighter colour (100,64,36) IS its own wood, so designs play the brown against black, cream, gold and amber.
`body(j, f)`: f(p) with p.x, p.y, p.u (-1 left edge .. 1 right edge), p.v (0 bottom .. 1 shoulders), p.e (0 at the edge .. 1 in the middle)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'OCTOBASS'
COL = (100.0, 64.0, 36.0); DARK = (52.0, 32.0, 16.0)
BROWN = (100.0, 64.0, 36.0); BROWN_D = (52.0, 32.0, 16.0); AMBER = (214.0, 140.0, 60.0); HONEY = (232.0, 176.0, 96.0); CHOC = (70.0, 42.0, 24.0)
BLACK = (22.0, 20.0, 22.0); CREAM = (238.0, 226.0, 198.0); WHITE = (246.0, 244.0, 238.0); GOLD = (226.0, 178.0, 78.0); SILVER = (196.0, 200.0, 212.0)
OXBLOOD = (110.0, 24.0, 26.0)
_m = load(NAME); _F = _m['faces']
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
WOODS = {(52, 32, 16), (100, 64, 36), (150, 98, 56), (184, 124, 72)}
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
WOOD = [i for i in range(len(_F)) if _rgb(i) in WOODS]
BODY = [i for i in WOOD if i < 226 and CENTRE[i][1] < 0.2]
_NQ = [i for i in BODY if len(_F[i]['P']) != 4]
HEAD = [i for i in WOOD if i not in BODY and CENTRE[i][1] > 0]
BASE_W = [i for i in WOOD if i not in BODY and CENTRE[i][1] <= 0]
TOP = [i for i in BODY if _F[i]['n'][2] > -0.2 and len(_F[i]['P']) == 4]; SIDES = [i for i in BODY if i not in TOP and i not in _NQ]
DARKS = [i for i in range(len(_F)) if _rgb(i) == (30, 24, 22)]
BRIDGE = [i for i in range(len(_F)) if _rgb(i) in ((222, 192, 140), (236, 228, 206))]
SILVERS = [i for i in range(len(_F)) if _rgb(i) == (196, 200, 212)]
GOLD_P = [i for i in range(len(_F)) if _rgb(i) == (226, 178, 78)]
LEVERS = [i for i in range(len(_F)) if _rgb(i) == (160, 118, 46)]
BASE = [i for i in range(len(_F)) if _rgb(i) == (40, 30, 26)]
# the body's half width by height, from the top faces' corners
_pw = {}
for i in BODY:
    P = np.array(_F[i]['P'])
    for a in range(len(P)):
        for t in np.linspace(0, 1, 12):
            q = (1 - t) * P[a] + t * P[(a + 1) % len(P)]
            y = round(q[1] / 0.01) * 0.01; _pw[y] = max(_pw.get(y, 0.0), abs(q[0] - 0.02))
_Y = np.array(sorted(_pw)); _W = np.array([_pw[y] for y in _Y])
YB, YT = float(_Y.min()), float(_Y.max())


class OPt:
    __slots__ = ('x', 'y', 'z', 'u', 'v', 'e')


def op(x, y, z):
    p = OPt(); p.x, p.y, p.z = x, y, z; w = max(float(np.interp(y, _Y, _W)), 0.05)
    p.u = max(-1.0, min(1.0, (x - 0.02) / w)); p.v = (y - YB) / (YT - YB); p.e = 1 - abs(p.u); return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)


def en(col, lit):
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.3 if sum(col) > 300 else 0.18)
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


def body(j, f, sides=None, cell=0.022):
    """Paint the top from f(p) (tuple = lacquer, Flat as given, None keeps the wood); sides = a colour, or 'f' to use f too."""
    def g(c):
        r = f(op(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(TOP + (SIDES if sides == 'f' else []), g, cell)
    if sides is not None and sides != 'f': lac(j, SIDES, sides)


def fit(j, head=None, darks=None, gold=None, silver=None, levers=None, bridge=None, base=None):
    if head is not None: lac(j, HEAD, head)
    if darks is not None: lac(j, DARKS, darks)
    if gold is not None: lac(j, GOLD_P, gold)
    if silver is not None: lac(j, SILVERS, silver)
    if levers is not None: lac(j, LEVERS, levers)
    if bridge is not None: lac(j, BRIDGE, bridge)
    if base is not None: lac(j, BASE + BASE_W, base)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
