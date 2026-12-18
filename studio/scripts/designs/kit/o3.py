"""Organ designs, the last ones and the culls."""
from o2 import *
for n in ('counterchange', 'pinstripe', 'centre_bay', 'crown', 'velvet', 'candy', 'big_check'): D.pop(n)
CREAM = (250.0, 244.0, 232.0)

def white_case(j):
    for i in F_CASE: j.face(i, (240, 234, 226) if i in F_WOOD else (214, 208, 200), emit=True)

@design
def sugar():
    j = job(); white_case(j); figures(j, GOLD); pipes(j, lambda P: COL); feet(j, DEEP); clock(j, rim=GOLD); gallery(j, CREAM)
    return j.build()

@design
def fairground():
    j = job(); white_case(j); case(j, COL, only=F_CROWN); figures(j, GOLD); tubes(j, 'shafts', GOLD); tubes(j, 'drums', GOLD)
    pipes(j, lambda P: COL if (int(top(P) / 0.045) + P.k) % 2 == 0 else WHITE, ds=0.006); feet(j, DEEP); clock(j, face=PALE, rim=GOLD)
    gallery(j, CREAM); tubes(j, 'legs', COL)
    return j.build()

@design
def cathedral():
    def f(P):
        t = top(P)
        return COL if t < 0.08 else GOLD if t < 0.095 else None
    j = job(); case(j, BLACK, statues=GOLD); tubes(j, 'shafts', GOLD); tubes(j, 'drums', GOLD); panels(j, COL)
    pipes(j, f, ds=0.006, small=False); feet(j, SOOT, mouths=PALE); clock(j, face=PALE, rim=GOLD)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
