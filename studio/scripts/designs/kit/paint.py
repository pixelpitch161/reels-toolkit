"""Paint designs onto a kit model along its own anatomy.

A design is a list of steps on a `Job`: paint the cells of chosen tubes with a function of where the cell is on the
instrument (distance along the tube or along a chain of tubes, angle round it, radius), add fittings (ferrule rings,
an inside skin for a bell), recolour loose faces. Cells are cut from the model's own faces (same plane, same normal),
so the instrument's shape and shading stay exactly as the game draws them.
"""
import math, copy, colorsys
import numpy as np
from anat import *

Z = np.array([0.0, 0.0, 1.0]); Y = np.array([0.0, 1.0, 0.0]); X = np.array([1.0, 0.0, 0.0])
GLOSS = np.array([-0.40, 0.30, 0.87]); GLOSS /= np.linalg.norm(GLOSS)     # Bass Sax's gloss direction


# ------------------------------------------------------------------ colour
def _lin(c): c = c / 255.0; return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
def _srgb(c): c = np.clip(c, 0, 1); return 255.0 * np.where(c <= 0.0031308, 12.92 * c, 1.055 * c ** (1 / 2.4) - 0.055)
_M1 = np.array([[0.4122214708, 0.5363325363, 0.0514459929], [0.2119034982, 0.6806995451, 0.1073969566], [0.0883024619, 0.2817188376, 0.6299787005]])
_M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])


def oklab(rgb):
    l = _M1 @ _lin(np.array(rgb, float)); return _M2 @ np.cbrt(l)


def from_oklab(lab):
    l = np.linalg.inv(_M2) @ np.array(lab, float); return tuple(float(x) for x in _srgb(np.linalg.inv(_M1) @ (l ** 3)))


def mix(a, b, k):
    """Blend in OKLab (even steps to the eye)."""
    k = min(1.0, max(0.0, k)); return from_oklab(oklab(a) * (1 - k) + oklab(b) * k)


def mix_rgb(a, b, k):
    k = min(1.0, max(0.0, k)); return tuple(a[i] * (1 - k) + b[i] * k for i in range(3))


def lch(rgb):
    L, a, b = oklab(rgb); return L, math.hypot(a, b), math.degrees(math.atan2(b, a)) % 360


def from_lch(L, C, h):
    return from_oklab((L, C * math.cos(math.radians(h)), C * math.sin(math.radians(h))))


def arc(a, b, k, way='short', chroma=1.0):
    """Blend from a to b round the hue wheel (keeps the colour vivid instead of greying through the middle)."""
    k = min(1.0, max(0.0, k))
    La, Ca, ha = lch(a); Lb, Cb, hb = lch(b)
    d = (hb - ha) % 360
    if way == 'short' and d > 180: d -= 360
    if way == 'long' and d <= 180: d -= 360
    if way == 'cw': pass
    if way == 'ccw': d -= 360
    boost = 1 + (chroma - 1) * math.sin(math.pi * k)
    return from_lch(La + (Lb - La) * k, (Ca + (Cb - Ca) * k) * boost, ha + d * k)


def ramp(stops, k):
    """Piecewise blend through colour stops [(pos, rgb), ...] in OKLab."""
    k = min(stops[-1][0], max(stops[0][0], k))
    for (p0, c0), (p1, c1) in zip(stops, stops[1:]):
        if k <= p1:
            return mix(c0, c1, (k - p0) / max(1e-9, p1 - p0))
    return stops[-1][1]


def shade(c, k):
    return tuple(min(255.0, max(0.0, x * k)) for x in c)


def step(k, n):
    """Quantise 0..1 to n even steps (0, 1/(n-1), ..., 1)."""
    return round(min(1, max(0, k)) * (n - 1)) / (n - 1)


def smooth(k):
    k = min(1.0, max(0.0, k)); return k * k * (3 - 2 * k)


def h01(*k):
    x = math.sin(sum(v * c for v, c in zip(k, (127.1, 311.7, 74.7, 19.3)))) * 43758.5453
    return x - math.floor(x)


