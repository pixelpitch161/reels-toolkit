"""FRENCH HORN (roster key HORN): a wide bell on a tapered branch, two round wraps of thin tubing, four rotary valves with their slides
lying across the wrap, two small loops, four lever paddles, leadpipe and mouthpiece."""
import sys
from paint import *
from rend import *

NAME = 'HORN'
PARTS = dict(wrap=[0, 1], branch=[2], bell=[3], rim=[4], casings=[5, 8, 11, 14], hslides=[6, 7, 9, 10, 12, 13, 15, 16], vslides=[17, 18, 19, 20],
             loops=[21, 22], mouth=[23], lead=[24])
CHAINS = dict(air=[(24, False), (0, False), (2, False), (3, False)])
THROAT = 770; CAPS = [781, 842, 903, 964]; PADDLES = [range(826, 832), range(887, 893), range(948, 954), range(1009, 1015)]
COL = (200.0, 112.0, 64.0); DARK = (120.0, 58.0, 30.0)
BRASS = (226.0, 172.0, 90.0); NICKEL = (214.0, 216.0, 226.0)
HOT = (238.0, 146.0, 86.0); PALE = (255.0, 200.0, 150.0); DEEP = (156.0, 74.0, 36.0); RUST = (92.0, 40.0, 22.0)
CREAM = (246.0, 238.0, 216.0); WHITE = (250.0, 246.0, 236.0); BLACK = (28.0, 26.0, 32.0); INK = (18.0, 16.0, 22.0)
PATINA = (96.0, 178.0, 156.0); PATINA_D = (52.0, 124.0, 112.0)
SLIDES = ['hslides', 'vslides', 'loops']; THIN = ['wrap', 'lead'] + SLIDES; TUBES = THIN + ['branch']

_j = Job(NAME, PARTS, CHAINS)
BELL_L = _j._slen(_j.tubes[3]); R_RIM = 0.369
_P = np.array(_j.m['faces'][THROAT]['P']); R_T = float(np.linalg.norm(_P - _P.mean(0), axis=1).mean())
WC = np.mean([b.cA for b in _j.tubes[0].bands], 0)           # centre of the round wrap
def bell_r(s): return _j.at(3, s)[4]


def job():
    j = Job(NAME, PARTS, CHAINS); j.skin('bell')
    return j


def en(col, c):
    """Enamel as it should look: four baked tones round the tube."""
    if c.lit > 0.88: t = mix(col, (255, 250, 232), 0.42 if sum(col) > 300 else 0.2)
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def enamel(j, sel, col, **kw):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, **kw)


def met(col):
    return Flat(col, spec=0.9)


def en_in(col, c):
    k = 1.06 if c.lit > 0.55 else 1.0 if c.lit > 0.0 else 0.90 if c.lit > -0.5 else 0.78
    return Flat(tuple(min(255.0, x * k) for x in col), emit=True, spec=0.0)


def inside(j, fn, ds=0.02, nk=3):
    """Colour the inside of the bell. fn: a colour, or fn(c, x) with x 0 at the throat .. 1 at the rim."""
    def f(c):
        x = min(1.0, max(0.0, (c.r - R_T) / (R_RIM - R_T)))
        r = fn(c, x) if callable(fn) else fn
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en_in(r, c)
    j.paint('bell', f, side='in', ds=ds, nk=nk)


def outside(j, col, branch=False, **kw):
    enamel(j, ['bell', 'branch'] if branch else 'bell', col, **kw)


def throat(j, col, emit=True):
    j.face(THROAT, col, emit=emit)


def rim(j, col):
    enamel(j, 'rim', col)


def valves(j, casing=None, caps=None, paddles=None, emit=True):
    if casing is not None: enamel(j, 'casings', casing)
    if caps is not None: j.face(CAPS, caps, emit=emit)
    if paddles is not None:
        for p in PADDLES: j.face(p, paddles, emit=emit, spec=0.0)


def rest(j, col=(236.0, 230.0, 214.0)):
    """The model was saved with one paddle pressed (it glows). Rest it."""
    j.face(PADDLES[1], col, emit=False, spec=0.6)


def plate(j, col=NICKEL, bell=True):
    f = Flat(col, spec=0.9)
    j.paint(TUBES + ['casings'] + (['bell', 'rim'] if bell else []), lambda c: f)
    if bell: j.paint('bell', lambda c: f, side='in')
    j.face(CAPS, shade(col, 0.82))


def ev(cols, k):
    k = min(1.0, max(0.0, k)); n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], k)


def show(designs, out, cols=3, r=128, k=2, sw=22):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); s1 = on_bg(crop(a[1])); s2 = on_bg(crop(a[2])); vs = up(on_bg(crop(a[3])), 3)
        b = [up(ball(x, COL), 3) for x in a[4:7]]
        y1 = big.shape[0] + 4
        W = max(big.shape[1], s1.shape[1] + s2.shape[1] + 6, vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        y2 = y1 + max(s1.shape[0], s2.shape[0]) + 4
        im = np.zeros((y2 + max(vs.shape[0], b[0].shape[0]), W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        im[y1:y1 + s1.shape[0], :s1.shape[1]] = s1; im[y1:y1 + s2.shape[0], s1.shape[1] + 6:s1.shape[1] + 6 + s2.shape[1]] = s2
        im[y2:y2 + vs.shape[0], :vs.shape[1]] = vs; xx = vs.shape[1] + 6
        for bb in b:
            im[y2:y2 + bb.shape[0], xx:xx + bb.shape[1]] = bb; xx += bb.shape[1] + 4
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
