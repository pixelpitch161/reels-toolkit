"""Bass Guitar colour designs: the ultraviolet body today is already the fighter colour, so these move the purple
round the guitar's real parts (body, pickguard, headstock) with maple, chrome, white, black, gold or navy."""
import sys
from bassguitar import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def black_guard():
    j = job(); guard(j, BLACK); return j.build()

@design
def white_body():
    j = job(); body(j, WHITE); guard(j, UV); return j.build()

@design
def mirror_guard():
    j = job(); guard(j, CHROME); return j.build()

@design
def matching_head():
    j = job(); head(j, UV); guard(j, PEARL); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_uv():
    j = job(); body(j, BLACK); guard(j, UV); head(j, BLACK); return j.build()

@design
def uv_gold():
    j = job(); guard(j, GOLD); j.face(BRIDGE, GOLD); return j.build()

@design
def lilac():
    j = job(); body(j, LILAC); guard(j, UV); return j.build()

@design
def midnight():
    j = job(); body(j, NAVY); guard(j, UV_L); head(j, NAVY); return j.build()

@design
def tortoise():
    """A tortoiseshell pickguard on the purple body."""
    j = job()
    def f(p):
        k = 0.5 + 0.5 * math.sin(p.u * 40 + 3 * math.sin(p.w * 30)) * math.sin(p.w * 26 + 2 * math.sin(p.u * 33))
        return TORT_L if k > 0.72 else (110, 50, 20) if k > 0.5 else TORT_D
    guard(j, f, 0.016); return j.build()

# ------------------------------------------------------------ fades
@design
def uv_burst():
    """A sunburst: black round the edge into bright violet."""
    j = job(); body(j, lambda p: ramp([(0.0, BLACK), (0.05, UV_D), (0.12, UV), (0.22, UV_L)], p.e)); guard(j, BLACK); return j.build()

@design
def uv_to_magenta():
    j = job(); body(j, lambda p: mix(UV, MAGENTA, smooth(cl(p.v)))); return j.build()

@design
def black_light():
    """Black body with a glowing ultraviolet edge, like under a black light."""
    j = job(); body(j, lambda p: glow(UV_L) if p.e < 0.02 else glow(UV) if p.e < 0.045 else BLACK, sides=glow(UV)); guard(j, BLACK); head(j, BLACK)
    return j.build()

@design
def pale_burst():
    j = job(); body(j, lambda p: mix(UV, WHITE, smooth(cl(p.e / 0.25)))); guard(j, BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def checker():
    j = job(); body(j, lambda p: BLACK if (math.floor(p.u / 0.07) + math.floor(p.w / 0.07)) % 2 else UV); guard(j, WHITE); return j.build()

@design
def flames():
    j = job()
    def f(p):
        h = 0.32 + 0.12 * math.sin(p.w * 30) + 0.06 * math.sin(p.w * 71 + 1)
        d = h - p.v
        return (255, 220, 120) if d > 0.25 else MAGENTA if d > 0.1 else UV if d > 0 else BLACK
    body(j, f); guard(j, BLACK); return j.build()

@design
def sparkle():
    """Deep violet metal-flake with white sparkles."""
    j = job()
    def f(p):
        a, b = math.floor(p.u / 0.025), math.floor(p.w / 0.025)
        return WHITE if h01(a, b) > 0.86 else UV_L if h01(b, a) > 0.8 else UV_D
    body(j, f, cell=0.025); return j.build()



if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bg_{names[0]}.png', cols=3)
