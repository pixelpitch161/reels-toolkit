from p1 import *
for k in ('legs', 'tuxedo'): D.pop(k)

@design
def case_gold():
    j = job(); rim(j, lambda p: COL); j.face(WALLS + CHEEKS, COL, spec=1.0); lid(j, lambda p: L_GOLD)
    return j.build()

@design
def keys_lid():
    j = job()
    def f(p):
        n = 12; w = UMAX / n; k = p.u / w; i = int(k); fr = k - i
        if p.V > 0.45:
            for b in (i - 1, i):
                if b >= 0 and b % 7 in BLACKS and abs(k - (b + 1)) < 0.33 and b + 1 < n: return L_BLUE
        if fr < 0.17 or fr > 0.83: return (30, 30, 42)
        return L_WHITE
    lid(j, f, cell=0.0065)
    return j.build()

if __name__ == '__main__':
    names = sys.argv[2:] or list(D)
    ims = []
    for n in names:
        a = render_many(D[n](), NAME, [(128, 0)])[0]; al = a[..., 3] > 0; ys, xs = np.where(al)
        ims.append(up(on_bg(a[ys.min() - 4:ys.max() + 4, xs.min() - 4:xs.max() + 4]), 4))
    print(sheet(ims, cols=3, out=S + '/' + sys.argv[1], labels=names))
