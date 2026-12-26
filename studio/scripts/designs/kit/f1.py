from flute import *
D = {}
def design(f): D[f.__name__] = f; return f
GLOW = (236.0, 244.0, 255.0)


def plain(j, col):
    tube(j, lambda c: col)


def by_sec(j, **kw):
    tube(j, lambda c: kw.get(sec(c)[0]))

# ------------------------------------------------------------ plain and simple
@design
def lip_():
    j = job(); lip(j, COL, emit=True); crown(j, COL, emit=True); return j.build()

@design
def keys_():
    j = job(); keys(j, PALE, emit=True); return j.build()

@design
def head_():
    j = job(); by_sec(j, head=COL); joints(j, SILVER, ends=False); return j.build()

@design
def foot_():
    j = job(); by_sec(j, foot=STEEL); joints(j, SILVER, ends=False); keys(j, PALE, emit=True, which=[6]); return j.build()

@design
def ice():
    j = job(); plain(j, COL); joints(j, SILVER); return j.build()

@design
def steel():
    j = job(); tube(j, lambda c: met(DARK)); keys(j, PALE, emit=True); lip(j, PALE, emit=True); return j.build()

@design
def blued():
    j = job(); plain(j, STEEL); keys(j, PALE, emit=True); lip(j, PALE, emit=True); joints(j, PALE, emit=True); return j.build()

@design
def three():
    j = job(); by_sec(j, head=PALE, body=SKY, foot=STEEL); joints(j, SILVER, ends=False); return j.build()

@design
def body_():
    j = job(); by_sec(j, body=COL); joints(j, SILVER, ends=False); keys(j, DARK); return j.build()

# ------------------------------------------------------------ with a third tone
@design
def ebony():
    j = job(); tube(j, lambda c: Lac(WOOD, hi=(92, 74, 72), mid=(56, 42, 40), spec=0.5)); joints(j, SILVER); lip(j, PALE, emit=True); keys(j, PALE, emit=True); return j.build()

@design
def neon():
    j = job(); tube(j, lambda c: Flat(BLACK, spec=0.0)); joints(j, GLOW, emit=True); keys(j, GLOW, emit=True); lip(j, GLOW, emit=True); crown(j, GLOW, emit=True); bore(j, GLOW)
    fingers(j, (60, 60, 72)); return j.build()

@design
def gold_lip():
    j = job(); lip(j, GOLD); crown(j, GOLD); joints(j, GOLD); keys(j, PALE, emit=True); return j.build()

@design
def gold():
    j = job(); tube(j, lambda c: met(GOLD)); lip(j, PALE, emit=True); keys(j, PALE, emit=True); joints(j, PALE, emit=True); return j.build()

@design
def midnight():
    j = job(); plain(j, NAVY); joints(j, SILVER); keys(j, PALE, emit=True); lip(j, SILVER); return j.build()

@design
def porcelain():
    j = job(); tube(j, lambda c: en(WHITE, c)); joints(j, STEEL, emit=True); keys(j, STEEL, emit=True); lip(j, STEEL, emit=True); crown(j, STEEL, emit=True); return j.build()

@design
def black_head():
    j = job(); by_sec(j, head=BLACK, body=COL, foot=BLACK); joints(j, SILVER); keys(j, BLACK, which=range(6)); keys(j, PALE, emit=True, which=[6]); lip(j, PALE, emit=True); return j.build()

@design
def black_keys():
    j = job(); plain(j, COL); keys(j, BLACK); lip(j, BLACK); joints(j, BLACK); crown(j, BLACK); return j.build()

# ------------------------------------------------------------ fades
@design
def breath():
    j = job()
    def f(c):
        k = (c.s - S_HOLE) / 1.0
        if c.s < S_HOLE: k = (S_HOLE - c.s) / 0.20
        if k >= 1: return None
        return ev([WHITE, PALE, COL, SKY, DARK], k ** 0.8) if k < 0.86 else mix(DARK, (150, 154, 166), (k - 0.86) / 0.14)
    tube(j, f, ds=0.012); lip(j, WHITE, emit=True); return j.build()

@design
def frost():
    j = job(); tube(j, lambda c: ev([WHITE, PALE, COL, SKY, DARK, STEEL], c.t), ds=0.012); return j.build()

@design
def deep():
    j = job(); tube(j, lambda c: ev([WHITE, COL, SKY, STEEL, NAVY, INK], c.t ** 0.9), ds=0.012); keys(j, PALE, emit=True); return j.build()

@design
def rising():
    j = job(); tube(j, lambda c: ev([INK, NAVY, STEEL, SKY, COL, WHITE], c.t), ds=0.012); keys(j, NAVY); lip(j, PALE, emit=True); return j.build()

@design
def comet():
    j = job()
    tube(j, lambda c: Flat(BLACK, spec=0.0) if c.t < 0.3 else ev([BLACK, NAVY, STEEL, SKY, COL, WHITE, WHITE], (c.t - 0.3) / 0.7), ds=0.012)
    keys(j, GLOW, emit=True); bore(j, WHITE); return j.build()

@design
def frost_ends():
    j = job()
    def f(c):
        d = min(c.s, L - c.s) / 0.62
        return None if d >= 1 else ev([WHITE, PALE, COL, SKY, (168, 176, 196)], d)
    tube(j, f, ds=0.012); return j.build()

@design
def glint():
    j = job()
    tube(j, lambda c: ev([WHITE, PALE, COL, SKY, STEEL, NAVY], (abs(c.s - 1.1) / 1.1) ** 0.85), ds=0.012); keys(j, PALE, emit=True); return j.build()

