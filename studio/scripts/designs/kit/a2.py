"""Accordion designs, second pass: culls, fixes and more keyboard ideas."""
from a1 import *
for k in ('diamonds', 'striped_bellows', 'polka', 'equaliser'): D.pop(k)
RUNS = [(0, 4), (4, 7), (7, 11), (11, 14), (14, 18), (18, 21), (21, 24)]     # white keys between gaps in the black keys
CS = {4, 11, 18, 21}                                                        # the first key under each pair of black keys

@design
def pink_cs():
    j = job(); keys(j, lambda p: COL if p.i in CS else None)
    return j.build()

@design
def trimset():
    j = job(); trim(j, COL); j.face(STRIP, DARK)
    for fs in SWITCH: j.face(fs, COL)
    sharps(j, lambda k, Y: COL)
    return j.build()

@design
def white():
    j = job(); body(j, WHITE); bellows(j); keys(j, lambda p: None); sharps(j, lambda k, Y: COL); trim(j, DARK)
    return j.build()

@design
def gold():
    j = job(); bellows(j); sharps(j, lambda k, Y: COL)
    j.paint(['bars'], lambda c: Flat(GOLD, spec=0.9)); j.face(STRIP, GOLD, spec=0.8); j.face(SLATS, GOLD)
    for fs in SWITCH: j.face(fs, (150, 112, 40))
    G = Flat(GOLD, spec=0.8)
    box(j, [T_KEYS], lambda c: G if (0.715 < c.y < 0.75 or -0.69 < c.y < -0.655) else None, 0.012)
    box(j, [T_TOP, B_TOP, T_BOT, B_BOT], lambda c: G if min(c.a, 1 - c.a) < 0.10 or min(c.b, 1 - c.b) < 0.06 else None, 0.02)
    return j.build()

@design
def neon():
    j = job(); G = shown(COL)
    keys(j, lambda p: G if p.fr < 0.18 or p.u < 0.04 else shown((20, 18, 26)), cell=0.007)
    sharps(j, lambda k, Y: (44, 20, 44))
    j.paint(['bars'], lambda c: G)
    for d in DOTS: j.face(d, COL, emit=True)
    folds(j, lambda k, near: (16, 14, 20))
    box(j, [T_TOP, B_TOP], lambda c: G if min(c.a, 1 - c.a) < 0.05 or min(c.b, 1 - c.b) < 0.05 else None, 0.012)
    j.face(SLATS, COL, emit=True)
    return j.build()

@design
def octave_steps():
    T = [K_WHITE, (255, 214, 246), PALE, mix(PALE, COL, 0.5), COL, DEEP, DARK]
    j = job(); keys(j, lambda p: T[GROUP[p.i]])
    return j.build()

@design
def underglow():
    j = job(); keys(j, lambda p: ev([K_WHITE, K_WHITE, PALE, COL, COL], (p.u - 0.05) / 0.5)); sharps(j, lambda k, Y: PLUM)
    return j.build()

@design
def crossfade():
    j = job(); keys(j, lambda p: ev([K_WHITE, PALE, COL, DEEP], p.i / (NKEYS - 1))); sharps(j, lambda k, Y: ev([DEEP, COL, PALE, WHITE], k / 16))
    return j.build()

@design
def candy():
    j = job(); keys(j, lambda p: COL if p.i % 2 == 0 else None)
    folds(j, lambda k, near: (COL if (k // 2) % 2 == 0 else WHITE) if near else DARK)
    return j.build()

@design
def zigzag():
    j = job()
    def f(p):
        t = abs(((p.Y * NKEYS / 4) % 1) * 2 - 1); c = 0.07 + 0.25 * t
        return COL if abs(p.u - c) < 0.055 else None
    keys(j, f, cell=0.005)
    return j.build()

@design
def sawtooth():
    j = job()
    def f(p):
        t = abs(((p.Y * NKEYS / 2) % 1) * 2 - 1); c = 0.10 + 0.24 * t
        return COL if p.u < c else WHITE if p.u < c + 0.035 else None
    keys(j, f, cell=0.005); sharps(j, lambda k, Y: PLUM)
    return j.build()

@design
def levels():
    j = job()
    L = [0.22 + 0.10 * math.sin(i * 0.9) + 0.07 * math.sin(i * 2.3 + 1) + 0.05 * math.sin(i * 0.37 + 2) for i in range(NKEYS)]
    def f(p):
        l = max(0.07, min(0.40, L[p.i])); seg = int(p.u / 0.07)
        if p.u < l and p.u % 0.07 > 0.016 and p.fr > 0.2: return ev([PALE, COL, DEEP, DARK], seg / 5)
        return INK
    keys(j, f, cell=0.004, sep=1.0); sharps(j, lambda k, Y: (58, 26, 60))
    return j.build()

@design
def dots():
    j = job(); body(j, COL); bellows(j, DEEP, DARK)
    keys(j, lambda p: COL if math.hypot((p.fr - 0.57) * KW, (p.u - 0.12) * 0.5) < 0.018 else None, cell=0.004)
    return j.build()

@design
def pearl():
    j = job()
    def f(c):
        u, v = (c.y, c.z) if abs(c.n[0]) > 0.5 else (c.x, c.z) if abs(c.n[1]) > 0.5 else (c.x, c.y)
        k = 0.55 * vnoise(u * 0.5, v, 0.05) + 0.45 * vnoise(u * 0.5 + 3, v + 7, 0.022)
        return ev([COL, COL, mix(COL, PALE, 0.55), PALE], (k - 0.3) / 0.45)
    box(j, TREBLE + BASS, f, 0.012); bellows(j, DEEP, DARK); j.face(STRIP, DEEP)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
