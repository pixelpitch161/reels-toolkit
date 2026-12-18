from d1 import *


def flame_fn(n=8, length=0.6, base=0.06, seed=3, sway=0.35):
    """0 none / 1 flame / 2 core at (along 0..1 from the root, across 0..1 round the tube)."""
    rnd = [(h01(seed, i), h01(seed + 5, i), h01(seed + 9, i)) for i in range(n)]
    def at(along, across, shrink=1.0):
        if along < base * shrink: return True
        for i, (h, w, o) in enumerate(rnd):
            ln = length * (0.55 + 0.45 * h) * shrink
            if along > ln: continue
            a = along / ln
            cen = (i + 0.5) / n + sway / n * math.sin(a * 2.6 + o * 6.28) * a
            hw = (0.5 / n) * (0.95 * shrink) * (1 - a) ** 0.75
            d = abs((across - cen + 0.5) % 1.0 - 0.5)
            if d < hw: return True
        return False
    return lambda al, ac: 2 if at(al, ac, 0.55) else 1 if at(al, ac) else 0


@design
def garland():
    """Brass with indigo trim where real tubas carry their plates: a scalloped garland round the bell rim and guards over the outside of both bows."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    t0 = j.tubes[0]; Lbow = j._slen(t0) - t0.bands[-1].len
    def guard(c, a, b):
        e = min(c.s - a, b - c.s)
        if e < 0: return None
        need = 0.15 + 0.75 * max(0.0, 1 - e / 0.14) ** 1.5       # pointed ends
        o = outside(c)
        if o > need + 0.12: return LAC
        if o > need: return BLACK
    j.paint('bow', lambda c: guard(c, 0.10, Lbow - 0.08), ds=0.02, nk=4)
    La = j._slen(j.tubes[1])
    j.paint('arch', lambda c: guard(c, 0.06, La - 0.10), ds=0.02, nk=4)
    def gar(c):
        edge = 0.80 + 0.035 * abs(math.sin(4 * c.th))
        if c.t > edge + 0.012: return LAC
        if c.t > edge: return BLACK
    j.paint('bell', gar, ds=0.012, nk=4)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def engine():
    """The big wrap stays brass; the machinery (valve casings, every slide and crook) is indigo lacquer with nickel caps."""
    j = job(); calm_valves(j, cap=NICKEL)
    j.paint(['casings', 'tslides', 'loops', 'link', 'vslides'], lambda c: LAC)
    for tid, s in ((27, 0.03), (28, 0.03), (30, 0.03), (31, 0.03)):
        j.ferrule(tid, s, 0.03, NICKEL, grow=1.18)
    return j.build()


@design
def racing():
    """A racing stripe that follows the air path: down the middle of every big tube, round both bows and up the front of the bell, widening as the tube does."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        a = abs(c.th)
        if a < 0.50: return LAC
        if a < 0.68: return WHITE
    j.paint(BODY, f, ds=0.2, nk=6, chain='wrap')
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def two_face():
    """Split along the centre line of every tube: the outside of the loop indigo, the inside brass, a black pinstripe on the seam."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        o = outside(c)
        if c.tube == 8 and c.t > 0.5:
            pass
        if o > 0.1: return LAC
        if o > -0.1 and math.cos(c.th) > 0: return BLACK
    j.paint(BODY, f, ds=0.2, nk=6)
    j.paint('bell', lambda c: LAC if outside(c) < 0 else BRASS_HI, side='in', nk=2)
    return j.build()


@design
def helix():
    """An indigo ribbon wound round the tubing from the small end to the bell rim, its pitch growing with the tube."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        p = (W.turns(c) * 0.55 + W.th(c) / (2 * math.pi)) % 1.0
        if p < 0.42: return LAC
        if p < 0.50 or p > 0.92: return BLACK
    j.paint(BODY, f, ds=0.014, nk=5, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def flames():
    """Hot-rod flames licking back from the bell rim down the flare: indigo with pale cores on brass."""
    j = job(); calm_valves(j); j.skin('bell')
    fl = flame_fn(n=7, length=0.74, base=0.07, seed=5)
    PALE = (176, 168, 255)
    def f(c):
        v = fl(1 - c.t, (c.th / (2 * math.pi)) % 1.0)
        return PALE if v == 2 else LAC if v == 1 else None
    j.paint('bell', f, ds=0.012, nk=6)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: PALE)
    return j.build()


