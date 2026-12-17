"""BAGPIPES: the bag (0-143, quads, an egg about 0.85 long lying along A_LONG; today's cover is a dark navy and green
tartan coloured face by face), a display stand (144-164), three drones (tenor 165-245, tenor 246-326, bass 327-437:
black wood with silver mounts and black tops), two green tassels (438-451), the chanter (452-499, its sole 482-491,
holes 492-499) and the blowpipe (500-539, mouthpiece 530-539)."""
from paint import *
from rend import *

NAME = 'BAGPIPES'
COL = (64.0, 196.0, 88.0); DARK = (26.0, 104.0, 42.0)
GREEN = COL; GREEN_D = (26.0, 104.0, 42.0); GREEN_L = (150.0, 236.0, 160.0)
NAVY = (22.0, 34.0, 70.0); TEAL = (23.0, 52.0, 57.0); WATCH_G = (24.0, 70.0, 44.0); WATCH_D = (20.0, 44.0, 33.0)
BLACK = (18.0, 18.0, 22.0); WOOD = (30.0, 26.0, 28.0); SILVER = (206.0, 208.0, 218.0); WHITE = (240.0, 240.0, 236.0)
IVORY = (238.0, 228.0, 200.0); GOLD = (226.0, 186.0, 96.0); GREY = (120.0, 122.0, 128.0); BROWN = (92.0, 60.0, 36.0)
BAG = list(range(0, 144)); STAND = list(range(144, 165))
DRONES = [list(range(165, 246)), list(range(246, 327)), list(range(327, 438))]
TASSELS = list(range(438, 452)); CHANTER = list(range(452, 500)); BLOW = list(range(500, 540))
PIPES = [i for d in DRONES for i in d] + CHANTER + BLOW
_m = load(NAME); _F = _m['faces']
def _by(rgb, idx): return [i for i in idx if tuple(int(v) for v in _F[i]['rgb']) == rgb]
WOODS = _by((30, 26, 28), PIPES); MOUNTS = _by((206, 208, 218), PIPES); TOPS = _by((14, 10, 10), PIPES)
HOLES = list(range(492, 500)); MOUTH = list(range(530, 540)); SOLE = list(range(482, 492))
_P = np.concatenate([np.array(_F[i]['P']) for i in BAG]); BAG_C = _P.mean(0)
A_LONG = np.array([-0.712, -0.139, -0.688]); A_DEEP = np.array([-0.695, 0.0, 0.719])
A_LONG /= np.linalg.norm(A_LONG)
# the drones' axes: from the stock end to the top
def _axis(idx):
    P = np.concatenate([np.array(_F[i]['P']) for i in idx]); c = P.mean(0)
    w, v = np.linalg.eigh(np.cov((P - c).T)); a = v[:, 2]
    if a[1] < 0: a = -a
    s = (P - c) @ a
    return c, a, s.min(), s.max()
DRONE_AX = [_axis(d) for d in DRONES]


def job(): return Job(NAME)


class B:
    __slots__ = ('s', 'h', 'd', 'x', 'y', 'z', 'lit', 'n')


def bag(j, f, cell=0.012):
    """Paint the bag from f(b): b.s along the bag (-0.42 .. 0.42), b.h height from its middle (-0.24 .. 0.24), b.d depth."""
    def fn(c):
        b = B(); r = c.c - BAG_C; b.s = float(r @ A_LONG); b.h = float(r[1]); b.d = float(r @ A_DEEP)
        b.x, b.y, b.z = c.x, c.y, c.z; b.lit = c.lit; b.n = c.n
        return f(b)
    j.paint_quads(BAG, fn, cell)


def drones(j, wood=None, mounts=None, tops=None, emit_mounts=False, spec=None):
    if wood is not None: j.face([i for i in WOODS if i not in CHANTER + BLOW] if wood == 'drones' else WOODS, wood)
    if mounts is not None: j.face(MOUNTS, mounts, emit=emit_mounts, spec=spec)
    if tops is not None: j.face(TOPS, tops)


def along(j, idx, fn):
    """Recolour whole faces of pipes by fn(k), k 0 at the stock .. 1 at the top of their drone."""
    for di, d in enumerate(DRONES):
        c, a, s0, s1 = DRONE_AX[di]
        for i in d:
            if i not in idx: continue
            k = (float((np.mean(_F[i]['P'], 0) - c) @ a) - s0) / (s1 - s0)
            r = fn(k)
            if r is not None:
                if isinstance(r, Flat): j.face(i, r.rgb, emit=r.emit, spec=r.spec)
                else: j.face(i, r)


def sett(stripes):
    """A tartan sett: [(colour, width)], mirrored, repeating. Returns colour_at(x)."""
    seq = stripes + stripes[-2:0:-1]; tot = sum(w for _, w in seq)
    def at(x):
        x = x % tot; acc = 0.0
        for col, w in seq:
            acc += w
            if x < acc: return col
        return seq[-1][0]
    return at


def tartan(st, scale=1.0, off=(0.0, 0.0)):
    def f(b):
        a = st((b.s + off[0]) / scale); c = st((b.h + off[1]) / scale)
        return a if a == c else mix(a, c, 0.5)
    return f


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
