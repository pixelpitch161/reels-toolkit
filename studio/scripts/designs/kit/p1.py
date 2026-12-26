from piano import *
D = {}
def design(f): D[f.__name__] = f; return f

L_BLUE = (78.0, 146.0, 242.0); L_NAVY = (24.0, 46.0, 112.0); L_BLACK = (18.0, 16.0, 22.0); L_PALE = (176.0, 212.0, 255.0)
L_WHITE = (226.0, 226.0, 222.0); L_GOLD = (212.0, 166.0, 74.0); L_DEEP = (14.0, 24.0, 62.0)
NAVY = (40.0, 76.0, 178.0)


def blue(k):
    """Black to blue through navy."""
    return ramp([(0, L_BLACK), (0.4, L_NAVY), (1, L_BLUE)], k)


def rimblue(k):
    return ramp([(0, BLACK), (0.45, (26, 50, 130)), (1, COL)], k)

# ------------------------------------------------------------ plain and simple
@design
def lining():
    j = job(); lid(j, lambda p: L_BLUE); inner(j, COL)
    return j.build()

@design
def case():
    j = job(); rim(j, lambda p: COL); j.face(WALLS + CHEEKS, COL, spec=1.0)
    return j.build()

@design
def lacq():
    j = job(); lacquer(j, COL); lid(j, lambda p: (52, 104, 190)); inner(j, (60, 116, 210)); j.face(DESK + SHELF, COL)
    return j.build()

@design
def plate():
    j = job(); j.face(BOARD, COL); j.face(STRUTS, (150, 200, 255)); j.face(HOLES, (16, 30, 80), emit=True)
    return j.build()

@design
def glow():
    j = job()
    lid(j, lambda p: ramp([(0, (150, 200, 255)), (0.25, L_BLUE), (0.6, L_NAVY), (1, L_BLACK)], smooth(p.U * 1.15)))
    j.face(RIM_IN, (120, 180, 255), emit=True); j.face(HOLES, (170, 215, 255), emit=True)
    return j.build()

@design
def legs():
    j = job(); j.face(LEGS, COL, spec=1.0); j.face(RIM_TOP, COL, spec=1.0); j.face(DESK + SHELF, COL)
    lid(j, lambda p: L_BLUE if p.e < 0.03 else None)
    return j.build()

# ------------------------------------------------------------ with a third tone
@design
def white():
    j = job(); lacquer(j, WHITE); lid(j, lambda p: L_BLUE); inner(j, COL, top=WHITE); j.face(DESK + SHELF, WHITE)
    return j.build()

@design
def walnut():
    j = job(); lacquer(j, WALNUT, spec=0.4)
    rim(j, lambda p: shade(WALNUT, 0.86 + 0.28 * h01(int(p.h * 9), 3) * (0.6 + 0.4 * math.sin(p.s * 23 + 6 * h01(int(p.h * 9))))))
    lid(j, lambda p: L_BLUE); inner(j, COL, top=shade(WALNUT, 1.2)); j.face(DESK + SHELF, WALNUT)
    return j.build()

@design
def neon():
    j = job()
    G = Flat((130.0, 190.0, 255.0), emit=True)
    lid(j, lambda p: G if p.e < 0.032 else None, cell=0.008)
    rim(j, lambda p: G if p.h > 0.86 or p.h < 0.10 else None)
    j.face(RIM_TOP, (130, 190, 255), emit=True); j.face(STRUTS, (130, 190, 255), emit=True); j.face(BOARD, (20, 22, 34)); j.face(HOLES, COL, emit=True)
    j.face(PEDALS, (130, 190, 255), emit=True)
    return j.build()

@design
def goldline():
    j = job()
    lid(j, lambda p: L_GOLD if 0.035 <= p.e < 0.055 else L_BLUE if p.e >= 0.055 else None)
    rim(j, lambda p: BRASS if 0.40 <= p.h < 0.60 else None)
    j.face(RIM_TOP, BRASS, spec=1.0)
    return j.build()

