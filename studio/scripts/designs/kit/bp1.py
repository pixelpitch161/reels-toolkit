"""Bagpipes colour designs. The pipes' own look is a dark navy and green tartan bag with black wood drones and silver
mounts; the fighter's green goes into tartans, covers, drones and decals, with black, white, ivory, grey or gold."""
import sys
from bagpipes import *
D = {}
def design(f): D[f.__name__] = f; return f

def sm(k): return smooth(min(1.0, max(0.0, k)))

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def green_cover():
    j = job(); bag(j, lambda b: GREEN, cell=0.05)
    return j.build()

@design
def bright_watch():
    """Today's tartan with its greens turned up to the fighter's green."""
    st = sett([(NAVY, 0.020), (BLACK, 0.006), (NAVY, 0.006), (BLACK, 0.006), (NAVY, 0.006), (BLACK, 0.020), (GREEN, 0.040), (BLACK, 0.008)])
    j = job(); bag(j, tartan(st, 1.35), cell=0.009)
    return j.build()

@design
def green_drones():
    j = job(); along(j, WOODS, lambda k: shade(GREEN, 0.8))
    return j.build()

@design
def green_mounts():
    j = job(); drones(j, mounts=GREEN, tops=GREEN_D); j.face(SOLE, GREEN); j.face(MOUTH, GREEN)
    return j.build()

@design
def buffalo():
    j = job(); bag(j, lambda b: (lambda a, c: GREEN if a and c else BLACK if not a and not c else GREEN_D)(math.floor(b.s / 0.10) % 2 == 0, math.floor(b.h / 0.10) % 2 == 0), cell=0.012)
    return j.build()

# ------------------------------------------------------------ tartans
@design
def clan_green():
    st = sett([(GREEN, 0.040), (BLACK, 0.010), (NAVY, 0.018), (BLACK, 0.010), (WHITE, 0.004), (BLACK, 0.010), (GREEN, 0.010)])
    j = job(); bag(j, tartan(st, 1.35), cell=0.009)
    return j.build()

@design
def dress():
    st = sett([(WHITE, 0.034), (BLACK, 0.008), (GREEN, 0.026), (BLACK, 0.008), (WHITE, 0.006), (BLACK, 0.008)])
    j = job(); bag(j, tartan(st, 1.35), cell=0.009)
    return j.build()

@design
def hunting():
    st = sett([(GREEN_D, 0.040), (BROWN, 0.016), (GREEN_D, 0.008), (BLACK, 0.014), (GREEN, 0.004), (BLACK, 0.014)])
    j = job(); bag(j, tartan(st, 1.35), cell=0.009)
    return j.build()

@design
def granite():
    st = sett([(GREY, 0.036), (BLACK, 0.010), (GREY, 0.006), (BLACK, 0.010), (GREEN, 0.012), (WHITE, 0.004)])
    j = job(); bag(j, tartan(st, 1.35), cell=0.009)
    return j.build()

# ------------------------------------------------------------ third tone
@design
def ivory_mounts():
    j = job(); bag(j, lambda b: IVORY if abs(b.h + 0.02) < 0.012 else GREEN, cell=0.010); drones(j, mounts=IVORY, spec=0.3); j.face(TASSELS, IVORY); j.face(SOLE, IVORY); j.face(MOUTH, IVORY)
    return j.build()

@design
def gilded():
    j = job(); bag(j, lambda b: GOLD if abs(b.h + 0.02) < 0.012 else GREEN_D, cell=0.010)
    drones(j, mounts=GOLD, spec=0.9); j.face(TASSELS, GOLD); j.face(SOLE, GOLD, spec=0.9)
    return j.build()

@design
def leather():
    j = job(); bag(j, lambda b: GREEN if abs(b.h + 0.02) < 0.010 else BLACK, cell=0.010)
    drones(j, mounts=SILVER); j.face(TASSELS, GREEN)
    return j.build()

@design
def white_cover():
    st = sett([(GREEN, 0.012), (BLACK, 0.006), (GREEN, 0.012), (BLACK, 0.004)])
    def f(b):
        if b.h < -0.07: return tartan(st, 1.0)(b)       # a tartan hem along the bottom
        if b.h < -0.058: return BLACK
        return WHITE
    j = job(); bag(j, f, cell=0.008)
    drones(j, mounts=SILVER); j.face(TASSELS, GREEN)
    return j.build()

@design
def neon():
    j = job(); bag(j, lambda b: glow_or(b), cell=0.010)
    drones(j, mounts=GREEN, emit_mounts=True, tops=GREEN_L); j.face(TOPS, GREEN_L, emit=True); j.face(TASSELS, GREEN, emit=True)
    j.face(HOLES, GREEN_L, emit=True)
    return j.build()

def glow_or(b):
    s = (b.s / 0.085) % 1.0; h = (b.h / 0.085) % 1.0
    if min(s, 1 - s) < 0.08 or min(h, 1 - h) < 0.08: return Flat(GREEN, emit=True)
    return BLACK

