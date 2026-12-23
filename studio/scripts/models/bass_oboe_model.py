"""Builds the BASS OBOE low-poly model and writes studio/crates/bf-content/data/models/BASS OBOE.json.

Made from the photo references in studio/reference/models/bass_oboe/ (see NOTES.md there), mostly the modern F. Loree
bass oboe of `01_loree_whole.jpg`: a long, slim, slowly widening body of dark wood in joints with silver rings; a
turned, bulb-shaped cap on its top; out of the cap, through a brass ring and a cork, the silver crook that arches over
to one side and carries the double reed (cane on a purple thread wrapping, on a brass staple); at the bottom the big
bulb bell, a pear closing to a silver-ringed rim no wider than its neck. Silver keywork: finger cups down the front,
long rods on posts down the right side, and out at the sides the long curved lever, the left little finger's cluster of
spoons and the right hand's side key.

The wood is the fighter's midnight blue, painted lighter than life so that it does not fall to black in the sprite's
light: the same colours, and the same shape, as the instrument the fighter fights with
(`bf-content/src/fighters/bass_oboe/clock.rs`), whose crook is a silver question mark and whose bell is far wider than
the body.

In life it is 15 times as long as it is wide, which is a needle at ball size. Here the body and the bell are about four
times as fat, the keys larger still, and the crook, a fortieth of the length in life, is a quarter of it. The fingers
have five cups, set apart so that the dark wood shows between them.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
It is built standing on its bell rim (y = 0) in units of its length, the keys facing the camera, the crook coming over
to the left as in the photos; then tipped back so that the front catches the light, leaned with its top to the right,
centred and scaled to fit a unit sphere. Built for a roster view yaw of 0.

Standard library only. Run: python -I studio/scripts/models/bass_oboe_model.py [another file to write]
"""

import json
import math
import os
import re
import sys

# the wood, dark to bright: its shaded side, the wood, the wood beside the gloss, the gloss
WOOD_LO = (27.0, 36.0, 104.0)
WOOD = (38.0, 54.0, 144.0)
WOOD_MID = (54.0, 78.0, 182.0)
WOOD_HI = (150.0, 182.0, 255.0)
SILVER = (214.0, 224.0, 246.0)
SILVER_MID = (236.0, 242.0, 255.0)
SILVER_HI = (255.0, 255.0, 255.0)
SILVER_LO = (134.0, 150.0, 192.0)  # the metal's shaded side (posts, the undersides of the keys)
THREAD = (126.0, 62.0, 196.0)      # the reed's purple thread wrapping
THREAD_HI = (172.0, 116.0, 232.0)
CANE = (236.0, 200.0, 132.0)
CANE_HI = (255.0, 232.0, 176.0)
CORK = (206.0, 158.0, 104.0)
GOLD = (244.0, 212.0, 130.0)
HOLE = (8.0, 7.0, 20.0)            # the bell's bore

faces = []


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    m = math.sqrt(dot(v, v))
    return (v[0] / m, v[1] / m, v[2] / m)


def lerp(a, b, t):
    return a + (b - a) * t


def centroid(pts):
    k = len(pts)
    return (sum(p[0] for p in pts) / k, sum(p[1] for p in pts) / k, sum(p[2] for p in pts) / k)


def face(pts, rgb, spec, inside=None, out=None, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    d = sub(centroid(pts), inside) if inside is not None else out
    if dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "emit": emit})


def frames(path):
    """A frame (tangent, u, v) at each point of a path, carried along it without twisting."""
    n = len(path)
    tans = [unit(sub(path[min(i + 1, n - 1)], path[max(i - 1, 0)])) for i in range(n)]
    ref = (0.0, 0.0, 1.0) if abs(tans[0][2]) < 0.9 else (1.0, 0.0, 0.0)
    u = unit(cross(ref, tans[0]))
    out = []
    for t in tans:
        u = unit(sub(u, mul(t, dot(u, t))))
        out.append((t, u, cross(t, u)))
    return out


