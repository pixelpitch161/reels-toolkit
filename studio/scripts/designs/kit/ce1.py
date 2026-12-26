"""Cello colour designs. The Cello's rust orange is nearly its own varnish, so the orange is drawn as bright enamel
over a deeper chestnut varnish, bare spruce, black or ivory, and the natural varnish is kept where it reads as wood."""
from cello import *
D = {}
def design(f): D[f.__name__] = f; return f

CHEST = (122.0, 52.0, 30.0)          # deep chestnut varnish (an older, darker cello)
HOT = (255.0, 214.0, 140.0)          # orange heated nearly white
CRIM = (150.0, 30.0, 24.0)
O_FIT = (226.0, 100.0, 36.0)         # orange for fittings, a touch deeper than the top

def heat(k):
    """Black through ember red and orange to hot white."""
    return ramp([(0, BLACK), (0.30, (110, 26, 14)), (0.62, ORANGE), (0.85, EMBER), (1, HOT)], k)

def glowf(col): return Flat(col, emit=True)

def top_emit(j, f, cell=CELL):
    """Paint the top with f(p) -> colour (shaded by the arching) or Flat (as it is)."""
    def ft(c):
        p = where(c.x, c.y); r = f(p)
        return r if isinstance(r, (Flat, Lac)) else arch(r, p, 1.0)
    j.paint_quads(TOP, ft, cell)

def fb_paint(j, fn, cell=0.010):
    """The fingerboard's front face by fn(c) (c.y up the neck); its sides follow fn at the same height."""
    j.paint_quads(FB, lambda c: fn(c), cell)

def pegs(j, col, emit=False): j.face(PEGS, col, emit=emit)

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def orange_board():
    j = job(); body(j, lambda p: CHEST, gloss=1.0)
    j.face(FB, O_FIT); j.face(TAIL, O_FIT); pegs(j, O_FIT)
    return j.build()

@design
def blonde():
    j = job(); body(j, lambda p: SPRUCE, ribs=ORANGE, back=ORANGE, gloss=1.0)
    wood(j, ORANGE, NECK + HEAD); j.face(SCROLL_IN, shade(ORANGE, 0.6))
    return j.build()

@design
def purfled():
    j = job(); body(j, lambda p: ORANGE if 0.018 <= p.e < 0.030 or 0.042 <= p.e < 0.052 else CHEST, gloss=1.0)
    pegs(j, O_FIT); j.face(TUNER, ORANGE)
    return j.build()

@design
def classic_burst():
    j = job()
    body(j, lambda p: ramp([(0, (52, 22, 14)), (0.30, CHEST), (0.70, ORANGE), (1, EMBER)], smooth(min(1, p.e / 0.22))), ribs=CHEST, gloss=1.0)
    return j.build()

@design
def sash():
    j = job()
    def f(p):
        d = p.u * 0.62 + (p.y + 0.20) * 0.78
        if abs(d) < 0.075: return ORANGE
        if abs(d) < 0.090: return IVORY
        return CHEST
    body(j, f, ribs=CHEST, gloss=1.0)
    return j.build()

@design
def frame():
    j = job()
    def f(p):
        if p.e < 0.070: return ORANGE
        if p.e < 0.084: return EBONY
        return CHEST
    body(j, f, ribs=ORANGE, gloss=1.0)
    return j.build()

# ------------------------------------------------------------ third tone
@design
def neon():
    j = job()
    top_emit(j, lambda p: glowf(ORANGE) if 0.018 <= p.e < 0.032 else BLACK)
    j.face(RIBS, shade(BLACK, 0.8)); j.face(BACK, shade(BLACK, 0.6))
    j.face(NECK + HEAD, (30, 26, 34)); j.face(SCROLL_IN, ORANGE, emit=True)
    j.face(FHOLES, EMBER, emit=True); pegs(j, ORANGE, emit=True); j.face(TUNER, ORANGE, emit=True)
    return j.build()

