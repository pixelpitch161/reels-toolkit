"""Bassoon colour designs: red-brown maple and silver with the fighter's green; black, ivory, gold or silver as a third tone.
The tall joints run from the boot (bottom right) to the bell rim (top left); v_of() gives 0 at the foot and 1 at the rim."""
import sys
from bassoon import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def v(c): return v_of(c.c)
ALL_WOOD = WOOD
FOREST = (20.0, 60.0, 36.0)

def maple(c):
    """Today's maple drawn with a soft lengthwise grain."""
    g = 0.5 + 0.5 * math.sin(c.th * 7 + 3 * math.sin(v(c) * 40))
    return mix(MAPLE, MAPLE_L, 0.25 * g)

# ------------------------------------------------------------ plain and simple
@design
def today(): return job().build()

@design
def green_rings():
    j = job(); tubes(j, RINGS + BELL_RING, GREEN); return j.build()

@design
def green_bocal():
    j = job(); tubes(j, BOCAL, GREEN); tubes(j, THREAD, GREEN_D); return j.build()

@design
def green_boot():
    j = job(); tubes(j, BOOT, GREEN); tubes(j, BOOT_CAP + BOOT_RING, SILVER); return j.build()

@design
def green_bell():
    j = job(); tubes(j, LONG, lambda c: GREEN if v(c) > 0.74 else None); tubes(j, BELL_RING, GREEN_D); return j.build()

@design
def green_metal():
    """Every silver part turns green: rings, bocal, keys, rods."""
    j = job(); keys(j, GREEN); tubes(j, RODS, GREEN); tubes(j, RINGS + BOCAL, GREEN); tubes(j, BELL_RING, GREEN_D); return j.build()

@design
def green_stain():
    """Maple stained green, grain showing through."""
    j = job()
    def f(c):
        g = 0.5 + 0.5 * math.sin(c.th * 7 + 3 * math.sin(v(c) * 40))
        return mix(GREEN_D, GREEN, 0.3 + 0.5 * g)
    tubes(j, WOOD, f, ds=0.02, nk=3); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_green():
    j = job(); tubes(j, WOOD, BLACK); tubes(j, RINGS + BELL_RING, GREEN); tubes(j, BOCAL, GREEN); return j.build()

@design
def ivory_green():
    j = job(); tubes(j, WOOD, IVORY); tubes(j, RINGS, GREEN); tubes(j, BELL_RING, GREEN_D); tubes(j, BOCAL, GREEN); keys(j, GREEN)
    return j.build()

@design
def forest_gold():
    j = job(); tubes(j, WOOD, FOREST); tubes(j, RINGS + BELL_RING + BOCAL, GOLD); keys(j, GOLD); tubes(j, RODS, GOLD); return j.build()

@design
def two_woods():
    """Green long joint, maple boot and wing joint, black rings."""
    j = job(); tubes(j, LONG, GREEN); tubes(j, RINGS + BELL_RING, BLACK); return j.build()

@design
def silver_green():
    j = job(); tubes(j, WOOD, NICKEL); tubes(j, RINGS + BELL_RING, GREEN); keys(j, GREEN); tubes(j, REST, GREEN); return j.build()

@design
def ivory_bands():
    """Maple with wide green bands edged in ivory at every joint."""
    j = job()
    def f(c):
        d = min(abs(v(c) - k) for k in (0.30, 0.48, 0.74))
        return GREEN if d < 0.035 else IVORY if d < 0.05 else None
    tubes(j, WOOD, f, ds=0.012); tubes(j, RINGS, GREEN); tubes(j, BELL_RING, IVORY); return j.build()

# ------------------------------------------------------------ fades
@design
def maple_to_green():
    j = job(); tubes(j, WOOD, lambda c: ramp([(0.25, MAPLE), (0.45, (66.0, 30.0, 26.0)), (0.58, GREEN_D), (0.8, GREEN)], v(c)), ds=0.02); return j.build()

