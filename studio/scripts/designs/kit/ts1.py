"""Tenor Sax colour designs: dark gold vintage lacquer with the fighter's orange, and black, white, cream, silver or
brown as a third tone. The body tube with its row of key cups faces the viewer; the bell turns up to the right."""
import sys
from tenorsax import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
ALL = [BODY, BOW, NECK]
TOBACCO = (60.0, 30.0, 16.0); YELLOW = (255.0, 200.0, 60.0)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def orange_cups():
    j = job(); cups(j, ORANGE); return j.build()

@design
def orange_bell():
    j = job(); flare(j, ORANGE, ORANGE); tubes(j, RINGS[:1], ORANGE_D); return j.build()

@design
def orange_neck():
    j = job(); tubes(j, NECK, ORANGE); tubes(j, RINGS[-1:], ORANGE_D); return j.build()

@design
def orange_keywork():
    j = job(); faces(j, RODS + GUARD, ORANGE); faces(j, PEARL_ALL, ORANGE_L); return j.build()

@design
def orange_boot():
    j = job(); tubes(j, [BODY, BOW], lambda c: ORANGE if y(c) < -0.62 else None); tubes(j, RINGS[1:3], BLACK); faces(j, FOOT, BLACK)
    return j.build()

@design
def orange_lacquer():
    j = job(); tubes(j, ALL, ORANGE); flare(j, ORANGE, ORANGE_D); faces(j, GUARD, ORANGE_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_orange():
    j = job(); tubes(j, ALL, BLACK); flare(j, BLACK, ORANGE); cups(j, ORANGE); faces(j, GUARD, BLACK); return j.build()

@design
def creamsicle():
    j = job(); tubes(j, ALL, CREAM); flare(j, ORANGE, ORANGE); cups(j, ORANGE); faces(j, GUARD, CREAM); tubes(j, RINGS, ORANGE); return j.build()

@design
def silver_orange():
    j = job(); tubes(j, ALL, NICKEL); flare(j, NICKEL, ORANGE); faces(j, GUARD + RODS, NICKEL); tubes(j, RINGS, ORANGE); faces(j, PEARL_ALL, ORANGE)
    return j.build()

@design
def tuxedo():
    j = job(); tubes(j, ALL, BLACK); flare(j, BLACK, ORANGE); faces(j, GUARD, BLACK); tubes(j, RINGS, WHITE); faces(j, PEARL_ALL, WHITE)
    cups(j, BLACK); return j.build()

@design
def tobacco():
    j = job(); tubes(j, ALL, TOBACCO); flare(j, TOBACCO, ORANGE); faces(j, GUARD, TOBACCO); tubes(j, RINGS, ORANGE); return j.build()

@design
def orange_teal():
    j = job(); tubes(j, ALL, ORANGE); flare(j, ORANGE, TEAL); cups(j, TEAL); faces(j, GUARD, TEAL); tubes(j, RINGS, WHITE); return j.build()

# ------------------------------------------------------------ fades
@design
def tobacco_burst():
    j = job(); col = lambda yy: ramp([(-0.95, TOBACCO), (-0.45, ORANGE_D), (0.1, ORANGE), (0.7, BRASS)], yy)
    tubes(j, ALL, lambda c: col(y(c))); flare(j, lambda p, i: col(p[1]), ORANGE); faces(j, GUARD, lambda p, i: col(p[1])); return j.build()

@design
def bell_fire():
    j = job(); j.face(FLARE_IN, EMBER, emit=True)
    for i in FLARE_OUT:
        k = cl((CENTRE[i][1] + 0.3) / 0.35); j.face(i, mix(ORANGE_D, YELLOW, k), emit=True)
    tubes(j, BOW, lambda c: glow(mix(BRASS, ORANGE, smooth(cl((y(c) + 0.55) / 0.3)))) if y(c) > -0.55 else None); return j.build()

@design
def lantern():
    j = job(); tubes(j, ALL, BROWN); flare(j, BROWN, EMBER); cups(j, YELLOW); faces(j, GUARD, BROWN); tubes(j, RINGS, ORANGE)
    faces(j, PEARL_ALL, EMBER); return j.build()

@design
def black_fade():
    j = job(); g = lambda yy: smooth(cl((yy + 0.6) / 1.3))
    tubes(j, ALL, lambda c: mix(ORANGE, BLACK, g(y(c)))); flare(j, lambda p, i: mix(ORANGE, BLACK, g(p[1])), ORANGE); faces(j, GUARD, lambda p, i: mix(ORANGE, BLACK, g(p[1])))
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def seventies():
    j = job(); bands = [YELLOW, ORANGE, ORANGE_D, TOBACCO]
    def f(c):
        k = frac(c.s / 0.24)
        return bands[min(3, int(k * 4))] if k < 0.75 else CREAM
    tubes(j, [BODY, BOW], f, ds=0.012); tubes(j, NECK, CREAM); faces(j, GUARD, TOBACCO); return j.build()

@design
def racing_stripes():
    j = job()
    def f(c):
        a = abs(c.out[0])
        if c.out[2] > 0 and 0.12 < a < 0.30: return BLACK
        if c.out[2] > 0 and a < 0.06: return WHITE
        return ORANGE
    tubes(j, ALL, f, ds=0.02, nk=6); flare(j, ORANGE, BLACK); faces(j, GUARD, ORANGE_D); return j.build()

@design
def checker():
    j = job()
    def f(c): return ORANGE if (math.floor(c.s / 0.06) + math.floor(c.th / (math.pi / 6))) % 2 else BLACK
    tubes(j, [BODY, BOW], f, ds=0.012, nk=2); flare(j, BLACK, ORANGE); faces(j, GUARD, BLACK); return j.build()

@design
def leopard():
    j = job()
    def f(c):
        u, v = c.s / 0.06, c.th * c.r / 0.06; i, k = math.floor(u), math.floor(v)
        cx = i + 0.3 + 0.4 * h01(i, k, 1); cy = k + 0.3 + 0.4 * h01(i, k, 2); d = math.hypot(u - cx, v - cy)
        if 0.18 < d < 0.32 and frac(math.atan2(v - cy, u - cx) / (2 * math.pi) * 3) < 0.75: return BLACK
        if d <= 0.18: return ORANGE_D
        return ORANGE_L
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); flare(j, ORANGE_L, BLACK); faces(j, GUARD, ORANGE_D); return j.build()

