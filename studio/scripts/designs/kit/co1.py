"""Cornet colour designs: lacquered brass today with pearl buttons, and a rose pink fighter colour. Seen from the side;
the bell (short, flaring hard at the end) carries most of the colour, the wrap and the three valves the rest."""
import sys
from cornet import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)
EN = lambda c: Flat(c, emit=True)
def front(p): return p.z > BZ
def sy(p): return p.y - BY
FL = 0.55          # where the flare starts to read as a bell

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def rose_bell():
    j = job(); bell(j, lambda p: ROSE if p.t > FL else None); return j.build()

@design
def rose_rim():
    j = job(); bell(j, lambda p: ROSE if p.t > 0.93 else None); put(j, BUTTONS, EN(ROSE)); return j.build()

@design
def rose_wrap():
    """Brass bell and valves, all the tubing in rose."""
    j = job(); tubing(j, ROSE, braces=False); return j.build()

@design
def rose_brass_bell():
    j = job(); horn(j, ROSE, bell_col=lambda p: BRASS if p.t > FL else ROSE, valves=ROSE, caps=BRASS_HI); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def silver_rose():
    j = job(); horn(j, SILVER, bell_col=lambda p: ROSE if p.t > FL else SILVER, valves=SILVER, caps=SILVER); return j.build()

@design
def black_rose():
    j = job(); horn(j, BLACK, bell_col=lambda p: ROSE if p.t > FL else BLACK, valves=BLACK, caps=BLACK, buttons=EN(ROSE)); return j.build()

@design
def cream_rose():
    j = job(); horn(j, CREAM, bell_col=lambda p: ROSE if p.t > 0.9 else CREAM, valves=ROSE, caps=CREAM, buttons=EN(ROSE)); return j.build()

@design
def rose_gold():
    j = job(); horn(j, ROSE, bell_col=lambda p: GOLD if p.t > 0.93 else ROSE, valves=GOLD, caps=GOLD, buttons=EN(PEARL)); return j.build()

@design
def wine_rose():
    j = job(); horn(j, WINE, bell_col=lambda p: ROSE if p.t > FL else WINE, valves=WINE, caps=BRASS_HI, buttons=EN(ROSE)); return j.build()

@design
def navy_rose():
    j = job(); horn(j, NAVY, bell_col=lambda p: ROSE if p.t > 0.9 else BRASS if p.t > FL else NAVY, valves=NAVY, caps=BRASS_HI); return j.build()

# ------------------------------------------------------------ fades
@design
def brass_to_rose():
    j = job(); bell(j, lambda p: mix(BRASS, ROSE, smooth(cl((p.t - 0.4) / 0.55)))); return j.build()

@design
def blush():
    """Rose at the valves fading to pale blush at the rim."""
    j = job(); tubing(j, ROSE); lac(j, CASINGS, ROSE); bell(j, lambda p: mix(ROSE, BLUSH, smooth(cl((p.t - 0.35) / 0.65)))); return j.build()

@design
def black_to_rose():
    j = job(); tubing(j, BLACK); lac(j, CASINGS, BLACK); bell(j, lambda p: mix(BLACK, ROSE, smooth(cl((p.t - 0.25) / 0.7)))); return j.build()

@design
def sunset():
    """Brass at the mouthpiece warming through rose to deep wine at the rim."""
    j = job()
    tubing(j, lambda c: mix(BRASS, ROSE, cl((c[0] - TX0) / (TX1 - TX0)) * 0.6))
    bell(j, lambda p: ramp([(0.0, mix(BRASS, ROSE, 0.6)), (0.6, ROSE), (1.0, WINE)], cl(p.t))); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def candy_stripe():
    """A rose and white stripe spiralling down the bell like a candy cane."""
    j = job()
    bell(j, lambda p: (ROSE if frac(p.t * 7 + p.a / (2 * math.pi) * 2) < 0.5 else WHITE) if p.t > 0.2 else None, cell=0.01)
    return j.build()

@design
def checker_rim():
    j = job()
    def f(p):
        if p.t < 0.86: return ROSE
        return WHITE if (math.floor(p.a * 8 / math.pi) + math.floor((p.t - 0.86) / 0.045)) % 2 else BLACK
    horn(j, ROSE, bell_col=f, valves=ROSE, caps=SILVER); return j.build()

@design
def polka():
    j = job()
    def f(p):
        if p.t < FL: return None
        u, v = p.t * 26, p.a * 2.2
        du, dv = frac(u) - 0.5, frac(v + 0.5 * (math.floor(u) % 2)) - 0.5
        return WHITE if du * du + dv * dv < 0.09 else ROSE
    bell(j, f, cell=0.008); return j.build()

@design
def sparkle():
    j = job()
    def f(p):
        k = h01(math.floor(p.a * 16), math.floor(p.t * 70))
        return WHITE if k > 0.95 else ROSE_L if k > 0.85 else ROSE
    horn(j, ROSE, valves=ROSE); bell(j, f, cell=0.01); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/co_{names[0]}.png', cols=3)
