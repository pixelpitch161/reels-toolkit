"""Bass Trumpet colour designs: lacquered brass and silver with the fighter's blazing orange red; black, white,
silver, gunmetal or crimson as a third tone. The horn lies on its side with the bell to the right (x 0.93 at the rim)."""
import sys
from basstrumpet import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def x(c): return c.c[0]
BODY = WRAP + SLIDES + MOUTHPIPE + [12, 13, 7] + CASINGS + VSLIDES

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def fire_bell():
    j = job(); tubes(j, BELL + FLARE, FIRE); return j.build()

@design
def fire_flare():
    j = job(); tubes(j, BELL, lambda c: FIRE if x(c) > 0.62 else None, ds=0.02); tubes(j, FLARE, FIRE); faces(j, RIM_FACES, BRASS_L); return j.build()

@design
def fire_wraps():
    j = job(); tubes(j, WRAP + SLIDES, FIRE); return j.build()

@design
def fire_lacquer():
    j = job(); tubes(j, TUBING, FIRE); faces(j, RIM_FACES, FIRE_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_fire():
    j = job(); tubes(j, BODY, BLACK); tubes(j, BELL + FLARE, FIRE); faces(j, RIM_FACES, BLACK); return j.build()

@design
def silver_fire():
    j = job(); tubes(j, BODY + BELL, SILVER); tubes(j, FLARE, FIRE); tubes(j, BELL, lambda c: FIRE if x(c) > 0.7 else None, ds=0.02)
    tubes(j, CAPS + BUTTONS, FIRE); return j.build()

@design
def gunmetal_fire():
    j = job(); tubes(j, TUBING, GUNMETAL); tubes(j, BELL, lambda c: FIRE if x(c) > 0.62 else None, ds=0.02); tubes(j, FLARE, FIRE)
    tubes(j, CAPS + BUTTONS, FIRE); tubes(j, MOUTHPIECE, FIRE); return j.build()

@design
def white_fire():
    j = job(); tubes(j, BODY, WHITE); tubes(j, BELL + FLARE, FIRE); tubes(j, CAPS + BUTTONS, FIRE); return j.build()

@design
def crimson_gold():
    j = job(); tubes(j, BELL + FLARE + WRAP + SLIDES + MOUTHPIPE, CRIMSON); tubes(j, CASINGS + VSLIDES + [12, 13, 7], BRASS_L); tubes(j, RIM, FIRE)
    return j.build()

@design
def two_tone():
    """Brass body, fire bell and slides, black valve caps."""
    j = job(); tubes(j, BELL + FLARE + SLIDES, FIRE); tubes(j, CAPS + BUTTONS, BLACK); return j.build()

# ------------------------------------------------------------ fades
@design
def heat():
    j = job(); tubes(j, BELL, lambda c: mix(BRASS, FIRE, smooth(cl((x(c) - 0.2) / 0.6))), ds=0.015); tubes(j, FLARE, FIRE); return j.build()

@design
def molten_bell():
    j = job(); tubes(j, BELL, lambda c: glow(ramp([(0.3, FIRE_D), (0.7, FIRE), (0.93, EMBER)], x(c))), ds=0.012); tubes(j, FLARE, glow(EMBER))
    tubes(j, BODY, BLACK); return j.build()

@design
def fire_to_crimson():
    j = job(); tubes(j, TUBING, lambda c: mix(CRIMSON, FIRE, smooth(cl((x(c) + 0.6) / 1.4))), ds=0.02); return j.build()

@design
def steel_fire():
    j = job(); tubes(j, TUBING, lambda c: mix(STEEL, FIRE, smooth(cl((x(c) + 0.2) / 1.0))), ds=0.02); tubes(j, CAPS + BUTTONS, SILVER); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def hot_rod():
    j = job(); tubes(j, BODY, BLACK)
    def f(c):
        reach = 0.93 - x(c); t = (0.5 + 0.5 * math.cos(c.th * 5)) ** 2
        L = 0.12 + 0.42 * t
        if reach < L * 0.45: return glow(EMBER)
        if reach < L * 0.75: return FIRE
        if reach < L: return FIRE_D
        return BLACK
    tubes(j, BELL, f, ds=0.008, nk=6); tubes(j, FLARE, glow(EMBER)); return j.build()

@design
def wings():
    j = job()
    def f(c):
        if c.out[2] < 0.1: return None
        dx, dy = x(c) - 0.36, c.c[1] - 0.02
        r = math.hypot(dx, dy); a = math.degrees(math.atan2(dy, dx))
        if not (0 < a < 80) or r > 0.6: return None
        rmax = 0.2 + 0.4 * (1 - a / 80) ** 0.6 - 0.06 * frac(a / 16)
        if r < rmax - 0.03: return WHITE if frac(a / 16) > 0.12 else FIRE_D
        if r < rmax: return FIRE_D
        return None
    tubes(j, BELL + FLARE, FIRE); tubes(j, BELL, f, ds=0.008, nk=8); return j.build()

@design
def tiger():
    j = job()
    def f(c):
        u = x(c) * 14 + 1.5 * math.sin(c.th * 2) + 0.6 * math.sin(c.th * 5 + x(c) * 9)
        return BLACK if frac(u) < 0.25 else FIRE
    tubes(j, BODY, BLACK); tubes(j, BELL, f, ds=0.008, nk=6); tubes(j, FLARE, BLACK); return j.build()

@design
def chain_links():
    j = job()
    def f(c):
        k = frac(c.s / 0.06)
        side = math.cos(c.th - (math.pi / 2 if math.floor(c.s / 0.06) % 2 else 0))
        return SILVER if abs(k - 0.5) > 0.32 or abs(side) > 0.85 else FIRE
    tubes(j, WRAP + SLIDES + MOUTHPIPE, f, ds=0.015, nk=4); tubes(j, BELL + FLARE, FIRE); return j.build()

@design
def checker():
    j = job(); tubes(j, BELL, lambda c: FIRE if (math.floor(x(c) / 0.05) + math.floor(c.th / (math.pi / 4))) % 2 else BLACK, ds=0.01, nk=6)
    tubes(j, FLARE, WHITE); tubes(j, WRAP + SLIDES, BLACK); return j.build()

@design
def scales():
    j = job()
    def f(c):
        u, w = x(c) / 0.045, c.th / (math.pi / 6)
        row = math.floor(u); off = 0.5 * (row % 2)
        k = frac(w + off); d = math.hypot((frac(u) - 0.5) * 1.2, k - 0.5)
        return FIRE_L if d < 0.2 else FIRE if d < 0.42 else FIRE_D
    tubes(j, BELL, f, ds=0.008, nk=8); tubes(j, FLARE, BRASS_L); return j.build()

@design
def pinstripe():
    j = job(); tubes(j, BELL + FLARE + BODY, BLACK)
    tubes(j, BELL, lambda c: FIRE if abs(frac(c.th / (math.pi / 4)) - 0.5) < 0.12 else None, ds=0.015, nk=8)
    tubes(j, FLARE, FIRE); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bq_{names[0]}.png', cols=2)
