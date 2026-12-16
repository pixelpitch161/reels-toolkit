"""Electric Guitar colour designs: the guitar's own yellow finish with the fighter's electric green, and black,
white, cream or chrome as a third tone. The body is a flat slab facing the viewer, so it carries most designs."""
import sys
from electric import *
D = {}
def design(f): D[f.__name__] = f; return f

PCB = (24.0, 96.0, 52.0)

def smooth01(k): return smooth(min(1.0, max(0.0, k)))

def vnoise(x, y, sc):
    x /= sc; y /= sc; i, jj = math.floor(x), math.floor(y); fx, fy = smooth(x - i), smooth(y - jj)
    a = h01(i, jj); b = h01(i + 1, jj); c = h01(i, jj + 1); d = h01(i + 1, jj + 1)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

def guard(p):
    """A pickguard: inset from the edge, from below the bridge pickup up under the horns, lower edge slanting up to the right."""
    return p.e >= 0.042 and p.y > -0.80 + 0.16 * (p.x + 0.30) / 0.60 and p.y < -0.27

def bolt_d(x, y, pts, w0, w1):
    """How far inside a tapering bolt (positive inside)."""
    best = -9.0; L = [0.0]
    for a, b in zip(pts, pts[1:]): L.append(L[-1] + math.dist(a, b))
    for k, (a, b) in enumerate(zip(pts, pts[1:])):
        ax, ay = a; bx, by = b; dx, dy = bx - ax, by - ay; l2 = dx * dx + dy * dy
        t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / l2))
        d = math.hypot(x - ax - t * dx, y - ay - t * dy); s = (L[k] + t * math.sqrt(l2)) / L[-1]
        best = max(best, (w0 + (w1 - w0) * s) - d)
    return best

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def green_neck():
    j = job(); neck(j, GREEN); j.face(TUNERS, shade(GREEN, 0.5))
    return j.build()

@design
def green_body():
    j = job(); body(j, lambda p: GREEN)
    return j.build()

@design
def guard_green():
    j = job(); body(j, lambda p: GREEN if guard(p) else YEL)
    return j.build()

@design
def bound():
    j = job(); body(j, lambda p: GREEN if p.e < 0.022 else YEL)
    neck(j, YEL); j.face(HEAD, YEL)
    return j.build()

@design
def green_hardware():
    j = job(); j.face(PICKUPS, GREEN); j.face(KNOB, GREEN); j.face(BRIDGE, GREEN_D); j.face(TUNERS, GREEN); j.face(NUT, GREEN)
    return j.build()

@design
def split():
    j = job()
    def f(p):
        d = p.x + 0.55 * (p.y + 0.62)
        if abs(d) < 0.012: return BLACK
        return GREEN if d > 0 else YEL
    body(j, f, cell=0.009)
    j.face(HEAD, GREEN)
    return j.build()

# ------------------------------------------------------------ third tone
@design
def black_guard():
    j = job(); body(j, lambda p: (WHITE if p.e < 0.048 else BLACK) if guard(p) else GREEN)
    j.face(PICKUPS, CREAM); j.face(HEAD, GREEN)
    return j.build()

@design
def white_guard():
    j = job(); body(j, lambda p: WHITE if guard(p) else YEL)
    j.face(PICKUPS, GREEN); j.face(KNOB, GREEN)
    return j.build()

@design
def bumblebee():
    j = job(); body(j, lambda p: GREEN if p.e < 0.020 else (YEL if guard(p) else BLACK))
    neck(j, BLACK); j.face(TUNERS, CHROME, spec=0.9)
    return j.build()

@design
def chrome():
    j = job(); body(j, lambda p: YEL if p.e < 0.018 else (Flat(CHROME, spec=0.9) if guard(p) else GREEN))
    j.face(PICKUPS, BLACK); j.face(BRIDGE, CHROME, spec=0.9); j.face(SADDLES, CHROME, spec=0.9); j.face(TUNERS, CHROME, spec=0.9)
    return j.build()

