"""Draws the crowd of the Main Event's hall (bf-picture, ring/entrance/people.rs) once and writes it as art files.

    python3 bake.py            # writes ../../crates/bf-picture/src/ring/entrance/people/<outfit>.png and .json

`people.py` draws a person at their own size: a picture of materials and tones. What depends on the fight is left open,
so the app can fill it in without drawing people itself: a fan's colours, and the light on the edges (it comes from the
ring, so from another side at every seat). Every pixel therefore keeps
    page one of the PNG (its upper half): the material (0 = nothing), and the tone (0 dark .. 2 light) times 64
    page two (its lower half): where the pixel's edge faces, 1..16 (0 = no edge)
and every material is `[kind, r, g, b]`, or `[kind, k, q]` when it is the fighter's colour (brought up to 130 if it is
darker) with its lightness times k and its strength of colour times q. `[kind, k, q, r, g, b]` is the plain colour
(r, g, b), unless the fighter's is so near to it that it would not show.
"""
import json, math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import people as P

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../crates/bf-picture/src/ring/entrance/people')
OUTFITS = ['modern', 'street', 'future', 'formal', 'hats30', 'winter', 'summer']
KINDS = {'skin': 1, 'emit': 2, 'flat': 3}                 # everything else is cloth: 0
T0 = (201, 87, 143)
PROBES = [T0, (240, 140, 50), (130, 170, 255), (225, 60, 60), (70, 200, 120), (250, 230, 90), (150, 90, 220), (235, 235, 240), (60, 210, 230), (140, 150, 40), (255, 120, 200)]
WIDE = 512


class Fig(P._Fig):
    """The pen, but the light on the edges is kept as the way the edge faces."""
    def __init__(self, *a):
        super().__init__(*a)
        self.dir = np.zeros(self.mat.shape, np.uint8)
        P_LAST.append(self)

    def flush(self, shadow=True, rim=True, fade=False):
        g = self.gm > 0
        if not g.any():
            return
        r, sh = self.r, P._sh
        if shadow:
            s = sh(g, 0, 1)
            if r >= 8:
                s |= sh(g, 0, 2)
            if r >= 6:
                s |= sh(g, 1, 0) | sh(g, -1, 0)
            hit = s & ~g & (self.mat > 0)
            t = self.tone[hit]
            self.tone[hit] = np.where(t > 0, t - 1, 0)
            self.dir[hit] = 0
        d = np.zeros(g.shape, np.uint8)
        if rim:
            edge = g & ~(sh(g, 1, 0) & sh(g, -1, 0) & sh(g, 0, 1) & sh(g, 0, -1))
            k = 1 if r < 5 else 2 if r < 9 else 3
            b = g.astype(np.float32)
            acc = b.copy()
            for i in range(1, k + 1):
                acc += sh(b, i, 0) + sh(b, -i, 0)
            b = acc.copy()
            for i in range(1, k + 1):
                b += sh(acc, 0, i) + sh(acc, 0, -i)
            gx, gy = sh(b, 1, 0) - sh(b, -1, 0), sh(b, 0, 1) - sh(b, 0, -1)
            n = np.sqrt(gx * gx + gy * gy)
            emit = np.array([k2 == 'emit' for _, k2 in self.mats])[self.gm]
            if self.nor is not None:
                edge &= ~self.nor
                self.nor = None
            a = np.round(np.arctan2(gy, gx) / (math.pi / 8)).astype(int) % 16 + 1
            on = edge & ~emit
            d[on] = a[on]
            # something as thin as the edge itself faces the light wherever it comes from
            lit = round(math.atan2(self.L[1], self.L[0]) / (math.pi / 8)) % 16 + 1
            sx, sy = (max(-1, min(1, round(q * 1.2))) for q in self.L)
            opened = ~sh(g, -sx, -sy)
            if sx and sy:
                opened |= ~sh(g, -sx, 0) | ~sh(g, 0, -sy)
            d[on & opened & (n < 1.5)] = lit
            if fade and self.L[1] < .3:
                d[self.V >= 2.8] = 0
        self.mat[g] = self.gm[g]
        self.tone[g] = self.gt[g]
        self.dir[g] = d[g]
        self.gm[:] = 0


P_LAST = []
P._Fig = Fig


