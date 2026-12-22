"""Octobass colour designs. Its fighter colour is its own brown wood, so the designs keep that brown and play it against
a new tone: black, cream, amber, gold or oxblood. The carved body is the big canvas; the neck, levers and pedals carry trim."""
import sys
from octobass import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def deep_brown():
    """One even coat of its brown, polished, with the shading kept."""
    j = job(); body(j, lambda p: BROWN, sides=BROWN_D); fit(j, head=BROWN); return j.build()

@design
def cream_binding():
    """Its brown with a cream binding round the edge of the top."""
    j = job(); body(j, lambda p: CREAM if p.e < 0.09 else BROWN, cell=0.01); return j.build()

@design
def black_board():
    """Brown body with black neck, scroll and base, and black pedals."""
    j = job(); body(j, lambda p: BROWN, sides=BROWN_D); fit(j, head=BLACK, base=BLACK, gold=BLACK, levers=BLACK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def ebony_gold():
    """Black lacquer body and neck, brown centre panel, gold levers."""
    j = job(); body(j, lambda p: BROWN if p.e > 0.55 and p.v < 0.85 else BLACK, sides=BLACK, cell=0.014); fit(j, head=BLACK, gold=GOLD, levers=GOLD); return j.build()

@design
def cream_top():
    """A cream top over brown ribs and back, like an old cabinet."""
    j = job(); body(j, lambda p: CREAM, sides=BROWN); fit(j, head=BROWN, darks=BROWN_D); return j.build()

@design
def oxblood():
    """Oxblood red body with its brown neck and edges."""
    j = job(); body(j, lambda p: BROWN if p.e < 0.1 else OXBLOOD, sides=BROWN, cell=0.014); return j.build()

@design
def two_tone():
    """Split down the middle: brown on the left, black on the right."""
    j = job(); body(j, lambda p: BROWN if p.u < 0 else BLACK, sides='f', cell=0.014); fit(j, head=BLACK); return j.build()

# ------------------------------------------------------------ fades
@design
def amber_burst():
    """A sunburst: bright amber in the middle darkening to its brown at the edges."""
    j = job(); body(j, lambda p: ramp([(0, BROWN_D), (0.25, BROWN), (0.7, AMBER), (1, HONEY)], cl(p.e * 1.1)), cell=0.014); return j.build()

@design
def tobacco_burst():
    """Its brown in the middle, burning to black at the edges."""
    j = job(); body(j, lambda p: mix(BLACK, BROWN, smooth(cl(p.e * 2.2 - 0.1))), sides=BLACK, cell=0.014); fit(j, head=BLACK); return j.build()

@design
def smoke():
    """Brown at the shoulders sinking into black at the base."""
    j = job(); body(j, lambda p: mix(BLACK, BROWN, smooth(cl(p.v * 1.4 - 0.1))), sides='f', cell=0.014); fit(j, base=BLACK); return j.build()

@design
def honey_rise():
    """Dark brown at the base rising to honey at the shoulders and up the neck."""
    j = job(); body(j, lambda p: ramp([(0, BROWN_D), (0.5, BROWN), (1, HONEY)], p.v), sides='f', cell=0.014); fit(j, head=HONEY); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def flame_maple():
    """Flamed maple: rippling light and dark stripes across the brown top."""
    j = job()
    def f(p):
        k = math.sin(p.y * 70 + 3 * math.sin(p.x * 9)) * 0.5 + 0.5
        return mix(BROWN, AMBER, 0.7 * k)
    body(j, f, cell=0.01); return j.build()

@design
def racing_stripe():
    """Twin cream and black stripes down the brown top, either side of the strings."""
    j = job(); body(j, lambda p: CREAM if 0.22 < abs(p.u) < 0.36 else BLACK if 0.36 <= abs(p.u) < 0.44 else BROWN, cell=0.01); fit(j, head=BLACK); return j.build()

@design
def harlequin():
    """Brown and black harlequin diamonds over the top."""
    j = job()
    def f(p):
        a = p.u * 2.2 + p.v * 5; b = p.u * 2.2 - p.v * 5
        return BROWN if (math.floor(a) + math.floor(b)) % 2 == 0 else BLACK
    body(j, f, sides=BLACK, cell=0.012); fit(j, head=BLACK); return j.build()

@design
def gold_pinstripe():
    """Black body with a thin gold pinstripe tracing its outline."""
    j = job(); body(j, lambda p: GOLD if 0.1 < p.e < 0.16 else BROWN if p.e > 0.16 else BLACK, sides=BLACK, cell=0.008); fit(j, head=BLACK, gold=GOLD); return j.build()

@design
def growth_rings():
    """Tree growth rings spreading from the bottom of the top, brown on brown."""
    j = job()
    def f(p):
        r = math.hypot(p.u * 0.6, p.v + 0.15) * 9
        return BROWN_D if frac(r) < 0.28 else BROWN
    body(j, f, cell=0.01); return j.build()

@design
def checker_band():
    """A black and cream checker band across the lower bout."""
    j = job()
    def f(p):
        if not 0.16 < p.v < 0.26: return BROWN
        return CREAM if (math.floor(p.u * 7) + math.floor(p.v * 70)) % 2 == 0 else BLACK
    body(j, f, cell=0.008); return j.build()

@design
def stage_lights():
    """Black body with glowing amber spots like stage lights on a giant."""
    j = job()
    def f(p):
        for cx, cy in ((-0.5, 0.3), (0.5, 0.3), (0.0, 0.62)):
            if math.hypot(p.u - cx, (p.v - cy) * 3) < 0.28: return glow(mix(HONEY, AMBER, math.hypot(p.u - cx, (p.v - cy) * 3) / 0.28))
        return BROWN if p.e < 0.06 else BLACK
    body(j, f, sides=BROWN, cell=0.01); fit(j, head=BROWN); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/oc_{names[0]}.png', cols=4)
