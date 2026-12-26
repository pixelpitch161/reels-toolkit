"""TIMPANI (a concert pedal kettledrum): its parts and helpers the designs share.
From the game's angle (yaw 24, looking down 16 degrees) the copper bowl faces the viewer and the head is a thin
ellipse on top; the gauge sits on the front of the collar."""
import sys
from paint import *
from rend import *

NAME = 'TIMPANI'
HEAD = 0; HEAD_RIM = list(range(1, 25)); HOOP = list(range(25, 121)); COLLAR = list(range(121, 145))
BOWL = list(range(145, 433)); BOTTOM = 433
RODS = list(range(434, 618)); LEGS = list(range(618, 684)); BASE = list(range(684, 697)); POST = list(range(697, 703))
PEDAL = list(range(703, 745)); SPRING = list(range(745, 751)); GAUGE = list(range(751, 777))
LUGS = [i for k in range(8) for i in range(451 + 23 * k, 457 + 23 * k)]        # the cast lugs under the hoop
ROD_STEMS = [i for i in RODS if i not in LUGS]
FEET = [i for a in (634, 656, 678) for i in range(a, a + 6)]
STRUTS = [i for i in LEGS if i not in FEET]
AX = np.array([0.0, 0.0, -0.064])                  # the bowl's axis (x, -, z)
Y_TOP, Y_BOT = 0.55, -0.155                        # the collar's top, the bowl's bottom
COL = (178.0, 184.0, 196.0); DARK = (92.0, 98.0, 112.0)
COPPER = (200.0, 108.0, 50.0); CHROME = (226.0, 230.0, 238.0); CALF = (237.0, 230.0, 218.0)
STEEL = (128.0, 142.0, 176.0)              # the fighter colour a shade deeper and bluer, so it reads as colour
BLUE = (86.0, 106.0, 152.0); PALE = (196.0, 204.0, 222.0); GUN = (58.0, 64.0, 80.0); NAVY = (30.0, 38.0, 62.0)
BLACK = (24.0, 22.0, 28.0); WHITE = (248.0, 248.0, 250.0); CREAM = (240.0, 234.0, 220.0)
GOLD = (236.0, 186.0, 92.0); STRAW = (226.0, 178.0, 96.0); RED = (214.0, 40.0, 36.0)
_s, _c = math.sin(math.radians(24)), math.cos(math.radians(24))
FRONT = np.array([-_s, _c])                         # model (x, z) toward the camera
RIGHT = np.array([_c, _s])                          # model (x, z) to the viewer's right


def job():
    return Job(NAME, {})


def en(col, c, hi=None):
    """Enamel as it should look on the bowl: baked tones by how the facet faces the light."""
    l = c.lit
    if sum(col) > 650:                              # whites shade toward the fighter's steel blue
        t = col if l > 0.35 else mix(col, STEEL, 0.30) if l > -0.05 else mix(col, STEEL, 0.6)
    elif l > 0.55: t = hi or mix(col, WHITE, 0.22 if sum(col) > 300 else 0.14)
    elif l > 0.15: t = col
    elif l > -0.20: t = shade(col, 0.84)
    else: t = shade(col, 0.68)
    return Flat(t, emit=True, spec=0.0)


def cop(c):
    """Copper drawn bright, as polished copper should look, keeping the hammered facet-to-facet variation."""
    k = (c.orig[0] - 185.0) / 50.0 if c.orig[0] > 150 else 0.0       # about -0.3 .. +0.7 across the facets
    t = (230.0, 134.0, 76.0) if c.lit > 0.55 else (204.0, 106.0, 54.0) if c.lit > 0.15 else (168.0, 82.0, 40.0) if c.lit > -0.2 else (126.0, 58.0, 30.0)
    t = mix(t, (244.0, 168.0, 108.0), max(0.0, k) * 0.32) if k > 0 else shade(t, 1 + k * 0.5)
    return Flat(t, emit=True, spec=0.0)


def met(col, spec=0.9):
    return Flat(col, spec=spec)


class TCell:
    __slots__ = ('fi', 'c', 'n', 'lit', 'P', 'x', 'y', 'z', 'h', 'az', 'u', 'w', 'orig')


def _bowl_coords(c):
    d = np.array([c.x - AX[0], c.z - AX[2]]); r = float(np.linalg.norm(d)) or 1e-9
    c.h = (c.y - Y_BOT) / (Y_TOP - Y_BOT)
    c.az = math.degrees(math.atan2(float(d @ RIGHT), float(d @ FRONT)))     # 0 facing the viewer, + to its right
    c.u = float(d @ RIGHT); c.w = float(d @ FRONT)


