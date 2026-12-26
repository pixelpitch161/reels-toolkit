from c1 import *
for k in ('twilight', 'argyle'): D.pop(k)

@design
def deep():
    j = job(); rest(j); by_sec(j, barrel=LAC, upper=LAC_DARK, lower=LAC_DARK, bell=LAC); return j.build()

@design
def helix():
    j = job(); rest(j)
    def f(c):
        if c.tube == 0: return None
        p = (turns(c) * 0.80 + c.th / (2 * math.pi)) % 1.0
        return LAC if p < 0.46 else LAC_WOOD
    along(j, f, ds=0.005, nk=4)
    return j.build()

@design
def checker():
    j = job(); rest(j)
    def f(c):
        s, t = sec(c)
        if s == 'mouth': return None
        ln = {'barrel': S_BARREL, 'upper': S_MID - S_BARREL, 'lower': BODY_L - S_MID, 'bell': BELL_L}[s]
        d0, d1 = t * ln, (1 - t) * ln
        if s == 'bell': d = d1 - 0.03
        elif s == 'barrel': d = d1 - 0.012
        else: d = min(d0, d1) - 0.012
        if 0 <= d < 0.135:
            row = int(d / 0.045); k = int(((c.th + math.pi) / (2 * math.pi) * 6 + 0.25) % 6)
            return LAC if (row + k) % 2 == 0 else LAC_DEEP
        return LAC_WOOD
    along(j, f, ds=0.0075, nk=3)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    def big(n):
        a = render_many(D[n](), NAME, [(128, 0)])[0]
        return up(on_bg(a[2:258, 60:215]), 3)
    print(sheet([big(n) for n in names], cols=7, out=S + '/' + sys.argv[1], labels=names))
