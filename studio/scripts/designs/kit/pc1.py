from piccolo import *
D = {}
def design(f): D[f.__name__] = f; return f
FRONT = 35.0   # the side of the tube that faces the camera, degrees from the keys


def lacq(col):
    return lambda c: col

def head_of(c): return c.g < G_HEAD_END
def frac(x): return x - math.floor(x)

# ------------------------------------------------------------ plain and simple
@design
def butter_keys():
    j = job(); keys(j, COL, emit=True, rod=SILVER); return j.build()

@design
def yellow_fittings():
    j = job(); rings(j, COL, emit=True); lip(j, COL, emit=True); crown(j, COL, emit=True); hole(j, BLACK); return j.build()

@design
def yellow_metal():
    Y = (255.0, 244.0, 160.0); j = job(); rings(j, Y, spec=0.9); keys(j, Y); lip(j, Y); crown(j, Y); return j.build()

@design
def yellow_head():
    j = job(); wood(j, lambda c: COL if head_of(c) else None); return j.build()

@design
def yellow_body():
    j = job(); wood(j, lambda c: None if head_of(c) else COL); keys(j, SILVER); return j.build()

@design
def butter():
    j = job(); wood(j, lacq(COL)); return j.build()

@design
def boxwood():
    BOX = (232.0, 200.0, 124.0)
    def f(c):
        a = ang(c); n = h01(round(a / 12), 3) * 0.6 + 0.4 * math.sin(c.g * 60 + a * 0.2)
        col = mix(BOX, (190, 140, 70), 0.25 + 0.35 * max(0, n))
        return col
    j = job(); wood(j, f, ds=0.01, nk=2); rings(j, BLACK, spec=0.4); crown(j, BLACK); lip(j, IVORY); keys(j, SILVER); return j.build()