@design
def neon():
    j = job(); body(j, lambda p: glow(GREEN) if p.e < 0.016 else BLACK)
    neck(j, BLACK); j.face(FRETS, GREEN, emit=True); j.face(DOTS, YEL, emit=True); j.face(POLES, YEL, emit=True)
    j.face(NUT, GREEN, emit=True); j.face(TUNERS, GREEN, emit=True)
    return j.build()

@design
def racing():
    j = job()
    def f(p):
        ax = abs(p.x)
        if 0.035 <= ax < 0.095: return YEL
        if 0.025 <= ax < 0.035 or 0.095 <= ax < 0.105: return BLACK
        return GREEN
    body(j, f, cell=0.008)
    j.face(HEAD, YEL)
    return j.build()

@design
def cream_classic():
    j = job(); body(j, lambda p: CREAM if p.e < 0.020 else GREEN)
    j.face(PICKUPS, CREAM); j.face(KNOB, CREAM); neck(j, MAPLE); j.face(TUNERS, CHROME, spec=0.9)
    return j.build()

# ------------------------------------------------------------ fades
@design
def green_burst():
    j = job(); body(j, lambda p: ramp([(0, GREEN_D), (0.45, GREEN), (1, YEL)], smooth01(p.e / 0.17)))
    return j.build()

@design
def black_burst():
    j = job(); body(j, lambda p: ramp([(0, BLACK), (0.30, GREEN_D), (0.65, GREEN), (1, YEL)], smooth01(p.e / 0.19)))
    j.face(HEAD, BLACK)
    return j.build()

@design
def rise():
    j = job(); body(j, lambda p: ramp([(0, YEL), (1, GREEN)], smooth01((p.v - 0.10) / 0.75)))
    neck(j, GREEN)
    return j.build()

@design
def charged():
    """Glows from the bridge outward, as if the strings were live."""
    j = job()
    def f(p):
        d = math.hypot(p.x / 1.2, p.y + 0.80)
        return glow(ramp([(0, WHITE), (0.18, MINT), (0.45, GREEN), (0.75, GREEN_D), (1, BLACK)], smooth01(d / 0.62)))
    body(j, f)
    neck(j, BLACK); j.face(FRETS, MINT, emit=True)
    return j.build()

# ------------------------------------------------------------ patterns and decals
BOLT = [(-0.150, -0.07), (-0.215, -0.43), (-0.120, -0.47), (-0.235, -0.90)]

@design
def lightning():
    j = job()
    def f(p):
        d = bolt_d(p.x, p.y, BOLT, 0.064, 0.016)
        if d > 0.012: return GREEN
        if d > 0: return BLACK
        return YEL
    body(j, f, cell=0.008)
    return j.build()

@design
def checker():
    j = job()
    def f(p):
        if p.e < 0.020: return GREEN
        g = 0.064; return YEL if (math.floor(p.x / g) + math.floor(p.y / g)) % 2 == 0 else BLACK
    body(j, f, sides=GREEN, cell=0.008)
    j.face(HEAD, GREEN)
    return j.build()

@design
def harlequin():
    j = job()
    def f(p):
        a = p.x / 0.075 + (p.y + 0.6) / 0.12; b = p.x / 0.075 - (p.y + 0.6) / 0.12
        fa, fb = a % 1.0, b % 1.0
        if min(fa, 1 - fa) < 0.06 or min(fb, 1 - fb) < 0.06: return BLACK
        return GREEN if (math.floor(a) + math.floor(b)) % 2 == 0 else YEL
    body(j, f, sides=BLACK, cell=0.007)
    return j.build()

TONGUES = [(-0.25, 0.32, 0.06, 0.5), (-0.15, 0.56, 0.07, 2.1), (-0.04, 0.42, 0.065, 4.0), (0.07, 0.66, 0.08, 1.2), (0.17, 0.48, 0.068, 3.3), (0.26, 0.30, 0.055, 5.2)]

