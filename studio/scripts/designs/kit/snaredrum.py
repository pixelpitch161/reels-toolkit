"""SNARE DRUM: a 14-inch snare tipped 20 deg toward the camera. Shell faces 0-71 (24 round x 3 rows, cherry sparkle =
the fighter colour (255,48,128) with darker flecks), two chrome triple-flange hoops (top 72-167, bottom 168-263), the
white batter head (24 fan triangles 264-287, the big oval you see), the snare head underneath (288-311), ten lugs
(312-671, 36 faces each: body 0-5, end caps 6-15, rods 16-23, rod heads 24-35), the black strainer (672-677) with its
chrome lever (678-689), the butt plate (690-695), the vent badge (696-701) and two hickory sticks (702-753).
`sh(x, y, z)` gives shell coordinates: h 0 at the bottom edge .. 1 at the top, az the angle round the drum (0 at the
front you see, + to the screen right)."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'SNARE DRUM'
COL = (255.0, 48.0, 128.0); DARK = (150.0, 18.0, 70.0)
PINK = (255.0, 48.0, 128.0); PINK_D = (150.0, 18.0, 70.0); PINK_L = (255.0, 150.0, 196.0); BLUSH = (255.0, 214.0, 230.0)
BLACK = (24.0, 22.0, 28.0); WHITE = (246.0, 244.0, 240.0); PEARL = (236.0, 232.0, 222.0); HEADC = (240.0, 236.0, 226.0)
CHROME = (214.0, 218.0, 228.0); CHROME_D = (150.0, 154.0, 166.0); GOLD = (236.0, 186.0, 92.0); BRASS = (214.0, 168.0, 80.0)
MAPLE = (220.0, 168.0, 104.0); MAPLE_D = (170.0, 112.0, 60.0); NAVY = (28.0, 34.0, 72.0); HICKORY = (226.0, 192.0, 140.0)
_m = load(NAME); _F = _m['faces']
SHELL = list(range(0, 72)); HOOP_T = list(range(72, 168)); HOOP_B = list(range(168, 264)); HOOPS = HOOP_T + HOOP_B
HEAD = list(range(264, 288)); UNDER = list(range(288, 312))
LUGS = list(range(312, 672)); LUG_BODY = [312 + 36 * k + i for k in range(10) for i in range(6)]
LUG_CAPS = [312 + 36 * k + i for k in range(10) for i in range(6, 16)]
RODS = [312 + 36 * k + i for k in range(10) for i in range(16, 36)]
STRAINER = list(range(672, 678)) + list(range(690, 696)); LEVER = list(range(678, 690)); BADGE = list(range(696, 702))
STICKS = list(range(702, 754))
_rgb = lambda i: tuple(int(v) for v in _F[i]['rgb'])
TIPS = [i for i in STICKS if _rgb(i) == (196, 150, 96)]; SHAFTS = [i for i in STICKS if i not in TIPS]
HOOP_DIM = [i for i in HOOPS if _rgb(i) == (150, 154, 166)]
CENTRE = {i: np.array(_F[i]['P']).mean(0) for i in range(len(_F))}

AXIS = np.array([0.0, math.cos(math.radians(20)), math.sin(math.radians(20))])
_sp = np.array([p for i in SHELL for p in _F[i]['P']]); _h = _sp @ AXIS
H0, H1 = float(_h.min()), float(_h.max())
AXC = _sp.mean(0) - ((_sp.mean(0)) @ AXIS) * AXIS            # a point on the axis
FRONT = np.array([0.0, -AXIS[2], AXIS[1]]); FRONT = FRONT - (FRONT @ AXIS) * AXIS; FRONT /= np.linalg.norm(FRONT)
RIGHT = np.cross(AXIS, FRONT)                                 # +x
HC = np.mean([_F[i]['P'][0] for i in HEAD], 0)                # the head's centre (each fan's first corner)
HR = float(np.mean([np.linalg.norm(np.array(_F[i]['P'][1]) - HC) for i in HEAD]))
if RIGHT[0] < 0: RIGHT = -RIGHT


AZ0 = 0.17                                                    # so az 0 is the middle of the drum on screen


class SP:
    __slots__ = ('h', 'az', 'u', 'x', 'y', 'z', 'lit', 'sx')


def sh(x, y, z):
    q = np.array([x, y, z]); p = SP(); p.x, p.y, p.z = x, y, z
    p.h = (float(q @ AXIS) - H0) / (H1 - H0)
    d = q - AXC - ((q - AXC) @ AXIS) * AXIS
    p.az = math.atan2(float(d @ RIGHT), float(d @ FRONT)) + AZ0; p.az = (p.az + math.pi) % (2 * math.pi) - math.pi
    p.u = p.az / math.pi; p.sx = math.sin(p.az)
    return p


def job(): return Job(NAME)
def glow(c): return Flat(c, emit=True)


def lac(col, p, n):
    """Gloss lacquer on the shell: the colour as it should look with a highlight strip and shaded sides."""
    lit = float(np.array(n) @ GLOSS)
    if lit > 0.9: t = mix(col, (255, 255, 255), 0.35 if sum(col) > 300 else 0.18)
    elif lit > 0.4: t = col
    elif lit > -0.15: t = shade(col, 0.84)
    else: t = shade(col, 0.64)
    return Flat(t, emit=True, spec=0.0)


def shell(j, f, cell=0.03):
    """Paint the shell from f(p) (p from `sh`); a tuple is lacquered, a Flat is used as given, None leaves it."""
    def g(c):
        p = sh(c.x, c.y, c.z); r = f(p) if callable(f) else f
        if r is None: return None
        n = (c.c - AXC) - ((c.c - AXC) @ AXIS) * AXIS; n = n / np.linalg.norm(n)
        return lac(r, p, n) if isinstance(r, tuple) else r
    if not callable(f):
        for i in SHELL:
            n = CENTRE[i] - AXC; n = n - (n @ AXIS) * AXIS; n /= np.linalg.norm(n)
            r = lac(f, None, n) if isinstance(f, tuple) else f
            j.face(i, r.rgb, emit=r.emit, spec=r.spec)
        return
    j.paint_quads(SHELL, g, cell)


def put(j, idx, col, spec=None):
    if isinstance(col, Flat): j.face(idx, col.rgb, emit=col.emit, spec=spec)
    else: j.face(idx, col, spec=spec)


def hoops(j, col, dim=0.7, which=HOOPS, spec=None):
    for i in which:
        put(j, i, (shade(col.rgb, dim) if isinstance(col, Flat) else shade(col, dim)) if i in HOOP_DIM else col, spec)


class HCell:
    __slots__ = ('rho', 'px', 'py', 'ang', 'x', 'y', 'z', 'c')


HUP = AXIS.copy()                                             # placeholder, replaced below
_hn = np.array(_F[HEAD[0]]['n']); _hn = _hn if _hn @ AXIS > 0 else -_hn
HUP = np.array([0.0, 0.0, -1.0]); HUP = HUP - (HUP @ _hn) * _hn; HUP /= np.linalg.norm(HUP)   # away from the viewer
HRIGHT = np.cross(HUP, _hn)
if HRIGHT[0] < 0: HRIGHT = -HRIGHT


def head(j, f, nr=14, na=3, which=None):
    """Paint the batter head from f(c): rho 0 centre .. 1 rim, px +right, py +back (away from the viewer, up the
    screen), ang = atan2(py, px). A tuple is used flat."""
    for fi in which or HEAD:
        base = _F[fi]; prev = j.F[fi]
        C, A, B = [np.array(p) for p in base['P']]
        out = []; any_ = False
        for ia in range(na):
            E0 = A + (B - A) * (ia / na); E1 = A + (B - A) * ((ia + 1) / na)
            for ir in range(nr):
                r0, r1 = ir / nr, (ir + 1) / nr
                Q = [C + r0 * (E0 - C), C + r1 * (E0 - C), C + r1 * (E1 - C), C + r0 * (E1 - C)]
                if ir == 0: Q = [C, Q[1], Q[2]]
                c = HCell(); c.c = sum(Q) / len(Q); d = c.c - HC
                c.rho = float(np.linalg.norm(d)) / HR; c.px = float(d @ HRIGHT) / HR; c.py = float(d @ HUP) / HR
                c.ang = math.atan2(c.py, c.px); c.x, c.y, c.z = (float(v) for v in c.c)
                r = f(c) if callable(f) else f
                g = dict(prev) if isinstance(prev, dict) else dict(prev[0]); g['P'] = [list(map(float, q)) for q in Q]
                if r is not None: any_ = True; g = j._apply(g, r, c)
                out.append(g)
        if any_: j.F[fi] = out


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)


def inpoly(x, y, P):
    """Point in polygon (list of (x, y))."""
    inside = False; n = len(P)
    for i in range(n):
        x0, y0 = P[i]; x1, y1 = P[(i + 1) % n]
        if (y0 > y) != (y1 > y) and x < x0 + (y - y0) * (x1 - x0) / (y1 - y0): inside = not inside
    return inside


def star(n=5, ro=1.0, ri=0.42, rot=math.pi / 2):
    return [((ro if k % 2 == 0 else ri) * math.cos(rot + math.pi * k / n), (ro if k % 2 == 0 else ri) * math.sin(rot + math.pi * k / n)) for k in range(2 * n)]


def lugs(j, col, rods=None, spec=None):
    put(j, LUG_BODY, col, spec); put(j, LUG_CAPS, col.rgb if isinstance(col, Flat) else shade(col, 0.8), spec)
    if rods is not None: put(j, RODS, rods, spec)


def sticks(j, col, tip=None):
    put(j, SHAFTS, col); put(j, TIPS, tip if tip is not None else col)
