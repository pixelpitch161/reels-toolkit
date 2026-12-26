"""PICCOLO: a short black wooden (grenadilla) tube with silver fittings, crown to foot along one straight axis.
Head joint (crown cap, cap ring, four sculpted wood sections, lip plate with the mouth hole), tenon ring, body
(short collar section + long tapering body), foot ring. Keys: an axle rod on three posts, seven cups with arms, a lever."""
from paint import *
from rend import *

NAME = 'PICCOLO'
WOOD_T = [2, 3, 4, 5, 7, 8]; HEAD_T = [2, 3, 4, 5]; BODY_T = [7, 8]
RINGS_T = [0, 1, 6, 9]
CUPS_T = [16, 18, 20, 22, 24, 26, 28]; ARMS_T = [17, 19, 21, 23, 25, 27, 29]
CUP_TOP = [156, 173, 190, 207, 224, 241, 258]
ARM_ENDS = [167, 168, 184, 185, 201, 202, 218, 219, 235, 236, 252, 253, 269, 270]
ROD_T = [12, 13, 14, 15]; ROD_F = [132, 133, 138, 139, 144, 145, 150, 151]
LEVER_T = [30, 31, 32, 33]; LEVER_F = [275, 276, 281, 282, 287, 288, 293]
RING_F = [10, 21, 72, 73, 104]; CROWN = 10; BORE = 105
LIP_T = [10]; LIP_TOP = 106; HOLE_T = [11]; HOLE_F = 121
PARTS = dict(wood=WOOD_T, head=HEAD_T, body=BODY_T, rings=RINGS_T, cups=CUPS_T, arms=ARMS_T, rod=ROD_T, lever=LEVER_T, lip=LIP_T, hole=HOLE_T)

COL = (248.0, 240.0, 144.0); DARK = (150.0, 140.0, 60.0)
BLACKWOOD = (34.0, 30.0, 34.0); SILVER = (205.0, 210.0, 220.0)
OCHRE = (204.0, 156.0, 58.0); AMBER = (168.0, 104.0, 30.0); HONEY = (226.0, 186.0, 80.0)
CREAM = (250.0, 246.0, 222.0); IVORY = (240.0, 232.0, 206.0); WHITE = (252.0, 252.0, 250.0)
BLACK = (20.0, 19.0, 22.0); COAL = (46.0, 44.0, 50.0); GRAPHITE = (78.0, 80.0, 88.0)
GOLD = (226.0, 170.0, 60.0); PINK = (236.0, 140.0, 150.0); RED = (200.0, 50.0, 44.0)
GLOW = (255.0, 250.0, 200.0)

C0 = np.array([-0.698, 0.587, -0.405]); C1 = np.array([0.692, -0.580, 0.397])
AX = (C1 - C0); L = float(np.linalg.norm(AX)); AX = AX / L


def gpos(p):
    """0 at the crown, 1 at the foot."""
    return float((np.asarray(p) - C0) @ AX) / L


_m = load(NAME)
def _cen(i): return np.mean(np.array(_m['faces'][i]['P']), 0)
KEY_G = [gpos(_cen(i)) for i in CUP_TOP]
LIP_G = gpos(_cen(LIP_TOP))
_kd = _cen(CUP_TOP[3]) - C0; _kd -= (_kd @ AX) * AX; KD = _kd / np.linalg.norm(_kd)
KW = np.cross(AX, KD)
TENON = (gpos(_cen(72)) + gpos(_cen(73))) / 2
G_HEAD_END = min(gpos(_cen(72)), gpos(_cen(73)))
G_BODY = max(gpos(_cen(72)), gpos(_cen(73)))


def ang(c):
    """Angle round the tube in degrees: 0 on the key side, +/-180 underneath."""
    d = c.c - C0; d = d - (d @ AX) * AX
    return math.degrees(math.atan2(d @ KW, d @ KD))


def job():
    return Job(NAME, PARTS)


