from tuba import *
D = {}
def design(fn): D[fn.__name__] = fn; return fn


@design
def lacquer():
    """Indigo lacquer the Bass Sax way: lacquered wrap and bell, brass ferrules and rim, gold wash inside the bell."""
    j = job(); calm_valves(j); j.skin('bell')
    j.paint(BODY, lambda c: LAC)
    j.paint('bell', lambda c: BRASS_HI, side='in')
    joints(j)
    return j.build()


@design
def bell_bloom():
    """Brass body; the bell flare grades ring by ring from brass at the throat to indigo at the rim, indigo inside."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        k = smooth((c.t - 0.22) / 0.62)
        return None if k <= 0 else ramp(TEMPER, k)
    j.paint('bell', f, ds=0.022)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint('rim', lambda c: BRASS_HI)
    return j.build()


@design
def long_note():
    """The colour travels with the air: brass at the small end of the wrap, turning through copper and purple to indigo at the bell rim."""
    j = job(); calm_valves(j); j.skin('bell')
    def f(c):
        return ramp(TEMPER, smooth((c.G - 0.08) / 0.84))
    j.paint(BODY, f, ds=0.03, chain='wrap')
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def dipped():
    """Dipped from below: indigo lacquer on the bottom bow that thins out up both columns into brass."""
    j = job(); calm_valves(j); j.skin('bell')
    y0, y1 = -0.30, 0.16
    def f(c):
        k = 1 - smooth((c.ax[1] - y0) / (y1 - y0))
        if k <= 0: return None
        return LAC if k >= 1 else mix(BRASS, LAC.at(c.lit), step(k, 8))
    j.paint(['bow', 'bell'], f, ds=0.025)
    return j.build()


@design
def twilight():
    """Brass on the side that catches the light, indigo in every tube's shadow side: the colour is the instrument's own shading."""
    j = job(); calm_valves(j); j.skin('bell')
    L = np.array([0.45, 1.0, 0.6]) / 1.25
    def f(c):
        lit = float(c.out @ L)
        k = smooth((0.35 - lit) / 0.9)
        return None if k <= 0.02 else mix(BRASS, COL, step(k, 6))
    j.paint(BODY + ['loops', 'tslides', 'link'], f, ds=0.2, nk=2)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def midnight():
    """Black lacquer body, indigo glowing inside the bell and on the valve block, brass rim and ferrules."""
    j = job(); calm_valves(j, cap=NICKEL); j.skin('bell')
    j.paint(BODY + ['lead'], lambda c: LAC_BLACK)
    j.paint('bell', lambda c: LAC, side='in')
    j.paint(['casings', 'tslides', 'loops', 'link'], lambda c: LAC)
    joints(j)
    return j.build()


if __name__ == '__main__':
    import sys
    names = sys.argv[1:] or list(D)
    show([(n, D[n]) for n in names], S + '/d1.png', cols=3)
