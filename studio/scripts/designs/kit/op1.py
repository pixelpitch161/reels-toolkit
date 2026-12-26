"""Ophicleide colour designs: tarnished brass brought up bright, with the fighter's dark olive gold; black, silver,
ivory, verdigris, navy or copper as a third tone. The bell rises to the rim at y 0.9; the keys' big octagonal plates
(PLATES) are the boldest small shapes."""
import sys
from ophicleide import *
import ophicleide as _O
_F = _O._F
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
KEYS = CUPS + RODS + HINGES


def oph(j, body, plates=None, keys=None, bell=None, bow=None, rim=None):
    tubes(j, BODY + CHIMNEYS, body); faces(j, BODY_LOOSE, body)
    if bell: tubes(j, BELL, bell)
    if bow: tubes(j, BOW + CROOK, bow)
    if keys: tubes(j, KEYS, keys); faces(j, METAL_LOOSE, keys)
    if plates: faces(j, PLATES, plates)
    faces(j, RIM, rim or keys or body)
    return j

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def olive_keys():
    j = oph(job(), BRASS, OLIVE, BRASS_L); return j.build()

@design
def olive_bell():
    j = oph(job(), BRASS, BRASS_L, BRASS_L, bell=OLIVE); return j.build()

@design
def olive_lacquer():
    j = oph(job(), OLIVE, BRASS_L, BRASS_L); return j.build()

@design
def olive_bow():
    j = oph(job(), BRASS, OLIVE, BRASS_L, bow=OLIVE); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_olive():
    j = oph(job(), BLACK, OLIVE, GOLD); tubes(j, CHIMNEYS, OLIVE); return j.build()

@design
def silver_olive():
    j = oph(job(), NICKEL, OLIVE, SILVER, rim=OLIVE); return j.build()

@design
def ivory_olive():
    j = oph(job(), IVORY, OLIVE, BRASS, bow=OLIVE); return j.build()

@design
def olive_gold():
    j = oph(job(), OLIVE_D, GOLD, GOLD); return j.build()

@design
def verdigris():
    """An old horn gone green, with olive-gold keys."""
    j = oph(job(), VERDIGRIS, OLIVE_L, OLIVE); return j.build()

@design
def navy_olive():
    j = oph(job(), NAVY, OLIVE_L, GOLD); return j.build()

@design
def copper_olive():
    j = oph(job(), COPPER, OLIVE, BRASS_L, bell=COPPER); return j.build()

# ------------------------------------------------------------ fades
@design
def tarnish():
    """Bright brass at the rim tarnishing to dark olive at the foot."""
    g = lambda yy: ramp([(-0.8, OLIVE_D), (0.0, OLIVE), (0.8, BRASS_L)], yy)
    j = oph(job(), BRASS, OLIVE, BRASS_L); tubes(j, BODY + CHIMNEYS, lambda c: g(y(c)), ds=0.02); faces(j, BODY_LOOSE, lambda p, i: g(p[1]))
    return j.build()

@design
def black_to_olive():
    g = lambda yy: mix(BLACK, OLIVE, smooth(cl((yy + 0.4) / 1.2)))
    j = oph(job(), BLACK, GOLD, GOLD); tubes(j, BELL, lambda c: g(y(c)), ds=0.02); return j.build()

@design
def glowing_bell():
    j = oph(job(), BLACK, OLIVE_D, (70, 74, 84))
    faces(j, THROAT, glow(OLIVE_L).rgb); faces(j, RIM, OLIVE_L)
    tubes(j, BELL, lambda c: glow(mix(OLIVE, OLIVE_L, cl((y(c) - 0.6) / 0.3))) if y(c) > 0.6 else None, ds=0.01, nk=2)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def serpent_scales():
    """It is the keyed serpent, so serpent scales on the bell."""
    j = oph(job(), BRASS, OLIVE_D, BRASS_L)
    def f(c):
        u, w = y(c) / 0.11, c.th / (math.pi / 4)
        row = math.floor(u); k = frac(w + 0.5 * (row % 2)); d = math.hypot((frac(u) - 0.5) * 1.2, k - 0.5)
        return OLIVE_L if d < 0.2 else OLIVE if d < 0.42 else OLIVE_D
    tubes(j, BELL + BRANCH, f, ds=0.018, nk=6); return j.build()

@design
def bell_bands():
    j = oph(job(), BRASS, OLIVE, BRASS_L)
    tubes(j, BELL, lambda c: OLIVE if frac(y(c) / 0.18) < 0.35 else None, ds=0.012, nk=2); return j.build()

@design
def checker_bell():
    j = oph(job(), BLACK, OLIVE, GOLD)
    tubes(j, BELL, lambda c: OLIVE if (math.floor(y(c) / 0.09) + math.floor(c.th / (math.pi / 5))) % 2 else BLACK, ds=0.015, nk=8)
    return j.build()

@design
def stripes():
    j = oph(job(), BRASS, BLACK, BRASS_L)
    tubes(j, BELL + BRANCH, lambda c: OLIVE if frac(c.th / (math.pi / 5)) < 0.5 else BRASS_L, ds=0.05, nk=10); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/op_{names[0]}.png', cols=3)
