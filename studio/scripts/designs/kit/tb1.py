from trombone import *
D = {}
def design(f): D[f.__name__] = f; return f
FL0 = 0.62   # along the bell tube: where the flare starts to open


def frac(x): return x - math.floor(x)
def flare_only(fn): return lambda c: fn(c) if c.s > FL0 else None
BELLSIDE = ['bell', 'goose', 'tuning', 'tbrace']
BRASSES = ['outer', 'recv', 'brace', 'grip', 'goose', 'tuning', 'tbrace', 'bell', 'rim', 'bbrace']


def lacq(col): return Lac(col, hi=mix(col, WHITE, 0.45), mid=mix(col, WHITE, 0.15), spec=0.6)

# ------------------------------------------------------------ plain and simple
@design
def mint_bell():
    j = job(); enamel(j, 'bell', flare_only(lambda c: MINT)); return j.build()

@design
def mint_slide():
    j = job(); enamel(j, ['outer', 'recv', 'stock', 'crook'], MINT); bumper(j, JADE); return j.build()

@design
def mint_lacquer():
    j = job(); L = lacq(MINT); j.paint(BRASSES, lambda c: L); plate(j, MINT); j.face(TSB, MINT); return j.build()

@design
def mint_fittings():
    j = job(); nickels(j, MINT, emit=True); metal(j, 'inner', CHROME); rim(j, MINT, emit=True); bumper(j, JADE); return j.build()

@design
def two_tone():
    j = job(); L = lacq(MINT); j.paint(BELLSIDE + ['rim', 'bbrace'], lambda c: L); j.face(TSB, MINT); return j.build()

@design
def dipped():
    j = job(); enamel(j, 'bell', lambda c: MINT if c.s > 0.86 else None); rim(j, MINT, emit=True)
    enamel(j, ['stock', 'crook'], MINT); bumper(j, MINT, emit=True); return j.build()

@design
def silver():
    j = job(); metal(j, BRASSES, NICKEL); plate(j, NICKEL); j.face(TSB, NICKEL); enamel(j, 'bell', flare_only(lambda c: MINT)); rim(j, NICKEL); return j.build()

@design
def jade():
    j = job(); L = lacq(JADE); j.paint(BRASSES, lambda c: L); enamel(j, 'bell', flare_only(lambda c: MINT)); rim(j, GOLD); nickels(j, GOLD); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_mint():
    j = job(); L = Lac(BLACK, hi=(90, 92, 100), mid=(44, 44, 50)); j.paint(BRASSES, lambda c: L); plate(j, BLACK); j.face(TSB, BLACK)
    enamel(j, 'bell', flare_only(lambda c: MINT)); rim(j, BRASS); nickels(j, BRASS); return j.build()

@design
def midnight():
    j = job(); L = Lac(BLACK, hi=(90, 92, 100), mid=(44, 44, 50)); j.paint(BRASSES, lambda c: L); plate(j, BLACK); j.face(TSB, BLACK)
    nickels(j, MINT, emit=True); rim(j, MINT, emit=True); enamel(j, 'bell', lambda c: MINT if c.s > 0.95 else None); metal(j, 'mouth', BRASS); return j.build()

@design
def pearl():
    j = job(); enamel(j, BRASSES, PEARL); plate(j, PEARL); j.face(TSB, PEARL); enamel(j, 'bell', flare_only(lambda c: MINT)); rim(j, GOLD); nickels(j, GOLD); return j.build()

@design
def neon():
    j = job(); j.paint(BRASSES + ['inner'], lambda c: Flat(BLACK, spec=0.0)); plate(j, BLACK); j.face(TSB, BLACK)
    j.paint('bell', lambda c: Flat(MINT, emit=True, spec=0.0) if c.s > 0.975 else None)
    nickels(j, MINT, emit=True); rim(j, PALE, emit=True); bumper(j, MINT, emit=True); return j.build()

@design
def rose_brass():
    j = job(); ROSEB = (214.0, 136.0, 96.0); metal(j, ['bell', 'rim'], ROSEB); enamel(j, ['outer', 'recv', 'crook', 'stock'], MINT); return j.build()

@design
def chrome_mint():
    j = job(); metal(j, BRASSES, CHROME); plate(j, CHROME); j.face(TSB, CHROME); enamel(j, ['outer', 'recv'], MINT); enamel(j, 'bell', lambda c: MINT if c.s > 0.95 else None); return j.build()

@design
def black_bell():
    j = job(); L = Lac(BLACK, hi=(90, 92, 100), mid=(44, 44, 50))
    j.paint('bell', lambda c: (en(MINT, c) if c.s > 0.93 else L) if c.s > FL0 - 0.1 else None, ds=0.01); rim(j, MINT, emit=True); return j.build()

@design
def half_bell():
    j = job(); enamel(j, 'bell', lambda c: MINT if c.s > FL0 - 0.1 and math.sin(c.th) > 0 else None, nk=4, ds=0.02); rim(j, BRASS); return j.build()

