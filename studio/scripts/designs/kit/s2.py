from s1 import *
for k in ('sweep',): D.pop(k)

@design
def throat_():
    j = job(); throat(j, HOT); return j.build()

@design
def snake():
    j = job(); edges = [0.0]
    while edges[-1] < COIL_L:
        s = edges[-1]; r = 0.043 + (0.132 - 0.043) * s / COIL_L; edges.append(s + 0.75 * r)
    def g(c):
        n = sum(1 for e in edges if c.s >= e) % 8
        return COL if n < 3 else WHITE if n in (3, 7) else BLACK
    enamel(j, 'coil', g, ds=0.02); enamel(j, ['branch', 'lead'], BLACK); rim(j, BLACK); inside(j, COL); outside(j, BLACK); return j.build()

def seg_d(px, py, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay; t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(px - ax - t * dx, py - ay - t * dy), t

CLEF = []
for i in range(0, 25):                       # the curl: from the head on the left, up over the top and down the right side
    a = math.radians(180 - i * 10); CLEF.append((-0.10 + 0.34 * math.cos(a), 0.12 + 0.34 * math.sin(a) * 1.05))
CLEF += [(0.02, -0.36), (-0.16, -0.50), (-0.40, -0.62)]
def in_clef(u, v):
    if math.hypot(u + 0.33, v - 0.10) < 0.115: return True
    if math.hypot(u - 0.48, v - 0.30) < 0.07 or math.hypot(u - 0.48, v + 0.02) < 0.07: return True
    n = len(CLEF) - 1
    for i in range(n):
        d, t = seg_d(u, v, *CLEF[i], *CLEF[i + 1]); k = (i + t) / n
        w = 0.035 + 0.075 * math.sin(math.pi * min(1.0, k * 1.25)) ** 0.8 if k < 0.8 else 0.035 * (1 - (k - 0.8) / 0.2) + 0.012
        if d < w: return True
    return False

@design
def cover_clef():
    j = job(); cover(j, lambda u, v, rho, a: COL if rho > 0.90 or in_clef(u, v) else WHITE); rim(j, COL); return j.build()

@design
def cover_bar():
    j = job(); cover(j, lambda u, v, rho, a: WHITE if (abs(v) < 0.17 and abs(u) < 0.66) or rho > 0.93 else COL); rim(j, WHITE); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/so_{sys.argv[1]}{i // per}.png')
        print('sheet', i // per, names[i:i + per])
