from clarinet import *
D = {}
def design(f): D[f.__name__] = f; return f
GLOW = Flat((214.0, 196.0, 255.0), emit=True)


def glossy(col, c):
    return shade(col, 1.0 + (0.55 if c.lit > 0.84 else 0.20 if c.lit > 0.45 else 0.0))


def night(k):
    """Black wood to lavender through deep violet."""
    return ramp([(0, WOOD), (0.35, (52, 36, 96)), (0.7, DARK), (1, COL)], k)


def by_sec(j, **kw):
    """Lacquer whole sections: mouth, barrel, upper, lower, bell = a Lac / colour (others stay as they are)."""
    along(j, lambda c: kw.get(sec(c)[0]))

# ------------------------------------------------------------ plain and simple
@design
def bell():
    j = job(); rest(j); by_sec(j, bell=LAC); return j.build()

@design
def ends():
    j = job(); rest(j); by_sec(j, barrel=LAC, bell=LAC); return j.build()

@design
def keys():
    j = job(); metal(j, COL); return j.build()

@design
def lacquer():
    j = job(); rest(j); by_sec(j, barrel=LAC, upper=LAC, lower=LAC, bell=LAC); return j.build()

@design
def joints():
    j = job(); rest(j); by_sec(j, upper=LAC, lower=LAC, barrel=LAC_WOOD, bell=LAC_WOOD, mouth=None); return j.build()

@design
def glow():
    j = job(); rest(j)
    j.face(HOLE_DISCS, (224, 206, 255), emit=True); j.face(LIT, (224, 206, 255), emit=True); j.face(BORE, (224, 206, 255), emit=True)
    j.paint(['holes'], lambda c: Flat(COL, spec=0.9))
    def f(c):
        if c.tube != 2: return None
        d = min(math.hypot(c.s - hs, R_BODY * abs(c.th) * 1.0) for hs in HOLE_S)
        k = smooth(1 - d / 0.075)
        return mix(WOOD, (170, 140, 250), 0.8 * k) if k > 0.02 else None
    along(j, f, ds=0.012, nk=3)
    return j.build()

# ------------------------------------------------------------ with a third tone
@design
def white():
    j = job(); rest(j); by_sec(j, barrel=LAC, upper=LAC_WHITE, lower=LAC_WHITE, bell=LAC); return j.build()

@design
def metal_cl():
    j = job(); by_sec(j, barrel=LAC_SILVER, upper=LAC_SILVER, lower=LAC_SILVER, bell=LAC_SILVER); metal(j, COL); return j.build()

@design
def gold():
    j = job(); by_sec(j, bell=LAC, barrel=LAC_WOOD, upper=LAC_WOOD, lower=LAC_WOOD); metal(j, GOLD); return j.build()

@design
def neon():
    j = job()
    along(j, lambda c: (20, 18, 24))
    for part in ('rings', 'rim', 'holes', 'lig'): j.paint([part], lambda c: GLOW)
    j.face(HOLE_DISCS, COL, emit=True); j.face(LIT, (224, 206, 255), emit=True); j.face(CAPS, COL, emit=True); j.face(RODS, DARK, spec=0.8)
    return j.build()

@design
def moonrise():
    j = job(); rest(j)
    along(j, lambda c: glossy(ramp([(0, WOOD), (0.30, (52, 36, 96)), (0.55, DARK), (0.78, COL), (1, WHITE)], smooth((c.G - 0.08) / 0.92)), c))
    return j.build()

# ------------------------------------------------------------ fades
@design
def long_note():
    j = job(); rest(j)
    along(j, lambda c: glossy(night(smooth((c.G - 0.10) / 0.86)), c))
    return j.build()

@design
def top_down():
    j = job(); rest(j)
    along(j, lambda c: None if c.tube == 0 else glossy(night(smooth(1 - (c.G - 0.12) / 0.80)), c))
    return j.build()

@design
def bell_bloom():
    j = job(); rest(j)
    def f(c):
        s, t = sec(c)
        if s == 'bell': return glossy(night(smooth(t * 1.1)), c)
        if s == 'lower' and t > 0.8: return glossy(night(0.0), c)
    along(j, f, ds=0.012)
    return j.build()

@design
def bamboo():
    j = job(); rest(j)
    def f(c):
        s, t = sec(c)
        if s == 'mouth': return None
        return glossy(night(smooth(t) * 0.98), c)
    along(j, f)
    return j.build()

@design
def twilight():
    j = job(); rest(j)
    Ld = np.array([-0.62, 0.50, 0.60]); Ld /= np.linalg.norm(Ld)
    def f(c):
        if c.tube == 0: return None
        x = float(c.out @ Ld)
        return ramp([(0, COL), (0.5, DARK), (1, WOOD)], smooth((0.85 - x) / 0.9))
    along(j, f, nk=3)
    return j.build()

