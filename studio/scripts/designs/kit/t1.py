"""Trumpet designs, first batch."""
from trumpet import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi
def ev(cols, k):
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))

SILVER = Flat(NICKEL, spec=0.9)
INK = (24.0, 22.0, 30.0)
def fl_only(fn):
    """fn(cell, f) on the flare only (f 0..1)."""
    return lambda c: fn(c, flare(c)) if flare(c) > 0 else None
def sect(c, n):
    """Position round the bell in n equal parts: (which part, 0..1 across it)."""
    k = (c.th / TAU + 1.0) % 1.0 * n
    return int(k) % n, k - int(k)

# ---------------------------------------------------------------- plain and simple
@design
def bell_():
    j = job(); enamel(j, 'bell', fl_only(lambda c, f: COL)); inside(j, COL)
    return j.build()

@design
def section():
    j = job(); enamel(j, 'bell', COL); inside(j, COL)
    return j.build()

@design
def valves_():
    j = job(); valves(j, casing=COL)
    return j.build()

@design
def slides_():
    j = job(); enamel(j, SLIDES, COL); enamel(j, 'lead', lambda c: COL if c.s > TS0 - 0.16 else None)
    return j.build()

@design
def lead_():
    j = job(); enamel(j, 'lead', lambda c: COL if c.s < TS0 - 0.16 else None)
    return j.build()

@design
def trim():
    j = job(); inside(j, COL); enamel(j, ['rim', 'bcaps', 'tcaps', 'buttons', 'ring', 'hook'], COL)
    return j.build()

@design
def lacq():
    j = job(); enamel(j, TUBES + ['casings'], COL); inside(j, PALE)
    return j.build()

# ---------------------------------------------------------------- third tone
@design
def black_():
    j = job(); enamel(j, TUBES, BLACK); valves(j, casing=COL); inside(j, COL); enamel(j, 'rim', COL)
    return j.build()

@design
def black_bell():
    j = job(); enamel(j, 'bell', fl_only(lambda c, f: BLACK)); inside(j, COL); enamel(j, 'rim', COL); valves(j, caps=BLACK)
    return j.build()

@design
def silver():
    j = job(); j.paint(TUBES + ['casings', 'rim', 'bcaps', 'tcaps', 'ring'], lambda c: SILVER)
    enamel(j, 'bell', fl_only(lambda c, f: COL)); inside(j, COL); valves(j, caps=COL)
    return j.build()

@design
def white_():
    j = job(); enamel(j, TUBES, WHITE); valves(j, casing=COL); inside(j, COL)
    return j.build()

@design
def neon():
    j = job(); G = Flat(COL, emit=True)
    j.paint(['lead'] + SLIDES + ['rim', 'bcaps', 'tcaps', 'buttons', 'ring'], lambda c: G)
    j.paint('bell', lambda c: G if flare(c) < 0 else Flat(INK, emit=True))
    j.paint('casings', lambda c: Flat(INK, emit=True)); inside(j, INK)
    return j.build()

# ---------------------------------------------------------------- fades
HEAT = [INK, (96.0, 50.0, 14.0), AMBER, DEEP, COL, PALE]

@design
def bloom():
    j = job(); enamel(j, 'bell', fl_only(lambda c, f: ev([BRASS, DEEP, COL, PALE], smooth(f)))); inside(j, PALE)
    return j.build()

@design
def ember():
    j = job(); enamel(j, 'bell', fl_only(lambda c, f: ev(HEAT[:5], f ** 1.5)), ds=0.012); inside(j, COL); enamel(j, 'rim', PALE)
    return j.build()

@design
def long_note():
    j = job(); enamel(j, ['mouth', 'lead', 'bell'], lambda c: ev(HEAT, 0.04 + c.G), chain='air', ds=0.03); inside(j, PALE)
    return j.build()

@design
def dipped():
    j = job()
    f = lambda c: ev([BRASS, BRASS, COL, COL], (c.ax[0] + 0.1) / 0.75)
    enamel(j, TUBES, f, ds=0.03); inside(j, COL)
    return j.build()

@design
def top_light():
    j = job()
    def f(c):
        up_ = float(c.out[1])
        return ev([INK, AMBER, COL, PALE], (up_ + 0.75) / 1.5)
    j.paint(['bell', 'lead'] + SLIDES, lambda c: Flat(f(c), emit=True), nk=3, ds=0.2); inside(j, COL)
    return j.build()

@design
def three_valves():
    j = job(); T = [PALE, COL, AMBER]
    for i, (cas, sl) in enumerate(((16, 'slide1'), (22, 'slide2'), (28, 'slide3'))):
        enamel(j, [cas, sl], T[i])
    return j.build()

@design
def halftone():
    j = job(); N = 9
    def f(c, x):
        i = math.floor(x * N); p = x * N - i
        return COL if p > 1 - (0.14 + 0.86 * (i / (N - 1)) ** 1.1) else BLACK
    enamel(j, 'bell', fl_only(f), ds=0.004); inside(j, COL)
    return j.build()

