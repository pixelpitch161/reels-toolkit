from v1 import *

PW = (236.0, 196.0, 255.0)                 # pale purple light
GLOW = Flat((214.0, 150.0, 255.0), emit=True)
DEEP = (70.0, 30.0, 130.0)
P_FIT = (150.0, 80.0, 226.0)               # purple for fittings (a touch deeper so they sit apart from a purple top)


def heat(k):
    """Wood to purple through crimson and magenta (no muddy middle)."""
    return ramp([(0, WOOD), (0.35, (176, 44, 70)), (0.68, (188, 70, 176)), (1, COL)], k)


def faces_n(j, idxs, test):
    return [i for i in idxs if test(np.array(j.m['faces'][i]['n']))]


# ------------------------------------------------------------ plain and simple
@design
def fit():
    j = job(); body(j, lambda p: WOOD, gloss=1.0)
    fittings(j, fb=P_FIT, tail=P_FIT, chin=P_FIT, pegs=COL, spec=0.6)
    return j.build()

@design
def purfled():
    j = job()
    body(j, lambda p: COL if 0.020 <= p.e < 0.034 or 0.046 <= p.e < 0.056 else WOOD, gloss=1.0)
    fittings(j, pegs=COL, tuner=COL, fholes=(96, 40, 190))
    j.face(SCROLL_IN, DARK)
    return j.build()

@design
def top():
    j = job()
    body(j, lambda p: purfle(p, EBONY, COL, 0.020, 0.032), ribs=WOOD, gloss=1.0)
    return j.build()

@design
def stained():
    j = job()
    body(j, lambda p: purfle(p, shade(MAPLE, 0.92), COL), gloss=1.0)
    return j.build()

@design
def sides():
    j = job()
    body(j, lambda p: WOOD, ribs=(226.0, 126.0, 255.0), gloss=1.0)
    wood(j, (226.0, 126.0, 255.0), NECK + HEAD); j.face(SCROLL_IN, DARK)
    fittings(j, chin=P_FIT, spec=0.6)
    return j.build()

@design
def glow():
    j = job()
    body(j, lambda p: mix(WOOD, (214, 110, 235), 0.85 * smooth(1 - p.f / 0.085) ** 1.5), ribs=WOOD, gloss=1.0)
    fittings(j, fholes=(226, 170, 255), tuner=COL)
    return j.build()


# ------------------------------------------------------------ with a third tone
@design
def midnight():
    j = job()
    body(j, lambda p: purfle(p, COL, BLACK, 0.020, 0.036), gloss=1.6)
    fittings(j, fholes=(206, 140, 255), pegs=COL, tail=P_FIT, tuner=MAPLE, spec=0.6)
    return j.build()

@design
def tuxedo():
    j = job()
    body(j, lambda p: purfle(p, MAPLE, BLACK, 0.020, 0.032), ribs=WOOD, gloss=1.6)
    fittings(j, fb=P_FIT, tail=P_FIT, chin=P_FIT, pegs=COL, spec=0.6)
    return j.build()

@design
def ivory():
    j = job()
    body(j, lambda p: purfle(p, COL, WHITE, 0.020, 0.036), gloss=0.8)
    fittings(j, fb=P_FIT, tail=P_FIT, chin=P_FIT, pegs=COL, fholes=(70, 30, 130), spec=0.6)
    return j.build()

@design
def neon():
    j = job()
    def f(p):
        if 0.018 <= p.e < 0.036: return GLOW
        return BLACK
    j.paint_quads(TOP, lambda c: f(where(c.x, c.y)), CELL)
    j.face(RIBS, shade(BLACK, 0.8)); j.face(BACK, shade(BLACK, 0.6))
    j.face(NECK + HEAD, (30, 26, 34)); j.face(SCROLL_IN, COL, emit=True)
    fittings(j, fholes=(226, 170, 255), pegs=COL, tuner=COL, bridge=(226, 170, 255))
    j.face(PEGS, COL, emit=True); j.face(BRIDGE, (226, 170, 255), emit=True)
    return j.build()

