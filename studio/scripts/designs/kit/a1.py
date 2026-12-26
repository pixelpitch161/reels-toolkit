"""Accordion designs, first batch."""
from accordion import *
D = {}
def design(f): D[f.__name__] = f; return f

def ev(cols, k):
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))

INK = (30.0, 28.0, 36.0)
def bellows(j, a=COL, b=DARK): folds(j, lambda k, near: a if near else b)
def trim(j, col=COL):
    j.face(GRILLE, col); j.face(SLATS, col)

# ---------------------------------------------------------------- plain and simple
@design
def sharps_():
    j = job(); sharps(j, lambda k, Y: COL)
    return j.build()

@design
def body_():
    j = job(); body(j, COL)
    return j.build()

@design
def bellows_():
    j = job(); bellows(j)
    return j.build()

@design
def keys_():
    j = job(); keys(j, lambda p: COL)
    return j.build()

@design
def tips():
    j = job(); keys(j, lambda p: COL if p.u < TIP else None)
    return j.build()

@design
def lacq():
    j = job(); body(j, COL); bellows(j, DEEP, DARK); trim(j, DARK); j.face(STRIP, DEEP)
    return j.build()

@design
def reversed_():
    j = job(); keys(j, lambda p: INK, sep=1.5); sharps(j, lambda k, Y: COL); bellows(j)
    return j.build()

# ---------------------------------------------------------------- third tone
@design
def white():
    j = job(); body(j, WHITE); bellows(j); sharps(j, lambda k, Y: COL); trim(j, DARK)
    return j.build()

@design
def gold():
    j = job(); bellows(j); sharps(j, lambda k, Y: COL)
    j.paint(['bars'], lambda c: Flat(GOLD, spec=0.9)); j.face(STRIP, GOLD, spec=0.8); j.face(SLATS, GOLD)
    for fs in SWITCH: j.face(fs, (150, 112, 40))
    G = Flat(GOLD, spec=0.8)
    box(j, [T_KEYS], lambda c: G if (0.725 < c.y < 0.745 or -0.685 < c.y < -0.665) else None, 0.01)
    box(j, [T_TOP, B_TOP], lambda c: G if min(c.a, 1 - c.a, c.b, 1 - c.b) < 0.08 else None, 0.02)
    return j.build()

@design
def neon():
    j = job(); G = shown(COL)
    def f(p):
        if p.fr < 0.16 or p.u < 0.035: return G
        return shown((20, 18, 26))
    keys(j, f, cell=0.007)
    sharps(j, lambda k, Y: COL)
    j.paint(['bars'], lambda c: G)
    for d in DOTS: j.face(d, COL, emit=True)
    folds(j, lambda k, near: (16, 14, 20))
    box(j, [T_TOP, B_TOP], lambda c: G if min(c.a, 1 - c.a) < 0.05 or min(c.b, 1 - c.b) < 0.05 else None, 0.012)
    j.face(SLATS, COL, emit=True)
    return j.build()

# ---------------------------------------------------------------- fades
@design
def key_fade():
    j = job(); keys(j, lambda p: ev([K_WHITE, PALE, COL, DEEP], p.i / (NKEYS - 1)))
    return j.build()

@design
def dusk():
    j = job(); keys(j, lambda p: ev([PALE, COL, DEEP, PLUM, INK], p.i / (NKEYS - 1)), sep=0.86); sharps(j, lambda k, Y: WHITE)
    return j.build()

@design
def dipped():
    j = job(); keys(j, lambda p: ev([COL, COL, PALE, K_WHITE, K_WHITE], p.u / 0.62))
    return j.build()

@design
def sharps_fade():
    j = job(); sharps(j, lambda k, Y: ev([PALE, COL, DEEP, PLUM, INK], k / 16))
    return j.build()

@design
def middle():
    j = job(); keys(j, lambda p: ev([COL, PALE, K_WHITE, K_WHITE], abs(p.i - 11.5) / 11.5 * 1.15))
    return j.build()

@design
def body_fade():
    j = job()
    f = lambda c: ev([INK, PLUM, DARK, COL, COL], (c.y + 0.77) / 1.54)
    box(j, TREBLE + BASS, f, 0.03); bellows(j, DARK, PLUM)
    return j.build()

@design
def squeeze():
    j = job(); j.face(TREBLE, COL)
    folds(j, lambda k, near: ev([COL, DEEP, DARK, PLUM, INK], k / 27))
    return j.build()

