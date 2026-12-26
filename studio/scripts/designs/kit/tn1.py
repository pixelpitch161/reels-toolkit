"""Turntables colour designs: the deck's own black plinth, black vinyl, gold label and white glove with the fighter's lime,
and white, silver or grey as a third tone. The record is the biggest round canvas, then the plinth and the glove."""
import sys
from turntables import *
D = {}
def design(f): D[f.__name__] = f; return f

def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def glow(c): return Flat(c, emit=True)
def grooves(col, p, k=0.12):
    """Fine groove rings so a coloured record still reads as vinyl."""
    return shade(col, 1 - k) if frac(p.r * 22) < 0.35 else col

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def lime_label():
    j = job(); j.face([LABEL], LIME); return j.build()

@design
def lime_vinyl():
    j = job(); record(j, lambda p: grooves(LIME_D if p.r > 0.97 else LIME, p, 0.18)); j.face(REC_RIM + REC_EDGE + REC_EDGE2, LIME_D)
    j.face([LABEL], WHITE); return j.build()

@design
def lime_plinth():
    j = job(); j.face(PLINTH, LIME_D); j.face(PLINTH_SIDES, shade(LIME_D, 0.6)); return j.build()

@design
def lime_glove():
    j = job(); j.face(GLOVE, LIME); return j.build()

@design
def lime_strobe():
    j = job(); j.face(STROBE_LIT, LIME, emit=True); j.face(STROBE_DARK, LIME_D); j.face(LIGHT, LIME, emit=True); return j.build()

@design
def lime_arm():
    j = job(); j.face(ARM + HEAD, LIME); j.face(WEIGHT + ARM_BASE, LIME_D); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def white_deck():
    j = job(); j.face(PLINTH, WHITE); j.face(PLINTH_SIDES, (200.0, 200.0, 204.0)); j.face([LABEL], LIME); j.face(GLOVE, LIME)
    j.face(SLEEVE, WHITE); return j.build()

@design
def silver_deck():
    j = job(); plinth(j, lambda u, v, x, z: mix(SILVER, (170.0, 172.0, 180.0), h01(int(v * 50)))); j.face(PLINTH_SIDES, (140.0, 142.0, 150.0))
    j.face([LABEL], LIME); j.face(STROBE_LIT, LIME); j.face(ARM_BASE + WEIGHT, BLACK); return j.build()

@design
def track_sleeve():
    j = job()
    j.paint_quads(SLEEVE, lambda c: LIME if c.x > -0.43 else (WHITE if frac(c.x / 0.09) < 0.22 else (LIME if frac(c.x / 0.09) < 0.44 else None)), 0.015)
    j.face([LABEL], LIME); return j.build()

@design
def splatter():
    j = job()
    def f(p):
        best = None
        for k in range(26):
            a = h01(k, 1) * 2 * math.pi; r = 0.3 + 0.65 * h01(k, 2); s = 0.03 + 0.06 * h01(k, 3)
            cx, cz = RX + r * RR * math.cos(a), RZ + r * RR * math.sin(a)
            wob = 1 + 0.35 * math.sin(5 * math.atan2(p.z - cz, p.x - cx) + k)
            if math.hypot(p.x - cx, p.z - cz) < s * wob: best = LIME if k % 3 else WHITE
        return grooves(best, p) if best else None
    record(j, f, nr=24, na=6); return j.build()

@design
def split_vinyl():
    j = job(); record(j, lambda p: grooves(LIME if math.cos(p.a - 0.6) > 0 else VINYL, p)); j.face([LABEL], WHITE); return j.build()

@design
def picture_disc():
    j = job()
    def f(p):
        if p.r > 0.94: return VINYL
        return LIME if frac(p.a / (2 * math.pi) * 16) < 0.5 else (BLACK if p.r < 0.6 else WHITE)
    record(j, f, nr=16, na=8); j.face([LABEL], BLACK); return j.build()

# ------------------------------------------------------------ fades
@design
def vinyl_fade():
    j = job(); record(j, lambda p: grooves(ramp([(0.0, LIME_L), (0.45, LIME), (1.0, VINYL)], cl((p.r - 0.33) / 0.67)), p))
    j.face([LABEL], LIME_L); return j.build()

@design
def glow_grooves():
    j = job()
    def f(p):
        k = frac(p.r * 9)
        return glow(mix(LIME, VINYL, cl(p.r - 0.3))) if k < 0.16 and p.r > 0.36 else VINYL
    record(j, f, nr=32); j.face([LABEL], LIME, emit=True); return j.build()