@design
def ebony():
    j = job(); body(j, lambda p: BLACK, ribs=ORANGE, back=BLACK, gloss=1.0)
    wood(j, BLACK, NECK + HEAD); j.face(SCROLL_IN, ORANGE)
    j.face(TAIL, O_FIT); pegs(j, O_FIT); j.face(BRIDGE, ORANGE); j.face(TUNER, (40, 36, 40)); j.face(ENDPIN, O_FIT)
    return j.build()

@design
def ivory():
    j = job()
    body(j, lambda p: ORANGE if 0.018 <= p.e < 0.034 else IVORY, ribs=shade(IVORY, 0.96), back=shade(IVORY, 0.9), gloss=0.9)
    wood(j, IVORY, NECK + HEAD); j.face(SCROLL_IN, ORANGE)
    j.face(FB, O_FIT); j.face(TAIL, O_FIT); pegs(j, O_FIT)
    return j.build()

def _bowtie(p, cy=-0.245):
    """A bow tie between the f-holes, under the end of the fingerboard."""
    dy = p.y - cy; au = p.au
    if au < 0.020 and abs(dy) < 0.022: return 2                    # the knot
    if 0.016 < au < 0.092 and abs(dy) < 0.012 + 0.46 * (au - 0.016): return 1
    return 0

@design
def tuxedo():
    j = job()
    def f(p):
        bt = _bowtie(p)
        if bt == 2: return shade(ORANGE, 0.8)
        if bt == 1: return ORANGE
        if p.au < 0.070 + 0.06 * smooth((p.y + 0.15) / 0.3) and p.y < 0.24: return IVORY
        return BLACK
    body(j, f, ribs=BLACK, back=BLACK, gloss=1.0, cell=0.008)
    wood(j, BLACK, NECK + HEAD); j.face(SCROLL_IN, (40, 36, 40))
    return j.build()

@design
def gilded():
    j = job()
    body(j, lambda p: GOLD if 0.020 <= p.e < 0.030 else ORANGE, ribs=O_FIT, gloss=1.0)
    for idx in (TAIL, TUNER, ENDPIN, PEGS): j.face(idx, GOLD, spec=0.9)
    j.face(SCROLL_IN, GOLD, spec=0.9)
    return j.build()

@design
def navy():
    j = job()
    body(j, lambda p: ORANGE if p.e < 0.034 else (IVORY if p.e < 0.042 else NAVY), ribs=ORANGE, back=NAVY, gloss=1.0)
    wood(j, NAVY, NECK + HEAD); j.face(SCROLL_IN, ORANGE); pegs(j, O_FIT)
    return j.build()

# ------------------------------------------------------------ fades
@design
def ember_rise():
    j = job()
    top_emit(j, lambda p: heat(smooth(1 - (p.v - 0.0) / 0.95)))
    j.paint_quads(RIBS, lambda c: shade(heat(smooth(1 - where(c.x, c.y).v / 0.95)), 0.8), 0.03)
    j.face(BACK, BLACK); wood(j, BLACK, NECK + HEAD)
    j.face(FHOLES, HOT, emit=True)
    return j.build()

@design
def black_burst():
    j = job()
    body(j, lambda p: ramp([(0, BLACK), (0.30, (110, 26, 14)), (0.70, ORANGE), (1, EMBER)], smooth(min(1, p.e / 0.22))), ribs=BLACK, gloss=1.0)
    pegs(j, O_FIT)
    return j.build()

@design
def board_fade():
    j = job(); body(j, lambda p: CHEST, gloss=1.0)
    def fn(c):
        k = (0.660 - c.y) / (0.660 + 0.144)
        return ramp([(0, EBONY), (0.30, (110, 26, 14)), (0.70, ORANGE), (1, EMBER)], k)
    fb_paint(j, lambda c: glowf(fn(c)) if c.n[2] > 0.9 else fn(c), 0.012)
    j.face(TAIL, EMBER); pegs(j, EBONY)
    return j.build()

