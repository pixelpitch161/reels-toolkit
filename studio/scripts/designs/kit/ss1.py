"""Soprano Sax colour designs: gold lacquer today with pearl touches, and a hornet green fighter colour (its attacks are
a hornet swarm). A thin straight horn, so the colour runs down its length: body, neck, bell, keys and pearls."""
import sys
from sopranosax import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def green_bell():
    j = job(); sax(j, bell=GREEN, rim=GREEN); return j.build()

@design
def green_body():
    j = job(); sax(j, body=GREEN, neck=GREEN, bell=GREEN, rim=GOLD_HI); return j.build()

@design
def green_pearls():
    """Gold horn with glowing green pearl touches and a green rim."""
    j = job(); sax(j, pearls=EN(GREEN), rim=GREEN); lac(j, CUPS_P, GREEN_D); return j.build()

@design
def black_green():
    j = job(); sax(j, body=BLACK, neck=BLACK, bell=BLACK, rim=GREEN, keys=GREEN, rods=BLACK, pearls=EN(GREEN)); return j.build()

@design
def silver_green():
    j = job(); sax(j, body=SILVER, neck=SILVER, bell=GREEN, rim=SILVER, keys=SILVER, rods=SILVER); return j.build()

@design
def green_gold():
    j = job(); sax(j, body=GREEN, neck=GREEN, bell=GREEN, rim=GOLD_HI, keys=GOLD_HI, rods=GOLD); return j.build()

@design
def white_green():
    j = job(); sax(j, body=WHITE, neck=GREEN, bell=WHITE, rim=GREEN, keys=GREEN, rods=WHITE, pearls=EN(GREEN)); return j.build()

@design
def black_gold():
    j = job(); sax(j, body=BLACK, neck=GREEN, bell=GREEN, rim=GOLD_HI, keys=GOLD_HI, rods=GOLD); return j.build()

# ------------------------------------------------------------ fades
@design
def gold_to_green():
    j = job(); tube(j, lambda p: mix(GREEN, GOLD, smooth(cl(p.v * 1.2 - 0.1)))); return j.build()

@design
def green_to_black():
    j = job(); tube(j, lambda p: mix(GREEN, BLACK, smooth(cl(p.v * 1.3 - 0.15)))); sax(j, rods=BLACK, keys=BLACK, rim=GREEN); return j.build()

@design
def lime_glow():
    """A black horn whose bell glows lime green, brightest at the rim."""
    j = job(); sax(j, body=BLACK, neck=BLACK, keys=BLACK, rods=BLACK, pearls=EN(LIME))
    tube(j, lambda p: glow(mix(GREEN, LIME, cl((0.12 - p.v) / 0.12))) if p.v < 0.12 else None, parts=BELL); put(j, RIM, glow(MINT))
    return j.build()

@design
def neon_tube():
    """Green glowing from the bell up to the neck, the keys dark."""
    j = job(); tube(j, lambda p: glow(mix(LIME, GREEN_D, smooth(cl(p.v))))); sax(j, keys=BLACK, rods=BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def hornet():
    """Black and green hornet bands down the body."""
    j = job(); tube(j, lambda p: BLACK if frac(p.v * 9) < 0.42 else GREEN, cell=0.012); sax(j, keys=BLACK, rods=BLACK, rim=BLACK)
    return j.build()

@design
def hive():
    """A green honeycomb of hexagons on a black horn."""
    j = job()
    def f(p):
        x, y = p.a * 0.9, p.v * 20
        q = (2 / 3 * x) / 0.5; r = (-1 / 3 * x + math.sqrt(3) / 3 * y) / 0.5
        rq, rr = round(q), round(r); rs = round(-q - r)
        dq, dr, ds = abs(rq - q), abs(rr - r), abs(rs + q + r)
        if dq > dr and dq > ds: rq = -rr - rs
        elif dr > ds: rr = -rq - rs
        e = max(abs(q - rq), abs(r - rr), abs(q + r - rq - rr))
        return BLACK if e > 0.38 else GREEN
    tube(j, f, cell=0.008); sax(j, keys=BLACK, rods=BLACK); return j.build()

@design
def spiral():
    j = job(); tube(j, lambda p: GREEN if frac(p.v * 10 + p.a / (2 * math.pi)) < 0.5 else None, cell=0.01); return j.build()

@design
def sparkle():
    j = job()
    def f(p):
        k = h01(math.floor(p.a * 3), math.floor(p.v * 90))
        return WHITE if k > 0.93 else LIME if k > 0.8 else GREEN
    tube(j, f, cell=0.012); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ss_{names[0]}.png', cols=4)