def ring(c, r, u, v, sides, r2=None):
    r2 = r if r2 is None else r2
    return [add(c, add(mul(u, r * math.cos(a)), mul(v, r2 * math.sin(a))))
            for a in (2 * math.pi * (k + 0.5) / sides for k in range(sides))]


GLOSS = unit((0.62, 0.30, 0.72))      # where the gloss sits: towards the camera, up and to the right
HI_FROM = 0.93        # how squarely a face looks at it to be painted as the gloss


def tube(path, radii, rgb, spec, sides=10, caps=(False, False), hi=None, mid=None, lo=None, flat=None):
    """A round tube along `path` with a radius at each point. `hi` paints the faces that look most towards the gloss,
    `mid` those beside them, `lo` those that look away from it. `flat` (one value a point) squashes the section: the
    radius along the frame's second axis is multiplied by it (the reed's blades)."""
    fr = frames(path)
    flat = flat or [1.0] * len(path)
    rings = [ring(c, r, f[1], f[2], sides, r * k) for c, r, f, k in zip(path, radii, fr, flat)]
    for i in range(len(path) - 1):
        a, b = rings[i], rings[i + 1]
        inside = mul(add(path[i], path[i + 1]), 0.5)
        for k in range(sides):
            q = (k + 1) % sides
            quad = [a[k], a[q], b[q], b[k]]
            # how much it faces the gloss, round the tube
            lit = dot(unit(sub(centroid(quad), inside)), GLOSS)
            c = rgb
            if hi is not None and lit > HI_FROM:
                c = hi
            elif mid is not None and lit > 0.62:
                c = mid
            elif lo is not None and lit < -0.05:
                c = lo
            face(quad, c, spec, inside)
    if caps[0]:
        face(rings[0], rgb, spec, out=mul(fr[0][0], -1.0))
    if caps[1]:
        face(rings[-1], rgb, spec, out=fr[-1][0])


def turned(profile, sides=14, caps=(False, False), gloss=WOOD_HI):
    """Wood turned round the axis: `profile` is (height, radius) from the bottom up, `gloss` its brightest strip."""
    tube([(0.0, y, 0.0) for y, _ in profile], [r for _, r in profile], WOOD, 0.35, sides=sides, caps=caps,
         hi=gloss, mid=WOOD_MID, lo=WOOD_LO)


def bar(p0, p1, r, rgb=SILVER, spec=0.9, sides=4, caps=True):
    tube([p0, p1], [r, r], rgb, spec, sides=sides, caps=(caps, caps))


def disc(c, n, r, rgb, spec, sides=8, emit=False):
    """A flat round plate at `c` facing along `n`."""
    n = unit(n)
    ref = (0.0, 1.0, 0.0) if abs(n[1]) < 0.9 else (1.0, 0.0, 0.0)
    u = unit(cross(ref, n))
    face(ring(c, r, u, cross(n, u), sides), rgb, spec, out=n, emit=emit)


def spline(pts, n):
    """A smooth curve through `pts` (Catmull-Rom), `n` steps from each point to the next."""
    out = []
    for i in range(len(pts) - 1):
        p = [pts[max(i - 1, 0)], pts[i], pts[i + 1], pts[min(i + 2, len(pts) - 1)]]
        for j in range(n):
            f = j / n
            out.append(tuple(
                0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3)
                for a, b, c, d in zip(*p)))
    return out + [tuple(pts[-1])]


# --- the body ---------------------------------------------------------------------------------------------------------
BELL_TOP = 0.275      # the ring where the bell goes on
JOINT = 0.470         # the ring between the lower joint and the upper one
BODY_TOP = 0.735      # the top of the upper joint, under the cap
CAP_TOP = 0.822       # the top of the turned cap, where the crook goes in


def body_r(y):
    """The wood's radius: a slow cone with a step at the joint, as in the photos."""
    if y < JOINT:
        return lerp(0.0660, 0.0630, (y - BELL_TOP) / (JOINT - BELL_TOP))
    return lerp(0.0590, 0.0520, (y - JOINT) / (BODY_TOP - JOINT))


