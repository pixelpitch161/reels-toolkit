"""Bass Clarinet colour designs: black body and silver keywork with the fighter's slate blue; navy, white, ice, gold or copper
as a third tone. v_of() runs 0 at the foot of the body (by the bell) to 1 at the top ring."""
import sys
from bassclarinet import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def v(c): return v_of(c.c)
METAL = NECK + BELL + RIM + RINGS + LIG

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def slate_bell():
    j = job(); tubes(j, BELL, SLATE); tubes(j, RIM, SLATE_D); return j.build()

@design
def slate_neck():
    j = job(); tubes(j, NECK, SLATE); tubes(j, TOP_RING, SLATE_D); return j.build()

@design
def slate_lower():
    j = job(); tubes(j, LOWER, SLATE); tubes(j, MID_RING, BLACK); return j.build()

@design
def slate_body():
    j = job(); tubes(j, BODY, SLATE); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def blue_metal():
    """Every silver part in slate blue on the black body."""
    j = job(); tubes(j, METAL + CUPS + PEG, SLATE); return j.build()

@design
def white_slate():
    j = job(); tubes(j, BODY, WHITE); tubes(j, BELL + NECK, SLATE); tubes(j, CUPS, SLATE); tubes(j, RINGS + RIM, SLATE_D); return j.build()

@design
def gold_slate():
    j = job(); tubes(j, BODY, SLATE); tubes(j, METAL + CUPS, GOLD); return j.build()

@design
def navy_silver():
    j = job(); tubes(j, BODY, NAVY); tubes(j, BELL, SLATE); tubes(j, RINGS, WHITE); return j.build()

@design
def copper_slate():
    j = job(); tubes(j, BODY, SLATE_D); tubes(j, METAL, COPPER); tubes(j, CUPS, COPPER); return j.build()

@design
def ice_navy():
    j = job(); tubes(j, BODY, ICE); tubes(j, METAL + CUPS, NAVY); return j.build()

# ------------------------------------------------------------ fades
@design
def black_to_slate():
    j = job(); tubes(j, BODY, lambda c: mix(SLATE, EBONY, smooth(cl((v(c) - 0.1) / 0.8))), ds=0.02); tubes(j, BELL, SLATE); return j.build()

@design
def navy_to_ice():
    j = job(); tubes(j, BODY, lambda c: ramp([(0.0, NAVY), (0.5, SLATE), (1.0, ICE)], v(c)), ds=0.02); tubes(j, BELL + RIM, NAVY)
    tubes(j, NECK, ICE); return j.build()

@design
def bell_glow():
    j = job()
    tubes(j, BELL, lambda c: glow(mix(COBALT, ICE, cl(c.s / 0.5))), ds=0.02); tubes(j, RIM, glow(ICE))
    tubes(j, BODY, lambda c: glow(mix(COBALT, EBONY, cl(v(c) / 0.25))) if v(c) < 0.25 else None, ds=0.015)
    return j.build()

@design
def frost():
    j = job()
    def f(c):
        edge = 0.35 + 0.08 * math.sin(c.th * 3) + 0.05 * math.sin(c.th * 7 + 1)
        return WHITE if v(c) < edge - 0.06 else ICE if v(c) < edge else SLATE
    tubes(j, BODY, f, ds=0.01, nk=3); tubes(j, BELL, WHITE); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def spiral():
    j = job(); tubes(j, BODY, lambda c: SLATE if frac(v(c) / 0.1 + c.th / (2 * math.pi)) < 0.4 else None, ds=0.01, nk=4)
    tubes(j, BELL, SLATE); return j.build()

@design
def ring_bands():
    j = job()
    def f(c):
        k = frac(v(c) / 0.125)
        return SLATE if k < 0.4 else WHITE if k < 0.5 else None
    tubes(j, BODY, f, ds=0.01); return j.build()

@design
def night_sky():
    j = job()
    def f(c):
        u, w = v(c) / 0.035, c.th / (math.pi / 4)
        i, k = math.floor(u), math.floor(w)
        if h01(i, k, 3) > 0.72 and math.hypot(frac(u) - 0.5, frac(w) - 0.5) < 0.42: return glow(WHITE)
        return mix(NAVY, SLATE_D, 0.5 + 0.5 * math.sin(v(c) * 9 + c.th))
    tubes(j, BODY, f, ds=0.008, nk=6); tubes(j, BELL, NAVY); tubes(j, RIM, SLATE_L); return j.build()

@design
def marble():
    j = job()
    def f(c):
        n = math.sin(v(c) * 30 + 3 * math.sin(c.th * 2 + v(c) * 11) + 1.5 * math.sin(c.th * 5))
        return SLATE_D if n > 0.85 else SLATE if n > 0.4 else WHITE
    tubes(j, BODY, f, ds=0.008, nk=4); tubes(j, BELL, WHITE); return j.build()

@design
def zigzag():
    j = job()
    def f(c):
        z = abs(frac(c.th / (math.pi / 3)) - 0.5) * 0.06
        k = frac((v(c) + z) / 0.09)
        return SLATE if k < 0.45 else None
    tubes(j, BODY, f, ds=0.008, nk=6); tubes(j, BELL, SLATE); return j.build()

@design
def checker():
    j = job(); tubes(j, BODY, lambda c: SLATE if (math.floor(v(c) / 0.04) + math.floor(c.th / (math.pi / 3))) % 2 else WHITE, ds=0.01, nk=4)
    tubes(j, BELL + NECK, SLATE_D); return j.build()

@design
def denim():
    j = job()
    def f(c):
        w = frac(v(c) * 140 + c.th * 3)
        base = mix(STEEL, SLATE_L, 0.3 * (w < 0.5))
        if abs(frac(v(c) / 0.25) - 0.5) < 0.02: return GOLD
        return base
    tubes(j, BODY, f, ds=0.006, nk=4); tubes(j, BELL + RIM + RINGS, COPPER); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bc_{names[0]}.png', cols=3)
