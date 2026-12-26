"""Bari Sax colour designs: lacquered brass with the fighter's coral, and black, white, cream or nickel as a third
tone. The body tube with its row of big key cups faces the viewer; the bell turns up to the right."""
import sys
from barisax import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
ALL = [BODY, BOW, NECK]

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def coral_cups():
    j = job(); cups(j, CORAL); return j.build()

@design
def coral_bell():
    j = job(); flare(j, CORAL, CORAL); tubes(j, RINGS[:1], CORAL_D); return j.build()

@design
def coral_neck():
    j = job(); tubes(j, NECK, CORAL); return j.build()

@design
def coral_body():
    j = job(); tubes(j, ALL, CORAL); flare(j, CORAL, CORAL_D); faces(j, GUARD, CORAL_D); return j.build()

@design
def coral_rings():
    j = job(); tubes(j, RINGS, CORAL); faces(j, FOOT, CORAL_D); return j.build()

@design
def coral_bow():
    j = job(); tubes(j, [BODY, BOW], lambda c: CORAL if y(c) < -0.55 else None); tubes(j, RINGS[1:3], CORAL_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_coral():
    j = job(); tubes(j, ALL, BLACK); flare(j, BLACK, CORAL); cups(j, CORAL); faces(j, GUARD, BLACK); return j.build()

@design
def silver_coral():
    j = job(); tubes(j, ALL, NICKEL); flare(j, NICKEL, CORAL); cups(j, CORAL); tubes(j, RINGS, CORAL); faces(j, GUARD + RODS, NICKEL)
    return j.build()

@design
def white_coral():
    j = job(); tubes(j, ALL, WHITE); flare(j, WHITE, CORAL); tubes(j, NECK, CORAL); tubes(j, RINGS, CORAL); faces(j, GUARD, WHITE); return j.build()

@design
def two_tone():
    j = job(); tubes(j, BODY, CORAL); tubes(j, NECK, BLACK); tubes(j, RINGS, BLACK); return j.build()

@design
def black_keys():
    j = job(); cups(j, BLACK); faces(j, RODS + GUARD, BLACK); flare(j, None, CORAL); tubes(j, RINGS, CORAL); return j.build()

@design
def cream_coral():
    j = job(); tubes(j, ALL, CREAM); flare(j, CREAM, CORAL); cups(j, CORAL); tubes(j, RINGS, CORAL_D); faces(j, RODS + GUARD, CORAL_D)
    return j.build()

# ------------------------------------------------------------ fades
@design
def coral_dip():
    j = job(); g = lambda c: smooth(cl((y(c) + 0.75) / 0.6))
    tubes(j, [BODY, BOW], lambda c: mix(CORAL, BRASS, g(c)) if g(c) < 1 else None); return j.build()

@design
def sunset_rise():
    j = job()
    def col(yy): return ramp([(-0.9, (96.0, 26.0, 28.0)), (-0.35, CORAL_D), (0.2, CORAL), (0.75, (255.0, 222.0, 200.0))], yy)
    tubes(j, ALL, lambda c: col(y(c))); flare(j, lambda p, i: col(p[1]), lambda p, i: CORAL_L); faces(j, GUARD, lambda p, i: col(p[1])); return j.build()

@design
def bell_glow():
    j = job(); j.face(FLARE_IN, CORAL_L, emit=True)
    for i in FLARE_OUT:
        k = cl((CENTRE[i][1] - 0.23) / 0.3); j.face(i, mix(CORAL, BRASS, 1 - k), emit=bool(k > 0.5))
    tubes(j, BOW, lambda c: glow(mix(BRASS, CORAL, smooth(cl((y(c) - 0.0) / 0.25)))) if y(c) > 0.0 else None); return j.build()

@design
def black_to_coral():
    j = job(); g = lambda yy: smooth(cl((0.5 - yy) / 1.2))
    tubes(j, ALL, lambda c: mix(BLACK, CORAL, g(y(c)))); flare(j, lambda p, i: mix(BLACK, CORAL, g(p[1])), CORAL_D); faces(j, GUARD, BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def candy_rings():
    j = job(); tubes(j, [BODY, BOW], lambda c: CORAL if frac(c.s / 0.12) < 0.5 else WHITE); faces(j, GUARD, CORAL); return j.build()

@design
def barber_pole():
    j = job(); tubes(j, [BODY, BOW], lambda c: CORAL if frac(c.s / 0.20 + c.th / (2 * math.pi)) < 0.5 else None, nk=3); return j.build()

@design
def flames():
    j = job()
    def f(c):
        x = c.th * 0.1; base = -0.9; h = 0.75; t = (y(c) - base) / h
        if t > 1: return BLACK
        k = (0.35 + 0.65 * abs(math.sin(x * 22 + 1.1 + c.tube)) ** 0.6) * (1 - max(0.0, t)) ** 1.2 - 0.12 * math.sin(t * 9 + x * 15)
        if k > 0.45: return BRASS_L
        if k > 0.18: return CORAL
        if k > 0.08: return CORAL_D
        return BLACK
    tubes(j, ALL, f, nk=3); flare(j, BLACK, CORAL); faces(j, GUARD, BLACK); return j.build()

@design
def polka():
    j = job()
    def f(c):
        u = c.s / 0.07; v = c.th * c.r / 0.07
        if math.hypot(frac(u) - 0.5, frac(v + 0.5 * (math.floor(u) % 2)) - 0.5) < 0.28: return CORAL
        return BLACK
    tubes(j, [BODY, BOW], f, ds=0.016, nk=3); flare(j, BLACK, CORAL); faces(j, GUARD, BLACK); return j.build()

@design
def tiger():
    j = job()
    def f(c):
        w = math.sin(c.s * 26 + 2.2 * math.sin(c.th * 2 + c.s * 4)) + 0.5 * math.sin(c.th * 3)
        return BLACK if w > 0.55 else CORAL
    tubes(j, ALL, f, ds=0.014, nk=3); flare(j, CORAL, BLACK); faces(j, GUARD, CORAL); return j.build()

@design
def dipped():
    j = job()
    def f(c):
        e = -0.25 + 0.06 * math.sin(c.th * 2)
        if abs(y(c) - e) < 0.018: return WHITE
        return CORAL if y(c) < e else None
    tubes(j, [BODY, BOW], f, ds=0.012, nk=3); faces(j, FOOT, CORAL_D); return j.build()

@design
def engraved():
    j = job()
    def f(c):
        if y(c) < -0.25 or c.tube != BOW: return None
        v = math.sin(c.s * 40 + 3 * math.sin(c.th * 3)) * math.sin(c.th * 5 + c.s * 12)
        return CORAL_D if abs(v) < 0.22 else None
    tubes(j, BOW, f, ds=0.008, nk=4); flare(j, lambda p, i: None, CORAL); cups(j, CORAL); return j.build()

@design
def checker_foot():
    j = job()
    def f(c):
        if y(c) > -0.42: return None
        if y(c) > -0.47: return CORAL
        return CORAL if (math.floor(c.s / 0.055) + math.floor(c.th / (math.pi / 6))) % 2 else BLACK
    tubes(j, [BODY, BOW], f, ds=0.012, nk=2); tubes(j, RINGS, CORAL); faces(j, FOOT, BLACK); return j.build()

if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bs_{names[0]}.png', cols=3)
