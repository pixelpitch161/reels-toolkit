from v2 import *
from v2 import _flame
for k in ('sides', 'soundglow', 'sash'): D.pop(k)

@design
def ivory():
    j = job()
    IV = (238.0, 234.0, 224.0)
    def ft(c):
        p = where(c.x, c.y)
        if 0.020 <= p.e < 0.036: return Flat(COL, emit=True)
        s = arch(IV, p, 0.9)
        return Flat(s, emit=True)
    j.paint_quads(TOP, ft, CELL)
    j.face(RIBS, (232, 228, 220)); j.face(BACK, (190, 186, 180))
    fittings(j, fb=P_FIT, tail=P_FIT, chin=P_FIT, pegs=COL, fholes=(70, 30, 130), spec=0.6)
    return j.build()

@design
def neon():
    j = job()
    def f(p):
        if 0.018 <= p.e < 0.034: return GLOW
        return BLACK
    j.paint_quads(TOP, lambda c: f(where(c.x, c.y)), CELL)
    j.face(RIBS, shade(BLACK, 0.8)); j.face(BACK, shade(BLACK, 0.6))
    j.face(NECK + HEAD, (30, 26, 34)); j.face(SCROLL_IN, COL, emit=True)
    def edge(c):
        if c.n[2] < 0.9: return None
        return GLOW if abs(c.x - X0) > 0.036 - 0.012 * (c.y + 0.3) or c.y < -0.275 else None
    j.paint_quads(FB, edge, 0.008)
    j.face(PEGS, COL, emit=True); j.face(BRIDGE, (226, 170, 255), emit=True); j.face(FHOLES, (226, 170, 255), emit=True); j.face(TUNER, COL, emit=True)
    return j.build()

@design
def contours():
    j = job()
    def f(p):
        per = 0.058; k = p.e / per; duty = 0.86 - 0.80 * min(1, p.e / 0.25)
        return COL if (k % 1.0) < duty else WOOD
    body(j, f, ribs=COL, cell=0.008)
    return j.build()

@design
def worn():
    j = job()
    def f(p):
        n = vnoise(p.x, p.y, 0.10) * 0.65 + vnoise(p.x + 5, p.y, 0.035) * 0.35
        rub = 0.006 + 0.11 * max(0.0, n - 0.42)                             # edges rubbed bare in places
        jaw = 1 - math.hypot((p.x - 0.17) / 0.17, (p.y + 0.80) / 0.14)      # beside the tailpiece, under the jaw
        hand = 1 - math.hypot((p.x - 0.21) / 0.12, (p.y - 0.07) / 0.17)     # where the hand comes round the upper bout
        k = max((rub - p.e) / 0.02, jaw * 2.4 + (n - 0.5) * 2.0, hand * 2.6 + (n - 0.5) * 2.0)
        if k > 0.5: return WOOD_HI if k > 1.0 else (176, 70, 36)
        return COL if k < 0.12 else DARK
    body(j, f, ribs=lambda p: mix(WOOD, COL, 0.5), gloss=0.8)
    return j.build()

@design
def flame():
    j = job()
    def f(p):
        n = vnoise(p.au, p.y, 0.09)
        ph = (p.y + 0.34 * p.au + 0.10 * n) / 0.094
        k = 0.5 + 0.5 * math.sin(2 * math.pi * ph)
        w = 0.45 + 0.25 * vnoise(p.au + 3, p.y * 0.6, 0.13)
        if k > w + 0.22: return COL
        if k > w: return (188, 70, 176)
        if k > w - 0.16: return (176, 44, 70)
        return WOOD
    body(j, f, ribs=lambda p: COL if math.sin(2 * math.pi * p.y / 0.094) > 0.2 else WOOD, gloss=0.0)
    return j.build()

@design
def stripes():
    j = job()
    def f(p):
        if 0.080 <= p.au < 0.140: return COL
        if 0.058 <= p.au < 0.072 or 0.148 <= p.au < 0.162: return IVORY
        return WOOD
    body(j, f, gloss=1.0, cell=0.007)
    return j.build()

