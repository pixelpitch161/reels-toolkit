"""SOPRILLO SAX's low-poly model for BALLFIGHT Studio (a fighter on the try-out workbench, 2026-12-09).

Writes studio/crates/bf-content/data/models/SOPRILLO SAX.json in the format of the exported models (format 1: faces
with P, n, rgb, spec, emit, gid, two), centred on its bounding box and scaled to fit a unit sphere, in CLARINET.json's
frame. Built from two photos of real Eppelsheim soprillos (Wikimedia Commons; sources, licences and what they show are
in studio/reference/models/soprillo_sax/NOTES.md). The constants marked PHOTO come from them. It is SOPRANO SAX's
script's method (studio/tools/models/soprano_sax_model.py) with the soprillo's own proportions: a third of a metre
of tube, a mouthpiece a tenth of its length and fatter than the tube it sits on, keys as big as the body is wide,
and a short sharp bell.

Run from the clone root: python studio/scripts/models/soprillo_sax_model.py
"""

import json
import math
import os

# colours: SOPRANO SAX's gold lacquer ramp (the museum soprillo is the same gold lacquer), pearls and ebonite
GOLD = [212.0, 169.0, 100.0]      # base lacquer #D4A964 (photo 04, warm)
GOLD_HI = [245.0, 210.0, 156.0]   # light #F5D29C
GOLD_DK = [128.0, 79.0, 39.0]     # rods, mid-dark #804F27
NECK = GOLD                       # the neck: the body's lacquer in every photo
RING = [74.0, 65.0, 41.0]         # the receiver ring #4A4129
CUP = [221.0, 186.0, 108.0]       # key cups #DDBA6C
PEARL = [252.0, 242.0, 240.0]     # mother-of-pearl touches #FCF2F0
RIM = [255.0, 244.0, 204.0]       # the bell's rolled rim #FFF4CC
THROAT = [60.0, 34.0, 12.0]       # inside the bell, toward #0F0601
MOUTH = [14.0, 14.0, 16.0]        # hard rubber mouthpiece #0B0B0B
LIG = [104.0, 93.0, 59.0]         # ligature #685D3B
CORK = [60.0, 48.0, 32.0]         # cork #3C3020
FELT = [52.0, 55.0, 47.0]         # thumb hook
LIG_GOLD = [226.0, 184.0, 96.0]   # PHOTO: the gold ligature
PAD = [86.0, 62.0, 40.0]          # PHOTO: the dark pads in the cups
PLATE = [255.0, 236.0, 190.0]     # PHOTO: the mirror-bright side plate
SIDES = 8

faces = []


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def add(a, b):
    return [a[i] + b[i] for i in range(3)]


def mul(a, s):
    return [x * s for x in a]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def dot(a, b):
    return sum(a[i] * b[i] for i in range(3))


def unit(a):
    n = math.sqrt(dot(a, a)) or 1.0
    return [x / n for x in a]


def face(pts, rgb, spec=0.9, two=False, out=None):
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    if out is not None and dot(n, out) < 0:
        pts = pts[::-1]
        n = mul(n, -1.0)
    faces.append(dict(P=[list(p) for p in pts], emit=False, gid=2, n=n, rgb=list(rgb), spec=spec, two=two))


def frame_at(path, i):
    """A tangent and two normals at point i of a polyline (parallel-transport-free but stable for these paths)."""
    a = path[max(i - 1, 0)]
    b = path[min(i + 1, len(path) - 1)]
    t = unit(sub(b, a))
    ref = [0.0, 0.0, 1.0] if abs(t[2]) < 0.9 else [0.0, 1.0, 0.0]
    u = unit(cross(t, ref))
    v = unit(cross(t, u))
    return t, u, v


