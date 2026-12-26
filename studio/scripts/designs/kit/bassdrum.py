"""BASS DRUM: a big kick drum turned toward the camera: the front head (face 16, a 16-gon, the big white disc), the back
head 17, the shell (0-15, sixteen slate-grey panels round the axis), hoops 18-81 (dark rims and pale edges), lugs and
claws 82-381, beater stick 382-387, beater head 388-405. The fighter colour (128,128,140) IS its slate shell, so the
designs keep the slate and add white, black, chrome, gold and red, with the front head as the big canvas.
`head(j, f)`: f(c) with c.rho 0 centre .. 1 rim, c.px / c.py across (py up), c.ang. `shell(j, f)`: f(p) with p.a round the axis
(0 = toward the screen top), p.t 0 front .. 1 back."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'BASS DRUM'
COL = (128.0, 128.0, 140.0); DARK = (64.0, 64.0, 76.0)
SLATE = (128.0, 128.0, 140.0); SLATE_D = (64.0, 64.0, 76.0); SLATE_L = (178.0, 180.0, 194.0)
WHITE = (238.0, 236.0, 228.0); BLACK = (24.0, 24.0, 30.0); CHROME = (214.0, 218.0, 228.0); GOLD = (226.0, 184.0, 84.0)
RED = (206.0, 34.0, 40.0); CREAM = (236.0, 226.0, 200.0)
_m = load(NAME); _F = _m['faces']
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
SHELL = list(range(0, 16)); FRONT = 16; BACK = 17
HOOP_D = [i for i in range(18, 82) if _rgb(i) == (38, 38, 46)]; HOOP_L = [i for i in range(18, 82) if i not in HOOP_D]
LUGS = list(range(82, 382)); STICK = list(range(382, 388)); BEATER = list(range(388, 406))
AXN = np.array(_F[FRONT]['n']); FC = np.array(_F[FRONT]['P']).mean(0); BC = np.array(_F[BACK]['P']).mean(0)
_up = np.array([0.0, 1.0, 0.0]); _up = _up - (_up @ AXN) * AXN; _up /= np.linalg.norm(_up); _rt = np.cross(_up, AXN)
DEPTH = float(abs((FC - BC) @ AXN))


class BPt:
    __slots__ = ('x', 'y', 'z', 'a', 't')


def bp(x, y, z):
    p = BPt(); p.x, p.y, p.z = x, y, z; d = np.array([x, y, z]) - FC
    p.t = float(-(d @ AXN)) / DEPTH; p.a = math.atan2(float(d @ _rt), float(d @ _up)); return p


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


def head(j, f, nr=22, na=4):
    """Paint the front head from f(c); tuples are used flat (a drum head is matte)."""
    def g(c):
        r = f(c)
        return Flat(r, emit=True, spec=0.0) if isinstance(r, tuple) else r
    j.paint_disc(FRONT, g, nr=nr, na=na)


def shell(j, f, cell=0.02):
    """Paint the shell from f(p); tuple = lacquer, Flat as given, None keeps it."""
    if not callable(f): lac(j, SHELL, f); return
    def g(c):
        r = f(bp(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(SHELL, g, cell)


def kit(j, hoops=None, rims=None, lugs=None, stick=None, beater=None, back=None):
    if hoops is not None: lac(j, HOOP_D, hoops)
    if rims is not None: lac(j, HOOP_L, rims)
    if lugs is not None: lac(j, LUGS, lugs)
    if stick is not None: lac(j, STICK, stick)
    if beater is not None: lac(j, BEATER, beater)
    if back is not None: lac(j, BACK, back)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
