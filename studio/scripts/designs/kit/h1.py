from horn import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi
GAR = 0.13                                   # how far the garland (the band round the bell's edge) reaches back from the rim

# ------------------------------------------------------------ plain and simple
@design
def throat_():
    j = job(); throat(j, HOT); return j.build()

@design
def garland():
    j = job(); outside(j, lambda c: COL if c.s > BELL_L - GAR else None, ds=0.013); rim(j, COL); return j.build()

@design
def bell_in():
    j = job(); inside(j, COL); return j.build()

@design
def bell_out():
    j = job(); outside(j, COL); return j.build()

@design
def rose_bell():
    j = job(); j.paint(['bell', 'rim'], lambda c: met(COL)); j.paint('bell', lambda c: met(COL), side='in'); return j.build()

@design
def wrap_():
    j = job(); enamel(j, ['wrap', 'lead'], COL); return j.build()

@design
def slides_():
    j = job(); enamel(j, SLIDES, COL); return j.build()

@design
def valves_():
    j = job(); rest(j); valves(j, casing=COL, caps=HOT, paddles=COL); return j.build()

@design
def all_copper():
    j = job(); enamel(j, TUBES, COL); outside(j, COL); inside(j, COL); rim(j, COL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def three_metals():
    j = job(); j.paint(SLIDES + ['casings'], lambda c: met(NICKEL)); j.face(CAPS, shade(NICKEL, 0.8)); j.paint(['bell', 'rim'], lambda c: met(COL)); j.paint('bell', lambda c: met(COL), side='in'); return j.build()

@design
def silver():
    j = job(); plate(j, bell=False); j.paint(['wrap', 'lead', 'branch'], lambda c: met(NICKEL)); outside(j, COL); inside(j, COL); rim(j, met(NICKEL)); return j.build()

@design
def black_bell():
    j = job(); outside(j, BLACK); inside(j, COL); return j.build()

@design
def noir():
    j = job(); enamel(j, ['wrap', 'lead', 'branch', 'casings'], BLACK); outside(j, BLACK); inside(j, COL); enamel(j, SLIDES, COL); rim(j, COL); valves(j, caps=HOT, paddles=COL); return j.build()

@design
def white_bell():
    j = job(); outside(j, lambda c: COL if c.s > BELL_L - GAR else CREAM, ds=0.013); inside(j, CREAM); rim(j, COL); return j.build()

@design
def black_tie():
    j = job()
    def f(c):
        d = BELL_L - c.s
        return COL if d < GAR or 0.16 < d < 0.18 or 0.20 < d < 0.215 else BLACK
    outside(j, f, ds=0.0075); rim(j, COL); enamel(j, ['wrap', 'lead'], BLACK); return j.build()

@design
def white_wrap():
    j = job(); enamel(j, ['wrap', 'lead'], CREAM); enamel(j, SLIDES, COL); valves(j, casing=COL, caps=HOT); rest(j); return j.build()

# ------------------------------------------------------------ fades
@design
def blush():
    j = job(); outside(j, lambda c: None if c.t < 0.18 else mix(BRASS, COL, smooth((c.t - 0.18) / 0.6)), ds=0.02); rim(j, COL); return j.build()

@design
def deep_bell():
    j = job(); enamel(j, ['branch'], RUST); outside(j, lambda c: ev([RUST, DEEP, COL, HOT, PALE], c.t ** 1.2), ds=0.02); rim(j, PALE); return j.build()

@design
def ember():
    j = job(); inside(j, lambda c, x: ev([(255, 244, 214), PALE, HOT, COL, DEEP, RUST], x ** 0.8), ds=0.01); throat(j, (255, 244, 214)); outside(j, BLACK); enamel(j, ['branch'], BLACK); rim(j, COL); return j.build()

@design
def crescendo():
    j = job()
    enamel(j, ['lead', 'wrap', 'branch', 'bell'], lambda c: ev([RUST, DEEP, COL, HOT, PALE], c.G ** 0.9), ds=0.03, chain='air'); rim(j, PALE); inside(j, lambda c, x: ev([COL, HOT, PALE], x)); return j.build()

@design
def verdigris():
    j = job()
    def f(c):
        k = smooth((c.t - 0.30) / 0.62 + 0.22 * (h01(c.k, int(c.s / 0.03)) - 0.5))
        return ev([COL, COL, mix(COL, PATINA_D, 0.6), PATINA_D, PATINA, PATINA], k)
    outside(j, f, ds=0.015, nk=2); rim(j, PATINA); enamel(j, ['branch'], COL); return j.build()

@design
def clockwise():
    j = job()
    def f(c):
        a = math.atan2(float(c.c[1] - WC[1]), float(c.c[0] - WC[0]))
        return ev([RUST, DEEP, COL, HOT, PALE, CREAM], ((math.pi / 2 - a) % TAU) / TAU)
    enamel(j, 'wrap', f, ds=0.04); return j.build()

# ------------------------------------------------------------ patterns
def bell_bands(k=0.42):
    e = [0.0]
    while e[-1] < BELL_L: e.append(e[-1] + k * bell_r(e[-1]))
    return e

@design
def hoops():
    j = job(); e = bell_bands()
    outside(j, lambda c: COL if sum(1 for x in e if c.s >= x) % 2 == 0 else CREAM, ds=0.01); rim(j, COL); return j.build()

@design
def gores():
    j = job(); outside(j, lambda c: COL if c.k % 2 == 0 else None); rim(j, COL); return j.build()

@design
def scallops():
    j = job()
    def f(c):
        p = (c.th / TAU * 10) % 1; d = BELL_L - c.s
        e = 0.10 + 0.07 * abs(math.sin(math.pi * p))
        return COL if d < e else CREAM if d < e + 0.016 else None
    outside(j, f, ds=0.008, nk=6); rim(j, COL); return j.build()

@design
def rings_in():
    j = job(); inside(j, lambda c, x: COL if int(x * 5) % 2 == 0 else CREAM, ds=0.008); rim(j, COL); return j.build()

@design
def petals():
    j = job()
    def f(c, x):
        p = (c.th / TAU * 10) % 1; e = 0.52 + 0.42 * math.sin(math.pi * p) ** 0.6
        return ev([RUST, DEEP, COL, HOT], x / e) if x < e else CREAM
    inside(j, f, ds=0.008, nk=6); return j.build()

@design
def dial():
    j = job()
    def f(c):
        a = math.atan2(float(c.c[1] - WC[1]), float(c.c[0] - WC[0]))
        return COL if int((a % TAU) / TAU * 12) % 2 == 0 else CREAM
    enamel(j, 'wrap', f, ds=0.03); return j.build()

@design
def ladder():
    j = job(); cols = [PALE, HOT, COL, DEEP]
    for i, (a, b, cas) in enumerate(((6, 7, 5), (9, 10, 8), (12, 13, 11), (15, 16, 14))):
        enamel(j, [a, b, cas], cols[i]); j.face(CAPS[i], cols[i], emit=True); j.face(PADDLES[i], cols[i], emit=True, spec=0.0)
    return j.build()

@design
def harlequin():
    j = job(); e = bell_bands(0.55)
    outside(j, lambda c: COL if (sum(1 for x in e if c.s >= x) + c.k) % 2 == 0 else BLACK, ds=0.01); rim(j, COL); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/ho_{sys.argv[1]}{i // per}.png')
        print('sheet', i // per, names[i:i + per])