@design
def fire_wood():
    j = job()
    def f(p):
        yy = p.y - YB
        base = 0.10 + 0.02 * math.sin(p.u * 40)
        o = max(_flame(p.u, yy - 0.04), (base - yy) / 0.05)
        i = max(_flame(p.u, yy - 0.04, 0.62), (base - 0.045 - yy) / 0.05)
        if i > 0.12: return PW
        if o > 0.0: return COL
        if _flame(p.u, yy - 0.062, 1.10) > 0 or (base + 0.03 - yy) > 0: return DEEP
        return WOOD
    body(j, f, ribs=lambda p: COL if p.v < 0.3 else WOOD, gloss=0.0)
    fittings(j, pegs=COL)
    return j.build()

@design
def ripples():
    j = job()
    def f(p):
        d = math.hypot(p.u, (p.y - BRIDGE_Y) * 0.95); k = d / 0.092
        s = 1 - min(1, d / 0.60)
        return heat(0.35 + 0.65 * s) if (k % 1.0) < 0.22 + 0.22 * s else WOOD
    body(j, f, ribs=WOOD, gloss=0.0, cell=0.008)
    return j.build()

@design
def frame():
    j = job()
    def f(p):
        if p.e < 0.078: return COL
        if p.e < 0.092: return EBONY
        return WOOD
    body(j, f, ribs=COL, gloss=1.0)
    return j.build()

def _lengthwise(j, idxs, cols):
    def fn(c):
        if c.n[2] < 0.9: return cols[0] if c.n[0] < 0 else cols[-1]
        # the fingerboard tapers, so place by fraction across it
        return cols[min(len(cols) - 1, int(c.a * len(cols)))]
    j.paint_quads(idxs, fn, 0.007)

STR4 = [(96.0, 44.0, 170.0), (140.0, 70.0, 220.0), (184.0, 112.0, 255.0), (226.0, 186.0, 255.0)]

@design
def strings():
    j = job(); body(j, lambda p: WOOD, gloss=1.0)
    _lengthwise(j, FB, STR4); _lengthwise(j, TAIL, STR4)
    for i in PEGS:
        P = np.array(j.m['faces'][i]['P']); y = P[:, 1].mean()
        j.face(i, STR4[0] if y < 0.68 else STR4[1] if y < 0.71 else STR4[2] if y < 0.745 else STR4[3])
    return j.build()

@design
def glissando():
    j = job(); body(j, lambda p: WOOD, gloss=1.0)
    def fn(c):
        k = (0.616 - c.y) / (0.616 + 0.298)
        return ramp([(0, EBONY), (0.30, DEEP), (0.70, COL), (1, PW)], k)
    j.paint_quads(FB, fn, 0.012)
    fittings(j, tail=P_FIT, pegs=COL, spec=0.6)
    return j.build()

@design
def rays():
    j = job()
    def f(p):
        if p.e < 0.026: return WOOD
        ang = math.atan2(p.u, p.y - (YB - 0.10)); k = ang / math.radians(13.0) + 0.5
        if abs((k % 1.0) - 0.0) < 0.06 or (k % 1.0) > 0.94: return EBONY
        return heat(1 - 0.45 * smooth((p.v - 0.45) / 0.55)) if math.floor(k) % 2 == 0 else WOOD
    body(j, f, ribs=WOOD, gloss=0.0, cell=0.008)
    return j.build()

@design
def chevron():
    j = job()
    def f(p):
        k = (p.y - 0.75 * p.au - YB) / 0.19
        fr = k % 1.0
        if fr < 0.07 or fr > 0.93: return EBONY
        return COL if math.floor(k) % 2 == 0 else WOOD
    body(j, f, gloss=0.0, cell=0.008)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or [n for n in D if n not in ('today', 'arch_wood')]
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
