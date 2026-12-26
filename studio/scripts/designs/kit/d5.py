from d4 import *


@design
def sunburst():
    """Petal bell: six indigo petals hang from the rim and taper to points halfway down the bell, with the same petals inside."""
    j = job(); calm_valves(j); j.skin('bell')
    N = 6
    def f(c):
        k = smooth((c.t - 0.36) / 0.50) ** 0.7
        hw = (math.pi / N) * 0.62 * k
        d = abs((c.th + math.pi / N) % (2 * math.pi / N) - math.pi / N)
        if d < hw: return LAC
    j.paint('bell', f, ds=0.012, nk=10)
    def g(c):
        k = smooth((c.t - 0.36) / 0.50) ** 0.7
        d = abs((c.th + math.pi / N) % (2 * math.pi / N) - math.pi / N)
        return LAC if d < (math.pi / N) * 0.62 * k else BRASS_HI
    j.paint('bell', g, ds=0.02, nk=10, side='in')
    return j.build()


@design
def rank():
    """Sergeant's stripes: three indigo chevrons on the front of the bell, pointing up and growing with the flare."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    def f(c):
        if abs(c.th) > 1.45: return None
        v = (c.t - 0.36) / 0.115 + 3.0 * abs(c.th) / math.pi
        i = math.floor(v); p = v - i
        if 1 <= i < 4:
            if p < 0.52: return LAC
            if p < 0.62: return BLACK
    j.paint('bell', f, ds=0.005, nk=10)
    j.paint('bell', lambda c: LAC, side='in')
    return j.build()


@design
def stars_bars():
    """Parade dress: an indigo band round the bell stack carrying a ring of brass stars between white stripes, with matching cuffs at the joints."""
    j = job(); calm_valves(j, cap=COL); j.skin('bell')
    N = 6; t0, t1 = 0.24, 0.46
    Lb = j._slen(j.tubes[8])
    def f(c):
        if not (t0 - 0.022 < c.t < t1 + 0.022): return None
        if c.t < t0 or c.t > t1: return WHITE
        u = ((c.th) / (2 * math.pi) * N) % 1.0 - 0.5
        x = u * (2 * math.pi / N) * c.r; y = (c.t - (t0 + t1) / 2) * Lb
        if not star_at(x, y, 0.072): return BRASS_HI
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


ORDER = [
    ('Plain and simple', [
        ('inner_glow', 'Inner glow'), ('engine', 'Indigo engine'), ('lacquer', 'Indigo lacquer'), ('royal', 'Royal'), ('garland', 'Garland and guards')]),
    ('With a third tone', [
        ('midnight', 'Midnight'), ('eclipse', 'Eclipse'), ('sterling', 'Sterling'), ('white', 'Marching white'), ('neon', 'Neon')]),
    ('Fades', [
        ('bell_bloom', 'Bell bloom'), ('golden_bell', 'Golden bell'), ('long_note', 'Long note'), ('dipped', 'Dipped'), ('dusk', 'Dusk'),
        ('tempered', 'Heat-blued'), ('twilight', 'Twilight'), ('halftone', 'Ring fade')]),
    ('Patterns and decals', [
        ('racing', 'Racing stripe'), ('two_face', 'Two-face'), ('sunburst', 'Petal bell'), ('rank', 'Sergeant'), ('checker', 'Two-tone ska'),
        ('stars_bars', 'Parade dress'), ('helix', 'Ribbon'), ('starry', 'Starry night'), ('serpent', 'Serpent')]),
]

if __name__ == '__main__':
    import sys
    names = [a for a in sys.argv[1:] if not a.startswith('-')] or list(D)
    for i in range(0, len(names), 4):
        show([(n, D[n]) for n in names[i:i + 4]], S + f'/d5_{i // 4}.png', cols=2)
