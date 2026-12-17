"""Ukulele colour designs: the ukulele's natural wood with the fighter's bubblegum pink, and cream, white or black as
a third tone. The flat top with its round soundhole faces the viewer, so most designs live there."""
import sys
from ukulele import *
D = {}
def design(f): D[f.__name__] = f; return f

TAN = (236.0, 214.0, 178.0)

def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)

def seg_d(x, y, pts, w0, w1):
    """How far inside a tapering stroke through pts (positive inside)."""
    best = -9.0; L = [0.0]
    for a, b in zip(pts, pts[1:]): L.append(L[-1] + math.dist(a, b))
    for k, (a, b) in enumerate(zip(pts, pts[1:])):
        ax, ay = a; bx, by = b; dx, dy = bx - ax, by - ay; l2 = dx * dx + dy * dy
        t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / l2))
        d = math.hypot(x - ax - t * dx, y - ay - t * dy); s = (L[k] + t * math.sqrt(l2)) / L[-1]
        best = max(best, (w0 + (w1 - w0) * s) - d)
    return best

def bezier(p0, p1, p2, n=10):
    return [((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0], (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]) for t in (i / n for i in range(n + 1))]

def flower(x, y, cx, cy, R, n=5, rot=0.0, round_=0.55):
    """0..1 how far in from the petal edge (<0 outside), and r/R."""
    r = math.hypot(x - cx, y - cy); th = math.atan2(y - cy, x - cx) - rot
    edge = R * (round_ + (1 - round_) * abs(math.cos(n * th / 2)) ** 0.5)
    return (edge - r) / R, r / R

def today_top(p): return None

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def pink_head():
    j = job(); head(j, PINK); return j.build()

@design
def pink_top():
    j = job(); body(j, lambda p: PINK); return j.build()

@design
def pink_binding():
    j = job(); body(j, lambda p: PINK if p.e < 0.014 else None, sides=PINK); return j.build()

@design
def pink_rosette():
    j = job(); rosette(j, PINK, PINK_D); j.face(BRIDGE, PINK_D); j.face(BUTTONS, PINK); return j.build()

