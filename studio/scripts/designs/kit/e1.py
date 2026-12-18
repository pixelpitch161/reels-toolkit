"""Euphonium designs, first batch."""
from euphonium import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi
def ev(cols, k):
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))
def sect(c, n):
    """Position round a tube in n equal parts: (which part, 0..1 across it)."""
    k = (c.th / TAU + 1.0) % 1.0 * n
    return int(k) % n, k - int(k)
HEAT = [INK, (96.0, 50.0, 14.0), RUST, DEEP, COL, PALE]

# ---------------------------------------------------------------- plain and simple
@design
def inside_():
    j = job(); inside(j, COL)
    return j.build()

@design
def flare_():
    j = job(); enamel(j, 'bell', lambda c: COL if c.s > FL0 else None); inside(j, COL)
    return j.build()

@design
def stack():
    j = job(); enamel(j, 'bell', COL); inside(j, COL)
    return j.build()

@design
def wrap_():
    j = job(); enamel(j, ['bow', 'loop'], COL)
    return j.build()

@design
def valves_():
    j = job(); valves(j, casing=COL)
    return j.build()

@design
def slides_():
    j = job(); enamel(j, ['slides', 'links'], COL)
    return j.build()

@design
def lacq():
    j = job(); enamel(j, TUBES + VALVES, COL); inside(j, PALE)
    return j.build()

@design
def candy():
    L = Lac((196, 112, 8), hi=(255, 226, 120), mid=COL, spec=0.8)
    j = job(); j.paint(TUBES + VALVES, lambda c: L); inside(j, COL)
    return j.build()

# ---------------------------------------------------------------- third tone
@design
def gold_wash():
    j = job(); plate(j); inside(j, COL); throat(j, RUST)
    return j.build()

@design
def silver_bell():
    j = job(); plate(j); enamel(j, 'bell', COL); inside(j, COL); valves(j, caps=COL)
    return j.build()

@design
def black_():
    j = job(); enamel(j, TUBES, BLACK); valves(j, casing=COL); inside(j, COL); enamel(j, 'rim', COL)
    return j.build()

@design
def black_bell():
    j = job(); enamel(j, 'bell', BLACK); inside(j, COL); enamel(j, 'rim', COL); valves(j, caps=BLACK)
    return j.build()

@design
def white_():
    j = job(); enamel(j, TUBES, WHITE); valves(j, casing=COL); inside(j, COL); enamel(j, 'rim', COL)
    return j.build()

@design
def split():
    j = job(); enamel(j, ['bow', 'loop', 'slides', 'links', 'lead'], BLACK); enamel(j, 'bell', COL); inside(j, COL)
    return j.build()

@design
def neon():
    j = job(); G = Flat(COL, emit=True); K = Flat(INK, emit=True)
    j.paint(['bell', 'bow'] + VALVES, lambda c: K); j.paint(['loop', 'slides', 'links', 'lead', 'rim', 'caps', 'buttons', 'bferr', 'jferr'], lambda c: G)
    inside(j, lambda c, x: K if x < 0.82 else G, ds=0.01); throat(j, INK)
    return j.build()

# ---------------------------------------------------------------- fades
@design
def long_note():
    j = job(); enamel(j, ['lead', 'loop', 'bow', 'bell'], lambda c: ev(HEAT, 0.02 + c.G * 0.9), chain='air', ds=0.03); inside(j, PALE)
    return j.build()

@design
def sunrise():
    j = job(); plate(j)
    enamel(j, TUBES + VALVES, lambda c: None if c.ax[1] > 0.25 else en(ev([COL, COL, NICKEL], (c.ax[1] + 0.45) / 0.7), c) if c.ax[1] > -0.45 else COL, ds=0.02)
    return j.build()

@design
def mortar():
    j = job(); enamel(j, TUBES, BLACK); valves(j, caps=COL)
    inside(j, lambda c, x: ev([(255, 250, 220), PALE, COL, DEEP, RUST, INK], x ** 0.8), depth=False, ds=0.008); throat(j, (255, 250, 220)); enamel(j, 'rim', COL)
    return j.build()

@design
def halftone():
    j = job(); N = 12
    def f(c):
        x = rise(c); i = math.floor(x * N); p = x * N - i
        return COL if p > 1 - (0.10 + 0.9 * (i / (N - 1)) ** 1.1) else BLACK
    enamel(j, 'bell', f, ds=0.005); inside(j, COL)
    return j.build()

@design
def four_valves():
    j = job(); T = [PALE, COL, DEEP, RUST]
    for i, cas in enumerate((11, 16, 21, 26)): enamel(j, [cas], T[i])
    enamel(j, [31], PALE); enamel(j, [32], DEEP); enamel(j, [33, 36, 37], RUST)
    return j.build()

@design
def sunburst():
    j = job(); inside(j, lambda c, x: ev([PALE, COL, DEEP, RUST, (50, 26, 10)], x ** 1.3), depth=False, ds=0.008); throat(j, PALE)
    return j.build()

# ---------------------------------------------------------------- patterns
@design
def bee():
    j = job(); enamel(j, 'bell', lambda c: COL if int(rise(c) * 11) % 2 == 0 else BLACK, ds=0.008); inside(j, COL)
    return j.build()

