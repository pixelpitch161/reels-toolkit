"""TROMBONE: tenor trombone. Slide section (inner slides 0/3, outer slides 1/4, stockings 6/7, crook 8 with bumper and
plate, braces 9/11 with grip 10), mouthpiece 12, receivers 13/14, gooseneck + tuning slide (15, 16, 17, ferrules 18-21,
braces 22/23), the bell 24 (two-sided flare) with rim 25 and bell brace 26."""
from paint import *
from rend import *

NAME = 'TROMBONE'
PARTS = dict(inner=[0, 3], outer=[1, 4], recv=[2, 5], stock=[6, 7], crook=[8], brace=[9, 11], grip=[10], mouth=[12], mrecv=[13], brecv=[14],
             goose=[15], tuning=[16, 17], tferr=[18, 19, 20, 21], tbrace=[22, 23], bell=[24], rim=[25], bbrace=[26])
BUMPER = range(120, 126); PLATE = range(126, 132); TSB = [358, 359]; THROAT = 566
COL = (120.0, 240.0, 184.0); DARK = (44.0, 150.0, 104.0)
MINT = COL; PALE = (206.0, 255.0, 232.0); JADE = (38.0, 140.0, 100.0); TEAL = (16.0, 92.0, 86.0); DEEP = (10.0, 48.0, 44.0)
BRASS = (230.0, 182.0, 80.0); NICKEL = (214.0, 216.0, 226.0); CHROME = (236.0, 238.0, 244.0)
BLACK = (24.0, 24.0, 28.0); WHITE = (246.0, 246.0, 242.0); PEARL = (250.0, 248.0, 240.0); GOLD = (240.0, 196.0, 90.0)
ROSE = (226.0, 150.0, 120.0)
SLIDE = ['inner', 'outer', 'recv', 'stock', 'crook', 'brace', 'grip']
BACK = ['goose', 'tuning', 'tferr', 'tbrace', 'mrecv', 'brecv']
BELL_L = 0.997
NICKELS = ['stock', 'crook', 'tferr', 'mouth', 'mrecv', 'brecv']


def job():
    j = Job(NAME, PARTS); j.skin('bell'); return j


def fl(c):
    """How far out on the bell's flare: 0 at the narrow pipe, 1 at the rim (by radius)."""
    return min(1.0, max(0.0, (c.r - 0.015) / (0.157 - 0.015)))


def en(col, c, hi=None):
    """Enamel in four baked tones round the tube (gloss strip, face, side, shadow)."""
    if c.lit > 0.88: t = hi or mix(col, (255, 255, 255), 0.35)
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.84)
    else: t = shade(col, 0.64)
    return Flat(t, emit=True, spec=0.0)


def enamel(j, sel, col, **kw):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, **kw)


def met(col, spec=0.9):
    return Flat(col, spec=spec)


def metal(j, sel, col, spec=0.9):
    j.paint(sel, lambda c: Flat(col, spec=spec))


def inside(j, col, glow=True, fn=None):
    """The inside of the bell (seen face-on as the bell points at the camera)."""
    def f(c):
        k = fl(c)
        if k < 0.05: return None
        r = fn(c) if fn else col
        return None if r is None else r if isinstance(r, Flat) else Flat(r, emit=glow, spec=0.0 if glow else 0.8)
    j.paint('bell', f, side='in', ds=0.02)


def throat(j, col, emit=True):
    j.face(THROAT, col, emit=emit)


def rim(j, col, emit=False):
    j.paint('rim', lambda c: Flat(col, emit=emit, spec=0.0 if emit else 0.9))


def bumper(j, col, emit=False): j.face(BUMPER, col, emit=emit)
def plate(j, col, emit=False): j.face(PLATE, col, emit=emit)


def nickels(j, col, emit=False):
    j.paint(NICKELS, lambda c: Flat(col, emit=emit, spec=0.0 if emit else 0.9))


def show(designs, out, cols=3, r=128, k=2, sw=16):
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
