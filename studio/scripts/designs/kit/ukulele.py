"""UKULELE: a flat slab body (top quads 0,4..92 at z 0.1 facing the viewer, backs 1,5..93, sides), the neck (98-109)
under a dark fingerboard (110-115) with frets (116-129) and four strings (130-133), an ivory nut (134-139), the headstock
(140-166) with four tuners (167-238: black post, chrome, cream button), the soundhole rosette (239 cream ring, 240 dark
ring, 241 hole) and the bridge (242-247) with an ivory saddle (248-253). Today it is all natural wood; the fighter
colour is bubblegum pink."""
from paint import *
from rend import *

NAME = 'UKULELE'
COL = (255.0, 138.0, 178.0); DARK = (160.0, 62.0, 104.0)
PINK = COL; PINK_D = (214.0, 84.0, 134.0); PINK_L = (255.0, 200.0, 220.0); MAG = (176.0, 40.0, 100.0)
WOOD = (206.0, 123.0, 60.0); WOOD_S = (150.0, 82.0, 40.0); WOOD_B = (120.0, 65.0, 32.0); NECKW = (170.0, 90.0, 48.0)
BLACK = (24.0, 20.0, 24.0); WHITE = (246.0, 244.0, 240.0); CREAM = (242.0, 230.0, 204.0); FBC = (54.0, 36.0, 30.0)
SIDE, BACKK = 150.0 / 206.0, 120.0 / 206.0
TOPS = list(range(0, 94, 4)); BACKS = list(range(1, 94, 4))
SIDES = [i for i in range(0, 98) if i not in TOPS and i not in BACKS]
NECK = list(range(98, 110)); FB = list(range(110, 116)); FRETS = list(range(116, 130)); STRINGS = list(range(130, 134))
NUT = list(range(134, 140)); HEAD = list(range(140, 167))
POSTS = [i for k in range(4) for i in range(167 + 18 * k, 173 + 18 * k)]
CHROME = [i for k in range(4) for i in range(173 + 18 * k, 179 + 18 * k)]
BUTTONS = [i for k in range(4) for i in range(179 + 18 * k, 185 + 18 * k)]
RING, RING_IN, HOLE = 239, 240, 241
BRIDGE = list(range(242, 248)); SADDLE = list(range(248, 254))
_m = load(NAME); _F = _m['faces']
HX, HY, HR = 0.0, -0.2725, 0.123                 # soundhole centre and rosette outer radius
YB, YT = -0.991, -0.040

# the outline from the top quads' corners (right side, mirrored)
_pts = {}
for i in TOPS:
    for p in _F[i]['P']:
        y = round(p[1], 4); _pts[y] = max(_pts.get(y, 0.0), abs(p[0]))
_ys = sorted(_pts); _R = [(_pts[y], y) for y in _ys]
_poly = [(-x, y) for x, y in reversed(_R)] + _R
_poly = [_poly[-1]] + _poly
_SA = np.array(_poly[:-1]); _SB = np.array(_poly[1:]); _SD = _SB - _SA; _SL = np.maximum((_SD ** 2).sum(1), 1e-12)


class Pt:
    __slots__ = ('x', 'y', 'e', 'v', 'r', 'a')


def where(x, y):
    p = Pt(); p.x = x; p.y = y
    q = np.array([x, y]); t = np.clip(((q - _SA) * _SD).sum(1) / _SL, 0, 1)
    p.e = float(np.sqrt((((_SA + _SD * t[:, None]) - q) ** 2).sum(1)).min()); p.v = (y - YB) / (YT - YB)
    p.r = math.hypot(x - HX, y - HY); p.a = math.atan2(y - HY, x - HX)
    return p


def width(y):
    return float(np.interp(y, _ys, [_pts[v] for v in _ys]))


def job(): return Job(NAME)


def body(j, f, sides=None, back=None, cell=0.008):
    """The top from f(p) -> colour or Flat (p: x, y, e from the edge, v 0 bottom .. 1 neck, r/a round the soundhole).
    Sides take the colour at the edge (shaded) unless given; the back follows the sides unless given."""
    j.paint_quads(TOPS, lambda c: f(where(c.x, c.y)), cell)
    def shd(col, k): return Flat(shade(col.rgb, k), emit=col.emit) if isinstance(col, Flat) else shade(col, k)
    if sides is not None:
        if isinstance(sides, tuple): j.face(SIDES, shade(sides, SIDE))
        else: j.paint_quads(SIDES, lambda c: shd(sides(where(c.x, c.y)), SIDE), 0.03)
        if back is None: back = sides if isinstance(sides, tuple) else None
    if back is not None: j.face(BACKS, shade(back, BACKK))


def rosette(j, ring=None, inner=None):
    if ring is not None: j.face([RING], ring)
    if inner is not None: j.face([RING_IN], inner)


def head(j, col, buttons=None, posts=None):
    j.face(HEAD, col)
    if buttons is not None: j.face(BUTTONS, buttons)
    if posts is not None: j.face(POSTS, posts)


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