@design
def pink_board():
    j = job(); j.face(FB, PINK_D); j.face(BRIDGE, PINK_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def cream_vintage():
    j = job()
    body(j, lambda p: CREAM if p.e < 0.010 else PINK if p.e < 0.016 else None, sides=WOOD_S)
    rosette(j, PINK, CREAM); head(j, PINK, buttons=CREAM); return j.build()

@design
def ivory():
    j = job(); body(j, lambda p: PINK if p.e < 0.014 else CREAM); rosette(j, PINK, WOOD_S); j.face(BUTTONS, PINK)
    return j.build()

@design
def black_pink():
    j = job(); body(j, lambda p: PINK if p.e < 0.012 else BLACK, sides=BLACK); rosette(j, PINK, BLACK)
    j.face(BUTTONS, PINK); j.face(BRIDGE, BLACK); return j.build()

@design
def tuxedo():
    j = job(); body(j, lambda p: BLACK if p.e < 0.016 else PINK, sides=BLACK); rosette(j, WHITE, BLACK)
    head(j, BLACK, buttons=WHITE); j.face(BRIDGE, BLACK); j.face(SADDLE, WHITE); return j.build()

@design
def rope():
    j = job()
    def f(p):
        if p.e < 0.018: return PINK if frac((p.x + p.y) / 0.022) < 0.5 else CREAM
        if p.e < 0.022: return WOOD_B
        return None
    body(j, f, sides=WOOD_S)
    j.paint_disc(RING, lambda c: (PINK if int((c.ang + math.pi) / (2 * math.pi) * 36) % 2 else CREAM), nr=2, na=2)
    rosette(j, None, WOOD_B); return j.build()

GT, GC, GR = (0.215, -0.190), (0.165, -0.455), 0.085
def in_guard(p):
    """A teardrop pickguard hugging the soundhole on one side, tip toward the neck."""
    ax, ay = GC[0] - GT[0], GC[1] - GT[1]; L = math.hypot(ax, ay); ux, uy = ax / L, ay / L
    s = (p.x - GT[0]) * ux + (p.y - GT[1]) * uy; lat = abs((p.x - GT[0]) * -uy + (p.y - GT[1]) * ux)
    if s < 0: return -1.0
    hw = GR * math.sqrt(cl(s / L)) if s < L else math.sqrt(max(0.0, GR * GR - (s - L) ** 2))
    d = min(hw - lat, p.e - 0.02, p.r - HR - 0.012)
    return d

@design
def pink_guard():
    j = job()
    def f(p):
        d = in_guard(p)
        return None if d < 0 else (CREAM if d < 0.007 else PINK)
    body(j, f); rosette(j, CREAM, PINK_D); return j.build()

# ------------------------------------------------------------ fades
@design
def pink_burst():
    j = job()
    def f(p):
        if p.e < 0.010: return PINK_D
        return mix(WOOD, PINK, 1 - smooth(cl((p.e - 0.01) / 0.11)))
    body(j, f, sides=PINK_D); rosette(j, PINK, None); return j.build()

@design
def rose_burst():
    j = job()
    def f(p): return ramp([(0.0, (70.0, 34.0, 22.0)), (0.30, WOOD_B), (0.62, PINK_D), (1.0, PINK)], smooth(cl(p.e / 0.13)))
    body(j, f, sides=(70.0, 34.0, 22.0)); rosette(j, CREAM, None); return j.build()

@design
def black_burst():
    j = job()
    def f(p): return ramp([(0.0, BLACK), (0.35, MAG), (1.0, PINK)], smooth(cl(p.e / 0.12)))
    body(j, f, sides=BLACK); rosette(j, PINK, None); head(j, BLACK, buttons=PINK); return j.build()

@design
def sunset():
    j = job()
    def f(p): return ramp([(0.0, MAG), (0.35, PINK_D), (0.6, PINK), (0.95, CREAM)], cl(p.v))
    body(j, f, sides=f); rosette(j, MAG, None); return j.build()

@design
def dipped():
    j = job()
    def f(p):
        k = smooth(cl((p.v - 0.26) / 0.14))
        return PINK if k <= 0 else (None if k >= 1 else mix(PINK, WOOD, k))
    def s(p):
        k = smooth(cl((p.v - 0.26) / 0.14)); return mix(PINK, WOOD, k)
    body(j, f, sides=s); j.face(BACKS, shade(WOOD, BACKK)); return j.build()

# ------------------------------------------------------------ patterns and decals
def hib(x, y, cx, cy, R, rot):
    d, rr = flower(x, y, cx, cy, R, 5, rot, 0.5)
    if d < 0: return None
    th = math.atan2(y - cy, x - cx) - rot
    if rr < 0.16: return MAG
    st = seg_d(x, y, [(cx, cy), (cx + 0.62 * R * math.cos(rot + 0.3), cy + 0.62 * R * math.sin(rot + 0.3))], 0.010 * R / 0.12, 0.010 * R / 0.12)
    if st > 0: return CREAM
    if math.hypot(x - cx - 0.66 * R * math.cos(rot + 0.3), y - cy - 0.66 * R * math.sin(rot + 0.3)) < 0.06 * R: return (250.0, 214.0, 90.0)
    if d < 0.05: return DARK
    vein = abs(math.cos(5 * th / 2)) > 0.985 and rr > 0.2
    base = mix(PINK_D, PINK, smooth(cl((rr - 0.16) / 0.4)))
    return mix(base, PINK_D, 0.6) if vein else base

@design
def hibiscus():
    j = job()
    def f(p):
        return hib(p.x, p.y, 0.150, -0.58, 0.14, 0.4) or hib(p.x, p.y, -0.150, -0.44, 0.08, 1.2)
    body(j, f); rosette(j, PINK, None); return j.build()

PALMS = [((0.20, -0.92), (0.24, -0.72), (0.13, -0.50), 0.017, 0.009), ((-0.23, -0.90), (-0.27, -0.76), (-0.17, -0.63), 0.013, 0.007)]
def palm(x, y, base, ctrl, top, w0, w1):
    if seg_d(x, y, bezier(base, ctrl, top, 8), w0, w1) > 0: return True
    tx, ty = top; L = 0.13 * (w0 / 0.017)
    for ang, bend in ((0.25, -1), (0.9, -1), (1.6, 1), (2.3, 1), (2.95, 1), (-0.35, -1)):
        e = (tx + L * math.cos(ang), ty + L * math.sin(ang) - 0.05 * L / 0.13)
        mid = (tx + 0.55 * L * math.cos(ang) - bend * 0.0 , ty + 0.55 * L * math.sin(ang) + 0.035 * L / 0.13)
        if seg_d(x, y, bezier(top, mid, e, 8), 0.016 * L / 0.13, 0.002) > 0: return True
    return False

@design
def palms():
    j = job()
    def f(p):
        if p.y < -0.90 + 0.015 * math.sin(p.x * 14): return BLACK
        if any(palm(p.x, p.y, *pp) for pp in PALMS): return BLACK
        if math.hypot(p.x, p.y + 0.66) < 0.11: return mix(CREAM, PINK_L, cl((p.y + 0.66 + 0.11) / 0.22) * 0.0 + 0.3)
        return ramp([(0.0, MAG), (0.35, PINK_D), (0.6, PINK), (0.95, CREAM)], cl(p.v))
    body(j, f); rosette(j, BLACK, None); return j.build()

@design
def waves():
    j = job()
    def f(p):
        if p.y > -0.47: return None
        w = p.y + 0.016 * math.sin(p.x * 30 + 2.0) - 0.006 * math.sin(p.x * 61)
        k = (w + 0.47) / 0.075
        band = math.floor(k); fr = frac(k)
        if fr > 0.80: return CREAM
        return PINK if band % 2 == 0 else PINK_D
    body(j, f); rosette(j, PINK, None); return j.build()

@design
def polka():
    j = job()
    def f(p):
        row = round(p.y / 0.07); ox = 0.035 if row % 2 else 0.0
        cx = round((p.x - ox) / 0.07) * 0.07 + ox; cy = row * 0.07
        if math.hypot(cx - HX, cy - HY) < HR + 0.03: return None
        return PINK if math.hypot(p.x - cx, p.y - cy) < 0.021 else None
    body(j, f); rosette(j, PINK, None); return j.build()

@design
def lei():
    j = job(); N = 12; RL = HR + 0.040
    def f(p):
        k = round(p.a / (2 * math.pi) * N); a = k * 2 * math.pi / N
        cx, cy = HX + RL * math.cos(a), HY + RL * math.sin(a)
        d, rr = flower(p.x, p.y, cx, cy, 0.036, 5, a, 0.45)
        if d < 0: return None
        pinkf = k % 2 == 0
        if rr < 0.28: return CREAM if pinkf else PINK_D
        if d < 0.10: return PINK_D if pinkf else (220.0, 200.0, 170.0)
        return PINK if pinkf else WHITE
    body(j, f); rosette(j, PINK, None); return j.build()

@design
def tapa():
    j = job()
    def tri(p, y0, h, w, up):
        t = (p.y - y0) / h
        if t < 0 or t > 1: return False
        u = abs(2 * frac(p.x / w) - 1)
        return (1 - t if up else t) > u
    def f(p):
        if p.e < 0.010: return BLACK
        if -0.900 < p.y < -0.855: return BLACK if tri(p, -0.900, 0.045, 0.05, True) else TAN
        if -0.850 < p.y < -0.830: return PINK
        if -0.825 < p.y < -0.790: return WOOD_S if tri(p, -0.825, 0.035, 0.05, False) else TAN
        if -0.640 < p.y < -0.600: return BLACK if tri(p, -0.640, 0.040, 0.05, True) else TAN
        if -0.595 < p.y < -0.575: return PINK
        if -0.570 < p.y < -0.535: return WOOD_S if tri(p, -0.570, 0.035, 0.05, False) else TAN
        if p.r < HR + 0.025: return PINK
        if p.r < HR + 0.035: return BLACK
        return TAN
    body(j, f, sides=BLACK); rosette(j, BLACK, None); j.face(BRIDGE, BLACK); return j.build()

@design
def gingham():
    j = job()
    def f(p):
        n = (frac(p.x / 0.05) < 0.5) + (frac(p.y / 0.05) < 0.5)
        return [WHITE, PINK_L, PINK][n]
    body(j, f); rosette(j, PINK, None); return j.build()

@design
def heart():
    j = job(); CX, CY = 0.0, -0.335
    def inside(p, s):
        x = (p.x - CX) / s; y = (p.y - CY) / s + 0.15
        return (x * x + y * y - 1) ** 3 - x * x * y ** 3 < 0
    def f(p):
        if inside(p, 0.165): return PINK
        if inside(p, 0.178): return CREAM
        return None
    body(j, f); rosette(j, CREAM, None); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/uk_{names[0]}.png', cols=3)
