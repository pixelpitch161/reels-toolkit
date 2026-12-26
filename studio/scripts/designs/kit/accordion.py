"""ACCORDION (a piano accordion seen from its keyboard side): its parts and helpers the designs share."""
import sys
from collections import namedtuple
from paint import *
from rend import *

NAME = 'ACCORDION'
PARTS = dict(bellows=list(range(28)), bars=list(range(28, 40)))
TREBLE = list(range(0, 6)); T_BACK, T_FRONT, T_KEYS, T_IN, T_BOT, T_TOP = TREBLE          # the keyboard-side box
BASS = list(range(118, 124)); B_BACK, B_FRONT, B_IN, B_OUT, B_BOT, B_TOP = BASS            # the button-side box
SLAB = list(range(124, 130)); KEYFACE = 126; KEY_TIPS = 124; KEY_HEEL = 125; KEY_TOP = 128; KEY_BOT = 129
SHARPS = [list(range(130 + 6 * k, 136 + 6 * k)) for k in range(17)]
STRIP = list(range(232, 238))
SWITCH = [list(range(238 + 7 * k, 244 + 7 * k)) for k in range(13)]; DOTS = [244 + 7 * k for k in range(13)]
GRILLE = [390, 329]                                    # upper, lower
STRAP = list(range(451, 457)); BUTTONS = list(range(457, 577)); SLATS = list(range(577, 581))
FOLDS = [list(range(6 + 4 * k, 10 + 4 * k)) for k in range(28)]     # even: faces that look to the bass side, odd: to the keyboard side
COL = (236.0, 82.0, 214.0); DARK = (140.0, 34.0, 124.0)
BLACK = (26.0, 26.0, 30.0); IVORY = (242.0, 240.0, 232.0); CHROME = (222.0, 224.0, 232.0); GOLD = (214.0, 170.0, 70.0)
WHITE = (250.0, 248.0, 244.0); PALE = (255.0, 170.0, 238.0); DEEP = (196.0, 50.0, 176.0); PLUM = (84.0, 22.0, 80.0)
NKEYS = 24; KW = 0.05489; KY0 = 0.6964                # white keys: their count, width and the top edge of the first
KZ0, KZ1 = -0.29, 0.21                                # a key runs from its free tip (KZ0) to the switches (KZ1)
SHARP_Y = [0.6415, 0.587, 0.532, 0.422, 0.367, 0.257, 0.2025, 0.148, 0.038, -0.017, -0.127, -0.182, -0.2365, -0.346, -0.401, -0.511, -0.566]


def job():
    return Job(NAME, PARTS)


def shown(col):
    return Flat(col, emit=True)


KeyPt = namedtuple('KeyPt', 'i fr u Y y z')
K_WHITE = (240.0, 238.0, 230.0)                       # a white key as it should look
TIP = 0.40                                            # u where the black keys begin


def keys(j, fn, cell=0.008, sep=0.82):
    """Paint the white keys from fn(KeyPt) -> colour as it should look (None: white): i key number (0 at the top),
    fr 0..1 across that key, u 0 at the key's free tip .. 1 at the switches, Y 0 top .. 1 bottom of the keyboard.
    A fine line is kept between keys (sep: how dark; 1 for none)."""
    def at(k, z):
        i = min(NKEYS - 1, max(0, int(k)))
        r = fn(KeyPt(i, k - i, (z - KZ0) / (KZ1 - KZ0), k / NKEYS, KY0 - k * KW, z))
        if isinstance(r, Flat): return r
        r = K_WHITE if r is None else r
        return Flat(shade(r, sep) if k - i < 0.14 else r, emit=True)
    j.paint_quads([KEYFACE], lambda c: at((KY0 - c.y) / KW, c.z), cell)
    j.paint_quads([KEY_TIPS], lambda c: Flat(shade(at(int((KY0 - c.y) / KW) + 0.5, KZ0).rgb, 0.8), emit=True), cell)
    j.face(KEY_TOP, at(0.5, KZ0 + 0.1).rgb); j.face(KEY_BOT, at(NKEYS - 0.5, KZ0 + 0.1).rgb)


def sharps(j, fn, glow=True):
    """Colour the black keys from fn(k 0..16 from the top, Y 0..1 down the keyboard). Their tops show the colour as given."""
    for k, fs in enumerate(SHARPS):
        r = fn(k, (KY0 - SHARP_Y[k]) / (NKEYS * KW))
        if r is None: continue
        for i in fs:
            top = j.m['faces'][i]['n'][0] < -0.9
            j.face(i, r, emit=bool(glow and top))


def box(j, faces, fn, cell=0.02):
    """Paint box faces from fn(cell) (cell.x, .y, .z are world positions; y is up)."""
    j.paint_quads(faces, fn, cell)


def body(j, col, spec=None):
    j.face(TREBLE + BASS, col, spec=spec)


def fold_cells(j, fn, cell=0.03):
    """Paint the bellows in cells: fn(k fold 0..27, near, cell) -> colour."""
    for k, fs in enumerate(FOLDS):
        j.paint_quads(fs, lambda c, k=k: fn(k, k % 2 == 1, c), cell)


def folds(j, fn):
    """Colour the bellows fold by fold: fn(k 0..27 from the keyboard side, near) -> colour; near folds look to the keyboard side."""
    for k, fs in enumerate(FOLDS):
        r = fn(k, k % 2 == 1)
        if r is not None: j.face(fs, r)


def show(designs, out, cols=3, r=128, k=2, sw=22):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (r, sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        bigs = [up(on_bg(crop(x)), k) for x in a[:3]]; vs = up(on_bg(crop(a[3])), 3)
        b = [up(ball(x, COL), 3) for x in a[4:7]]
        H = max(x.shape[0] for x in bigs); W = sum(x.shape[1] for x in bigs) + 8
        H2 = max(vs.shape[0], b[0].shape[0]); W = max(W, vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        im = np.zeros((H + 4 + H2, W, 3), np.uint8); im[:] = (30, 30, 38); x0 = 0
        for bg in bigs: im[:bg.shape[0], x0:x0 + bg.shape[1]] = bg; x0 += bg.shape[1] + 4
        im[H + 4:H + 4 + vs.shape[0], :vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = vs.shape[1] + 6 + i * (bb.shape[1] + 4)
            im[H + 4:H + 4 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