def en(col, c=None, lit=None):
    """Enamel drawn as it should look: baked light and shadow round the tube. Yellows shade to warm ochre, not grey."""
    l = c.lit if lit is None else lit
    L_, C_, h_ = lch(col)
    if L_ > 0.80:
        sh = mix(col, OCHRE, 0.55) if h_ < 130 and C_ > 0.05 else mix(col, (150, 150, 160), 0.6)
        t = mix(col, WHITE, 0.45) if l > 0.80 else col if l > 0.40 else mix(col, sh, 0.55) if l > -0.30 else sh
    else:
        t = mix(col, WHITE, 0.25) if l > 0.80 else col if l > 0.20 else mix(col, shade(col, 0.72), 0.6) if l > -0.35 else shade(col, 0.64)
    return Flat(t, emit=True, spec=0.0)


def met(col, spec=0.9):
    return Flat(col, spec=spec)


def wood(j, fn, ds=0.02, nk=1, which='wood'):
    """Paint the wooden tube from fn(cell) -> None, a Flat/Lac, or a colour (drawn as enamel). Cells get c.g (0 crown, 1 foot)."""
    def f(c):
        c.g = gpos(c.c); r = fn(c)
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint([which] if isinstance(which, str) else which, f, ds=ds, nk=nk)


def rings(j, col, emit=False, spec=0.9):
    j.paint(['rings'], lambda c: Flat(col, emit=emit, spec=0.0 if emit else spec)); j.face(RING_F, col, emit=emit, spec=0.0 if emit else spec)


def crown(j, col, emit=False):
    j.paint([0], lambda c: Flat(col, emit=emit, spec=0.0 if emit else 0.9)); j.face([10, 21], col, emit=emit)


def keys(j, col, emit=False, arms=None, rod=None, which=range(7)):
    spec = 0.0 if emit else 0.7
    for k in which:
        j.paint([CUPS_T[k]], lambda c: Flat(shade(col, 0.8), emit=emit, spec=spec)); j.face(CUP_TOP[k], col, emit=emit, spec=spec)
    a = col if arms is None else arms
    j.paint([ARMS_T[k] for k in which], lambda c: Flat(a, emit=emit, spec=spec)); j.face([ARM_ENDS[2 * k + i] for k in which for i in (0, 1)], a, emit=emit)
    if rod is not False:
        r = a if rod is None else rod
        j.paint(['rod', 'lever'], lambda c: Flat(r, emit=emit, spec=spec)); j.face(ROD_F + LEVER_F, r, emit=emit)


def lip(j, col, emit=False):
    j.paint(['lip'], lambda c: Flat(shade(col, 0.85), emit=emit, spec=0.0 if emit else 0.9)); j.face(LIP_TOP, col, emit=emit, spec=0.0 if emit else 0.9)


def hole(j, col, emit=True):
    j.paint(['hole'], lambda c: Flat(col, emit=emit)); j.face(HOLE_F, col, emit=emit)


def bore(j, col, emit=True):
    j.face(BORE, col, emit=emit)


def metal(j, col, emit=False):
    """Every silver part in one colour."""
    rings(j, col, emit); keys(j, col, emit); lip(j, col, emit)


def band(j, g, col, width=0.022, grow=1.12, emit=False):
    """A fitted ring round the wood at position g (0 crown .. 1 foot)."""
    p = C0 + AX * g * L
    for tid in WOOD_T:
        t = j.tubes[tid]
        a = gpos(t.bands[0].cA); b = gpos(t.bands[-1].cB)
        lo, hi = min(a, b), max(a, b)
        if lo <= g <= hi:
            s = abs(g - a) * L
            n0 = len(j.extra); j.ferrule(tid, s, width, col, grow=grow, spec=0.0 if emit else 0.9)
            if emit:
                for f in j.extra[n0:]: f['emit'] = True
            return


def ev(cols, k):
    k = min(1.0, max(0.0, k)); n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], k)


def show(designs, out, cols=3, r=128, k=2, sw=20):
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


if __name__ == '__main__':
    print('L', L, 'keys', [round(x, 3) for x in KEY_G], 'lip', round(LIP_G, 3), 'tenon', round(G_HEAD_END, 3), round(G_BODY, 3))
    for t in WOOD_T + RINGS_T:
        tb = j = job().tubes[t]; print(t, round(gpos(tb.bands[0].cA), 3), round(gpos(tb.bands[-1].cB), 3))
