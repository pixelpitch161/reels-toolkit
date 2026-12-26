"""Snare Drum colour designs: the cherry sparkle shell today is already the fighter pink, so these move the pink round
the drum's real parts (shell, hoops, head, lugs, sticks) with chrome, white, black, maple, brass or navy."""
import sys
from snaredrum import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)
EN = lambda c: Flat(c, emit=True)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def pearl_pink():
    j = job(); shell(j, PEARL); hoops(j, EN(PINK)); return j.build()

@design
def steel_pink_lugs():
    j = job(); shell(j, CHROME); lugs(j, EN(PINK)); return j.build()

@design
def maple_pink():
    j = job()
    shell(j, lambda p: MAPLE if frac(p.h * 9 + 0.25 * math.sin(p.az * 7)) > 0.25 else shade(MAPLE, 0.86), cell=0.025)
    hoops(j, EN(PINK)); return j.build()

@design
def pink_head():
    j = job(); shell(j, CHROME); head(j, PINK, nr=2, na=1); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_pink():
    j = job(); shell(j, BLACK); hoops(j, EN(PINK)); return j.build()

@design
def blackout():
    j = job(); hoops(j, BLACK, spec=0.6); lugs(j, BLACK, rods=shade(BLACK, 1.4), spec=0.6); put(j, BADGE + LEVER, BLACK)
    return j.build()

@design
def gold_hardware():
    j = job(); hoops(j, Flat(GOLD, spec=0.95)); lugs(j, Flat(GOLD, spec=0.95), rods=GOLD); put(j, BADGE + LEVER, GOLD)
    shell(j, lambda p: PINK_D if h01(math.floor(p.az * 40), math.floor(p.h * 14)) > 0.88 else PINK, cell=0.03)
    return j.build()

@design
def brass_black():
    j = job(); shell(j, (240.0, 192.0, 96.0)); head(j, BLACK, nr=2, na=1); hoops(j, EN(PINK)); return j.build()

@design
def rope_drum():
    """An old marching rope drum: navy shell, cream ropes zigzagging between pink hoops."""
    j = job()
    def f(p):
        t = frac(p.az / (2 * math.pi) * 10); y = abs(2 * t - 1)
        return HEADC if abs(p.h - (0.08 + 0.84 * y)) < 0.06 else NAVY
    shell(j, f, cell=0.02); hoops(j, EN(PINK)); return j.build()

@design
def white_pink_navy():
    j = job(); shell(j, WHITE); hoops(j, EN(NAVY)); lugs(j, EN(PINK)); return j.build()

# ------------------------------------------------------------ fades
@design
def pink_to_black():
    j = job(); shell(j, lambda p: mix(BLACK, PINK, smooth(cl(p.h * 1.2 - 0.1))), cell=0.025); return j.build()

@design
def maple_to_pink():
    j = job(); shell(j, lambda p: mix(PINK, MAPLE, smooth(cl(p.h * 1.3 - 0.15))), cell=0.025); hoops(j, BLACK, spec=0.6)
    return j.build()

@design
def sparkle_fade():
    j = job()
    def f(p):
        k = smooth(cl(p.h * 1.3 - 0.15)); fl = h01(math.floor(p.az * 26), math.floor(p.h * 12))
        base = mix(BLACK, PINK, k)
        return mix(base, WHITE, 0.55) if fl > 0.9 else shade(base, 0.7) if fl > 0.7 else base
    shell(j, f, cell=0.025); return j.build()

@design
def pink_spot():
    j = job(); head(j, lambda c: mix(PINK, HEADC, smooth(cl(c.rho * 1.3 - 0.1))), nr=22, na=3); shell(j, BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def racing():
    """Two pink stripes running front to back across the head and down the white shell."""
    j = job()
    def band(x): return abs(abs(x) - 0.2) < 0.09
    head(j, lambda c: PINK if band(c.px) else None, nr=18, na=8)
    shell(j, lambda p: PINK if band(p.sx) and abs(p.az) < 1.5 else WHITE, cell=0.02); hoops(j, BLACK, spec=0.6)
    return j.build()

@design
def bullseye():
    j = job(); head(j, lambda c: PINK if int(c.rho * 7) % 2 == 0 and c.rho < 0.92 else None, nr=21, na=2)
    shell(j, BLACK); return j.build()

@design
def big_star():
    S = star(ro=0.82, ri=0.36)
    j = job(); head(j, lambda c: PINK if inpoly(c.px, c.py, S) else None, nr=26, na=7); shell(j, BLACK); hoops(j, EN(PINK))
    return j.build()

@design
def checker_band():
    j = job()
    def f(p):
        if abs(p.h - 0.5) < 0.17: return BLACK if (math.floor(p.az * 24 / math.pi) + math.floor((p.h - 0.33) / 0.17)) % 2 else WHITE
        return PINK
    shell(j, f, cell=0.02); return j.build()

@design
def flames():
    j = job()
    def f(p):
        t = p.az * 7; tip = 0.35 + 0.35 * abs(math.sin(t)) ** 0.6 + 0.08 * math.sin(t * 2.3)
        if p.h < tip - 0.12: return PINK if p.h > tip - 0.3 or p.h < 0.1 else mix(PINK, (255, 220, 120), 0.0) if False else PINK_L if p.h < 0.25 else PINK
        return BLACK if p.h > tip else PINK_D
    shell(j, f, cell=0.018); return j.build()

@design
def lightning():
    B = [(0.0, 0.9), (0.42, 0.9), (0.14, 0.22), (0.46, 0.22), (-0.32, -0.92), (-0.06, -0.06), (-0.38, -0.06)]
    j = job(); head(j, lambda c: PINK if inpoly(c.px, c.py, B) else None, nr=26, na=7); shell(j, BLACK); return j.build()

@design
def heart():
    j = job()
    def f(c):
        x, y = c.px / 0.62, (c.py + 0.12) / 0.62
        return PINK if (x * x + y * y - 1) ** 3 - x * x * y ** 3 < 0 else None
    head(j, f, nr=26, na=7); shell(j, WHITE); hoops(j, EN(PINK)); return j.build()

@design
def pow_burst():
    """A comic BANG on the head: a pink starburst with a black edge."""
    S = star(n=9, ro=0.92, ri=0.58, rot=0.3); S2 = star(n=9, ro=0.8, ri=0.48, rot=0.3)
    j = job(); head(j, lambda c: PINK if inpoly(c.px, c.py, S2) else BLACK if inpoly(c.px, c.py, S) else None, nr=26, na=7)
    shell(j, BLACK); sticks(j, BLACK, PINK); return j.build()

@design
def zebra():
    j = job()
    def f(p):
        w = math.sin(p.az * 15 + 1.3 * math.sin(p.h * 5 + p.az * 3) + 0.6 * math.sin(p.az * 5))
        return BLACK if w > 0.3 else WHITE
    shell(j, f, cell=0.018); hoops(j, EN(PINK)); sticks(j, PINK, WHITE); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/sn_{names[0]}.png', cols=3)
