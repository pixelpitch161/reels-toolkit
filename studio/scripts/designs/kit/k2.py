"""Drums designs, second pass: culls, fixes and more decals for the bass drum head."""
from k1 import *
for k in ('steel', 'across', 'flames', 'ripple'): D.pop(k)

@design
def cymbals_():
    j = job(); dot(j, COL)
    for rng in (HAT, CRASH, RIDE):
        cymbal(j, rng, lambda rho, w, nat: shade(COL, 0.93) if w % 2 else COL)
    return j.build()

@design
def lacq():
    j = job(); wrap(j, lambda c, h: COL, ALL); hoops(j, DEEP); dot(j)
    bass_head(j, lambda c: COL if cr(c) < 0.42 else H_CREAM)
    return j.build()

@design
def band():
    j = job(); dot(j)
    def f(c, h):
        if 0.36 <= h < 0.64: return COL
        if 0.25 <= h < 0.31 or 0.69 <= h < 0.75: return H_CREAM
    wrap(j, f)
    def g(c):
        r = c.rho
        if 0.50 <= r < 0.70: return COL
        if 0.40 <= r < 0.45 or 0.75 <= r < 0.80: return WOOD
        return H_CREAM
    bass_head(j, g, nr=40, na=6)
    return j.build()

@design
def amber():
    j = job(); dot(j)
    def f(c, h):                                 # see-through plastic: light comes through the middle, edges go deep
        col = ev([BURNT, DEEP, COL, COL, AMBER], (c.lit + 0.75) / 1.6)
        if h < 0.10 or h > 0.90: col = mix(col, BURNT, 0.4)
        return Flat(col, emit=True)
    wrap(j, f, ALL)
    top_heads(j, (255, 176, 84))
    def g(c):
        r = cr(c)
        if r > EDGE: return (255, 214, 150)
        if 0.64 <= r < 0.70: return DEEP           # the far hoop, seen through the head
        return ev([(255, 200, 110), AMBER, COL], smooth(r / EDGE))
    bass_head(j, g, nr=30, na=7)
    return j.build()

@design
def eclipse():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if r < 0.46: return (22, 20, 28)
        if r < 0.50: return (255, 246, 206)
        k = (r - 0.50) / 0.47 + 0.10 * math.sin(c.ang * 9) + 0.05 * math.sin(c.ang * 17 + 1)
        return ev([YELLOW, COL, DEEP, BURNT, INK, INK], max(0, k) ** 0.8)
    bass_head(j, g, nr=40, na=10)
    wrap(j, lambda c, h: INK)
    return j.build()

@design
def hazard():
    j = job(); dot(j)
    def f(c, h):
        if 0.22 <= h < 0.78:
            return COL if ((c.th + 4) * c.r / 0.13 + c.s / 0.13) % 1 < 0.5 else INK
        return INK
    wrap(j, f, nk=8, ds=0.01)
    def g(c):
        r = cr(c)
        if 0.58 <= r < 0.86:
            return COL if (c.ang / TAU * 10 + (r - 0.58) / 0.28 * 0.55) % 1 < 0.5 else INK
        if 0.50 <= r < 0.54 or r < 0.2: return COL
        return INK
    bass_head(j, g, nr=44, na=16)
    return j.build()

@design
def speaker():
    j = job(); dot(j)
    def g(c):
        r = cr(c); glint = max(0.0, math.cos(c.ang - 2.3))
        if r > 0.88: return INK
        if r > 0.72: return mix((52, 50, 60), (150, 148, 160), 0.8 * glint ** 3 * (1 - abs((r - 0.80) / 0.08)))
        if r > 0.27: return mix(ev([BURNT, DEEP, COL, PALE], (r - 0.27) / 0.45), WHITE, 0.25 * glint ** 4)
        return mix(INK, (120, 118, 130), 0.9 * glint ** 6 * (r / 0.27))
    bass_head(j, g, nr=40, na=10)
    wrap(j, lambda c, h: INK)
    return j.build()

PLANET = [(0.10, (176, 92, 40)), (0.07, (244, 214, 168)), (0.13, COL), (0.06, (206, 132, 70)), (0.12, (250, 226, 184)), (0.10, DEEP), (0.05, PALE),
          (0.11, (184, 96, 44)), (0.09, (246, 216, 170)), (0.10, COL), (0.07, (160, 80, 34))]

@design
def planet():
    j = job(); dot(j)
    def g(c):
        r = cr(c); y = (1 - c.py) / 2 + 0.018 * math.sin(c.px * 9 + c.py * 5) + 0.01 * math.sin(c.px * 21)
        acc = 0.0; col = PLANET[-1][1]
        for w, cc in PLANET:
            acc += w
            if y < acc: col = cc; break
        dx = (c.px - 0.30) / 0.24; dy = (c.py + 0.30) / 0.12; e = dx * dx + dy * dy
        if e < 1: col = (214, 70, 34) if e < 0.55 else (250, 226, 184)
        return mix(col, (60, 24, 10), smooth(max(0, (r - 0.62) / 0.36)) * 0.75)
    bass_head(j, g, nr=40, na=10)
    hoops(j, COL)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    if sys.argv[1] == 'zoom':
        ims = []
        for n in names:
            a = render_many(D[n](), NAME, [(128, 0)])[0]; al = a[..., 3] > 0; ys, xs = np.where(al)
            ims.append(up(on_bg(a[ys.min() - 4:ys.max() + 4, xs.min() - 4:xs.max() + 4]), 4))
        print(sheet(ims, cols=3, out=S + '/kz.png', labels=names))
    else:
        print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=4))