def shape(seed, view, r, outfit, team, pose, a16, **over):
    P._SHAPES.clear()
    P_LAST.clear()
    mat, tone, mats, at, lamp = P._shape(seed, view, r, outfit, team, pose, a16, tuple(sorted(over.items())))
    f = P_LAST[-1]
    ys, xs = np.nonzero(f.mat)
    d = f.dir[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    assert d.shape == mat.shape and view != 'side_r'
    return mat, np.minimum(tone, 2), d, mats, at, lamp


class Page:
    """Sprites side by side on shelves."""
    def __init__(self):
        self.x = self.y = self.h = 0
        self.items = []

    def add(self, a, b):
        h, w = a.shape
        if self.x + w > WIDE:
            self.x, self.y, self.h = 0, self.y + self.h, 0
        at = (self.x, self.y)
        self.items.append((at, a, b))
        self.x, self.h = self.x + w, max(self.h, h)
        return at

    def picture(self):
        n = self.y + self.h
        o = np.zeros((2 * n, WIDE), np.uint8)
        for (x, y), a, b in self.items:
            o[y:y + a.shape[0], x:x + a.shape[1]] = a
            o[n + y:n + y + a.shape[0], x:x + a.shape[1]] = b
        return o


def boosted(t):
    hi = max(t)
    return P._sat(t, 130 / max(hi, 1)) if hi < 130 else t


def fit(pairs):
    """The lightness and the strength of colour (each times so much) that make these colours out of the fighters'."""
    best = (1e9, 1, 1)
    pairs = [(boosted(t), c) for t, c in pairs]
    off = lambda k, q: max(max(abs(a - b) for a, b in zip(P._sat(t, k, q), c)) for t, c in pairs)
    k0, q0, step = 1.0, 1.0, .32
    while step > .004:
        best = min([best] + [(off(k, q), k, q) for i in range(-3, 4) for j in range(-3, 4) for k, q in [(k0 + i * step, q0 + j * step)] if k > 0 and q >= 0])
        _, k0, q0 = best
        step /= 2
    return round(k0, 3), round(q0, 3), best[0]


def bake(outfit):
    page, folk = Page(), []

    def one(group, seed, view, r, fan, poses, a16):
        """One person at one size, in every pose: its materials and its pictures."""
        table, pics = {}, []
        for name, pose, over in poses:
            mat, tone, d, mats, at, lamp = shape(seed, view, r, outfit, T0 if fan else None, pose, a16, **over)
            seen = [m for m in np.unique(mat) if m]
            cols = {m: [mats[m]] for m in seen}
            if fan:
                where = {m: tuple(q[0] for q in np.nonzero(mat == m)) for m in seen}
                for t in PROBES[1:]:
                    mat2, _, _, mats2, _, _ = shape(seed, view, r, outfit, t, pose, a16, **over)
                    assert mat2.shape == mat.shape, (outfit, seed, view, pose)
                    for m in seen:
                        cols[m].append(mats2[mat2[where[m]]])
            idx = np.zeros(len(mats), np.uint8)
            for m in seen:
                key = tuple(cols[m])
                idx[m] = table.setdefault(key, len(table) + 1)
            assert len(table) < 64, (outfit, seed, len(table))
            x, y = page.add(idx[mat] | tone.astype(np.uint8) << 6, d)
            pics.append([name, x, y, mat.shape[1], mat.shape[0], int(at[0]), int(at[1])] + ([int(lamp[0]), int(lamp[1])] if lamp else []))
        rows = []
        for key in table:
            kind = KINDS.get(key[0][1], 0)
            c = np.array([k[0] for k in key], float)
            if len(set(k[0] for k in key)) == 1:
                rows.append([kind, *map(int, c[0])])
                continue
            # a scarf's bands: cream, or on a pale scarf a darker shade of it
            cream = [tuple(k[0]) == P.CREAM for k in key]
            k, q, off = fit([(t, v) for t, v, w in zip(PROBES, c, cream) if not w])
            WORST.append(off)
            rows.append([kind, k, q] + (list(P.CREAM) if any(cream) else []))
        folk.append(dict(group=group, r=r, fan=fan, mats=rows, pics=pics))

    free = [('idle', 'idle', {}), ('clap0', 'clap', dict(lift=0.0)), ('clap1', 'clap', {})]
    for p in ('arms', 'one', 'point') + (('phone',) if outfit in P._PHONES else ()):
        free += [(p + '0', p, dict(lift=.5)), (p + '1', p, {})]
    wave = [('wave%d' % i, 'wave', dict(phase=i) if i else {}) for i in range(4)]
    scarf = outfit in P._SCARVES and outfit != 'formal'
    DOWN, UP, ASIDE = 4, 12, 2
    for j in range(24):
        fan = j % 6 != 5
        one('far', 11 + 37 * j, 'front', 5, fan, free + (wave if fan and scarf else []), DOWN)
    for r in (8, 9, 10, 11, 12):
        for j in range(6):
            fan = j != 5
            one('near', 101 + 41 * j + 13 * r, 'back', r, fan, free + (wave if fan and scarf else []), UP)
    for x in ((300, 6, 'wave'), (317, 6, 'arms'), (334, 7, 'one'), (351, 6, 'phone')):
        po = x[2] if x[2] != 'wave' or scarf else 'arms'
        one('side', x[0], 'side_l', x[1], True, wave if po == 'wave' else [(po + '1', po, {})], ASIDE)
    for seed in (71, 74):
        one('sign', seed, 'front', 6, True, [('sign', 'sign', {})], DOWN)
    for seed, r, fan in ((1, 19, True), (4, 19, False), (12, 18, False), (5, 19, True), (9, 19, True)):
        one('big', seed, 'back', r, fan, [('idle', 'idle', {})], UP)
    return page.picture(), folk


WORST = []
if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for outfit in sys.argv[1:] or OUTFITS:
        WORST.clear()
        img, folk = bake(outfit)
        Image.fromarray(img, 'L').save(f'{OUT}/{outfit}.png', optimize=True)
        with open(f'{OUT}/{outfit}.json', 'w') as f:
            f.write('[\n' + ',\n'.join(json.dumps(q, separators=(',', ':')) for q in folk) + '\n]\n')
        print(outfit, img.shape, os.path.getsize(f'{OUT}/{outfit}.png') // 1024, 'KB +', os.path.getsize(f'{OUT}/{outfit}.json') // 1024, 'KB; people', len(folk), 'pictures', sum(len(q['pics']) for q in folk), 'materials <=', max(len(q['mats']) for q in folk), 'colour off by <=', round(max(WORST), 1), 'median', round(float(np.median(WORST)), 1))
