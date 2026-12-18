"""Organ designs, second batch and tuned ones."""
from o1 import *
for n in ('diamond', 'wave', 'sunrise'): D.pop(n)
SOOT = (40.0, 36.0, 46.0); SMOKE = (60.0, 54.0, 66.0)

@design
def sugar():
    j = job(); case(j, (236, 230, 222), statues=GOLD, emit=True); pipes(j, lambda P: COL); feet(j, DEEP); clock(j, rim=GOLD); gallery(j, (250, 244, 232))
    return j.build()

@design
def halo():
    def f(P):
        d = math.hypot(P.x, P.y + 0.094) / 0.5
        return None if d > 1 else [WHITE, PALE, PALE, COL, COL, DEEP, DEEP, PLUM][int(d * 8)]
    j = job(); pipes(j, f, ds=0.008); clock(j, face=WHITE)
    return j.build()

@design
def chevrons():
    def f(P):
        v = (top(P) + 0.06 * (1 - mid(P))) / 0.085
        return COL if int(v) % 2 == 0 else None
    j = job(); pipes(j, f, ds=0.006, small=False)
    return j.build()

@design
def ombre():
    R = [PLUM, DEEP, COL, PALE]
    def g(y): return ev(R, (y + 0.73) / 1.35)
    j = job()
    for i in F_CASE + F_STONE: j.face(i, tint(j.m['faces'][i]['rgb'], g(cy(i)), (96, 60, 38) if i in F_CASE else (216, 206, 184)))
    for s in ('shafts', 'legs', 'drums'): j.paint(s, lambda c: en(g(float(c.ax[1])), c), ds=0.02)
    return j.build()

@design
def lipstick():
    def f(P):
        t = top(P)
        if t < 0.10: return COL
        if t < 0.12: return (150, 34, 78)
        if t < 0.16: return GOLD
        return Flat(SOOT, spec=0.6) if P.c.lit < 0.8 else Flat((120, 112, 130), emit=True)
    j = job(); pipes(j, f, ds=0.006, small=False); feet(j, GOLD)
    return j.build()

@design
def counterchange():
    j = job()
    for i in F_CASE:
        x = sum(p[0] for p in j.m['faces'][i]['P']) / 4
        if x > 0.001: j.face(i, tint(j.m['faces'][i]['rgb'], COL))
    j.paint('shafts', lambda c: en(COL, c) if c.ax[0] > 0 else None, ds=0.5); j.paint('drums', lambda c: en(COL, c) if c.ax[0] > 0.1 else None, ds=0.5)
    pipes(j, lambda P: COL if P.x < 0 else None)
    return j.build()

@design
def big_check():
    def f(P):
        return COL if ((P.t > 0.5) + P.bay) % 2 == 0 else WHITE
    j = job(); pipes(j, f, ds=0.01, small=False); feet(j, DEEP)
    return j.build()

@design
def pinstripe():
    j = job(); pipes(j, lambda P: Flat(COL, emit=True) if P.c.lit > 0.8 else None)
    return j.build()

@design
def rose_metal():
    j = job(); pipes(j, lambda P: Flat((236, 110, 156), spec=0.6)); feet(j, (190, 80, 120)); figures(j, GOLD)
    return j.build()

@design
def tuxedo():
    j = job(); case(j, BLACK, statues=SMOKE); pipes(j, lambda P: WHITE); feet(j, COL, mouths=COL); clock(j, face=COL); tubes(j, 'drums', COL)
    gallery(j, (250, 244, 232))
    return j.build()

@design
def rose_feet():
    j = job(); feet(j, COL, mouths=PALE); pipes(j, lambda P: COL if P.t < 0.06 else None, ds=0.01); clock(j, face=PALE)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
