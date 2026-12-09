"""Drums designs, final touches."""
from k2 import *

@design
def spiral():
    j = job(); dot(j)
    wrap(j, lambda c, h: COL if (c.th / TAU * 6 + c.s / (c.r * TAU) * 6) % 1 < 0.5 else H_CREAM, nk=8, ds=0.01)
    def g(c):
        r = cr(c)
        if r > EDGE: return COL
        return COL if (c.ang / TAU * 2 + r * 2.6) % 1 < 0.5 else H_CREAM
    bass_head(j, g, nr=30, na=9)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=4))
