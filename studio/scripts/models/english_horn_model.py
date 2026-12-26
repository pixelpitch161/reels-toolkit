"""Builds the ENGLISH HORN low-poly model and writes studio/crates/bf-content/data/models/ENGLISH HORN.json.

Made from the photo references in studio/reference/models/english_horn/ (see NOTES.md there): a modern cor anglais in
F, about 81 cm long with its crook. A straight conical body of black grenadilla in three joints (the bell joint, the
lower joint, the upper joint) with metal rings at the joints and a turned knob at the top; the bent metal crook (bocal)
rising out of the knob and bending back, carrying the double reed (two blades of cane over a thread wrapping); at the
bottom the pear-shaped bell (the "Liebesfuss"), a bulb wider than the body whose rim is narrower than the bulb.
Conservatoire keywork along the front: long rods on posts, open ring keys for the fingers, plate cups, the little
finger spatulas standing out at the side, the octave lever up the side and the long levers reaching down to the low
keys on the bell joint.

The wood is black with a faint lighter strip where the gloss sits; all the metal (keys, rods, posts, rings, the crook,
the bell's rim) is pale mauve metal with a lighter highlight (Aedan's pick "K4 Mauve keywork"); the reed is cane with
its thread wrapping in the fighter's dusk mauve. Tubes are a little fatter than the photos, the keys and the reed
about one and a half times life size, so the instrument still reads at ball size.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
It is built standing on its bell rim (y = 0) in units of its length, the keys facing the camera, the crook bending to
the left; then leaned (the top to the left, as OBOE's model is) and tipped a little so the top goes away from the
camera, centred on its bounding box and scaled to fit a unit sphere. Built for a roster view yaw of 0 (as OBOE's).

Standard library only. Run: python studio/scripts/models/english_horn_model.py
"""

import json
import math
import os
import re

WOOD = (36.0, 26.0, 32.0)          # black grenadilla
WOOD_MID = (44.0, 32.0, 40.0)
WOOD_HI = (82.0, 62.0, 74.0)       # the faint strip where the gloss sits
MAUVE = (200.0, 168.0, 176.0)      # all the metal
MAUVE_HI = (234.0, 212.0, 218.0)   # its highlight
MAUVE_DIM = (168.0, 138.0, 148.0)  # the metal's shaded side (posts, the undersides of the levers)
DUSK = (144.0, 80.0, 96.0)         # the fighter's dusk mauve: the reed's thread wrapping
CANE = (210.0, 180.0, 120.0)
CANE_HI = (232.0, 208.0, 156.0)
HOLE = (16.0, 10.0, 14.0)          # tone holes and the bell's bore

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


def face(pts, rgb, spec, inside=None, two=False, out=None, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "two": two, "emit": emit})


def frames(path):
    """A frame (tangent, u, v) at each point of a path, carried along it without twisting."""
    n = len(path)
    tans = []
    for i in range(n):
        a = path[max(i - 1, 0)]
        b = path[min(i + 1, n - 1)]
        tans.append(unit(sub(b, a)))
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


GLOSS = unit((-0.40, 0.30, 0.87))      # where the gloss sits: towards the camera, up and left


