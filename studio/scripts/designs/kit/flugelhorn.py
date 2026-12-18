"""FLUGELHORN (same builder as the Mellophone, brass, no separate inside funnel: the flare is two-sided). MELLOPHONE text below for reference: a silver marching mellophone, bell at +x pointing to the screen right, seen from the side. Faces:
VALVES 0-149 (3 x 50: casing 0-9, caps and stem 10-39, button 40-49), BELL 150-289 (the bell tube and flare, 10 rings
x 14 sides, two-sided so its paint also shows as the inside), THROAT 290 (dark), INSIDE 291-332 (the shiny inside of
the flare, 3 rings x 14), TUBING 333-1052 (wrap, leadpipe, slides; BRACE_HI 789-796), MOUTH 1053-1088 (mouthpiece,
dark cup 1079-1088), RING_BRACES 1089-1144. `bp(x, y, z)` gives bell coordinates: t 0 where the bell tube leaves the
wrap .. 1 at the rim, a the angle round the bell (0 = up, + toward the viewer), r its radius."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'FLUGELHORN'
COL = (150.0, 176.0, 140.0); DARK = (80.0, 100.0, 72.0)
SAGE = (150.0, 176.0, 140.0); SAGE_D = (84.0, 112.0, 78.0); SAGE_L = (204.0, 222.0, 194.0); MINT = (214.0, 234.0, 206.0)
BRASS = (228.0, 178.0, 72.0); BRASS_HI = (240.0, 200.0, 96.0); SILVER = (214.0, 218.0, 226.0); COPPER = (200.0, 112.0, 64.0)
BLACK = (24.0, 22.0, 26.0); WHITE = (246.0, 246.0, 242.0); GOLD = (240.0, 196.0, 96.0); CREAM = (240.0, 232.0, 210.0)
FOREST = (34.0, 64.0, 40.0); ROSE = (226.0, 140.0, 110.0); NAVY = (24.0, 30.0, 60.0)
_m = load(NAME); _F = _m['faces']
VALVES = list(range(0, 150)); CASINGS = [50 * k + i for k in range(3) for i in range(10)]
CAPS = [50 * k + i for k in range(3) for i in range(10, 40)]; BUTTONS = [50 * k + i for k in range(3) for i in range(40, 50)]
BELL = list(range(150, 302)); THROAT = 302; INSIDE = []
TUBING = [i for i in range(303, 687) if not 551 <= i <= 558]; BRACE_HI = list(range(551, 559))
MOUTH = list(range(687, 703)); CUP = list(range(703, 713)); RING_BRACES = list(range(713, 785))
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}
_bp = np.array([p for i in BELL for p in _F[i]['P']])
BX0, BX1 = float(_bp[:, 0].min()), float(_bp[:, 0].max())
BY = float(np.median([CENTRE[i][1] for i in BELL])); BZ = float(np.median([CENTRE[i][2] for i in BELL]))
_tp = np.array([CENTRE[i] for i in TUBING]); TX0, TX1 = float(_tp[:, 0].min()), float(_tp[:, 0].max())


class BP:
    __slots__ = ('t', 'a', 'r', 'x', 'y', 'z')


def bp(x, y, z):
    p = BP(); p.x, p.y, p.z = x, y, z; p.t = (x - BX0) / (BX1 - BX0)
    p.a = math.atan2(z - BZ, y - BY); p.r = math.hypot(z - BZ, y - BY); return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)


def en(col, lit):
    """Enamel / lacquer: the colour as it should look, lit by the face's normal."""
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.35 if sum(col) > 300 else 0.22)
    elif lit > 0.4: t = col
    elif lit > -0.15: t = shade(col, 0.82)
    else: t = shade(col, 0.62)
    return Flat(t, emit=True, spec=0.0)


def put(j, idx, col, spec=None):
    for i in ([idx] if isinstance(idx, int) else idx):
        r = col(CENTRE[i]) if callable(col) else col
        if r is None: continue
        if isinstance(r, Flat): j.face(i, r.rgb, emit=r.emit, spec=spec if spec is not None else r.spec)
        else: j.face(i, r, spec=spec)


def lac(j, idx, col):
    """Paint faces with a lacquer colour (a tuple, or f(centre) -> tuple) lit per face."""
    for i in ([idx] if isinstance(idx, int) else idx):
        r = col(CENTRE[i]) if callable(col) else col
        if r is None: continue
        f = en(r, float(np.array(_F[i]['n']) @ GLOSS)); j.face(i, f.rgb, emit=True, spec=0.0)


def bell(j, f, cell=0.03):
    """Paint the bell from f(p) (p from `bp`); a tuple is lacquered, a Flat used as given, None leaves it."""
    def g(c):
        r = f(bp(c.x, c.y, c.z))
        return en(r, c.lit) if isinstance(r, tuple) else r
    j.paint_quads(BELL, g, cell)


def inside(j, col):
    put(j, INSIDE, col)


def tubing(j, col, braces=True):
    """Tubing in one lacquer colour, or f(centre) -> colour."""
    lac(j, TUBING, col)
    if braces: lac(j, BRACE_HI + RING_BRACES, col if not callable(col) else (lambda c: col(c)))


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)


def inpoly(x, y, P):
    inside_ = False; n = len(P)
    for i in range(n):
        x0, y0 = P[i]; x1, y1 = P[(i + 1) % n]
        if (y0 > y) != (y1 > y) and x < x0 + (y - y0) * (x1 - x0) / (y1 - y0): inside_ = not inside_
    return inside_


def star(cx, cy, ro, ri=None, rot=math.pi / 2, n=5):
    ri = ri or ro * 0.42
    return [(cx + (ro if k % 2 == 0 else ri) * math.cos(rot + math.pi * k / n), cy + (ro if k % 2 == 0 else ri) * math.sin(rot + math.pi * k / n)) for k in range(2 * n)]


def horn(j, body, bell_col=None, inside_col=None, valves=None, buttons=None, caps=None):
    """Body lacquer on the tubing (and the bell unless bell_col), plus optional parts."""
    if body is not None: tubing(j, body)
    b = bell_col if bell_col is not None else body
    if b is not None:
        if callable(b) and not isinstance(b, Flat): bell(j, b)
        else: bell(j, lambda p: b)
    if inside_col is not None: put(j, INSIDE, inside_col)
    if valves is not None: lac(j, CASINGS, valves)
    if caps is not None: lac(j, CAPS, caps)
    if buttons is not None: put(j, BUTTONS, buttons)
