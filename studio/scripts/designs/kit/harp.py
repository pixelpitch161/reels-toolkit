"""HARP: gold column (tube 0) with a capital box (42-47) and a base box (48-53); the soundbox (tube 1, six-sided, tapering
from the base to the top; faces 5 and 0 face the camera, 4 is the narrow side toward the column); the curved neck
(tube 2); a wooden plinth (124-129) with seven gold pedals (130-171). The model has no strings: `strings` adds them."""
from paint import *
from rend import *

NAME = 'HARP'
PARTS = dict(column=[0], box=[1], neck=[2])
CAPITAL = range(42, 48); CBASE = range(48, 54); BOXEND = 60; PLINTH = range(124, 130)
PEDALS = [range(130 + 6 * i, 136 + 6 * i) for i in range(7)]; ALLPEDALS = range(130, 172)
COL = (244.0, 228.0, 190.0); DARK = (166.0, 146.0, 104.0)
CREAM = COL; IVORY = (252.0, 246.0, 230.0); WHITE = (252.0, 252.0, 250.0)
WOOD = (214.0, 160.0, 104.0); NECKW = (200.0, 146.0, 90.0); GOLD = (226.0, 186.0, 96.0); GOLD_HI = (244.0, 212.0, 130.0)
WALNUT = (92.0, 58.0, 38.0); EBONY = (30.0, 26.0, 28.0); BLACK = (20.0, 20.0, 24.0); SILVER = (210.0, 214.0, 224.0)
MAPLE = (232.0, 196.0, 140.0); NAVY = (26.0, 32.0, 60.0); RED = (196.0, 40.0, 44.0)
_m = load(NAME)
BOX_A = np.array([-0.23298289, -0.74223336, -0.03878829]); BOX_B = np.array([0.49074456, 0.27440941, -0.03878829])
_ax = BOX_B - BOX_A; BOX_L = float(np.linalg.norm(_ax)); BOX_T = _ax / BOX_L
BOX_P = np.array([-BOX_T[1], BOX_T[0], 0.0])        # across the soundbox, toward the column side
R0, R1 = 0.14407, 0.06095


def job():
    return Job(NAME, PARTS)


def boxuv(c):
    """(t, a): t 0 at the base .. 1 at the top of the soundbox; a -1 .. 1 across its face, +1 toward the column."""
    d = c.c - BOX_A; t = float(d @ BOX_T) / BOX_L
    r = R0 + (R1 - R0) * min(1, max(0, t))
    return t, float(d @ BOX_P) / r


def en(col, c, hi=None):
    if c.lit > 0.85: t = hi or mix(col, WHITE, 0.30)
    elif c.lit > 0.30: t = col
    elif c.lit > -0.25: t = shade(col, 0.86)
    else: t = shade(col, 0.68)
    return Flat(t, emit=True, spec=0.0)


def flat_face(col, n, emit=True):
    """A loose face (box sides) baked by its normal."""
    l = float(np.array(n) @ GLOSS)
    t = mix(col, WHITE, 0.25) if l > 0.85 else col if l > 0.3 else shade(col, 0.86) if l > -0.25 else shade(col, 0.68)
    return t


def faces(j, idx, col, emit=True, spec=None):
    for i in idx:
        f = j.F[i]
        if isinstance(f, list): continue
        f['rgb'] = [float(x) for x in (flat_face(col, f['n']) if emit else col)]; f['emit'] = emit
        if spec is not None: f['spec'] = spec


def paint(j, sel, fn, **kw):
    def f(c):
        r = fn(c) if callable(fn) else fn
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, **kw)


def met(col, spec=0.9): return Flat(col, spec=spec)


def gold_parts(j, col, emit=False):
    """Column, capital, base box and pedals."""
    if emit:
        paint(j, 'column', col); faces(j, list(CAPITAL) + list(CBASE) + list(ALLPEDALS), col)
    else:
        j.paint('column', lambda c: met(col)); j.face(list(CAPITAL) + list(CBASE) + list(ALLPEDALS), col, emit=False, spec=0.9)


def wood(j, col, box=True, neck=True, plinth=True):
    if box: paint(j, 'box', col); faces(j, [BOXEND], col)
    if neck: paint(j, 'neck', col)
    if plinth: faces(j, PLINTH, col)


NECK_PTS = None
def _neck_y(j, x):
    global NECK_PTS
    if NECK_PTS is None:
        t = j.tubes[2]; NECK_PTS = sorted([(float(b.cA[0]), float(b.cA[1])) for b in t.bands] + [(float(t.bands[-1].cB[0]), float(t.bands[-1].cB[1]))])
    xs = [p[0] for p in NECK_PTS]; ys = [p[1] for p in NECK_PTS]
    return float(np.interp(x, xs, ys))


def strings(j, col_of=lambda i: (240, 234, 220), n=12, w=0.009, emit=True):
    """Strings from the neck down to the soundbox, in the plane of the frame (in front of nothing)."""
    x0, x1 = -0.36, 0.42; z = -0.04
    for i in range(n):
        x = x0 + (x1 - x0) * (i + 0.5) / n
        top = _neck_y(j, x) - 0.035
        bot = BOX_A[1] + (x - BOX_A[0]) * (BOX_T[1] / BOX_T[0])
        if top - bot < 0.05: continue
        P = [(x - w, bot, z), (x + w, bot, z), (x + w, top, z), (x - w, top, z)]
        j._add(P, col_of(i), None, spec=0.0, normal=np.array([0, 0, 1.0]), two=True, emit=emit)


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
