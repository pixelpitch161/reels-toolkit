"""Builds the BASS FLUTE model and writes studio/crates/bf-content/data/models/BASS FLUTE.json.

Made from the photo references in studio/reference/models/bass_flute/ (see NOTES.md there): a bass flute in C, side
view (Yamaha YFL-B441S, 1280 px wide), traced in that photo's pixels. The long silver tube; the head joint bent back
under it in a J (a half-round bow between two banded rings, a small brace just inside it) so the mouth hole comes
within reach; the lip plate with its dark blow hole on the short leg; the black hand crutch standing on the tube; the
row of big key cups along the front with five pearl touches, two trill cups under the tube, the rod and its posts
running below, the spoon levers, the joint ring and the foot joint with its two oval cups.

It lies flat: the J at -x, the open foot at +x, the short leg below, the cups towards the camera. Turned over it is an
umbrella: the J is the handle. The fighter uses it so: `bf-content/src/fighters/bass_flute/` draws this same model,
bigger than its ball, as the umbrella's shaft.

Changed so it reads in a ball: a real bass flute's tube is 31 times as long as it is wide, so the straight part is
drawn 0.6 times as long (SHORT, everything on it keeping its order), the tube 1.7 times as thick (FAT), the J as much
bigger in both directions, the cups 1.45 times and darker round their rims, the rod and the levers thicker; the finest
wires and the maker's engraving are left off.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).

Standard library only. Run: python studio/scripts/models/bass_flute_model.py
"""

import json
import math
import os
import re

SILVER = (214.0, 220.0, 232.0)  # the tube
SILVER_LIT = (244.0, 247.0, 252.0)  # the rings, the cups' tops
SILVER_DIM = (150.0, 158.0, 178.0)  # the cups' rims, the rod
SILVER_DEEP = (108.0, 116.0, 140.0)  # the posts, inside the foot's end
PEARL = (255.0, 250.0, 240.0)  # the pearl touches
CRUTCH = (40.0, 38.0, 46.0)  # the black hand crutch
HOLE = (22.0, 22.0, 32.0)  # the blow hole and the open foot (unshaded)

SHORT = 0.6  # the straight part's length
FAT = 1.7  # the tube's thickness, and the J's size
D = 42.0 * FAT  # the tube's width (42 px in the photo)
R = D / 2
X_BOW = 100.0  # where the bow meets the straight tube in the photo

faces = []


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def mul(a, k):
    return (a[0] * k, a[1] * k, a[2] * k)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    m = math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2)
    return (v[0] / m, v[1] / m, v[2] / m)


def centroid(pts):
    k = len(pts)
    return (sum(p[0] for p in pts) / k, sum(p[1] for p in pts) / k, sum(p[2] for p in pts) / k)