@design
def sunburst():
    """Indigo rays run down the bell from the rim and taper to points at the throat, the same rays showing inside the bell."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 8
    def f(c):
        k = smooth((c.t - 0.12) / 0.80)
        hw = (math.pi / N) * 0.92 * k
        d = abs((c.th + math.pi / N) % (2 * math.pi / N) - math.pi / N)
        if d < hw: return LAC
    j.paint('bell', f, ds=0.02, nk=8)
    j.paint('bell', f, ds=0.02, nk=8, side='in')
    return j.build()


@design
def chevrons():
    """Chevrons march along the air path and point the way the sound goes, growing with the tube until they fill the bell."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        v = (W.turns(c) * 1.1 + 0.9 * abs(c.th) / math.pi) % 1.0
        if v < 0.46: return LAC
    j.paint(BODY, f, ds=0.012, nk=6, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def checker():
    """Two-tone ska: a black-and-indigo chequered band round the bell and chequered collars at every joint, on brass."""
    j = job(); calm_valves(j, cap=BLACK); j.skin('bell')
    def f(c):
        if not (0.70 < c.t < 0.94): return None
        row = int((c.t - 0.70) / 0.08)
        col = int(((c.th / (2 * math.pi)) % 1.0) * 16)
        return LAC if (row + col) % 2 == 0 else BLACK
    j.paint('bell', f, ds=0.01, nk=4)
    def collar(a, b, n=8):
        def g(c):
            if not (a < c.s < b): return None
            row = int((c.s - a) / ((b - a) / 2)); col = int(((c.th / (2 * math.pi)) % 1.0) * n)
            return LAC if (row + col) % 2 == 0 else BLACK
        return g
    L0 = j._slen(j.tubes[0]); colL = j.tubes[0].bands[-1].len
    j.paint('bow', collar(L0 - colL - 0.06, L0 - colL + 0.06), ds=0.01, nk=3)
    j.paint('bow', collar(L0 - 0.13, L0 - 0.01), ds=0.01, nk=3)
    j.paint('bell', collar(0.02, 0.16, 10), ds=0.01, nk=3)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def starry():
    """Night sky: black at the bottom bow rising to indigo at the bell, scattered with pale stars; the inside of the bell glows gold like a moon."""
    j = job(); calm_valves(j, cap=BRASS_HI); j.skin('bell')
    STAR = Flat((255, 250, 220), emit=True)
    def f(c):
        y = c.ax[1]
        k = smooth((y + 0.62) / 1.25)
        h = h01(round(c.c[0] * 91), round(c.c[1] * 91), round(c.c[2] * 91))
        if h > 0.975: return STAR
        base = ramp([(0, (18, 16, 34)), (0.45, (46, 40, 128)), (1, (96, 86, 224))], k)
        g = 1.0 + (0.5 if c.lit > 0.84 else 0.18 if c.lit > 0.45 else 0.0)
        return shade(base, g)
    j.paint(BODY, f, ds=0.022, nk=3)
    j.paint('bell', lambda c: (255, 214, 120), side='in')
    j.paint(['rim'], lambda c: BRASS_HI)
    return j.build()


@design
def tempered():
    """Heat-blued tips: the bell rim, every slide crook and the valve fronts run through steel's temper colours (straw, copper, purple) into indigo."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    def tip(a, b, rev=False):
        def f(c):
            k = smooth((c.t - a) / (b - a)); k = 1 - k if rev else k
            return None if k <= 0 else ramp(TEMPER, step(k, 10))
        return f
    j.paint('bell', tip(0.55, 0.97), ds=0.015)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: COL)
    for legs, crook in (((27, 28), 29), ((30, 31), 32), ((2, 3), 4), ((5, 6), 7)):
        j.paint(list(legs), tip(0.25, 1.0), ds=0.02)
        j.paint(crook, lambda c: COL)
    j.paint('casings', tip(0.2, 0.9), ds=0.015)
    j.paint('lead', tip(0.55, 1.0), ds=0.02)
    return j.build()


@design
def halftone():
    """A fade made of rings: indigo bands round the bell that start hair-thin at the throat and thicken until they close up at the rim."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = smooth((c.t - 0.10) / 0.82)
        p = (c.t / 0.085) % 1.0
        if p < k * 1.02: return LAC
    j.paint('bell', f, ds=0.006)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def eclipse():
    """Black lacquer that turns to indigo up the bell: black body, the flare grading to indigo at the rim, brass rim, ferrules and valves."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = smooth((c.t - 0.18) / 0.70)
        base = mix((30, 28, 38), (96, 86, 224), step(k, 10))
        g = 1.0 + (0.6 if c.lit > 0.84 else 0.22 if c.lit > 0.45 else 0.0)
        return shade(base, g) if k > 0 else LAC_BLACK
    j.paint('bell', f, ds=0.02)
    j.paint(['bow', 'arch'], lambda c: LAC_BLACK)
    j.paint('bell', lambda c: LAC, side='in')
    joints(j)
    return j.build()


@design
def neon():
    """Black body traced in light: a glowing indigo line down the middle of every big tube, a glowing rim and a lit bell."""
    j = job(); calm_valves(j, cap=COL, paddle=COL); j.skin('bell')
    GLOW = Flat((150, 140, 255), emit=True); CORE = Flat((226, 222, 255), emit=True)
    def f(c):
        a = abs(c.th)
        if a < 0.16: return CORE
        if a < 0.42: return GLOW
        return LAC_BLACK
    j.paint(BODY, f, ds=0.2, nk=8)
    j.paint(['loops', 'tslides', 'link', 'lead', 'casings', 'vslides'], lambda c: LAC_BLACK)
    j.paint('rim', lambda c: GLOW)
    j.paint('bell', lambda c: Flat(mix((40, 34, 110), (150, 140, 255), smooth((c.t - 0.55) / 0.45)), emit=True), side='in', ds=0.02)
    return j.build()


@design
def sterling():
    """Silver plate with an indigo wash: silver body and slides, indigo lacquer inside the bell and on the valve casings, brass rim and ferrules."""
    j = job(); calm_valves(j, cap=BRASS); j.skin('bell')
    j.paint(BODY + ['loops', 'tslides', 'link', 'lead', 'vslides'], lambda c: LAC_SILVER)
    j.paint('casings', lambda c: LAC)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint(['rim'], lambda c: BRASS_HI)
    joints(j)
    return j.build()


@design
def serpent():
    """The tuba's ancestor was the serpent: indigo scales edged in brass along the whole wrap, growing with the tube, brass belly on the inside of the loop."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    T1c, T2c = (84, 74, 204), (112, 100, 244)
    def f(c):
        v = W.turns(c) * 5.0; row = math.floor(v); vf = v - row
        u = (W.th(c) / (2 * math.pi)) * 6 + 0.5 * (row % 2); col = math.floor(u); uf = u - col
        d = math.hypot((uf - 0.5) * 2, 1 - vf)
        if d > 0.98: return BRASS_DIM
        return T2c if d > 0.62 else T1c
    j.paint(BODY, f, ds=0.008, nk=6, chain='wrap')
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def high_tide():
    """Standing in water: indigo below a wavy waterline with a white crest, brass above."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        x, y = c.c[0], c.c[1]
        yw = -0.08 + 0.045 * math.sin(x * 9.0 + 0.6) + 0.02 * math.sin(x * 21.0)
        if y < yw - 0.035: return LAC if y > yw - 0.3 else LAC_DEEP
        if y < yw: return WHITE
    j.paint(['bow', 'bell', 'loops', 'tslides', 'link'], f, ds=0.012, nk=4)
    return j.build()


@design
def inner_glow():
    """All brass outside; the colour lives inside the bell, indigo at the lip deepening to near-black in the throat, with indigo valve paddles."""
    j = job(); calm_valves(j, cap=COL, paddle=COL); j.skin('bell')
    j.paint('bell', lambda c: mix((26, 22, 70), (120, 108, 250), step(smooth((c.t - 0.45) / 0.5), 8)), side='in', ds=0.02)
    j.face(THROAT, (14, 12, 40))
    j.paint('ring', lambda c: COL)
    return j.build()


if __name__ == '__main__':
    import sys
    names = [a for a in sys.argv[1:] if not a.startswith('-')] or list(D)
    for i in range(0, len(names), 4):
        show([(n, D[n]) for n in names[i:i + 4]], S + f'/d2_{i // 4}.png', cols=2)
