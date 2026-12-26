"""Baritone Horn colour designs. The model is painted all wine (its fighter colour), so these bring back the real horn's
brass or silver and put the wine where it counts; black, white, gold, rose gold or gunmetal as a third tone.
The bell rises on the right (rim at y 0.83), its inside faces up towards the viewer."""
import sys
from baritonehorn import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
BODY = BOW + SLIDES + CASINGS + BOTTOMS
SEAM = [i for i in MID if CENTRE[i][1] > 0.2 and CENTRE[i][0] > 0.1]; JOINTS = [i for i in MID if i not in SEAM]
METAL = CAPS + STEMS + FERRULES + MOUTHPIECE + ROD


def horn(j, body, bell=None, inside=None, metal=None, braces=None):
    tubes(j, BODY, body)
    tubes(j, BELL, bell or body)
    tubes(j, FLARE, inside or bell or body)
    faces(j, INSIDE, inside or bell or body); faces(j, SEAM, bell or body); faces(j, JOINTS, body)
    if metal: tubes(j, METAL, metal)
    faces(j, BRACES, braces or metal or SILVER)
    return j

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def wine_bell():
    j = horn(job(), BRASS, WINE, metal=SILVER); return j.build()

@design
def wine_inside():
    j = horn(job(), BRASS, BRASS, WINE, metal=SILVER); return j.build()

@design
def brass_trim():
    j = horn(job(), WINE, WINE, BRASS_L, metal=BRASS); tubes(j, BOTTOMS + RIM, BRASS); return j.build()

@design
def silver_wine():
    j = horn(job(), SILVER, WINE, metal=NICKEL); return j.build()

@design
def wine_tubing():
    j = horn(job(), BRASS, BRASS, metal=SILVER); tubes(j, BOW + SLIDES, WINE); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_wine_gold():
    j = horn(job(), BLACK, BLACK, WINE, metal=GOLD); tubes(j, RIM + BOTTOMS, GOLD); return j.build()

@design
def white_wine():
    j = horn(job(), WHITE, WHITE, WINE, metal=BRASS); tubes(j, BOTTOMS, WINE); return j.build()

@design
def rose_gold_wine():
    j = horn(job(), ROSE, WINE, metal=ROSE); return j.build()

@design
def gunmetal_wine():
    j = horn(job(), GUNMETAL, GUNMETAL, BERRY, metal=SILVER); tubes(j, CASINGS, WINE); return j.build()

@design
def wine_valves():
    j = horn(job(), BRASS, BRASS, WINE, metal=SILVER); tubes(j, CASINGS + BOTTOMS, WINE); tubes(j, SLIDES, SILVER); return j.build()

# ------------------------------------------------------------ fades
@design
def blush_bell():
    j = horn(job(), BRASS, metal=SILVER)
    g = lambda yy: mix(BRASS, WINE, smooth(cl((yy - 0.25) / 0.5)))
    tubes(j, BELL, lambda c: g(y(c)), ds=0.02); faces(j, SEAM, lambda p, i: g(p[1])); tubes(j, FLARE, WINE); faces(j, INSIDE, WINE)
    return j.build()

@design
def rising_wine():
    j = horn(job(), BRASS, metal=SILVER)
    g = lambda yy: ramp([(-0.3, BRASS), (0.05, ROSE), (0.4, WINE)], yy)
    tubes(j, BODY + BELL, lambda c: g(y(c)), ds=0.02); faces(j, SEAM, lambda p, i: g(p[1])); tubes(j, FLARE, WINE); faces(j, INSIDE, WINE); return j.build()

@design
def glowing_bell():
    j = horn(job(), BLACK, BLACK, metal=GUNMETAL)
    tubes(j, FLARE, lambda c: glow(mix(WINE_L, BERRY, cl((0.83 - y(c)) / 0.35))), ds=0.01, nk=2)
    faces(j, INSIDE, glow(WINE_L).rgb); tubes(j, BELL, lambda c: glow(BERRY) if y(c) > 0.74 else None, ds=0.01)
    return j.build()

@design
def wine_to_black():
    j = horn(job(), BLACK, metal=GOLD)
    g = lambda yy: mix(BLACK, WINE, smooth(cl((yy - 0.2) / 0.6)))
    tubes(j, BELL, lambda c: g(y(c)), ds=0.02); faces(j, SEAM, lambda p, i: g(p[1])); tubes(j, FLARE, GOLD); faces(j, INSIDE, GOLD)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def bell_bands():
    j = horn(job(), BRASS, metal=SILVER)
    tubes(j, BELL, lambda c: WINE if frac(y(c) / 0.12) < 0.5 else BRASS, ds=0.01, nk=4); tubes(j, FLARE, WINE); faces(j, INSIDE, WINE)
    return j.build()

@design
def sunburst():
    """Wine and brass rays inside the bell."""
    j = horn(job(), BRASS, BRASS, metal=SILVER)
    tubes(j, FLARE, lambda c: WINE if frac(c.th / (math.pi / 8)) < 0.5 else BRASS_L, ds=0.02, nk=12)
    faces(j, INSIDE, lambda p, i: WINE if (i // 2) % 2 else BRASS_L); return j.build()

@design
def grapevine():
    """Grapes on a vine climbing the brass bell, for its wine colour."""
    j = horn(job(), BRASS, BRASS, WINE, metal=SILVER)
    def f(c):
        if c.out[2] < -0.1: return None
        yy = y(c); x = c.c[0]
        vx = 0.16 + 0.05 * math.sin(yy * 14)
        if abs(x - vx) < 0.013: return (60, 110, 40)
        for gy in (0.36, 0.62):
            gx = 0.16 + 0.05 * math.sin(gy * 14) + 0.04
            for k, (dx, dy) in enumerate(((0, 0), (0.036, 0), (0.018, -0.032), (-0.018, -0.032), (0, -0.064), (0.036, -0.064), (0.018, -0.094), (0.054, -0.032))):
                if math.hypot(x - gx - dx, yy - gy - dy) < 0.018: return WINE_D if k % 3 == 0 else WINE
            if math.hypot(x - gx + 0.04, yy - gy - 0.03) < 0.024: return (80, 140, 50)
        return None
    tubes(j, BELL, f, ds=0.006, nk=16); return j.build()

@design
def racing_stripe():
    j = horn(job(), BLACK, BLACK, WINE, metal=SILVER)
    tubes(j, BELL + BOW, lambda c: WINE if c.out[2] > 0.82 else WHITE if c.out[2] > 0.68 else None, ds=0.03, nk=12); return j.build()

@design
def spiral():
    j = horn(job(), BRASS, metal=SILVER)
    tubes(j, BELL, lambda c: WINE if frac(y(c) / 0.2 + c.th / (2 * math.pi)) < 0.5 else BRASS, ds=0.01, nk=10)
    tubes(j, FLARE, WINE); faces(j, INSIDE, WINE); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bh_{names[0]}.png', cols=3)
