from timpani import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi


def keep_copper(c):
    return None


# ------------------------------------------------------------ metals: the copper kettle against steel
@design
def steel_bowl():
    """The whole kettle in the fighter's steel, hammered facets kept; copper collar and rods."""
    j = job(); facets(j, lambda c: met(copper_tone(c, STEEL)), collar=False); rods(j, COPPER); return j.build()

@design
def steel_fittings():
    """Copper kettle as it is; every fitting in blued steel enamel: hoop, rods, legs, base, pedal."""
    j = job(); hoop(j, STEEL, spec=0.6); rods(j, STEEL, spec=0.6); legs(j, BLUE, spec=0.5); base(j, BLUE); j.face(PEDAL, STEEL, spec=0.5); return j.build()

@design
def gunmetal():
    """A gunmetal kettle with a copper hoop, copper rods and a copper collar."""
    j = job(); facets(j, lambda c: copper_tone(c, GUN), collar=False); hoop(j, COPPER); rods(j, COPPER); return j.build()

@design
def hammered():
    """The hammered facets in two metals, scattered like a beaten kettle: copper and the fighter's steel."""
    j = job(); facets(j, lambda c: met(copper_tone(c, STEEL)) if h01(c.fi) < 0.45 else None); return j.build()

@design
def collar_band():
    """Copper kettle with a broad steel-blue band under the collar, edged with a black line."""
    j = job(); bowl(j, lambda c: STEEL if 0.72 < c.h <= 1.01 else BLACK if 0.67 < c.h <= 0.72 else cop(c), cell=0.025); return j.build()

# ------------------------------------------------------------ fades and dips
@design
def dipped():
    """Dipped from below: the kettle's bottom in steel-blue enamel with a straight line across, copper above."""
    j = job(); bowl(j, lambda c: STEEL if c.h < 0.5 else cop(c), cell=0.025); return j.build()

@design
def rising():
    """Copper at the collar, cooling down the kettle through steel to deep navy at the bottom."""
    j = job(); bowl(j, lambda c: ramp([(0.0, NAVY), (0.35, BLUE), (0.65, STEEL), (0.85, COPPER), (1.0, COPPER)], c.h), cell=0.025); return j.build()

@design
def tempered():
    """Heat-blued steel, as a tempered blade: blue at the bottom through purple and straw to copper at the collar."""
    j = job(); bowl(j, lambda c: ramp([(0.0, NAVY), (0.3, BLUE), (0.55, (130, 96, 150)), (0.75, STRAW), (0.92, COPPER), (1.0, COPPER)], c.h), cell=0.025); return j.build()

@design
def storm():
    """Storm cloud: a black kettle lightening to the fighter's steel at the collar, with a glowing head."""
    j = job(); bowl(j, lambda c: ramp([(0.0, BLACK), (0.6, GUN), (1.0, STEEL)], c.h), cell=0.025)
    head(j, lambda c: Flat(mix(WHITE, (200, 220, 255), c.rho * 0.9), emit=True)); return j.build()

# ------------------------------------------------------------ shapes from the bowl
@design
def gores():
    """Eight gores like a globe's, copper and steel, meeting at the bottom of the kettle."""
    j = job(); bowl(j, lambda c: STEEL if int(((c.az + 22.5) % 360) // 45) % 2 else cop(c), cell=0.022); return j.build()

@design
def rings():
    """Three steel rings round the kettle, wider toward the collar, on copper."""
    j = job()
    bowl(j, lambda c: STEEL if (0.80 < c.h < 0.92) or (0.55 < c.h < 0.63) or (0.32 < c.h < 0.37) else cop(c), cell=0.02); return j.build()

@design
def crest():
    """A steel shield on the front of the kettle under the gauge, edged in black."""
    j = job()
    def f(c):
        if abs(c.az) > 60: return None
        x = c.az / 40.0; y = (c.h - 0.42) / 0.36
        inside = abs(x) < 1 and y < 1 and (y > -1 + abs(x) ** 2 * 0.0) and (y > -0.2 or abs(x) < (y + 1.2) / 1.0)
        edge = abs(x) < 1.12 and y < 1.1 and (y > -0.32 or abs(x) < (y + 1.42) / 1.0)
        return STEEL if inside else BLACK if edge else None
    bowl(j, f, cell=0.018); return j.build()

@design
def enamelware():
    """An enamel kettle: steel-blue enamel with a white collar and a black rim, like a camping pot."""
    j = job(); bowl(j, lambda c: BLUE if c.h < 0.86 else WHITE if c.h < 0.97 else BLACK, cell=0.022); hoop(j, BLACK, spec=0.3); rods(j, CHROME); return j.build()

# ------------------------------------------------------------ the head
@design
def steel_head():
    """A synthetic head in the fighter's steel blue with a white ring near its edge, copper kettle as it is."""
    j = job(); head(j, lambda c: Flat(WHITE, emit=True) if 0.78 < c.rho < 0.86 else Flat(STEEL, emit=True)); return j.build()

@design
def moon_head():
    """Night kettle: navy enamel bowl and a pale moon of a head with soft steel craters."""
    j = job(); bowl(j, lambda c: NAVY, cell=0.03)
    head(j, lambda c: Flat(mix(CREAM, STEEL, 0.55), emit=True) if (math.hypot(c.px - 0.3, c.py - 0.2) < 0.18 or math.hypot(c.px + 0.35, c.py + 0.25) < 0.13) else Flat(CREAM, emit=True))
    hoop(j, CHROME); return j.build()

@design
def target():
    """Head as a target in steel and white rings; copper kettle as it is."""
    j = job(); head(j, lambda c: Flat(STEEL if int(c.rho * 5) % 2 == 0 else WHITE, emit=True), nr=20); return j.build()

# ------------------------------------------------------------ black third tone
@design
def black_tie():
    """A black kettle with a copper collar, chrome fittings and steel-blue legs and pedal."""
    j = job(); facets(j, lambda c: BLACK, collar=False); legs(j, STEEL, spec=0.6); base(j, STEEL, 0.6); j.face(PEDAL, STEEL, spec=0.6); return j.build()

@design
def noir():
    """All black but for the fighter's steel: the hoop, the rods and a pinstripe under the collar."""
    j = job(); bowl(j, lambda c: STEEL if 0.84 < c.h < 0.88 else BLACK, cell=0.015); hoop(j, STEEL); rods(j, STEEL); legs(j, BLACK, spec=0.3); return j.build()

@design
def thunder():
    """A bolt of the fighter's steel down the front of a black kettle, glowing at its edges."""
    j = job()
    def f(c):
        if abs(c.az) > 70: return BLACK
        x = c.az / 70.0; y = c.h
        # a three-stroke bolt from the collar to the bottom
        cx = 0.25 - 0.9 * (1 - y) if y > 0.55 else -0.25 + 0.9 * (0.55 - y) * 1.1 if y > 0.25 else 0.08 - 0.6 * (0.25 - y)
        d = abs(x - cx)
        return Flat(WHITE, emit=True) if d < 0.06 else STEEL if d < 0.13 else BLACK
    bowl(j, f, cell=0.016); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], '/home/claude/cd/ti_s1.png', cols=5)
