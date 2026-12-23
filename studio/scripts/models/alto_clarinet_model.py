"""ALTO CLARINET's low-poly model for BALLFIGHT Studio (the 56th fighter, 2026-12-22).

Writes studio/crates/bf-content/data/models/ALTO CLARINET.json in the format of the exported models (format 1: faces
with P, n, rgb, spec, emit, gid, two), centred on its bounding box and scaled to fit a unit sphere, in CLARINET.json's
frame. Built from photos of real modern E flat alto clarinets (Wikimedia Commons; sources, licences and what they show
are in studio/reference/models/alto_clarinet/). The numbers marked PHOTO come from them: the side profile (neck, U bend,
bell) from the Buffet Prestige 1503, the keywork from the Yamaha YCL-631 II.

Run from the clone root: python studio/scripts/models/alto_clarinet_model.py
"""

import json
import math
import os

WOOD = [44.0, 36.0, 38.0]         # PHOTO: grenadilla, nearly black, a warm brown where the light falls
WOOD_DK = [27.0, 22.0, 25.0]      # the seams
SILVER = [208.0, 213.0, 222.0]    # PHOTO: silver plate: the neck, the bell, the keys
SILVER_HI = [238.0, 242.0, 248.0] # the rims and the pad cups' faces
SILVER_DK = [128.0, 134.0, 146.0] # the rods and the posts
THROAT = [176.0, 180.0, 190.0]    # inside the bell (PHOTO: as bright as outside, striped)
DEEP = [70.0, 74.0, 84.0]         # and further in
MOUTH = [18.0, 17.0, 20.0]        # the ebonite mouthpiece
REED = [214.0, 184.0, 128.0]      # the cane
GOLD = [224.0, 184.0, 96.0]       # PHOTO: the maker's gold lettering on the upper joint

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
    """The tangent at point i of a path and two normals; paths bend (nearly) in the xy plane, so one normal is nearly z."""
    t = unit(sub(path[min(i + 1, len(path) - 1)], path[max(i - 1, 0)]))
    ref = [0.0, 0.0, 1.0] if abs(t[2]) < 0.9 else [0.0, 1.0, 0.0]
    u = unit(cross(t, ref))
    return t, u, unit(cross(t, u))


def sweep(path, radii, rgb, spec=0.9, sides=8, two=False, caps=False, inside=False):
    """A tube along `path` with a radius a point; `inside` turns its faces inwards."""
    rings = []
    for i, c in enumerate(path):
        _, u, v = frame_at(path, i)
        r = radii[i] if isinstance(radii, list) else radii
        rings.append([add(c, add(mul(u, r * math.cos(2 * math.pi * (j + 0.5) / sides)),
                                 mul(v, r * math.sin(2 * math.pi * (j + 0.5) / sides)))) for j in range(sides)])
    for i in range(len(path) - 1):
        for j in range(sides):
            k = (j + 1) % sides
            q = [rings[i][j], rings[i + 1][j], rings[i + 1][k], rings[i][k]]
            mid = mul(add(path[i], path[i + 1]), 0.5)
            centre = mul(add(add(q[0], q[1]), add(q[2], q[3])), 0.25)
            out = sub(centre, mid)
            face(q, rgb, spec, two, out=mul(out, -1.0) if inside else out)
    if caps:
        for end, sign in ((0, -1.0), (len(path) - 1, 1.0)):
            t, _, _ = frame_at(path, end)
            face(rings[end], rgb, spec, False, out=mul(t, sign))


# PHOTO (Buffet, side on, 1100 px tall on the contact sheet): the wooden body is 705 px long and 28 px wide; the neck
# carries the mouthpiece 67 px behind the body and 120 px over it; the bell's U is 47 px under the body and its mouth
# 90 px across, 73 px in front of the body and level with a point 610 px down it. y runs up from the body's top, +x is
# the bell's side (the front of the instrument), +z the side turned to the camera.
LONG = 0.8 * 705.0            # a fifth shorter than life, so the neck, the keys and the bell are bigger in the ball
SLIM = 14.0                   # PHOTO: the body's radius
FAT = 2.35                    # and the body this much fatter: at a ball's size life's tube is 2 pixels wide
BODY = SLIM * FAT


