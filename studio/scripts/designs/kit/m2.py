"""Marimba designs, second pass: culls, fixes and additions."""
from m1 import *
for k in ('wood_to_purple', 'zigzag'): D.pop(k)
def rowk(j):
    """Each pipe's place in its own row (front row under the naturals, back row under the sharps)."""
    out = {}; n = [0, 0]
    for p in j.pipes: out[p.id] = n[p.front]; n[p.front] += 1
    return out

@design
def stripe():
    j = job(); bars(j, lambda b, t: COL if abs(t - 0.5) * b.len < 0.05 else None, cell=0.01)
    return j.build()

@design
def candy_pipes():
    j = job(); R = rowk(j); pipes(j, lambda p, c: COL if R[p.id] % 2 == 0 else WHITE)
    return j.build()

@design
def curtain():
    j = job(); R = rowk(j)
    pipes(j, lambda p, c: None if p.L - c.s < 0.035 else (COL if R[p.id] % 2 == 0 else DEEP), ds=0.01); rails(j, (52, 48, 60))
    return j.build()

@design
def purple_keys():
    j = job(); bars(j, lambda b, t: PALE if b.nat else DEEP, vary=False)
    return j.build()

@design
def black_gold():
    j = job(); bars(j, lambda b, t: BLACK if b.nat else COL, vary=False); rails(j, (52, 48, 60))
    return j.build()

@design
def crossfade():
    j = job(); bars(j, lambda b, t: ev(RUN, 1 - b.k / 60), vary=False); pipes(j, lambda p, c: ev(RUN, p.k / 60))
    return j.build()

@design
def frost():
    j = job(); pipes(j, lambda p, c: ev([WHITE, PALE, LILAC, COL], (c.s / max(p.L, 0.2)) ** 0.8), ds=0.012); bars(j, lambda b, t: COL)
    rails(j, WHITE, emit=True)
    return j.build()

@design
def banded():
    j = job()
    def f(c):
        if abs(c.n[1]) > 0.5: return Flat(shade(COL, 0.8), emit=True)
        sh = 1.0 if c.n[2] > 0.5 else 0.72
        return Flat(shade(WHITE if 0.285 < c.y < 0.305 else COL, sh), emit=True)
    j.paint_quads(F_RAIL, f, cell=0.008)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
