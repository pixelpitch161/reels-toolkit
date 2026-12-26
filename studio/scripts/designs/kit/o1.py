"""Organ designs, first batch."""
from organ import *
D = {}
def design(f): D[f.__name__] = f; return f
TAU = 2 * math.pi
def ev(cols, k):
    n = len(cols) - 1
    return ramp([(i / n, c) for i, c in enumerate(cols)], min(1.0, max(0.0, k)))
Y0, Y1 = -0.094, 0.34
def H(P): return (P.y - Y0) / (Y1 - Y0)                 # height on the front, 0 at the pipe mouths .. 1 at the tallest top
def top(P): return (1 - P.t) * P.L                      # distance down from this pipe's own top
def mid(P): return abs(P.k - (P.nb - 1) / 2) / ((P.nb - 1) / 2)   # 0 in the middle of a bay .. 1 at its edges

# ---- one part in rose
@design
def rose_pipes():
    j = job(); pipes(j, lambda P: COL); feet(j, DEEP)
    return j.build()

@design
def rose_case():
    j = job(); case(j, COL)
    return j.build()

@design
def backlight():
    j = job(); panels(j, COL)
    return j.build()

@design
def rose_gallery():
    j = job(); gallery(j, COL)
    return j.build()

@design
def rose_columns():
    j = job(); tubes(j, 'shafts', COL); tubes(j, 'drums', COL); clock(j, face=PALE)
    return j.build()

@design
def centre_bay():
    j = job(); pipes(j, lambda P: COL if P.bay in (2, 5) else None)
    return j.build()

@design
def alternate():
    j = job(); pipes(j, lambda P: COL if P.k % 2 == 0 else None)
    return j.build()

@design
def crown():
    j = job(); case(j, COL, only=F_CROWN); tubes(j, 'drums', COL)
    return j.build()

# ---- fades
@design
def dipped_tops():
    j = job(); pipes(j, lambda P: ev([COL, COL, PALE, TIN], top(P) / 0.2) if top(P) < 0.2 else None, ds=0.012, small=False)
    return j.build()

@design
def rising():
    j = job(); pipes(j, lambda P: ev([DEEP, COL, PALE, TIN], P.t / 0.75) if P.t < 0.75 else None, ds=0.012); feet(j, DEEP)
    return j.build()

@design
def across():
    j = job(); pipes(j, lambda P: ev([PLUM, DEEP, COL, PALE, WHITE], (P.X + 1) / 2)); feet(j, PLUM)
    return j.build()

@design
def bay_shades():
    S = [DEEP, COL, PALE, COL, DEEP, PALE]
    j = job(); pipes(j, lambda P: S[P.bay])
    return j.build()

@design
def round_bays():
    j = job(); pipes(j, lambda P: ev([PALE, COL, DEEP, PLUM], mid(P) ** 1.2))
    return j.build()

@design
def sunrise():
    def f(P):
        d = math.hypot(P.x, (P.y + 0.094) * 1.0)
        return [PALE, COL, DEEP, None, COL, None, DEEP, None][min(7, int(d / 0.075))]
    j = job(); pipes(j, f, ds=0.01); clock(j, face=PALE)
    return j.build()

@design
def tide():
    def f(P):
        h = H(P)
        return ev([DEEP, COL], h / 0.45) if h < 0.45 else WHITE if h < 0.48 else None
    j = job(); pipes(j, f, ds=0.01); feet(j, DEEP)
    return j.build()

# ---- with a third tone
@design
def noir():
    j = job(); case(j, BLACK, statues=(60, 54, 66)); pipes(j, lambda P: COL); feet(j, DEEP); gallery(j, (56, 50, 62))
    return j.build()

@design
def neon_chapel():
    j = job(); case(j, BLACK, statues=(60, 54, 66)); pipes(j, lambda P: Flat((40, 36, 46), spec=0.5)); panels(j, COL); feet(j, (30, 26, 34), mouths=PALE); clock(j, face=PALE, rim=COL)
    return j.build()

@design
def sugar():
    j = job(); case(j, WHITE, statues=GOLD); pipes(j, lambda P: COL); feet(j, DEEP); clock(j, rim=GOLD)
    return j.build()

@design
def ebony_ivory():
    j = job(); case(j, COL, statues=GOLD); pipes(j, lambda P: BLACK if P.k % 2 else WHITE); feet(j, (40, 36, 46))
    return j.build()