def tube(path, radii, rgb, spec, sides=10, caps=(False, False), inward=False, hi=None, mid_rgb=None, flat=None,
         emit=False):
    """A round tube along `path` with a radius at each point. `rgb` is one colour or one for each segment;
    `inward` turns the faces to the axis; `hi` paints the strip of faces that looks most towards the gloss with a
    lighter colour and `mid_rgb` the strip beside it. `flat` (one value a point) squashes the section: the radius
    along the frame's second axis is multiplied by it (the reed's blades)."""
    fr = frames(path)
    flat = flat or [1.0] * len(path)
    rings = [ring(c, r, f[1], f[2], sides, r * k) for c, r, f, k in zip(path, radii, fr, flat)]
    for i in range(len(path) - 1):
        a, b = rings[i], rings[i + 1]
        mid = mul(add(path[i], path[i + 1]), 0.5)
        col = rgb[i] if isinstance(rgb, list) else rgb
        for k in range(sides):
            q = (k + 1) % sides
            quad = [a[k], a[q], b[q], b[k]]
            c = col
            if hi is not None:
                nrm = unit(sub(centroid(quad), mid))
                lit = dot(nrm, GLOSS)
                if lit > 0.84:
                    c = hi
                elif lit > 0.45 and mid_rgb is not None:
                    c = mid_rgb
            if inward:
                face(quad, c, spec, out=sub(mid, centroid(quad)), emit=emit)
            else:
                face(quad, c, spec, mid, emit=emit)
    if caps[0]:
        face(rings[0], rgb[0] if isinstance(rgb, list) else rgb, spec, out=mul(fr[0][0], -1.0), emit=emit)
    if caps[1]:
        face(rings[-1], rgb[-1] if isinstance(rgb, list) else rgb, spec, out=fr[-1][0], emit=emit)


def bar(p0, p1, r, rgb, spec, sides=5, caps=True):
    tube([p0, p1], [r, r], rgb, spec, sides=sides, caps=(caps, caps))


def disc(c, n, r, rgb, spec, sides=10, emit=False):
    """A flat round plate at `c` facing along `n`."""
    n = unit(n)
    ref = (0.0, 1.0, 0.0) if abs(n[1]) < 0.9 else (1.0, 0.0, 0.0)
    u = unit(cross(ref, n))
    v = cross(n, u)
    face(ring(c, r, u, v, sides), rgb, spec, out=n, emit=emit)


def spread(a, b, n):
    return [lerp(a, b, i / n) for i in range(n + 1)]


def band(c, t, r, w, rgb=MAUVE):
    """A metal ring round the body at `c` along `t`, with its highlight strip."""
    t = unit(t)
    tube([sub(c, mul(t, w / 2)), add(c, mul(t, w / 2))], [r, r], rgb, 0.95, sides=12, caps=(True, True), hi=MAUVE_HI)


def side(theta):
    """The way out of the body at angle theta (degrees) round it: 0 faces the camera, 90 the right, -90 the left."""
    a = math.radians(theta)
    return (math.sin(a), 0.0, math.cos(a))


# --- the body ---------------------------------------------------------------------------------------------------------
BELL_TOP = 0.130      # where the bulb has narrowed into the bell joint's straight part
JOINT1 = 0.170        # bell joint / lower joint
JOINT2 = 0.520        # lower joint / upper joint
BODY_TOP = 0.858      # the top of the upper joint, under the knob
KNOB_TOP = 0.896      # the top of the turned knob, where the crook goes in


def body_r(y):
    return lerp(0.0300, 0.0245, (y - BELL_TOP) / (BODY_TOP - BELL_TOP))


# the pear-shaped bell: the rim narrower than the bulb, the bulb narrowing into the joint
BELL = [(0.014, 0.0420), (0.022, 0.0530), (0.035, 0.0625), (0.052, 0.0665), (0.070, 0.0645), (0.087, 0.0570),
        (0.102, 0.0455), (0.117, 0.0345), (BELL_TOP, body_r(BELL_TOP))]
tube([(0.0, y, 0.0) for y, _ in BELL], [r for _, r in BELL], WOOD, 0.5, sides=14, hi=WOOD_HI, mid_rgb=WOOD_MID)
# its metal rim, a short band round the mouth, and the dark bore inside it
tube([(0.0, 0.0, 0.0), (0.0, 0.014, 0.0)], [0.0425, 0.0425], MAUVE, 0.95, sides=14, hi=MAUVE_HI)
tube([(0.0, 0.0, 0.0), (0.0, 0.004, 0.0)], [0.0425, 0.0320], MAUVE, 0.95, sides=14, inward=True)
disc((0.0, 0.004, 0.0), (0.0, -1.0, 0.0), 0.0321, HOLE, 0.0, sides=14, emit=True)