@design
def green_to_black():
    j = job(); tubes(j, WOOD, lambda c: mix(GREEN, BLACK, smooth(cl((v(c) - 0.1) / 0.8))), ds=0.02); tubes(j, RINGS + BELL_RING, SILVER)
    tubes(j, BELL_RING, GREEN); return j.build()

@design
def lime_jade():
    j = job(); tubes(j, WOOD, lambda c: ramp([(0.0, JADE), (0.5, GREEN), (1.0, LIME)], v(c)), ds=0.02); tubes(j, RINGS + BELL_RING, WHITE)
    return j.build()

@design
def glow_tip():
    j = job(); tubes(j, WOOD, BLACK)
    tubes(j, LONG, lambda c: glow(mix(GREEN, MINT, cl((v(c) - 0.8) / 0.2))) if v(c) > 0.66 else None, ds=0.015)
    tubes(j, BELL_RING, glow(MINT)); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def bamboo():
    j = job()
    def f(c):
        k = frac(v(c) / 0.13)
        if k < 0.06: return GREEN_D
        if k < 0.11: return GREEN_L
        return mix(GREEN, LIME, 0.35 * (0.5 + 0.5 * math.sin(c.th * 5)))
    tubes(j, WOOD, f, ds=0.01, nk=2); tubes(j, RINGS + BELL_RING, GREEN_D); return j.build()

@design
def barber_pole():
    j = job(); tubes(j, WOOD, lambda c: GREEN if frac(v(c) / 0.09 + c.th / (2 * math.pi)) < 0.5 else WHITE, ds=0.01, nk=4); return j.build()

@design
def vine():
    j = job()
    def f(c):
        u = v(c) / 0.16 + c.th / (2 * math.pi)
        d = abs(frac(u) - 0.5)
        if d < 0.07: return GREEN_D
        lk = frac(u * 2 + 0.25)
        if d < 0.2 and lk < 0.3 and frac(v(c) / 0.08) < 0.55: return GREEN
        return maple(c)
    tubes(j, WOOD, f, ds=0.01, nk=4); tubes(j, RINGS, GREEN_D); return j.build()

@design
def racing_stripe():
    j = job()
    def f(c):
        a = abs(c.out[0] * 0.6 + c.out[1] * 0.3)
        if c.out[2] > 0.3 and abs(c.out[0]) < 0.25: return WHITE if abs(c.out[0]) > 0.14 else GREEN
        return None
    tubes(j, WOOD, f, ds=0.02, nk=6); tubes(j, RINGS, GREEN); return j.build()

@design
def camo():
    j = job(); pal = [GREEN_D, GREEN, FOREST, (110.0, 120.0, 60.0)]
    def f(c):
        x = v(c) * 22 + math.sin(c.th * 2) * 1.2; y = c.th * 1.6
        n = math.sin(x) + math.sin(y * 1.3 + x * 0.4) + 0.6 * math.sin(x * 2.1 - y)
        return pal[min(3, int(cl((n + 2.6) / 5.2) * 4))]
    tubes(j, WOOD, f, ds=0.01, nk=4); tubes(j, RINGS + BELL_RING, BLACK); return j.build()

@design
def snake():
    j = job()
    def f(c):
        u, w = v(c) / 0.05, c.th / (math.pi / 4)
        row = math.floor(u); off = 0.5 * (row % 2)
        k = frac(w + off); d = math.hypot(frac(u) - 0.5, k - 0.5)
        return GREEN_L if d < 0.22 else GREEN if d < 0.42 else GREEN_D
    tubes(j, WOOD, f, ds=0.008, nk=6); tubes(j, RINGS + BELL_RING, GOLD); return j.build()

@design
def checker():
    j = job(); tubes(j, WOOD, lambda c: GREEN if (math.floor(v(c) / 0.04) + math.floor(c.th / (math.pi / 4))) % 2 else BLACK, ds=0.01, nk=4)
    tubes(j, RINGS + BELL_RING, WHITE); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bn_{names[0]}.png', cols=3)