@design
def basketball():
    j = job()
    def f(c):
        if abs(math.sin(c.th * 2)) < 0.10 or abs(frac(c.s / 0.45) - 0.5) < 0.025: return BLACK
        return ORANGE_D if h01(math.floor(c.s / 0.012), math.floor(c.th * 20), 9) > 0.8 else ORANGE
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); tubes(j, NECK, BLACK); flare(j, ORANGE, BLACK); faces(j, GUARD, BLACK); return j.build()

@design
def honeycomb():
    j = job()
    def f(c):
        u = c.s / 0.06; v = c.th * c.r / 0.06 / 0.866
        r = round(v); q = round(u - (r % 2) * 0.5)
        best = 9
        for dr in (-1, 0, 1):
            for dq in (-1, 0, 1):
                rr, qq = r + dr, q + dq; cx = qq + (rr % 2) * 0.5; cy = rr
                best = min(best, math.hypot(u - cx, (v - cy) * 0.866))
        return BLACK if best > 0.46 else ORANGE
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); flare(j, BLACK, ORANGE); faces(j, GUARD, BLACK); return j.build()

@design
def halftone():
    j = job()
    def f(c):
        k = cl((0.6 - y(c)) / 1.2); u, v = frac(c.s / 0.045) - 0.5, frac(c.th * c.r / 0.045) - 0.5
        return ORANGE if math.hypot(u, v) < 0.10 + 0.50 * k else BLACK if k > 0.9 else None
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ts_{names[0]}.png', cols=3)