def y_at(u):
    """`u` 0 to 1 down the wooden body."""
    return -LONG * u


def ring(y0, y1, r, rgb=None, x=0.0):
    sweep([[x, y0, 0.0], [x, y1, 0.0]], r, rgb or SILVER, spec=1.0, sides=10, caps=True)


# ---- the body: two joints of dark wood, silver rings at both ends and where they meet (PHOTO: 0.52 down)
for a, b in ((0.02, 0.51), (0.535, 0.985)):
    ys = [a + (b - a) * k / 3 for k in range(4)]
    sweep([[0.0, y_at(u), 0.0] for u in ys], BODY, WOOD, spec=0.55, sides=10)
ring(4.0, y_at(0.025), BODY + 4.0)
ring(y_at(0.505), y_at(0.518), BODY + 3.0, SILVER)
ring(y_at(0.518), y_at(0.528), BODY + 1.0, WOOD_DK)
ring(y_at(0.528), y_at(0.541), BODY + 3.0, SILVER)
ring(y_at(0.975), y_at(1.0) - 8.0, BODY + 4.0)
# PHOTO: the maker's name in gold, high on the upper joint
face([[-9.0, y_at(0.135), BODY + 0.6], [9.0, y_at(0.135), BODY + 0.6], [9.0, y_at(0.165), BODY + 0.6],
      [-9.0, y_at(0.165), BODY + 0.6]], GOLD, spec=0.4, two=True)

# ---- the neck: PHOTO a silver tube, up, then curving back to the player, with a collar at each end
neck = [[0.0, 2.0, 0.0], [0.0, 26.0, 0.0], [-5.0, 48.0, 0.0], [-17.0, 68.0, 0.0], [-33.0, 84.0, 0.0]]
sweep(neck, [15.0, 14.0, 14.0, 14.5, 15.5], SILVER, spec=1.0, sides=10)
way = unit([-1.0, 0.92, 0.0])     # the mouthpiece's lie
root = neck[-1]


def along(d):
    return add(root, mul(way, d))


sweep([along(-4.0), along(8.0)], 21.0, SILVER_HI, spec=1.0, sides=10, caps=True)
# ---- the mouthpiece: black, its beak cut away to the reed underneath; two silver ligature bands with their screws
sweep([along(8.0), along(40.0), along(62.0), along(88.0)], [19.0, 19.5, 16.5, 5.0], MOUTH, spec=0.8, sides=10, caps=True)
under = unit([-0.92, -1.0, 0.0])
flat = [along(26.0), along(86.0)]
for d0, d1, r in ((14.0, 23.0, 22.5), (31.0, 40.0, 22.5)):
    sweep([along(d0), along(d1)], r, SILVER, spec=1.0, sides=10, caps=True)
    at = along((d0 + d1) / 2)
    sweep([add(at, mul(under, 20.0)), add(at, mul(under, 33.0))], 4.5, SILVER_HI, spec=1.0, sides=6, caps=True)
face([add(add(flat[0], mul(under, 20.5)), [0.0, 0.0, -9.0]), add(add(flat[0], mul(under, 20.5)), [0.0, 0.0, 9.0]),
      add(add(flat[1], mul(under, 6.0)), [0.0, 0.0, 6.0]), add(add(flat[1], mul(under, 6.0)), [0.0, 0.0, -6.0])],
     REED, spec=0.3, two=True)

# ---- the bell: PHOTO a silver U under the body, then up its front, flaring to a wide mouth that looks up, forward and a
# little to the camera (as in the Yamaha's front view), so its inside shows
bow = [[0.0, y_at(1.0), 0.0], [3.0, y_at(1.0) - 24.0, 0.0], [17.0, y_at(1.0) - 44.0, 0.0],
       [38.0, y_at(1.0) - 47.0, 0.0], [57.0, y_at(1.0) - 33.0, 0.0], [66.0, y_at(1.0) - 8.0, 0.0]]