@design
def plinth_fade():
    j = job(); plinth(j, lambda u, v, x, z: ramp([(0.0, PLINTHC), (0.5, LIME_D), (1.0, LIME)], cl(0.5 * v + 0.5 * (1 - u))))
    j.face(PLINTH_SIDES, shade(LIME_D, 0.55)); return j.build()

@design
def neon_deck():
    j = job(); j.face(PLINTH_SIDES + FEET, BLACK)
    def f(u, v, x, z):
        e = min(x - PX0, PX1 - x, z - PZ0, PZ1 - z)
        if e < 0.018: return glow(LIME)
        if e < 0.05: return mix(LIME_D, BLACK, cl((e - 0.018) / 0.032))
        return BLACK
    plinth(j, f, 0.012); j.face(STROBE_LIT, LIME, emit=True); j.face([LABEL], LIME, emit=True); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def smiley():
    j = job()
    def f(p):
        if p.r > 0.95: return BLACK
        dx = (p.x - RX) / RR; dz = (p.z - RZ) / RR
        for ex in (-0.33, 0.33):
            if ((dx - ex) / 0.11) ** 2 + ((dz + 0.30) / 0.2) ** 2 < 1: return BLACK
        rr = math.hypot(dx, dz)
        if dz > 0.05 and abs(rr - 0.60) < 0.07 and abs(dx) < 0.55: return BLACK
        return LIME
    record(j, f, nr=24, na=6); j.face([LABEL], LIME); j.face(LABEL_C, BLACK); return j.build()

@design
def spiral():
    j = job()
    def f(p):
        k = frac(p.a / (2 * math.pi) * 2 + p.r * 3.2)
        return LIME if k < 0.5 else VINYL
    record(j, f, nr=24, na=8); j.face([LABEL], WHITE); return j.build()

@design
def bullseye():
    j = job()
    def f(p):
        b = int(p.r * 7)
        return [LIME, WHITE, BLACK][b % 3] if p.r < 0.97 else VINYL
    record(j, f, nr=28); j.face([LABEL], LIME); return j.build()

@design
def checker():
    j = job(); plinth(j, lambda u, v, x, z: WHITE if (int(math.floor(x / 0.08)) + int(math.floor(z / 0.08))) % 2 else BLACK, 0.02)
    j.face(PLINTH_SIDES, LIME_D); j.face([LABEL], LIME); j.face(GLOVE, LIME); return j.build()

@design
def hazard():
    j = job(); plinth(j, lambda u, v, x, z: LIME if frac((x + z) / 0.12) < 0.5 else BLACK, 0.012)
    j.face(PLINTH_SIDES, BLACK); j.face([LABEL], WHITE); return j.build()

@design
def ripples():
    j = job()
    def f(u, v, x, z):
        r = math.hypot(x - RX, z - RZ) / RR
        k = frac((r - 1) * 5)
        return LIME if (k < 0.2 and r > 1.0) else PLINTHC
    plinth(j, f, 0.01); j.face([LABEL], LIME); j.face(STROBE_LIT, LIME); return j.build()

@design
def camo():
    j = job()
    def vn(x, z, sc):
        x /= sc; z /= sc; i, k = math.floor(x), math.floor(z); fx, fz = smooth(x - i), smooth(z - k)
        a = h01(i, k); b = h01(i + 1, k); c = h01(i, k + 1); d = h01(i + 1, k + 1)
        return (a * (1 - fx) + b * fx) * (1 - fz) + (c * (1 - fx) + d * fx) * fz
    def f(u, v, x, z):
        n = 0.65 * vn(x, z, 0.11) + 0.35 * vn(x + 3, z + 7, 0.05)
        return LIME_D if n > 0.62 else (GREY if n > 0.48 else ((34.0, 40.0, 30.0) if n > 0.34 else BLACK))
    plinth(j, f, 0.012); j.face(PLINTH_SIDES, BLACK); j.face([LABEL], LIME); j.face(GLOVE, LIME_L); return j.build()

@design
def sparkle():
    j = job()
    def f(p):
        cell = (int(p.r * 40), int((p.a + math.pi) * 30))
        hv = h01(cell[0], cell[1], 5)
        if hv > 0.93: return glow(LIME)
        if hv > 0.88: return glow(WHITE)
        return grooves(VINYL, p)
    record(j, f, nr=40, na=10); j.face([LABEL], LIME); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/tn_{names[0]}.png', cols=3)
