"""Contrabass Clarinet colour designs: silver paperclip with gold pads today, and a sea teal fighter colour (its attacks
are a foghorn, a fog bank, a motorboat and a ship's horn, so a few designs go nautical)."""
import sys
from contrabassclarinet import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)

@design
def today(): return job().build()

def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

# ------------------------------------------------------------ plain and simple
@design
def teal_body():
    j = job(); horn(j, body=TEAL, bell=TEAL, crook=TEAL); return j.build()

@design
def teal_bell():
    """Silver horn with a teal bell and loop."""
    j = job(); horn(j, bell=TEAL); tube(j, lambda p: TEAL if p.run < 0 else None); return j.build()

@design
def teal_pads():
    j = job(); horn(j, pads=TEAL_HI, rods=TEAL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_teal():
    j = job(); horn(j, body=BLACK, bell=BLACK, crook=BLACK, pads=TEAL_HI, rods=SILVER_HI, pin=BLACK); return j.build()

@design
def white_teal():
    j = job(); horn(j, body=WHITE, bell=TEAL, crook=TEAL, pads=TEAL, rods=TEAL, pin=TEAL_D); return j.build()

@design
def teal_brass():
    j = job(); horn(j, body=TEAL, bell=BRASS, crook=BRASS, pads=BRASS, rods=BRASS); return j.build()

@design
def navy_teal():
    """Navy runs, a teal loop and bell, silver keys."""
    j = job(); horn(j, body=NAVY, bell=TEAL, crook=NAVY, pads=SILVER_HI); tube(j, lambda p: TEAL if p.run < 0 else None, parts=BODY); return j.build()

# ------------------------------------------------------------ fades
@design
def deep_sea():
    """Dark teal at the bottom rising to bright aqua at the top."""
    j = job(); tube(j, lambda p: ramp([(0, TEAL_D), (0.5, TEAL), (1, AQUA)], cl(p.h * 1.1)), cell=0.015); horn(j, crook=AQUA, pads=SILVER_HI); return j.build()

@design
def silver_to_teal():
    """Silver at the mouthpiece end, turning teal along the tube to the bell."""
    j = job(); tube(j, lambda p: mix(SILVER, TEAL, smooth(cl(p.s * 1.3 - 0.15))), cell=0.015); return j.build()

@design
def fog_bank():
    """Teal below fading into white fog over the top, for its fog bank."""
    j = job(); tube(j, lambda p: mix(TEAL, FOG, smooth(cl((p.h - 0.35) * 2.2))), cell=0.015); horn(j, crook=FOG, pads=TEAL); return j.build()

@design
def ships_horn():
    """A black horn whose bell glows teal from inside, for its ship's horn beam."""
    j = job(); horn(j, body=BLACK, bell=TEAL_D, crook=BLACK, pads=TEAL, rods=BLACK, pin=BLACK, throat=glow(AQUA))
    tube(j, lambda p: glow(mix(AQUA, TEAL, cl((p.s - SB) / (1 - SB)))) if p.s > SB else None, parts=BELL); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def sea_level():
    """The sea washes halfway up the runs in a wavy teal line, silver above."""
    j = job()
    def f(p):
        w = 0.42 + 0.03 * math.sin(p.x * 60)
        return (TEAL_D if p.h < w - 0.22 else TEAL) if p.h < w else (WHITE if p.h < w + 0.025 else None)
    tube(j, f, cell=0.01); return j.build()

@design
def lighthouse():
    """Teal and white lighthouse bands with a glowing lamp in the bell."""
    j = job(); tube(j, lambda p: TEAL if frac(p.h * 6) < 0.5 else WHITE, cell=0.012); horn(j, crook=TEAL, pads=SILVER_HI, throat=glow((255, 236, 150))); return j.build()

@design
def hull():
    """A ship's hull: teal below a black boot stripe, white topsides."""
    j = job(); tube(j, lambda p: TEAL if p.h < 0.38 else BLACK if p.h < 0.44 else WHITE, cell=0.012); horn(j, crook=BLACK, pads=TEAL_D, rods=SILVER); return j.build()

@design
def rope():
    """Rope wound round the teal runs like a ship's rail."""
    j = job()
    def f(p):
        k = frac(p.h * 30 + p.a / (2 * math.pi))
        return (ROPE if k < 0.5 else shade(ROPE, 0.7)) if 0.62 < p.h < 0.8 else TEAL
    tube(j, f, cell=0.008); horn(j, pads=BRASS); return j.build()

@design
def verdigris():
    """Old copper with teal sea patina creeping up from the bottom."""
    j = job()
    def f(p):
        n = h01(math.floor(p.x * 60), math.floor(p.y * 40)) * 0.35 + 0.15 * math.sin(p.y * 23 + p.x * 40)
        return TEAL if n + (0.55 - p.h) > 0.2 else COPPER
    tube(j, f, cell=0.012); horn(j, crook=COPPER, pads=BRASS, rods=COPPER); return j.build()

@design
def sonar():
    """Glowing teal pads like sonar dots on a black horn."""
    j = job(); horn(j, body=BLACK, bell=BLACK, crook=BLACK, rods=TEAL_D, pin=BLACK); put(j, PADS, glow(AQUA)); return j.build()

@design
def buoy():
    """Black and teal buoy stripes, a red cap on the loop."""
    j = job(); tube(j, lambda p: RED if p.h > 0.95 else TEAL if frac(p.h * 3) < 0.5 else BLACK, cell=0.012); horn(j, pads=SILVER_HI); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/ck_{names[0]}.png', cols=4)
