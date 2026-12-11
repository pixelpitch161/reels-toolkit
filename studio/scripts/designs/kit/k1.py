"""Drums designs, first batch."""
from drums import *
D = {}
def design(f): D[f.__name__] = f; return f

TAU = 2 * math.pi
def ev(cols, k):
    """A ramp through evenly spaced colours."""
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))
EDGE = 0.88                                   # outside this radius the bass head is its collar under the hoop
DEEP = (226.0, 104.0, 20.0); PALE = (255.0, 184.0, 96.0); AMBER = (255.0, 170.0, 44.0)
INK = (34.0, 32.0, 40.0); TOPBLACK = (58.0, 56.0, 66.0)


def plain_head(j, col, collar=H_CREAM):
    dot(j); bass_head(j, lambda c: collar if cr(c) > EDGE else col)


# ---------------------------------------------------------------- plain and simple
@design
def wrap_():
    j = job(); wrap(j, lambda c, h: COL); dot(j, COL)
    return j.build()

@design
def hoops_():
    j = job(); hoops(j, COL); dot(j, COL)
    return j.build()

@design
def snare():
    j = job(); wrap(j, lambda c, h: COL, ['snare']); dot(j, COL)
    return j.build()

@design
def front_head():
    j = job(); plain_head(j, COL)
    return j.build()

@design
def heads():
    j = job(); dot(j); top_heads(j, (255, 160, 60)); bass_head(j, lambda c: COL)
    return j.build()

@design
def cymbals_():
    j = job(); dot(j, COL)
    for rng in (HAT, CRASH, RIDE):
        cymbal(j, rng, lambda rho, w, nat: mix(COL, nat, 0.12) if w % 2 else mix(DEEP, nat, 0.12))
    return j.build()

@design
def lacq():
    j = job(); wrap(j, lambda c, h: COL, ALL); hoops(j, DEEP); plain_head(j, H_CREAM); dot(j, COL)
    return j.build()


# ---------------------------------------------------------------- with a third tone
@design
def black():
    j = job(); wrap(j, lambda c, h: INK); hoops(j, COL); dot(j)
    bass_head(j, lambda c: COL if 0.70 <= cr(c) < 0.80 or cr(c) < 0.26 else INK)
    return j.build()

@design
def white():
    j = job(); wrap(j, lambda c, h: WHITE); hoops(j, COL); plain_head(j, COL, WHITE)
    return j.build()

@design
def blackhead():
    j = job(); dot(j)
    bass_head(j, lambda c: H_CREAM if cr(c) > EDGE else COL if 0.56 <= cr(c) < 0.74 or cr(c) < 0.2 else INK)
    return j.build()

@design
def steel():
    j = job(); wrap(j, lambda c, h: (206, 206, 218)); hoops(j, COL); plain_head(j, COL)
    return j.build()

@design
def neon():
    j = job(); wrap(j, lambda c, h: Flat(INK if c.lit > -0.15 else shade(INK, 0.7), emit=True), ALL); dot(j)
    j.paint(['hoops'], lambda c: Flat(COL if c.lit > -0.2 else DEEP, emit=True))
    top_heads(j, TOPBLACK)
    def f(c):
        r = cr(c)
        if 0.74 <= r < 0.84 or 0.40 <= r < 0.46 or r < 0.12: return COL
        return INK
    bass_head(j, f)
    for rng in (HAT, CRASH, RIDE):
        cymbal(j, rng, lambda rho, w, nat: Flat(COL, emit=True) if rho > 0.84 else (46, 44, 54) if w % 2 else (38, 36, 46), cell=0.012)
    return j.build()


# ---------------------------------------------------------------- fades
@design
def fade():
    j = job(); wrap(j, lambda c, h: ev([WOOD, WOOD, COL, PALE], smooth(h))); dot(j)
    bass_head(j, lambda c: H_CREAM if cr(c) > EDGE else ev([WOOD, COL, PALE], smooth((c.py + 0.9) / 1.8)))
    return j.build()

@design
def fade_black():
    j = job(); wrap(j, lambda c, h: ev([INK, BURNT, COL, COL], smooth(h))); dot(j)
    bass_head(j, lambda c: ev([INK, BURNT, COL, COL], smooth((c.py + 0.95) / 1.9)))
    return j.build()

@design
def burst():
    j = job(); wrap(j, lambda c, h: ev([INK, BURNT, COL, PALE], smooth(1 - abs(2 * h - 1)))); dot(j)
    bass_head(j, lambda c: ev([PALE, COL, COL, BURNT, INK], min(1, cr(c) / 0.97) ** 1.3))
    return j.build()

@design
def head_burst():
    j = job(); dot(j)
    bass_head(j, lambda c: ev([YELLOW, COL, DEEP, BURNT, (70, 26, 8)], min(1, cr(c) / 0.97) ** 1.2))
    return j.build()