sweep(bow, [21.0, 20.0, 20.0, 21.0, 22.5, 23.5], SILVER, spec=1.0, sides=12)
sweep([[65.0, y_at(1.0) - 12.0, 0.0], [68.0, y_at(1.0) + 1.0, 0.0]], 27.0, SILVER_HI, spec=1.0, sides=12, caps=True)
horn = [[66.0, y_at(1.0) - 8.0, 0.0], [73.0, y_at(1.0) + 32.0, 4.0], [83.0, y_at(1.0) + 72.0, 14.0],
        [97.0, y_at(1.0) + 106.0, 32.0], [113.0, y_at(1.0) + 128.0, 54.0]]
wide = [25.0, 29.0, 38.0, 54.0, 76.0]
sweep(horn, wide, SILVER, spec=1.0, sides=14)
sweep(horn[2:], [w - 3.0 for w in wide[2:]], THROAT, spec=0.8, sides=14, inside=True)
tip = unit(sub(horn[-1], horn[-2]))
sweep([add(horn[-1], mul(tip, -3.0)), add(horn[-1], mul(tip, 5.0))], [79.0, 82.0], SILVER_HI, spec=1.0, sides=14, two=True)
_, u, v = frame_at(horn, 2)
face([add(horn[2], add(mul(u, 35.0 * math.cos(2 * math.pi * j / 14)), mul(v, 35.0 * math.sin(2 * math.pi * j / 14))))
      for j in range(14)], DEEP, spec=0.0, two=True)


# ---- the keywork, on the side turned to the camera (+z) and the front (+x), all silver
def cup(u_down, dx, r, rise=7.0):
    """PHOTO: a round pad cup standing over its hole, `dx` across the body, `r` its radius."""
    z = math.sqrt(max(BODY * BODY - dx * dx, 0.0))
    y = y_at(u_down)
    sweep([[dx, y, z - 2.0], [dx, y, z + rise - 3.0]], r * 0.45, SILVER_DK, spec=0.9, sides=6)
    sweep([[dx, y, z + rise - 3.0], [dx, y, z + rise]], [r, r * 0.9], SILVER, spec=1.0, sides=9, caps=True)
    face([[dx + 0.55 * r * math.cos(2 * math.pi * j / 9), y + 0.55 * r * math.sin(2 * math.pi * j / 9), z + rise + 0.6]
          for j in range(9)], SILVER_HI, spec=1.0, two=True)


def leaf(a, b, w, z, rgb=None):
    """A flat key with a round end, from a to b (x, y), `w` wide at its touch."""
    d = unit([b[0] - a[0], b[1] - a[1], 0.0])
    n = [-d[1], d[0]]
    pts = [[a[0] + n[0] * w * 0.3, a[1] + n[1] * w * 0.3], [b[0] + n[0] * w - d[0] * w, b[1] + n[1] * w - d[1] * w],
           [b[0] + n[0] * w * 0.6, b[1] + n[1] * w * 0.6], [b[0] - n[0] * w * 0.6, b[1] - n[1] * w * 0.6],
           [b[0] - n[0] * w - d[0] * w, b[1] - n[1] * w - d[1] * w], [a[0] - n[0] * w * 0.3, a[1] - n[1] * w * 0.3]]
    top = [[p[0], p[1], z + 4.0] for p in pts]
    low = [[p[0], p[1], z] for p in pts]
    face(top, rgb or SILVER_HI, spec=1.0, out=[0.0, 0.0, 1.0])
    for i in range(6):
        j = (i + 1) % 6
        q = [top[i], top[j], low[j], low[i]]
        mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, z]
        face(q, SILVER_DK, spec=0.9, out=sub(q[0], mid))


def rod(x, u0, u1, z, posts=3):
    """A long hinge rod on its ball posts."""
    sweep([[x, y_at(u0), z], [x, y_at(u1), z]], 3.4, SILVER, spec=1.0, sides=6, caps=True)
    for k in range(posts):
        y = y_at(u0 + (u1 - u0) * k / (posts - 1))
        sweep([[x * 0.7, y, z * 0.7], [x * 1.04, y, z * 1.04]], 4.6, SILVER_HI, spec=1.0, sides=6, caps=True)