# the straight body, bottom to top
ys = spread(BELL_TOP, BODY_TOP, 10)
tube([(0.0, y, 0.0) for y in ys], [body_r(y) for y in ys], WOOD, 0.5, sides=12, hi=WOOD_HI, mid_rgb=WOOD_MID)
# the turned knob at the top (the "baluster"), wider than the body under it
KNOB = [(BODY_TOP, body_r(BODY_TOP)), (BODY_TOP + 0.006, 0.0295), (BODY_TOP + 0.014, 0.0330),
        (BODY_TOP + 0.028, 0.0330), (KNOB_TOP - 0.004, 0.0285), (KNOB_TOP, 0.0200)]
tube([(0.0, y, 0.0) for y, _ in KNOB], [r for _, r in KNOB], WOOD, 0.5, sides=12, hi=WOOD_HI, mid_rgb=WOOD_MID,
     caps=(False, True))

# --- rings at the joints ----------------------------------------------------------------------------------------------
UP = (0.0, 1.0, 0.0)
band((0.0, JOINT1, 0.0), UP, body_r(JOINT1) + 0.0035, 0.012)
band((0.0, JOINT2, 0.0), UP, body_r(JOINT2) + 0.0035, 0.012)
band((0.0, BODY_TOP + 0.002, 0.0), UP, body_r(BODY_TOP) + 0.003, 0.008)
band((0.0, KNOB_TOP + 0.001, 0.0), UP, 0.0160, 0.006)

# --- the crook and the reed -------------------------------------------------------------------------------------------
CROOK_BEND = 40.0     # degrees it turns back, to the left
CROOK_R = 0.090       # the radius of its bend
c0 = (0.0, KNOB_TOP, 0.0)
c1 = (0.0, KNOB_TOP + 0.024, 0.0)
crook = [c0, c1]
for i in range(1, 9):
    a = math.radians(CROOK_BEND * i / 8)
    crook.append((-CROOK_R * (1 - math.cos(a)), c1[1] + CROOK_R * math.sin(a), 0.0))
b = math.radians(CROOK_BEND)
aim = (-math.sin(b), math.cos(b), 0.0)       # the way the crook points after its bend
crook.append(add(crook[-1], mul(aim, 0.022)))
tube(crook, spread(0.0115, 0.0088, len(crook) - 1), MAUVE, 0.95, sides=8, hi=MAUVE_HI)
tip = crook[-1]

# the reed: the thread wrapping (dusk mauve) over the tube, a fine wire, then the two blades of cane flattening
# to the tip; the blades' wide side faces the camera
wrap_end = add(tip, mul(aim, 0.040))
tube([sub(tip, mul(aim, 0.004)), wrap_end], [0.0150, 0.0135], DUSK, 0.2, sides=8, caps=(True, False))
tube([add(tip, mul(aim, 0.033)), add(tip, mul(aim, 0.037))], [0.0142, 0.0142], MAUVE, 0.95, sides=8,
     caps=(True, True))
blade = [add(wrap_end, mul(aim, s)) for s in (0.0, 0.016, 0.038, 0.062)]
# the frame's first axis lies in the picture plane here, so the radius stays full across and is squashed in depth
tube(blade, [0.0125, 0.0145, 0.0170, 0.0180], [CANE, CANE, CANE_HI], 0.3, sides=8, caps=(False, True),
     flat=[1.0, 0.6, 0.34, 0.22])

# --- keywork ----------------------------------------------------------------------------------------------------------
FRONT = 18.0          # the way the ring keys and cups face
ROD_L, ROD_R = -22.0, 58.0
LIFT = 0.0065         # how far the rods stand off the wood


def on_body(y, theta, lift=0.0):
    return add((0.0, y, 0.0), mul(side(theta), body_r(y) + lift))