@design
def steps():
    j = job(); dot(j)
    S5 = [H_CREAM, YELLOW, PALE, COL, DEEP, BURNT]
    bass_head(j, lambda c: S5[min(5, int(cr(c) / 0.97 * 6))])
    wrap(j, lambda c, h: [BURNT, DEEP, COL, PALE][min(3, int(h * 4))])
    return j.build()

@design
def size_fade():
    j = job(); dot(j)
    tone = dict(tom1=YELLOW, tom2=mix(YELLOW, COL, 0.55), floor=DEEP, bass=BURNT)
    for n in SHELLS: wrap(j, lambda c, h, n=n: tone[n], [n])
    wrap(j, lambda c, h: COL, ['snare'])
    plain_head(j, mix(DEEP, BURNT, 0.5))
    return j.build()

@design
def across():
    j = job(); dot(j)
    def col(x): return ev([YELLOW, COL, DEEP, BURNT], min(1, max(0, (x + 0.62) / 1.36)))
    wrap(j, lambda c, h: col(c.c[0]), ALL)
    bass_head(j, lambda c: H_CREAM if cr(c) > EDGE else col(c.x))
    return j.build()

@design
def heat():
    j = job(); hoops(j, COL); dot(j, COL)
    for rng in (HAT, CRASH, RIDE):
        cymbal(j, rng, lambda rho, w, nat: mix(nat, shade(COL, 0.94 if w % 2 else 1.0), smooth(min(1, max(0, (rho - 0.3) / 0.6)))), cell=0.012)
    return j.build()


# ---------------------------------------------------------------- patterns and decals
@design
def target():
    j = job(); dot(j)
    bass_head(j, lambda c: COL if int(cr(c) / 0.97 * 7) % 2 == 0 else H_CREAM)
    wrap(j, lambda c, h: COL if 0.3 <= h < 0.7 else H_CREAM)
    return j.build()

@design
def band():
    j = job(); dot(j)
    def f(c, h):
        if 0.36 <= h < 0.64: return COL
        if 0.26 <= h < 0.31 or 0.69 <= h < 0.74: return H_CREAM
    wrap(j, f)
    def g(c):
        r = cr(c)
        if 0.50 <= r < 0.70: return COL
        if 0.42 <= r < 0.46 or 0.74 <= r < 0.78: return WOOD
        return H_CREAM
    bass_head(j, g)
    return j.build()

@design
def triband():
    j = job(); dot(j)
    T3 = [BURNT, COL, YELLOW]
    wrap(j, lambda c, h: T3[min(2, int(h * 3))])
    bass_head(j, lambda c: H_CREAM if cr(c) > EDGE else T3[2 - min(2, int(cr(c) / EDGE * 3))])
    return j.build()

@design
def spiral():
    j = job(); dot(j)
    def f(c, h):
        k = (c.th / TAU * 3 + c.s / (c.r * TAU) * 3) % 1
        return COL if k < 0.5 else H_CREAM
    wrap(j, f, nk=8, ds=0.012)
    def g(c):
        r = cr(c)
        if r > EDGE: return COL
        return COL if (c.ang / TAU * 2 + r * 2.6) % 1 < 0.5 else H_CREAM
    bass_head(j, g, nr=30, na=9)
    return j.build()

@design
def rays():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if r < 0.24: return YELLOW
        if r < 0.29: return DEEP
        return COL if int((c.ang / TAU + 1) * 24) % 2 else YELLOW
    bass_head(j, g, nr=24, na=8)
    wrap(j, lambda c, h: COL)
    return j.build()

def in_star(c, Ro, Ri=None, rot=math.pi / 2):
    Ri = Ri or Ro * 0.4
    a = (c.ang - rot) % (TAU / 5); a = min(a, TAU / 5 - a); s = math.sin(math.pi / 5)
    return cr(c) < Ro * Ri * s / (Ro * math.sin(a) + Ri * math.sin(math.pi / 5 - a))

@design
def star():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if in_star(c, 0.72): return H_CREAM
        if 0.80 <= r < 0.86: return H_CREAM
        return COL
    bass_head(j, g, nr=30, na=9)
    wrap(j, lambda c, h: COL); hoops(j, WHITE)
    return j.build()

@design
def sparkle():
    j = job(); dot(j)
    def f(c, h):
        k = h01(c.tube, int(c.s / 0.016), int((c.th + 4) * c.r / 0.016))
        col = WHITE if k > 0.93 else YELLOW if k > 0.80 else DEEP if k < 0.2 else COL
        return lac(col, c) if k <= 0.93 else Flat(WHITE, emit=True)
    wrap(j, f, nk=8, ds=0.016)
    def g(c):
        r = cr(c)
        if 0.60 <= r < 0.82:
            k = h01(7, int(r * 40), int((c.ang + 4) * 14))
            return WHITE if k > 0.92 else YELLOW if k > 0.78 else DEEP if k < 0.2 else COL
        return H_CREAM
    bass_head(j, g, nr=30, na=9)
    return j.build()