@design
def tuxedo():
    j = job(); rim(j, lambda p: WHITE); j.face(WALLS + CHEEKS, WHITE, spec=1.0); lid(j, lambda p: L_BLUE); inner(j, COL, top=WHITE)
    return j.build()

# ------------------------------------------------------------ fades
@design
def lid_fade():
    j = job(); lid(j, lambda p: blue(smooth(p.U * 1.05)))
    return j.build()

@design
def lid_fade_rev():
    j = job(); lid(j, lambda p: blue(smooth(1.05 - p.U * 1.05))); inner(j, COL)
    return j.build()

@design
def rim_fade():
    j = job(); rim(j, lambda p: rimblue(smooth(1.08 - p.S * 1.15)))
    j.face(WALLS + CHEEKS, COL, spec=1.0)
    return j.build()

@design
def tail_fade():
    j = job()
    def k(z): return smooth((z - ZT) / (ZF - ZT) * 1.1)
    rim(j, lambda p: rimblue(k(p.z))); lid(j, lambda p: blue(k(p.z)))
    j.face(WALLS[:1] + CHEEKS, COL, spec=1.0)
    j.paint_quads([126], lambda c: rimblue(k(c.z)), 0.03)
    return j.build()

@design
def rise():
    j = job()
    rim(j, lambda p: rimblue(smooth(p.h * 0.75)))
    lid(j, lambda p: ramp([(0, L_BLUE), (0.55, (130, 184, 255)), (1, L_PALE)], smooth(p.U)))
    inner(j, COL)
    return j.build()

@design
def board_fade():
    j = job()
    def f(c):
        k = smooth((ZF - c.z) / (ZF - ZT) * 1.25 - 0.1)
        return ramp([(0, GOLD), (0.4, (150, 160, 150)), (1, COL)], k)
    j.paint_quads(BOARD, f, 0.03)
    j.paint_quads([i for i in STRUTS if abs(j.m['faces'][i]['n'][1]) > 0.9], lambda c: shade(f(c), 0.84), 0.03)
    return j.build()

@design
def bars():
    j = job()
    def f(p):
        per = UMAX / 9; k = p.u / per; duty = 0.10 + 0.86 * p.U
        return L_BLUE if (k % 1.0) > 1 - duty else None
    lid(j, f, cell=0.008)
    return j.build()

@design
def burst():
    j = job(); lid(j, lambda p: ramp([(0, L_BLACK), (0.3, L_NAVY), (0.75, L_BLUE), (1, (120, 180, 255))], smooth(p.e / 0.30)))
    return j.build()

# ------------------------------------------------------------ patterns and decals
BLACKS = {0, 1, 3, 4, 5}        # which of the seven white keys have a black key on their right

@design
def keys_lid():
    j = job()
    def f(p):
        n = 13; w = UMAX / n; k = p.u / w; i = int(k); fr = k - i
        if p.V > 0.42:
            for b in (i - 1, i):
                if b >= 0 and b % 7 in BLACKS and abs(k - (b + 1)) < 0.30 and b + 1 < n: return L_BLUE
        if fr < 0.07 or fr > 0.93: return (60, 60, 70)
        return L_WHITE
    lid(j, f, cell=0.008)
    return j.build()

@design
def keys_rim():
    j = job()
    def f(p):
        w = 0.052; k = p.s / w; i = int(k); fr = k - i
        if p.h > 0.36:
            for b in (i - 1, i):
                if b >= 0 and b % 7 in BLACKS and abs(k - (b + 1)) < 0.30: return COL
        if fr < 0.09 or fr > 0.91: return (70, 70, 80)
        return WHITE
    rim(j, f, cell=0.006)
    return j.build()

@design
def belt():
    j = job()
    def f(p):
        if 0.30 <= p.h < 0.70: return COL
        if 0.20 <= p.h < 0.27 or 0.73 <= p.h < 0.80: return WHITE
    rim(j, f, cell=0.01)
    lid(j, lambda p: L_WHITE if 0.030 <= p.e < 0.042 else L_BLUE if 0.055 <= p.e < 0.10 else None, cell=0.008)
    return j.build()

