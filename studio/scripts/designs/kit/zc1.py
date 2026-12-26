"""Sub-contrabass Sax colour designs. Its fighter colour is its own black lacquer, so the designs bring back the brass a real
one is made of (and silver, white, copper) and keep black as the fighter's tone. Its attacks: 26 hertz, 13 metres, a world
record sash and 164 years."""
import sys
from subcontra import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def brass_body():
    """Bare brass, as a real one is made, with black keys and black rings."""
    j = job(); sax(j, body=BRASS, bands=BLACK, keys=BLACK, rods=BLACK, bell=BRASS_HI); return j.build()

@design
def brass_bell():
    """Black lacquer with the whole bell in brass, outside and in."""
    j = job(); tube(j, lambda p: BRASS if p.bell > 0.05 else None, cell=0.014); return j.build()

@design
def brass_keys_black_bands():
    """Black lacquer body with black rings, so only the brass keys and bell shine."""
    j = job(); sax(j, bands=BLACK, rods=BLACK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def silver_black():
    j = job(); sax(j, body=SILVER, bands=BLACK, keys=BLACK, rods=BLACK, bell=BLACK); return j.build()

@design
def white_black():
    j = job(); sax(j, body=WHITE, bands=BLACK, keys=BLACK, rods=BLACK, bell=GRAPH, stand=BLACK); return j.build()

@design
def black_chrome():
    """Black lacquer with silver keys, rings and bell."""
    j = job(); sax(j, bands=SILVER, keys=SILVER, rods=SILVER, bell=SILVER, mouth=SILVER); return j.build()

@design
def black_copper():
    j = job(); sax(j, bands=COPPER, keys=COPPER, rods=COPPER, bell=COPPER); return j.build()

@design
def split():
    """The long left tube in brass, the bell tube in black."""
    j = job(); tube(j, lambda p: BRASS if p.x < -0.02 and p.bell == 0 else GRAPH, cell=0.014); sax(j, keys=BRASS); return j.build()

# ------------------------------------------------------------ fades
@design
def brass_to_black():
    """Brass at the foot fading up into black lacquer."""
    j = job(); tube(j, lambda p: mix(BRASS, GRAPH, smooth(cl(p.h * 1.5 - 0.2))), cell=0.014); return j.build()

@design
def black_to_brass():
    """Black at the foot rising into brass at the top and the bell."""
    j = job(); tube(j, lambda p: mix(GRAPH, BRASS, smooth(cl(p.h * 1.6 - 0.45))), cell=0.014); return j.build()

@design
def lacquer_flood():
    """Black lacquer pouring down over a brass horn in drips, for its lacquer flood."""
    j = job()
    def f(p):
        drip = 0.55 - 0.25 * (0.5 + 0.5 * math.sin(p.x * 47 + 1.3)) * (0.5 + 0.5 * math.sin(p.x * 13))
        return GRAPH if p.h > drip else BRASS
    tube(j, f, cell=0.008); sax(j, bands=BLACK); return j.build()

@design
def graphite():
    """Graphite grey brightening to silver up the bell."""
    j = job(); tube(j, lambda p: mix(GRAPH_L, SILVER, smooth(p.bell)) if p.bell > 0 else mix(GRAPH, GRAPH_L, p.h), cell=0.014); sax(j, keys=SILVER, bands=SILVER, bell=SILVER)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def sash():
    """A gold world-record sash slanting across the black body."""
    j = job(); tube(j, lambda p: (BRASS_HI if abs((p.y - 0.1) + 0.9 * p.x) > 0.075 else CREAM) if abs((p.y - 0.1) + 0.9 * p.x) < 0.12 else None, cell=0.008)
    return j.build()

@design
def tape_measure():
    """Gold metre marks climbing the black tube, for its 13 metres."""
    j = job()
    def f(p):
        k = frac(p.h * 13)
        return BRASS_HI if k < 0.08 else (BRASS if k < 0.14 and frac(p.h * 13 * 5) < 0.3 else None)
    tube(j, f, cell=0.008); return j.build()

@design
def pinstripes():
    """Brass body with thin black pinstripes running up it."""
    j = job(); tube(j, lambda p: GRAPH if frac(p.x * 20) < 0.3 else BRASS, cell=0.008); sax(j, bands=BLACK, keys=BLACK, rods=BLACK); return j.build()

@design
def blueprint():
    """A blueprint grid in white lines over a navy and black horn."""
    j = job()
    def f(p):
        return WHITE if frac(p.x * 12) < 0.12 or frac(p.y * 12) < 0.12 else NAVY
    tube(j, f, cell=0.01); sax(j, keys=WHITE, bands=GRAPH, rods=GRAPH, bell=NAVY); return j.build()

@design
def gold_flake():
    j = job()
    def f(p):
        k = h01(math.floor(p.x * 70), math.floor(p.y * 70))
        return BRASS_HI if k > 0.9 else GRAPH_L if k > 0.75 else GRAPH
    tube(j, f, cell=0.012); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/zc_{names[0]}.png', cols=4)
