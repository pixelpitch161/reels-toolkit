"""Trumpet designs, second pass: culls, fixes and additions."""
from t1 import *
for k in ('trim', 'bloom', 'top_light', 'swirl', 'crown'): D.pop(k)

@design
def split():
    j = job(); enamel(j, 'lead', BLACK); enamel(j, ['bell'], COL); inside(j, COL); enamel(j, SLIDES, BLACK)
    return j.build()

@design
def white_bell():
    j = job(); enamel(j, TUBES + ['casings'], COL); enamel(j, 'bell', fl_only(lambda c, f: WHITE)); inside(j, WHITE); valves(j, caps=WHITE)
    return j.build()

@design
def counted():
    j = job()
    for i, cas in enumerate((16, 22, 28)):
        def f(c, n=i + 1):
            for k in range(n):
                if abs(c.t - (0.5 + (k - (n - 1) / 2) * 0.16)) < 0.04: return BLACK
            return COL
        enamel(j, [cas], f, ds=0.006)
    return j.build()

@design
def garland():
    j = job(); inside(j, COL)
    def f(c, x):
        a = sect(c, 8)[1]; edge = 0.60 + 0.17 * (1 - (2 * a - 1) ** 2) ** 0.5
        return BLACK if x > edge + 0.04 else COL if x > edge else None
    enamel(j, 'bell', fl_only(f), nk=12, ds=0.005); enamel(j, 'rim', COL); valves(j, caps=BLACK)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