# ------------------------------------------------------------ fades
@design
def dusk():
    j = job(); bag(j, lambda b: ramp([(0, NAVY), (0.5, GREEN_D), (1, GREEN)], sm((b.h + 0.20) / 0.40)), cell=0.020)
    return j.build()

@design
def drone_fade():
    j = job(); along(j, WOODS, lambda k: ramp([(0, WOOD), (0.45, GREEN_D), (1, GREEN)], sm(k)))
    along(j, MOUNTS, lambda k: SILVER)
    return j.build()

@design
def lit_drones():
    """The drones glow from inside, brightest at the tops, as if they were sounding."""
    j = job(); bag(j, lambda b: ramp([(0, BLACK), (1, NAVY)], sm((b.h + 0.24) / 0.48)), cell=0.03)
    along(j, WOODS, lambda k: Flat(ramp([(0, WOOD), (0.4, GREEN_D), (0.8, GREEN), (1, GREEN_L)], sm(k)), emit=bool(k > 0.35)))
    j.face(TOPS, GREEN_L, emit=True)
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def argyle():
    def f(b):
        a = b.s / 0.10 + b.h / 0.13; c = b.s / 0.10 - b.h / 0.13
        fa, fc = a % 1.0, c % 1.0
        if abs(fa - 0.5) < 0.035 or abs(fc - 0.5) < 0.035: return WHITE
        return GREEN if (math.floor(a) + math.floor(c)) % 2 == 0 else NAVY
    j = job(); bag(j, f, cell=0.007)
    return j.build()

@design
def knotwork():
    """A Celtic knot band round the bag: two cords weaving over and under each other."""
    def f(b):
        h = b.h - 0.035
        if abs(h) > 0.085: return NAVY
        ph = b.s / 0.11 * 2 * math.pi
        y1 = 0.050 * math.sin(ph); y2 = -y1
        d1, d2 = abs(h - y1), abs(h - y2)
        top1 = math.cos(ph) > 0          # which cord is on top near each crossing
        first, second = ((d1, d2) if top1 else (d2, d1))
        if first < 0.012: return GREEN
        if first < 0.020: return BLACK
        if second < 0.012: return GREEN
        if second < 0.020: return BLACK
        if abs(abs(h) - 0.078) < 0.006: return GREEN_D
        return NAVY
    j = job(); bag(j, f, cell=0.006)
    return j.build()

def _thistle(s, h):
    x, y = -s / 1.8, (h - 0.04) / 1.8 + 0.02     # screen right, up (the bag's front), drawn 1.8x
    if math.hypot(x / 0.055, (y + 0.02) / 0.045) < 1: return 'head'                      # the bulb
    if -0.03 < y < 0.11 and abs(x) < 0.07:                                                 # the crown: a fan of tufts
        ang = math.degrees(math.atan2(x, y + 0.01)); r = math.hypot(x, y + 0.01)
        if abs(ang) < 55 and r < 0.10 and (ang / 11.0) % 1.0 < 0.55 and r > 0.03: return 'tuft'
    if abs(x - 0.004 * math.sin(y * 30)) < 0.008 and -0.17 < y < -0.06: return 'stem'
    for sx in (-1, 1):                                                                      # two spiky leaves
        lx, ly = sx * (x) - 0.0, y + 0.12
        if 0 < lx < 0.12 and abs(ly - 0.35 * lx) < 0.022 * (1 - lx / 0.12) * (1.6 + 0.6 * math.sin(lx * 160)): return 'leaf'
    return None

@design
def thistle():
    def f(b):
        t = _thistle(b.s, b.h)
        if t == 'head': return GREEN_D
        if t == 'tuft': return WHITE
        if t in ('stem', 'leaf'): return GREEN
        return NAVY
    j = job(); bag(j, f, cell=0.006)
    return j.build()

@design
def saltire():
    def f(b):
        x, y = -b.s, b.h + 0.02
        if abs(y - 0.55 * x) < 0.030 or abs(y + 0.55 * x) < 0.030: return WHITE
        return GREEN
    j = job(); bag(j, f, cell=0.007)
    return j.build()

@design
def hose_stripes():
    """Bands like a piper's kilt hose."""
    def f(b):
        k = (b.h + 0.30) / 0.06
        return [GREEN, BLACK, WHITE, BLACK][math.floor(k) % 4] if (k % 1.0) > 0.0 else GREEN
    j = job(); bag(j, f, cell=0.008)
    return j.build()

@design
def houndstooth():
    def f(b):
        g = 0.045; u, v = b.s / g, b.h / g; i, k = math.floor(u), math.floor(v); fu, fv = u - i, v - k
        dark = (i + k) % 2 == 0
        # the tooth: each square sends a point into its neighbour
        if not dark and fu + fv > 1.35 and fu > 0.5: dark = True
        if dark and fu + fv < 0.65 and fv < 0.5: dark = False
        return BLACK if dark else GREEN
    j = job(); bag(j, f, cell=0.008)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or [n for n in D if n != 'today']
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
