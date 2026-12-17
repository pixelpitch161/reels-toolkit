"""Bass Drum colour designs. Its fighter colour is its own slate shell, so the designs keep the slate and bring in white,
black, chrome, gold and red, mostly on the big front head that faces the camera (kick-drum logos, rings, a heartbeat line)."""
import sys
from bassdrum import *
D = {}
def design(f): D[f.__name__] = f; return f
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def h01(a, b): return frac(math.sin(a * 127.1 + b * 311.7) * 43758.5453)

@design
def today(): return job().build()

# ------------------------------------------------------------ plain and simple
@design
def slate_ring():
    """A slate logo ring on the white front head."""
    j = job(); head(j, lambda c: SLATE if 0.55 < c.rho < 0.72 else None); return j.build()

@design
def slate_head():
    """A slate front head with a white rim ring."""
    j = job(); head(j, lambda c: WHITE if 0.86 < c.rho < 0.93 else SLATE); return j.build()

@design
def blackout():
    """Its slate shell and white head with black hoops, lugs and beater."""
    j = job(); kit(j, hoops=BLACK, rims=BLACK, lugs=BLACK, beater=BLACK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def black_slate():
    """A black shell, slate hoops and a white head with a black ring."""
    j = job(); shell(j, BLACK); kit(j, hoops=SLATE, rims=SLATE_L); head(j, lambda c: BLACK if 0.62 < c.rho < 0.7 else None); return j.build()

@design
def white_slate():
    j = job(); shell(j, WHITE); kit(j, hoops=SLATE, rims=SLATE_D, lugs=SLATE); head(j, lambda c: SLATE if c.rho < 0.35 else None); return j.build()

@design
def slate_gold():
    """Slate shell and head with gold hoops and lugs."""
    j = job(); kit(j, hoops=GOLD, rims=GOLD, lugs=GOLD, beater=CREAM); head(j, lambda c: GOLD if 0.86 < c.rho < 0.92 else SLATE); return j.build()

@design
def black_head():
    """A black front head with a slate disc and chrome hardware."""
    j = job(); head(j, lambda c: SLATE if c.rho < 0.45 else WHITE if c.rho < 0.49 else BLACK); kit(j, hoops=BLACK); return j.build()

# ------------------------------------------------------------ fades
@design
def head_fade():
    """The front head fading from white at the top to slate at the bottom."""
    j = job(); head(j, lambda c: mix(SLATE, WHITE, smooth(cl(c.py * 0.6 + 0.5)))); return j.build()

@design
def head_vignette():
    """White in the middle of the head darkening to slate at the rim."""
    j = job(); head(j, lambda c: mix(WHITE, SLATE, smooth(cl((c.rho - 0.35) / 0.6)))); return j.build()

@design
def storm():
    """A dark slate head with a pale storm glow breaking through in the middle."""
    j = job(); head(j, lambda c: mix(SLATE_L, SLATE_D, smooth(cl(math.hypot(c.px + 0.2, c.py - 0.15) / 0.9)))); shell(j, SLATE_D); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def heartbeat():
    """A slate heartbeat line across the white head, for its Heartbeat."""
    j = job()
    pts = [(-0.95, 0), (-0.45, 0), (-0.36, 0.45), (-0.26, -0.5), (-0.18, 0.1), (-0.12, 0), (0.25, 0), (0.33, 0.45), (0.43, -0.5), (0.51, 0.1), (0.57, 0), (0.95, 0)]
    def dist(px, py):
        m = 9
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            dx, dy = bx - ax, by - ay; t = max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
            m = min(m, math.hypot(px - ax - t * dx, py - ay - t * dy))
        return m
    def f(c):
        return BLACK if dist(c.px, c.py) < 0.05 and c.rho < 0.88 else None
    head(j, f, nr=50, na=10); kit(j, hoops=SLATE_D); return j.build()

@design
def target():
    """Slate and white bullseye rings on the front head."""
    j = job(); head(j, lambda c: SLATE if int(c.rho * 6) % 2 == 0 else None, nr=30); return j.build()

@design
def port_logo():
    """A black port hole low on the head with a slate band across it, like a stage kick."""
    j = job()
    def f(c):
        if math.hypot(c.px - 0.35, c.py + 0.45) < 0.17: return BLACK
        if abs(c.py - 0.12) < 0.17: return SLATE if abs(c.py - 0.12) < 0.14 else BLACK
        return None
    head(j, f, nr=40, na=8); return j.build()

@design
def racing_stripes():
    """Two slate stripes down the white head."""
    j = job(); head(j, lambda c: SLATE if 0.12 < abs(c.px) < 0.32 else None, nr=26, na=6); return j.build()

@design
def steamroller():
    """Black and slate tread chevrons round the shell, for its Steamroller."""
    j = job(); shell(j, lambda p: BLACK if frac(p.a / (2 * math.pi) * 16 + abs(p.t - 0.5) * 1.2) < 0.45 else SLATE, cell=0.008); kit(j, hoops=BLACK); return j.build()

@design
def sparkle():
    """A slate sparkle wrap on the shell, with chrome flecks."""
    j = job(); shell(j, lambda p: WHITE if h01(math.floor(p.a * 20), math.floor(p.t * 12)) > 0.86 else SLATE_L if h01(math.floor(p.a * 20) + 3, math.floor(p.t * 12)) > 0.7 else SLATE, cell=0.01)
    return j.build()

@design
def red_heart():
    """A white head with a red heart in a slate ring, for its Heartbeat."""
    j = job()
    def f(c):
        x, y = c.px / 0.42, (c.py + 0.05) / 0.42
        if (x * x + y * y - 1) ** 3 - x * x * y ** 3 < 0: return RED
        return SLATE if 0.7 < c.rho < 0.8 else None
    head(j, f, nr=36, na=8); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/bd_{names[0]}.png', cols=4)
