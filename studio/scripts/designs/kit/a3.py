"""Accordion designs, final touches."""
from a2 import *
D.pop('pearl')

@design
def bubblegum():
    j = job(); body(j, WHITE); bellows(j); keys(j, lambda p: COL); sharps(j, lambda k, Y: WHITE); trim(j, DARK)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
