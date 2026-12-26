"""The Cello's part map and shape helpers (same builder as the Violin): the outline of its plates (so colour can follow
the bouts and waist), f-holes, bridge, tailpiece with four fine tuners, endpin, and the bow's frog and tip (the bow's
stick and the strings are lines drawn by the game, not part of the model)."""
import sys
from paint import *
from rend import *

NAME = 'CELLO'
COL = (196.0, 84.0, 40.0); DARK = (112.0, 44.0, 18.0)
WOOD = (188.0, 84.0, 40.0)            # the varnished top as the game has it (nearly the fighter colour)
RIB, BK = 130.0 / 188.0, 104.0 / 188.0
ORANGE = (240.0, 112.0, 40.0)         # the fighter colour as bright enamel
EMBER = (255.0, 168.0, 72.0)
SPRUCE = (226.0, 178.0, 112.0)        # bare spruce / blonde varnish
CHOC = (92.0, 44.0, 28.0)             # dark old varnish
MAPLE = (228.0, 198.0, 148.0)
EBONY = (26.0, 22.0, 24.0)
BLACK = (22.0, 20.0, 26.0)
IVORY = (240.0, 232.0, 212.0)
WHITE = (246.0, 244.0, 238.0)
SILVER = (210.0, 210.0, 220.0)
GOLD = (226.0, 186.0, 96.0)
NAVY = (26.0, 32.0, 60.0)

ENDPIN = list(range(0, 6))
TOP = list(range(6, 62, 4)); BACK = list(range(7, 62, 4))
RIBS = sorted(set(range(6, 62)) - set(TOP) - set(BACK)) + [62, 63]
NECK = list(range(64, 70)); FB = list(range(70, 76)); PEGBOX = list(range(76, 82)); SCROLL = list(range(82, 92))
SCROLL_IN = list(range(92, 102)); PEGS = list(range(102, 126)); BRIDGE = list(range(126, 132)); TAIL = list(range(132, 138))
FHOLES = list(range(138, 144)); TUNER = list(range(144, 168)); FROG = list(range(168, 174)); TIP = list(range(174, 180))
CHIN = []
HEAD = PEGBOX + SCROLL
CELL = 0.012

_m = load(NAME); _F = _m['faces']
X0 = float(np.mean([p[0] for i in TOP for p in _F[i]['P']]))          # the centre seam
_right = [( _F[TOP[0]]['P'][1][0] - X0, _F[TOP[0]]['P'][1][1])] + [(_F[i]['P'][2][0] - X0, _F[i]['P'][2][1]) for i in TOP]
YB, YT = _right[0][1], _right[-1][1]                                   # bottom and top of the body
_poly = np.array([(0.0, YB)] + _right + [(0.0, YT)])                   # right half of the outline, bottom to top
_A = _poly[:-1]; _B = _poly[1:]; _D = _B - _A; _LEN = np.linalg.norm(_D, axis=1); _CUM = np.concatenate([[0], np.cumsum(_LEN)])
PERIM = float(_CUM[-1])
BRIDGE_Y = -0.366
_fa = np.array([0.106, -0.386]); _fb = np.array([0.076, -0.195])       # the right f-hole's stem (u, y)
WMAX = float(_poly[:, 0].max())


class Pt:
    """Where a point of a plate is on the violin: u (from the centre seam, + is the treble side), au = |u|, y, v (0 at the
    bottom of the body, 1 at the top), e (how far in from the outline), a (distance round the outline from the bottom
    centre), gx/gy (the direction inward from the nearest edge), f (distance to the nearer f-hole)."""
    __slots__ = ('x', 'y', 'u', 'au', 'v', 'e', 'a', 'gx', 'gy', 'f', 'side')


_cache = {}


