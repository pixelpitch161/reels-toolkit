"""CONTRABASS CLARINET: a metal "paperclip" standing upright: three tall silver runs (x -0.10, 0.0, 0.10) joined by a
U-bend at the bottom and a loop on top, the crook and black mouthpiece out to the left, two rods down the front, gold
pads on every run, a small bell curling forward at the bottom of the right run, and a long endpin.
Faces: BODY 0-119 (15 segments x 8), BELL 120-159, THROAT 160, CROOK 161-184, MOUTH 185-200, RODS 201-216,
PADS 217-264 (6-gons), PIN 265-272.
`cp(x, y, z)` gives s 0 at the crook joint .. 1 at the bell along the tube, run 0/1/2 (left to right, -1 on a bend),
h 0 bottom .. 1 top of the runs, a the angle round the tube (0 = front)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'CONTRABASS CLARINET'
COL = (24.0, 124.0, 132.0); DARK = (10.0, 58.0, 64.0)
TEAL = (24.0, 124.0, 132.0); TEAL_D = (10.0, 58.0, 64.0); TEAL_HI = (70.0, 200.0, 200.0); AQUA = (150.0, 240.0, 230.0)
SILVER = (214.0, 216.0, 226.0); SILVER_HI = (226.0, 228.0, 239.0); GOLD = (226.0, 204.0, 148.0); BRASS = (232.0, 182.0, 88.0)
BLACK = (22.0, 22.0, 24.0); WHITE = (246.0, 246.0, 242.0); RED = (204.0, 40.0, 36.0); NAVY = (20.0, 30.0, 70.0)
COPPER = (196.0, 110.0, 60.0); ORANGE = (255.0, 120.0, 20.0); ROPE = (214.0, 186.0, 130.0); FOG = (196.0, 214.0, 214.0)
_m = load(NAME); _F = _m['faces']
BODY = list(range(0, 120)); BELL = list(range(120, 160)); THROAT = 160; CROOK = list(range(161, 185)); MOUTH = list(range(185, 201))
RODS = list(range(201, 217)); PADS = list(range(217, 265)); PIN = list(range(265, 273))
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}

# the body's centre line (same as the builder), crook end first, then the bell's
def _arc(cx, cy, r, a0, a1, n): return [[cx + r * math.cos(a0 + (a1 - a0) * i / n), cy + r * math.sin(a0 + (a1 - a0) * i / n), 0.0] for i in range(n + 1)]
_P = [[-0.10, 0.50, 0.0], [-0.10, -0.62, 0.0]] + _arc(-0.05, -0.62, 0.05, math.pi, 2 * math.pi, 6)[1:] + [[0.0, 0.62, 0.0]] \
    + _arc(0.05, 0.62, 0.05, math.pi, 0.0, 6)[1:] + [[0.10, -0.56, 0.0]]
_P += [[0.10, -0.62, 0.02], [0.10, -0.65, 0.07], [0.10, -0.63, 0.12], [0.10, -0.58, 0.16], [0.10, -0.52, 0.18]]
_P = np.array(_P); _L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(_P, axis=0), axis=1))]; LEN = float(_L[-1])
SB = float(_L[15]) / LEN   # where the bell starts


class CPt:
    __slots__ = ('s', 'run', 'h', 'a', 'x', 'y', 'z')


def cp(x, y, z):
    p = CPt(); p.x, p.y, p.z = x, y, z; q = np.array([x, y, z]); best = (9, 0, 0)
    for i in range(len(_P) - 1):
        a, b = _P[i], _P[i + 1]; d = b - a; t = float(np.clip((q - a) @ d / (d @ d), 0, 1)); e = np.linalg.norm(q - a - t * d)
        if e < best[0]: best = (e, i, t)
    _, i, t = best; p.s = float((_L[i] + t * (_L[i + 1] - _L[i])) / LEN)
    p.run = 0 if i == 0 else 1 if i == 7 else 2 if i == 14 else -1
    p.h = (y + 0.67) / 1.34
    o = _P[i] + t * (_P[i + 1] - _P[i]); r = q - o; p.a = math.atan2(float(r[0]) if abs(_P[i + 1][1] - _P[i][1]) > abs(_P[i + 1][0] - _P[i][0]) else float(r[1]), float(r[2]))
    return p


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
    """Paint body and bell (and crook if asked) from f(p) (p from `cp`); tuple = lacquer, Flat as given, None leaves it."""
    def g(c):
        r = f(cp(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(parts or (BODY + BELL), g, cell)


def horn(j, body=None, bell=None, crook=None, pads=None, rods=None, pin=None, mouth=None, throat=None):
    if body is not None: lac(j, BODY, body)
    if bell is not None: lac(j, BELL, bell)
    if crook is not None: lac(j, CROOK, crook)
    if pads is not None: lac(j, PADS, pads)
    if rods is not None: lac(j, RODS, rods)
    if pin is not None: lac(j, PIN, pin)
    if mouth is not None: lac(j, MOUTH, mouth)
    if throat is not None: put(j, THROAT, throat)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
