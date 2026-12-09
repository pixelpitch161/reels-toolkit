"""FLUTE: one straight silver tube (crown end to open foot end), a lip plate with the mouth hole, seven key cups in a row.
Joints are not modelled, so head joint / body / foot joint are placed by distance along the tube as on a real flute."""
import sys
from paint import *
from rend import *

NAME = 'FLUTE'
PARTS = dict(tube=[0], chim=[1, 2, 3, 4, 5, 6, 7])
CROWN = 10; BORE = 11; LIP = range(12, 18); HOLE = range(18, 24)
TOPS = [24, 40, 56, 72, 82, 92, 102]; UNDERS = [25, 41, 57, 73, 83, 93, 103]
FINGERS = [range(34, 40), range(50, 56), range(66, 72)]
COL = (222.0, 232.0, 246.0); DARK = (120.0, 134.0, 162.0)
SILVER = (212.0, 216.0, 228.0)            # the tube, as the game has it
CUP = (236.0, 238.0, 246.0); CHIM = (180.0, 182.0, 192.0); SKIN = (230.0, 186.0, 150.0)
WHITE = (250.0, 252.0, 255.0); PALE = (236.0, 243.0, 255.0)
SKY = (170.0, 196.0, 240.0)               # the fighter colour a step deeper, for shadow and steps
STEEL = (88.0, 108.0, 156.0); NAVY = (30.0, 42.0, 84.0); INK = (16.0, 20.0, 36.0)
BLACK = (22.0, 22.0, 28.0); WOOD = (40.0, 28.0, 26.0); GOLD = (236.0, 190.0, 96.0)

L = 1.996
S_LIP = (0.237, 0.322); S_HOLE = 0.280
S_HEAD = 0.62                              # where the head joint meets the body
S_FOOT = 1.654                             # where the foot joint starts (it carries the last key)
KEY_S = [0.958, 1.085, 1.211, 1.338, 1.464, 1.590, 1.717]
KD = np.array([0.0, 0.744, 0.668])        # the side of the tube the keys sit on
R = 0.032


def job():
    return Job(NAME, PARTS)


def sec(c):
    """Which joint a cell is on and how far along it (0 at its crown end, 1 at its foot end)."""
    if c.s < S_HEAD: return 'head', c.s / S_HEAD
    if c.s < S_FOOT: return 'body', (c.s - S_HEAD) / (S_FOOT - S_HEAD)
    return 'foot', (c.s - S_FOOT) / (L - S_FOOT)


def en(col, c=None, lit=None):
    """Enamel drawn as it should look: baked light and shadow round the tube, so pale colours stay bright.
    Pale colours shade toward blue, as ice does, so the fighter's ice blue does not read as plain white."""
    l = c.lit if lit is None else lit
    if min(col) > 190:
        t = mix(col, WHITE, 0.35) if l > 0.80 else col if l > 0.50 else mix(col, SKY, 0.40) if l > 0.20 else mix(col, SKY, 0.85) if l > -0.35 else mix(SKY, DARK, 0.6)
    else:
        t = mix(col, WHITE, 0.30) if l > 0.80 else col if l > 0.20 else mix(col, shade(col, 0.72), 0.6) if l > -0.35 else shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def met(col):
    return Flat(col, spec=0.9)


def tube(j, fn, ds=0.02, nk=1):
    """Paint the tube from fn(cell) -> None, a Flat, or a colour (drawn as enamel)."""
    def f(c):
        r = fn(c)
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(['tube'], f, ds=ds, nk=nk)


def keys(j, col, emit=False, which=range(7), chim=None):
    for k in which:
        j.face(TOPS[k], col, emit=emit, spec=0.0 if emit else 0.6); j.face(UNDERS[k], shade(col, 0.55), emit=False)
    ch = chim if chim is not None else shade(col, 0.78)
    j.paint([1 + k for k in which], lambda c: Flat(ch, emit=emit, spec=0.0))


def lip(j, col, emit=False):
    j.face(LIP, col, emit=emit, spec=0.0 if emit else 0.9)


def crown(j, col, emit=False):
    j.face(CROWN, col, emit=emit)


def bore(j, col, emit=True):
    j.face(BORE, col, emit=emit);


def hole(j, col, emit=True):
    j.face(HOLE, col, emit=emit)


def fingers(j, col, emit=False):
    for f in FINGERS: j.face(f, col, emit=emit)


def ring(j, s, col=SILVER, width=0.03, grow=1.22, emit=False):
    n0 = len(j.extra)
    j.ferrule(0, s, width, col, grow=grow, spec=0.0 if emit else 0.9)
    if emit:
        for f in j.extra[n0:]: f['emit'] = True


def joints(j, col=SILVER, emit=False, ends=True, width=0.03):
    """Rings where a real flute has them: at both joints and, if asked, at the crown and the foot end."""
    for s in (S_HEAD, S_FOOT): ring(j, s, col, width, emit=emit)
    if ends:
        ring(j, width / 2, col, width, emit=emit); ring(j, L - width / 2, col, width, emit=emit)


def ev(cols, k):
    k = min(1.0, max(0.0, k)); n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], k)


def show(designs, out, cols=3, r=128, k=3, sw=18):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); s1 = up(on_bg(crop(a[1])), 1); vs = up(on_bg(crop(a[2])), 2)
        b = [up(ball(x, COL), 3) for x in a[3:6]]
        side = [s1, vs]
        W2 = max(s1.shape[1], vs.shape[1], b[0].shape[1] * 3 + 8)
        H = max(big.shape[0], s1.shape[0] + vs.shape[0] + b[0].shape[0] + 12)
        im = np.zeros((H, big.shape[1] + 6 + W2, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6; y = 0
        for q in side:
            im[y:y + q.shape[0], x0:x0 + q.shape[1]] = q; y += q.shape[0] + 4
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            im[y:y + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