def where(x, y):
    key = (round(x, 5), round(y, 5))
    p = _cache.get(key)
    if p: return p
    p = Pt(); p.x = x; p.y = y; p.u = x - X0; p.au = abs(p.u); p.side = 1 if p.u >= 0 else -1
    p.v = (y - YB) / (YT - YB)
    q = np.array([p.au, y])
    t = np.clip(np.sum((q - _A) * _D, 1) / (_LEN ** 2), 0, 1)
    near = _A + _D * t[:, None]; d = np.linalg.norm(near - q, axis=1)
    d[0] += 1e9 if p.au > 0.07 else 0            # the bottom and top ends count only near the middle
    k = int(np.argmin(d[1:-1])) + 1 if True else 0
    kk = int(np.argmin(d))
    p.e = float(d[kk]); p.a = float(_CUM[kk] + t[kk] * _LEN[kk])
    g = q - near[kk]; n = np.linalg.norm(g)
    p.gx, p.gy = (float(g[0] / n) * p.side, float(g[1] / n)) if n > 1e-9 else (0.0, 0.0)
    w = _fb - _fa; tt = min(1.0, max(0.0, float((q - _fa) @ w / (w @ w)))); p.f = float(np.linalg.norm(q - (_fa + w * tt)))
    _cache[key] = p
    return p


def tone(c, k):
    """Lighter (k > 0) or darker (k < 0) in OKLab lightness."""
    L, a, b = oklab(c); return from_oklab((min(1.0, max(0.0, L + k)), a, b))


def arch(col, p, amt=1.0):
    """The carved plate: a lighter tone where the arching rolls toward the light near the edge, a darker one on the
    far side (three flat tones, as the game's lacquer has)."""
    w = smooth((0.085 - p.e) / 0.06) if p.e > 0.012 else 0.0
    s = -(p.gx * -0.50 + p.gy * 0.86) * w
    if s > 0.42: return tone(col, 0.075 * amt)
    if s < -0.42: return tone(col, -0.07 * amt)
    return col


def vnoise(x, y, sc):
    x /= sc; y /= sc; i, j = math.floor(x), math.floor(y); fx, fy = smooth(x - i), smooth(y - j)
    a = h01(i, j); b = h01(i + 1, j); c = h01(i, j + 1); d = h01(i + 1, j + 1)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def job():
    return Job(NAME)


def body(j, f, ribs=None, back=None, gloss=0.0, cell=CELL):
    """Paint the plates from f(p) (p = where the cell is). Ribs follow the colour the top has at its edge unless given."""
    def ft(c):
        p = where(c.x, c.y); col = f(p)
        return arch(col, p, gloss) if gloss else col
    j.paint_quads(TOP, ft, cell)
    fr = (lambda p: ribs) if isinstance(ribs, tuple) else (ribs or f)
    j.paint_quads(RIBS, lambda c: shade(fr(where(c.x, c.y)), RIB), 0.03)
    fb_ = (lambda p: back) if isinstance(back, tuple) else (back or fr)
    j.paint_quads(BACK, lambda c: shade(fb_(where(c.x, c.y)), BK), 0.05)


def wood(j, col, parts):
    """Neck, pegbox, scroll in a varnish colour (ribs' shade, as the model has them)."""
    j.face(parts, shade(col, RIB))


def fittings(j, fb=None, tail=None, chin=None, pegs=None, bridge=None, tuner=None, fholes=None, glow=False, spec=None):
    for idx, col in ((FB, fb), (TAIL, tail), (CHIN, chin), (PEGS, pegs), (BRIDGE, bridge), (TUNER, tuner)):
        if col is not None: j.face(idx, col, spec=spec)
    if fholes is not None: j.face(FHOLES, fholes, emit=True)


def purfle(p, col, base, e0=0.022, e1=0.040):
    return col if e0 <= p.e < e1 else base


def show(designs, out, cols=3, r=120, k=2):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -24), (22, 0), (22, 24), (r, -24), (r, 24)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3)
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        H = max(big.shape[0], vs.shape[0] + b[0].shape[0] + 4)
        W = big.shape[1] + 6 + max(vs.shape[1], b[0].shape[1] * 3 + 8)
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6
        im[:vs.shape[0], x0:x0 + vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            im[vs.shape[0] + 4:vs.shape[0] + 4 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