def sweep(path, radii, rgb, spec=0.9, two=False, caps=False):
    """A tube along `path` (points) with a radius per point, SIDES quads round each segment."""
    rings = []
    for i, c in enumerate(path):
        _, u, v = frame_at(path, i)
        r = radii[i] if isinstance(radii, list) else radii
        rings.append([add(c, add(mul(u, r * math.cos(2 * math.pi * j / SIDES)),
                                   mul(v, r * math.sin(2 * math.pi * j / SIDES)))) for j in range(SIDES)])
    for i in range(len(path) - 1):
        for j in range(SIDES):
            j2 = (j + 1) % SIDES
            q = [rings[i][j], rings[i + 1][j], rings[i + 1][j2], rings[i][j2]]
            mid = mul(add(path[i], path[i + 1]), 0.5)
            centre = mul(add(add(q[0], q[1]), add(q[2], q[3])), 0.25)
            face(q, rgb, spec, two, out=sub(centre, mid))
    if caps:
        for end, sign in ((0, -1.0), (len(path) - 1, 1.0)):
            t, _, _ = frame_at(path, end)
            face(rings[end], rgb, spec, False, out=mul(t, sign))


def line(a, b, n=2):
    return [add(a, mul(sub(b, a), k / n)) for k in range(n + 1)]


def arc(c, r, a0, a1, z0, z1, n=8):
    """An arc in the xy plane round c from angle a0 to a1 (degrees), z moving from z0 to z1."""
    out = []
    for k in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * k / n)
        out.append([c[0] + r * math.cos(a), c[1] + r * math.sin(a), z0 + (z1 - z0) * k / n])
    return out


def cylinder_y(x, z, y0, y1, r, rgb, spec=0.9):
    sweep([[x, y0, z], [x, y1, z]], r, rgb, spec, caps=True)


# All sizes in centimetres. PHOTO (the museum's gold-lacquer soprillo, upright, bell down, 515 px tall for the
# 33 cm horn): the axis runs down y from the mouthpiece tip (y = +16.5) to the bell rim (y = -16.5); +x is the
# player's right (the palm keys, the side plate, the rods and the low spatulas), +z the front (the pad cups).
L = 33.0                      # the soprillo with its mouthpiece: 33 cm (30 cm without)
TOP = L / 2
GIRTH = 4.0                   # the body thickened for the sprite (the ball shows it about 35 pixels long), far
                              # more than SOPRANO SAX's 1.6: the smallest sax is drawn stubby
KEYS = 2.2                    # and its keys, already as wide as the tube, grow with it


def y_at(pct):
    """The height of a point `pct` per cent down the horn."""
    return TOP - L * pct / 100.0


def body_r(pct):
    """PHOTO: the tube's outer radius at `pct`: a straight cone, 0.45 cm at the mouthpiece (14 px across) to 0.96 cm
    just above the bell (30 px), thickened by GIRTH."""
    stations = [(10.5, 0.45 * GIRTH), (50, 0.72 * GIRTH), (91, 0.96 * GIRTH)]
    for (p0, r0), (p1, r1) in zip(stations, stations[1:]):
        if p0 <= pct <= p1:
            return r0 + (r1 - r0) * (pct - p0) / (p1 - p0)
    return stations[-1][1] if pct > 91 else stations[0][1]


def axis(pcts):
    return [[0.0, y_at(p), 0.0] for p in pcts]


def disc_key(pct, out_x, r, rgb, thick=0.22):
    """A round key on a stalk, its centre `out_x` to the side of the tube's surface, its face to the front."""
    rb = body_r(pct)
    sx = 1.0 if out_x >= 0 else -1.0
    c = [sx * rb + out_x, y_at(pct), 0.12]
    sweep([[sx * rb, y_at(pct), 0.0], c], 0.2, GOLD_DK, spec=0.8)
    sweep([[c[0], c[1], c[2] - thick / 2], [c[0], c[1], c[2] + thick / 2]], r * KEYS, rgb, spec=1.0, caps=True)