@design
def registers():
    j = job(); rest(j); by_sec(j, barrel=LAC_PALE, upper=LAC, lower=LAC_DARK, bell=LAC_DEEP); return j.build()

@design
def ring_glow():
    j = job(); rest(j)
    def f(c):
        s, t = sec(c)
        if s == 'mouth': return None
        d = min(t, 1 - t) if s in ('upper', 'lower') else (1 - t if s == 'barrel' else t)
        ln = {'barrel': S_BARREL, 'upper': S_MID - S_BARREL, 'lower': BODY_L - S_MID, 'bell': BELL_L}[s]
        return glossy(night(smooth(1 - d * ln / 0.16)), c)
    along(j, f, ds=0.012)
    return j.build()

@design
def halftone():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        k = (c.G - 0.12) / 0.88; per = 0.075; duty = 0.08 + 0.92 * k
        return LAC if ((c.g / per) % 1.0) < duty else LAC_WOOD
    along(j, f, ds=0.006)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def helix():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        p = (turns(c) * 0.42 + c.th / (2 * math.pi)) % 1.0
        return LAC if p < 0.42 else LAC_WOOD
    along(j, f, ds=0.006, nk=4)
    return j.build()

@design
def stripe():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        a = abs(c.th + 0.95)
        if a < 0.42: return LAC
        if a < 0.62: return WHITE
        return LAC_WOOD
    along(j, f, nk=5)
    return j.build()

@design
def two_face():
    j = job(); rest(j)
    along(j, lambda c: None if c.tube == 0 else (LAC if c.th < 0 else LAC_WOOD), nk=2)
    return j.build()

@design
def liquorice():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        k = ((c.g - MOUTH_L) / 0.145) % 3.0
        return LAC_WOOD if k < 1.6 else (LAC if k < 2.05 else LAC_WHITE if k < 2.55 else LAC)
    along(j, f, ds=0.006)
    return j.build()

@design
def checker():
    j = job(); rest(j)
    def f(c):
        s, t = sec(c)
        if s == 'mouth': return None
        ln = {'barrel': S_BARREL, 'upper': S_MID - S_BARREL, 'lower': BODY_L - S_MID, 'bell': BELL_L}[s]
        d0, d1 = t * ln, (1 - t) * ln
        if s == 'bell': d = d1 - 0.03
        elif s == 'barrel': d = d1 - 0.012
        else: d = min(d0, d1) - 0.012
        if 0 <= d < 0.084:
            row = int(d / 0.028); k = int((c.th + math.pi) / (2 * math.pi) * 10)
            return LAC if (row + k) % 2 == 0 else LAC_WHITE
        return LAC_WOOD
    along(j, f, ds=0.007, nk=1)
    return j.build()

@design
def macassar():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        a = int((c.th + math.pi) / (2 * math.pi) * 30)
        n = h01(a, 3) ; ph = h01(a, 9) * 9
        on = n > 0.45 and (math.sin(c.g * (5 + 9 * h01(a, 5)) + ph) > -0.25)
        return (LAC if n > 0.75 else LAC_DARK) if on else LAC_WOOD
    along(j, f, ds=0.02, nk=3)
    return j.build()

@design
def starry():
    j = job(); rest(j)
    STAR = Flat((255, 250, 226), emit=True)
    def f(c):
        if c.tube == 0: return None
        h = h01(round(c.c[0] * 97), round(c.c[1] * 97), round(c.c[2] * 97))
        if h > 0.955 and c.tube != 8: return STAR
        return glossy(ramp([(0, (18, 14, 30)), (0.6, (48, 34, 100)), (1, DARK)], smooth((c.G - 0.1) / 0.8)), c) if c.tube != 8 else LAC_PALE
    along(j, f, ds=0.014, nk=3)
    return j.build()

@design
def finger_rings():
    j = job(); rest(j)
    def f(c):
        if c.tube != 2: return None
        d = min(abs(c.s - hs) for hs in HOLE_S)
        return LAC if d < 0.030 else LAC_WOOD
    along(j, f, ds=0.006)
    return j.build()

@design
def argyle():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        a = turns(c) * 0.5 + c.th / (2 * math.pi); b = turns(c) * 0.5 - c.th / (2 * math.pi)
        fa, fb = (a * 2) % 1.0, (b * 2) % 1.0
        if min(fa, 1 - fa) < 0.07 or min(fb, 1 - fb) < 0.07: return WHITE
        return LAC if (math.floor(a * 2) + math.floor(b * 2)) % 2 == 0 else LAC_WOOD
    along(j, f, ds=0.006, nk=4)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=5))
