"""Soprillo Sax colour designs: gold lacquer today with pearl touches, and a bright yellow fighter colour (its attacks are
live-wire run rings, a lasso, a small world and its 33 centimetres). A short fat cone that fills the ball, so the body
itself is the canvas: bands, fades, tape-measure ticks and stripes read even in a fight."""
import sys
from soprillo import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def yellow_body():
    j = job(); sax(j, body=YEL, rim=GOLD_HI); return j.build()

@design
def yellow_bell():
    """Gold horn with the bell end dipped in yellow."""
    j = job(); tube(j, lambda p: YEL if p.v < 0.3 else None, cell=0.012); sax(j, rim=YEL); return j.build()

@design
def yellow_pearls():
    j = job(); sax(j, pearls=EN(YEL), pads=YEL_D, rim=YEL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_yellow():
    j = job(); sax(j, body=BLACK, rim=YEL, keys=YEL, pads=BLACK, rods=YEL_D, neck=YEL, pearls=EN(YEL)); return j.build()

@design
def yellow_black():
    j = job(); sax(j, body=YEL, rim=BLACK, keys=BLACK, pads=BLACK, rods=BLACK, neck=BLACK); return j.build()

@design
def white_yellow():
    j = job(); sax(j, body=WHITE, rim=YEL, keys=YEL, rods=YEL_D, neck=YEL, pearls=EN(YEL)); return j.build()

@design
def silver_yellow():
    """Silver plate with a yellow bell end and yellow pearls."""
    j = job(); sax(j, body=SILVER, keys=SILVER, rods=SILVER, neck=SILVER, pearls=EN(YEL)); tube(j, lambda p: YEL if p.v < 0.22 else None, cell=0.012); sax(j, rim=YEL)
    return j.build()

# ------------------------------------------------------------ fades
@design
def gold_to_yellow():
    j = job(); tube(j, lambda p: mix(YEL, GOLD, smooth(cl(p.v * 1.2 - 0.1))), cell=0.012); return j.build()

@design
def yellow_to_black():
    j = job(); tube(j, lambda p: mix(YEL, BLACK, smooth(cl(p.v * 1.3 - 0.15))), cell=0.012); sax(j, keys=BLACK, rods=BLACK, rim=LEMON, pads=BLACK)
    return j.build()

@design
def sunrise():
    """Amber at the neck warming to bright lemon at the bell."""
    j = job(); tube(j, lambda p: ramp([(0, LEMON), (0.5, YEL), (1, AMBER)], p.v), cell=0.012); sax(j, keys=WHITE, rods=GOLD_HI, rim=WHITE); return j.build()

@design
def live_glow():
    """A black horn glowing yellow from the bell up, like its live wire."""
    j = job(); sax(j, keys=BLACK, rods=BLACK, pads=BLACK, neck=BLACK)
    tube(j, lambda p: glow(mix(LEMON, YEL, cl(p.v / 0.35))) if p.v < 0.35 else glow(mix(YEL_D, BLACK, cl((p.v - 0.35) / 0.3))), cell=0.012); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def tape_measure():
    """A yellow tape measure: black centimetre ticks down the side, for its 33 centimetres."""
    j = job()
    def f(p):
        if abs(p.a + 0.55) > 0.5: return YEL
        k = frac(p.v * 33); w = 0.62 if round(p.v * 33) % 5 == 0 else 0.3
        return BLACK if k < 0.18 and abs(p.a + 0.55) > 0.5 - w else YEL
    tube(j, f, cell=0.006); sax(j, keys=BLACK, rods=BLACK, rim=BLACK, pads=BLACK); return j.build()

@design
def caution():
    """Yellow and black caution-tape stripes slanting round the body."""
    j = job(); tube(j, lambda p: BLACK if frac(p.v * 7 + p.a / 2.2) < 0.5 else YEL, cell=0.008); sax(j, keys=BLACK, rods=BLACK, rim=YEL, pads=BLACK)
    return j.build()

@design
def live_wire():
    """A black horn with a glowing yellow zigzag running from neck to bell."""
    j = job()
    def f(p):
        z = -0.75 + 0.9 * (2 * abs(frac(p.v * 3) - 0.5) - 0.5)
        return glow(LEMON) if abs(p.a - z) < 0.14 else BLACK
    tube(j, f, cell=0.006); sax(j, keys=YEL, rods=BLACK, rim=YEL, pads=BLACK, neck=YEL); return j.build()

@design
def lasso():
    """Gold horn with a rope coiled round its middle, for its lasso."""
    j = job()
    def f(p):
        if not 0.38 < p.v < 0.6: return YEL if p.v < 0.38 else None
        k = frac(p.v * 40 + p.a / (2 * math.pi)); return ROPE if k < 0.55 else shade(ROPE, 0.65)
    tube(j, f, cell=0.006); sax(j, rim=YEL); return j.build()

@design
def bands():
    """Black, yellow and white bands like a racing sleeve."""
    j = job(); tube(j, lambda p: BLACK if p.v < 0.2 else YEL if p.v < 0.3 else WHITE if p.v < 0.34 else YEL if p.v < 0.44 else BLACK, cell=0.008)
    sax(j, keys=YEL, rods=BLACK, rim=YEL, pads=BLACK, neck=YEL); return j.build()

@design
def spiral():
    j = job(); tube(j, lambda p: YEL if frac(p.v * 4 + p.a / (2 * math.pi)) < 0.45 else BLACK, cell=0.008); sax(j, keys=YEL, rods=BLACK, pads=BLACK, rim=YEL)
    return j.build()

@design
def sparkle():
    j = job()
    def f(p):
        k = h01(math.floor(p.a * 6), math.floor(p.v * 60))
        return WHITE if k > 0.93 else LEMON if k > 0.78 else YEL
    tube(j, f, cell=0.008); sax(j, keys=GOLD_HI); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/sq_{names[0]}.png', cols=4)
