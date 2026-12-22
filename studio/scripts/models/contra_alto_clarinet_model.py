"""Builds the CONTRA-ALTO CLARINET model and writes studio/crates/bf-content/data/models/CONTRA-ALTO CLARINET.json.

Made from the photo references in studio/reference/models/contra_alto_clarinet/ (see NOTES.md there): the folded metal
E-flat contra-alto clarinet that players call "the paperclip". Its tube is folded into two parallel straight columns
joined by a half round bow at the top and at the bottom, with the big flared bell rising out of the front column above
the top bow. Inside the long loop hangs the neck: a narrower tube that comes down between the columns, turns in a J and
comes out in front, up into the black mouthpiece, so the whole instrument has a paperclip's three runs. The keywork is a
ladder of cross rods between the columns, small key cups along the back column, three big round
screw-head touch plates on the front column, and a round guard on the bottom bow.

Measured in the photos in fractions of the height without the peg (0 at the top, 1 at the bottom): the top bow's top at
0.062, the bell's rim at 0 and 0.093 across, the J's lowest point at 0.40, the touch plates at 0.50, 0.62 and 0.73, the
rungs at 0.53 to 0.91, the guards at 0.93 and 0.95.

Drawn fatter than life so it reads in a ball: the tubing twice as thick, the pair of columns 2.5 times wider apart
(the loop's holes must stay open), the bell and the touch plates more than twice as wide, the neck and the mouthpiece
1.5 times bigger, the cross rods several times thicker and only three of them, the silver a little brighter. The long
rod and the small spatula keys beside the back column are left off (stray pixels at ball size).

It leans 24 degrees to the right, as a paperclip lies, and is centred on its bounding box and scaled to fit a unit
sphere.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).

Standard library only. Run: python studio/scripts/models/contra_alto_clarinet_model.py
"""

import json
import math
import os
import re

SATIN = (226.0, 228.0, 238.0)  # the satin silver plate of the tubes
BRIGHT = (250.0, 251.0, 255.0)  # the bell's lip, the joints, the touch plates
DIM = (188.0, 190.0, 204.0)  # the rods and the shaded back of the bell
SLOT = (84.0, 84.0, 98.0)  # the screw slot across a touch plate
THROAT = (46.0, 44.0, 52.0)  # down the bell
RUBBER = (34.0, 31.0, 34.0)  # the mouthpiece
FERRULE = (206.0, 160.0, 96.0)  # the brass ring where it meets the neck
REED = (222.0, 190.0, 130.0)  # the cane
SHINE = (246.0, 248.0, 255.0)  # the white line of light down a round silver tube
SHINE_WAY = (-0.42, 0.36, 0.83)  # the way the surface faces where that line lies

LEAN = 24.0  # degrees to the right
FRONT_X, BACK_X = 0.135, -0.135  # the two columns' middles
R_FRONT, R_BACK, R_NECK = 0.050, 0.046, 0.029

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
    m = math.sqrt(dot(v, v))
    return (v[0] / m, v[1] / m, v[2] / m)


def centroid(pts):
    k = len(pts)
    return (sum(p[0] for p in pts) / k, sum(p[1] for p in pts) / k, sum(p[2] for p in pts) / k)


def P(x, down, z=0.0):
    """A point `down` the instrument's height (0 at the bell's rim, 1 at the bottom bow), as the model's (y up)."""
    return (float(x), 0.5 - float(down), float(z))