@design
def checker():
    j = job(); dot(j)
    def f(c, h):
        n = max(8, int(round(TAU * c.r / 0.055) / 2) * 2); a = int((c.th / TAU + 1) * n)
        if 0.22 <= h < 0.78:
            row = int((h - 0.22) / 0.28)
            return INK if (a + row) % 2 else WHITE
        return COL
    wrap(j, f, nk=8, ds=0.012)
    def g(c):
        r = cr(c)
        if 0.56 <= r < 0.86:
            return INK if (int((c.ang / TAU + 1) * 24) + int((r - 0.56) / 0.15)) % 2 else WHITE
        return COL
    bass_head(j, g, nr=30, na=8)
    return j.build()

@design
def amber():
    j = job(); dot(j)
    def f(c, h):
        e = abs(c.lit)                           # see-through plastic: bright where you look through the middle, deep at the edges
        col = ev([DEEP, AMBER, YELLOW], smooth(min(1, max(0, (c.lit + 0.5) / 1.3))))
        if h < 0.10 or h > 0.90: col = mix(col, BURNT, 0.35)
        return Flat(col, emit=True)
    wrap(j, f, ALL)
    T = (255, 208, 130)
    top_heads(j, T)
    def g(c):
        r = cr(c)
        if r > EDGE: return (255, 222, 160)
        if 0.66 <= r < 0.72: return DEEP           # the far hoop, seen through the head
        return ev([(255, 214, 140), AMBER], smooth(r / EDGE))
    bass_head(j, g)
    return j.build()

@design
def vinyl():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if r < 0.05: return INK
        if r < 0.34: return COL if not 0.26 <= r < 0.29 else DEEP
        sheen = abs(math.cos(c.ang - 0.9)) ** 10
        base = mix(INK, (120, 118, 130), 0.75 * sheen)
        if int(r * 46) % 3 == 0: base = mix(base, (86, 84, 96), 0.55)
        return base
    bass_head(j, g, nr=46, na=9)
    wrap(j, lambda c, h: INK); hoops(j, COL)
    return j.build()

def slice_(c, segs=10, rind=0.86, pith=0.76):
    r = cr(c)
    if r > rind: return COL
    if r > pith: return (255, 236, 200)
    if r < 0.07: return (255, 236, 200)
    k = (c.ang / TAU * segs) % 1
    if min(k, 1 - k) < 0.07 + 0.012 / max(r, 0.08): return (255, 236, 200)
    streak = h01(3, int(c.ang * 26), int(r * 9))
    return mix(AMBER, YELLOW, 0.55) if streak > 0.72 else mix(COL, YELLOW, 0.18)

@design
def slice():
    j = job(); dot(j)
    bass_head(j, slice_, nr=34, na=10)
    tops(j, lambda c: slice_(c, segs=8, rind=0.84, pith=0.70), nr=14, na=6)
    wrap(j, lambda c, h: COL, ALL)
    return j.build()

@design
def sun():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if r > 0.78: return INK
        y = c.py / 0.78
        col = ev([(214, 50, 30), DEEP, COL, YELLOW, (255, 236, 150)], (y + 1) / 2)
        if y < 0.15:
            k = (0.15 - y) / 1.15; band = (k * 6.5) % 1
            if band > 1 - (0.22 + 0.5 * k): return INK
        return col
    bass_head(j, g, nr=40, na=10)
    wrap(j, lambda c, h: INK); hoops(j, COL); top_heads(j, TOPBLACK)
    return j.build()

def flame_h(a, seed=0.0):
    return 0.42 + 0.22 * math.sin(a * 5 + seed) + 0.13 * math.sin(a * 11 + 1.7 + seed * 2) + 0.07 * math.sin(a * 23 + 0.4)

@design
def flames():
    j = job(); dot(j)
    def f(c, h):
        H = flame_h(c.th, c.tube)
        if h < H: return ev([YELLOW, COL, DEEP], min(1, h / max(H, 0.05)) ** 1.5)
        return INK
    wrap(j, f, nk=8, ds=0.01)
    def g(c):
        y = (c.py + 1) / 2; H = flame_h(c.px * 2.2, 3.0) * 1.25 * (1 - 0.35 * abs(c.px))
        if y < H: return ev([YELLOW, COL, DEEP], min(1, y / max(H, 0.05)) ** 1.5)
        return INK
    bass_head(j, g, nr=34, na=10)
    hoops(j, (60, 58, 68))
    return j.build()

@design
def ripple():
    j = job(); dot(j)
    def g(c):
        r = cr(c)
        if r < 0.16: return COL
        k = (r - 0.16) / 0.81; i = int(k * 6); fr = k * 6 - i
        return COL if fr > 0.25 + 0.11 * i else INK
    bass_head(j, g, nr=44, na=8)
    wrap(j, lambda c, h: INK); hoops(j, COL)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=4))