# the mouthpiece (0 to 10.7 %): black ebonite, a wedge beak and a barrel fatter than the tube under it
sweep(axis([0.0, 2.0, 5.0, 10.7]), [0.9, 1.9, 2.3, 2.2], MOUTH, spec=0.3, caps=True)
# the gold ligature band (5 to 9.5 %) and its two screws to the player's right
sweep(axis([5.0, 9.5]), 2.5, LIG_GOLD, spec=1.0, caps=True)
for pct in (6.0, 8.5):
    sweep([[2.4, y_at(pct), 0.0], [3.4, y_at(pct), 0.0]], 0.42, GOLD_HI, spec=0.9, caps=True)
# the octave key ON the mouthpiece (the soprillo's own oddity): a pad on the mouthpiece's back above the ligature,
# and its lever running down the back to the left hand
sweep([[0.0, y_at(3.6), -2.0], [0.0, y_at(3.6), -2.6]], 0.75, CUP, spec=1.0, caps=True)
sweep([[0.0, y_at(3.6), -2.6], [0.0, y_at(11.0), -2.8], [0.0, y_at(22.0), -(body_r(22) + 0.5)],
       [0.0, y_at(27.0), -(body_r(27) + 0.15)]], 0.16, GOLD_DK, spec=0.8)
# the receiver ring where the mouthpiece meets the tube
sweep(axis([10.4, 12.5]), body_r(12) + 0.45, RING, spec=0.6, caps=True)
# the body: a straight cone (10.5 to 91 %)
pcts = [10.5 + 80.5 * k / 8 for k in range(9)]
sweep(axis(pcts), [body_r(p) for p in pcts], GOLD, spec=0.9)
# the bell: PHOTO a short sharp flare in the last 9 %, 95 px across at the rim (3.0 cm radius), a rolled rim, and the
# dark throat inside
bell = [91.0, 94.0, 97.0, 99.0, 100.0]
sweep(axis(bell), [body_r(91), 4.6, 5.8, 7.0, 7.6], GOLD, spec=1.0, two=True)
sweep(axis([99.4, 100.3]), 7.75, RIM, spec=1.0, caps=False)
face([[7.0 * math.cos(2 * math.pi * j / SIDES), y_at(99.5), 7.0 * math.sin(2 * math.pi * j / SIDES)]
      for j in range(SIDES)], THROAT, spec=0.0, two=True)

# PHOTO: the column of round pad cups down the front (25 to 75 %), each as wide as the tube, a dark pad in each and a
# pearl on the three the fingers press
for n, pct in enumerate((26.0, 33.0, 40.0, 47.5, 55.0, 62.5, 70.0, 76.0)):
    r = body_r(pct)
    s = (0.52 + 0.035 * n) * KEYS
    sweep([[0.0, y_at(pct), r - 0.05], [0.0, y_at(pct), r + 0.3]], s, CUP, spec=0.9, caps=True)
    sweep([[0.0, y_at(pct), r + 0.3], [0.0, y_at(pct), r + 0.34]], s * 0.72, PAD, spec=0.1, caps=True)
    if n in (1, 2, 4):
        sweep([[0.0, y_at(pct), r + 0.34], [0.0, y_at(pct), r + 0.46]], s * 0.5, PEARL, spec=1.0, caps=True)

# PHOTO: two big round palm-key touches on long stalks at the upper right (23 and 27 %), far outside the tube
disc_key(22.5, 2.2, 0.6, GOLD_HI)
disc_key(29.5, 2.9, 0.62, GOLD_HI)
# PHOTO: the big mirror-bright oval plate at mid right (47 %)
plate_c = [body_r(47) + 2.0, y_at(47.0), 0.1]
sweep([[body_r(47), y_at(47.0), 0.0], plate_c], 0.12, GOLD_DK, spec=0.8)
face([[plate_c[0] + 1.05 * math.cos(2 * math.pi * j / 10), plate_c[1] + 1.9 * math.sin(2 * math.pi * j / 10), 0.22]
      for j in range(10)], PLATE, spec=1.0, two=True)