# ------------------------------------------------------------ fades
@design
def verdigris():
    def f(c):
        n = h01(round(c.c[0] * 70), round(c.c[1] * 70), round(c.c[2] * 70)) * 0.5 + 0.5 * math.sin(c.c[0] * 31 + c.c[2] * 17 + c.c[1] * 23)
        k = 0.0 + 0.45 * (fl(c) if c.tube == 24 else 0.15) - 0.25 * c.lit
        if n < k: return Flat(mix(MINT, JADE, 0.25 * h01(c.k, round(c.s * 50))) if c.lit < 0.6 else mix(MINT, PALE, 0.4), emit=True, spec=0.0)
        return None
    j = job(); j.paint(BRASSES, f, ds=0.012, nk=2); return j.build()

@design
def bell_fade():
    j = job(); enamel(j, 'bell', lambda c: Flat(mix(BRASS, MINT, smooth((c.s - 0.55) / 0.42)), emit=True, spec=0.0) if c.s > 0.55 else None, ds=0.01)
    return j.build()

@design
def glowing_rim():
    j = job(); j.paint('bell', lambda c: Flat(mix(BRASS, PALE, ((c.s - 0.80) / 0.19) ** 1.5), emit=True, spec=0.0) if c.s > 0.80 else None, ds=0.006)
    rim(j, WHITE, emit=True); return j.build()

@design
def deep():
    j = job(); L = Lac(BLACK, hi=(90, 92, 100), mid=(44, 44, 50)); j.paint(BRASSES, lambda c: L); plate(j, BLACK); j.face(TSB, BLACK)
    enamel(j, 'bell', lambda c: ramp([(0.0, BLACK), (0.45, DEEP), (0.7, TEAL), (0.9, JADE), (1.0, MINT)], (c.s - 0.45) / 0.55) if c.s > 0.45 else None, ds=0.008)
    rim(j, PALE, emit=True); return j.build()

@design
def sea_glass():
    def f(c):
        k = (c.c[0] + 0.75) / 1.55
        return Flat(ramp([(0.0, DEEP), (0.35, TEAL), (0.7, MINT), (1.0, PALE)], k), emit=True, spec=0.0) if c.lit < 0.8 else Flat(WHITE, emit=True, spec=0.0)
    j = job(); j.paint(BRASSES + NICKELS, f, ds=0.02); plate(j, MINT); j.face(TSB, TEAL); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def positions():
    j = job()
    POS = [0.06 + 0.135 * i for i in range(7)]
    enamel(j, 'outer', lambda c: MINT if any(abs(c.s - p) < 0.018 for p in POS) else None, ds=0.006)
    return j.build()

@design
def gores():
    j = job(); enamel(j, 'bell', lambda c: (MINT if int((c.th + math.pi) / (2 * math.pi) * 8) % 2 else None) if c.s > FL0 else None, nk=3, ds=0.01); rim(j, MINT); return j.build()

@design
def ripple():
    j = job(); enamel(j, 'bell', lambda c: MINT if c.s > FL0 and frac((c.s - FL0) / 0.055) < 0.45 else None, ds=0.004); return j.build()

@design
def flames():
    def f(c):
        if c.s < 0.5: return None
        a = (c.th + math.pi) / (2 * math.pi) * 7; x = frac(a); i = int(a)
        top = 0.97 - (0.20 + 0.22 * h01(i, 3)) * math.sin(math.pi * x) ** 0.6
        if c.s > top: return Flat(mix(PALE, MINT, (0.99 - c.s) / 0.15), emit=True, spec=0.0)
        if c.s > top - 0.03: return Flat(BLACK, emit=True, spec=0.0)
        return None
    j = job(); j.paint('bell', f, nk=4, ds=0.006); rim(j, PALE, emit=True); return j.build()

@design
def checker():
    j = job(); L = Lac(BLACK, hi=(90, 92, 100), mid=(44, 44, 50))
    enamel(j, 'bell', lambda c: ((MINT if (int((c.th + math.pi) / (2 * math.pi) * 16) + int((c.s - 0.86) / 0.04)) % 2 else Flat(BLACK, emit=True, spec=0.0)) if c.s > 0.86 else None), nk=4, ds=0.006)
    rim(j, BLACK); enamel(j, ['crook', 'stock'], MINT); bumper(j, BLACK); return j.build()

@design
def wave():
    def f(c):
        if c.s < 0.80: return None
        a = (c.th + math.pi); mid = 0.90 + 0.025 * math.sin(a * 6)
        if abs(c.s - mid) < 0.012: return Flat(WHITE, emit=True, spec=0.0)
        if c.s > mid: return MINT
        return None
    j = job(); enamel(j, 'bell', f, nk=4, ds=0.004); rim(j, WHITE, emit=True); return j.build()

