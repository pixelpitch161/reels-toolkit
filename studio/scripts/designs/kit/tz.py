import sys, importlib
M = importlib.import_module(sys.argv[1]); from trumpet import *
names = sys.argv[3:]; ims = []
for n in names:
    a = render_many(M.D[n](), NAME, [(128, 0), (128, -16)])
    for x in a:
        al = x[..., 3] > 0; ys, xs = np.where(al); x0 = xs.min() + int((xs.max() - xs.min()) * 0.42)
        ims.append(up(on_bg(x[ys.min() - 4:ys.max() + 4, x0:xs.max() + 4]), 4))
print(sheet(ims, cols=4, out=S + '/' + sys.argv[2], labels=[n for n in names for _ in (0, 1)]))