def face(pts, rgb, spec, inside=None, out=None, two=False, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`. Degenerate faces
    are dropped."""
    c = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))
    if math.sqrt(c[0] ** 2 + c[1] ** 2 + c[2] ** 2) < 1e-9:
        return
    n = unit(c)
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": rgb, "spec": spec, "n": list(n), "two": two, "emit": emit})


def frames(path):
    """A tangent and a normal at each point of the path (the normal carried along, starting from +z)."""
    k = len(path)
    ts = [unit(sub(path[min(i + 1, k - 1)], path[max(i - 1, 0)])) for i in range(k)]
    ref = (0.0, 0.0, 1.0) if abs(ts[0][2]) < 0.9 else (0.0, 1.0, 0.0)
    n = unit(sub(ref, mul(ts[0], dot(ref, ts[0]))))
    ns = []
    for t in ts:
        n = unit(sub(n, mul(t, dot(n, t))))
        ns.append(n)
    return ts, ns


def tube(path, radius, sides=8, spec=0.9, rgb=SILVER, caps=(False, False)):
    """A tube along the path with a `sides`-sided section; radius is a number or one per point."""
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * len(path)
    ts, ns = frames(path)
    rings = []
    for p, t, n, r in zip(path, ts, ns, rs):
        b = cross(t, n)
        rings.append([add(p, add(mul(n, r * math.cos(2 * math.pi * (j - 0.5) / sides)),
                                 mul(b, r * math.sin(2 * math.pi * (j - 0.5) / sides)))) for j in range(sides)])
    for i in range(len(path) - 1):
        mid = mul(add(path[i], path[i + 1]), 0.5)
        for j in range(sides):
            j2 = (j + 1) % sides
            face([rings[i][j], rings[i][j2], rings[i + 1][j2], rings[i + 1][j]], rgb, spec, mid)
    if caps[0]:
        face(rings[0], rgb, spec, out=mul(ts[0], -1.0))
    if caps[1]:
        face(rings[-1], rgb, spec, out=ts[-1])


def X(px):
    """The photo's x along the straight part, shortened."""
    return (px - X_BOW) * SHORT


def disc(cx, cy, z, rx, ry, rgb, spec, n=10, emit=False):
    """A flat disc facing the camera."""
    face([(cx + rx * math.cos(2 * math.pi * (j + 0.5) / n), cy + ry * math.sin(2 * math.pi * (j + 0.5) / n), z)
          for j in range(n)], rgb, spec, out=(0.0, 0.0, 1.0), emit=emit)


def cup(cx, cy, r, z=None, pearl=False, ry=None):
    """A key cup facing the camera: a dark rim, a bright domed top, a pearl touch in the middle of some."""
    z = R * 0.92 if z is None else z
    ry = r if ry is None else ry
    n = 10
    rim = [(cx + r * math.cos(2 * math.pi * (j + 0.5) / n), cy + ry * math.sin(2 * math.pi * (j + 0.5) / n))
           for j in range(n)]
    for j in range(n):
        (xa, ya), (xb, yb) = rim[j], rim[(j + 1) % n]
        # the cup's wall and its dark rim
        face([(xa, ya, z - 10.0), (xb, yb, z - 10.0), (xb, yb, z + 8.0), (xa, ya, z + 8.0)], SILVER_DEEP, 0.5,
             (cx, cy, z))
        k = 0.74
        ia = (cx + (xa - cx) * k, cy + (ya - cy) * k, z + 12.0)
        ib = (cx + (xb - cx) * k, cy + (yb - cy) * k, z + 12.0)
        face([(xa, ya, z + 8.0), (xb, yb, z + 8.0), ib, ia], SILVER_DIM, 0.6, (cx, cy, z - 20.0))
        # the dome
        face([ia, ib, (cx, cy, z + 17.0)], PEARL if pearl else SILVER_LIT, 0.95, (cx, cy, z - 60.0))


# --- the tube: straight from the bow to the open foot ------------------------------------------------------------------
X_END = X(1278.0)
Y0 = 0.0  # the long tube's axis
tube([(X(92.0), Y0, 0.0), (X(560.0), Y0, 0.0), (X_END, Y0, 0.0)], R, 10, 0.95)
# the open foot, a dark hole in its rolled rim
tube([(X_END - 10.0, Y0, 0.0), (X_END + 4.0, Y0, 0.0)], R + 5.0, 10, 0.95, SILVER_LIT, caps=(False, True))
face([(X_END + 4.5, Y0 + 0.72 * R * math.sin(2 * math.pi * (j + 0.5) / 10),
       0.72 * R * math.cos(2 * math.pi * (j + 0.5) / 10)) for j in range(10)], HOLE, 0.0, out=(1.0, 0.0, 0.0), emit=True)

# --- the J: the half-round bow and the short leg with the lip plate ----------------------------------------------------
GAP = 1.84 * D  # between the two legs' axes, as measured
BOW_RX = 0.5 * GAP * 1.06  # the bow is nearly a half circle
Y1 = Y0 - GAP  # the short leg's axis
XB = X(92.0)
bow = [(XB - BOW_RX * math.sin(math.radians(a)), (Y0 + Y1) / 2 + GAP / 2 * math.cos(math.radians(a)), 0.0)
       for a in (0, 18, 36, 54, 72, 90, 108, 126, 144, 162, 180)]
tube(bow, R, 10, 0.95)
X_LEG = X(448.0) * 0.92  # the short leg's end, its crown
tube([(XB, Y1, 0.0), (X_LEG, Y1, 0.0)], R, 10, 0.95)
tube([(X_LEG - 14.0, Y1, 0.0), (X_LEG + 3.0, Y1, 0.0)], R + 4.0, 10, 0.95, SILVER_LIT, caps=(False, True))
# the banded rings where the bow joins each leg, and the ring after them
for y in (Y0, Y1):
    for xa, w, extra in ((XB - 4.0, 13.0, 6.5), (XB + 20.0, 9.0, 5.0)):
        tube([(xa, y, 0.0), (xa + w, y, 0.0)], R + extra, 10, 0.95, SILVER_LIT, caps=(True, True))
# the brace just inside the bow
tube([(XB + 12.0, Y0 - R, 0.0), (XB + 12.0, Y1 + R, 0.0)], 7.0, 6, 0.8, SILVER_DIM)
tube([(XB + 12.0, (Y0 + Y1) / 2 - 7.0, 0.0), (XB + 12.0, (Y0 + Y1) / 2 + 7.0, 0.0)], 12.0, 6, 0.9, SILVER_LIT,
     caps=(True, True))
# the lip plate on the short leg, facing the camera, with its dark blow hole
XL = X(316.0)
disc(XL, Y1 + 2.0, R + 7.0, 56.0, 31.0, SILVER_LIT, 0.9, 12)
for j in range(12):  # the plate's edge, so it stands proud
    a, b = 2 * math.pi * (j + 0.5) / 12, 2 * math.pi * (j + 1.5) / 12
    face([(XL + 56.0 * math.cos(a), Y1 + 2.0 + 31.0 * math.sin(a), R + 7.0),
          (XL + 56.0 * math.cos(b), Y1 + 2.0 + 31.0 * math.sin(b), R + 7.0),
          (XL + 62.0 * math.cos(b), Y1 + 2.0 + 35.0 * math.sin(b), R * 0.72),
          (XL + 62.0 * math.cos(a), Y1 + 2.0 + 35.0 * math.sin(a), R * 0.72)], SILVER_DIM, 0.6, (XL, Y1, 0.0))
disc(XL, Y1 + 4.0, R + 9.0, 19.0, 12.0, HOLE, 0.0, 10, emit=True)

# --- the crutch: black, standing on the tube, its horn bent back towards the J -------------------------------------
XC = X(425.0)
tube([(XC, Y0 + R - 4.0, 0.0), (XC, Y0 + R + 14.0, 0.0)], 10.0, 6, 0.8, SILVER_DIM)
tube([(XC - 34.0, Y0 + R + 34.0, 0.0), (XC - 22.0, Y0 + R + 22.0, 0.0), (XC, Y0 + R + 17.0, 0.0),
      (XC + 34.0, Y0 + R + 26.0, 0.0)], [7.0, 12.0, 14.0, 7.0], 7, 0.5, CRUTCH, caps=(True, True))

# --- the keys: the rod below the tube with its posts, the cups along the front ---------------------------------------
Y_ROD = Y0 - R * 0.98
Z_ROD = R * 0.62
tube([(X(190.0), Y_ROD, Z_ROD), (X(1185.0), Y_ROD, Z_ROD)], 6.0, 6, 0.85, SILVER_DIM, caps=(True, True))
for px in (240, 330, 415, 520, 640, 760, 880, 1000, 1185):
    x = X(px)
    tube([(x, Y_ROD - 8.0, Z_ROD + 3.0), (x, Y_ROD + 9.0, Z_ROD + 3.0)], 7.5, 6, 0.9, SILVER_LIT, caps=(True, True))
R_CUP = 0.5 * 0.8 * 42.0 * 1.45  # the cups' radius
Y_CUP = Y0 - 0.16 * D
for px, pearl in ((434, False), (490, True), (552, False), (618, True), (684, False), (742, True), (822, True),
                  (896, False)):
    cup(X(px), Y_CUP, R_CUP * (0.94 if pearl else 1.0), pearl=pearl)
# the two small trill cups and the domed key further up the tube
for px in (206, 243):
    cup(X(px), Y0 - 0.3 * D, 12.5, z=R * 0.9)
cup(X(303.0), Y0 - 0.12 * D, 15.0, z=R * 0.95)
# the spoon levers: up beside the crutch, and the little finger's two at the joint
tube([(X(520.0), Y0 + R * 0.4, R * 0.95), (X(512.0), Y0 + R + 10.0, R * 0.7)], [6.0, 10.0], 6, 0.9, SILVER_LIT,
     caps=(True, True))
for px, dy in ((893, 0.0), (915, 3.0)):
    disc(X(px), Y0 - R - 14.0 - dy, R * 0.8, 15.0, 10.0, SILVER_LIT, 0.95, 8)

# --- the joint ring and the foot: the D-sharp cup on top, two oval cups below ----------------------------------------
for px, w in ((918, 9.0), (944, 7.0)):
    tube([(X(px), Y0, 0.0), (X(px) + w, Y0, 0.0)], R + 5.0, 10, 0.95, SILVER_LIT, caps=(True, True))
cup(X(986.0), Y0 + 0.2 * D, 20.0, z=R * 0.92)
for px in (1072, 1165):
    cup(X(px), Y0 - 0.34 * D, 24.0, z=R * 0.8, ry=16.0)


# --- centre, scale, write ----------------------------------------------------------------------------------------------
pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    Pn = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": Pn, "emit": f["emit"], "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "BASS FLUTE: a low-poly bass flute in C from photos (a silver tube, the head joint bent back in a J with "
             "its lip plate, a black hand crutch, a row of key cups with pearl touches, the foot joint), lying flat, "
             "the J at -x and the open foot at +x, built by studio/scripts/models/bass_flute_model.py, centred on its "
             "bounding box and scaled to fit a unit sphere",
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
    "name": "BASS FLUTE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/bass_flute_model.py",
               "note": "generated by studio/scripts/models/bass_flute_model.py from the photo references in "
                       "studio/reference/models/bass_flute/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BASS FLUTE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
box = [round((hi[i] - lo[i]) / rad, 3) for i in range(3)]
print("BASS FLUTE.json:", len(out_faces), "faces, box", box)
# where the parts lie in the finished model, for the look: the shaft's axis, the J and the lip plate
print("shaft y", round((Y0 - mid[1]) / rad, 4), "leg y", round((Y1 - mid[1]) / rad, 4),
      "x from", round((lo[0] - mid[0]) / rad, 4), "to", round((hi[0] - mid[0]) / rad, 4),
      "lip x", round((XL - mid[0]) / rad, 4), "leg end x", round((X_LEG - mid[0]) / rad, 4),
      "bow x", round((XB - mid[0]) / rad, 4))
