"""Acoustic colour designs. Its tan fighter colour sits close to its own spruce top, so the designs pair the tan with black,
cream, cherry, navy and its mahogany, on the big flat top, the rims, the pickguard and the rosette."""
import sys
from acoustic import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def blonde():
    """Tan all over, top, rims and neck, with a cream binding."""
    j = job(); body(j, lambda p: CREAM if p.e < 0.02 else TAN, cell=0.01); trim(j, sides=TAN, back=TAN_D, neck=TAN); return j.build()

@design
def tan_guard():
    """Its spruce and mahogany with a tan pickguard and tan rosette."""
    j = job(); trim(j, guard=TAN, rose=TAN, rose_in=BLACK); return j.build()

@design
def tan_top_black_trim():
    """A tan top with black rims, guard, head and bridge."""
    j = job(); body(j, lambda p: TAN); trim(j, sides=BLACK, back=BLACK, neck=BLACK, guard=BLACK, bridge=BLACK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_tan():
    """A black top with tan binding, a tan rosette and tan rims."""
    j = job(); body(j, lambda p: TAN if p.e < 0.022 else BLACK, cell=0.01); trim(j, sides=TAN, back=TAN_D, guard=TAN_D, rose=TAN, neck=TAN); return j.build()

@design
def white_tan():
    j = job(); body(j, lambda p: TAN if p.e < 0.022 else WHITE, cell=0.01); trim(j, sides=TAN, back=TAN, neck=TAN, guard=TAN, rose=TAN); return j.build()

@design
def cherry_tan():
    """A tan top over cherry red rims and neck."""
    j = job(); body(j, lambda p: CREAM if p.e < 0.018 else TAN, cell=0.01); trim(j, sides=CHERRY, back=CHERRY, neck=CHERRY, guard=CHERRY); return j.build()

@design
def navy_tan():
    j = job(); body(j, lambda p: TAN); trim(j, sides=NAVY, back=NAVY, neck=NAVY, guard=NAVY, rose=CREAM, rose_in=NAVY); return j.build()

# ------------------------------------------------------------ fades
@design
def tobacco_burst():
    """Tan in the middle burning to dark brown at the edge."""
    j = job(); body(j, lambda p: ramp([(0, BLACK), (0.04, TORT), (0.11, TAN_D), (0.2, TAN)], p.e), cell=0.01); trim(j, guard=BLACK); return j.build()

@design
def cherry_burst():
    """Tan in the middle, cherry red, then black at the edge."""
    j = job(); body(j, lambda p: ramp([(0, BLACK), (0.04, CHERRY), (0.13, AMBER), (0.22, TAN)], p.e), cell=0.01); trim(j, sides=CHERRY, back=CHERRY, guard=BLACK); return j.build()

@design
def honey_glow():
    """Tan around a bright amber glow at the soundhole."""
    j = job(); body(j, lambda p: mix(AMBER, TAN, smooth(cl((p.r - 0.12) / 0.4))), cell=0.01); return j.build()

@design
def tan_to_black():
    """Tan at the neck end fading to black at the bottom."""
    j = job(); body(j, lambda p: mix(BLACK, TAN, smooth(cl(p.v * 1.5 - 0.15))), cell=0.01); trim(j, sides=BLACK, back=BLACK, guard=BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def flame_top():
    """Flamed maple: rippling tan stripes across the top."""
    j = job(); body(j, lambda p: mix(TAN_D, SPRUCE, 0.5 + 0.5 * math.sin(p.y * 80 + 3 * math.sin(p.x * 11))), cell=0.008); return j.build()

@design
def sound_rings():
    """Rings rippling out from the soundhole, tan on spruce, for its big strum."""
    j = job(); body(j, lambda p: TAN_D if frac((p.r - 0.12) * 14) < 0.3 and p.r > 0.13 else SPRUCE, cell=0.008); trim(j, rose=TAN_D); return j.build()

@design
def sunrays():
    """Tan and cream rays fanning out from the soundhole."""
    j = job(); body(j, lambda p: TAN if frac(p.a / (2 * math.pi) * 24) < 0.5 else CREAM, cell=0.008); trim(j, rose=BLACK, rose_in=TAN); return j.build()

@design
def big_rosette():
    """A wide black and tan mosaic rosette round the soundhole."""
    j = job()
    def f(p):
        if 0.13 < p.r < 0.2:
            return BLACK if (math.floor(p.a / (2 * math.pi) * 28) + math.floor((p.r - 0.13) / 0.023)) % 2 == 0 else TAN
        return None
    body(j, f, cell=0.006); trim(j, rose=CREAM); return j.build()

@design
def pinstripe():
    """A tan top with a black pinstripe set in from the edge."""
    j = job(); body(j, lambda p: BLACK if 0.035 < p.e < 0.05 else TAN, cell=0.007); trim(j, guard=BLACK); return j.build()

@design
def tuxedo():
    """Black lower bout, tan upper bout, split at the waist."""
    j = job(); body(j, lambda p: BLACK if p.y < -0.62 else CREAM if p.y < -0.6 else TAN, cell=0.008); trim(j, sides=BLACK, guard=BLACK, bridge=CREAM); return j.build()

@design
def checker_edge():
    """A black and cream checker binding round a tan top."""
    j = job()
    def f(p):
        if p.e > 0.035: return TAN
        return BLACK if (math.floor(p.x * 40) + math.floor(p.y * 40)) % 2 == 0 else CREAM
    body(j, f, cell=0.006); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ac_{names[0]}.png', cols=4)