def post(y, theta, lift=LIFT):
    """A post standing on the wood with a ball on top, at the height of a rod."""
    d = side(theta)
    foot = on_body(y, theta, -0.002)
    top = on_body(y, theta, lift + 0.003)
    tube([foot, top], [0.0042, 0.0042], MAUVE_DIM, 0.8, sides=5, caps=(False, False))
    tube([top, add(top, mul(d, 0.004))], [0.0052, 0.0040], MAUVE, 0.95, sides=5, caps=(False, True))


def rod(y0, y1, theta, lift=LIFT, posts=None):
    bar(on_body(y0, theta, lift), on_body(y1, theta, lift), 0.0034, MAUVE, 0.95, sides=5)
    for y in (posts if posts is not None else (y0, y1)):
        post(y, theta, lift)


def ring_key(y, theta=FRONT, r=0.0165, arm_to=ROD_L):
    """An open ring key: a metal ring round the tone hole, with its arm to the rod."""
    d = side(theta)
    base = on_body(y, theta, -0.003)
    top = on_body(y, theta, 0.0045)
    tube([base, top], [r * 0.85, r], MAUVE_DIM, 0.8, sides=10)
    disc(top, d, r, MAUVE, 0.95, sides=10)
    disc(add(top, mul(d, 0.0008)), d, r * 0.52, HOLE, 0.0, sides=8, emit=True)
    bar(on_body(y - 0.004, theta - 20.0, 0.0050), on_body(y - 0.004, arm_to, LIFT), 0.0026, MAUVE, 0.95, sides=4)


def plate(y, theta=FRONT, r=0.0150, arm_to=ROD_R):
    """A closed plate cup with a highlight on its face and its arm to the rod."""
    d = side(theta)
    base = on_body(y, theta, -0.003)
    top = on_body(y, theta, 0.0050)
    tube([base, top], [r * 0.85, r], MAUVE_DIM, 0.8, sides=10)
    disc(top, d, r, MAUVE, 0.95, sides=10)
    disc(add(top, mul(d, 0.0008)), d, r * 0.42, MAUVE_HI, 0.95, sides=6)
    bar(on_body(y, theta + 20.0, 0.0050), on_body(y, arm_to, LIFT), 0.0026, MAUVE, 0.95, sides=4)


def spatula(y, theta, reach, drop, r=0.0125):
    """A little finger (or side) key: an arm out from the rod to a spoon touch standing off the side."""
    d = side(theta)
    root = on_body(y, theta, LIFT)
    elbow = add(on_body(y, theta, LIFT + reach * 0.6), (0.0, -drop * 0.4, 0.0))
    end = add(on_body(y, theta, LIFT + reach), (0.0, -drop, 0.0))
    tube([root, elbow, end], [0.0034, 0.0034, 0.0034], MAUVE, 0.95, sides=4, caps=(True, True))
    face_to = unit(add(mul(side(FRONT), 0.8), mul(d, 0.6)))
    tube([sub(end, mul(face_to, 0.003)), add(end, mul(face_to, 0.001))], [r, r], MAUVE_DIM, 0.8, sides=8)
    disc(add(end, mul(face_to, 0.001)), face_to, r, MAUVE, 0.95, sides=8)
    disc(add(end, mul(face_to, 0.0018)), face_to, r * 0.4, MAUVE_HI, 0.95, sides=6)


# the rods on posts: the left-side rod and the right-side rod on each joint
rod(0.545, 0.835, ROD_L, posts=(0.545, 0.69, 0.835))
rod(0.560, 0.800, ROD_R, posts=(0.560, 0.800))
rod(0.195, 0.500, ROD_L, posts=(0.195, 0.35, 0.500))
rod(0.215, 0.480, ROD_R, posts=(0.215, 0.480))

# open ring keys: three for each hand
for y in (0.790, 0.735, 0.680):
    ring_key(y)
for y in (0.455, 0.400, 0.345):
    ring_key(y)
# plate cups between and below them
for y in (0.620, 0.580):
    plate(y)