def face(pts, rgb, spec, inside=None, out=None, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`. Degenerate faces
    are dropped."""
    c = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))
    if math.sqrt(dot(c, c)) < 1e-9:
        return
    n = unit(c)
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": rgb, "spec": spec, "n": list(n), "two": False, "emit": emit})


def tube(path, radius, rgb=SATIN, spec=0.9, sides=8, caps=(False, False), shine=False):
    """A round tube along the path; radius is a number or one per point. Its section's facets are carried along by
    parallel transport, a flat one towards the camera. With `shine`, one row of facets carries the line of light."""
    k = len(path)
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * k
    ts = [unit(sub(path[min(i + 1, k - 1)], path[max(i - 1, 0)])) for i in range(k)]
    ref = (0.0, 0.0, 1.0) if abs(ts[0][2]) < 0.9 else (0.0, 1.0, 0.0)
    n = unit(sub(ref, mul(ts[0], dot(ref, ts[0]))))
    rings = []
    for p, t, r in zip(path, ts, rs):
        n = unit(sub(n, mul(t, dot(n, t))))
        b = cross(t, n)
        angles = [2 * math.pi * (j - 0.5) / sides for j in range(sides)]
        rings.append([add(p, add(mul(n, r * math.cos(a)), mul(b, r * math.sin(a)))) for a in angles])
    for i in range(k - 1):
        mid = mul(add(path[i], path[i + 1]), 0.5)
        quads = [[rings[i][j], rings[i][(j + 1) % sides], rings[i + 1][(j + 1) % sides], rings[i + 1][j]]
                 for j in range(sides)]
        towards = [dot(sub(centroid(q), mid), SHINE_WAY) for q in quads]
        for quad, way in zip(quads, towards):
            lit = shine and way == max(towards)
            face(quad, SHINE if lit else rgb, spec, mid, emit=lit)
    if caps[0]:
        face(rings[0], rgb, spec, out=mul(ts[0], -1.0))
    if caps[1]:
        face(rings[-1], rgb, spec, out=ts[-1])


def arc(cx, cy, rx, ry, a0, a1, n, z=0.0):
    """n + 1 points on an ellipse, from angle a0 to a1 (degrees; 0 right, 90 down the instrument)."""
    return [P(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
              cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n)), z) for i in range(n + 1)]


def ring(x, down, half, r, rgb=BRIGHT, spec=1.0):
    """A joint's collar round a column."""
    tube([P(x, down - half), P(x, down + half)], r, rgb, spec)


# --- the two columns and their bows -----------------------------------------------------------------------------------
BOW = (FRONT_X - BACK_X) / 2
TOP = 0.062 + BOW + R_BACK  # where the top bow's legs begin
FOOT = 1.0 - BOW - R_BACK
tube([P(BACK_X, FOOT), P(BACK_X, 0.6), P(BACK_X, 0.4), P(BACK_X, TOP)], R_BACK, sides=10, shine=True)
tube(arc(0.0, TOP, BOW, BOW, 180.0, 360.0, 9), R_BACK, sides=10, shine=True)  # the top bow, over to the front column
tube(arc(0.0, FOOT, BOW, BOW, 180.0, 0.0, 9), [R_BACK + (R_FRONT - R_BACK) * i / 9 for i in range(10)], sides=10, shine=True)
# the front column: it carries the bell's tube, a little nearer the camera than the bow's end
tube([P(FRONT_X, FOOT), P(FRONT_X, 0.7), P(FRONT_X, 0.45), P(FRONT_X, 0.20)], R_FRONT, sides=10, shine=True)
for x, r in ((BACK_X, R_BACK), (FRONT_X, R_FRONT)):
    ring(x, TOP + 0.02, 0.014, r + 0.009)
    ring(x, FOOT - 0.02, 0.014, r + 0.009)
ring(BACK_X, 0.45, 0.012, R_BACK + 0.008)

# --- the bell: a short trumpet flare rising out of the front column above the top bow, its mouth a little open to us --
NB = 14
BELL = [(0.215, R_FRONT), (0.160, 0.052), (0.110, 0.060), (0.070, 0.074), (0.040, 0.092), (0.016, 0.116)]
BELL_TIP = 22.0  # degrees its mouth leans towards the camera
BELL_FOOT = P(FRONT_X, 0.215, 0.004)


def bell_pt(down, r, a):
    x, y, z = r * math.cos(a), 0.215 - down, r * math.sin(a)
    # the flare leans to the camera, more towards the rim
    t = math.radians(BELL_TIP) * (0.215 - down) / 0.2
    return add(BELL_FOOT, (x, y * math.cos(t) - z * math.sin(t), y * math.sin(t) + z * math.cos(t)))


rows = [[bell_pt(d, r, 2 * math.pi * (j + 0.5) / NB) for j in range(NB)] for d, r in BELL]
for i in range(len(BELL) - 1):
    mid = mul(add(centroid(rows[i]), centroid(rows[i + 1])), 0.5)
    for j in range(NB):
        j2 = (j + 1) % NB
        rgb = BRIGHT if i == len(BELL) - 2 else SATIN
        face([rows[i][j], rows[i][j2], rows[i + 1][j2], rows[i + 1][j]], rgb, 1.0, mid)
# inside: a bright lip, then down into the dark
lip = [bell_pt(0.018, 0.100, 2 * math.pi * (j + 0.5) / NB) for j in range(NB)]
deep = [bell_pt(0.050, 0.066, 2 * math.pi * (j + 0.5) / NB) for j in range(NB)]
up = unit(sub(bell_pt(0.0, 0.0, 0.0), bell_pt(0.05, 0.0, 0.0)))
for j in range(NB):
    j2 = (j + 1) % NB
    face([rows[-1][j], rows[-1][j2], lip[j2], lip[j]], BRIGHT, 1.0, out=up)
    face([lip[j], lip[j2], deep[j2], deep[j]], DIM, 0.4, out=up)
face(deep, THROAT, 0.0, out=up, emit=True)

# --- the neck: down between the columns, a J, out in front of the front column, up into the mouthpiece ---------------
J_X, J_R, J_LOW = 0.0, 0.070, 0.490
neck = [P(J_X, 0.235, 0.012), P(J_X, 0.33, 0.012), P(J_X, J_LOW - J_R, 0.016)]
out_leg = arc(J_X + J_R, J_LOW - J_R, J_R, J_R, 180.0, 62.0, 6, 0.0)[1:]
neck += [(x, y, 0.016 + 0.052 * (i + 1) / 6) for i, (x, y, _) in enumerate(out_leg)]
last = neck[-1]
UP = math.radians(37.0 + 9.0)  # the mouthpiece's way up and out (a little steeper: the whole instrument leans)
way = (math.cos(UP), math.sin(UP), 0.0)
neck.append(add(last, add(mul(way, 0.10), (0.0, 0.0, 0.012))))
tube(neck, R_NECK, SATIN, 1.0, 8, (True, False), True)
tube([P(J_X, 0.225, 0.012), P(J_X, 0.255, 0.012)], R_NECK + 0.010, BRIGHT, 1.0, 8, (True, True))  # its socket
end = neck[-1]
tube([end, add(end, mul(way, 0.022))], 0.039, FERRULE, 0.9, 8, (True, True))
m0 = add(end, mul(way, 0.022))
tube([m0, add(m0, mul(way, 0.060)), add(m0, mul(way, 0.110)), add(m0, mul(way, 0.150))],
     [0.037, 0.037, 0.029, 0.012], RUBBER, 0.6, 8, (True, True))
# the reed's pale strip along the mouthpiece's lower side, towards the camera
side = unit((way[1], -way[0], 0.9))
r0, r1 = add(m0, mul(way, 0.040)), add(m0, mul(way, 0.142))
wide = unit(cross(way, side))
face([add(add(r0, mul(side, 0.032)), mul(wide, 0.012)), add(add(r0, mul(side, 0.032)), mul(wide, -0.012)),
      add(add(r1, mul(side, 0.015)), mul(wide, -0.009)), add(add(r1, mul(side, 0.015)), mul(wide, 0.009))],
     REED, 0.2, out=side)


# --- the keywork -------------------------------------------------------------------------------------------------------
def rod(a, b, r=0.011, rgb=DIM):
    tube([a, b], r, rgb, 0.7, 6)


for down in (0.60, 0.71, 0.82):  # the ladder's rungs
    rod(P(BACK_X, down, 0.012), P(FRONT_X, down, 0.012), 0.015)


def plate(x, down, z, r, rgb, slot=None, sides=10):
    """A round plate facing the camera on a short stem, a screw's slot across it."""
    front = [P(x + r * math.cos(2 * math.pi * j / sides), down + r * math.sin(2 * math.pi * j / sides), z + 0.014)
             for j in range(sides)]
    back = [P(x + 0.9 * r * math.cos(2 * math.pi * j / sides), down + 0.9 * r * math.sin(2 * math.pi * j / sides), z)
            for j in range(sides)]
    mid = P(x, down, z + 0.007)
    for j in range(sides):
        j2 = (j + 1) % sides
        face([front[j], front[j2], back[j2], back[j]], DIM, 0.6, mid)
    face(front, rgb, 1.0, out=(0.0, 0.0, 1.0))
    if slot is not None:
        c, s = math.cos(math.radians(slot)), math.sin(math.radians(slot))
        w, ln = 0.010, r * 0.82
        face([P(x + ln * c - w * s, down + ln * s + w * c, z + 0.016), P(x + ln * c + w * s, down + ln * s - w * c, z + 0.016),
              P(x - ln * c + w * s, down - ln * s - w * c, z + 0.016), P(x - ln * c - w * s, down - ln * s + w * c, z + 0.016)],
             SLOT, 0.2, out=(0.0, 0.0, 1.0))


# the three big screw-head touch plates on the front column
for down, turn in ((0.560, 35.0), (0.690, -20.0), (0.820, 60.0)):
    plate(FRONT_X + 0.034, down, 0.050, 0.058, BRIGHT, turn)
# small key cups up the back column
for down in (0.30, 0.44, 0.58, 0.72):
    plate(BACK_X - 0.040, down, 0.046, 0.032, BRIGHT)
# the round guard on the bottom bow
plate(0.0, 1.0 - R_BACK - 0.004, 0.046, 0.044, BRIGHT, 0.0)

# --- lean, centre, scale, write --------------------------------------------------------------------------------------
cl, sl = math.cos(math.radians(LEAN)), math.sin(math.radians(LEAN))


def lean(p):
    # about the z axis, clockwise as the camera sees it: the top goes to the right
    return (p[0] * cl + p[1] * sl, -p[0] * sl + p[1] * cl, p[2])


for f in faces:
    f["P"] = [list(lean(p)) for p in f["P"]]
    f["n"] = list(lean(f["n"]))

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = [{"P": [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]], "emit": f["emit"], "gid": 2, "n": f["n"],
              "rgb": [float(c) for c in f["rgb"]], "spec": f["spec"], "two": f["two"]} for f in faces]

NAME = "CONTRA-ALTO CLARINET"
doc = {
    "about": NAME + ": the folded metal E-flat contra-alto clarinet, \"the paperclip\", from photos (two parallel "
             "silver columns joined by a bow at the top and the bottom, the bell rising above the top bow, the neck's J "
             "between them, the black mouthpiece, a ladder of cross rods, three screw-head touch plates), built by "
             "studio/scripts/models/contra_alto_clarinet_model.py, leaning 24 degrees, centred on its bounding box and "
             "scaled to fit a unit sphere",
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
    "name": NAME,
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/contra_alto_clarinet_model.py",
               "note": "generated by studio/scripts/models/contra_alto_clarinet_model.py from photos of the folded metal "
                       "contra-alto clarinet (studio/reference/models/contra_alto_clarinet/NOTES.md)",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", NAME + ".json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print(NAME + ".json:", len(out_faces), "faces")
