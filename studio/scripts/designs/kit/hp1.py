from harp import *
D = {}
def design(f): D[f.__name__] = f; return f
def frac(x): return x - math.floor(x)
CSTR = (238.0, 230.0, 210.0)
def L(col, **kw): return Lac(col, hi=mix(col, WHITE, 0.45), mid=mix(col, WHITE, 0.15), **kw)
def blackwood(j, box=True, neck=True, plinth=True):
    E = Lac(EBONY, hi=(84, 80, 86), mid=(46, 42, 46))
    if box: j.paint('box', lambda c: E); j.face([BOXEND], EBONY)
    if neck: j.paint('neck', lambda c: E)
    if plinth: j.face(PLINTH, EBONY)

# ------------------------------------------------------------ plain and simple
@design
def cream_box():
    j = job(); paint(j, 'box', CREAM); return j.build()

@design
def cream_neck():
    j = job(); paint(j, 'neck', CREAM); faces(j, PLINTH, CREAM); return j.build()

@design
def cream_column():
    j = job(); gold_parts(j, CREAM, emit=True); return j.build()

@design
def concert_ivory():
    j = job(); wood(j, IVORY); return j.build()

@design
def strung():
    j = job(); strings(j, lambda i: CSTR); return j.build()

@design
def maple():
    def f(c):
        t, a = boxuv(c)
        return CREAM if abs(a) < 0.72 else mix(MAPLE, WALNUT, 0.15 * h01(round(t * 40)))
    j = job(); paint(j, 'box', f, nk=4, ds=0.02); paint(j, 'neck', MAPLE); faces(j, PLINTH, MAPLE); return j.build()

@design
def centre_strip():
    def f(c):
        t, a = boxuv(c)
        if abs(a) < 0.12:
            return GOLD if frac(t * 22) < 0.3 else WOOD
        return CREAM
    j = job(); paint(j, 'box', f, nk=8, ds=0.01); return j.build()

@design
def walnut():
    j = job(); paint(j, 'neck', WALNUT); faces(j, PLINTH, WALNUT); paint(j, 'box', lambda c: CREAM if abs(boxuv(c)[1]) < 0.8 else WALNUT, nk=4); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def ebony():
    j = job(); blackwood(j); strings(j, lambda i: CSTR); return j.build()

@design
def black_cream():
    j = job(); blackwood(j); gold_parts(j, CREAM, emit=True); paint(j, 'box', lambda c: CREAM if abs(boxuv(c)[1]) < 0.15 else None, nk=8); return j.build()

@design
def silver():
    j = job(); gold_parts(j, SILVER); wood(j, CREAM); return j.build()

@design
def tuxedo():
    j = job(); blackwood(j, box=False); paint(j, 'box', WHITE); gold_parts(j, EBONY, emit=True); strings(j, lambda i: CREAM); return j.build()

@design
def real_strings():
    j = job(); strings(j, lambda i: (210, 44, 44) if i % 7 == 0 else (30, 30, 40) if i % 7 == 3 else CSTR, n=14, w=0.008); return j.build()

@design
def neon():
    j = job(); j.paint(['box', 'neck'], lambda c: Flat(BLACK, spec=0.0)); j.face([BOXEND] + list(PLINTH), BLACK)
    j.paint('column', lambda c: Flat(IVORY, emit=True, spec=0.0)); j.face(list(CAPITAL) + list(CBASE) + list(ALLPEDALS), IVORY, emit=True)
    strings(j, lambda i: CREAM); return j.build()

@design
def gilded():
    j = job()
    j.paint(['box', 'neck'], lambda c: met(GOLD)); j.face([BOXEND] + list(PLINTH), GOLD, emit=False, spec=0.9); strings(j, lambda i: CSTR); return j.build()

# ------------------------------------------------------------ fades
@design
def sunrise():
    j = job(); paint(j, 'box', lambda c: ramp([(0.0, WOOD), (0.55, mix(WOOD, CREAM, 0.6)), (1.0, IVORY)], boxuv(c)[0]), ds=0.01); return j.build()

