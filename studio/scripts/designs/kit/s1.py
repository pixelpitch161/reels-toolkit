from sousaphone import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi

# ------------------------------------------------------------ plain and simple
@design
def rim_():
    j = job(); rim(j, COL); inside(j, lambda c, x, a, u, v: COL if x > 0.88 else None); return j.build()

@design
def throat_():
    j = job(); throat(j, HOT); inside(j, lambda c, x, a, u, v: mix(COL, BELLW, smooth(x / 0.30)) if x < 0.30 else None); return j.build()

@design
def valves_():
    j = job(); valves(j, casing=COL, slides=COL, buttons=WHITE); return j.build()

@design
def bell_in():
    j = job(); inside(j, COL); return j.build()

@design
def bell_out():
    j = job(); outside(j, COL); return j.build()

@design
def bell_all():
    j = job(); inside(j, COL); outside(j, COL); return j.build()

@design
def coil_():
    j = job(); body(j, COL); return j.build()

@design
def all_red():
    j = job(); body(j, COL, slides=True); outside(j, COL); inside(j, COL); valves(j, casing=DEEP); return j.build()

@design
def cover_plain():
    j = job(); cover(j, lambda u, v, rho, a: WHITE if 0.86 < rho < 0.93 else COL); rim(j, COL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def fiberglass():
    j = job(); body(j, WHITE, slides=True); inside(j, COL); rim(j, COL); valves(j, casing=COL); return j.build()

@design
def tuxedo():
    j = job(); body(j, BLACK, slides=True); rim(j, COL); valves(j, casing=COL, buttons=WHITE); throat(j, HOT); return j.build()

@design
def black_bell():
    j = job(); outside(j, BLACK); inside(j, COL); return j.build()

@design
def noir():
    j = job(); body(j, BLACK, slides=True); outside(j, BLACK); inside(j, lambda c, x, a, u, v: WHITE if x > 0.90 else COL); valves(j, casing=BLACK, buttons=COL); return j.build()

@design
def silver():
    j = job(); plate(j); inside(j, COL); outside(j, COL); return j.build()

@design
def speaker():
    j = job(); outside(j, BLACK)
    inside(j, lambda c, x, a, u, v: COL if x > 0.84 else (40, 38, 46) if int(x / 0.07) % 2 == 0 else (30, 28, 36), ds=0.008); throat(j, HOT); rim(j, BLACK); return j.build()

@design
def black_mouth():
    j = job(); inside(j, BLACK); outside(j, COL); rim(j, COL); throat(j, HOT); return j.build()

# ------------------------------------------------------------ fades
@design
def bloom():
    j = job(); inside(j, lambda c, x, a, u, v: ev([WINE, DEEP, COL, HOT, PALE, WHITE], x), ds=0.008); return j.build()

@design
def flare():
    j = job(); inside(j, lambda c, x, a, u, v: ev([WHITE, PALE, HOT, COL, DEEP, WINE], x ** 0.8), ds=0.008); throat(j, WHITE); outside(j, WINE); rim(j, WINE); return j.build()

@design
def dipped():
    j = job()
    inside(j, lambda c, x, a, u, v: ev([DEEP, COL, HOT, PALE, WHITE, WHITE], (v / R_RIM + 1) / 2 * 1.15), ds=0.012)
    outside(j, lambda c: ev([DEEP, COL, HOT, PALE, WHITE, WHITE], (float((c.c - CR) @ UP) / R_RIM + 1) / 2 * 1.15) if c.s > 0.55 else COL, ds=0.02); return j.build()

@design
def crescendo():
    j = job()
    enamel(j, 'coil', lambda c: None if c.t < 0.25 else en(ev([BRASS, (222, 120, 70), COL, COL], (c.t - 0.25) / 0.6), c) if c.t > 0.32 else Flat(mix(BRASS, (222, 120, 70), (c.t - 0.25) / 0.07 * 0.3), spec=0.9), ds=0.03)
    outside(j, COL); inside(j, lambda c, x, a, u, v: ev([COL, HOT, PALE, WHITE], x), ds=0.008); return j.build()

@design
def blend():
    j = job(); enamel(j, 'coil', lambda c: ev([DEEP, COL, HOT, PALE, WHITE, WHITE], c.t * 1.05), ds=0.03); enamel(j, ['branch', 'lead'], DEEP); valves(j, casing=DEEP); return j.build()

@design
def sweep():
    j = job(); inside(j, lambda c, x, a, u, v: ev([COL, HOT, PALE, WHITE], ((math.pi / 2 - a) % TAU) / TAU), nk=6); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def lifebuoy():
    j = job()
    inside(j, lambda c, x, a, u, v: COL if abs(((a + math.pi / 4) % (math.pi / 2)) - math.pi / 4) < math.radians(19) else WHITE, nk=6)
    outside(j, lambda c: COL if c.s > 0.9 else None); return j.build()

@design
def chip():
    j = job()
    def f(c, x, a, u, v):
        if x > 0.70: return WHITE if (a / TAU * 8) % 1 < 0.5 else COL
        if 0.50 < x < 0.60: return WHITE
        return COL
    inside(j, f, ds=0.008, nk=6); rim(j, COL); outside(j, COL); return j.build()

@design
def bullseye():
    j = job(); inside(j, lambda c, x, a, u, v: COL if int(x * 5) % 2 == 0 else WHITE, ds=0.006); rim(j, COL); return j.build()

@design
def petals():
    j = job()
    def f(c, x, a, u, v):
        p = (a / TAU * 12) % 1; e = 0.50 + 0.42 * math.sin(math.pi * p) ** 0.6
        if abs(p - 0.5) > 0.47 and x < e: return DEEP
        return ev([DEEP, COL, HOT], x / e) if x < e else WHITE
    inside(j, f, ds=0.008, nk=8); return j.build()

@design
def peppermint():
    j = job(); inside(j, lambda c, x, a, u, v: COL if (a / TAU * 6 + x * 0.9) % 1 < 0.5 else WHITE, ds=0.008, nk=8); return j.build()

@design
def candy_coil():
    j = job()
    # bands whose length follows the tube's width, so they look even as the coil grows
    edges = [0.0]
    while edges[-1] < COIL_L:
        s = edges[-1]; r = 0.043 + (0.132 - 0.043) * s / COIL_L; edges.append(s + 2.0 * r)
    def g(c):
        n = sum(1 for e in edges if c.s >= e)
        return COL if n % 2 == 0 else WHITE
    enamel(j, 'coil', g, ds=0.02); rim(j, COL); return j.build()

@design
def cover_dot():
    j = job(); cover(j, lambda u, v, rho, a: COL if rho < 0.56 else WHITE); return j.build()

def in_star(u, v, R=0.82, r=0.33, rot=math.pi / 2):
    a = (math.atan2(v, u) - rot) % (TAU / 5); a = min(a, TAU / 5 - a); rho = math.hypot(u, v)
    # edge between the tip (angle 0, R) and the inner corner (angle pi/5, r)
    x0, y0 = R, 0.0; x1, y1 = r * math.cos(math.pi / 5), r * math.sin(math.pi / 5)
    px, py = rho * math.cos(a), rho * math.sin(a)
    return (x1 - x0) * (py - y0) - (y1 - y0) * (px - x0) > 0

@design
def cover_star():
    j = job(); cover(j, lambda u, v, rho, a: WHITE if in_star(u, v) else COL); rim(j, WHITE); return j.build()

@design
def cover_heart():
    j = job()
    def f(u, v, rho, a):
        x = u / 0.56; y = (v + 0.06) / 0.56
        return COL if (x * x + y * y - 1) ** 3 - x * x * y ** 3 < 0 else WHITE
    cover(j, f); rim(j, COL); return j.build()

@design
def cover_check():
    j = job(); cover(j, lambda u, v, rho, a: COL if rho > 0.90 else (BLACK if (math.floor(u / 0.26 + 0.5) + math.floor(v / 0.26 + 0.5)) % 2 == 0 else WHITE)); rim(j, COL); return j.build()

@design
def cover_dart():
    j = job()
    def f(u, v, rho, a):
        w = int(((a + TAU / 40) % TAU) / TAU * 20) % 2
        if rho < 0.07: return COL
        if rho < 0.15: return WHITE
        if rho > 0.92: return BLACK
        if 0.50 < rho < 0.58 or 0.84 < rho <= 0.92: return COL if w else WHITE
        return BLACK if w else (244, 236, 210)
    cover(j, f); rim(j, BLACK); return j.build()

@design
def cover_yin():
    j = job()
    def f(u, v, rho, a):
        if rho > 0.93: return BLACK
        if math.hypot(u, v - 0.465) < 0.13: return COL
        if math.hypot(u, v + 0.465) < 0.13: return WHITE
        if math.hypot(u, v - 0.465) < 0.465: return WHITE
        if math.hypot(u, v + 0.465) < 0.465: return COL
        return WHITE if u < 0 else COL
    cover(j, f); rim(j, BLACK); return j.build()

@design
def cover_swirl():
    j = job(); cover(j, lambda u, v, rho, a: COL if (a / TAU - 1.6 * rho) % 1 < 0.5 else WHITE); rim(j, COL); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/so_{sys.argv[1]}{i // per}.png')
        print('sheet', i // per, names[i:i + per])
