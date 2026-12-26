"""ELECTRIC (guitar): a flat solid body (slabs: top faces 0,4..28 at z 0.027, back 1,5..29, sides) with two horns
(top polygons 34 and 42, sides 36-41, 44-48), the neck (49-54) under a black fingerboard (55-60) with an ivory nut
(61-66), glowing frets (67-82) and white dot inlays (83-90), the headstock (91-98) with six tuners (99-134), two
pickups (135-140, 142-147; pole lines 141, 148), a knob (149-154), the bridge (155-160) and six saddles (161-196).
The whole guitar is painted yellow today; the fighter colour is electric green."""
from paint import *
from rend import *

NAME = 'ELECTRIC'
COL = (100.0, 255.0, 120.0); DARK = (40.0, 150.0, 60.0)
YEL = (255.0, 238.0, 70.0)                        # the guitar's own yellow finish (top as the game has it)
SIDE, BACKK = 210.0 / 255.0, 168.0 / 255.0         # sides and back are the finish in shade
GREEN = COL; GREEN_D = (40.0, 176.0, 74.0); MINT = (196.0, 255.0, 200.0)
BLACK = (22.0, 22.0, 26.0); WHITE = (244.0, 244.0, 240.0); CREAM = (240.0, 230.0, 200.0)
CHROME = (206.0, 210.0, 222.0); MAPLE = (236.0, 200.0, 140.0); ROSE = (60.0, 36.0, 30.0)
TOPS = list(range(0, 32, 4)); BACKS = list(range(1, 32, 4)); HORN_TOPS = [34, 42]; HORN_BACKS = [35, 43]
SIDES = [i for i in range(0, 34) if i % 4 in (2, 3)] + [32, 33] + [36, 37, 38, 39, 40, 41, 44, 45, 46, 47, 48]
NECK = list(range(49, 55)); FB = list(range(55, 61)); NUT = list(range(61, 67)); FRETS = list(range(67, 83)); DOTS = list(range(83, 91))
HEAD = list(range(91, 99)); TUNERS = list(range(99, 135)); PICKUPS = list(range(135, 141)) + list(range(142, 148)); POLES = [141, 148]
KNOB = list(range(149, 155)); BRIDGE = list(range(155, 161)); SADDLES = list(range(161, 197))
_m = load(NAME); _F = _m['faces']
ZT = 0.027

# the outline: the top edges of the side faces (minus the edges hidden under the horns), plus the gap between the horns
_seg = []
for i in SIDES:
    if i in (33, 36, 44): continue
    P = [np.array(p) for p in _F[i]['P'] if abs(p[2] - ZT) < 1e-3]
    if len(P) == 2: _seg.append((P[0][:2], P[1][:2]))
_seg.append((np.array([-0.067, -0.319]), np.array([0.080, -0.319])))
_SA = np.array([a for a, b in _seg]); _SB = np.array([b for a, b in _seg]); _SD = _SB - _SA; _SL = (_SD ** 2).sum(1)
YB, YT = -0.991, -0.040


class Pt:
    __slots__ = ('x', 'y', 'e', 'v')


def where(x, y):
    p = Pt(); p.x = x; p.y = y
    q = np.array([x, y]); t = np.clip(((q - _SA) * _SD).sum(1) / _SL, 0, 1)
    p.e = float(np.sqrt((((_SA + _SD * t[:, None]) - q) ** 2).sum(1)).min()); p.v = (y - YB) / (YT - YB)
    return p


class PCell:
    __slots__ = ('fi', 'P', 'c', 'n', 'x', 'y', 'z', 'lit', 'a', 'b')


def _paint_poly(self, idxs, fn, cell=0.02):
    """Cut a polygon face (a fan) into small triangles and colour each from fn(cell) (x, y, z, n)."""
    for fi in idxs:
        base = self.m['faces'][fi]; prev = self.F[fi]
        V = [np.array(p) for p in base['P']]; n = np.array(base['n']); out = []
        for k in range(1, len(V) - 1):
            A, B, C = V[0], V[k], V[k + 1]
            L = max(np.linalg.norm(B - A), np.linalg.norm(C - B), np.linalg.norm(A - C)); N = max(1, math.ceil(L / cell - 1e-9))
            pt = lambda i, j: A + (B - A) * (i / N) + (C - A) * (j / N)
            for i in range(N):
                for jj in range(N - i):
                    tris = [[pt(i, jj), pt(i + 1, jj), pt(i, jj + 1)]]
                    if i + jj < N - 1: tris.append([pt(i + 1, jj), pt(i + 1, jj + 1), pt(i, jj + 1)])
                    for Q in tris:
                        c = PCell(); c.fi = fi; c.P = Q; c.c = sum(Q) / 3; c.n = n; c.x, c.y, c.z = (float(v) for v in c.c); c.lit = float(n @ GLOSS)
                        r = fn(c); f = dict(prev) if isinstance(prev, dict) else dict(base)
                        f['P'] = [list(map(float, q)) for q in Q]
                        out.append(f if r is None else self._apply(f, r, c))
        self.F[fi] = out
Job.paint_poly = _paint_poly


def job(): return Job(NAME)


def body(j, f, sides=None, back=None, cell=0.012):
    """The body from f(p) -> colour or Flat (p = where the cell is: x, y, e from the edge, v 0 bottom .. 1 horn tips).
    Sides take the colour at the edge (shaded) unless given; the back follows the sides."""
    def ft(c): return f(where(c.x, c.y))
    j.paint_quads(TOPS, ft, cell); j.paint_poly(HORN_TOPS, ft, cell)
    def shd(col, k): return Flat(shade(col.rgb, k), emit=col.emit) if isinstance(col, Flat) else shade(col, k)
    fs = (lambda p: sides) if isinstance(sides, tuple) else (sides or f)
    def side(c):
        if abs(c.n[2]) > 0.5: return None
        return shd(fs(where(c.x, c.y)), SIDE)
    j.paint_quads(SIDES, side, 0.03)
    if back is not None: j.face(BACKS + HORN_BACKS, shade(back, BACKK))


def neck(j, col, head=True):
    j.face(NECK, shade(col, SIDE))
    if head: j.face(HEAD, col)


def glow(col): return Flat(col, emit=True)


def show(designs, out, cols=3, r=128, k=2, sw=26):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3)
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        W2 = max(vs.shape[1], b[0].shape[1] * 3 + 8)
        H = max(big.shape[0], vs.shape[0] + b[0].shape[0] + 8)
        im = np.zeros((H, big.shape[1] + 6 + W2, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6; y = 0
        im[y:y + vs.shape[0], x0:x0 + vs.shape[1]] = vs; y += vs.shape[0] + 4
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            im[y:y + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
