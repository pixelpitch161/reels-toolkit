"""Oboe colour designs: black grenadilla and silver with the fighter's olive; gold, white, cream, rosewood or navy as a
third tone. v_of() runs 0 at the bell rim to 1 at the top of the body."""
import sys
from oboe import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def v(c): return v_of(c.c)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def olive_bell():
    j = job(); tubes(j, BELL, OLIVE); return j.build()

@design
def olive_top():
    j = job(); tubes(j, TOP, OLIVE); return j.build()

@design
def olive_body():
    j = job(); tubes(j, BODY, OLIVE); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def olive_gold():
    j = job(); tubes(j, BODY, OLIVE_D); tubes(j, RINGS + CUPS, GOLD); return j.build()

@design
def white_olive():
    j = job(); tubes(j, BODY, WHITE); tubes(j, BELL, OLIVE); tubes(j, RINGS + CUPS, OLIVE_D); return j.build()

@design
def black_gold_bell():
    j = job(); tubes(j, BELL, OLIVE); tubes(j, RINGS, GOLD); return j.build()

@design
def rosewood():
    j = job(); tubes(j, TOP + LOWER, ROSE); tubes(j, BELL, OLIVE); tubes(j, RINGS, OLIVE_L); return j.build()

@design
def cream_moss():
    j = job(); tubes(j, BODY, CREAM); tubes(j, RINGS, MOSS); tubes(j, BELL, lambda c: OLIVE if v(c) < 0.12 else None, ds=0.015); return j.build()

@design
def navy_olive():
    j = job(); tubes(j, BODY, NAVY); tubes(j, BELL + RINGS, OLIVE); return j.build()

# ------------------------------------------------------------ fades
@design
def black_to_olive():
    j = job(); tubes(j, BODY, lambda c: mix(OLIVE, GRENADILLA, smooth(cl((v(c) - 0.05) / 0.75))), ds=0.02); return j.build()

@design
def moss_to_cream():
    j = job(); tubes(j, BODY, lambda c: ramp([(0.0, MOSS), (0.45, OLIVE), (1.0, CREAM)], v(c)), ds=0.02); tubes(j, RINGS, GOLD); return j.build()

@design
def autumn():
    j = job(); tubes(j, BODY, lambda c: ramp([(0.0, AMBER), (0.35, OLIVE), (1.0, MOSS)], v(c)), ds=0.02); tubes(j, RINGS, GOLD); return j.build()

@design
def lime_glow():
    j = job(); tubes(j, BELL, lambda c: glow(mix(LIME, OLIVE, cl(v(c) / 0.2))), ds=0.015); tubes(j, RINGS[-1:], glow(LIME))
    tubes(j, LOWER, lambda c: glow(mix(OLIVE_D, GRENADILLA, cl((v(c) - 0.2) / 0.15))) if v(c) < 0.35 else None, ds=0.015)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def spiral():
    j = job(); tubes(j, BODY, lambda c: OLIVE if frac(v(c) / 0.09 + c.th / (2 * math.pi)) < 0.45 else None, ds=0.008, nk=4); return j.build()

@design
def bands():
    j = job()
    def f(c):
        k = frac(v(c) / 0.11)
        return OLIVE if k < 0.35 else GOLD if k < 0.42 else None
    tubes(j, BODY, f, ds=0.008); return j.build()

@design
def leaves():
    j = job()
    def f(c):
        u = v(c) / 0.06; w = c.th / (math.pi / 3) + 0.5 * (math.floor(u) % 2)
        x, y = frac(u) - 0.5, frac(w) - 0.5
        if abs(x) < 0.4 and abs(y) < 0.4 * (1 - (2 * x) ** 2) ** 0.5: return OLIVE if abs(y) > 0.05 else OLIVE_D
        return MOSS
    tubes(j, BODY, f, ds=0.006, nk=6); tubes(j, RINGS, GOLD); return j.build()

@design
def camo():
    j = job(); pal = [MOSS, OLIVE, OLIVE_D, (120.0, 100.0, 60.0)]
    def f(c):
        x = v(c) * 26 + math.sin(c.th * 2) * 1.2; y = c.th * 1.6
        n = math.sin(x) + math.sin(y * 1.3 + x * 0.4) + 0.6 * math.sin(x * 2.1 - y)
        return pal[min(3, int(cl((n + 2.6) / 5.2) * 4))]
    tubes(j, BODY, f, ds=0.008, nk=4); tubes(j, RINGS, BLACK); return j.build()

@design
def checker():
    j = job(); tubes(j, BODY, lambda c: OLIVE if (math.floor(v(c) / 0.035) + math.floor(c.th / (math.pi / 3))) % 2 else WHITE, ds=0.008, nk=4)
    tubes(j, RINGS, BLACK); return j.build()

@design
def polka():
    j = job()
    def f(c):
        u, w = v(c) / 0.045, c.th / (math.pi / 3) + 0.5 * (math.floor(v(c) / 0.045) % 2)
        return CREAM if math.hypot(frac(u) - 0.5, frac(w) - 0.5) < 0.3 else OLIVE
    tubes(j, BODY, f, ds=0.006, nk=6); return j.build()

@design
def herringbone():
    j = job()
    def f(c):
        z = abs(frac(c.th / (math.pi / 2)) - 0.5) * 0.05
        return OLIVE if frac((v(c) + z) / 0.06) < 0.5 else BLACK
    tubes(j, BODY, f, ds=0.006, nk=6); tubes(j, RINGS, GOLD); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ob_{names[0]}.png', cols=3)