# PHOTO: disc keys on stalks sticking out to the LEFT (62 and 68 %)
disc_key(60.0, -2.0, 0.55, CUP)
disc_key(69.0, -2.4, 0.6, CUP)
# PHOTO: the low spatula keys at the lower right (82 to 88 %): two flat paddles
for pct0, pct1, out in ((78.0, 84.5, 2.4), (84.0, 90.0, 2.8)):
    r0 = body_r(pct0)
    pad = [[r0 + 0.25, y_at(pct0), 0.2], [r0 + out, y_at(pct0 + 0.6), 0.3], [r0 + out, y_at(pct1), 0.3],
           [r0 + 0.25, y_at(pct1), 0.2]]
    face(pad, GOLD_HI, spec=1.0, two=True)
    sweep([[r0, y_at((pct0 + pct1) / 2), 0.1], [r0 + 0.5, y_at((pct0 + pct1) / 2), 0.22]], 0.11, GOLD_DK, spec=0.8)

# PHOTO: the long rods down the right side (30 to 88 %) and a shorter one on the left, on ball posts
for dz, (p0, p1), side in ((0.3, (30.0, 88.0), 1.0), (-0.25, (33.0, 84.0), 1.0),
                           (0.25, (24.0, 60.0), -1.0)):
    rod = [[side * (body_r(p) + 0.4), y_at(p), dz] for p in (p0, (p0 + p1) / 2, p1)]
    sweep(rod, 0.12, GOLD_DK, spec=0.9)
    for p in (p0, (p0 + p1) / 2, p1):
        sweep([[side * body_r(p), y_at(p), dz], [side * (body_r(p) + 0.44), y_at(p), dz]], 0.11, GOLD_DK, spec=0.8)

# the thumb hook on the back (58 %)
sweep([[0.0, y_at(58.0), -body_r(58.0)], [0.0, y_at(58.0), -(body_r(58.0) + 0.5)],
       [0.0, y_at(55.5), -(body_r(58.0) + 0.6)]], 0.16, FELT, spec=0.2, caps=True)

# held as a player holds it: about 28 degrees off vertical, bell forward and down (+x), mouthpiece at -x, as CLARINET
TILT = math.radians(28.0)     # held as the soprano and the clarinet are
for f in faces:
    f['P'] = [[p[0] * math.cos(TILT) - p[1] * math.sin(TILT), p[0] * math.sin(TILT) + p[1] * math.cos(TILT), p[2]]
              for p in f['P']]
    n = f['n']
    f['n'] = [n[0] * math.cos(TILT) - n[1] * math.sin(TILT), n[0] * math.sin(TILT) + n[1] * math.cos(TILT), n[2]]

# centre on the bounding box, scale to the unit sphere
pts = [p for f in faces for p in f['P']]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
c = [(lo[i] + hi[i]) / 2 for i in range(3)]
s = max(math.sqrt(dot(sub(p, c), sub(p, c))) for p in pts)
for f in faces:
    f['P'] = [[(p[i] - c[i]) / s for i in range(3)] for p in f['P']]

doc = {
    "about": "SOPRILLO SAX: a from-scratch low-poly model (studio/scripts/models/soprillo_sax_model.py) built from "
             "photos of real Eppelsheim soprillos, centred on its bounding box and scaled to fit a unit sphere, in "
             "CLARINET.json's frame (mouthpiece up at -x, bell down at +x, keys to the front)",
    "faces": faces,
    "fields": {
        "P": "the face's vertices, k x 3 (x, y, z; y up), in drawing order (a fan from the first vertex)",
        "emit": "its colour is used as it is, unshaded",
        "gid": "group id: 1 marks the ground group, anything else is the instrument (the sprite renderer maps it to 2)",
        "n": "its unit normal",
        "rgb": "its colour, 0..255",
        "spec": "specular strength (0: none)",
        "two": "drawn from both sides",
    },
    "format": 1,
    "name": "SOPRILLO SAX",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer).",
    "source": {"module": "studio/scripts/models/soprillo_sax_model.py", "scene": "modern", "size": 1.0, "yaw": 0},
}
here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "SOPRILLO SAX.json")
with open(out, "w") as fh:
    json.dump(doc, fh, indent=1)
print(f"{len(faces)} faces -> {os.path.normpath(out)}")