def _flame(u, yy, scale=1.0):
    best = -1.0
    for x0, h, w, ph in TONGUES:
        h = h * scale
        if yy > h or yy < -0.05: continue
        t = max(0.0, yy) / h; cx = x0 + 0.045 * math.sin(t * 3.4 + ph) * t
        half = w * scale * (1 - t) ** 0.75 * (1 + 0.5 * t * (1 - t))
        best = max(best, 1 - abs(u - cx) / max(1e-6, half))
    return best

@design
def flames():
    j = job()
    def f(p):
        yy = p.y - YB; base = 0.08 + 0.02 * math.sin(p.x * 40)
        o = max(_flame(p.x, yy - 0.03), (base - yy) / 0.05)
        i = max(_flame(p.x, yy - 0.03, 0.60), (base - 0.045 - yy) / 0.05)
        if i > 0.12: return YEL
        if o > 0.0: return GREEN
        if _flame(p.x * 0.97, yy - 0.05, 1.08) > 0: return GREEN_D
        return BLACK
    body(j, f, cell=0.009)
    neck(j, BLACK)
    return j.build()

@design
def circuit():
    j = job()
    def f(p):
        if p.e < 0.016: return YEL
        g = 0.064; i, k = math.floor(p.x / g), math.floor(p.y / g); fx, fy = p.x / g - i, p.y / g - k
        w = 0.11
        if h01(i, k, 3) < 0.5 and abs(fy - 0.5) < w and (fx > 0.5 or h01(i - 1, k, 3) < 0.5): return YEL      # trace across
        if h01(i, k, 4) < 0.45 and abs(fx - 0.5) < w and (fy > 0.5 or h01(i, k - 1, 4) < 0.45): return YEL     # trace up
        if h01(i, k, 3) < 0.5 and h01(i, k, 4) < 0.45 or h01(i, k, 5) < 0.18:
            r = math.hypot(fx - 0.5, fy - 0.5)
            if r < 0.10: return BLACK
            if r < 0.24: return YEL
        return PCB
    body(j, f, cell=0.0075)
    neck(j, PCB)
    return j.build()

@design
def scope():
    j = job()
    def f(p):
        g = 0.06
        if min(p.x / g % 1.0, 1 - p.x / g % 1.0) < 0.07 or min(p.y / g % 1.0, 1 - p.y / g % 1.0) < 0.07: gr = (24, 64, 36)
        else: gr = BLACK
        env = math.sin(math.pi * smooth01((p.y + 0.97) / 0.92))
        wx = 0.20 * env * math.sin(2 * math.pi * (p.y + 0.97) / 0.21)
        d = abs(p.x - wx)
        if d < 0.010: return glow(MINT)
        if d < 0.022: return glow(GREEN)
        if p.e < 0.016: return YEL
        return gr
    body(j, f, sides=BLACK, cell=0.007)
    neck(j, BLACK)
    return j.build()

@design
def polka():
    j = job()
    def f(p):
        g = 0.075; k = math.floor(p.y / g); xo = (p.x / g + 0.5 * (k % 2)); i = math.floor(xo)
        if math.hypot(xo - i - 0.5, p.y / g - k - 0.5) < 0.30: return GREEN
        return YEL
    body(j, f, sides=GREEN, cell=0.007)
    j.face(HEAD, GREEN)
    return j.build()

@design
def swirl():
    j = job()
    def f(p):
        t = p.x * 3.0 + p.y * 1.4 + 1.6 * vnoise(p.x + 3, p.y, 0.22) + 0.6 * vnoise(p.x, p.y + 7, 0.08)
        k = (t * 2.2) % 1.0
        return GREEN if k < 0.34 else YEL if k < 0.62 else BLACK if k < 0.74 else WHITE if k < 0.80 else GREEN_D
    body(j, f, cell=0.008)
    j.face(HEAD, GREEN)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or [n for n in D if n != 'today']
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