# the bulb bell: a pear, its belly at three tenths of its height, closing to a rim as wide as the neck
turned([(0.022, 0.0700), (0.034, 0.0980), (0.054, 0.1230), (0.080, 0.1380), (0.106, 0.1390), (0.134, 0.1280),
        (0.164, 0.1090), (0.196, 0.0890), (0.232, 0.0745), (BELL_TOP, body_r(BELL_TOP))], sides=16)
# the two joints: no gloss on them, so that beside the keys the wood stays dark
turned([(BELL_TOP, body_r(BELL_TOP)), (JOINT, body_r(JOINT - 1e-9))], gloss=WOOD_MID)
turned([(JOINT, body_r(JOINT)), (BODY_TOP, body_r(BODY_TOP))], gloss=WOOD_MID)
# the cap: a bead, a groove, the round shoulder drawn in to the crook's socket
turned([(BODY_TOP, 0.0530), (BODY_TOP + 0.014, 0.0600), (BODY_TOP + 0.024, 0.0800), (BODY_TOP + 0.042, 0.0860),
        (BODY_TOP + 0.060, 0.0800), (BODY_TOP + 0.074, 0.0580), (CAP_TOP, 0.0460)], caps=(False, True))


def band(y0, y1, r, rgb=SILVER, hi=SILVER_HI, sides=14):
    """A metal ring round the body."""
    tube([(0.0, y0, 0.0), (0.0, y1, 0.0)], [r, r], rgb, 0.9, sides=sides, caps=(True, True), hi=hi, mid=hi,
         lo=SILVER_LO)


band(-0.004, 0.026, 0.0770, sides=16)                      # the bell's lip
disc((0.0, -0.0046, 0.0), (0.0, -1.0, 0.0), 0.0610, HOLE, 0.0, sides=14, emit=True)
band(BELL_TOP - 0.012, BELL_TOP + 0.014, body_r(BELL_TOP) + 0.009)
band(JOINT - 0.011, JOINT + 0.011, body_r(JOINT - 1e-9) + 0.006)
band(BODY_TOP - 0.006, BODY_TOP + 0.012, 0.0640)

# --- the crook and the reed -------------------------------------------------------------------------------------------
band(CAP_TOP - 0.004, CAP_TOP + 0.006, 0.0500, GOLD, CANE_HI, sides=10)
tube([(0.0, CAP_TOP, 0.0), (0.0, CAP_TOP + 0.022, 0.0)], [0.0440, 0.0430], CORK, 0.0, sides=10, caps=(False, True))
# a question mark: up out of the cork, out to the right, over the top and down on the left
CROOK = [(0.000, CAP_TOP + 0.015), (0.006, CAP_TOP + 0.050), (0.028, CAP_TOP + 0.100), (0.030, CAP_TOP + 0.160),
         (-0.016, CAP_TOP + 0.216), (-0.092, CAP_TOP + 0.216), (-0.142, CAP_TOP + 0.158), (-0.150, CAP_TOP + 0.092)]
crook = spline([(x, y, 0.0) for x, y in CROOK], 3)
tube(crook, [lerp(0.0400, 0.0360, i / (len(crook) - 1)) for i in range(len(crook))], SILVER_MID, 0.9, sides=8,
     caps=(True, True), hi=SILVER_HI, mid=SILVER_HI, lo=SILVER_LO)
tip = crook[-1]
aim = unit(sub(crook[-1], crook[-3]))      # the way the reed goes on


def on(s):
    """The point `s` past the crook's end, along the reed."""
    return add(tip, mul(aim, s))


