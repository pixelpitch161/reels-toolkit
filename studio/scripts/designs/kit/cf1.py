"""Contrabassoon colour designs: dark maple and silver with the fighter's deep red; black, ivory, gold or gunmetal as
a third tone. Four tall tubes stand side by side (x -0.17 .. 0.18, y 0.88 at the top .. -0.78), the bell hangs down
from the right tube."""
import sys
from contrabassoon import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
def x(c): return c.c[0]
METAL_BENDS = LOW_BEND + TOP_BEND_R
SILVERWARE = RINGS + RODS + KEYS + BOCAL + PEG
EMBER = (255, 150, 90)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def red_bell():
    j = job(); tubes(j, BELL + FLARE, RED); return j.build()

@design
def red_bends():
    j = job(); tubes(j, METAL_BENDS + BELL + FLARE, RED); return j.build()

@design
def red_rings():
    j = job(); tubes(j, RINGS, RED); tubes(j, FLARE, RED); return j.build()

@design
def red_lacquer():
    j = job(); tubes(j, WOOD, RED_D); return j.build()

@design
def two_red_pipes():
    j = job(); tubes(j, [1, 3] + BELL + FLARE, RED); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_red():
    j = job(); tubes(j, WOOD, BLACK); tubes(j, METAL_BENDS + BELL + FLARE, RED); return j.build()

@design
def black_gold_red():
    j = job(); tubes(j, WOOD, BLACK); tubes(j, METAL_BENDS + SILVERWARE + BELL, GOLD); tubes(j, FLARE + RINGS, RED); return j.build()

@design
def ivory_red():
    j = job(); tubes(j, WOOD, IVORY); tubes(j, METAL_BENDS + BELL + FLARE + RINGS, RED); return j.build()

@design
def gold_and_maple():
    j = job(); tubes(j, METAL_BENDS + SILVERWARE + BELL + FLARE, GOLD); tubes(j, RINGS, RED); tubes(j, FLARE, RED); return j.build()

@design
def gunmetal_red():
    j = job(); tubes(j, WOOD, RED); tubes(j, METAL_BENDS + SILVERWARE + BELL + FLARE, GUNMETAL); return j.build()

@design
def red_and_navy():
    j = job(); tubes(j, [0, 2], RED); tubes(j, [1, 3] + TOP_BEND, NAVY); tubes(j, BELL + FLARE, RED); return j.build()

# ------------------------------------------------------------ fades
@design
def rising_red():
    j = job(); tubes(j, WOOD, lambda c: mix(MAPLE, RED, smooth(cl((0.45 - y(c)) / 1.0))), ds=0.02)
    tubes(j, BELL + FLARE, RED); return j.build()

@design
def red_to_black():
    j = job(); tubes(j, WOOD, lambda c: mix(RED, BLACK, smooth(cl((y(c) + 0.6) / 1.4))), ds=0.02)
    tubes(j, METAL_BENDS, BLACK); tubes(j, BELL + FLARE, RED); return j.build()

@design
def organ_pipes():
    """Four reds from dark to bright, left to right."""
    j = job(); shades = [DARK, RED_D, RED, SCARLET]
    for i, col in enumerate(shades): tubes(j, [i], col)
    tubes(j, TOP_BEND, DARK); tubes(j, BELL + FLARE, SCARLET); return j.build()

@design
def molten_bell():
    j = job(); tubes(j, WOOD, BLACK)
    tubes(j, BELL, lambda c: glow(ramp([(0.1, RED_D), (0.3, SCARLET), (0.46, EMBER)], -y(c))), ds=0.012)
    tubes(j, FLARE, glow(EMBER)); tubes(j, METAL_BENDS, RED_D); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def candy_stripes():
    j = job(); tubes(j, WOOD + BELL, lambda c: RED if frac((y(c) + x(c) * 0.9) / 0.14) < 0.5 else WHITE, ds=0.012, nk=4)
    tubes(j, FLARE, RED); tubes(j, METAL_BENDS, RED); return j.build()

@design
def flames():
    j = job(); tubes(j, WOOD, BLACK)
    def f(c):
        h = -0.05 + 0.28 * math.sin(x(c) * 47 + c.th * 1.5) + 0.12 * math.sin(x(c) * 113 + 1.3)
        d = h - y(c)
        if d > 0.55: return glow(EMBER)
        if d > 0.3: return glow(SCARLET)
        if d > 0.08: return RED
        if d > 0: return RED_D
        return None
    tubes(j, LEGS, f, ds=0.015, nk=4); tubes(j, BELL + FLARE, RED); return j.build()

@design
def bands():
    """Wide red bands between the silver rings, maple in between."""
    j = job()
    tubes(j, WOOD, lambda c: RED if (0.25 < y(c) < 0.71) or (-0.68 < y(c) < -0.32) else None, ds=0.015)
    tubes(j, BELL + FLARE, RED); return j.build()

@design
def checker_band():
    j = job(); tubes(j, WOOD, BLACK)
    tubes(j, LEGS, lambda c: (RED if (math.floor(y(c) / 0.06) + math.floor(c.th / (math.pi / 3))) % 2 else IVORY) if -0.32 < y(c) < 0.25 else None,
          ds=0.015, nk=4)
    tubes(j, BELL + FLARE, RED); return j.build()

@design
def barber_pole():
    j = job(); tubes(j, LEGS, lambda c: RED if frac(y(c) / 0.16 + c.th / (2 * math.pi)) < 0.5 else WHITE, ds=0.014, nk=6)
    tubes(j, TOP_BEND + METAL_BENDS + BELL + FLARE, RED); return j.build()

@design
def chevrons():
    j = job(); tubes(j, WOOD, BLACK)
    def f(c):
        u = frac((y(c) - abs(x(c) - 0.005) * 1.6) / 0.16)
        return RED if u < 0.4 else None
    tubes(j, LEGS, f, ds=0.01, nk=4); tubes(j, BELL + FLARE, RED); return j.build()

@design
def racing_stripe():
    j = job(); tubes(j, WOOD, BLACK)
    def f(c):
        k = c.out[2]
        return RED if k > 0.8 else WHITE if k > 0.62 else None
    tubes(j, LEGS, f, ds=0.05, nk=8); tubes(j, BELL + FLARE, RED); return j.build()

@design
def glowing_rings():
    j = job(); tubes(j, WOOD, BLACK); tubes(j, RINGS, glow(SCARLET)); tubes(j, FLARE, glow(SCARLET)); tubes(j, METAL_BENDS + BELL, GUNMETAL)
    return j.build()

@design
def scales():
    j = job()
    def f(c):
        u, w = y(c) / 0.085, c.th / (math.pi / 2)
        row = math.floor(u); k = frac(w + 0.5 * (row % 2)); d = math.hypot((frac(u) - 0.5) * 1.2, k - 0.5)
        return RED_L if d < 0.18 else RED if d < 0.42 else DARK
    tubes(j, LEGS, f, ds=0.017, nk=4); tubes(j, TOP_BEND, DARK); tubes(j, METAL_BENDS + BELL + FLARE, GOLD); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/cf_{names[0]}.png', cols=3)
