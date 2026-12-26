"""SOUSAPHONE: a brass coil that grows from the valves round to a white fibreglass bell facing forward; three valves with their slides.
The bell: a neck rising from the coil (bands 0-10), a barrel (11-17) and the flare (18-26) whose inside faces the viewer round a dark throat."""
import sys
from paint import *
from rend import *

NAME = 'SOUSAPHONE'
PARTS = dict(coil=[0], bell=[1], rim=[2], casings=[3, 11, 19], caps=[4, 5, 12, 13, 20, 21], stems=[6, 14, 22], buttons=[7, 15, 23],
             slides=[8, 9, 10, 16, 17, 18, 24, 25, 26], branch=[27], lead=[28], mouth=[29], braces=[30, 31])
CHAINS = dict(air=[(0, False), (1, False)])
THROAT = 810
COL = (210.0, 30.0, 60.0); DARK = (120.0, 14.0, 32.0)
BRASS = (232.0, 184.0, 84.0); BELLW = (242.0, 240.0, 232.0); NICKEL = (214.0, 216.0, 226.0)
WHITE = (250.0, 248.0, 242.0); BLACK = (28.0, 26.0, 32.0); INK = (18.0, 16.0, 22.0)
PALE = (255.0, 140.0, 140.0); HOT = (240.0, 60.0, 80.0); DEEP = (156.0, 16.0, 40.0); WINE = (84.0, 10.0, 26.0)
BODY = ['coil', 'branch', 'lead']; TUBES = BODY + ['slides']

N = np.array([0.342, 0.0, 0.940]); RV = np.array([0.940, 0.0, -0.342]); UP = np.array([0.0, 1.0, 0.0])
CR = np.array([0.177, 0.463, 0.493])       # centre of the bell's mouth
R_RIM = 0.506; R_THROAT = 0.232; RT = R_THROAT / R_RIM
S_IN = 0.90                                 # along the bell: from here on its inside can be seen
COIL_L = 4.307; BELL_L = 1.237


def job():
    j = Job(NAME, PARTS, CHAINS); j.skin('bell')
    return j


def en(col, c):
    """Enamel as it should look: four baked tones round the tube."""
    if c.lit > 0.88: t = mix(col, (255, 255, 255), 0.22 if sum(col) < 560 else 0.6)
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def enamel(j, sel, col, **kw):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, **kw)


def en_in(col, c):
    """Paint inside the bell: gently shaded by which way each panel faces, so the cone keeps its shape."""
    k = 1.06 if c.lit > 0.55 else 1.0 if c.lit > 0.0 else 0.90 if c.lit > -0.5 else 0.78
    return Flat(tuple(min(255.0, x * k) for x in col), emit=True, spec=0.0)


def inside(j, fn, ds=0.02, nk=4):
    """Colour the inside of the flare. fn is a colour or fn(c, x, a, u, v): x 0 at the throat .. 1 at the rim, a the angle
    round the bell as the viewer sees it (0 to the right, up is +pi/2), u, v the place across the bell's mouth."""
    def f(c):
        if c.s < S_IN: return None
        d = c.c - CR; u = float(d @ RV); v = float(d @ UP); rho = math.hypot(u, v) / R_RIM
        x = min(1.0, max(0.0, (rho - RT) / (1 - RT)))
        r = fn(c, x, math.atan2(v, u), u, v) if callable(fn) else fn
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en_in(r, c)
    j.paint('bell', f, side='in', ds=ds, nk=nk)


def outside(j, col, **kw):
    """The outside of the bell: its neck, barrel and the back of the flare."""
    enamel(j, 'bell', col, **kw)


def throat(j, col, emit=True):
    j.face(THROAT, col, emit=emit)


def rim(j, col):
    enamel(j, 'rim', col)


def body(j, col, slides=False, **kw):
    enamel(j, TUBES if slides else BODY, col, **kw)


def valves(j, casing=None, caps=None, buttons=None, slides=None):
    if casing is not None: enamel(j, 'casings', casing)
    if caps is not None: enamel(j, 'caps', caps)
    if buttons is not None: enamel(j, 'buttons', buttons)
    if slides is not None: enamel(j, 'slides', slides)


def plate(j, col=NICKEL):
    f = Flat(col, spec=0.9)
    j.paint(TUBES + ['casings', 'rim'], lambda c: f)


def cover(j, fn, cell=0.013, R=0.497, inset=0.006):
    """A cloth bell cover stretched over the mouth of the bell, as marching bands fit. fn(u, v, rho, a) -> colour: u right and v up
    across the cover in units of its radius, rho 0 at the centre .. 1 at the edge, a the angle."""
    C = CR - N * inset; nr = max(4, round(R / cell))
    def P(r, a): return C + r * (math.cos(a) * RV + math.sin(a) * UP)
    for i in range(nr):
        r0, r1 = R * i / nr, R * (i + 1) / nr; rm = (r0 + r1) / 2
        ns = max(6, round(2 * math.pi * rm / cell))
        for k in range(ns):
            a0, a1 = 2 * math.pi * k / ns, 2 * math.pi * (k + 1) / ns; am = (a0 + a1) / 2
            col = fn(rm * math.cos(am) / R, rm * math.sin(am) / R, rm / R, am)
            e = 0.0016; da = e / max(rm, 0.01)             # cells overlap a little, so no pinholes show between rings
            pts = [P(r0 - e, a0 - da), P(r1 + e, a0 - da), P(r1 + e, a1 + da), P(r0 - e, a1 + da)] if i else [P(0, 0), P(r1 + e, a0 - da), P(r1 + e, a1 + da)]
            j._add(pts, col, None, spec=0.0, normal=N, emit=True)


def ev(cols, k):
    k = min(1.0, max(0.0, k)); n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], k)


def show(designs, out, cols=3, r=128, k=2, sw=14):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); s1 = on_bg(crop(a[1])); s2 = on_bg(crop(a[2])); vs = up(on_bg(crop(a[3])), 3)
        b = [up(ball(x, COL), 3) for x in a[4:7]]
        x0 = big.shape[1] + 6
        W = x0 + max(s1.shape[1] + s2.shape[1] + 6, vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        H = max(big.shape[0], s1.shape[0] + 4 + max(vs.shape[0], b[0].shape[0]))
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big; xx = x0
        for q in (s1, s2):
            im[:q.shape[0], xx:xx + q.shape[1]] = q; xx += q.shape[1] + 6
        y0 = s1.shape[0] + 4; xx = x0
        im[y0:y0 + vs.shape[0], xx:xx + vs.shape[1]] = vs; xx += vs.shape[1] + 6
        for bb in b:
            im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb; xx += bb.shape[1] + 4
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
