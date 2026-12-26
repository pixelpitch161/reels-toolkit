"""English Horn colour designs: dark wood with pinkish-silver keys and the fighter's dusk mauve; black, white, silver,
gold, rose gold, plum or twilight blue as a third tone. v_of() runs 0 at the bell rim to 1 at the top of the body."""
import sys
from englishhorn import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def v(c): return v_of(c.c)
KEYS = CUPS + RODS
BC = np.array([0.385, -0.73]); BU = np.array([-0.4, 0.92]) / np.linalg.norm([-0.4, 0.92]); BW = np.array([BU[1], -BU[0]])


def bell_xy(c):
    """Screen position on the bulb: (across, up the axis), about -1..1."""
    d = np.asarray(c.c[:2]) - BC
    return float(d @ BW) / 0.075, float(d @ BU) / 0.075


def heart(px, py):
    return (px * px + py * py - 1) ** 3 - px * px * py ** 3 < 0

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def mauve_bell():
    j = job(); tubes(j, BELL, MAUVE); return j.build()

@design
def mauve_body():
    j = job(); tubes(j, BODY, MAUVE); return j.build()

@design
def mauve_lacquer():
    j = job(); tubes(j, ALL, MAUVE_D); tubes(j, RINGS, MAUVE_L); return j.build()

@design
def silver_mauve():
    j = job(); tubes(j, ALL, MAUVE); tubes(j, KEYS + RINGS + BOCAL, SILVER); return j.build()

@design
def black_mauve():
    j = job(); tubes(j, BODY, BLACK); tubes(j, BELL, MAUVE); tubes(j, CUPS + RINGS, MAUVE_L); return j.build()

@design
def gold_mauve():
    j = job(); tubes(j, ALL, MAUVE_D); tubes(j, KEYS + RINGS + BOCAL, GOLD); return j.build()

@design
def rose_gold():
    j = job(); tubes(j, BELL, MAUVE); tubes(j, KEYS + RINGS + BOCAL, ROSE_GOLD); return j.build()

@design
def white_mauve():
    j = job(); tubes(j, BODY, WHITE); tubes(j, BELL, MAUVE); tubes(j, RINGS + CUPS, MAUVE); return j.build()

@design
def twilight():
    j = job(); tubes(j, BODY, DUSK); tubes(j, BELL, MAUVE); tubes(j, KEYS + RINGS, SILVER); return j.build()

@design
def plum_orchid():
    j = job(); tubes(j, ALL, PLUM); tubes(j, BELL, ORCHID); tubes(j, RINGS + CUPS, ORCHID); return j.build()

# ------------------------------------------------------------ fades
@design
def dusk_fade():
    j = job(); tubes(j, ALL, lambda c: mix(MAUVE, WOOD, smooth(cl((v(c) - 0.05) / 0.7))), ds=0.02); return j.build()

@design
def evening_sky():
    j = job(); tubes(j, ALL, lambda c: ramp([(0.0, ORCHID), (0.35, MAUVE), (0.7, DUSK), (1.0, NAVY)], v(c)), ds=0.02)
    tubes(j, KEYS + RINGS, SILVER); return j.build()

@design
def mauve_to_cream():
    j = job(); tubes(j, ALL, lambda c: mix(MAUVE, CREAM, smooth(cl((v(c) - 0.1) / 0.8))), ds=0.02); tubes(j, KEYS + RINGS, GOLD); return j.build()

@design
def glowing_bell():
    j = job(); tubes(j, BODY, BLACK)
    tubes(j, BELL, lambda c: glow(ramp([(0.0, WHITE), (0.04, MAUVE_L), (0.09, ORCHID), (0.13, MAUVE_D)], v(c))), ds=0.006, nk=2); tubes(j, RINGS, ORCHID); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def love_bell():
    """The bulb bell is called a love bell: a heart on it."""
    j = job(); tubes(j, BELL, MAUVE)
    def f(c):
        if c.out[2] < 0: return None
        px, py = bell_xy(c); px, py = px * 1.6, py * 1.6 + 0.2
        return WHITE if heart(px, py) else None
    tubes(j, BELL, f, ds=0.006, nk=16); return j.build()

@design
def joints():
    """Alternating mauve and wood sections up the body."""
    j = job(); tubes(j, BODY, lambda c: MAUVE if math.floor(v(c) / 0.125) % 2 else None, ds=0.01); tubes(j, BELL, MAUVE); return j.build()

@design
def spiral():
    j = job(); tubes(j, BODY, lambda c: MAUVE if frac(v(c) / 0.06 + c.th / (2 * math.pi)) < 0.45 else BLACK, ds=0.008, nk=6)
    tubes(j, BELL, MAUVE); return j.build()

@design
def polka_bell():
    j = job()
    def f(c):
        u, w = v(c) / 0.03, c.th / (math.pi / 5)
        row = math.floor(u); k = frac(w + 0.5 * (row % 2))
        return WHITE if math.hypot(frac(u) - 0.5, k - 0.5) < 0.28 else MAUVE
    tubes(j, BELL, f, ds=0.005, nk=12); tubes(j, BODY, MAUVE_D); return j.build()

@design
def harlequin():
    j = job()
    def f(c):
        a, b = v(c) / 0.08 + c.th / math.pi, v(c) / 0.08 - c.th / math.pi
        return MAUVE if (math.floor(a) + math.floor(b)) % 2 else PLUM
    tubes(j, ALL, f, ds=0.012, nk=6); tubes(j, KEYS + RINGS, GOLD); return j.build()



if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/eh_{names[0]}.png', cols=3)