@design
def tent():
    j = job(); enamel(j, 'bell', lambda c: COL if sect(c, 12)[0] % 2 == 0 else WHITE, ds=0.2); inside(j, lambda c, x: COL if sect(c, 12)[0] % 2 == 0 else WHITE)
    return j.build()

def hexd(u, v):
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
        N = 12; u = c.th / TAU * N; v = c.s / (TAU * 0.135 / N)
        d, col, row = hexd(u, v)
        if d < 0.08: return (70.0, 40.0, 10.0)
        return [COL, DEEP, COL, PALE, (224, 140, 20)][int(h01(col % N, row) * 5)]
    enamel(j, 'bell', f, nk=8, ds=0.008)
    return j.build()

DRIPS = [0.50, 0.16, 0.34, 0.72, 0.22, 0.44, 0.12, 0.60, 0.28, 0.40, 0.18, 0.56]
def drip(c, n=12):
    """True where honey running down from the rim covers the cell."""
    d = BL - c.s
    if d < 0.30: return True
    i, a = sect(c, n); w = 0.30; L = 0.30 + DRIPS[i] * 0.9
    x = abs(a - 0.5)
    if x > w: return d < 0.30 + 0.03 * (1 - min(1, (x - w) / (0.5 - w))) * 0 + 0.012
    if d < L: return True
    arc = TAU * c.r / n
    return math.hypot(x * arc, d - L) < w * arc

@design
def honey_drip():
    j = job(); enamel(j, TUBES, BLACK); enamel(j, 'bell', lambda c: COL if drip(c) else None, nk=8, ds=0.008); inside(j, COL); enamel(j, 'rim', PALE)
    valves(j, casing=COL)
    return j.build()

@design
def racing():
    j = job()
    def f(c):
        a = facing(c); w = 0.03 * c.r / 0.12
        return BLACK if a < w else WHITE if a < w * 1.5 else COL
    enamel(j, 'bell', f, nk=10, ds=0.2); inside(j, COL)
    return j.build()

@design
def taxi():
    j = job(); enamel(j, TUBES + VALVES, COL); inside(j, COL); valves(j, caps=BLACK)
    def f(c):
        if 0.80 <= c.s < 0.98: return BLACK if (sect(c, 12)[0] * 2 + int(sect(c, 12)[1] * 2) + int((c.s - 0.80) / 0.06)) % 2 == 0 else WHITE
    enamel(j, 'bell', f, nk=4, ds=0.01)
    return j.build()

@design
def sunflower():
    j = job()
    def f(c, x):
        a = sect(c, 12)[1]; tip = 1 - abs(2 * a - 1)             # 1 along the middle of a petal
        return COL if x < 0.25 + 0.75 * tip ** 0.6 else (60.0, 34.0, 10.0)
    inside(j, lambda c, x: (PALE if x < 0.18 else f(c, x)), depth=False, nk=10, ds=0.006); throat(j, (60, 34, 10))
    return j.build()

@design
def bullseye():
    j = job(); inside(j, lambda c, x: COL if int(x * 5) % 2 == 0 else BLACK, depth=False, ds=0.006); throat(j, COL)
    enamel(j, 'bell', lambda c: BLACK)
    return j.build()

@design
def rays():
    j = job(); inside(j, lambda c, x: COL if sect(c, 12)[0] % 2 == 0 else PALE, depth=False); throat(j, (255, 244, 200))
    return j.build()

@design
def owl_eye():
    j = job()
    def f(c, x):
        if x > 0.88: return INK
        s = h01(int(c.th / TAU * 48), 3.0)
        return ev([PALE, COL, DEEP], x * 0.9 + (s - 0.5) * 0.5)
    inside(j, f, depth=False, nk=4, ds=0.008); throat(j, (12, 10, 14)); enamel(j, 'bell', WHITE)
    return j.build()

@design
def cone():
    j = job()
    def f(c):
        x = rise(c)
        return WHITE if 0.30 < x < 0.42 or 0.55 < x < 0.67 else COL
    enamel(j, 'bell', f, ds=0.01); inside(j, COL); enamel(j, 'bow', BLACK)
    return j.build()

@design
def counted():
    j = job()
    for i, cas in enumerate((11, 16, 21, 26)):
        def f(c, n=i + 1):
            for k in range(n):
                if abs(c.t - (0.5 + (k - (n - 1) / 2) * 0.17)) < 0.045: return BLACK
            return COL
        enamel(j, [cas], f, ds=0.006)
    return j.build()

@design
def fizz():
    j = job()
    def f(c):
        d = BL - c.s; i, a = sect(c, 12)
        edge = 0.36 + 0.05 * math.sin(c.th * 3) + 0.03 * math.sin(c.th * 7 + 1)
        if d < edge: return WHITE
        u = c.th * c.r / 0.05; v = c.s / 0.05
        cu, cv = round(u), round(v)
        if h01(cu, cv) > 0.72 and math.hypot(u - cu, v - cv) < 0.28: return PALE
        return ev([RUST, DEEP, COL], rise(c) * 1.3)
    enamel(j, 'bell', f, nk=8, ds=0.008); inside(j, WHITE); enamel(j, 'bow', RUST)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
