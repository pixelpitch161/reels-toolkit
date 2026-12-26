"""Anatomy of a kit model: finds the tubes its faces were built as (rings of quads along an axis), so a design can be
laid out along the instrument's own shape: distance along a tube, angle round it, its radius, which part it is.

A model's faces are in builder order. `tube()` writes n quads [A_k, A_k+1, B_k+1, B_k] round one segment (a band);
`path()`, `bend()` and `flare()` write bands end to end. Bands whose ends meet are chained into one tube.
"""
import json, math, copy
import numpy as np

REPO = '/home/claude/reels-toolkit/studio/crates/bf-content/data'


def load(name):
    return json.load(open(f'{REPO}/models/{name}.json'))


def _near(a, b, eps=1e-7):
    return abs(a[0] - b[0]) < eps and abs(a[1] - b[1]) < eps and abs(a[2] - b[2]) < eps


class Band:
    """n quads round one segment of a tube: ring A (start) to ring B (end)."""
    def __init__(self, i0, faces):
        self.i0 = i0; self.n = len(faces)
        self.A = np.array([f['P'][0] for f in faces]); self.B = np.array([f['P'][3] for f in faces])
        self.cA = self.A.mean(0); self.cB = self.B.mean(0)
        self.rA = float(np.linalg.norm(self.A - self.cA, axis=1).mean())
        self.rB = float(np.linalg.norm(self.B - self.cB, axis=1).mean())
        self.len = float(np.linalg.norm(self.cB - self.cA))
        self.rgb = tuple(faces[0]['rgb']); self.two = faces[0]['two']


def find_bands(m):
    F = m['faces']; out = []; i = 0; N = len(F)
    while i < N:
        f = F[i]
        if len(f['P']) != 4:
            i += 1; continue
        j = i
        while j + 1 < N and len(F[j + 1]['P']) == 4 and _near(F[j + 1]['P'][0], F[j]['P'][1]) and _near(F[j + 1]['P'][3], F[j]['P'][2]):
            j += 1
            if _near(F[j]['P'][1], F[i]['P'][0]) and _near(F[j]['P'][2], F[i]['P'][3]):
                break
        closed = j > i + 1 and _near(F[j]['P'][1], F[i]['P'][0]) and _near(F[j]['P'][2], F[i]['P'][3])
        if closed:
            out.append(Band(i, F[i:j + 1])); i = j + 1
        else:
            i += 1
    return out


class Tube:
    def __init__(self, bands, tid):
        self.id = tid; self.bands = bands
        self.i0 = bands[0].i0; self.i1 = bands[-1].i0 + bands[-1].n     # face index range [i0, i1)
        s = 0.0; self.s0 = []
        for b in bands:
            self.s0.append(s); s += b.len
        self.L = s
        self.c0 = bands[0].cA; self.c1 = bands[-1].cB
        self.r0 = bands[0].rA; self.r1 = bands[-1].rB
        self.rgb = bands[0].rgb

    def __repr__(self):
        return (f'Tube#{self.id} faces {self.i0}-{self.i1 - 1} bands={len(self.bands)} n={self.bands[0].n} L={self.L:.3f} '
                f'r={self.r0:.3f}->{self.r1:.3f} from={np.round(self.c0, 2).tolist()} to={np.round(self.c1, 2).tolist()} rgb={self.rgb}')


def find_tubes(m, join=1e-6):
    bands = find_bands(m); tubes = []; cur = []
    for b in bands:
        if cur and cur[-1].i0 + cur[-1].n == b.i0 and np.linalg.norm(cur[-1].cB - b.cA) < join and abs(cur[-1].rB - b.rA) < 0.02 + join and cur[-1].rgb == b.rgb:
            cur.append(b)
        else:
            if cur: tubes.append(Tube(cur, len(tubes)))
            cur = [b]
    if cur: tubes.append(Tube(cur, len(tubes)))
    return tubes


def face_owner(m, tubes):
    """For each face index: (tube, band index, k round the ring) or None."""
    own = [None] * len(m['faces'])
    for t in tubes:
        for bi, b in enumerate(t.bands):
            for k in range(b.n):
                own[b.i0 + k] = (t, bi, k)
    return own
