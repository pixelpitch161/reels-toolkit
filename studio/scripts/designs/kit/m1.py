"""Marimba designs, first batch."""
from marimba import *
D = {}
def design(f): D[f.__name__] = f; return f
def ev(cols, k):
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))
RUN = [PLUM, DEEP, COL, LILAC, PALE]
ANO = Flat((176, 92, 178), spec=0.9)          # anodised metal, lit by the game as the brass is

# ---------------------------------------------------------------- plain and simple
@design
def bars_():
    j = job(); bars(j, lambda b, t: COL)
    return j.build()

@design
def sharps():
    j = job(); bars(j, lambda b, t: None if b.nat else COL)
    return j.build()

@design
def octaves():
    j = job(); bars(j, lambda b, t: COL if b.nat and b.note == 0 else None)
    return j.build()

@design
def pipes_():
    j = job(); pipes(j, lambda p, c: COL)
    return j.build()

@design
def anodised():
    j = job(); pipes(j, lambda p, c: ANO); caps(j, lambda p: (150, 76, 152))
    return j.build()

@design
def frame_():
    j = job(); rails(j, COL)
    return j.build()

@design
def stand_():
    j = job(); stand(j, COL, emit=True)
    return j.build()

@design
def underglow():
    j = job(); under(j, LILAC)
    return j.build()

# ---------------------------------------------------------------- third tone
@design
def piano():
    j = job(); bars(j, lambda b, t: WHITE if b.nat else BLACK, vary=False); pipes(j, lambda p, c: COL)
    return j.build()

@design
def black_bars():
    j = job(); bars(j, lambda b, t: BLACK, vary=False); pipes(j, lambda p, c: COL); rails(j, (60, 56, 70))
    return j.build()

@design
def silver():
    j = job(); bars(j, lambda b, t: COL); pipes(j, lambda p, c: Flat(NICKEL, spec=0.9)); caps(j, lambda p: (180, 184, 196))
    return j.build()

@design
def white_():
    j = job(); bars(j, lambda b, t: COL); rails(j, WHITE, emit=True); stand(j, (226, 222, 214), emit=True)
    return j.build()

@design
def black_frame():
    j = job(); rails(j, (52, 48, 60)); pipes(j, lambda p, c: COL)
    return j.build()

@design
def neon():
    j = job(); rails(j, INK, emit=True); pipes(j, lambda p, c: Flat(INK, emit=True) if c.s < p.L - 0.03 else Flat(LILAC, emit=True), ds=0.01)
    def f(b, t):
        return Flat(LILAC, emit=True) if t < 0.10 or t > 0.9 else Flat(INK, emit=True)
    bars(j, f, cell=0.012); under(j, INK)
    return j.build()

# ---------------------------------------------------------------- fades
@design
def keys_fade():
    j = job(); bars(j, lambda b, t: ev(RUN, b.k / 60), vary=False)
    return j.build()

@design
def pipes_fade():
    j = job(); pipes(j, lambda p, c: ev(RUN, p.k / 60))
    return j.build()

@design
def glissando():
    j = job(); bars(j, lambda b, t: ev(RUN, b.k / 60), vary=False); pipes(j, lambda p, c: ev(RUN, p.k / 60))
    return j.build()

@design
def wood_to_purple():
    j = job(); bars(j, lambda b, t: ev([WOOD, WOOD, COL, LILAC], b.k / 60))
    return j.build()

@design
def dipped():
    j = job(); pipes(j, lambda p, c: ev([COL, COL, LILAC, BRASS], (p.L - c.s) / 0.22) if p.L - c.s < 0.22 else None, ds=0.012)
    return j.build()

@design
def waterline():
    def f(p, c):
        y = float(c.ax[1])
        return ev([DEEP, COL], (y + 0.3) / 0.3) if y < 0.0 else WHITE if y < 0.014 else None
    j = job(); pipes(j, f, ds=0.012)
    return j.build()

@design
def hanging():
    j = job(); pipes(j, lambda p, c: ev([COL, COL, LILAC, BRASS], c.s / 0.2) if c.s < 0.2 else None, ds=0.012)
    return j.build()

@design
def octave_steps():
    S = [PLUM, DEEP, COL, LILAC, PALE, WHITE]
    j = job(); bars(j, lambda b, t: S[b.oct], vary=False)
    return j.build()

@design
def scale():
    S7 = [PALE, LILAC, (180, 100, 182), COL, (138, 64, 140), DEEP, (88, 36, 92)]
    j = job(); bars(j, lambda b, t: S7[b.note] if b.nat else BLACK, vary=False)
    return j.build()

@design
def struck():
    j = job(); bars(j, lambda b, t: ev([DEEP, COL, PALE, COL, DEEP], t), cell=0.02)
    return j.build()

# ---------------------------------------------------------------- patterns
@design
def alternate():
    j = job(); bars(j, lambda b, t: COL if b.n % 2 == 0 else None)
    return j.build()

@design
def stripe():
    def f(b, t):
        d = abs(t - 0.5) * b.len
        return COL if d < 0.035 else WHITE if d < 0.05 else None
    j = job(); bars(j, f, cell=0.008, vary=False)
    return j.build()

@design
def ends():
    j = job(); bars(j, lambda b, t: COL if min(t, 1 - t) * b.len < 0.05 else None, cell=0.01)
    return j.build()

@design
def checker():
    j = job(); bars(j, lambda b, t: COL if (b.n + (t > 0.5)) % 2 == 0 else WHITE, cell=0.01, vary=False)
    return j.build()

@design
def zigzag():
    def f(b, t):
        if not b.nat: return None
        c = 0.36 if b.n % 2 else 0.64
        return COL if abs(t - c) < 0.16 else None
    j = job(); bars(j, f, cell=0.01)
    return j.build()

@design
def amethyst():
    S = [PALE, LILAC, COL, DEEP, PLUM, COL, LILAC]
    j = job(); bars(j, lambda b, t: S[int(h01(b.k, 1.7) * 7)], vary=False); pipes(j, lambda p, c: S[int(h01(p.k, 9.1) * 7)])
    return j.build()

@design
def candy_pipes():
    j = job(); pipes(j, lambda p, c: COL if p.k % 2 == 0 else WHITE)
    return j.build()

@design
def tipped():
    def f(p, c):
        d = p.L - c.s
        return COL if d < 0.06 else WHITE if d < 0.075 else None
    j = job(); pipes(j, f, ds=0.006)
    return j.build()

@design
def hoops():
    j = job(); pipes(j, lambda p, c: COL if int(c.s / 0.05) % 2 == 0 else None, ds=0.01)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