@design
def velvet():
    j = job(); case(j, PLUM, statues=GOLD); panels(j, COL); gallery(j, BLACK); clock(j, rim=GOLD)
    return j.build()

@design
def gilded():
    j = job(); case(j, COL, statues=GOLD); tubes(j, 'shafts', GOLD); tubes(j, 'drums', GOLD); clock(j, rim=GOLD)
    return j.build()

# ---- patterns that follow the bays
@design
def chevrons():
    def f(P):
        v = (top(P) + 0.05 * (1 - mid(P))) / 0.07
        return COL if int(v) % 2 == 0 else None
    j = job(); pipes(j, f, ds=0.006, small=False)
    return j.build()

@design
def hoops():
    def f(P):
        v = top(P) / 0.06
        return (COL if int(v) % 2 == 0 else WHITE)
    j = job(); pipes(j, f, ds=0.006, small=False); feet(j, DEEP)
    return j.build()

@design
def harlequin():
    def f(P):
        return COL if (int(top(P) / 0.045) + P.k) % 2 == 0 else WHITE
    j = job(); pipes(j, f, ds=0.006); feet(j, DEEP)
    return j.build()

@design
def diamond():
    def f(P):
        d = abs(P.X) * 0.9 + abs(H(P) - 0.5) * 1.6
        return PALE if d < 0.25 else COL if d < 0.5 else DEEP if d < 0.75 else None
    j = job(); pipes(j, f, ds=0.008)
    return j.build()

@design
def equaliser():
    LV = [0.35, 0.6, 0.85, 0.5, 0.3, 0.45, 0.7, 0.95, 0.65, 0.8, 0.4, 0.55, 0.75, 1.0, 0.9, 0.6, 0.35, 0.5, 0.85, 0.7, 0.45, 0.6, 0.3, 0.55, 0.8, 0.65, 0.4, .3, .5, .7, 1, .7, .5, .3]
    def f(P):
        lv = LV[P.p]; q = int(P.t / (1 / 9)); 
        if (P.t * 9) % 1 < 0.14: return (30, 26, 34)
        if q / 9 >= lv: return (48, 42, 54)
        return ev([COL, COL, PALE, WHITE], q / 8)
    j = job(); case(j, BLACK, statues=(60, 54, 66)); pipes(j, f, ds=0.005, small=False); feet(j, (30, 26, 34))
    return j.build()

@design
def wave():
    def f(P):
        c = 0.5 + 0.22 * math.sin(P.X * TAU * 1.0)
        d = abs(H(P) - c)
        return PALE if d < 0.05 else COL if d < 0.13 else None
    j = job(); pipes(j, f, ds=0.006, small=False)
    return j.build()

@design
def matchsticks():
    j = job(); pipes(j, lambda P: COL if top(P) < 0.07 else WHITE, ds=0.01, small=False); feet(j, (200, 190, 170))
    return j.build()

@design
def arch_tips():
    def f(P):
        t = top(P)
        return COL if t < 0.08 else GOLD if t < 0.095 else None
    j = job(); pipes(j, f, ds=0.006, small=False)
    return j.build()

@design
def painted():
    def f(P):
        t = P.t
        if t < 0.42: return COL
        if t < 0.46: return GOLD
        if t < 0.56: return WHITE
        if t < 0.60: return GOLD
        if top(P) < 0.05: return COL
        return None
    j = job(); pipes(j, f, ds=0.006, small=False); feet(j, DEEP)
    return j.build()

@design
def mouth_glow():
    def f(P):
        return ev([WHITE, PALE, COL, DEEP, (60, 56, 70)], (P.t / 0.55) ** 0.7) if P.t < 0.55 else Flat((60, 56, 70), spec=0.5)
    j = job(); case(j, BLACK, statues=(60, 54, 66)); pipes(j, f, ds=0.01); feet(j, COL, mouths=WHITE)
    return j.build()

@design
def candy():
    C3 = [COL, PALE, WHITE]
    j = job(); pipes(j, lambda P: C3[P.p % 3]); feet(j, DEEP)
    return j.build()

@design
def stained():
    S = [DEEP, COL, PALE, COL, DEEP]
    j = job(); case(j, BLACK, statues=GOLD)
    for i, f in enumerate(PANELS): j.face(f, S[i], emit=True)
    clock(j, face=PALE, rim=GOLD)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
