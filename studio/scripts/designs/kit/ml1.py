"""Mellophone colour designs: silver plate today and a royal blue fighter colour. The bell is the big shape from the
game's side view (and in the ball), so most designs work on the bell; the inside of the flare shows as the ball sways."""
import sys
from mellophone import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)
EN = lambda c: Flat(c, emit=True)
def front(p): return p.z > BZ                          # the side of the bell we see
def sy(p): return (p.y - BY)                           # height on screen from the bell's axis

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def blue_bell():
    j = job(); horn(j, None, bell_col=BLUE, inside_col=EN(BLUE_L)); return j.build()

@design
def blue_rim():
    j = job(); bell(j, lambda p: BLUE if p.t > 0.9 else None); put(j, BUTTONS, EN(BLUE)); inside(j, EN(BLUE)); return j.build()

@design
def silver_valves_blue():
    j = job(); horn(j, BLUE, inside_col=EN(BLUE_L), valves=SILVER_HI, caps=SILVER_HI); return j.build()

@design
def blue_slides():
    """Silver horn with the tubing loops in blue: the wrap reads as a blue frame round the valves."""
    j = job(); tubing(j, BLUE, braces=False); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_blue():
    j = job(); horn(j, BLACK, bell_col=lambda p: BLUE if p.t > 0.62 else BLACK, inside_col=EN(BLUE), valves=BLACK, caps=SILVER_HI)
    return j.build()

@design
def brass_blue():
    j = job(); horn(j, BRASS, bell_col=BLUE, inside_col=EN(GOLD), valves=BRASS, caps=BRASS, buttons=EN(CREAM)); return j.build()

@design
def gold_trim():
    j = job(); horn(j, BLUE, bell_col=lambda p: GOLD if p.t > 0.93 else BLUE, inside_col=EN(GOLD), valves=GOLD, caps=GOLD, buttons=EN(GOLD))
    return j.build()

@design
def white_corps():
    """A white drum-corps horn with a blue bell inside and a blue rim."""
    j = job(); horn(j, WHITE, bell_col=lambda p: BLUE if p.t > 0.93 else WHITE, inside_col=EN(BLUE), valves=SILVER_HI, caps=SILVER_HI)
    return j.build()

@design
def navy_silver():
    j = job(); horn(j, NAVY, bell_col=lambda p: SILVER_HI if p.t > 0.62 else NAVY, inside_col=EN(BLUE), valves=NAVY, buttons=EN(BLUE))
    return j.build()

# ------------------------------------------------------------ fades
@design
def silver_to_blue():
    j = job(); bell(j, lambda p: mix(SILVER, BLUE, smooth(cl((p.t - 0.45) / 0.5)))); inside(j, EN(BLUE)); return j.build()

@design
def blue_to_ice():
    j = job()
    def f(c): return mix(BLUE_D, BLUE, cl((c[0] - TX0) / (TX1 - TX0)))
    tubing(j, f); bell(j, lambda p: mix(BLUE, ICE, smooth(cl((p.t - 0.5) / 0.5)))); inside(j, EN(ICE)); return j.build()

@design
def black_to_blue():
    j = job()
    tubing(j, BLACK); lac(j, CASINGS, BLACK)
    bell(j, lambda p: mix(BLACK, BLUE, smooth(cl((p.t - 0.35) / 0.6)))); inside(j, EN(BLUE_L)); return j.build()

@design
def glowing_bell():
    """A navy horn whose bell glows electric blue from inside, brightest at the rim."""
    j = job(); horn(j, NAVY, valves=NAVY)
    bell(j, lambda p: glow(mix(BLUE, ICE, smooth(cl((p.t - 0.85) / 0.15)))) if p.t > 0.7 else NAVY)
    inside(j, glow(ICE)); j.face(THROAT, BLUE, emit=True); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def bands():
    j = job(); bell(j, lambda p: BLUE if frac(p.t * 7) < 0.4 and p.t > 0.25 else None); tubing(j, lambda c: None); return j.build()

@design
def flames():
    j = job()
    def f(p):
        tip = 0.8 + 0.1 * abs(math.sin(p.a * 5)) ** 0.6 + 0.02 * math.sin(p.a * 13)
        return BLUE if p.t > tip else BLUE_L if p.t > tip - 0.025 else BLACK
    horn(j, BLACK, bell_col=lambda p: None, valves=BLACK, caps=SILVER_HI); bell(j, f, cell=0.012)
    inside(j, EN(BLUE)); return j.build()

@design
def checker_rim():
    j = job()
    def f(p):
        if p.t < 0.86: return BLUE
        return WHITE if (math.floor(p.a * 14 / math.pi) + math.floor((p.t - 0.86) / 0.05)) % 2 else BLACK
    bell(j, f, cell=0.02); inside(j, EN(WHITE)); return j.build()

@design
def stars():
    """A blue bell with white stars on the side we see."""
    S = [star(*h, 0.038) for h in [(0.63, 0.04), (0.7, -0.11), (0.72, 0.13), (0.78, 0.0), (0.8, 0.24), (0.81, -0.25), (0.85, -0.1), (0.85, 0.12)]]
    j = job()
    def f(p):
        if front(p) and any(inpoly(p.x, sy(p), s) for s in S): return WHITE
        return BLUE
    bell(j, f, cell=0.015); inside(j, EN(BLUE_L)); return j.build()

@design
def sparkle():
    j = job()
    def f(p):
        k = h01(math.floor(p.a * 16), math.floor(p.t * 70))
        return WHITE if k > 0.95 else BLUE_L if k > 0.86 else BLUE
    horn(j, BLUE, inside_col=EN(BLUE_L)); bell(j, f, cell=0.012); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ml_{names[0]}.png', cols=3)