CUPS = 0.72                   # the finger cups this much smaller, so the dark wood shows round them at a ball's size
# PHOTO: the finger cups down the front, bigger as they go down; two wide ones by the bell
for u_down, dx, r in ((0.37, -3.0, 14.0), (0.42, 1.0, 13.0), (0.47, -2.0, 15.0),
                      (0.59, -2.0, 16.0), (0.645, 1.0, 17.0), (0.70, -1.0, 17.5), (0.82, 3.0, 20.0), (0.915, 0.0, 21.0)):
    cup(u_down, dx, r * CUPS)
# PHOTO: the register key alone near the top, and the two teardrop throat keys
cup(0.075, 6.0, 9.0)
leaf((4.0, y_at(0.235)), (17.0, y_at(0.335)), 8.0, BODY + 5.0)
leaf((-6.0, y_at(0.245)), (-9.0, y_at(0.325)), 7.0, BODY + 5.0)
cup(0.225, 0.0, 9.0)
# PHOTO: the little fingers' keys: two leaves over the middle joint, four fanned out lower down
for k, (dx, dy) in enumerate(((36.0, 0.0), (44.0, 0.022))):
    leaf((12.0, y_at(0.555 + 0.5 * dy)), (dx, y_at(0.47 + dy)), 8.0, BODY - 2.0 - 3.0 * k)
for k in range(4):
    leaf((-10.0, y_at(0.765 - 0.004 * k)), (-40.0 + 3.0 * k, y_at(0.70 + 0.022 * k)), 7.0, BODY - 4.0 + 1.5 * k)
# PHOTO: the trill keys and the long rods either side of the body
rod(-(BODY + 6.0), 0.20, 0.50, 6.0)
rod(BODY + 6.0, 0.16, 0.36, 8.0)
rod(BODY + 6.0, 0.55, 0.93, 6.0, posts=4)
rod(-(BODY + 5.0), 0.56, 0.72, 10.0)
rod(-0.72 * BODY, 0.76, 0.95, 0.78 * BODY)
for u_down in (0.15, 0.19):
    leaf((BODY + 4.0, y_at(u_down + 0.05)), (BODY + 14.0, y_at(u_down)), 5.0, 6.0, SILVER)
# the thumb rest and the strap ring at the back
sweep([[-BODY, y_at(0.59), -8.0], [-BODY - 14.0, y_at(0.595), -10.0], [-BODY - 16.0, y_at(0.575), -10.0]], 3.6, SILVER_DK,
      spec=0.8, sides=6, caps=True)

# nearly upright, as it stands on its peg: the bell down in front (+x), the mouthpiece up at -x, clear of the ball's own
# shine, which is up at the left (tipped as CLARINET is, the shine hides the whole neck)
TILT = math.radians(5.0)
CO, SI = math.cos(TILT), math.sin(TILT)
for f in faces:
    f['P'] = [[p[0] * CO - p[1] * SI, p[0] * SI + p[1] * CO, p[2]] for p in f['P']]
    n = f['n']
    f['n'] = [n[0] * CO - n[1] * SI, n[0] * SI + n[1] * CO, n[2]]

# centre on the bounding box, scale to the unit sphere
pts = [p for f in faces for p in f['P']]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
c = [(lo[i] + hi[i]) / 2 for i in range(3)]
s = max(math.sqrt(dot(sub(p, c), sub(p, c))) for p in pts)
for f in faces:
    f['P'] = [[round((p[i] - c[i]) / s, 5) + 0.0 for i in range(3)] for p in f['P']]
    f['n'] = [round(x, 5) + 0.0 for x in f['n']]

doc = {
    "about": "ALTO CLARINET: a from-scratch low-poly model (studio/scripts/models/alto_clarinet_model.py) built from "
             "photos of real modern E flat alto clarinets (Buffet Prestige 1503, Yamaha YCL-631 II), centred on its "
             "bounding box and scaled to fit a unit sphere, in CLARINET.json's frame (mouthpiece up at -x, bell down "
             "at +x, keys to the front)",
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
    "name": "ALTO CLARINET",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer).",
    "source": {"module": "studio/scripts/models/alto_clarinet_model.py", "scene": "modern", "size": 1.0, "yaw": 0},
}
here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "ALTO CLARINET.json")
with open(out, "w") as fh:
    json.dump(doc, fh, indent=1)
print(f"{len(faces)} faces -> {os.path.normpath(out)}")
