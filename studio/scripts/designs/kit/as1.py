"""Alto Sax colour designs: lacquered brass with the fighter's violet, and black, white, silver, gunmetal or gold as a
third tone. The body tube with its row of key cups faces the viewer; the bell turns up to the right."""
import sys
from altosax import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def y(c): return c.c[1]
ALL = [BODY, BOW, NECK]
GUN = (70.0, 72.0, 84.0)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def violet_cups():
    j = job(); cups(j, VIO); return j.build()

@design
def violet_bell():
    j = job(); flare(j, VIO, VIO); tubes(j, RINGS[:1], VIO_D); return j.build()

@design
def violet_neck():
    j = job(); tubes(j, NECK, VIO); tubes(j, RINGS[-1:], VIO_D); return j.build()

@design
def violet_pearls():
    j = job(); faces(j, PEARL_ALL, VIO_L); faces(j, RODS, VIO_D); return j.build()

@design
def violet_lacquer():
    j = job(); tubes(j, ALL, VIO); flare(j, VIO, VIO_D); faces(j, GUARD, VIO_D); return j.build()

@design
def violet_bell_tube():
    j = job(); tubes(j, BOW, lambda c: VIO if y(c) > -0.62 else None); flare(j, VIO, VIO_D); faces(j, GUARD, VIO_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def gunmetal():
    j = job(); tubes(j, ALL, GUN); flare(j, GUN, VIO); cups(j, VIO); faces(j, GUARD + RODS, GUN); tubes(j, RINGS, VIO_L); return j.build()

@design
def royal():
    j = job(); tubes(j, ALL, VIO_D); flare(j, VIO_D, GOLD); faces(j, GUARD, VIO_D); tubes(j, RINGS, GOLD); cups(j, GOLD); return j.build()

@design
def white_violet():
    j = job(); tubes(j, ALL, WHITE); flare(j, WHITE, VIO); cups(j, VIO); faces(j, GUARD, WHITE); faces(j, RODS, VIO_D); return j.build()

@design
def silver_violet():
    j = job(); tubes(j, ALL, NICKEL); flare(j, VIO, VIO_L); faces(j, GUARD + RODS, NICKEL); tubes(j, NECK, VIO); return j.build()

@design
def black_violet_keys():
    j = job(); tubes(j, ALL, BLACK); flare(j, BLACK, VIO); faces(j, GUARD, BLACK); tubes(j, RINGS, VIO); faces(j, PEARL_ALL, VIO_L)
    return j.build()

@design
def half_split():
    j = job(); tubes(j, [BODY, NECK], VIO); tubes(j, BOW, BLACK); flare(j, BLACK, VIO); faces(j, GUARD, BLACK); tubes(j, RINGS, WHITE); return j.build()

# ------------------------------------------------------------ fades
@design
def violet_to_pink():
    j = job(); g = lambda yy: smooth(cl((yy + 0.8) / 1.5))
    tubes(j, ALL, lambda c: mix(VIO_D, PINK, g(y(c)))); flare(j, lambda p, i: mix(VIO_D, PINK, g(p[1])), PINK); faces(j, GUARD, lambda p, i: mix(VIO_D, PINK, g(p[1])))
    return j.build()

@design
def ultraviolet():
    j = job()
    tubes(j, ALL, lambda c: glow(VIO_L) if c.lit > 0.88 else glow(VIO) if c.lit > 0.0 else glow(VIO_D) if c.lit > -0.4 else glow(PLUM))
    j.face(FLARE_IN, VIO_L, emit=True); flare(j, VIO_D, None); faces(j, GUARD, PLUM); return j.build()

@design
def brass_to_violet():
    j = job(); g = lambda yy: smooth(cl((0.3 - yy) / 0.9))
    tubes(j, [BODY, BOW], lambda c: mix(BRASS, VIO, g(y(c))) if g(y(c)) > 0 else None); faces(j, GUARD, lambda p, i: mix(BRASS, VIO, g(p[1])))
    return j.build()

@design
def dusk():
    j = job(); col = lambda yy: ramp([(-0.85, PLUM), (-0.3, VIO_D), (0.2, VIO), (0.8, (255.0, 190.0, 120.0))], yy)
    tubes(j, ALL, lambda c: col(y(c))); flare(j, lambda p, i: col(p[1]), (255.0, 190.0, 120.0)); faces(j, GUARD, lambda p, i: col(p[1]))
    return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def galaxy():
    j = job()
    def f(c):
        u, v = math.floor(c.s / 0.035), math.floor(c.th * c.r / 0.035); h = h01(u, v, 3)
        if h > 0.9: return glow(WHITE)
        if h > 0.84: return glow(VIO_L)
        n = 0.5 + 0.5 * math.sin(c.s * 7 + c.th * 2) * math.sin(c.s * 3 - c.th)
        return mix(PLUM, VIO, n * 0.8)
    tubes(j, ALL, f, ds=0.014, nk=3); flare(j, PLUM, VIO); faces(j, GUARD, PLUM); return j.build()

@design
def lightning():
    j = job()
    def f(c):
        u = c.th / (2 * math.pi) * 4
        zig = abs(frac(c.s / 0.09) - 0.5) * 0.9
        if abs(frac(u + zig) - 0.5) < 0.15: return glow(VIO_L)
        if abs(frac(u + zig) - 0.5) < 0.22: return glow(VIO)
        return BLACK
    tubes(j, [BODY, BOW], f, ds=0.012, nk=4); tubes(j, NECK, BLACK); flare(j, BLACK, VIO); faces(j, GUARD, BLACK); return j.build()

@design
def zebra():
    j = job()
    def f(c):
        w = math.sin(c.s * 30 + 1.6 * math.sin(c.th * 3 + c.s * 6))
        return BLACK if w > 0.35 else VIO
    tubes(j, ALL, f, ds=0.012, nk=3); flare(j, VIO, BLACK); faces(j, GUARD, BLACK); return j.build()

@design
def harlequin():
    j = job()
    def f(c):
        u = c.s / 0.10 + c.th / (math.pi / 3); w = c.s / 0.10 - c.th / (math.pi / 3)
        return VIO if (math.floor(u) + math.floor(w)) % 2 else BLACK
    tubes(j, [BODY, BOW], f, ds=0.012, nk=3); flare(j, BLACK, VIO); faces(j, GUARD, BLACK); return j.build()

@design
def piano_band():
    j = job()
    def f(c):
        if -0.40 < y(c) < -0.20:
            k = frac(c.th / (2 * math.pi) * 14)
            if y(c) > -0.29 and frac(c.th / (2 * math.pi) * 14 + 0.5) < 0.32: return BLACK
            return WHITE if 0.08 < k < 0.97 else BLACK
        if -0.43 < y(c) <= -0.40 or -0.20 <= y(c) < -0.17: return VIO
        return VIO_D if y(c) < -0.43 else None
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); return j.build()

