"""Euphonium designs, second pass: culls, fixes and additions."""
from e1 import *
for k in ('candy', 'rays', 'owl_eye'): D.pop(k)

def drip(c, n=12):
    """True where honey running down the outside of the bell from its rim covers the cell."""
    d = BL - c.s
    if d < 0.31: return True
    i, a = sect(c, n); w = 0.30; L = 0.30 + DRIPS[i] * 0.9; x = abs(a - 0.5)
    if x > w: return False
    return d < L or math.hypot(x * TAU * c.r / n, d - L) < w * TAU * c.r / n

@design
def honey_drip():
    j = job(); enamel(j, TUBES, BLACK); enamel(j, 'bell', lambda c: COL if drip(c) else None, nk=8, ds=0.008); inside(j, COL); enamel(j, 'rim', PALE)
    valves(j, casing=COL)
    return j.build()

def turns(j, chain, k):
    """For a chain of tubes: a function of the cell giving how many rings it is from the chain's start, when each ring is k tube-widths long."""
    G = []; N = []; acc = 0.0; n = 0.0
    for tid, rev in CHAINS[chain]:
        L = j._slen(j.tubes[tid]); M = 200
        for i in range(M):
            s = L * (i + 0.5) / M; r = j.at(tid, L - s if rev else s)[4]
            n += (L / M) / (2 * r * k); G.append(acc + L * (i + 1) / M); N.append(n)
        acc += L
    return lambda c: float(np.interp(c.g, G, N))

@design
def growing():
    j = job(); T = turns(j, 'wrap', 1.1)
    enamel(j, ['loop', 'bow', 'bell'], lambda c: COL if int(T(c)) % 2 == 0 else BLACK, chain='wrap', ds=0.008); inside(j, COL)
    return j.build()

@design
def checker():
    j = job(); T = turns(j, 'wrap', 0.26)
    enamel(j, 'bell', lambda c: COL if (int(T(c)) + sect(c, 12)[0]) % 2 == 0 else BLACK, chain='wrap', ds=0.008)
    inside(j, lambda c, x: COL if (int(T(c)) + sect(c, 12)[0]) % 2 == 0 else BLACK, chain='wrap', ds=0.008, depth=False)
    return j.build()

@design
def halftone():
    j = job(); N = 10
    def f(c):
        x = rise(c); i = math.floor(x * N); p = x * N - i
        return COL if p > 1 - (0.16 + 0.84 * (i / (N - 1)) ** 1.1) else BLACK
    enamel(j, 'bell', f, ds=0.005); inside(j, COL)
    return j.build()

@design
def silver_trim():
    j = job(); plate(j); enamel(j, VALVES + ['slides', 'links'], COL); enamel(j, 'rim', COL)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    for a in range(0, len(names), 9):
        print(show([(n, D[n]()) for n in names[a:a + 9]], S + '/' + sys.argv[1] + f'{a // 9}.png', cols=3))
