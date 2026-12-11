"""ORGAN (a baroque case: five bays of pipes between six columns, a stone gallery, a small front case with a clock): parts and helpers."""
import sys
from collections import namedtuple
from paint import *
from rend import *

NAME = 'ORGAN'
COL = (196.0, 52.0, 104.0); DARK = (112.0, 24.0, 58.0)
TIN = (204.0, 208.0, 218.0); WOOD = (96.0, 60.0, 38.0); WOOD_D = (64.0, 38.0, 24.0); STONE = (216.0, 206.0, 184.0); GOLD = (214.0, 172.0, 76.0)
BLACK = (28.0, 24.0, 32.0); WHITE = (244.0, 240.0, 232.0); PALE = (255.0, 150.0, 190.0); DEEP = (150.0, 34.0, 78.0); PLUM = (70.0, 16.0, 40.0)
BAYS = [list(range(6, 15, 2)), list(range(16, 27, 2)), list(range(28, 39, 2)), list(range(40, 51, 2)), list(range(52, 61, 2))]   # pipe bodies (tube ids)
SMALL = list(range(98, 111, 2))                                         # the seven pipes of the small front case
BODIES = [t for b in BAYS for t in b]
PANELS = [146, 217, 302, 387, 472]
SHAFTS = [61, 65, 69, 73, 77, 81]
_m = load(NAME)
def _by(*cols):
    s = {tuple(c) for c in cols}
    return [i for i, f in enumerate(_m['faces']) if tuple(int(x) for x in f['rgb']) in s]
F_STONE = _by((216, 206, 184)); F_WOOD = _by((96, 60, 38), (104, 70, 46), (118, 80, 54), (72, 49, 32)); F_WOOD_D = _by((64, 38, 24))
F_STATUE = _by((156, 116, 80), (166, 130, 98), (109, 81, 56), (124, 86, 58), (137, 103, 78), (86, 60, 40), (134, 94, 62))
F_CLOCK_RIM = _by((150, 110, 50), (196, 160, 80), (105, 77, 35)); F_CLOCK = _by((238, 232, 216), (166, 162, 151))
F_FEET = _by((167, 170, 178)); F_MOUTH = _by((26, 20, 26)); F_TOP = _by((18, 14, 18))


def job():
    j = Job(NAME, dict(pipes=BODIES, small=SMALL, shafts=SHAFTS, legs=[0, 1, 2, 3, 4], drums=[85, 89, 93]))
    j.info = {}
    xs = [float(j.tubes[t].bands[0].cA[0]) for t in BODIES]
    p = 0
    for b, bay in enumerate(BAYS):
        for k, t in enumerate(bay):
            j.info[t] = (p, b, k, len(bay)); p += 1
    for k, t in enumerate(SMALL): j.info[t] = (28 + k, 5, k, 7)
    return j


Pipe = namedtuple('Pipe', 'p bay k nb t y x X L small c')


def en(col, c, hi=None):
    """Paint as it should look, in four baked tones round a tube (gloss strip, face, side, shadow)."""
    if c.lit > 0.80: t = hi or (mix(col, (255, 248, 236), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.30: t = col
    elif c.lit > -0.25: t = shade(col, 0.82)
    else: t = shade(col, 0.62)
    return Flat(t, emit=True, spec=0.0)


def pipes(j, fn, small=True, ds=0.5, nk=1):
    """Paint the pipe bodies from fn(Pipe) -> colour (drawn as enamel), Flat, or None. Pipe: p 0..27 left to right (28.. the small case),
    bay 0..4 (5: small case), k and nb its place in the bay, t 0 foot .. 1 top, y, x, X -1..1 across the front, L its length."""
    def f(c):
        p, b, k, nb = j.info[c.tube]; x = float(c.ax[0])
        r = fn(Pipe(p, b, k, nb, c.t, float(c.ax[1]), x, x / 0.51, c.L, b == 5, c))
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(BODIES + (SMALL if small else []), f, ds=ds, nk=nk)


def tint(orig, col, ref=(96, 60, 38)):
    """col, made lighter or darker as the part's own colour is against the case wood."""
    k = (0.3 * orig[0] + 0.59 * orig[1] + 0.11 * orig[2]) / (0.3 * ref[0] + 0.59 * ref[1] + 0.11 * ref[2])
    return shade(col, min(1.5, max(0.55, k)))


def cy(i): return sum(p[1] for p in _m['faces'][i]['P']) / len(_m['faces'][i]['P'])
F_CASE = F_WOOD + F_WOOD_D
F_CROWN = [i for i in F_CASE if 855 <= i <= 992]                         # cornice and the three towers
F_LOWER = [i for i in F_CASE if i < 146 or i >= 993]                     # lower case and the small front case
F_COLS = [i for i in F_CASE if 146 <= i < 855]                           # the six columns with their bases and caps


def case(j, col, statues=None, emit=False, only=None):
    """Paint the wooden case (columns, cornice, towers, lower case, small case), or only the faces given."""
    for i in (F_CASE if only is None else only): j.face(i, tint(j.m['faces'][i]['rgb'], col), emit=emit)
    if statues is not None: figures(j, statues)


def tubes(j, sel, col):
    j.paint(sel, (lambda c: en(col(c) if callable(col) else col, c)), ds=0.5 if not callable(col) else 0.012)


def figures(j, col):
    for i in F_STATUE: j.face(i, tint(j.m['faces'][i]['rgb'], col, (156, 116, 80)))


def gallery(j, col):
    for i in F_STONE: j.face(i, col)


def panels(j, col, glow=True):
    j.face(PANELS, col, emit=glow)


def feet(j, col, mouths=None):
    j.face(F_FEET, col)
    if mouths is not None: j.face(F_MOUTH, mouths, emit=True)


def clock(j, face=None, rim=None):
    if face is not None: j.face(F_CLOCK, face, emit=True)
    if rim is not None: j.face(F_CLOCK_RIM, rim)


def show(designs, out, cols=3, r=128, k=2, sw=22):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -sw), (22, 0), (22, sw), (r, sw)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3); big2 = on_bg(crop(a[5]))
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        W = big.shape[1] + 6 + max(vs.shape[1] + 6 + big2.shape[1], b[0].shape[1] * 3 + 8)
        H = max(big.shape[0], max(vs.shape[0], big2.shape[0]) + 4 + b[0].shape[0])
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big; x0 = big.shape[1] + 6
        im[:vs.shape[0], x0:x0 + vs.shape[1]] = vs; im[:big2.shape[0], x0 + vs.shape[1] + 6:x0 + vs.shape[1] + 6 + big2.shape[1]] = big2
        y0 = max(vs.shape[0], big2.shape[0]) + 4
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4); im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
