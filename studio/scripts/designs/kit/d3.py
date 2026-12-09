from d2 import *
del D['high_tide']


def glossy(rgb, c, amt=1.0):
    """The lacquer's gloss strip on any colour (amt 0: none)."""
    g = 1.0 + amt * (0.50 if c.lit > 0.84 else 0.18 if c.lit > 0.45 else 0.0)
    return shade(rgb, g) if g > 1 else rgb


@design
def bell_bloom():
    """Brass body; the bell flare grades ring by ring from brass at the throat through copper and purple to indigo at the rim, indigo inside."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = smooth((c.t - 0.22) / 0.62)
        return None if k <= 0 else glossy(ramp(TEMPER, k), c, k * 0.8)
    j.paint('bell', f, ds=0.022)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: BRASS_HI)
    return j.build()


@design
def long_note():
    """The colour travels with the air: brass at the small end of the wrap, turning through copper and purple to indigo at the bell rim."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = smooth((c.G - 0.08) / 0.84)
        return glossy(ramp(TEMPER, k), c, k * 0.8)
    j.paint(BODY, f, ds=0.03, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def garland():
    """Brass with indigo trim where real tubas carry their plates: a scalloped garland round the bell rim and guards over the outside of both bows."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    t0 = j.tubes[0]; Lbow = j._slen(t0) - t0.bands[-1].len
    def guard(c, a, b):
        e = min(c.s - a, b - c.s)
        if e < 0: return None
        need = -0.12 + 0.95 * max(0.0, 1 - e / 0.22) ** 1.6      # pointed ends
        o = outside(c)
        if o > need + 0.13: return LAC
        if o > need: return BLACK
    j.paint('bow', lambda c: guard(c, 0.08, Lbow - 0.04), ds=0.012, nk=6)
    La = j._slen(j.tubes[1])
    j.paint('arch', lambda c: guard(c, 0.04, La - 0.06), ds=0.012, nk=6)
    def gar(c):
        a = ((c.th / (2 * math.pi)) * 8) % 1.0
        edge = 0.70 + 0.07 * (1 - (2 * a - 1) ** 2) ** 0.5          # eight round scallops hanging from the rim
        if c.t > edge + 0.014: return LAC
        if c.t > edge: return BLACK
    j.paint('bell', gar, ds=0.008, nk=8)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def royal():
    """The reverse: indigo lacquer all over, with a brass garland round the bell rim, brass bow guards, ferrules and valves."""
    j = job(); calm_valves(j); j.skin('bell')
    t0 = j.tubes[0]; Lbow = j._slen(t0) - t0.bands[-1].len; La = j._slen(j.tubes[1])
    def guard(c, a, b):
        e = min(c.s - a, b - c.s)
        if e < 0: return LAC
        need = -0.12 + 0.95 * max(0.0, 1 - e / 0.22) ** 1.6
        return BRASS if outside(c) > need else LAC
    j.paint('bow', lambda c: guard(c, 0.08, Lbow - 0.04), ds=0.012, nk=6)
    j.paint('arch', lambda c: guard(c, 0.04, La - 0.06), ds=0.012, nk=6)
    def gar(c):
        a = ((c.th / (2 * math.pi)) * 8) % 1.0
        edge = 0.70 + 0.07 * (1 - (2 * a - 1) ** 2) ** 0.5
        return BRASS_HI if c.t > edge else LAC
    j.paint('bell', gar, ds=0.008, nk=8)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    joints(j)
    return j.build()


@design
def racing():
    """A racing stripe that follows the air path: down the middle of every big tube, round both bows and up the front of the bell, widening as the tube does."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        a = abs(c.th)
        if a < 0.33: return LAC
        if 0.42 < a < 0.56: return LAC
    j.paint(BODY, f, ds=0.2, nk=12)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def helix():
    """An indigo ribbon wound round the tubing from the small end to the bell rim, its pitch growing with the tube."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        p = (W.turns(c) * 1.25 + W.th(c) / (2 * math.pi)) % 1.0
        if p < 0.36: return LAC
        if p < 0.42 or p > 0.94: return BLACK
    j.paint(BODY, f, ds=0.008, nk=8, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def flames():
    """Hot-rod flames licking back from the bell rim down the flare: indigo with pale cores on brass."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 5; PALE = (188, 180, 255)
    rnd = [(h01(7, i), h01(11, i)) for i in range(N)]
    def inside(al, ac, k):
        if al < 0.16 * k: return True
        u = ac * N; i = int(u) % N; x = u - int(u) - 0.5
        ln = (0.62 + 0.3 * rnd[i][0]) * k
        if al > ln: return False
        a = al / ln
        cen = 0.22 * math.sin(a * 3.0 + rnd[i][1] * 6.28) * a          # the tongue's curl
        hw = 0.46 * k * (1 - a ** 1.3) ** 0.9
        return abs(x - cen) < hw
    def f(c):
        al, ac = 1 - c.t, ((c.th + 0.25) / (2 * math.pi)) % 1.0
        if inside(al, ac, 0.5): return PALE
        if inside(al, ac, 1.0): return LAC
        if inside(al - 0.012, ac, 1.06) or inside(al, ac, 1.1): return BLACK
    j.paint('bell', f, ds=0.008, nk=10)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: PALE)
    return j.build()