@design
def inverted():
    j = job(); wood(j, lacq(COL)); rings(j, BLACK, spec=0.4); crown(j, BLACK); keys(j, BLACK, rod=BLACK); lip(j, BLACK); hole(j, BLACK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def gold_trim():
    j = job(); rings(j, GOLD); crown(j, GOLD); lip(j, GOLD); keys(j, COL, emit=True, rod=GOLD); return j.build()

@design
def ivory():
    j = job(); wood(j, lacq(IVORY)); rings(j, BLACK, spec=0.4); crown(j, BLACK); lip(j, BLACK); keys(j, COL, emit=True, rod=SILVER); return j.build()

@design
def silver_tube():
    j = job(); wood(j, lambda c: met(SILVER)); keys(j, COL, emit=True, rod=SILVER); lip(j, COL, emit=True); return j.build()

@design
def tuxedo():
    j = job(); wood(j, lambda c: WHITE if head_of(c) else None); keys(j, COL, emit=True, rod=SILVER); lip(j, BLACK); crown(j, BLACK); return j.build()

@design
def neon():
    j = job(); wood(j, lambda c: Flat(BLACK, spec=0.0)); rings(j, GLOW, emit=True); crown(j, GLOW, emit=True); keys(j, COL, emit=True)
    lip(j, GLOW, emit=True); hole(j, COL); bore(j, COL); return j.build()

@design
def graphite():
    j = job(); wood(j, lambda c: met(GRAPHITE, 0.7)); rings(j, WHITE, emit=True); crown(j, WHITE, emit=True); keys(j, COL, emit=True); lip(j, WHITE, emit=True); return j.build()

@design
def split():
    j = job(); wood(j, lambda c: COL if ang(c) > FRONT else None); return j.build()

@design
def glass():
    def f(c):
        l = c.lit; a = ang(c)
        if l > 0.85: return Flat(WHITE, emit=True, spec=0.0)
        if l > 0.55: return Flat(mix(COL, WHITE, 0.55), emit=True, spec=0.0)
        if a < -20 or a > 80: return Flat(mix(COL, OCHRE, 0.55), emit=True, spec=0.0)
        return Flat(mix(COL, (255, 250, 220), 0.15), emit=True, spec=0.0)
    j = job(); wood(j, f, ds=0.02, nk=4); rings(j, SILVER); keys(j, SILVER); return j.build()

# ------------------------------------------------------------ fades
@design
def sunrise():
    j = job(); wood(j, lambda c: ev([BLACK, (150, 60, 20), AMBER, OCHRE, COL, CREAM], (c.g - 0.30) / 0.66) if c.g > 0.30 else Flat(BLACK, spec=0.2), ds=0.008); return j.build()

@design
def fuse():
    def f(c):
        k = (c.g - 0.55) / 0.42
        if k < 0: return None
        return Flat(ev([BLACK, BLACK, (110, 30, 10), (200, 70, 20), AMBER, COL, GLOW], k ** 1.6), emit=True, spec=0.0)
    j = job(); wood(j, f, ds=0.006); j.paint([9], lambda c: Flat(GLOW, emit=True, spec=0.0)); j.face([104], GLOW, emit=True); bore(j, WHITE); return j.build()

@design
def honey():
    DR = [h01(i, 7) for i in range(20)]
    def f(c):
        a = (ang(c) + 180) / 360 * 20; i = int(a) % 20; x = frac(a)
        lim = 0.12 + 0.34 * DR[i] ** 1.5 * math.sin(math.pi * x) ** 0.5
        if c.g < lim:
            return Flat(en(ev([COL, HONEY, OCHRE], c.g / 0.30), c).rgb, emit=True, spec=0.0)
        return None
    j = job(); wood(j, f, ds=0.006, nk=4); rings(j, HONEY); crown(j, HONEY); lip(j, HONEY); hole(j, AMBER); return j.build()

@design
def glow_keys():
    def f(c):
        best = min(abs(c.g - kg) for kg in KEY_G) * L
        k = max(0.0, 1 - best / 0.06) * max(0.0, 1 - abs(ang(c)) / 110)
        if k <= 0.02: return None
        return Flat(mix(BLACK, COL, 0.85 * k ** 1.3), emit=True, spec=0.0)
    j = job(); wood(j, f, ds=0.006, nk=3); keys(j, GLOW, emit=True, rod=SILVER); return j.build()

@design
def bee():
    def f(c):
        if c.g < G_BODY: return None
        return COL if frac((c.g - G_BODY) * L / 0.12) < 0.5 else Flat(BLACK, spec=0.2)
    j = job(); wood(j, f, ds=0.01); keys(j, BLACK, rod=BLACK); lip(j, WHITE, emit=True); return j.build()

@design
def hazard():
    def f(c):
        if c.g < G_BODY: return None
        return COL if frac((c.g * L + ang(c) / 360 * 0.5) / 0.11) < 0.5 else Flat(BLACK, spec=0.2)
    j = job(); wood(j, f, ds=0.006, nk=3); keys(j, BLACK, rod=BLACK); rings(j, COL, emit=True); return j.build()

@design
def candy():
    j = job(); wood(j, lambda c: COL if frac(c.g * L / 0.16 + ang(c) / 360 * 2) < 0.5 else WHITE, ds=0.006, nk=3); rings(j, BLACK, spec=0.4); crown(j, BLACK); keys(j, BLACK, rod=BLACK); lip(j, BLACK); return j.build()

@design
def pencil():
    def f(c):
        if c.g > 0.90: return ev([COL, (236, 200, 150), (220, 180, 132)], (c.g - 0.90) / 0.025) if c.g < 0.93 else (220, 180, 132)
        return COL
    j = job(); wood(j, f, ds=0.006)
    j.paint([0], lambda c: Flat(PINK, emit=True, spec=0.0)); j.face([10], PINK, emit=True)
    j.paint([1], lambda c: met(SILVER)); j.face([21], SILVER)
    j.paint([9], lambda c: met(GRAPHITE, 0.6)); j.face([104, 105], GRAPHITE); j.paint([6], lambda c: Flat(COL, emit=True, spec=0.0)); j.face([72, 73], COL)
    return j.build()

@design
def bolt():
    def f(c):
        if c.g < 0.06 or c.g > 0.97: return None
        z = frac(c.g * L / 0.28); tri = 1 - 4 * abs(z - 0.5) if True else 0
        cen = FRONT + 30 * tri
        d = abs(ang(c) - cen)
        if d < 9: return Flat(GLOW, emit=True, spec=0.0)
        if d < 19: return Flat(COL, emit=True, spec=0.0)
        return None
    j = job(); wood(j, f, ds=0.005, nk=4); return j.build()

@design
def checker():
    def f(c):
        if c.g >= G_HEAD_END: return COL
        return Flat(BLACK, spec=0.2) if (int(c.g * L / 0.05) + int((ang(c) + 180) // 36)) % 2 else WHITE
    j = job(); wood(j, f, ds=0.006, nk=2); rings(j, BLACK, spec=0.4); keys(j, BLACK, rod=BLACK); lip(j, BLACK); crown(j, BLACK); return j.build()

@design
def fireflies():
    pts = [(0.05 + 0.92 * h01(i, 1), -100 + 200 * h01(i, 2)) for i in range(46)]
    def f(c):
        a = ang(c); best = min(((c.g - g) * L) ** 2 + (math.radians(a - aa) * 0.08) ** 2 for g, aa in pts) ** 0.5
        if best < 0.012: return Flat(GLOW, emit=True, spec=0.0)
        if best < 0.03: return Flat(mix(BLACK, COL, 0.7 * (1 - (best - 0.012) / 0.018)), emit=True, spec=0.0)
        return Flat(BLACK, spec=0.2)
    j = job(); wood(j, f, ds=0.005, nk=4); return j.build()

@design
def shattered():
    import random
    rnd = random.Random(5); C = 2 * math.pi * 0.08
    seeds = [(rnd.uniform(-0.05, L + 0.05), rnd.uniform(0, C)) for _ in range(90)]
    def f(c):
        x = c.g * L; y = (ang(c) + 180) / 360 * C
        ds = sorted(min((x - sx) ** 2 + min(abs(y - sy), C - abs(y - sy)) ** 2 for sx, sy in [s]) for s in seeds)
        d1, d2 = math.sqrt(ds[0]), math.sqrt(ds[1])
        e = d2 - d1
        if e < 0.006: return Flat(GLOW, emit=True, spec=0.0)
        if e < 0.016: return Flat(mix(BLACK, COL, 0.55), emit=True, spec=0.0)
        return Flat(BLACK, spec=0.25)
    j = job(); wood(j, f, ds=0.005, nk=4); keys(j, COL, emit=True, rod=SILVER); return j.build()