@design
def black_burst():
    j = job()
    body(j, lambda p: ramp([(0, BLACK), (0.25, (60, 26, 110)), (0.7, COL), (1, (208, 150, 255))], smooth(min(1, p.e / 0.22))), ribs=BLACK, gloss=1.0)
    fittings(j, pegs=COL)
    return j.build()

@design
def ebony_wood():
    """Black lower half melting into bare wood."""
    j = job()
    body(j, lambda p: ramp([(0, BLACK), (0.45, (70, 22, 20)), (1, WOOD)], smooth((p.v - 0.18) / 0.5)), gloss=1.0)
    fittings(j, fb=P_FIT, tail=P_FIT, chin=P_FIT, pegs=COL, spec=0.6)
    return j.build()


# ------------------------------------------------------------ fades
@design
def burst():
    j = job()
    body(j, lambda p: ramp([(0, DARK), (0.22, COL), (0.52, (196, 76, 150)), (0.78, (206, 88, 60)), (1, WOOD_HI)], smooth(min(1, p.e / 0.24))), ribs=DARK, gloss=1.0)
    return j.build()

@design
def heartwood():
    j = job()
    body(j, lambda p: heat(smooth((p.e - 0.03) / 0.22)), ribs=WOOD, gloss=1.0)
    return j.build()

@design
def dipped():
    j = job()
    body(j, lambda p: heat(smooth((0.62 - p.v) / 0.5)), gloss=1.0)
    return j.build()

@design
def topdown():
    j = job()
    body(j, lambda p: heat(smooth((p.v - 0.30) / 0.55)), gloss=1.0)
    wood(j, COL, NECK + HEAD); j.face(SCROLL_IN, DARK)
    return j.build()

@design
def dusk():
    j = job()
    body(j, lambda p: ramp([(0, BLACK), (0.30, DEEP), (0.55, COL), (0.78, (188, 64, 120)), (1, WOOD)], smooth(p.v * 1.02)), gloss=1.0)
    return j.build()

@design
def soundglow():
    j = job()
    def f(p):
        d = min(p.f, math.hypot(p.u, p.y - BRIDGE_Y) * 0.9)
        return heat(smooth(1 - (p.f - 0.01) / 0.20))
    body(j, f, ribs=WOOD, gloss=1.0)
    fittings(j, fholes=(60, 20, 110))
    return j.build()

@design
def contours():
    j = job()
    def f(p):
        per = 0.042; k = p.e / per; duty = 0.92 - 0.95 * min(1, p.e / 0.26)
        return COL if (k % 1.0) < duty else WOOD
    body(j, f, ribs=COL, cell=0.009)
    return j.build()

@design
def sidefade():
    j = job()
    body(j, lambda p: heat(smooth(0.5 - p.u / 0.46)), gloss=1.0)
    for i in NECK + HEAD:
        n = j.m['faces'][i]['n']
        if n[0] < -0.5: j.face(i, shade(COL, RIB))
    fittings(j)
    for k in range(4):                                # pegs: bass side purple
        pass
    return j.build()

@design
def worn():
    j = job()
    def f(p):
        n = vnoise(p.x, p.y, 0.05) * 0.6 + vnoise(p.x, p.y, 0.02) * 0.4
        wear = 0.050 + 0.06 * n                                           # edges rubbed bare all round
        chin = 1 - math.hypot((p.x - 0.19) / 0.20, (p.y + 0.80) / 0.17)   # where the chin and shoulder sit
        hand = 1 - math.hypot((p.x - 0.20) / 0.13, (p.y - 0.10) / 0.16)   # where the hand comes round the upper bout
        k = max((wear - p.e) / 0.03, chin * 2.2 + (n - 0.5) * 1.6, hand * 2.4 + (n - 0.5) * 1.6)
        if k > 0.5: return WOOD_HI if k > 0.95 else mix(WOOD_HI, WOOD, 0.6)
        return COL if k < 0.15 else DARK
    body(j, f, ribs=lambda p: mix(WOOD, COL, 0.35), gloss=0.8)
    return j.build()