@design
def half_light():
    j = job()
    body(j, lambda p: ramp([(0, ORANGE), (0.5, (150, 60, 30)), (1, BLACK)], smooth((p.u + 0.22) / 0.44)), ribs=lambda p: ORANGE if p.u < 0 else BLACK, gloss=1.0)
    return j.build()

# ------------------------------------------------------------ patterns and decals
TONGUES = [(-0.22, 0.30, 0.055, 0.5), (-0.14, 0.52, 0.068, 2.1), (-0.045, 0.40, 0.064, 4.0), (0.06, 0.66, 0.078, 1.2), (0.155, 0.46, 0.066, 3.3), (0.235, 0.30, 0.052, 5.2)]

def _flame(u, yy, scale=1.0):
    best = -1.0
    for x0, h, w, ph in TONGUES:
        h = h * scale
        if yy > h or yy < -0.05: continue
        t = max(0.0, yy) / h
        cx = x0 + 0.04 * math.sin(t * 3.4 + ph) * t
        half = w * scale * (1 - t) ** 0.75 * (1 + 0.5 * t * (1 - t))
        best = max(best, 1 - abs(u - cx) / max(1e-6, half))
    return best

@design
def flames():
    j = job()
    def f(p):
        yy = p.y - YB; base = 0.09 + 0.02 * math.sin(p.u * 40)
        o = max(_flame(p.u, yy - 0.04), (base - yy) / 0.05)
        i = max(_flame(p.u, yy - 0.04, 0.60), (base - 0.045 - yy) / 0.05)
        if i > 0.12: return EMBER
        if o > 0.0: return ORANGE
        if _flame(p.u * 0.97, yy - 0.055, 1.08) > 0: return (110, 26, 14)
        return BLACK
    body(j, f, ribs=lambda p: ORANGE if p.v < 0.3 else BLACK, back=BLACK, gloss=0.0, cell=0.010)
    wood(j, BLACK, NECK + HEAD); pegs(j, O_FIT)
    return j.build()

def vnoise(x, y, sc):
    x /= sc; y /= sc; i, jj = math.floor(x), math.floor(y); fx, fy = smooth(x - i), smooth(y - jj)
    a = h01(i, jj); b = h01(i + 1, jj); c = h01(i, jj + 1); d = h01(i + 1, jj + 1)
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

@design
def tiger():
    j = job()
    def f(p):
        n = vnoise(p.au * 1.3, p.y, 0.12)
        ph = (p.y + 0.10 * p.au + 0.06 * n) / 0.105
        k = ph % 1.0
        w = 0.20 * (1 - smooth(p.au / 0.30)) + 0.05                       # stripes taper toward the middle
        return BLACK if abs(k - 0.5) < w and p.au > 0.03 + 0.05 * h01(math.floor(ph), 3) else ORANGE
    body(j, f, ribs=lambda p: BLACK if (p.y / 0.105) % 1.0 < 0.35 else ORANGE, gloss=1.0, cell=0.009)
    pegs(j, BLACK)
    return j.build()

def _cracks(x, y, g=0.105):
    """Distance to the nearest crack of a cell pattern (difference of the two nearest cell centres)."""
    i, jj = math.floor(x / g), math.floor(y / g); d = []
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            a, b = i + di, jj + dj
            cx = (a + 0.15 + 0.7 * h01(a, b, 11)) * g; cy = (b + 0.15 + 0.7 * h01(a, b, 12)) * g
            d.append(math.hypot(x - cx, y - cy))
    d.sort(); return d[1] - d[0]

@design
def lava():
    j = job()
    def f(p):
        k = _cracks(p.x, p.y)
        if k < 0.004: return glowf(EMBER)
        if k < 0.009: return glowf(ORANGE)
        if k < 0.015: return (90, 22, 12)
        return BLACK
    top_emit(j, f, 0.006)
    j.face(RIBS, shade(BLACK, 0.8)); j.face(BACK, BLACK); wood(j, BLACK, NECK + HEAD)
    j.face(FHOLES, EMBER, emit=True); pegs(j, ORANGE, emit=True)
    return j.build()