# ---------------------------------------------------------------- patterns
@design
def bee():
    j = job(); inside(j, COL)
    enamel(j, 'bell', fl_only(lambda c, f: COL if int(f * 9) % 2 == 0 else BLACK), ds=0.008)
    return j.build()

@design
def swirl():
    j = job(); inside(j, COL)
    enamel(j, 'bell', fl_only(lambda c, f: COL if (c.th / TAU * 4 + f * 2.2) % 1 < 0.5 else BLACK), ds=0.008, nk=8)
    return j.build()

@design
def checker():
    j = job(); inside(j, COL)
    enamel(j, 'bell', fl_only(lambda c, f: COL if (sect(c, 16)[0] + int(f * 10)) % 2 == 0 else BLACK), ds=0.008, nk=8)
    return j.build()

@design
def tent():
    j = job(); inside(j, COL)
    enamel(j, 'bell', fl_only(lambda c, f: COL if sect(c, 16)[0] % 2 == 0 else WHITE), nk=8, ds=0.03)
    return j.build()

@design
def crown():
    j = job(); inside(j, COL)
    def f(c, x):
        a = sect(c, 8)[1]; tip = 1 - 0.72 * (1 - abs(2 * a - 1))
        return COL if x > tip else BLACK if x > tip - 0.035 else None
    enamel(j, 'bell', fl_only(f), nk=10, ds=0.008)
    return j.build()

@design
def garland():
    j = job(); inside(j, COL)
    def f(c, x):
        a = sect(c, 8)[1]; edge = 0.62 + 0.16 * (1 - (2 * a - 1) ** 2) ** 0.5
        return BLACK if x > edge + 0.03 else COL if x > edge else None
    enamel(j, 'bell', fl_only(f), nk=10, ds=0.006); enamel(j, 'rim', COL); valves(j, caps=BLACK)
    return j.build()

@design
def racing():
    j = job(); inside(j, COL)
    def f(c, x):
        z = float(c.out[2]); a = math.acos(max(-1, min(1, z))) * c.r      # distance round the bell from the line facing the viewer
        w = 0.012 + 0.03 * x
        return BLACK if a < w else WHITE if a < w * 1.5 else COL
    enamel(j, 'bell', lambda c: f(c, max(0.0, flare(c))) if c.s > 0.76 else COL, nk=10, ds=0.03)
    return j.build()

@design
def hazard():
    j = job(); inside(j, COL)
    enamel(j, 'casings', lambda c: COL if ((c.th + 4) * c.r / 0.05 + c.s / 0.05) % 1 < 0.5 else BLACK, nk=6, ds=0.008)
    enamel(j, 'bell', fl_only(lambda c, f: (COL if (sect(c, 12)[1] * 0 + c.th / TAU * 12 + f * 3) % 1 < 0.5 else BLACK) if f > 0.72 else None), nk=10, ds=0.008)
    return j.build()

@design
def taxi():
    j = job(); enamel(j, TUBES + ['casings'], COL); inside(j, COL); valves(j, caps=BLACK)
    def f(c, x):
        if 0.56 <= x < 0.80: return BLACK if (sect(c, 16)[0] + int((x - 0.56) / 0.12)) % 2 == 0 else WHITE
    enamel(j, 'bell', fl_only(f), nk=8, ds=0.006)
    return j.build()

def hexd(u, v):
    """Distance to the nearest cell wall of a honeycomb (cells one unit apart along u), and that cell's id."""
    best = []
    for row in (math.floor(v / 0.866) + d for d in (-1, 0, 1, 2)):
        off = 0.5 * (row % 2)
        for col in (math.floor(u - off) + d for d in (-1, 0, 1, 2)):
            best.append((math.hypot(u - (col + off), v - row * 0.866), col, row))
    best.sort()
    return (best[1][0] - best[0][0]) / 2, best[0][1], best[0][2]

@design
def honeycomb():
    j = job(); inside(j, COL)
    def f(c):
        N = 10; u = c.th / TAU * N; v = math.log(max(c.r, 0.02) / 0.03) * N / TAU * 1.05
        d, col, row = hexd(u, v)
        if d < 0.07: return (70.0, 40.0, 10.0)
        return [COL, DEEP, COL, PALE, AMBER][int(h01(col % N, row) * 5)]
    enamel(j, 'bell', lambda c: f(c) if flare(c) > 0.12 else None, nk=10, ds=0.005)
    return j.build()

@design
def daffodil():
    j = job(); inside(j, (255, 170, 40))
    def f(c, x):
        a = sect(c, 12)[1]; frill = 0.86 + 0.07 * math.cos(a * TAU)
        if x > frill: return (255.0, 150.0, 30.0)
        return ev([BRASS, COL, COL, PALE], x / 0.86)
    enamel(j, 'bell', fl_only(f), nk=10, ds=0.008)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