@design
def scale():
    j = job(); cols = [NAVY, mix(NAVY, STEEL, 0.6), STEEL, mix(STEEL, SKY, 0.5), SKY, mix(SKY, COL, 0.6), PALE, WHITE]
    def f(c):
        n = sum(1 for ks in KEY_S if c.s > ks)
        return cols[n]
    tube(j, f, ds=0.01); keys(j, GLOW, emit=True); return j.build()

@design
def joint_fades():
    j = job()
    tube(j, lambda c: ev([PALE, COL, SKY, STEEL], sec(c)[1]), ds=0.012); joints(j, SILVER, ends=False); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def beam():
    j = job()
    def f(c):
        if c.s < S_HEAD: return Flat(BLACK, spec=0.0) if not (0.30 < c.s < 0.34 or 0.40 < c.s < 0.44) else met(SILVER)
        return Flat(WHITE if c.lit > 0.2 else PALE if c.lit > -0.35 else COL, emit=True, spec=0.0)
    tube(j, f, ds=0.01); ring(j, S_HEAD, SILVER, 0.05, grow=1.35); ring(j, 0.02, SILVER, 0.04); lip(j, SILVER)
    keys(j, WHITE, emit=True, chim=PALE); bore(j, WHITE); fingers(j, (40, 40, 50)); return j.build()

@design
def bound():
    j = job()
    def f(c):
        for s0 in (0.10, 0.52, S_HEAD + 0.16, 1.02, 1.40, S_FOOT + 0.04, 1.90):
            d = c.s - s0
            if 0 <= d < 0.07 and int(d / 0.014) % 2 == 0: return en(PALE, c)
        return Flat(BLACK, spec=0.3)
    tube(j, f, ds=0.007); keys(j, SILVER); lip(j, PALE, emit=True); return j.build()

@design
def notes():
    j = job(); edges = [S_HEAD] + [(a + b) / 2 for a, b in zip(KEY_S, KEY_S[1:])] + [L]
    def f(c):
        if c.s < S_HEAD: return None
        n = sum(1 for e in edges[1:] if c.s > e)
        return COL if n % 2 == 0 else STEEL
    tube(j, f, ds=0.01); ring(j, S_HEAD, SILVER); return j.build()

@design
def tone_rings():
    j = job()
    tube(j, lambda c: PALE if min(abs(c.s - ks) for ks in KEY_S) < 0.032 else STEEL, ds=0.008); keys(j, PALE, emit=True); lip(j, PALE, emit=True); return j.build()

@design
def keyline():
    j = job()
    tube(j, lambda c: PALE if c.out @ KD > 0.80 else NAVY, ds=0.05, nk=3); keys(j, PALE, emit=True); lip(j, PALE, emit=True); return j.build()

@design
def candy():
    j = job()
    tube(j, lambda c: WHITE if (c.s / 0.11 + c.th / (2 * math.pi)) % 1 < 0.5 else STEEL, ds=0.006, nk=3); return j.build()

@design
def halves():
    j = job()
    tube(j, lambda c: Flat(PALE, emit=True, spec=0.0) if c.out @ KD > 0.0 else Flat(NAVY, emit=True, spec=0.0), ds=0.05, nk=1); keys(j, PALE, emit=True); return j.build()

@design
def hoops():
    j = job()
    tube(j, lambda c: PALE if int(c.s / 0.0624) % 2 == 0 else STEEL, ds=0.0104); return j.build()

@design
def icicles():
    j = job()
    def f(c):
        a = 0.30 + 0.42 * h01(c.k, 3); b = 0.22 + 0.40 * h01(c.k, 8)
        if c.s < a: return ev([WHITE, PALE, COL], c.s / a)
        if L - c.s < b: return ev([WHITE, PALE, COL], (L - c.s) / b)
        return None
    tube(j, f, ds=0.012); return j.build()

@design
def tipped():
    j = job()
    def f(c):
        d = min(c.s, L - c.s)
        return NAVY if d < 0.20 else WHITE if d < 0.235 else None
    tube(j, f, ds=0.0117); crown(j, NAVY); keys(j, NAVY); return j.build()

@design
def touch():
    j = job()
    def f(c):
        d = min(math.hypot(c.s - ks, 0.05 * (1 - c.out @ KD)) for ks in KEY_S[:3])
        k = smooth(1 - d / 0.12)
        return en(mix((70, 80, 110), WHITE, k), c) if True else None
    tube(j, f, ds=0.01, nk=2); keys(j, WHITE, emit=True, which=range(3)); keys(j, DARK, which=range(3, 7)); return j.build()

@design
def stars():
    j = job()
    tube(j, lambda c: Flat(WHITE, emit=True) if h01(c.k, int(c.s / 0.016), 5) < 0.05 + 0.10 * c.t else Flat(INK, spec=0.0, emit=True), ds=0.016); keys(j, PALE, emit=True); return j.build()

@design
def etched():
    j = job()
    def f(c):
        for s0 in (S_HEAD - 0.09, S_FOOT - 0.045, 0.06, L - 0.13):
            d = c.s - s0
            if 0 <= d < 0.09 and int(d / 0.0129) % 2 == 0: return STEEL
        return None
    tube(j, f, ds=0.00643); keys(j, PALE, emit=True); lip(j, PALE, emit=True); return j.build()

@design
def dashes():
    j = job()
    def f(c):
        if not (c.out @ KD > 0.80): return NAVY
        return PALE if int(c.s / 0.05) % 3 != 2 else NAVY
    tube(j, f, ds=0.0125, nk=3); keys(j, PALE, emit=True); return j.build()


if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    per = 9
    for i in range(0, len(names), per):
        show([(n, D[n]()) for n in names[i:i + per]], f'{S}/fl_{sys.argv[1]}{i // per}.png')
        print('sheet', i // per, names[i:i + per])