@design
def dusk():
    j = job(); paint(j, 'box', lambda c: ramp([(0.0, EBONY), (0.35, WALNUT), (0.75, MAPLE), (1.0, IVORY)], boxuv(c)[0]), ds=0.01)
    paint(j, 'neck', IVORY); faces(j, PLINTH, EBONY); return j.build()

@design
def gilded_strings():
    j = job(); wood(j, CREAM); strings(j, lambda i: mix(GOLD, WHITE, i / 11)); return j.build()

@design
def pillar():
    def f(c):
        k = c.s / c.L; g = 1 - abs(k - 0.5) * 2
        return Flat(mix(GOLD, WHITE, 0.25 + 0.75 * g), emit=True, spec=0.0)
    j = job(); j.paint('column', f, ds=0.02); faces(j, list(CAPITAL) + list(CBASE), GOLD_HI); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def vine():
    VG = (176.0, 128.0, 52.0)
    def f(c):
        t, a = boxuv(c); y = 0.45 * math.sin(t * 2 * math.pi * 3.0)
        if abs(a - y) < 0.08: return VG
        for k in range(12):
            tt = 0.06 + k * 0.08; side = 1 if k % 2 else -1
            ly = 0.45 * math.sin(tt * 2 * math.pi * 3.0) + side * 0.22
            if ((t - tt) / 0.03) ** 2 + ((a - ly) / 0.16) ** 2 < 1: return VG
        return CREAM
    j = job(); paint(j, 'box', f, nk=14, ds=0.006); return j.build()

@design
def harlequin():
    def f(c):
        t, a = boxuv(c); u = t * 9; v = (a + 1) * 1.0
        return CREAM if (int(math.floor(u + v)) + int(math.floor(u - v))) % 2 else WOOD
    j = job(); paint(j, 'box', f, nk=12, ds=0.006); return j.build()

@design
def chevrons():
    def f(c):
        t, a = boxuv(c)
        return CREAM if frac(t * 8 - abs(a) * 0.5) < 0.5 else Flat(EBONY, emit=True, spec=0.0)
    j = job(); paint(j, 'box', f, nk=12, ds=0.006); paint(j, 'neck', EBONY); faces(j, PLINTH, EBONY); return j.build()

@design
def starry():
    pts = [(0.03 + 0.94 * h01(i, 1), -0.8 + 1.6 * h01(i, 2), 0.02 + 0.03 * h01(i, 3)) for i in range(30)]
    def f(c):
        t, a = boxuv(c); r = R0 + (R1 - R0) * t
        for tt, aa, s in pts:
            d = math.hypot((t - tt) * BOX_L, (a - aa) * r)
            if d < s * 0.5: return Flat(WHITE if s > 0.035 else CREAM, emit=True, spec=0.0)
        return Flat(NAVY, emit=True, spec=0.0) if c.lit > 0.3 else Flat(shade(NAVY, 0.7), emit=True, spec=0.0)
    j = job(); paint(j, 'box', f, nk=16, ds=0.005); paint(j, 'neck', CREAM); return j.build()

@design
def feathers():
    def f(c):
        t, a = boxuv(c); row = math.floor(t * 9); u = t * 9 - row; off = 0.5 * (row % 2)
        x = (a + 1) * 1.5 + off; cx = math.floor(x) + 0.5; dx = x - cx
        edge = (dx * dx * 1.6 + (u - 0.15) ** 2)
        if edge > 0.33: return GOLD
        return ramp([(0.0, WHITE), (1.0, CREAM)], u)
    j = job(); paint(j, 'box', f, nk=14, ds=0.006); return j.build()

@design
def twisted():
    j = job(); j.paint('column', lambda c: en(CREAM, c) if frac(c.s / 0.12 + c.th / (2 * math.pi)) < 0.5 else met(GOLD), nk=3, ds=0.01); return j.build()

@design
def banded():
    def f(c):
        t, a = boxuv(c)
        return WALNUT if frac(t * 7) < 0.18 else CREAM
    j = job(); paint(j, 'box', f, ds=0.006); paint(j, 'neck', WALNUT); return j.build()