@design
def harlequin():
    j = job()
    def f(p):
        if p.e < 0.030: return BLACK
        if p.e < 0.040: return IVORY
        a = p.u / 0.080 + (p.y - BRIDGE_Y) / 0.120; b = p.u / 0.080 - (p.y - BRIDGE_Y) / 0.120
        return ORANGE if (math.floor(a) + math.floor(b)) % 2 == 0 else BLACK
    body(j, f, ribs=BLACK, gloss=0.0, cell=0.009)
    return j.build()

@design
def checker():
    j = job()
    def f(p):
        if p.e < 0.050:
            r = int(p.e / 0.025); k = int(p.a / 0.025)
            return ORANGE if (r + k) % 2 == 0 else BLACK
        if p.e < 0.060: return IVORY
        return CHEST
    body(j, f, ribs=BLACK, cell=0.0083)
    pegs(j, O_FIT)
    return j.build()

@design
def inlay():
    j = job()
    def f(p):
        e0, e1 = 0.018, 0.074
        if e0 <= p.e < e0 + 0.008 or e1 - 0.008 <= p.e < e1: return ORANGE
        if e0 + 0.008 <= p.e < e1 - 0.008:
            ec = (e0 + e1) / 2; per = 0.085; a = (p.a / per) % 1.0
            da = abs(a - 0.5) * per; de = abs(p.e - ec)
            if da / 0.024 + de / 0.018 < 1: return ORANGE
            a2 = abs(a - (0.0 if a < 0.5 else 1.0)) * per
            if math.hypot(a2, de) < 0.010: return IVORY
            return EBONY
        return CHEST
    body(j, f, ribs=CHEST, cell=0.008)
    pegs(j, O_FIT)
    return j.build()

def _clef(u, y, cx=0.165, cy=-0.515, R=0.074):
    """A bass clef on the treble side of the lower bout: a hooked curve from a dot, and two dots after it."""
    dx, dy = u - cx, y - cy
    if math.hypot(dx + 0.036, dy - 0.004) < 0.021: return True                 # the head dot
    r = math.hypot(dx, dy); ang = math.degrees(math.atan2(dy, dx))
    w = 0.010 + 0.008 * max(0.0, math.cos(math.radians(ang)))
    if abs(r - R * (1 - 0.0 * ang)) < w and (ang > -10 or ang < -100) and not (90 < ang < 175): pass
    # the hook: an arc from the top (about 150 deg) round the right side down to the bottom left
    if abs(r - R) < w and (-180 <= ang <= 150) and not (-180 <= ang < -115): return True
    for sy in (0.034, -0.020):
        if math.hypot(u - (cx + R + 0.036), y - (cy + sy)) < 0.012: return True
    return False

@design
def bass_clef():
    j = job()
    body(j, lambda p: IVORY if _clef(p.u, p.y) or 0.020 <= p.e < 0.030 else ORANGE, ribs=O_FIT, gloss=1.0, cell=0.0065)
    j.face(TAIL, IVORY); pegs(j, IVORY)
    return j.build()

@design
def ripples():
    j = job()
    def f(p):
        d = math.hypot(p.u, (p.y - BRIDGE_Y) * 0.92); k = d / 0.066
        s = 1 - min(1, d / 0.60)
        return ramp([(0, (150, 60, 30)), (1, EMBER)], s) if (k % 1.0) < 0.30 + 0.30 * s else CHEST
    body(j, f, ribs=CHEST, gloss=0.0, cell=0.009)
    return j.build()

@design
def racing():
    j = job()
    def f(p):
        if 0.068 <= p.au < 0.112: return ORANGE
        if 0.122 <= p.au < 0.136: return ORANGE
        return BLACK
    body(j, f, ribs=BLACK, back=BLACK, gloss=1.0, cell=0.007)
    wood(j, BLACK, NECK + HEAD); pegs(j, O_FIT); j.face(TAIL, O_FIT)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or [n for n in D if n != 'today']
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=3))