# ------------------------------------------------------------ patterns and decals
@design
def flame():
    j = job()
    def f(p):
        n = vnoise(p.au, p.y, 0.07)
        ph = (p.y + 0.42 * p.au + 0.06 * n) / 0.062
        k = 0.5 + 0.5 * math.sin(2 * math.pi * ph)
        k = smooth(k) * (0.55 + 0.45 * vnoise(p.au + 3, p.y, 0.11))
        return heat(step(k, 4) * 0.95)
    body(j, f, ribs=lambda p: heat(0.9 * step(smooth(0.5 + 0.5 * math.sin(2 * math.pi * p.y / 0.062)), 3)), gloss=0.0)
    return j.build()

@design
def split():
    j = job()
    def f(p):
        if abs(p.u) < 0.007: return EBONY
        return COL if p.u < 0 else WOOD
    body(j, f, gloss=1.0)
    for i in NECK + HEAD + SCROLL_IN:
        n = j.m['faces'][i]['n']
        if n[0] < -0.5: j.face(i, shade(COL, RIB))
    for i in PEGS:
        if np.mean([q[0] for q in j.m['faces'][i]['P']]) < X0: j.face(i, COL)
    return j.build()

@design
def stripes():
    j = job()
    def f(p):
        if 0.078 <= p.au < 0.138: return COL
        if 0.060 <= p.au < 0.070 or 0.146 <= p.au < 0.156: return IVORY
        return WOOD
    body(j, f, gloss=1.0)
    return j.build()

@design
def harlequin():
    j = job()
    def f(p):
        if p.e < 0.030: return WOOD
        if p.e < 0.042: return IVORY
        a = p.u / 0.085 + (p.y - BRIDGE_Y) / 0.125; b = p.u / 0.085 - (p.y - BRIDGE_Y) / 0.125
        return COL if (math.floor(a) + math.floor(b)) % 2 == 0 else BLACK
    body(j, f, ribs=WOOD, gloss=0.0)
    return j.build()

@design
def inlay():
    j = job()
    def f(p):
        e0, e1 = 0.020, 0.078
        if e0 <= p.e < e0 + 0.008 or e1 - 0.008 <= p.e < e1: return COL
        if e0 + 0.008 <= p.e < e1 - 0.008:
            ec = (e0 + e1) / 2; per = 0.085; a = (p.a / per) % 1.0
            da = abs(a - 0.5) * per; de = abs(p.e - ec)
            if da / 0.024 + de / 0.019 < 1: return COL                 # diamond
            a2 = abs(a - (0.0 if a < 0.5 else 1.0)) * per
            if math.hypot(a2, de) < 0.011: return IVORY                 # dot
            return EBONY
        return WOOD
    body(j, f, ribs=WOOD, cell=0.008)
    fittings(j, pegs=COL)
    return j.build()

TONGUES = [(-0.27, 0.24, 0.060, 0.5), (-0.17, 0.46, 0.075, 2.1), (-0.055, 0.34, 0.070, 4.0), (0.07, 0.60, 0.085, 1.2), (0.185, 0.40, 0.072, 3.3), (0.275, 0.26, 0.058, 5.2)]

def _flame(u, yy, scale=1.0, lift=0.0):
    """Is (u, height above the bottom) inside the fire? Six tongues that lean and taper."""
    best = -1.0
    for x0, h, w, ph in TONGUES:
        h = h * scale + lift
        if yy > h or yy < -0.05: continue
        t = max(0.0, yy) / h
        cx = x0 + 0.045 * math.sin(t * 3.4 + ph) * t
        half = w * scale * (1 - t) ** 0.75 * (1 + 0.5 * t * (1 - t))
        best = max(best, 1 - abs(u - cx) / max(1e-6, half))
    return best

