"""EUPHONIUM: its parts, its air path, and helpers the designs share."""
import sys
from paint import *
from rend import *

NAME = 'EUPHONIUM'
PARTS = dict(bell=[0], rim=[1], bferr=[2, 3], bow=[4], jferr=[5, 6], loop=[7], braces=[8, 9, 10, 34, 35, 38],
             casings=[11, 16, 21], side=[26], caps=[12, 13, 17, 18, 22, 23, 27, 28], stems=[14, 19, 24, 29], buttons=[15, 20, 25, 30],
             slides=[31, 32, 33], links=[36, 37], lead=[39], lferr=[40], mouth=[41])
CHAINS = dict(air=[(39, True), (7, True), (4, True), (0, False)], wrap=[(7, True), (4, True), (0, False)])
THROAT = 186; PEARLS = [714, 769, 824, 879]
COL = (240.0, 172.0, 32.0); DARK = (150.0, 96.0, 10.0)
BRASS = (230.0, 182.0, 88.0); NICKEL = (212.0, 214.0, 224.0)
BLACK = (30.0, 28.0, 36.0); INK = (24.0, 22.0, 30.0); WHITE = (244.0, 242.0, 236.0)
PALE = (255.0, 222.0, 120.0); DEEP = (206.0, 122.0, 14.0); RUST = (120.0, 62.0, 12.0)
BODY = ['bell', 'bow', 'loop']; TUBES = BODY + ['slides', 'links', 'lead']; VALVES = ['casings', 'side']


FL0, IN0, BL = 1.122, 1.29, 1.49               # along the bell: the ring where its flare starts, the throat seen inside it, the rim
SILVER = Flat(NICKEL, spec=0.9); SILVER_D = Flat((170.0, 174.0, 188.0), spec=0.9)
FITTINGS = ['bferr', 'jferr', 'caps', 'lferr', 'braces', 'stems']


def job():
    j = Job(NAME, PARTS, CHAINS); j.skin('bell')
    return j


def en(col, c, hi=None):
    """Enamel: the colour as it should look, in four baked tones round the tube (gloss strip, face, side, shadow)."""
    if c.lit > 0.88: t = hi or (mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def enamel(j, sel, col, **kw):
    """Paint whole parts in enamel. col may be a function of the cell (None leaves the cell, a Flat or Lac is used as it is)."""
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, **kw)


def rise(c):
    """0 at the foot of the bell (the bottom bow) .. 1 at its rim."""
    return c.s / BL


def inside(j, col, depth=True, **kw):
    """Colour the inside of the bell, which faces the viewer. col: a colour, or fn(cell, x) with x 0 at the throat .. 1 at the rim."""
    def f(c):
        x = min(1.0, max(0.0, (c.s - IN0) / (BL - IN0)))
        r = col(c, x) if callable(col) else col
        if r is None or isinstance(r, Flat): return r
        return Flat(shade(r, 0.80 + 0.20 * x) if depth else r, emit=True, spec=0.0)
    j.paint('bell', f, side='in', **kw)


def throat(j, col):
    j.face(THROAT, col, emit=True)


def valves(j, casing=None, caps=None, buttons=None, pearls=None):
    if casing is not None: enamel(j, VALVES, casing)
    if caps is not None: enamel(j, 'caps', caps)
    if buttons is not None: enamel(j, 'buttons', buttons)
    if pearls is not None: j.face(PEARLS, pearls, emit=True)


def plate(j, body=SILVER, fit=SILVER_D):
    """Plate the whole instrument in another metal (lit by the game as the brass is)."""
    j.paint(TUBES + VALVES + ['rim', 'buttons'], lambda c: body); j.paint(FITTINGS, lambda c: fit)
    j.paint('bell', lambda c: body, side='in')


def facing(c):
    """Distance round the tube from the line that faces the viewer."""
    return abs(math.atan2(float(c.out[0]), float(c.out[2]))) * c.r


def show(designs, out, cols=3, r=128, k=2, sw=24):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); s1 = on_bg(crop(a[1])); s2 = on_bg(crop(a[2])); vs = up(on_bg(crop(a[3])), 3)
        b = [up(ball(x, COL), 3) for x in a[4:7]]
        x0 = big.shape[1] + 6
        W = x0 + max(s1.shape[1] + s2.shape[1] + vs.shape[1] + 12, b[0].shape[1] * 3 + 8)
        H = max(big.shape[0], max(s1.shape[0], vs.shape[0]) + 4 + b[0].shape[0])
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big; xx = x0
        for q in (s1, s2, vs):
            im[:q.shape[0], xx:xx + q.shape[1]] = q; xx += q.shape[1] + 6
        y0 = max(s1.shape[0], vs.shape[0]) + 4; xx = x0
        for bb in b:
            im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb; xx += bb.shape[1] + 4
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
