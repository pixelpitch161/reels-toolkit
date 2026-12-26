"""PIANO (a grand, seen from the tail with the lid up): its parts and shape helpers. The two big surfaces a design can
use are the lid's underside (the lining) and the curved outer wall of the case (the rim)."""
import sys
from paint import *
from rend import *

NAME = 'PIANO'
COL = (84.0, 156.0, 255.0); DARK = (30.0, 60.0, 150.0)
BLACK = (26.0, 24.0, 34.0); GOLD = (208.0, 162.0, 72.0); PLATE = (176.0, 132.0, 52.0); BRASS = (230.0, 186.0, 80.0)
WHITE = (244.0, 242.0, 236.0); IVORY = (238.0, 234.0, 220.0); WALNUT = (124.0, 70.0, 38.0)
LEGS = list(range(0, 24)); PEDALS = list(range(24, 42))
RIM = [45 + 3 * k for k in range(27)]                 # the outer wall, from the keyboard end round the bend to the tail
RIM_IN = [43] + [46 + 3 * k for k in range(27)] + [127]
RIM_TOP = [44] + [47 + 3 * k for k in range(27)] + [128]
WALLS = [42, 126]                                      # front and spine outer walls
BOARD = list(range(129, 155)); STRUTS = list(range(401, 416)); HOLES = list(range(416, 420))
KEYSLIP = list(range(155, 161)); CHEEKS = list(range(161, 179)); KEYS_W = list(range(179, 185)); KEYS_B = list(range(185, 401))
SHELF = list(range(420, 425)); DESK = [425]
LID_OUT = list(range(426, 478, 2)); LID_IN = list(range(427, 478, 2))
CASE = RIM + WALLS + CHEEKS + LEGS                     # everything black lacquer outside (the lid's top too)
LIDSHADE = 83.0 / 250.0                                # how the game lights the lid's underside (always its darkest band)

_m = load(NAME); _F = _m['faces']
_p = np.array(_F[427]['P']); _q = np.array(_F[477]['P'])
H0 = _p[0][:2].copy(); _a = _q[1][:2] - H0; UMAX = float(np.linalg.norm(_a)); AX = _a / UMAX
ZF = float(_p[0][2]); ZT = float(min(np.array(_F[i]['P'])[:, 2].min() for i in LID_IN))
def _uv(P): return (float((np.array(P[:2]) - H0) @ AX), float(P[2]))
_curve = []
for i in LID_IN:
    P = _F[i]['P']; _curve += [_uv(P[3]), _uv(P[2])]
_poly = [(0.0, ZF), (UMAX, ZF)] + _curve[::-1] + [(0.0, ZF)]
_dedup = [_poly[0]]
for p in _poly[1:]:
    if math.hypot(p[0] - _dedup[-1][0], p[1] - _dedup[-1][1]) > 1e-6: _dedup.append(p)
_poly = np.array(_dedup); _A = _poly[:-1]; _D = _poly[1:] - _A; _LEN = np.linalg.norm(_D, axis=1)
_rl = [float(np.linalg.norm(np.array(_F[i]['P'][1]) - np.array(_F[i]['P'][0]))) for i in RIM]
_rc = np.concatenate([[0], np.cumsum(_rl)]); RIM_L = float(_rc[-1]); _rk = {i: k for k, i in enumerate(RIM)}
Y0, Y1 = -0.238, -0.066                                # bottom and top of the case


class LidPt:
    """A point of the lid: u (0 at the hinge, UMAX at the open edge), U = u / UMAX, v (along the piano: ZT at the tail,
    ZF at the keyboard end), V (0 tail .. 1 keyboard end), e (how far in from the lid's outline), i (which board)."""
    __slots__ = ('u', 'v', 'U', 'V', 'e', 'i', 'x', 'y', 'z')


def lid_pt(c):
    p = LidPt(); p.x, p.y, p.z = c.x, c.y, c.z
    p.u = float((np.array([c.x, c.y]) - H0) @ AX); p.v = c.z; p.U = p.u / UMAX; p.V = (c.z - ZT) / (ZF - ZT)
    q = np.array([p.u, p.v]); t = np.clip(np.sum((q - _A) * _D, 1) / (_LEN ** 2), 0, 1)
    p.e = float(np.min(np.linalg.norm(_A + _D * t[:, None] - q, axis=1))); p.i = (c.fi - 427) // 2
    return p


class RimPt:
    """A point of the outer wall: s (distance round it from the keyboard end), S = 0..1, h (0 bottom .. 1 top), k (segment)."""
    __slots__ = ('s', 'S', 'h', 'k', 'x', 'y', 'z')


def rim_pt(c):
    p = RimPt(); p.x, p.y, p.z = c.x, c.y, c.z; p.k = _rk[c.fi]
    p.s = float(_rc[p.k] + c.a * _rl[p.k]); p.S = p.s / RIM_L; p.h = c.b
    return p


def job():
    return Job(NAME)


def shown(col):
    """A colour for the lid's underside as it should LOOK (the game draws that face at its darkest band, so the face is
    given unshaded)."""
    return Flat(col, emit=True)


def lid(j, f, cell=0.012):
    """Paint the lid's lining from f(LidPt) -> the colour to show, or None to leave it."""
    def fn(c):
        r = f(lid_pt(c))
        return shown(r) if isinstance(r, tuple) else r
    j.paint_quads(LID_IN, fn, cell)


def rim(j, f, cell=0.012):
    j.paint_quads(RIM, lambda c: f(rim_pt(c)), cell)


def lacquer(j, col, parts=None, spec=1.0):
    j.face(parts if parts is not None else CASE + LID_OUT, col, spec=spec)


def inner(j, col, top=None):
    j.face(RIM_IN, col); j.face(RIM_TOP, top if top is not None else shade(col, 1.25), spec=1.0)


def show(designs, out, cols=3, r=128, k=2):
    ims = []; labels = []
    for name, m in designs:
        a = render_many(m, NAME, [(r, 0), (44, 0), (22, -18), (22, 0), (22, 18)])
        def crop(x, pad=6):
            al = x[..., 3] > 0; ys, xs = np.where(al)
            return x[max(0, ys.min() - pad):ys.max() + pad, max(0, xs.min() - pad):xs.max() + pad]
        big = up(on_bg(crop(a[0])), k); vs = up(on_bg(crop(a[1])), 3)
        b = [up(ball(x, COL), 3) for x in a[2:5]]
        H = big.shape[0] + 4 + max(vs.shape[0], b[0].shape[0])
        W = max(big.shape[1], vs.shape[1] + 6 + b[0].shape[1] * 3 + 8)
        im = np.zeros((H, W, 3), np.uint8); im[:] = (30, 30, 38)
        im[:big.shape[0], :big.shape[1]] = big
        y0 = big.shape[0] + 4
        im[y0:y0 + vs.shape[0], :vs.shape[1]] = vs
        for i, bb in enumerate(b):
            xx = vs.shape[1] + 6 + i * (bb.shape[1] + 4)
            im[y0:y0 + bb.shape[0], xx:xx + bb.shape[1]] = bb
        ims.append(im); labels.append(f'{name}  ({len(m["faces"])} faces)')
    return sheet(ims, cols=cols, out=out, labels=labels)