class Lac:
    """A lacquer: the colour with the gloss strip Bass Sax's lacquer has (lighter where the tube looks up-left at the
    camera). `hi`/`mid` are its lighter tones; by default they are derived as Bass Sax's navy tones are."""
    def __init__(self, rgb, hi=None, mid=None, spec=0.6):
        self.rgb = tuple(rgb); self.spec = spec
        self.mid = tuple(mid) if mid else tuple(min(255.0, c * 1.29 + 2) for c in rgb)
        self.hi = tuple(hi) if hi else tuple(min(255.0, c * 1.75 + 6) for c in rgb)

    def at(self, lit):
        return self.hi if lit > 0.84 else self.mid if lit > 0.45 else self.rgb


class Flat:
    """A colour used exactly (no gloss tones), with its own shine."""
    def __init__(self, rgb, spec=None, emit=False):
        self.rgb = tuple(rgb); self.spec = spec; self.emit = emit


# ------------------------------------------------------------------ the job
class Cell:
    __slots__ = ('tube', 'part', 's', 't', 'L', 'th', 'r', 'c', 'n', 'g', 'G', 'k', 'bi', 'lit', 'out', 'ax', 'P')


class Job:
    def __init__(self, name, parts=None, chains=None):
        self.name = name; self.m = load(name); self.tubes = find_tubes(self.m)
        self.F = [dict(f) for f in self.m['faces']]         # face i -> dict, or a list of dicts once cut into cells
        self.own = face_owner(self.m, self.tubes)
        self.Fin = [None] * len(self.F)                    # inside skins of two-sided faces (see skin)
        self.parts = parts or {}                           # name -> [tube ids]
        self.part_of = {}
        for p, ids in self.parts.items():
            for i in ids: self.part_of[i] = p
        self.extra = []                                    # added faces (fittings), drawn after the model's own
        self.chain_pos = {}                                # tube id -> (chain name, offset, reversed, total)
        for cname, seq in (chains or {}).items():
            tot = sum(self._slen(self.tubes[i]) for i, _ in seq); off = 0.0
            for i, rev in seq:
                self.chain_pos[(cname, i)] = (off, rev, tot); off += self._slen(self.tubes[i])

    # --- geometry of a tube
    @staticmethod
    def _slant(b):
        return math.hypot(b.len, b.rB - b.rA)

    def _slen(self, t):
        return sum(self._slant(b) for b in t.bands)

    @staticmethod
    def _frame(b):
        tg = b.cB - b.cA; n = np.linalg.norm(tg); tg = tg / n if n > 1e-12 else Y
        ref = Z if abs(tg @ Z) < 0.95 else Y
        u = ref - (ref @ tg) * tg; u /= np.linalg.norm(u)
        return tg, u, np.cross(tg, u)

    def ids(self, sel):
        """Tube ids from part names / ids / lists of either."""
        if isinstance(sel, (int, str)): sel = [sel]
        out = []
        for s in sel:
            out += self.parts[s] if isinstance(s, str) else [s]
        return out

    # --- painting
    def paint(self, sel, fn, ds=0.03, nk=1, chain=None, side='out'):
        """Call fn(cell) for every cell of the selected tubes; it returns None (leave), a colour tuple (used flat), a
        Lac or a Flat. `ds` is the longest a cell may be along the tube, `nk` the cuts round each face. `chain` gives
        the cells `g` (distance along that chain of tubes) and `G` (0..1)."""
        for tid in self.ids(sel):
            t = self.tubes[tid]; L = self._slen(t); s_acc = 0.0
            cp = self.chain_pos.get((chain, tid)) if chain else None
            for bi, b in enumerate(t.bands):
                sl = self._slant(b); ns = max(1, math.ceil(sl / ds - 1e-9))
                tg, u, w = self._frame(b)
                for k in range(b.n):
                    fi = b.i0 + k; base = self.m['faces'][fi]
                    FF = self.F if side == 'out' else self.Fin
                    prev = FF[fi]
                    if prev is None: continue
                    P = [np.array(p) for p in base['P']]
                    cells = []
                    for ib in range(ns):
                        b0, b1 = ib / ns, (ib + 1) / ns
                        for ia in range(nk):
                            a0, a1 = ia / nk, (ia + 1) / nk
                            def pt(a, bb): return (1 - bb) * ((1 - a) * P[0] + a * P[1]) + bb * ((1 - a) * P[3] + a * P[2])
                            Q = [pt(a0, b0), pt(a1, b0), pt(a1, b1), pt(a0, b1)]
                            bm = (b0 + b1) / 2
                            cen = sum(Q) / 4; ax = b.cA * (1 - bm) + b.cB * bm
                            d = cen - ax
                            c = Cell(); c.tube = tid; c.part = self.part_of.get(tid); c.bi = bi; c.k = k
                            c.s = s_acc + sl * bm; c.L = L; c.t = c.s / L if L > 0 else 0.0
                            c.th = math.atan2(d @ w, d @ u); c.r = b.rA * (1 - bm) + b.rB * bm
                            c.c = cen; c.n = np.array(base['n']); c.ax = ax; c.P = Q
                            o = d - (d @ tg) * tg; no = np.linalg.norm(o); c.out = o / no if no > 1e-12 else c.n
                            c.lit = float(c.out @ GLOSS) if side == 'out' else float(-c.out @ GLOSS)
                            if cp:
                                off, rev, tot = cp
                                c.g = off + (L - c.s if rev else c.s); c.G = c.g / tot
                            else:
                                c.g = c.s; c.G = c.t
                            res = fn(c)
                            cells.append((Q, res, c))
                    if all(r is None for _, r, _ in cells):
                        continue
                    if isinstance(prev, list):
                        # a layer over cells already cut: uncovered cells take the colour that was there
                        cens = np.array([np.mean(pf['P'], 0) for pf in prev]); out = []
                        for Q, r, c in cells:
                            old = prev[int(np.argmin(np.sum((cens - c.c) ** 2, 1)))]
                            f = dict(old); f['P'] = [list(map(float, q)) for q in Q]
                            out.append(f if r is None else self._apply(f, r, c))
                        FF[fi] = out; continue
                    first = cells[0][1]
                    if first is not None and all(self._key(r) == self._key(first) for _, r, _ in cells) and \
                            (not isinstance(first, Lac) or len({first.at(c.lit) for _, _, c in cells}) == 1):
                        FF[fi] = self._apply(dict(prev), first, cells[0][2]); continue
                    out = []
                    for Q, r, c in cells:
                        f = dict(prev); f['P'] = [list(map(float, q)) for q in Q]
                        out.append(f if r is None else self._apply(f, r, c))
                    FF[fi] = out
                s_acc += sl

    @staticmethod
    def _key(r):
        if r is None: return None
        if isinstance(r, Lac): return ('lac', id(r))
        if isinstance(r, Flat): return ('flat', r.rgb, r.spec, r.emit)
        return tuple(r)

    @staticmethod
    def _apply(f, r, c):
        if isinstance(r, Lac):
            f['rgb'] = list(r.at(c.lit)); f['spec'] = r.spec
        elif isinstance(r, Flat):
            f['rgb'] = list(r.rgb)
            if r.spec is not None: f['spec'] = r.spec
            f['emit'] = bool(r.emit)
        else:
            f['rgb'] = [float(x) for x in r]
        return f

    def face(self, idx, rgb, emit=None, spec=None):
        """Recolour loose faces (caps, paddles, discs) by index or range."""
        for i in ([idx] if isinstance(idx, int) else idx):
            f = self.F[i]
            if isinstance(f, list): continue
            f['rgb'] = [float(x) for x in rgb]
            if emit is not None: f['emit'] = emit
            if spec is not None: f['spec'] = spec

    # --- fittings
    def at(self, tid, s):
        """Axis point, tangent frame and radius at slant distance s along tube tid."""
        t = self.tubes[tid]; acc = 0.0
        for b in t.bands:
            sl = self._slant(b)
            if s <= acc + sl + 1e-12 or b is t.bands[-1]:
                k = min(1.0, max(0.0, (s - acc) / sl if sl > 0 else 0.0))
                tg, u, w = self._frame(b)
                return b.cA * (1 - k) + b.cB * k, tg, u, w, b.rA * (1 - k) + b.rB * k, b
            acc += sl

    def ferrule(self, tid, s, width, col, grow=1.14, n=None, spec=0.9, lip=True):
        """A ring fitted round tube tid, centred at slant distance s (negative: from the end), `width` long."""
        t = self.tubes[tid]; L = self._slen(t)
        if s < 0: s = L + s
        s0 = max(0.0, s - width / 2); s1 = min(L, s + width / 2)
        c0, tg0, u0, w0, r0, b0 = self.at(tid, s0); c1, tg1, u1, w1, r1, b1 = self.at(tid, s1)
        n = n or max(8, b0.n)
        R0 = r0 * grow; R1 = r1 * grow
        def ring(c, u, w, R): return [c + R * (math.cos(2 * math.pi * k / n) * u + math.sin(2 * math.pi * k / n) * w) for k in range(n)]
        A, B = ring(c0, u0, w0, R0), ring(c1, u1, w1, R1)
        mid = (c0 + c1) / 2
        for k in range(n):
            q = (k + 1) % n
            self._add([A[k], A[q], B[q], B[k]], col, mid, spec)
        if lip:
            for (ring_, c, r, sign, tg) in ((A, c0, r0, -1, tg0), (B, c1, r1, 1, tg1)):
                inner = [c + (p - c) * (r * 0.98 / (np.linalg.norm(p - c))) for p in ring_]
                for k in range(n):
                    q = (k + 1) % n
                    self._add([ring_[k], ring_[q], inner[q], inner[k]], col, None, spec, normal=sign * tg)

    def _add(self, P, col, away, spec=0.9, normal=None, two=False, emit=False):
        P = [np.array(p, float) for p in P]
        nrm = np.cross(P[1] - P[0], P[2] - P[0]); ln = np.linalg.norm(nrm)
        if ln < 1e-14: return
        nrm /= ln
        if normal is not None:
            if nrm @ normal < 0: P = P[::-1]; nrm = -nrm
        elif away is not None and nrm @ (sum(P) / len(P) - away) < 0:
            P = P[::-1]; nrm = -nrm
        if isinstance(col, Lac):
            rgb = col.at(float(nrm @ GLOSS)); spec = col.spec
        else:
            rgb = col
        self.extra.append({'P': [list(map(float, p)) for p in P], 'n': list(map(float, nrm)), 'rgb': [float(x) for x in rgb],
                           'two': two, 'emit': emit, 'gid': 2, 'spec': spec})

    def skin(self, sel):
        """Give two-sided tube faces (a bell) an inside of their own: the outside faces become one-sided and an inward
        copy is kept, paintable with paint(..., side='in')."""
        for tid in self.ids(sel):
            t = self.tubes[tid]
            for b in t.bands:
                for k in range(b.n):
                    fi = b.i0 + k
                    assert isinstance(self.F[fi], dict), 'skin before painting'
                    if not self.F[fi]['two'] or self.Fin[fi] is not None: continue
                    self.F[fi]['two'] = False
                    self.Fin[fi] = dict(self.F[fi])

    def build(self):
        """The painted model: the model's faces (cut into cells where painted), inside skins turned inward, fittings."""
        faces = []
        for fi, f in enumerate(self.F):
            faces += f if isinstance(f, list) else [f]
            g = self.Fin[fi]
            if g is not None:
                for cf in (g if isinstance(g, list) else [g]):
                    h = dict(cf); h['P'] = cf['P'][::-1]; h['n'] = [-x for x in cf['n']]
                    faces.append(h)
        faces += self.extra
        m = dict(self.m); m['faces'] = faces
        return m


