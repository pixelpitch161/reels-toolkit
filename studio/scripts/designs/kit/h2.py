from h1 import *
for k in ('bell_out', 'deep_bell', 'blush', 'gores'): D.pop(k)
GX = 0.70                                    # the garland inside the bell: from here out to the rim

@design
def garland():
    j = job(); inside(j, lambda c, x: COL if x > GX else None, ds=0.008); rim(j, COL); return j.build()

@design
def bell_all():
    j = job(); inside(j, COL); outside(j, COL, branch=True); rim(j, COL); return j.build()

@design
def white_bell():
    j = job(); inside(j, lambda c, x: COL if x > GX else CREAM, ds=0.008); outside(j, CREAM); rim(j, COL); return j.build()

@design
def black_tie():
    j = job()
    inside(j, lambda c, x: COL if x > GX or 0.44 < x < 0.52 else BLACK, ds=0.006); outside(j, BLACK, branch=True); rim(j, COL)
    enamel(j, ['wrap', 'lead'], BLACK); return j.build()

@design
def bloom():
    j = job(); inside(j, lambda c, x: ev([RUST, DEEP, COL, HOT, PALE, CREAM], x), ds=0.008); return j.build()

@design
def verdigris():
    j = job()
    def f(c):
        k = smooth((c.t - 0.25) / 0.6 + 0.25 * (h01(c.k, int(c.s / 0.03)) - 0.5))
        return ev([COL, COL, mix(COL, PATINA_D, 0.6), PATINA_D, PATINA, PATINA], k)
    outside(j, f, ds=0.015, nk=2); rim(j, PATINA); enamel(j, ['branch'], COL)
    def g(c, x):
        n = h01(int(c.th / TAU * 30), int(x * 9), 4)
        return mix(COL, PATINA_D, 0.45) if n < 0.05 + 0.22 * (1 - x) else PATINA if n < 0.7 else mix(PATINA, PATINA_D, 0.3)
    inside(j, g, ds=0.012, nk=3); return j.build()

@design
def scallops():
    j = job()
    def f(c, x):
        p = (c.th / TAU * 10) % 1; e = 0.74 - 0.22 * abs(math.sin(math.pi * p))
        return COL if x > e else CREAM if x > e - 0.07 else None
    inside(j, f, ds=0.006, nk=8); rim(j, COL); return j.build()

@design
def parasol():
    j = job(); inside(j, lambda c, x: COL if c.k % 2 == 0 else CREAM); rim(j, COL); return j.build()

@design
def swirl():
    j = job(); inside(j, lambda c, x: COL if (c.th / TAU * 5 + x * 0.8) % 1 < 0.5 else CREAM, ds=0.008, nk=8); return j.build()

@design
def studs():
    j = job()
    def f(c, x):
        if x < 0.62: return None
        p = (c.th / TAU * 20) % 1
        return CREAM if math.hypot((p - 0.5) * 1.0, (x - 0.82) * 2.2) < 0.26 else COL
    inside(j, f, ds=0.006, nk=10); rim(j, COL); return j.build()

@design
def check_in():
    j = job(); inside(j, lambda c, x: COL if (int(x * 3) + int((c.th % TAU) / TAU * 20)) % 2 == 0 else CREAM, ds=0.008, nk=4); rim(j, COL); return j.build()

@design
def hoops():
    j = job(); e = bell_bands()
    outside(j, lambda c: COL if sum(1 for x in e if c.s >= x) % 2 == 0 else CREAM, ds=0.01); inside(j, COL); rim(j, CREAM); return j.build()

@design
def harlequin():
    j = job(); e = bell_bands(0.55)
    outside(j, lambda c: COL if (sum(1 for x in e if c.s >= x) + c.k) % 2 == 0 else BLACK, ds=0.01); inside(j, lambda c, x: COL if x > GX else BLACK, ds=0.008); rim(j, COL); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/ho_{sys.argv[1]}{i // per}.png', k=2)
        print('sheet', i // per, names[i:i + per])
