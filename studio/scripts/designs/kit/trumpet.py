"""TRUMPET: its parts, its air path, and helpers the designs share."""
import sys
from paint import *
from rend import *

NAME = 'TRUMPET'
PARTS = dict(mouth=[0], lead=[1], hook=[4], slide3=[5], ring=[6], slide1=[7], slide2=[11], bell=[12], rim=[13],
             casings=[16, 22, 28], bcaps=[17, 23, 29], tcaps=[18, 24, 30], felts=[19, 25, 31], stems=[20, 26, 32], buttons=[21, 27, 33],
             braces=[2, 14, 15, 8, 9, 10], water=[3])
CHAINS = dict(air=[(0, False), (1, False), (12, False)])
THROAT = 638                                    # the dark disc inside the bell
SLIDES = ['slide1', 'slide2', 'slide3']; TUBES = ['lead', 'bell'] + SLIDES
COL = (255.0, 214.0, 60.0); DARK = (168.0, 124.0, 18.0)
BRASS = (228.0, 178.0, 72.0); BRASS_HI = (240.0, 200.0, 96.0); NICKEL = (212.0, 214.0, 224.0); PEARL = (252.0, 248.0, 238.0)
BLACK = (30.0, 28.0, 36.0); WHITE = (244.0, 242.0, 236.0); DEEP = (226.0, 164.0, 24.0); PALE = (255.0, 238.0, 150.0); AMBER = (196.0, 120.0, 20.0)
FL0, BL = 1.521, 2.2847                         # along the bell tube: where the flare starts (the last brace), and its end
BEND0, BEND1 = 0.329, 0.72                      # the bell tube's bend behind the valves
TS0, TS1 = 1.17, 1.486                          # along the leadpipe: the bend of the main tuning slide


def job():
    j = Job(NAME, PARTS, CHAINS); j.skin('bell')
    return j


def en(col, c, hi=None):
    """Enamel: the colour as it should look, in four baked tones round the tube (gloss strip, face, side, shadow)."""
    if c.lit > 0.88: t = hi or mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22)
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def enamel(j, sel, col, **kw):
    """Paint whole parts in enamel. col may be a function of the cell."""
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, Flat) else en(r, c)
    j.paint(sel, f, **kw)


def flare(c):
    """0 at the start of the bell's flare (the last brace) .. 1 at the rim; negative before it."""
    return (c.s - FL0) / (BL - FL0)


def inside(j, col, glow=True):
    """Colour the inside of the bell (seen as the trumpet sways)."""
    j.paint('bell', lambda c: Flat(col, emit=glow) if c.s > FL0 else None, side='in')


def valves(j, casing=None, caps=None, buttons=None):
    if casing is not None: enamel(j, 'casings', casing)
    if caps is not None: enamel(j, ['bcaps', 'tcaps'], caps)
    if buttons is not None: enamel(j, 'buttons', buttons)


def show(designs, out, cols=2, r=128, k=2, sw=16):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (r, -sw), (44, 0), (22, -sw), (22, 0), (22, sw)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); big2 = on_bg(crop(a[1])); vs = up(on_bg(crop(a[2])), 3)
        b = [up(ball(x, COL), 3) for x in a[3:6]]
        H2 = max(vs.shape[0], b[0].shape[0], big2.shape[0])
        W = max(big.shape[1], vs.shape[1] + 6 + b[0].shape[1] * 3 + 12 + big2.shape[1] + 6)
        im = np.zeros((big.shape[0] + 4 + H2, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big; y0 = big.shape[0] + 4
        im[y0:y0 + vs.shape[0], :vs.shape[1]] = vs; xx = vs.shape[1] + 6
        for bb in b:
            im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb; xx += bb.shape[1] + 4
        im[y0:y0 + big2.shape[0], xx + 4:xx + 4 + big2.shape[1]] = big2
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
