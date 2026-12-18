"""CLARINET: its parts (mouthpiece, barrel, upper and lower joint, bell, rings, keys), its air path, shared helpers."""
import sys
from paint import *
from rend import *

NAME = 'CLARINET'
PARTS = dict(mouth=[0], lig=[1], body=[2], rings=[3, 4, 5, 6, 7], bell=[8], rim=[9], holes=[10, 11, 12, 13, 14, 15], cups=[16, 17, 18, 19])
CHAINS = dict(air=[(0, False), (2, False), (8, False)])
REED = range(28, 34); BORE = [222]; HOLE_DISCS = [233, 244, 255, 266, 277, 288]
CAPS = [289, 297, 305, 313]; UNDERS = [290, 298, 306, 314]; LIT = range(321, 327); RODS = range(327, 363)
COL = (190.0, 168.0, 255.0); DARK = (98.0, 80.0, 170.0)
WOOD = (40.0, 28.0, 26.0)                 # grenadilla, as the game has it
EBONITE = (24.0, 22.0, 26.0)
SILVER = (222.0, 224.0, 234.0)
GOLD = (236.0, 190.0, 96.0)
WHITE = (246.0, 244.0, 238.0); PALE = (228.0, 216.0, 255.0); DEEP = (62.0, 46.0, 128.0)
TUBES = ['mouth', 'body', 'bell']
LAC = Lac((150, 128, 226), hi=(236, 226, 255), mid=COL)
LAC_PALE = Lac((196, 180, 250), hi=(250, 246, 255), mid=PALE)
LAC_DARK = Lac((70, 56, 134), hi=(160, 140, 236), mid=DARK)
LAC_DEEP = Lac((44, 32, 96), hi=(112, 92, 190), mid=DEEP)
LAC_WOOD = Lac(WOOD, hi=(86, 68, 66), mid=(54, 40, 38), spec=0.5)
LAC_WHITE = Lac((232, 230, 224), hi=(255, 255, 255), mid=(250, 249, 244), spec=0.3)
LAC_SILVER = Lac((150, 156, 176), hi=(240, 244, 255), mid=(192, 198, 214), spec=0.9)

_j0 = Job(NAME, PARTS, CHAINS)
_b = _j0.tubes[2]; _ax0 = _b.c0; _axd = (_b.c1 - _b.c0) / np.linalg.norm(_b.c1 - _b.c0)
def _on_body(tid): return float((_j0.tubes[tid].c0 + _j0.tubes[tid].c1) / 2 @ _axd - _ax0 @ _axd)
S_BARREL = _on_body(4) + 0.012            # body s where the barrel ends (between the paired rings)
S_MID = _on_body(6)                        # the middle joint
BODY_L = _j0._slen(_b); MOUTH_L = _j0._slen(_j0.tubes[0]); BELL_L = _j0._slen(_j0.tubes[8]); AIR_L = MOUTH_L + BODY_L + BELL_L
HOLE_S = [_on_body(t) for t in PARTS['holes']]
R_BODY = float((_b.r0 + _b.r1) / 2)


def job():
    return Job(NAME, PARTS, CHAINS)


def sec(c):
    """Which section of the clarinet a cell is on, and how far along that section (0 at its top, 1 at its bottom)."""
    if c.tube == 0: return 'mouth', c.t
    if c.tube == 8: return 'bell', c.t
    if c.s < S_BARREL: return 'barrel', c.s / S_BARREL
    if c.s < S_MID: return 'upper', (c.s - S_BARREL) / (S_MID - S_BARREL)
    return 'lower', (c.s - S_MID) / (BODY_L - S_MID)


def rest(j, col=SILVER):
    """The model was saved with one key pressed (it glows). Rest it."""
    j.face(LIT, col, emit=False, spec=0.8)


def metal(j, col, rings=True, keys=True, lig=True, rim=True, spec=0.9):
    """Recolour the metalwork."""
    f = Flat(col, spec=spec)
    if rings: j.paint(['rings'], lambda c: f)
    if rim: j.paint(['rim'], lambda c: f)
    if lig: j.paint(['lig'], lambda c: f)
    if keys:
        j.paint(['holes', 'cups'], lambda c: f)
        j.face(CAPS, col, spec=spec); j.face(UNDERS, shade(col, 0.56)); j.face(RODS, col, spec=spec); j.face(LIT, col, emit=False, spec=spec)


def along(j, fn, ds=0.02, nk=2):
    j.paint(TUBES, fn, ds=ds, nk=nk, chain='air')


def turns(c):
    """How far a line of fixed slope has wound round the tube by this cell (the bell's flare slows it)."""
    return c.g / (2 * math.pi * R_BODY) if c.tube != 8 else (MOUTH_L + BODY_L) / (2 * math.pi * R_BODY) + (c.s / (2 * math.pi * (R_BODY + c.r) / 2))


def show(designs, out, cols=4, r=128, k=2):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -18), (22, 0), (22, 18)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3)
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        H = max(big.shape[0], vs.shape[0] + b[0].shape[0] + 4)
        W = big.shape[1] + 6 + max(vs.shape[1], b[0].shape[1] * 3 + 8)
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        x0 = big.shape[1] + 6
        im[:vs.shape[0], x0:x0 + vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = x0 + i * (bb.shape[1] + 4)
            im[vs.shape[0] + 4:vs.shape[0] + 4 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