# ---------------------------------------------------------------- flat faces (plates, boxes): cells from a grid on each quad
class QCell:
    __slots__ = ('fi', 'c', 'n', 'a', 'b', 'lit', 'P', 'x', 'y', 'z')


def _paint_quads(self, idxs, fn, cell=0.02):
    """Call fn(cell) for a grid of cells on each listed quad face (a: 0..1 from P0 to P1, b: 0..1 from P0 to P3).
    Returns as `paint` does: None leaves the cell, else a colour / Lac / Flat."""
    for fi in idxs:
        base = self.m['faces'][fi]; prev = self.F[fi]
        P = [np.array(p) for p in base['P']]
        assert len(P) == 4, f'face {fi} is not a quad'
        wa = max(np.linalg.norm(P[1] - P[0]), np.linalg.norm(P[2] - P[3])); wb = max(np.linalg.norm(P[3] - P[0]), np.linalg.norm(P[2] - P[1]))
        na = max(1, math.ceil(wa / cell - 1e-9)); nb = max(1, math.ceil(wb / cell - 1e-9))
        n = np.array(base['n']); cells = []
        def pt(a, b): return (1 - b) * ((1 - a) * P[0] + a * P[1]) + b * ((1 - a) * P[3] + a * P[2])
        for ib in range(nb):
            for ia in range(na):
                a0, a1, b0, b1 = ia / na, (ia + 1) / na, ib / nb, (ib + 1) / nb
                Q = [pt(a0, b0), pt(a1, b0), pt(a1, b1), pt(a0, b1)]
                c = QCell(); c.fi = fi; c.P = Q; c.c = sum(Q) / 4; c.n = n; c.a = (a0 + a1) / 2; c.b = (b0 + b1) / 2
                c.x, c.y, c.z = (float(v) for v in c.c); c.lit = float(n @ GLOSS)
                cells.append((Q, fn(c), c))
        if all(r is None for _, r, _ in cells):
            continue
        if isinstance(prev, list):
            cens = np.array([np.mean(pf['P'], 0) for pf in prev]); out = []
            for Q, r, c in cells:
                old = prev[int(np.argmin(np.sum((cens - c.c) ** 2, 1)))]
                f = dict(old); f['P'] = [list(map(float, q)) for q in Q]
                out.append(f if r is None else self._apply(f, r, c))
            self.F[fi] = out; continue
        first = cells[0][1]
        if first is not None and all(self._key(r) == self._key(first) for _, r, _ in cells):
            self.F[fi] = self._apply(dict(prev), first, cells[0][2]); continue
        out = []
        for Q, r, c in cells:
            f = dict(prev); f['P'] = [list(map(float, q)) for q in Q]
            out.append(f if r is None else self._apply(f, r, c))
        self.F[fi] = out