@design
def fire():
    j = job()
    def f(p):
        yy = p.y - YB
        base = 0.10 + 0.02 * math.sin(p.u * 40)
        o = max(_flame(p.u, yy - 0.04), (base - yy) / 0.05)
        i = max(_flame(p.u, yy - 0.04, 0.62), (base - 0.045 - yy) / 0.05)
        if i > 0.12: return PW
        if o > 0.0: return COL
        if max(_flame(p.u, yy - 0.04, 1.0, 0.0), 0) == 0 and _flame(p.u * 0.97, yy - 0.055, 1.08) > 0: return DARK
        return BLACK
    body(j, f, ribs=lambda p: COL if p.v < 0.3 else BLACK, gloss=0.0)
    fittings(j, pegs=COL, fholes=(206, 140, 255))
    return j.build()

@design
def nocturne():
    j = job()
    def f(p):
        sky = ramp([(0, BLACK), (0.45, DEEP), (1, COL)], smooth(p.v))
        g = 0.058; i, jj = math.floor(p.x / g), math.floor(p.y / g)
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                a, b = i + di, jj + dj
                if h01(a, b, 7) < 0.34:
                    sx = (a + 0.2 + 0.6 * h01(a, b, 1)) * g; sy = (b + 0.2 + 0.6 * h01(a, b, 2)) * g
                    dx, dy = abs(p.x - sx), abs(p.y - sy); big = h01(a, b, 3) < 0.3
                    if max(dx, dy) < 0.0075 or (big and ((dx < 0.0075 and dy < 0.022) or (dy < 0.0075 and dx < 0.022))): return WHITE if big else PW
        mx, my = 0.15, -0.02                                              # crescent moon on the upper bout
        if math.hypot(p.x - mx, p.y - my) < 0.062 and math.hypot(p.x - mx - 0.032, p.y - my - 0.022) > 0.058: return MAPLE
        return sky
    body(j, f, ribs=lambda p: ramp([(0, BLACK), (0.45, DEEP), (1, COL)], smooth(p.v)), gloss=0.0)
    fittings(j, pegs=MAPLE)
    return j.build()

@design
def ripples():
    j = job()
    def f(p):
        d = math.hypot(p.u, (p.y - BRIDGE_Y) * 0.92); k = d / 0.068
        s = 1 - min(1, d / 0.62)
        return heat(0.25 + 0.75 * s) if (k % 1.0) < 0.30 + 0.30 * s else WOOD
    body(j, f, ribs=WOOD, gloss=0.0, cell=0.010)
    return j.build()

@design
def baroque():
    j = job()
    body(j, lambda p: COL if 0.020 <= p.e < 0.032 or 0.044 <= p.e < 0.054 else WOOD, gloss=1.0)
    def herring(c):
        if c.n[2] < 0.9: return P_FIT
        u = c.x - X0; k = (c.y + abs(u) * 1.0) / 0.034
        if abs(u) < 0.0045: return EBONY
        return COL if math.floor(k) % 2 == 0 else IVORY
    j.paint_quads(FB, herring, 0.0085)
    j.paint_quads(TAIL, herring, 0.0085)
    fittings(j, pegs=IVORY, chin=EBONY)
    return j.build()

@design
def checker():
    j = job()
    def f(p):
        if p.e < 0.052:
            r = int(p.e / 0.026); k = int(p.a / 0.0262)
            return COL if (r + k) % 2 == 0 else BLACK
        if p.e < 0.062: return IVORY
        return WOOD
    body(j, f, ribs=BLACK, cell=0.0087)
    fittings(j, pegs=COL)
    return j.build()

@design
def sash():
    j = job()
    def f(p):
        d = (p.u * 0.62 + (p.y + 0.36) * 0.78)                     # across the waist, shoulder to hip
        if abs(d) < 0.085: return COL
        if abs(d) < 0.100: return IVORY
        return WOOD
    body(j, f, gloss=1.0)
    return j.build()

@design
def wings():
    """Purple sweeps in from both sides of each bout and leaves a wood hourglass down the middle."""
    j = job()
    def f(p):
        w = 0.085 + 0.10 * abs(math.sin((p.v - 0.05) * math.pi * 1.0))
        k = (p.au - w) / 0.05
        if -0.22 < k < 0: return EBONY
        return COL if k >= 0 else WOOD
    body(j, f, ribs=COL, gloss=1.0)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or [n for n in D if n not in ('today', 'arch_wood')]
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