@design
def lava():
    j = job()
    def f(c):
        n = math.sin(c.s * 9 + 2 * math.sin(c.th * 2)) + math.sin(c.th * 3 - c.s * 5)
        if n > 0.9: return PINK
        if n > 0.6: return (255.0, 160.0, 220.0)
        return VIO_D
    tubes(j, ALL, f, ds=0.014, nk=3); flare(j, VIO_D, PINK); faces(j, GUARD, VIO_D); return j.build()

@design
def neon_rings():
    j = job()
    tubes(j, [BODY, BOW], lambda c: glow(VIO_L) if frac(c.s / 0.09) < 0.16 else BLACK, ds=0.012)
    tubes(j, NECK, BLACK); tubes(j, RINGS, glow(VIO)); flare(j, BLACK, VIO_L); faces(j, GUARD, BLACK); return j.build()

@design
def scales():
    j = job()
    def f(c):
        u = c.s / 0.05; v = c.th / (math.pi / 8) + 0.5 * (math.floor(u) % 2)
        du, dv = frac(u), frac(v) - 0.5
        if math.hypot(dv * 1.1, du - 0.1) > 0.62: return VIO_D
        return mix(VIO_L, VIO, cl(du * 1.4))
    tubes(j, [BODY, BOW], f, ds=0.010, nk=4); flare(j, VIO_D, VIO_L); faces(j, GUARD, VIO_D); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/as_{names[0]}.png', cols=3)