# its brass staple, the thread, and the two blades of cane, flattening and widening to the tip, their wide side to the
# camera
tube([on(-0.004), on(0.014)], [0.0340, 0.0340], GOLD, 0.6, sides=8, caps=(True, True), hi=CANE_HI, mid=CANE_HI)
tube([on(0.012), on(0.060)], [0.0390, 0.0360], THREAD, 0.2, sides=8, caps=(True, True), hi=THREAD_HI, mid=THREAD_HI)
tube([on(0.058), on(0.085), on(0.136)], [0.0290, 0.0390, 0.0460], CANE, 0.3, sides=8, caps=(True, True),
     hi=CANE_HI, mid=CANE_HI, flat=[1.0, 0.6, 0.35])

# --- keywork ----------------------------------------------------------------------------------------------------------


def side(theta):
    """The way out of the body at angle theta (degrees) round it: 0 faces the camera, 90 the right, -90 the left."""
    a = math.radians(theta)
    return (math.sin(a), 0.0, math.cos(a))


def on_body(y, theta, lift=0.0):
    return add((0.0, y, 0.0), mul(side(theta), body_r(y) + lift))


def rod(y0, y1, theta, posts, r=0.0075, lift=0.014):
    """A long rod standing off the wood on its posts."""
    bar(on_body(y0, theta, lift), on_body(y1, theta, lift), r)
    for y in posts:
        bar(on_body(y, theta, -0.004), on_body(y, theta, lift + 0.010), 0.0095, SILVER_LO, 0.8, sides=5)


def cup(y, theta, r, arm=None):
    """A domed finger cup over its tone hole, with its arm to the rod at the angle `arm`."""
    d = side(theta)
    base, top = on_body(y, theta, -0.012), on_body(y, theta, 0.012)
    tube([base, top], [r, r], SILVER_LO, 0.6, sides=9)
    disc(top, d, r, SILVER, 0.3, sides=9)
    disc(add(top, mul(d, 0.0016)), d, r * 0.55, SILVER_HI, 0.3, sides=7)
    if arm is not None:
        bar(on_body(y, theta, 0.006), on_body(y, arm, 0.014), 0.0065, SILVER_LO, 0.6)


def spoon(path, widths, thick=0.0060):
    """A flat touch along `path`, half as wide at each point as `widths` says, its broad side to the camera."""
    out = []
    for i, w in enumerate(widths):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        t = unit((b[0] - a[0], b[1] - a[1], 0.0))
        out.append((-t[1] * w, t[0] * w, 0.0))
    left, right = [add(p, q) for p, q in zip(path, out)], [sub(p, q) for p, q in zip(path, out)]
    back = (0.0, 0.0, -2.0 * thick)
    middle = add(centroid(path), mul(back, 0.5))
    for i in range(len(path) - 1):
        a, b, c, d = left[i], right[i], right[i + 1], left[i + 1]
        face([a, b, c, d], SILVER_HI, 0.9, out=(0.0, 0.0, 1.0))
        face([add(q, back) for q in (a, b, c, d)], SILVER_LO, 0.6, out=(0.0, 0.0, -1.0))
        for p, q in ((a, d), (b, c)):
            face([p, q, add(q, back), add(p, back)], SILVER, 0.6, inside=mul(add(path[i], path[i + 1]), 0.5))
    for i in (0, -1):
        face([left[i], right[i], add(right[i], back), add(left[i], back)], SILVER, 0.6, inside=middle)


FRONT = -8.0
ROD = 50.0
# the finger cups: the left hand's three, the right hand's two. They stand far enough apart that the dark wood shows
# between them at ball size
for y in (0.694, 0.618, 0.542):
    cup(y, FRONT, 0.0250, ROD)
for y in (0.412, 0.336):
    cup(y, FRONT, 0.0270, ROD)
# the rods down the right side
rod(0.500, 0.720, ROD, (0.508, 0.580, 0.712))
rod(0.304, 0.446, ROD, (0.312, 0.438))
# the long lever down the left side, with the left little finger's two spoons under it, fanned out like a hand
spoon([(-0.044, 0.698, 0.012), (-0.074, 0.682, 0.016), (-0.086, 0.640, 0.016), (-0.083, 0.600, 0.014),
       (-0.077, 0.580, 0.012)], [0.0140, 0.0170, 0.0205, 0.0190, 0.0080])