for y in (0.290, 0.250):
    plate(y, r=0.0160)

# the octave lever up the left side, from the thumb plate to its little cup near the top
oct_th = -62.0
bar(on_body(0.640, oct_th, 0.008), on_body(0.845, oct_th, 0.008), 0.0030, MAUVE, 0.95, sides=4)
disc(on_body(0.847, oct_th + 10.0, 0.005), side(oct_th + 10.0), 0.0085, MAUVE, 0.95, sides=8)
disc(on_body(0.640, oct_th - 20.0, 0.006), side(oct_th - 20.0), 0.0095, MAUVE, 0.95, sides=8)
post(0.700, oct_th, 0.008)
post(0.800, oct_th, 0.008)

# the side keys standing out: the left little finger's at the bottom of the upper joint, the right's on the lower
spatula(0.565, -78.0, 0.020, 0.012)
spatula(0.540, -84.0, 0.024, 0.020)
spatula(0.300, 80.0, 0.020, 0.012)
spatula(0.272, 86.0, 0.026, 0.020)

# the long levers from the lower joint down onto the bell joint, to the low B and B flat keys there
for th, (y0, y1), cy in ((50.0, (0.290, 0.140), 0.140), (72.0, (0.270, 0.122), 0.122)):
    top_p = on_body(y0, th, 0.0110)
    low_p = on_body(y1, th, 0.0110)
    bar(top_p, low_p, 0.0032, MAUVE, 0.95, sides=4)
    post(y0 + 0.01, th, 0.0110)
    d = side(th - 25.0)
    cbase = add((0.0, cy, 0.0), mul(d, body_r(BELL_TOP) - 0.002))
    ctop = add((0.0, cy, 0.0), mul(d, body_r(BELL_TOP) + 0.006))
    tube([cbase, ctop], [0.0115, 0.0135], MAUVE_DIM, 0.8, sides=10)
    disc(ctop, d, 0.0135, MAUVE, 0.95, sides=10)
    disc(add(ctop, mul(d, 0.0008)), d, 0.0055, MAUVE_HI, 0.95, sides=6)
    bar(low_p, add(ctop, mul(side(th), 0.004)), 0.0030, MAUVE, 0.95, sides=4)

# the thumb rest on the back of the lower joint
tr = 180.0
tube([on_body(0.410, tr, -0.002), on_body(0.410, tr, 0.012), add(on_body(0.410, tr, 0.014), (0.0, 0.012, 0.0))],
     [0.0040, 0.0040, 0.0035], MAUVE, 0.95, sides=5, caps=(True, True))

# --- lean, tip, centre, scale, write ----------------------------------------------------------------------------------
LEAN = math.radians(23.0)     # about z: the top (+y) leans to the left (-x), as OBOE's model does
TIP = math.radians(-7.0)      # about x: the top goes away from the camera
cl, sl = math.cos(LEAN), math.sin(LEAN)
ct, st = math.cos(TIP), math.sin(TIP)


def pose(p):
    x, y, z = p[0] * cl - p[1] * sl, p[0] * sl + p[1] * cl, p[2]
    return (x, y * ct - z * st, y * st + z * ct)


for f in faces:
    f["P"] = [list(pose(p)) for p in f["P"]]
    f["n"] = list(pose(f["n"]))

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    P = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": f["emit"], "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "ENGLISH HORN: a low-poly cor anglais in black wood with pale mauve keywork, its bent crook and "
             "double reed (cane over dusk mauve thread) and its pear-shaped bell, built by "
             "studio/scripts/models/english_horn_model.py, centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "ENGLISH HORN",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines are not part of the model. Built for a roster view "
            "yaw of 0 (as OBOE's).",
    "source": {"module": "studio/scripts/models/english_horn_model.py",
               "note": "generated by studio/scripts/models/english_horn_model.py from the photo references in "
                       "studio/reference/models/english_horn/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "ENGLISH HORN.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("ENGLISH HORN.json:", len(out_faces), "faces")
