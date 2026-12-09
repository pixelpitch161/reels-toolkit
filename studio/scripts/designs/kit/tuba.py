"""TUBA: its parts, its air path, and helpers the designs share."""
from paint import *
from rend import *

NAME = 'TUBA'
PARTS = dict(bow=[0], arch=[1], loops=[2, 3, 4, 5, 6, 7], bell=[8], rim=[9], ring=[10],
             casings=[11, 14, 17, 20, 23], vslides=[12, 13, 15, 16, 18, 19, 21, 22, 24, 25], link=[26],
             tslides=[27, 28, 29, 30, 31, 32], lead=[33], mouth=[34])
CHAINS = dict(wrap=[(1, True), (0, True), (8, False)], air=[(33, True), (1, True), (0, True), (8, False)])
THROAT = 544
CAPS = [571, 632, 693, 754, 815]
PADDLES = [range(572, 578), range(633, 639), range(694, 700), range(755, 761), range(816, 822)]
COL = (104.0, 92.0, 236.0); DARK = (52.0, 44.0, 140.0)
BRASS = (228.0, 176.0, 84.0); BRASS_HI = (246.0, 190.0, 90.0); BRASS_DIM = (186.0, 144.0, 68.0); BRASS_DEEP = (150.0, 104.0, 44.0)
NICKEL = (214.0, 216.0, 226.0); PEARL = (244.0, 240.0, 228.0)
BLACK = (30.0, 28.0, 36.0); WHITE = (240.0, 238.0, 232.0)
BODY = ['bow', 'arch', 'bell']           # the big wrap
ALLBRASS = ['bow', 'arch', 'loops', 'bell', 'rim', 'ring', 'casings', 'vslides', 'link', 'tslides', 'lead']


def job():
    return Job(NAME, PARTS, CHAINS)


def calm_valves(j, cap=BRASS_DIM, paddle=PEARL):
    """The model was saved with valves 1 and 3 pressed (their caps and paddles glow). Rest them."""
    for c in CAPS: j.face(c, cap, emit=False)
    for p in PADDLES: j.face(p, paddle, emit=False, spec=0.5)


def joints(j, col=BRASS, w=0.03, grow=1.16, bell=True, arch=True, lead=False):
    """Ferrule rings where the big tubes join: bell throat to bottom bow, bow to back column, column to arch, arch end."""
    L0 = j._slen(j.tubes[0])
    if bell: j.ferrule(8, 0.02, w * 1.3, col, grow=grow * 0.98, n=10)
    colL = j.tubes[0].bands[-1].len
    j.ferrule(0, L0 - colL, w, col, grow=grow)
    j.ferrule(0, L0 - 0.012, w, col, grow=grow * 1.02)
    if arch:
        j.ferrule(1, -0.015, w, col, grow=grow)


def cells_sheet(models, labels, out, cols=4, r=110):
    ims = []
    for m in models:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, 0), (22, -30), (22, 30)])
        big = on_bg(a[0]); vs = up(on_bg(a[1], (36, 34, 46)), 2)
        b = [up(ball(x, COL), 3) for x in a[2:]]
        H = max(big.shape[0], vs.shape[0] + b[0].shape[0] + 4)
        W = big.shape[1] + max(vs.shape[1], b[0].shape[1] * 3 + 8) + 6
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6
        im[:vs.shape[0], x0:x0 + vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            if xx + bb.shape[1] <= W: im[vs.shape[0] + 4:vs.shape[0] + 4 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im)
    return sheet(ims, cols=cols, out=out, labels=labels)


# ---------------------------------------------------------------- shared by the designs
OUTSIGN = {0: 1.0, 1: 1.0, 8: -1.0}      # sin(th) * this > 0 on the outside of the big loop


def outside(c):
    """-1..1: how far round the tube the cell sits from the inside of the big loop (-1) to its outside (+1)."""
    return math.sin(c.th) * OUTSIGN.get(c.tube, 1.0)


def front(c):
    """-1..1: back of the tube (-1) to the line that faces the camera (+1)."""
    return math.cos(c.th)


TEMPER = [(0.0, BRASS), (0.34, (214.0, 122.0, 84.0)), (0.67, (168.0, 78.0, 176.0)), (1.0, COL)]     # brass, copper, purple, indigo: steel's temper colours
LAC = Lac((80, 70, 196), hi=(156, 146, 255), mid=COL)                 # indigo lacquer; its mid tone is the fighter colour
LAC_DEEP = Lac((46, 40, 128), hi=(104, 92, 236), mid=(64, 56, 168))
LAC_BLACK = Lac((30, 28, 38), hi=(92, 90, 110), mid=(46, 44, 58), spec=0.7)
LAC_WHITE = Lac((206, 204, 200), hi=(255, 255, 250), mid=(232, 230, 224), spec=0.5)
LAC_SILVER = Lac((150, 156, 176), hi=(236, 240, 255), mid=(186, 192, 210), spec=0.9)


def lac_of(rgb, spec=0.6):
    """A lacquer whose mid tone is rgb."""
    return Lac(shade(rgb, 0.78), hi=tuple(min(255.0, x * 1.32 + 24) for x in rgb), mid=rgb, spec=spec)


def show(designs, out, cols=3, r=120, k=2):
    """Review sheet: each design big (r, scaled k), VS-card size and three ball views across the sway."""
    ims = []; labels = []
    for name, fn in designs:
        m = fn() if callable(fn) else fn
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, 0), (22, -32), (22, 32), (r, -32), (r, 32)])
        big = up(on_bg(a[0]), k); vs = up(on_bg(a[1], (36, 34, 46)), 3)
        big = big[30:-10, 20:-20]
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        sw = [on_bg(x) for x in a[5:7]]
        H = max(big.shape[0], vs.shape[0] + b[0].shape[0] + 4)
        W = big.shape[1] + 6 + max(vs.shape[1] + 4 + sw[0].shape[1], b[0].shape[1] * 3 + 8)
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6
        im[:vs.shape[0], x0:x0 + vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            im[vs.shape[0] + 4:vs.shape[0] + 4 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)


class Wind:
    """Along a chain of tubes: `turns(c)` is how far a line that keeps a fixed slope to the tube has wound round it
    (so spirals, chevrons and scales grow with the tube), and `th(c)` the angle round it, the same way all along."""
    def __init__(self, j, chain, n=160):
        self.rev = {}; g = []; ph = []; acc = 0.0; phi = 0.0
        for tid, rev in CHAINS[chain]:
            L = j._slen(j.tubes[tid]); self.rev[tid] = rev
            prev = None
            for i in range(n + 1):
                s = L * i / n; ss = L - s if rev else s
                r = j.at(tid, ss)[4]
                if prev is not None:
                    phi += (L / n) / (2 * math.pi * (r + prev) / 2)
                prev = r
                g.append(acc + s); ph.append(phi)
            acc += L
        self.g = np.array(g); self.ph = np.array(ph); self.total = phi

    def turns(self, c):
        return float(np.interp(c.g, self.g, self.ph))

    def th(self, c):
        return -c.th if self.rev.get(c.tube) else c.th