@design
def sunburst():
    """Big-top bell: eight indigo gores run down from the rim and taper to points at the throat, with the same gores inside."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 8
    def f(c):
        k = smooth((c.t - 0.10) / 0.70) ** 0.8
        hw = (math.pi / N) * 0.56 * k
        d = abs((c.th + math.pi / N + 0.2) % (2 * math.pi / N) - math.pi / N)
        if d < hw: return LAC
    j.paint('bell', f, ds=0.02, nk=10)
    j.paint('bell', f, ds=0.02, nk=10, side='in')
    return j.build()


@design
def chevrons():
    """Chevrons march along the air path and point the way the sound goes, growing with the tube until they fill the bell."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        v = (W.turns(c) * 2.6 + 1.0 * abs(c.th) / math.pi) % 1.0
        if v < 0.40: return LAC
    j.paint(BODY, f, ds=0.006, nk=8, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def halftone():
    """A fade made of rings: indigo bands round the bell that start hair-thin at the throat and thicken until they close up at the rim."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 11
    def f(c):
        x = (c.t - 0.06) / 0.88
        if x < 0: return None
        i = math.floor(x * N); p = x * N - i
        duty = 0.12 + 0.88 * (i / (N - 1)) ** 1.1
        if p > 1 - duty: return LAC
    j.paint('bell', f, ds=0.004)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def twilight():
    """Two-tone by light: brass where each tube faces the light, indigo round its shadow side, blended across every tube."""
    j = job(); calm_valves(j); j.skin('bell')
    Dn = np.array([-0.55, 0.55, 0.62]); Dn /= np.linalg.norm(Dn)
    def f(c):
        k = smooth((0.55 - float(c.out @ Dn)) / 0.85)
        return None if k <= 0.02 else mix(BRASS, COL, step(k, 7))
    j.paint(BODY + ['loops', 'tslides', 'link'], f, ds=0.2, nk=4)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def serpent():
    """The tuba's ancestor was the serpent: overlapping indigo scales edged in brass along the whole wrap, growing with the tube."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap'); RHO = 0.80; NS = 6
    T1c, T2c = (78, 68, 190), (112, 100, 244)
    def f(c):
        v = W.turns(c) * 4.2; u0 = (W.th(c) / (2 * math.pi)) * NS
        for R in (math.floor(v), math.floor(v) + 1):          # the scale nearer the small end lies on top
            u = u0 + 0.5 * (R % 2); du = (u - math.floor(u) - 0.5)
            d = math.hypot(du * 1.25, (v - R) * 0.9) / RHO
            if d <= 1:
                if d > 0.84 and v > R - 0.2: return BRASS
                return T2c if d > 0.5 else T1c
        return T1c
    j.paint(BODY, f, ds=0.009, nk=6, chain='wrap')
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def white():
    """Marching white: a pearl-white body like a fibreglass sousaphone, indigo inside the bell and on the valve block, brass rim and ferrules."""
    j = job(); calm_valves(j, cap=BRASS); j.skin('bell')
    j.paint(BODY + ['lead'], lambda c: LAC_WHITE)
    j.paint(['casings', 'loops', 'tslides', 'link'], lambda c: LAC)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: BRASS_HI)
    joints(j)
    return j.build()


def star_at(x, y, R, r=0.42):
    """Inside a five-point star of outer radius R centred on the origin, one point up."""
    a = math.atan2(x, y) % (2 * math.pi / 5); a = abs(a - math.pi / 5)
    d = math.hypot(x, y)
    # edge from the outer tip (angle pi/5 from sector centre) to the inner corner (angle 0)
    x1, y1 = R * math.sin(math.pi / 5), R * math.cos(math.pi / 5); x0, y0 = 0.0, R * r
    px, py = d * math.sin(a), d * math.cos(a)
    return (x1 - x0) * (py - y0) - (y1 - y0) * (px - x0) > 0


@design
def stars_bars():
    """Parade dress: an indigo band round the upper bell carrying a ring of brass stars between white stripes, with matching cuffs at the joints."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    N = 8; t0, t1 = 0.50, 0.80
    Lb = j._slen(j.tubes[8])
    def f(c):
        if not (t0 - 0.05 < c.t < t1 + 0.05): return None
        if c.t < t0 or c.t > t1: return WHITE if (c.t < t0 - 0.018 or c.t > t1 + 0.018) is False else None
        u = ((c.th + 0.39) / (2 * math.pi) * N) % 1.0 - 0.5
        x = u * (2 * math.pi / N) * c.r; y = (c.t - (t0 + t1) / 2) * Lb
        if star_at(x, y, 0.062 * (c.r / 0.2) ** 0.6): return BRASS_HI
        return LAC
    j.paint('bell', f, ds=0.005, nk=12)
    def cuff(a, b):
        def g(c):
            if a < c.s < b: return LAC
            if a - 0.02 < c.s < b + 0.02: return WHITE
        return g
    L0 = j._slen(j.tubes[0]); colL = j.tubes[0].bands[-1].len
    j.paint('bow', cuff(L0 - colL - 0.05, L0 - colL + 0.05), ds=0.01)
    j.paint('bow', cuff(L0 - 0.12, L0 - 0.02), ds=0.01)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


if __name__ == '__main__':
    import sys
    names = [a for a in sys.argv[1:] if not a.startswith('-')] or list(D)
    for i in range(0, len(names), 4):
        show([(n, D[n]) for n in names[i:i + 4]], S + f'/d3_{i // 4}.png', cols=2)
