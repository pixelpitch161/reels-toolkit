from d3 import *
del D['flames']; del D['chevrons']
LAC_WHITE2 = Lac((248, 246, 240), hi=(255, 255, 255), mid=(255, 254, 250), spec=0.3)


@design
def racing():
    """A racing stripe that follows the air path: down the middle of every big tube, round both bows and up the front of the bell, with a pinstripe either side."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        a = abs(c.th)
        if a < 0.24: return LAC
        if 0.34 < a < 0.44: return LAC
    j.paint(BODY, f, ds=0.2, nk=14)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    return j.build()


@design
def helix():
    """An indigo ribbon wound round the tubing from the small end to the bell rim, its pitch growing with the tube."""
    j = job(); calm_valves(j); j.skin('bell')
    W = Wind(j, 'wrap')
    def f(c):
        p = (W.turns(c) * 1.25 + W.th(c) / (2 * math.pi)) % 1.0
        if p < 0.30: return LAC
        if p < 0.35: return BLACK
    j.paint(BODY, f, ds=0.008, nk=8, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def sunburst():
    """Big-top bell: six indigo gores run down from the rim and taper to points at the throat, with the same gores inside."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 6
    def f(c):
        k = smooth((c.t - 0.08) / 0.66) ** 0.8
        hw = (math.pi / N) * 0.52 * k
        d = abs((c.th + math.pi / N) % (2 * math.pi / N) - math.pi / N)
        if d < hw: return LAC
    j.paint('bell', f, ds=0.02, nk=10)
    j.paint('bell', f, ds=0.02, nk=10, side='in')
    return j.build()


@design
def rank():
    """Sergeant's stripes: three indigo chevrons on the front of the bell stack, pointing up and growing with the flare."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    def f(c):
        if abs(c.th) > 1.9: return None
        v = (c.t - 0.16) / 0.14 + 1.15 * abs(c.th) / math.pi
        i = math.floor(v); p = v - i
        if 0 <= i < 3:
            if p < 0.50: return LAC
            if p < 0.60: return BLACK
    j.paint('bell', f, ds=0.006, nk=10)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def twilight():
    """Two-tone by light: brass where each tube faces the light, indigo round its shadow side, blended across every tube."""
    j = job(); calm_valves(j); j.skin('bell')
    Dn = np.array([-0.62, 0.50, 0.60]); Dn /= np.linalg.norm(Dn)
    def f(c):
        k = smooth((0.80 - float(c.out @ Dn)) / 0.75)
        return None if k <= 0.02 else glossy(mix(BRASS, COL, step(k, 7)), c, 0)
    j.paint(BODY + ['loops', 'tslides', 'link'], f, ds=0.2, nk=4)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def white():
    """Marching white: a pearl-white body like a fibreglass sousaphone, indigo inside the bell and on the valve block, brass rim and ferrules."""
    j = job(); calm_valves(j, cap=BRASS); j.skin('bell')
    j.paint(BODY + ['lead'], lambda c: LAC_WHITE2)
    j.paint(['casings', 'loops', 'tslides', 'link'], lambda c: LAC)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: BRASS_HI)
    joints(j)
    return j.build()


@design
def stars_bars():
    """Parade dress: an indigo band round the bell stack carrying a ring of brass stars between white stripes, with matching cuffs at the joints."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    N = 5; t0, t1 = 0.24, 0.47
    Lb = j._slen(j.tubes[8])
    def f(c):
        if not (t0 - 0.022 < c.t < t1 + 0.022): return None
        if c.t < t0 or c.t > t1: return WHITE
        u = ((c.th + math.pi / N) / (2 * math.pi) * N) % 1.0 - 0.5
        x = u * (2 * math.pi / N) * c.r; y = (c.t - (t0 + t1) / 2) * Lb
        if not star_at(x, y, 0.080): return BRASS_HI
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


@design
def golden_bell():
    """The reverse of the bloom: an indigo lacquer body whose colour drains away up the bell, leaving the flare bare brass."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = 1 - smooth((c.t - 0.20) / 0.55)
        return None if k <= 0 else glossy(ramp(TEMPER, k), c, k * 0.9)
    j.paint('bell', f, ds=0.022)
    j.paint(['bow', 'arch'], lambda c: LAC)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    joints(j, bell=False)
    return j.build()


@design
def dusk():
    """Dusk from top to bottom: bare brass at the bell, sinking through indigo to black lacquer at the bottom bow."""
    j = job(); calm_valves(j); j.skin('bell')
    STOPS = [(0.0, (26, 24, 36)), (0.30, (60, 52, 160)), (0.52, (104, 92, 236)), (0.70, (176, 110, 150)), (0.84, BRASS)]
    def f(c):
        k = (c.ax[1] + 0.62) / 1.30
        if k >= 0.84: return None
        return glossy(ramp(STOPS, k), c, 1 - smooth((k - 0.5) / 0.34))
    j.paint(BODY + ['loops', 'tslides', 'link'], f, ds=0.022)
    return j.build()


if __name__ == '__main__':
    import sys
    names = [a for a in sys.argv[1:] if not a.startswith('-')] or list(D)
    for i in range(0, len(names), 4):
        show([(n, D[n]) for n in names[i:i + 4]], S + f'/d4_{i // 4}.png', cols=2)