# ---------------------------------------------------------------- patterns
@design
def candy():
    j = job(); keys(j, lambda p: COL if p.i % 2 == 0 else None)
    return j.build()

BOUNDS = [KY0 - (k + 1) * KW for k in range(NKEYS - 1)]         # the line between key k and k+1
def group(i):
    """Which run of white keys key i belongs to (runs are split where two keys meet with no black key between them)."""
    g = 0
    for k in range(i):
        if not any(abs(BOUNDS[k] - y) < 0.01 for y in SHARP_Y): g += 1
    return g

GROUP = [group(i) for i in range(NKEYS)]

@design
def octaves():
    j = job(); keys(j, lambda p: COL if GROUP[p.i] % 2 == 0 else None)
    return j.build()

@design
def equaliser():
    j = job()
    L = [0.30 + 0.26 * math.sin(i * 0.9) + 0.18 * math.sin(i * 2.3 + 1) + 0.12 * math.sin(i * 0.37 + 2) for i in range(NKEYS)]
    def f(p):
        l = max(0.08, min(0.95, L[p.i] + 0.25))
        if p.u < l: return ev([COL, COL, DEEP], p.u / 0.9) if int(p.u / 0.06) % 4 != 3 else INK
        return INK
    keys(j, f, cell=0.006, sep=0.0)
    return j.build()

@design
def wave():
    j = job()
    def f(p):
        c = 0.19 + 0.13 * math.sin(p.Y * math.tau * 2.5)
        return COL if abs(p.u - c) < 0.07 else None
    keys(j, f, cell=0.006)
    return j.build()

@design
def zigzag():
    j = job()
    def f(p):
        k = p.Y * NKEYS / 4; t = abs((k % 1) * 2 - 1); c = 0.06 + 0.26 * t
        if abs(p.u - c) < 0.05: return COL
        if abs(p.u - c - 0.12) < 0.025: return DARK
    keys(j, f, cell=0.006)
    return j.build()

@design
def checker():
    j = job()
    keys(j, lambda p: COL if (p.i + int(p.u / 0.135)) % 2 == 0 and p.u < 0.405 else None, cell=0.006)
    return j.build()

def vnoise(x, y, s):
    x /= s; y /= s; ix, iy = math.floor(x), math.floor(y); fx, fy = smooth(x - ix), smooth(y - iy)
    a, b, c, d = h01(ix, iy, 5), h01(ix + 1, iy, 5), h01(ix, iy + 1, 5), h01(ix + 1, iy + 1, 5)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

@design
def pearl():
    j = job()
    def f(c):
        u, v = (c.y, c.z) if abs(c.n[0]) > 0.5 else (c.x, c.z) if abs(c.n[1]) > 0.5 else (c.x, c.y)
        k = 0.6 * vnoise(u, v, 0.07) + 0.4 * vnoise(u + 3, v + 7, 0.03)
        return ev([DEEP, COL, COL, PALE, (255, 214, 246)], (k - 0.25) / 0.5)
    box(j, TREBLE + BASS, f, 0.014); bellows(j, DEEP, DARK)
    return j.build()

@design
def polka():
    j = job()
    def f(c):
        u, v = (c.y, c.z) if abs(c.n[0]) > 0.5 else (c.x, c.z) if abs(c.n[1]) > 0.5 else (c.x, c.y)
        g = 0.075; a = u / g; b = v / g; row = math.floor(b)
        a += 0.5 * (row % 2)
        return WHITE if math.hypot(a - math.floor(a) - 0.5, b - row - 0.5) < 0.30 else COL
    box(j, TREBLE + BASS, f, 0.008); bellows(j, DEEP, DARK)
    keys(j, lambda p: COL if math.hypot((p.fr - 0.55) * KW, (p.u - 0.12) * 0.5) < 0.017 else None, cell=0.005)
    return j.build()

@design
def diamonds():
    j = job()
    def f(k, near, c):
        d = abs(k - 13.5) / 14 + abs(c.y - 0.03) / 0.72
        return COL if d < 0.5 else WHITE if d < 0.62 else None
    fold_cells(j, f, 0.02)
    sharps(j, lambda k, Y: COL)
    return j.build()

@design
def striped_bellows():
    j = job(); folds(j, lambda k, near: (COL if (k // 2) % 2 == 0 else WHITE) if near else DARK); keys(j, lambda p: COL if p.i % 2 == 0 else None)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
