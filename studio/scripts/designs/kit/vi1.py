"""Viola colour designs: the viola's red-brown varnished wood with the fighter's teal, and black, white, cream, ivory or
gold as a third tone. The arched top with its f-holes faces the viewer and fills the fight ball."""
import sys
from viola import *
D = {}
def design(f): D[f.__name__] = f; return f

def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)

def seg_d(x, y, pts, w0, w1=None):
    w1 = w0 if w1 is None else w1
    best = -9.0; L = [0.0]
    for a, b in zip(pts, pts[1:]): L.append(L[-1] + math.dist(a, b))
    for k, (a, b) in enumerate(zip(pts, pts[1:])):
        ax, ay = a; bx, by = b; dx, dy = bx - ax, by - ay; l2 = dx * dx + dy * dy or 1e-9
        t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / l2))
        d = math.hypot(x - ax - t * dx, y - ay - t * dy); s = (L[k] + t * math.sqrt(l2)) / (L[-1] or 1)
        best = max(best, (w0 + (w1 - w0) * s) - d)
    return best

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def teal_scroll():
    j = job(); head(j, TEAL); return j.build()

@design
def teal_top():
    j = job(); body(j, lambda p: TEAL); return j.build()

@design
def teal_ribs():
    j = job(); body(j, lambda p: TEAL if p.e < 0.008 else None, ribs=TEAL_D, edge=TEAL_L); return j.build()

@design
def teal_board():
    j = job(); j.face(FB, TEAL_D); return j.build()

@design
def teal_purfling():
    j = job(); body(j, lambda p: TEAL if 0.012 < p.e < 0.024 else None); return j.build()