@design
def coach():
    j = job()
    lid(j, lambda p: L_BLUE if 0.035 <= p.e < 0.050 or 0.068 <= p.e < 0.078 else None, cell=0.008)
    rim(j, lambda p: COL if 0.74 <= p.h < 0.84 or 0.60 <= p.h < 0.66 else None, cell=0.008)
    j.face(LEGS, COL, spec=1.0)
    return j.build()

@design
def stave():
    j = job()
    NOTES = [(0.10, 0), (0.20, 1), (0.30, 2), (0.40, 3), (0.50, 4), (0.60, 5), (0.70, 6), (0.80, 7), (0.90, 8)]
    def f(p):
        if p.e < 0.03: return L_BLUE
        sp = 0.085; u0 = UMAX * 0.5 - 2 * sp            # five lines along the lid, the lowest nearest the hinge
        for V, st in NOTES:
            nu = u0 + st * sp / 2; dv = (p.v - (ZT + 0.12 + V * (ZF - ZT - 0.2)))
            if (dv / 0.045) ** 2 + ((p.u - nu) / 0.034) ** 2 < 1: return L_PALE
            if 0.030 <= dv < 0.044 and nu <= p.u < nu + 0.26 and V > 0.3: return L_PALE
        for n in range(5):
            if abs(p.u - (u0 + n * sp)) < 0.008 and p.e > 0.05: return (120, 170, 250)
        return L_NAVY
    lid(j, f, cell=0.008)
    return j.build()

@design
def nocturne():
    j = job()
    def f(p):
        g = 0.07; i, jj = math.floor(p.u / g), math.floor(p.v / g)
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                a, b = i + di, jj + dj
                if h01(a, b, 7) < 0.36:
                    su = (a + 0.2 + 0.6 * h01(a, b, 1)) * g; sv = (b + 0.2 + 0.6 * h01(a, b, 2)) * g
                    du, dv = abs(p.u - su), abs(p.v - sv); big = h01(a, b, 3) < 0.3
                    if max(du, dv) < 0.008 or (big and ((du < 0.008 and dv < 0.026) or (dv < 0.008 and du < 0.026))): return (255, 250, 230)
        mu, mv = UMAX * 0.70, ZF - 0.22
        if math.hypot(p.u - mu, p.v - mv) < 0.085 and math.hypot(p.u - mu - 0.04, p.v - mv - 0.035) > 0.078: return (250, 226, 150)
        return ramp([(0, L_BLACK), (0.5, L_NAVY), (1, L_BLUE)], smooth(p.U * 1.1 - 0.05))
    lid(j, f, cell=0.008)
    return j.build()

@design
def checker():
    j = job()
    def f(p):
        if 0.25 <= p.h < 0.75:
            return COL if (int((p.h - 0.25) / 0.25) + int(p.s / 0.043)) % 2 == 0 else WHITE
        if 0.19 <= p.h < 0.25 or 0.75 <= p.h < 0.81: return COL
    rim(j, f, cell=0.0072)
    lid(j, lambda p: L_BLUE)
    return j.build()

@design
def harlequin():
    j = job()
    def f(p):
        if p.e < 0.028: return L_GOLD
        a = p.u / 0.14 + p.v / 0.20; b = p.u / 0.14 - p.v / 0.20
        return L_BLUE if (math.floor(a) + math.floor(b)) % 2 == 0 else L_BLACK
    lid(j, f, cell=0.008)
    return j.build()

@design
def fan():
    j = job()
    def f(p):
        ang = math.atan2(p.u + 0.02, p.v - (ZT - 0.10)); k = ang / math.radians(6.2)
        if p.e < 0.028: return L_BLUE
        return ramp([(0, L_NAVY), (1, L_BLUE)], smooth(p.V)) if math.floor(k) % 2 == 0 else L_BLACK
    lid(j, f, cell=0.008)
    return j.build()

@design
def awning():
    j = job()
    lid(j, lambda p: L_BLUE if (p.i // 2) % 2 == 0 else L_WHITE)
    rim(j, lambda p: COL if int(p.s / 0.105) % 2 == 0 else WHITE)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    print(show([(n, D[n]()) for n in names], S + '/' + sys.argv[1], cols=4))
