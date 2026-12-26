"""MARIMBA (61 rosewood bars in two rows over 61 brass resonator pipes, a wooden frame on a black stand): parts and helpers."""
import sys
from paint import *
from rend import *

NAME = 'MARIMBA'
COL = (160.0, 80.0, 160.0); DARK = (94.0, 44.0, 94.0)
PALE = (228.0, 168.0, 230.0); LILAC = (198.0, 122.0, 200.0); DEEP = (116.0, 50.0, 120.0); PLUM = (64.0, 24.0, 68.0)
WOOD = (150.0, 70.0, 46.0); RAIL = (196.0, 112.0, 62.0); BRASS = (222.0, 176.0, 84.0); NICKEL = (212.0, 214.0, 224.0)
BLACK = (30.0, 28.0, 36.0); INK = (22.0, 20.0, 28.0); WHITE = (244.0, 240.0, 232.0); GOLD = (232.0, 186.0, 80.0)
_m = load(NAME); _F = _m['faces']


class Bar: pass
class Pipe: pass


def _bars():
    out = []
    for i in range(30, 335, 5):
        P = np.array(_F[i]['P']); b = Bar(); b.top = i; b.sides = list(range(i + 1, i + 5))
        b.x = float(P[:, 0].mean()); b.z0 = float(P[:, 2].max()); b.z1 = float(P[:, 2].min()); b.len = b.z0 - b.z1
        b.nat = P[0, 1] < 0.37; b.rgb = tuple(_F[i]['rgb']); b.tone = sum(b.rgb) / sum(WOOD)
        out.append(b)
    out.sort(key=lambda b: b.x)
    nats = [b for b in out if b.nat]; accs = [b for b in out if not b.nat]
    for k, b in enumerate(out): b.k = k; b.X = b.x / 0.75                      # k 0..60 low to high, X -1..1 along the keyboard
    for n, b in enumerate(nats): b.n = n; b.note = n % 7; b.oct = n // 7          # note 0 is C
    for n, b in enumerate(accs): b.n = n; b.note = n % 5; b.oct = n // 5
    return out
BARS = _bars()
F_RAIL = list(range(0, 29)); UNDER = 29
F_STAND = [i for i in range(749, len(_F)) if _F[i]['rgb'][0] < 40]


def job():
    j = Job(NAME)
    j.pipes = []
    for t in (j.tubes if isinstance(j.tubes, list) else j.tubes.values()):
        if t.bands[0].n != 6: continue
        p = Pipe(); p.id = t.id; p.x = float(t.c0[0]); p.z = float(t.c0[2]); p.front = p.z > 0; p.L = t.L; p.y1 = float(t.c1[1]); p.X = p.x / 0.75
        p.caps = [i for i in range(t.i1, t.i1 + 6) if i < len(_F) and len(_F[i]['P']) == 3]
        j.pipes.append(p)
    j.pipes.sort(key=lambda p: p.x)
    for k, p in enumerate(j.pipes): p.k = k
    j.pipe = {p.id: p for p in j.pipes}
    return j


def bars(j, fn, cell=0.5, vary=True):
    """Paint the bars from fn(bar, t) -> colour or None, t 0 at the player's end of the bar .. 1 at its far end. Colours are drawn as
    they should look (top lit, sides darker), each bar keeping its own slight lightness as the wood has."""
    for b in BARS:
        def f(c, b=b):
            r = fn(b, (b.z0 - c.z) / b.len if b.len else 0.5)
            if r is None or isinstance(r, Flat): return r
            k = (0.94 + 0.12 * (b.tone - 0.9) / 0.2) if vary else 1.0
            sh = 1.0 if c.n[1] > 0.5 else 0.80 if c.n[2] > 0.5 else 0.62
            return Flat(shade(r, k * sh), emit=True, spec=0.0)
        j.paint_quads([b.top] + b.sides, f, cell=cell)


def en(col, c):
    """Paint on a pipe as it should look, in baked tones round it."""
    t = mix(col, (255, 248, 252), 0.16) if c.lit > 0.93 else col if c.lit > 0.45 else shade(col, 0.82) if c.lit > -0.3 else shade(col, 0.60)
    return Flat(t, emit=True, spec=0.0)


def pipes(j, fn, ds=0.5):
    """Paint the resonator pipes from fn(pipe, cell) -> colour (drawn as paint), Flat, or None. cell.s runs down from the top of the pipe."""
    def f(c):
        p = j.pipe[c.tube]; r = fn(p, c)
        return None if r is None else r if isinstance(r, Flat) else en(r, c)
    j.paint([p.id for p in j.pipes], f, ds=ds)


def caps(j, fn):
    for p in j.pipes:
        r = fn(p)
        if r is not None and p.caps: j.face(p.caps, r)


def rails(j, col, emit=False):
    for i in F_RAIL: j.face(i, shade(col, sum(_F[i]['rgb']) / sum(RAIL)), emit=emit)


def stand(j, col, emit=False):
    j.face(F_STAND, col, emit=emit)


def under(j, col):
    j.face(UNDER, col, emit=True)


def show(designs, out, cols=3, r=128, k=2, sw=20):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=4):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); s1 = on_bg(crop(a[1])); s2 = on_bg(crop(a[2])); vs = up(on_bg(crop(a[3])), 3)
        b = [up(ball(x, COL), 3) for x in a[4:7]]
        W = max(big.shape[1], s1.shape[1] + s2.shape[1] + 6, vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        y1 = big.shape[0] + 4; y2 = y1 + max(s1.shape[0], s2.shape[0]) + 4
        im = np.zeros((y2 + max(vs.shape[0], b[0].shape[0]), W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        im[y1:y1 + s1.shape[0], :s1.shape[1]] = s1; im[y1:y1 + s2.shape[0], s1.shape[1] + 6:s1.shape[1] + 6 + s2.shape[1]] = s2
        im[y2:y2 + vs.shape[0], :vs.shape[1]] = vs; xx = vs.shape[1] + 6
        for bb in b:
            im[y2:y2 + bb.shape[0], xx:xx + bb.shape[1]] = bb; xx += bb.shape[1] + 4
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
