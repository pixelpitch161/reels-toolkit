"""Contrabass colour designs: the bass's own reddish-brown wood with the fighter's royal blue, and black, white, cream or
gold as a third tone. The big top with its f-holes faces the viewer and fills the fight ball."""
import sys
from contrabass import *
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
def blue_scroll():
    j = job(); head(j, BLUE); return j.build()

@design
def blue_top():
    j = job(); body(j, lambda p: BLUE); return j.build()

@design
def blue_ribs():
    j = job(); j.face(RIBS, shade(BLUE_D, 0.9)); j.face(BACK, BLUE_D); body(j, lambda p: BLUE if p.e < 0.008 else None); return j.build()

@design
def blue_board():
    j = job(); j.face(FB, BLUE_D); j.face(TAIL, BLUE_D); return j.build()

@design
def blue_purfling():
    j = job(); body(j, lambda p: BLUE if 0.012 < p.e < 0.024 else None); return j.build()

@design
def blue_fittings():
    j = job(); j.face(TAIL, BLUE); j.face(PLATES, BLUE); j.face(COLLAR + SADDLE, BLUE_D); j.face(ENDPIN, BLUE_L); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def cream_bound():
    j = job(); body(j, lambda p: CREAM if p.e < 0.014 else (BLUE if p.e < 0.022 else None)); j.face(KEYS, CREAM); j.face(PLATES, BLUE)
    head(j, BLUE); return j.build()

@design
def pearl_white():
    j = job(); body(j, lambda p: BLUE if p.e < 0.018 else WHITE); j.face(FHOLES, BLUE_D); return j.build()

@design
def tuxedo():
    j = job(); body(j, lambda p: WHITE if p.e < 0.014 else BLACK, ribs=BLACK); j.face(FB + TAIL, BLUE); head(j, BLACK); return j.build()

@design
def black_blue():
    j = job()
    def f(p):
        if p.e < 0.012: return BLUE
        if p.f < 0.022: return BLUE
        return BLACK
    body(j, f); return j.build()

@design
def royal_gold():
    j = job(); body(j, lambda p: GOLD if p.e < 0.012 or 0.018 < p.f < 0.026 else BLUE_D); j.face(FB + TAIL, EBONY); head(j, BLUE_D, plates=GOLD)
    return j.build()

@design
def two_tone():
    j = job()
    def f(p):
        if abs(p.y + 0.43) < 0.012: return CREAM
        return BLUE if p.y > -0.43 else None
    body(j, f); return j.build()

# ------------------------------------------------------------ fades
@design
def blue_burst():
    j = job(); body(j, lambda p: mix(WOOD_L, BLUE, 1 - smooth(cl(p.e / 0.16))), ribs=BLUE_D); return j.build()

@design
def midnight():
    j = job(); body(j, lambda p: ramp([(0.0, BLACK), (0.35, NAVY), (0.7, BLUE_D), (1.0, BLUE)], smooth(cl(p.e / 0.2))), ribs=BLACK); return j.build()

@design
def rising():
    j = job()
    def f(p):
        k = smooth(cl((p.v - 0.15) / 0.45))
        return mix(BLUE, WOOD, k) if k < 1 else None
    body(j, f, ribs=lambda p: mix(BLUE, WOOD, smooth(cl((p.v - 0.15) / 0.45)))); return j.build()

@design
def glow_fholes():
    j = job(); j.face(FHOLES, BLUE_L, emit=True)
    def f(p):
        k = smooth(cl(p.f / 0.10))
        return glow(mix(BLUE, WOOD, k)) if k < 0.5 else mix(mix(BLUE, WOOD, k), (60.0, 26.0, 14.0), cl((k - 0.5) * 1.5))
    body(j, f); return j.build()

# ------------------------------------------------------------ patterns and decals
def _flame(x, y, base, h):
    t = (y - base) / h
    if t < 0: return 1.0
    if t > 1: return -1.0
    lobes = abs(math.sin(x * 22 + 1.1)) ** 0.6
    return (0.35 + 0.65 * lobes) * (1 - t) ** 1.2 - 0.12 * math.sin(t * 9 + x * 15)

@design
def flames():
    j = job()
    def f(p):
        k = _flame(p.x, p.y, -1.03, 0.55)
        if k > 0.18: return BLUE_L if k > 0.55 else BLUE
        if k > 0.08: return WHITE
        return BLACK
    body(j, f, ribs=BLACK); j.face(FB + TAIL, BLUE); return j.build()

