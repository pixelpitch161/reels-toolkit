from ti1 import *
for k in ('crest', 'hammered', 'steel_bowl'): D.pop(k)

CP = 'copper'          # marker: a bowl function returning CP means bright copper


def bowl2(j, fn, cell=0.025, collar=True):
    """As bowl, but the marker CP paints bright copper."""
    bowl(j, lambda c: (lambda r: cop(c) if r == CP else r)(fn(c)), cell, collar)


@design
def polished():
    """The kettle as polished copper should look, with every fitting in the fighter's steel blue."""
    j = job(); bowl2(j, lambda c: CP, cell=0.05); hoop(j, STEEL, 0.6); rods(j, STEEL, spec=0.6); legs(j, BLUE, spec=0.5); base(j, BLUE); j.face(PEDAL, STEEL, spec=0.5); return j.build()

@design
def silver_kettle():
    """A silver kettle in the fighter's pale steel, copper hoop and copper rods."""
    j = job(); bowl(j, lambda c: PALE, cell=0.05); hoop(j, COPPER); rods(j, COPPER); return j.build()

@design
def on_the_boil():
    """A steel kettle on the boil: the bottom glows red-hot through orange and copper, cooling to steel at the collar."""
    j = job()
    def f(c):
        if c.h > 0.6: return STEEL
        k = c.h / 0.6
        return Flat(ramp([(0.0, (255, 236, 170)), (0.25, (255, 150, 60)), (0.55, (200, 80, 40)), (0.8, (120, 70, 80)), (1.0, shade(STEEL, 0.9))], k), emit=True)
    bowl(j, f, cell=0.02); return j.build()

@design
def eclipse():
    """A navy head with a glowing white and steel corona round its edge, over a black kettle with a copper collar."""
    j = job(); facets(j, lambda c: BLACK, collar=False)
    head(j, lambda c: Flat(NAVY if c.rho < 0.72 else mix(WHITE, (170, 196, 255), (c.rho - 0.72) / 0.28), emit=True), nr=20); return j.build()

@design
def black_head():
    """A black head with a steel ring, polished copper kettle, steel hoop."""
    j = job(); bowl2(j, lambda c: CP, cell=0.05)
    head(j, lambda c: Flat(STEEL if 0.80 < c.rho < 0.90 else BLACK, emit=True), nr=20); hoop(j, STEEL, 0.6); return j.build()

@design
def studs():
    """A black band under the collar set with a row of steel studs, on polished copper."""
    j = job()
    def f(c):
        if 0.70 < c.h < 0.90:
            k = (c.az / 22.5) % 1.0
            return Flat(WHITE, emit=True) if (abs(k - 0.5) < 0.12 and abs(c.h - 0.80) < 0.035) else STEEL if (abs(k - 0.5) < 0.22 and abs(c.h - 0.80) < 0.07) else BLACK
        return CP
    bowl2(j, f, cell=0.014); return j.build()

@design
def chequer():
    """A chequered band of black and steel under the collar, polished copper below."""
    j = job()
    def f(c):
        if 0.66 < c.h < 0.92:
            return STEEL if (int((c.az + 180) / 15) + int((c.h - 0.66) / 0.13)) % 2 else BLACK
        return CP
    bowl2(j, f, cell=0.016); return j.build()

@design
def melon():
    """Twelve steel pinstripes running down the kettle to the bottom, as on a melon, on polished copper."""
    j = job(); bowl2(j, lambda c: STEEL if abs(((c.az + 15) % 30) - 15) < 2.2 else CP, cell=0.012); return j.build()

@design
def steel_frame():
    """A polished copper kettle on a steel-blue frame: legs, base, post and pedal; black hoop and rods."""
    j = job(); bowl2(j, lambda c: CP, cell=0.05); legs(j, STEEL, spec=0.6); base(j, BLUE, 0.6); j.face(POST, STEEL, spec=0.6); j.face(PEDAL, STEEL, spec=0.6)
    hoop(j, BLACK, 0.3); rods(j, BLACK, spec=0.3); return j.build()

@design
def copper_frame():
    """The reverse: a steel-blue kettle on a copper frame of legs, base and pedal."""
    j = job(); bowl(j, lambda c: STEEL, cell=0.05); legs(j, COPPER, spec=0.9); base(j, COPPER, 0.9); j.face(PEDAL, COPPER, spec=0.9); return j.build()

@design
def two_tone():
    """Split at the widest point: steel blue above, polished copper below."""
    j = job(); bowl2(j, lambda c: STEEL if c.h > 0.62 else CP, cell=0.02); return j.build()




@design
def swirl_head():
    """A steel and white spiral on the head, polished copper kettle."""
    j = job(); bowl2(j, lambda c: CP, cell=0.05)
    head(j, lambda c: Flat(STEEL if ((c.ang / TAU) - 1.4 * c.rho) % 1 < 0.5 else WHITE, emit=True), nr=22, na=4); return j.build()

@design
def star_head():
    """A five-pointed steel star on a white head, polished copper kettle with a steel hoop."""
    j = job(); bowl2(j, lambda c: CP, cell=0.05)
    def f(c):
        a = (c.ang - math.pi / 2) % (TAU / 5) - TAU / 10
        rr = 0.36 / math.cos(a) if False else 0.33 + 0.5 * (1 - abs(a) / (TAU / 10)) ** 2.2
        return Flat(STEEL if c.rho < rr * 0.98 else WHITE, emit=True)
    head(j, f, nr=22, na=4); hoop(j, STEEL, 0.6); return j.build()

@design
def net():
    """A diamond net of steel lines over polished copper, as a kettle in a wire basket."""
    j = job()
    def f(c):
        a = c.az / 24.0; b = c.h / 0.16
        return STEEL if min(abs(((a + b) % 1) - 0.5), abs(((a - b) % 1) - 0.5)) > 0.42 else CP
    bowl2(j, f, cell=0.012); return j.build()


D.pop('net')
TAU = 2 * math.pi
if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], '/home/claude/cd/ti_s2.png', cols=5)