for (x0, y0), (x1, y1), (x2, y2), (x3, y3) in (((-0.048, 0.530), (-0.086, 0.538), (-0.124, 0.530), (-0.144, 0.520)),
                                               ((-0.048, 0.506), (-0.082, 0.492), (-0.110, 0.468), (-0.122, 0.450))):
    spoon([(x0, y0, 0.012), (x1, y1, 0.018), (x2, y2, 0.018), (x3, y3, 0.016)], [0.0130, 0.0215, 0.0240, 0.0110])
# the right hand's side key
spoon([(0.044, 0.650, 0.012), (0.076, 0.650, 0.016), (0.106, 0.632, 0.016), (0.122, 0.614, 0.014)],
      [0.0120, 0.0190, 0.0230, 0.0110])

# --- lean, tip, centre, scale, write ----------------------------------------------------------------------------------
LEAN = math.radians(-20.0)    # about z: the top leans to the right, clear of the highlight on the ball's glass
TIP = math.radians(-22.0)     # about x: the top goes away from the camera, so the front catches the light
cl, sl = math.cos(LEAN), math.sin(LEAN)
ct, st = math.cos(TIP), math.sin(TIP)


def pose(p):
    """Tipped back first, then leaned in the picture plane."""
    x, y, z = p[0], p[1] * ct - p[2] * st, p[1] * st + p[2] * ct
    return (x * cl - y * sl, x * sl + y * cl, z)


def smallest_ball(pts):
    """The centre and the radius of a ball round all of `pts`, near the smallest there is: its centre steps toward the
    farthest point, less each time."""
    c = centroid(pts)
    for i in range(4000):
        far = max(pts, key=lambda p: dot(sub(p, c), sub(p, c)))
        c = add(c, mul(sub(far, c), 1.0 / (i + 2)))
    return c, max(math.sqrt(dot(sub(p, c), sub(p, c))) for p in pts)


for f in faces:
    f["P"] = [list(pose(p)) for p in f["P"]]
    f["n"] = list(pose(f["n"]))
centre, rad = smallest_ball([p for f in faces for p in f["P"]])

out_faces = []
for f in faces:
    P = [[(p[i] - centre[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": f["emit"], "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": False})
assert all(math.isfinite(v) for f in out_faces for p in f["P"] + [f["n"]] for v in p)
assert max(math.sqrt(dot(p, p)) for f in out_faces for p in f["P"]) <= 1.0 + 1e-9

doc = {
    "about": "BASS OBOE: a low-poly bass oboe in blued midnight-blue wood with silver keywork, its silver crook curled "
             "like a question mark with the double reed on its end, its turned cap and its bulb bell, built by "
             "studio/scripts/models/bass_oboe_model.py, centred on its smallest ball and scaled to fit a unit sphere",
    "faces": out_faces,
    "fields": {
        "P": "the face's vertices, k x 3 (x, y, z; y up), in drawing order (a fan from the first vertex)",
        "emit": "its colour is used as it is, unshaded",
        "gid": "group id: 1 marks the ground group, anything else is the instrument (the sprite renderer maps it to 2)",
        "n": "its unit normal",
        "rgb": "its colour, 0..255 (floats as the bridge gives them; the sprite renderer truncates each to an int)",
        "spec": "specular strength (0: none)",
        "two": "drawn from both sides",
    },
    "format": 1,
    "name": "BASS OBOE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines are not part of the model. Built for a roster view "
            "yaw of 0 (as OBOE's).",
    "source": {"module": "studio/scripts/models/bass_oboe_model.py",
               "note": "generated by studio/scripts/models/bass_oboe_model.py from the photo references in "
                       "studio/reference/models/bass_oboe/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BASS OBOE.json")
if len(sys.argv) > 1:
    dst = sys.argv[1]
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BASS OBOE.json:", len(out_faces), "faces,", sum(len(f["P"]) - 2 for f in out_faces), "triangles")