@design
def teal_fittings():
    j = job(); j.face(CHIN + TAIL, TEAL_D); j.face(THUMBS, TEAL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def night():
    j = job()
    def f(p):
        if p.e < 0.012: return TEAL
        if p.f < 0.02: return glow(TEAL_L)
        if p.f < 0.04: return mix(TEAL_D, BLACK, (p.f - 0.02) / 0.02)
        return BLACK
    body(j, f, ribs=BLACK, edge=TEAL); j.face(FHOLES, TEAL_L, emit=True); return j.build()

@design
def porcelain():
    j = job(); body(j, lambda p: TEAL if p.e < 0.016 else WHITE, ribs=WHITE, edge=TEAL); j.face(FHOLES, TEAL_D)
    j.face(FB + CHIN + TAIL, BLACK); head(j, WHITE); return j.build()

@design
def peacock_gold():
    j = job(); body(j, lambda p: GOLD if 0.010 < p.e < 0.018 else mix(TEAL, TEAL_D, 1 - smooth(cl(p.e / 0.2))), ribs=TEAL_D, edge=GOLD)
    j.face(TUNERS + THUMBS, GOLD); head(j, TEAL_D); return j.build()

@design
def half_half():
    j = job()
    def f(p):
        if abs(p.x) < 0.008: return CREAM
        return TEAL if p.x < 0 else BLACK
    body(j, f, ribs=lambda p: TEAL if p.x < 0 else BLACK, back=BLACK, edge=CREAM); return j.build()

@design
def ivory_fittings():
    j = job(); body(j, lambda p: TEAL); j.face(CHIN + TAIL + THUMBS, CREAM); j.face(PEGS, shade(CREAM, 0.85)); j.face(THUMBS, CREAM)
    return j.build()

@design
def cream_bound():
    j = job(); body(j, lambda p: CREAM if p.e < 0.012 else (TEAL if p.e < 0.018 else None), ribs=TEAL, edge=CREAM)
    head(j, TEAL); return j.build()

# ------------------------------------------------------------ fades
@design
def teal_burst():
    j = job(); body(j, lambda p: mix(WOOD_L, TEAL, 1 - smooth(cl(p.e / 0.16))), ribs=TEAL_D, edge=TEAL_L); return j.build()

@design
def lagoon():
    j = job(); body(j, lambda p: ramp([(0.0, BLACK), (0.3, DEEP), (0.65, TEAL_D), (1.0, TEAL_L)], smooth(cl(p.e / 0.24))), ribs=BLACK, edge=DEEP)
    return j.build()

@design
def diagonal():
    j = job()
    def g(p): return smooth(cl(((p.x - p.y) - 0.55) / 0.7 + 0.5))
    body(j, lambda p: mix(WOOD, TEAL, g(p)) if g(p) > 0 else None, ribs=lambda p: mix(WOOD, TEAL, g(p))); return j.build()

@design
def glow_fholes():
    j = job(); j.face(FHOLES, TEAL_L, emit=True)
    def f(p):
        k = smooth(cl(p.f / 0.09))
        return glow(mix(TEAL, WOOD, k)) if k < 0.5 else mix(mix(TEAL, WOOD, k), (56.0, 22.0, 14.0), cl((k - 0.5) * 1.5))
    body(j, f); return j.build()

# ------------------------------------------------------------ patterns and decals
CLEF_C = (0.21, -0.76)
@design
def alto_clef():
    j = job()
    cx, cy = CLEF_C; h = 0.19
    up = [(cx + 0.005 + 0.085 * math.sin(a), cy + h / 2 - h / 2 * math.cos(a)) for a in [math.pi * (0.12 + 0.88 * k / 24) for k in range(25)]]
    up += [(cx - 0.005, cy + h - 0.02), (cx - 0.01, cy + h - 0.05)]
    dn = [(x, 2 * cy - y) for x, y in up]
    vee = [(cx - 0.018, cy), (cx + 0.025, cy + 0.045)]; vee2 = [(cx - 0.018, cy), (cx + 0.025, cy - 0.045)]
    def f(p):
        if cx - 0.10 < p.x < cx - 0.058 and abs(p.y - cy) < h: return TEAL
        if cx - 0.040 < p.x < cx - 0.024 and abs(p.y - cy) < h: return TEAL
        if seg_d(p.x, p.y, up, 0.007, 0.016) > 0 or seg_d(p.x, p.y, dn, 0.007, 0.016) > 0: return TEAL
        if seg_d(p.x, p.y, vee, 0.010) > 0 or seg_d(p.x, p.y, vee2, 0.010) > 0: return TEAL
        for yy in (cy + h - 0.055, cy - h + 0.055):
            if math.hypot(p.x - (cx - 0.002), p.y - yy) < 0.026: return TEAL
        return None
    body(j, f, cell=0.008); return j.build()

@design
def waves():
    j = job()
    def f(p):
        top = -0.58 + 0.03 * math.sin(p.x * 22 + 0.6)
        if p.y < top - 0.02:
            k = cl((top - p.y) / 0.35)
            if abs(((p.y - top) % 0.09) - 0.045 - 0.02 * math.sin(p.x * 22 + 2.5)) < 0.008: return TEAL_L
            return mix(TEAL, DEEP, k)
        if p.y < top: return WHITE
        return None
    body(j, f, ribs=lambda p: DEEP if p.y < -0.6 else WOOD, cell=0.010); return j.build()

@design
def harlequin():
    j = job()
    def f(p):
        u = p.x / 0.10 + (p.y + 0.4) / 0.16; w = p.x / 0.10 - (p.y + 0.4) / 0.16
        if min(abs(frac(u) - 0.5), abs(frac(w) - 0.5)) > 0.44: return CREAM
        return TEAL if (math.floor(u) + math.floor(w)) % 2 else BLACK
    body(j, f, ribs=BLACK, edge=TEAL, cell=0.010); return j.build()

@design
def vines():
    j = job()
    def f(p):
        s = p.v * 30
        c = 0.05 + 0.014 * math.sin(s)
        if abs(p.e - c) < 0.009 and 0.04 < p.v < 0.97: return TEAL
        k = round((s - math.pi / 2) / math.pi)
        for kk in (k - 1, k, k + 1):
            sv = math.pi / 2 + kk * math.pi; vv = sv / 30
            if not 0.05 < vv < 0.95: continue
            side = 1 if kk % 2 == 0 else -1
            de = p.e - (0.05 + 0.014 * math.sin(sv) + side * 0.030)
            dv = (p.v - vv) * (YT - YB)
            if (dv / 0.045) ** 2 + (de / 0.020) ** 2 < 1: return TEAL_L
        return None
    body(j, f, cell=0.008); return j.build()

@design
def peacock_eye():
    j = job()
    cx, cy = 0.15, -0.72
    shaft = [(cx - 0.02, cy + 0.20), (cx - 0.07, cy + 0.36), (cx - 0.15, cy + 0.48)]
    def f(p):
        r = math.hypot((p.x - cx) / 0.14, (p.y - cy) / 0.20)
        if r < 0.33: return (24.0, 40.0, 110.0)
        if r < 0.55: return GOLD
        if r < 0.78: return TEAL
        if r < 1.0: return TEAL_L
        if seg_d(p.x, p.y, shaft, 0.013, 0.005) > 0: return GOLD
        if r < 1.5 and frac(math.atan2(p.y - cy, p.x - cx) * 6 / math.pi) < 0.35: return TEAL_D
        return None
    body(j, f, cell=0.009); return j.build()

@design
def stripes():
    j = job()
    def f(p):
        k = frac((p.x + 0.6 * p.y) / 0.13)
        if k < 0.34: return TEAL
        if k < 0.46: return BLACK
        return None
    body(j, f, cell=0.010); return j.build()

@design
def circuit():
    j = job()
    G = 0.07
    def f(p):
        i, k = math.floor(p.x / G), math.floor(p.y / G); u, v = p.x / G - i, p.y / G - k
        h = h01(i, k, 7)
        if p.e < 0.010: return glow(TEAL)
        if h > 0.85 and math.hypot(u - 0.5, v - 0.5) < 0.18: return glow(TEAL_L)
        if h < 0.45 and abs(v - 0.5) < 0.07: return glow(TEAL)
        if 0.45 <= h < 0.85 and abs(u - 0.5) < 0.07: return glow(TEAL)
        return BLACK
    body(j, f, ribs=BLACK, edge=TEAL, cell=0.010); j.face(FHOLES, TEAL_L, emit=True); return j.build()

@design
def stained_glass():
    j = job()
    G = 0.11; PAL = [TEAL, TEAL_D, TEAL_L, AMBER, WOOD_L, TEAL]
    def f(p):
        i0, k0 = math.floor(p.x / G), math.floor(p.y / G); ds = []
        for i in range(i0 - 1, i0 + 2):
            for k in range(k0 - 1, k0 + 2):
                sx = (i + 0.2 + 0.6 * h01(i, k, 1)) * G; sy = (k + 0.2 + 0.6 * h01(i, k, 2)) * G
                ds.append((math.hypot(p.x - sx, p.y - sy), i, k))
        ds.sort()
        if ds[1][0] - ds[0][0] < 0.012 or p.e < 0.012: return BLACK
        return PAL[int(h01(ds[0][1], ds[0][2], 3) * len(PAL)) % len(PAL)]
    body(j, f, ribs=BLACK, cell=0.010); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/vi_{names[0]}.png', cols=3)