def _hide(self, idxs):
    """Drop faces from the built model."""
    for i in idxs: self.F[i] = []


Job.paint_quads = _paint_quads
Job.hide = _hide


# ---------------------------------------------------------------- discs (drum heads, cymbal-like polygons): rings x sectors
class DCell:
    __slots__ = ('fi', 'c', 'n', 'rho', 'px', 'py', 'x', 'y', 'z', 'lit', 'P', 'ang')


def _paint_disc(self, fi, fn, nr=16, na=4, up=None):
    """Cut an n-gon face into rings and sectors and call fn(cell): rho (0 centre .. 1 edge), px/py (-1..1 across the
    face, py up the screen), ang (atan2(py, px)). Returns as `paint` does."""
    base = self.m['faces'][fi]; prev = self.F[fi]
    V = [np.array(p) for p in base['P']]; n = np.array(base['n']); C = sum(V) / len(V)
    R = float(np.mean([np.linalg.norm(v - C) for v in V]))
    upv = np.array(up if up is not None else ((0.0, 1.0, 0.0) if abs(n[1]) < 0.8 else (0.0, 0.0, -1.0)))
    upv = upv - (upv @ n) * n; upv /= np.linalg.norm(upv); right = np.cross(upv, n)
    out = []; any_ = False
    for k in range(len(V)):
        A, B = V[k], V[(k + 1) % len(V)]
        for ia in range(na):
            E0 = A + (B - A) * (ia / na); E1 = A + (B - A) * ((ia + 1) / na)
            for ir in range(nr):
                r0, r1 = ir / nr, (ir + 1) / nr
                Q = [C + r0 * (E0 - C), C + r1 * (E0 - C), C + r1 * (E1 - C), C + r0 * (E1 - C)]
                if ir == 0: Q = [C, Q[1], Q[2]]
                c = DCell(); c.fi = fi; c.P = Q; c.c = sum(Q) / len(Q); c.n = n; c.rho = (r0 + r1) / 2
                d = c.c - C; c.px = float(d @ right) / R; c.py = float(d @ upv) / R; c.ang = math.atan2(c.py, c.px)
                c.x, c.y, c.z = (float(v) for v in c.c); c.lit = float(n @ GLOSS)
                r = fn(c); f = dict(prev) if isinstance(prev, dict) else dict(prev[0])
                f['P'] = [list(map(float, q)) for q in Q]
                if r is not None: any_ = True; f = self._apply(f, r, c)
                out.append(f)
    if any_: self.F[fi] = out


Job.paint_disc = _paint_disc