def _paint_tris(self, idxs, fn, cell=0.03):
    """Cut each face (a fan of triangles) into small triangles and call fn(cell) with x, y, z, h (0 bottom .. 1 collar
    top), az (degrees round the bowl, 0 toward the viewer), lit, and orig (the face's own colour)."""
    for fi in idxs:
        base = self.m['faces'][fi]; prev = self.F[fi]
        V = [np.array(p) for p in base['P']]; n = np.array(base['n']); out = []; any_ = False
        for k in range(1, len(V) - 1):
            A, B, C = V[0], V[k], V[k + 1]
            L = max(np.linalg.norm(B - A), np.linalg.norm(C - B), np.linalg.norm(A - C))
            N = max(1, math.ceil(L / cell - 1e-9))
            pt = lambda i, j: A + (B - A) * (i / N) + (C - A) * (j / N)
            for i in range(N):
                for j in range(N - i):
                    tris = [[pt(i, j), pt(i + 1, j), pt(i, j + 1)]]
                    if i + j < N - 1: tris.append([pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)])
                    for Q in tris:
                        c = TCell(); c.fi = fi; c.P = Q; c.c = sum(Q) / 3; c.n = n
                        c.x, c.y, c.z = (float(v) for v in c.c); c.lit = float(n @ GLOSS); c.orig = tuple(base['rgb'])
                        _bowl_coords(c)
                        r = fn(c); f = dict(prev) if isinstance(prev, dict) else dict(base)
                        f['P'] = [list(map(float, q)) for q in Q]
                        if r is not None: any_ = True; f = self._apply(f, r, c)
                        out.append(f)
        if any_: self.F[fi] = out


def _faces_by(self, idxs, fn):
    """Recolour whole faces from fn(cell) (no cutting): cell as in paint_tris, at the face's centre."""
    for fi in idxs:
        base = self.m['faces'][fi]; f = self.F[fi]
        if isinstance(f, list): continue
        c = TCell(); c.fi = fi; c.P = base['P']; c.c = np.mean(base['P'], 0); c.n = np.array(base['n'])
        c.x, c.y, c.z = (float(v) for v in c.c); c.lit = float(c.n @ GLOSS); c.orig = tuple(base['rgb']); _bowl_coords(c)
        r = fn(c)
        if r is not None: self.F[fi] = self._apply(dict(f), r, c)


Job.paint_tris = _paint_tris
Job.faces_by = _faces_by


def bowl(j, fn, cell=0.03, collar=True):
    """Paint the bowl (and the collar band) from fn(cell): a colour tuple is enamel, a Flat as given, None leaves it."""
    def f(c):
        r = fn(c)
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint_tris(BOWL + ([BOTTOM] if True else []), f, cell)
    if collar: j.paint_tris(COLLAR, f, cell)


def facets(j, fn, collar=True):
    """Recolour the bowl's hammered facets whole: fn(cell) -> colour (enamel), Flat or None."""
    def f(c):
        r = fn(c)
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.faces_by(BOWL + [BOTTOM] + (COLLAR if collar else []), f)


def copper_tone(c, col):
    """A colour carrying the facet-to-facet hammered variation of the original copper."""
    k = c.orig[0] / 200.0
    return tuple(min(255.0, v * k) for v in col)


def hoop(j, col, spec=0.9, emit=False):
    j.face(HOOP + HEAD_RIM[:0], col, spec=spec, emit=emit)


def rods(j, col, lugs=None, spec=0.9):
    j.face(ROD_STEMS, col, spec=spec); j.face(LUGS, lugs or col, spec=spec)


def legs(j, col, feet=None, spec=0.35):
    j.face(STRUTS, col, spec=spec); j.face(FEET, feet or col, spec=spec)


def base(j, col, spec=0.4):
    j.face(BASE, col, spec=spec)


def head(j, fn, nr=14, na=3):
    """Paint the head disc from fn(cell) (rho 0 centre .. 1 edge, ang, px, py)."""
    j.paint_disc(HEAD, fn, nr=nr, na=na, up=(0.0, 0.0, -1.0))


def show(designs, out, cols=4, r=118):
    """Review sheet: close-up at the view, VS-card size and the fight ball (designs: (name, model) pairs)."""
    tiles = []; labels = []
    def crop(x, pad=3):
        al = x[..., 3] > 0; ys, xs = np.where(al)
        return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, 0)])
        big = on_bg(crop(a[0])); vs = up(on_bg(crop(a[1])), 2); b = up(ball(a[2], COL), 2)
        H = big.shape[0] + 4 + max(vs.shape[0], b.shape[0]); W = max(big.shape[1], vs.shape[1] + 6 + b.shape[1])
        t = np.zeros((H, W, 3), np.uint8); t[:] = 30
        t[:big.shape[0], :big.shape[1]] = big; y = big.shape[0] + 4
        t[y:y + vs.shape[0], :vs.shape[1]] = vs; t[y:y + b.shape[0], vs.shape[1] + 6:vs.shape[1] + 6 + b.shape[1]] = b
        tiles.append(t); labels.append(name)
    sheet(tiles, cols, out, labels=labels)
