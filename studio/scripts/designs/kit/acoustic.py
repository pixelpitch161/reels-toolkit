"""ACOUSTIC: a flat-top guitar, a slab body seen from the front (tilted on the diagonal by the game's view). Faces: TOP = 11 spruce
strips (z 0.09), BACK, SIDES (rims), NECK (mahogany above the body), FB 52-57 fingerboard, frets/binding/nut (BONE), tuners,
HEAD 88-95, ROSETTE 133 (cream ring), 134 (dark ring), HOLE 135, GUARD 136-141 (triangles), BRIDGE 142-147.
The fighter colour, tan (214,160,100), is close to its own spruce, so designs pair the tan with black, cream, cherry and mahogany.
`body(j, f)`: f(p) with p.x, p.y, p.e (0 at the edge .. inward, in model units), p.r / p.a round the soundhole, p.v 0 bottom .. 1 neck joint."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'ACOUSTIC'
COL = (214.0, 160.0, 100.0); DARK = (128.0, 84.0, 42.0)
TAN = (214.0, 160.0, 100.0); TAN_D = (128.0, 84.0, 42.0); SPRUCE = (226.0, 190.0, 122.0); MAHOG = (112.0, 52.0, 30.0)
BLACK = (24.0, 20.0, 20.0); CREAM = (238.0, 226.0, 198.0); WHITE = (246.0, 244.0, 238.0); CHERRY = (168.0, 26.0, 30.0)
TORT = (72.0, 36.0, 24.0); AMBER = (232.0, 140.0, 40.0); NAVY = (24.0, 34.0, 72.0); GOLD = (226.0, 186.0, 90.0)
_m = load(NAME); _F = _m['faces']
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
TOP = [i for i in range(len(_F)) if _rgb(i) == (226, 190, 122)]
BACK = [i for i in range(len(_F)) if _rgb(i) == (89, 41, 24)]
_mah = [i for i in range(len(_F)) if _rgb(i) == (112, 52, 30)]
SIDES = [i for i in _mah if CENTRE[i][1] < 0.075]; NECK = [i for i in _mah if i not in SIDES]
FB = list(range(52, 58)); BONE = [i for i in range(len(_F)) if _rgb(i) == (236, 230, 214)]
HEAD = [i for i in range(len(_F)) if _rgb(i) == (28, 22, 22)]; TUNERS = [i for i in range(len(_F)) if _rgb(i) == (214, 214, 222)]
ROSE = 133; ROSE_IN = 134; HOLE = 135; GUARD = list(range(136, 142)); BRIDGE = list(range(142, 148))
HX, HY = 0.0, -0.305
_pw = {}
for i in TOP:
    P = np.array(_F[i]['P'])
    for a in range(len(P)):
        for t in np.linspace(0, 1, 16):
            q = (1 - t) * P[a] + t * P[(a + 1) % len(P)]
            y = round(q[1] / 0.01) * 0.01; _pw[y] = max(_pw.get(y, 0.0), abs(q[0]))
_Y = np.array(sorted(_pw)); _W = np.array([_pw[y] for y in _Y]); YB, YT = float(_Y.min()), float(_Y.max())


class APt:
    __slots__ = ('x', 'y', 'z', 'e', 'r', 'a', 'v')


def ap(x, y, z):
    p = APt(); p.x, p.y, p.z = x, y, z; w = float(np.interp(y, _Y, _W))
    p.e = max(0.0, min(w - abs(x), y - YB, YT - y)); p.r = math.hypot(x - HX, y - HY); p.a = math.atan2(y - HY, x - HX)
    p.v = (y - YB) / (YT - YB); return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)


def en(col, lit):
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.25 if sum(col) > 300 else 0.15)
    elif lit > 0.4: t = col
    elif lit > -0.15: t = shade(col, 0.84)
    else: t = shade(col, 0.66)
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


def body(j, f, cell=0.014):
    """Paint the top from f(p) (tuple = lacquer, Flat as given, None keeps the spruce)."""
    def g(c):
        r = f(ap(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(TOP, g, cell)


def trim(j, sides=None, back=None, neck=None, guard=None, rose=None, rose_in=None, head=None, bridge=None, fb=None):
    if sides is not None: lac(j, SIDES, sides)
    if back is not None: lac(j, BACK, back)
    if neck is not None: lac(j, NECK, neck)
    if guard is not None: lac(j, GUARD, guard)
    if rose is not None: lac(j, ROSE, rose)
    if rose_in is not None: lac(j, ROSE_IN, rose_in)
    if head is not None: lac(j, HEAD, head)
    if bridge is not None: lac(j, BRIDGE, bridge)
    if fb is not None: lac(j, FB, fb)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
