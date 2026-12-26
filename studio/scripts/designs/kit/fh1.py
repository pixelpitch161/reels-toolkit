"""Flugelhorn colour designs: lacquered brass today and a soft sage green fighter colour. Seen from the side; the long
widening bell carries most of the colour, the oval loop and the three valves the rest."""
import sys
from flugelhorn import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)
def vn(x, y):
    """Smooth value noise 0..1."""
    xi, yi = math.floor(x), math.floor(y); xf, yf = x - xi, y - yi
    u, v = xf * xf * (3 - 2 * xf), yf * yf * (3 - 2 * yf)
    a, b, c, d = h01(xi, yi), h01(xi + 1, yi), h01(xi, yi + 1), h01(xi + 1, yi + 1)
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
EN = lambda c: Flat(c, emit=True)
def front(p): return p.z > BZ
def sy(p): return p.y - BY

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def sage_bell():
    j = job(); bell(j, lambda p: SAGE if p.t > 0.42 else None); return j.build()

@design
def sage_rim():
    j = job(); bell(j, lambda p: SAGE if p.t > 0.92 else None); put(j, BUTTONS, EN(SAGE)); return j.build()

@design
def sage_loop():
    """Brass bell and valves, the long oval loop and leadpipe in sage."""
    j = job(); tubing(j, SAGE, braces=False); return j.build()

@design
def sage_brass_bell():
    j = job(); horn(j, SAGE, bell_col=lambda p: BRASS if p.t > 0.42 else SAGE, valves=SAGE, caps=BRASS_HI); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def rose_bell():
    """A rose-brass (copper) bell, as many real flugelhorns have, on a sage horn."""
    j = job(); horn(j, SAGE, bell_col=lambda p: COPPER if p.t > 0.42 else SAGE, valves=SAGE, caps=BRASS_HI); return j.build()

@design
def forest_brass():
    j = job(); horn(j, FOREST, bell_col=lambda p: BRASS if p.t > 0.9 else SAGE if p.t > 0.42 else FOREST, valves=FOREST, caps=BRASS_HI)
    return j.build()

@design
def black_sage():
    j = job(); horn(j, BLACK, bell_col=lambda p: SAGE if p.t > 0.42 else BLACK, valves=BLACK, caps=BLACK, buttons=EN(SAGE)); return j.build()

@design
def silver_sage():
    j = job(); horn(j, SILVER, bell_col=lambda p: SAGE if p.t > 0.42 else SILVER, valves=SILVER, caps=SILVER); return j.build()

@design
def sage_gold():
    j = job(); horn(j, SAGE, bell_col=lambda p: GOLD if p.t > 0.93 else SAGE, valves=GOLD, caps=GOLD, buttons=EN(GOLD)); return j.build()

@design
def cream_sage():
    j = job(); horn(j, CREAM, bell_col=lambda p: SAGE_D if p.t > 0.92 else CREAM, valves=SAGE, caps=CREAM, buttons=EN(SAGE)); return j.build()

# ------------------------------------------------------------ fades
@design
def brass_to_sage():
    j = job(); bell(j, lambda p: mix(BRASS, SAGE, smooth(cl((p.t - 0.35) / 0.55)))); return j.build()

@design
def forest_to_mint():
    j = job()
    tubing(j, lambda c: mix(FOREST, SAGE_D, cl((c[0] - TX0) / (TX1 - TX0)))); lac(j, CASINGS, FOREST)
    bell(j, lambda p: mix(SAGE_D, MINT, smooth(cl((p.t - 0.3) / 0.7)))); return j.build()

@design
def black_to_sage():
    j = job(); tubing(j, BLACK); lac(j, CASINGS, BLACK)
    bell(j, lambda p: mix(BLACK, SAGE, smooth(cl((p.t - 0.25) / 0.7)))); return j.build()

@design
def verdigris():
    """Brass gone green: a sage patina creeping over the horn, thickest low down and at the rim."""
    j = job()
    def pat(x, y, z, t):
        k = vn(x * 9, y * 9 + z * 5) * 0.7 + vn(x * 23, y * 23) * 0.3 + (0.25 - y) * 0.5 + 0.05 * t
        return SAGE if k > 0.7 else SAGE_D if k > 0.66 else None
    bell(j, lambda p: pat(p.x, p.y, p.z, p.t), cell=0.012)
    lac(j, TUBING + CASINGS, lambda c: pat(c[0], c[1], c[2], 0.0) or BRASS); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def bands():
    j = job(); bell(j, lambda p: SAGE if frac(p.t * 8) < 0.45 and p.t > 0.3 else None); return j.build()

@design
def checker_rim():
    j = job()
    def f(p):
        if p.t < 0.88: return SAGE
        return WHITE if (math.floor(p.a * 8 / math.pi) + math.floor((p.t - 0.88) / 0.04)) % 2 else BLACK
    horn(j, SAGE, bell_col=f, valves=SAGE, caps=SILVER); return j.build()

@design
def camo():
    j = job()
    def cam(x, y, z):
        k = vn(x * 7 + 3, y * 7 + z * 4); k2 = vn(x * 11, y * 11 + 7)
        return FOREST if k > 0.62 else (120.0, 112.0, 70.0) if k2 > 0.6 else SAGE if k > 0.38 else SAGE_D
    bell(j, lambda p: cam(p.x, p.y, p.z), cell=0.012); lac(j, TUBING + CASINGS, lambda c: cam(*c)); lac(j, CAPS, BLACK)
    return j.build()

@design
def flames():
    j = job()
    def f(p):
        tip = 0.72 + 0.16 * abs(math.sin(p.a * 2.5)) ** 0.6 + 0.03 * math.sin(p.a * 7)
        return SAGE if p.t > tip else MINT if p.t > tip - 0.025 else BLACK
    horn(j, BLACK, bell_col=lambda p: None, valves=BLACK, caps=BRASS_HI); bell(j, f, cell=0.01); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/fh_{names[0]}.png', cols=3)