@design
def checker_band():
    j = job()
    def f(p):
        if -0.92 < p.y < -0.80:
            return WHITE if (int(math.floor(p.x / 0.06)) + int(math.floor((p.y + 0.92) / 0.06))) % 2 else BLACK
        if -0.94 < p.y <= -0.92 or -0.80 <= p.y < -0.78: return BLUE
        return None
    body(j, f); return j.build()

@design
def pinstripe():
    j = job()
    def curl(sx):
        pts = []
        for k in range(60):
            t = k / 59 * 2.6 * math.pi; r = 0.03 + 0.13 * (1 - k / 59)
            pts.append((sx * (0.17 + r * math.cos(t) * 0.9), -0.78 + r * math.sin(t) * 0.8 + 0.06 * k / 59))
        return pts
    C = [curl(1), curl(-1)]
    def f(p):
        if any(seg_d(p.x, p.y, c, 0.006) > 0 for c in C): return BLUE_L
        if 0.010 < p.e < 0.016: return CREAM
        return None
    body(j, f, cell=0.009); return j.build()

CLEF_C = (0.20, -0.74)
@design
def bass_clef():
    j = job()
    cx, cy = CLEF_C; s = 0.20
    arc = [(cx + s * 0.55 * math.cos(a), cy + 0.25 * s + s * 0.55 * math.sin(a)) for a in [math.pi * (1.1 - 1.25 * k / 30) for k in range(31)]]
    tail = [arc[-1], (cx + 0.10 * s, cy - 0.75 * s), (cx - 0.45 * s, cy - 1.15 * s)]
    def f(p):
        if math.hypot(p.x - (cx - 0.45 * s), p.y - (cy + 0.25 * s)) < 0.16 * s: return BLUE
        if seg_d(p.x, p.y, arc + tail[1:], 0.11 * s, 0.03 * s) > 0: return BLUE
        for dy in (0.42, 0.08):
            if math.hypot(p.x - (cx + 0.75 * s), p.y - (cy + dy * s)) < 0.09 * s: return BLUE
        return None
    body(j, f, cell=0.008); return j.build()

@design
def starry():
    j = job()
    def f(p):
        if math.hypot(p.x + 0.22, p.y + 0.78) < 0.09 and math.hypot(p.x + 0.18, p.y + 0.76) > 0.075: return CREAM
        cell = (int(math.floor(p.x / 0.05)), int(math.floor(p.y / 0.05)))
        h = h01(cell[0], cell[1], 3)
        if h > 0.80:
            ox = (cell[0] + 0.25 + 0.5 * h01(cell[0], cell[1], 4)) * 0.05; oy = (cell[1] + 0.25 + 0.5 * h01(cell[0], cell[1], 5)) * 0.05
            if abs(p.x - ox) + abs(p.y - oy) < 0.010 + 0.008 * (h - 0.8) * 5: return WHITE
        return mix(NAVY, BLUE_D, cl(p.v))
    body(j, f, ribs=NAVY, cell=0.011); return j.build()

@design
def racing():
    j = job()
    def f(p):
        a = abs(p.x)
        if a < 0.035: return BLUE
        if a < 0.045: return WHITE
        if 0.065 < a < 0.085: return BLUE
        return None
    body(j, f, cell=0.008); j.face(TAIL, WHITE); return j.build()

@design
def deco_rays():
    j = job()
    def f(p):
        a = math.atan2(p.y + 1.0, p.x)
        k = frac((a - math.pi / 2) / (math.pi / 14) + 0.5)
        r = math.hypot(p.x, p.y + 1.0)
        if r < 0.22: return GOLD if r > 0.20 else BLUE_D
        return BLUE if k < 0.5 else None
    body(j, f, cell=0.01); return j.build()

@design
def staff():
    j = job()
    lines = [-0.66 + 0.035 * k for k in range(5)]
    notes = [(-0.30, -0.66 + 0.0175 * 3), (-0.20, -0.66 + 0.0175 * 5), (0.20, -0.66 + 0.0175 * 2), (0.30, -0.66 + 0.0175 * 6)]
    def f(p):
        for nx, ny in notes:
            if ((p.x - nx) / 0.030) ** 2 + ((p.y - ny) / 0.022) ** 2 < 1: return BLUE
            if abs(p.x - (nx + 0.026)) < 0.006 and ny < p.y < ny + 0.09: return BLUE
        if any(abs(p.y - l) < 0.005 for l in lines): return CREAM
        return None
    body(j, f, cell=0.006); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/cb_{names[0]}.png', cols=3)
