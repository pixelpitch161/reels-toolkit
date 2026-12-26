"""DRUMS (a five-piece kit with hi-hat, crash and ride): its parts and helpers the designs share."""
import sys
from paint import *
from rend import *

NAME = 'DRUMS'
PARTS = dict(bass=[0], tom1=[3], tom2=[6], floor=[9], snare=[12], hoops=[1, 2, 4, 5, 7, 8, 10, 11, 13, 14])
SHELLS = ['bass', 'tom1', 'tom2', 'floor']; ALL = SHELLS + ['snare']
HEAD = dict(bass=12, tom1=51, tom2=89, floor=127, snare=165); UNDER = dict(bass=13, tom1=52, tom2=90, floor=128, snare=166)
DOT = [38]
HAT = list(range(191, 247)); CRASH = list(range(247, 275)); RIDE = list(range(275, 303)); CYMBALS = HAT + CRASH + RIDE
STICKS = list(range(303, 315))
COL = (255.0, 146.0, 40.0); DARK = (160.0, 84.0, 16.0)
WOOD = (176.0, 100.0, 46.0); CHROME = (186.0, 186.0, 198.0); CREAM = (236.0, 232.0, 220.0); BRASS = (214.0, 176.0, 85.0)
BLACK = (28.0, 26.0, 32.0); WHITE = (246.0, 244.0, 238.0); YELLOW = (255.0, 214.0, 96.0); BURNT = (150.0, 60.0, 14.0)
H_CREAM = (226.0, 222.0, 208.0)            # the bass drum's front head as it should look (see shown)


def job():
    return Job(NAME, PARTS)


def shown(col):
    """A colour used as it should LOOK (unshaded)."""
    return Flat(col, emit=True)


def lac(col, c, hi=None):
    """Lacquer on a shell: the colour as it should look, in four baked tones round the drum (gloss strip, face, side, shadow)."""
    if c.lit > 0.90: t = hi or mix(col, (255, 255, 255), 0.30 if sum(col) > 300 else 0.16)
    elif c.lit > 0.40: t = col
    elif c.lit > -0.15: t = shade(col, 0.84)
    else: t = shade(col, 0.64)
    return Flat(t, emit=True, spec=0.0)


def _ends(j):
    if not hasattr(j, 'he'):
        j.he = {}
        for name in ALL:
            tid = PARTS[name][0]; t = j.tubes[tid]; H = np.mean(j.m['faces'][HEAD[name]]['P'], 0)
            j.he[tid] = np.linalg.norm(t.bands[0].cA - H) < np.linalg.norm(t.bands[-1].cB - H)
    return j.he


def wrap(j, colf, sel=None, ds=0.02, nk=6):
    """Paint drum shells from colf(cell, h): h is 1 at the head you see (top, or the bass drum's front) and 0 at the far
    end. A colour tuple comes out as lacquer (see lac); a Flat is used as given; None leaves the shell."""
    he = _ends(j)
    def f(c):
        h = 1 - c.t if he[c.tube] else c.t
        r = colf(c, h)
        return lac(r, c) if isinstance(r, tuple) else r
    j.paint(sel or SHELLS, f, ds=ds, nk=nk)


def cr(c):
    """True radius of a head cell (0 centre, about 0.97 at the middle of a side, 1 at a corner)."""
    return math.hypot(c.px, c.py)


def tops(j, fn, names=('tom1', 'tom2', 'floor', 'snare'), nr=10, na=4):
    def f(c):
        r = fn(c)
        return shown(r) if isinstance(r, tuple) else r
    for n in names: j.paint_disc(HEAD[n], f, nr=nr, na=na)


def hoops(j, col):
    j.paint(['hoops'], lambda c: lac(col, c))


def bass_head(j, fn, nr=22, na=6):
    """Paint the bass drum's front head from fn(cell) -> colour to show (or a Flat), None leaves it."""
    def f(c):
        r = fn(c)
        return shown(r) if isinstance(r, tuple) else r
    j.paint_disc(HEAD['bass'], f, nr=nr, na=na)


def top_heads(j, col, names=('tom1', 'tom2', 'floor', 'snare')):
    j.face([HEAD[n] for n in names], col)


def dot(j, col=None):
    """The spot in the middle of the bass drum head: recolour it, or take it off."""
    if col is None: j.hide(DOT)
    else: j.face(DOT, col, emit=True)


_cy = {}
def _centre(j, rng):
    key = rng[0]
    if key not in _cy:
        tri = [np.array(j.m['faces'][i]['P']) for i in rng if len(j.m['faces'][i]['P']) == 3]
        pts = np.concatenate(tri); u, n = np.unique(np.round(pts, 6), axis=0, return_counts=True)
        C = u[np.argmax(n)]; R = max(float(np.linalg.norm(np.array(p) - C)) for i in rng for p in j.m['faces'][i]['P'])
        _cy[key] = (C, R)
    return _cy[key]


def cymbal(j, rng, fn, cell=0.02):
    """fn(rho 0 bell centre .. 1 edge, wedge number, natural rgb) -> colour for each cymbal face (cut into rings)."""
    C, R = _centre(j, rng)
    for i in rng:
        f0 = j.m['faces'][i]; w = (i - rng[0]) // 2; nat = tuple(f0['rgb'])
        if len(f0['P']) == 4:
            j.paint_quads([i], lambda c, w=w, nat=nat: fn(float(np.linalg.norm(c.c - C)) / R, w, nat), cell)
        else:
            r = fn(0.08, w, nat)
            if isinstance(r, Flat): j.face(i, r.rgb, emit=r.emit)
            elif r is not None: j.face(i, r)


def show(designs, out, cols=3, r=128, k=2):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -30), (22, 0), (22, 30)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3)
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        H = big.shape[0] + 4 + max(vs.shape[0], b[0].shape[0])
        W = max(big.shape[1], vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        y0 = big.shape[0] + 4
        im[y0:y0 + vs.shape[0], :vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = vs.shape[1] + 6 + i * (bb.shape[1] + 4)
            im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
