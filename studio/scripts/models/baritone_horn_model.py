"""Builds the BARITONE HORN low-poly model and writes studio/crates/bf-content/data/models/BARITONE HORN.json.

Made from the photo references in studio/reference/models/baritone_horn/ (see NOTES.md there): a British-style (brass
band) three-valve baritone horn in B flat, about 26 inches tall. An upright bell (8.5 inches across) flaring at the top,
its throat running straight down into the big bottom bow, which swings round under the instrument and up its outer
side into the valve block; the tight oval of the main tuning slide in the middle of the wrap; three top-action piston
valve casings in a row with silver top caps, pearl finger buttons on short stems and silver bottom caps; the three
valve slides hanging below them (the first a medium U beside the bell, the second a short U, the third a long U down
the outer side); the lead pipe from the valve block across the front of the bell to the silver receiver and the
small-shank mouthpiece; a water key on the bottom bow.

It is built in inches as the Yamaha YBH-301 photo shows it (the side the lead pipe crosses): x runs to the right (the
bell's axis at x = 0, the valve block and the wrap to -x, the mouthpiece out at +x), y up (the bottom of the bottom bow
at y = 0), z towards the camera. The horn is in the plane z = 0, the valve slides a little in front of it, the oval
of the main tuning slide a little behind it, the lead pipe in front of the bell. The slides and small tubing are drawn
about 1.5 times thicker than life, the three valve caps and the finger buttons about 1.5 times bigger and the valves
spread to about twice their real spacing (the wrap widened with them, so the horn is 14.7 inches across instead of
13.3), so each cap stays a distinct silver disc with its pearl dot at a ball radius of 40 px.

The body is the fighter's band-jacket wine; facets that the camera sees edge on (the tubes' sides) are the darker wine,
chosen after posing for the roster view yaw (VIEW_YAW). The inside of the bell is a lighter rose so the bell reads, and
a narrow unshaded streak of lit wine runs down the bell's front (the flare faces away from the renderer's light, so it
would otherwise be black), as TUBA's and HORN's glints do; the throat and the mouthpiece's cup are unshaded dark, as on
the other brass models. Then it is leaned a little (the bell to the right), tipped so its top looks towards the camera
(the caps and the bell's mouth show), centred on its bounding box and scaled to fit a unit sphere. Built for a roster
view yaw of 20.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).

Standard library only. Run: python studio/scripts/models/baritone_horn_model.py
"""

import json
import math
import os
import re

WINE = (100.0, 8.0, 64.0)
WINE_DARK = (52.0, 4.0, 34.0)
ROSE = (190.0, 76.0, 128.0)  # the inside of the bell
ROSE_DEEP = (150.0, 46.0, 98.0)
LIP = (138.0, 26.0, 90.0)  # the bell's rolled rim
THROAT = (30.0, 4.0, 20.0)  # the bell's throat and the mouthpiece's cup, seen into (unshaded, as the brass models' are)
GLEAM = (172.0, 54.0, 118.0)  # the reflection streak down the bell's front (unshaded, as TUBA's and HORN's glints)
SILVER = (214.0, 218.0, 228.0)
SILVER_DIM = (150.0, 154.0, 166.0)
PEARL = (246.0, 240.0, 226.0)
CORK = (120.0, 84.0, 60.0)

# How it stands in the view: leaned about z, tipped about x, turned about y, before the camera's yaw.
LEAN_Z = -6.0  # degrees: the bell leans a little to the right
TIP_X = 12.0  # the top tips this far towards the camera (which looks down 16 degrees): the caps and the bell show
TURN_Y = 0.0  # the roster view yaw of 20 turns the valve side towards the camera
VIEW_YAW = 20.0  # the roster `view` yaw the dark side facets are chosen for
EDGE = 0.35  # body facets whose normal is further than this (cosine) from the view are the dark wine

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
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`.
    rgb None marks a body face: wine or dark wine, chosen after posing. Degenerate faces are dropped."""
    c = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))
    if math.sqrt(c[0] ** 2 + c[1] ** 2 + c[2] ** 2) < 1e-9:
        return
    n = unit(c)
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": rgb, "spec": spec, "n": list(n), "two": two, "emit": emit})


# --- tubes --------------------------------------------------------------------------------------------------------
def frames(path, closed=False):
    """A tangent and a normal at each point of the path (the normal carried along by parallel transport, starting
    from +z, i.e. towards the camera, wherever the path allows)."""
    k = len(path)
    ts = []
    for i in range(k):
        if closed:
            a, b = path[i - 1], path[(i + 1) % k]
        else:
            a, b = path[max(i - 1, 0)], path[min(i + 1, k - 1)]
        ts.append(unit(sub(b, a)))
    ref = (0.0, 0.0, 1.0) if abs(ts[0][2]) < 0.9 else (0.0, 1.0, 0.0)
    n = unit(sub(ref, mul(ts[0], dot(ref, ts[0]))))
    ns = []
    for t in ts:
        n = unit(sub(n, mul(t, dot(n, t))))
        ns.append(n)
    return ts, ns


def tube(path, radius, sides=6, spec=0.7, rgb=None, closed=False, caps=(False, False)):
    """A tube along the path (a list of points) with a `sides`-sided section; radius is a number or one per point.
    The facets are body facets unless rgb is given. Open ends can be capped."""
    k = len(path)
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * k
    ts, ns = frames(path, closed)
    rings = []
    for p, t, n, r in zip(path, ts, ns, rs):
        b = cross(t, n)
        ring = []
        for j in range(sides):
            a = 2 * math.pi * (j - 0.5) / sides  # facet 0 faces along n (+z where it can)
            ring.append(add(p, add(mul(n, r * math.cos(a)), mul(b, r * math.sin(a)))))
        rings.append(ring)
    last = k if closed else k - 1
    for i in range(last):
        i2 = (i + 1) % k
        mid = mul(add(path[i], path[i2]), 0.5)
        for j in range(sides):
            j2 = (j + 1) % sides
            face([rings[i][j], rings[i][j2], rings[i2][j2], rings[i2][j]], rgb, spec, mid)
    if not closed:
        if caps[0]:
            face(rings[0], rgb, spec, out=mul(ts[0], -1.0))
        if caps[1]:
            face(rings[-1], rgb, spec, out=ts[-1])


def arc(cx, cy, rx, ry, a0, a1, n, z):
    """n + 1 points on an ellipse in the plane z, from angle a0 to a1 (degrees)."""
    return [(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n)), z) for i in range(n + 1)]


def cylinder_y(cx, cz, y0, y1, r, n, rgb, spec, top=True, bottom=False):
    """An upright cylinder (n sides) from y0 to y1, closed at the top (and the bottom if asked)."""
    tube([(cx, y0, cz), (cx, y1, cz)], r, n, spec, rgb, caps=(bottom, top))


# --- the bell: a surface of revolution about x = 0, z = 0 (radius against height), traced from the YBH-301 photo -----
BELL = [(25.6, 4.25), (25.2, 3.95), (24.5, 3.45), (23.4, 2.9), (22.0, 2.22), (20.5, 1.72), (18.6, 1.32),
        (16.2, 1.0)]
NB = 16
BELL_IN = 0.14  # the wall's thickness seen at the rim
Y_THROAT = 20.5  # the inside is drawn down to here, then closed with a dark throat


def bell_ring(y, r):
    return [(r * math.cos(math.pi / 2 + 2 * math.pi * (j - 0.5) / NB), y,
             r * math.sin(math.pi / 2 + 2 * math.pi * (j - 0.5) / NB)) for j in range(NB)]


outer = [bell_ring(y, r) for y, r in BELL]
for i in range(len(BELL) - 1):
    ym = (BELL[i][0] + BELL[i + 1][0]) / 2
    for j in range(NB):
        j2 = (j + 1) % NB
        face([outer[i][j], outer[i][j2], outer[i + 1][j2], outer[i + 1][j]], None, 0.6, (0.0, ym, 0.0))
inner_prof = [(y, r - BELL_IN) for y, r in BELL if y >= Y_THROAT]
inner = [bell_ring(y, r) for y, r in inner_prof]
for i in range(len(inner_prof) - 1):
    for j in range(NB):
        j2 = (j + 1) % NB
        quad = [inner[i][j], inner[i][j2], inner[i + 1][j2], inner[i + 1][j]]
        c = centroid(quad)
        away = add(c, mul(unit((c[0], 0.0, c[2])), 1.0))  # a point outside the wall: the normal looks at the axis
        face(quad, ROSE if i <= 2 else ROSE_DEEP, 0.5, away)
# the rolled rim: a flat lip from the inside edge out past the outer surface, and its outer edge turned down
lip_top = bell_ring(BELL[0][0], BELL[0][1] + 0.22)
lip_bot = bell_ring(BELL[0][0] - 0.24, BELL[0][1] + 0.16)
for j in range(NB):
    j2 = (j + 1) % NB
    face([inner[0][j], inner[0][j2], lip_top[j2], lip_top[j]], LIP, 0.6, out=(0.0, 1.0, 0.0))
    face([lip_top[j], lip_top[j2], lip_bot[j2], lip_bot[j]], LIP, 0.6, (0.0, BELL[0][0] - 0.1, 0.0))
face(inner[-1], THROAT, 0.0, out=(0.0, 1.0, 0.0), emit=True)
# the reflection streak: a narrow strip down the front of the flare and the throat, just off the surface (the flare faces
# away from the renderer's light, so without it the wine bell is only its rim at a small radius)
G_AZ = math.radians(100.0)  # its azimuth: the front as the camera sees it at VIEW_YAW, a little towards the light
G_W = 0.3  # its half-width, inches
for (ya, ra), (yb, rb) in zip(BELL, BELL[1:]):
    pts = []
    for y, r, s in ((ya, ra, -1), (ya, ra, 1), (yb, rb, 1), (yb, rb, -1)):
        a = G_AZ + s * G_W / r
        pts.append(((r + 0.04) * math.cos(a), y, (r + 0.04) * math.sin(a)))
    face(pts, GLEAM, 0.0, (0.0, (ya + yb) / 2, 0.0), emit=True)

# --- the bell's throat and the bottom bow: down the bell's axis, round under the horn, up its outer side, over the top
# into the third valve (the outline of the YBH-301's bottom bow, widened from 7.4 to 8.1 inches with the valves) ----
X_OUT = -8.1  # the outer side of the wrap
BOW = arc(X_OUT / 2, 3.9, -X_OUT / 2, 3.1, 0.0, -180.0, 8, 0.0)
MAIN = [(0.0, 16.4, 0.0), (0.0, 12.0, 0.0), (0.0, 7.5, 0.0)] + BOW + [(X_OUT, 9.5, 0.0), (X_OUT, 14.9, 0.0)]
MAIN += arc(X_OUT + 0.9, 14.9, 0.9, 0.9, 180.0, 90.0, 3, 0.0)[1:] + [(-6.8, 15.8, 0.0)]
r_main = []
for i, p in enumerate(MAIN):
    if i <= 3:
        r_main.append(0.98 - 0.04 * i)
    elif i <= 3 + 8:
        r_main.append(0.86 - 0.3 * (i - 3) / 8)
    else:
        r_main.append(0.54)
tube(MAIN, r_main, 8, 0.75)
# the bell's joint: a band round the throat
tube([(0.0, 8.0, 0.0), (0.0, 8.7, 0.0)], 0.98, 8, 0.7, caps=(True, True))

# --- the valve block: three casings in a row (valve 1 by the bell), silver top caps, pearl buttons on short stems,
# silver bottom caps ---------------------------------------------------------------------------------------------------
VALVES = [-2.1, -4.4, -6.7]  # x of valves 1, 2, 3
Y_CAS0, Y_CAS1 = 12.7, 17.1
R_CAS = 0.58
for x in VALVES:
    tube([(x, Y_CAS0, 0.0), (x, Y_CAS1, 0.0)], R_CAS, 8, 0.7)
    # the bottom cap
    cylinder_y(x, 0.0, Y_CAS0 - 0.4, Y_CAS0 + 0.02, 0.62, 8, SILVER_DIM, 0.9, top=False, bottom=True)
    # the top cap: a wide silver disc, a little bigger than life
    cylinder_y(x, 0.0, Y_CAS1 - 0.02, Y_CAS1 + 0.6, 0.86, 12, SILVER, 0.95)
    # the stem and the pearl finger button
    cylinder_y(x, 0.0, Y_CAS1 + 0.6, Y_CAS1 + 1.3, 0.15, 4, SILVER_DIM, 0.8, top=False)
    cylinder_y(x, 0.0, Y_CAS1 + 1.3, Y_CAS1 + 1.7, 0.58, 10, PEARL, 0.5)
# the tube from the valve block's top into the bell's side
tube([(-2.1, 16.3, 0.0), (-1.4, 16.3, 0.0), (-0.6, 16.4, 0.0)], 0.4, 6, 0.7)


# --- the valve slides: U-shaped slides hanging in front of the casings, silver ferrules where they slide ---------------
def slide(xa, xb, y_top, y_bot, z, r, ferrule_y=None):
    """A U-slide: two legs down from y_top, joined by a half-round bow whose bottom is at y_bot; silver ferrules on
    the legs at ferrule_y."""
    rb = (xb - xa) / 2
    cx, cy = (xa + xb) / 2, y_bot + rb
    path = [(xa, y_top, z), (xa, cy, z)] + arc(cx, cy, rb, rb, 180.0, 360.0, 4, z)[1:-1] + [(xb, cy, z), (xb, y_top, z)]
    tube(path, r, 6, 0.75, caps=(True, True))
    for x in ((xa, xb) if ferrule_y is not None else ()):
        tube([(x, ferrule_y, z), (x, ferrule_y + 0.38, z)], r + 0.09, 6, 0.95, SILVER, caps=(True, True))


Z_SLIDE = 0.62
slide(-2.85, -1.4, 14.2, 9.2, Z_SLIDE, 0.36, 10.9)  # first valve slide, beside the bell
slide(-4.9, -3.9, 13.6, 10.9, Z_SLIDE, 0.34)  # second valve slide, the short one
slide(-7.35, -6.05, 14.2, 4.8, Z_SLIDE, 0.36, 8.6)  # third valve slide, the long one down the outer side

# --- the main tuning slide: the tight oval in the middle of the wrap, behind the slides -------------------------------
Z_OVAL = -0.85
OX0, OX1, OY0, OY1 = -5.2, -2.3, 4.1, 9.9  # its legs and the centres of its bottom and top bows
OR = (OX1 - OX0) / 2
OVAL = (arc((OX0 + OX1) / 2, OY1, OR, OR, 0.0, 180.0, 5, Z_OVAL)
        + arc((OX0 + OX1) / 2, OY0, OR, OR, 180.0, 360.0, 5, Z_OVAL))  # a closed loop: the legs join the bows
tube(OVAL, 0.42, 6, 0.75, closed=True)
for x in (OX0, OX1):
    tube([(x, 5.4, Z_OVAL), (x, 5.8, Z_OVAL)], 0.51, 6, 0.95, SILVER, caps=(True, True))

# --- the lead pipe: from valve 1 across the front of the bell to the receiver, then the mouthpiece -------------------
LEAD = [(-2.1, 14.3, 0.1), (-1.55, 14.5, 0.55), (-1.05, 15.3, 1.05), (-0.55, 16.4, 1.45), (0.3, 17.2, 1.65),
        (1.6, 17.55, 1.75), (3.6, 17.7, 1.9)]
tube(LEAD, [0.37, 0.36, 0.35, 0.33, 0.31, 0.29, 0.28], 6, 0.75)
MP = unit((1.0, 0.04, 0.2))  # the mouthpiece's axis
p0 = LEAD[-1]


def along(d):
    return add(p0, mul(MP, d))


tube([along(-0.1), along(0.45)], 0.36, 8, 0.95, SILVER_DIM, caps=(True, True))  # the receiver
tube([along(0.45), along(1.3), along(1.95), along(2.35), along(2.45)], [0.2, 0.26, 0.5, 0.64, 0.64], 8, 0.95,
     SILVER)  # shank, cup and rim
ts_, ns_ = frames([along(2.35), along(2.45)])
n_, b_ = ns_[-1], cross(ts_[-1], ns_[-1])


def mp_pt(rr, a):
    return add(along(2.45), add(mul(n_, rr * math.cos(a)), mul(b_, rr * math.sin(a))))


face([mp_pt(0.5, 2 * math.pi * (j - 0.5) / 8) for j in range(8)], THROAT, 0.0, out=MP, emit=True)  # the cup
for j in range(8):  # the cup's rim, a silver annulus
    a0, a1 = 2 * math.pi * (j - 0.5) / 8, 2 * math.pi * (j + 0.5) / 8
    face([mp_pt(0.5, a0), mp_pt(0.66, a0), mp_pt(0.66, a1), mp_pt(0.5, a1)], SILVER, 0.95, out=MP)

# --- the water key: a silver lever on the bottom bow's lower outer side, a cork pad -----------------------------------
WK = (-6.9, 1.8, 0.62)
lever_dir = unit((-0.55, 0.83, 0.0))
lev = [add(WK, mul(lever_dir, -0.7)), add(WK, mul(lever_dir, 0.9))]
tube(lev, 0.12, 4, 0.9, SILVER, caps=(True, True))
tube([add(WK, (0.0, 0.0, -0.15)), add(WK, (0.0, 0.0, 0.18))], 0.3, 6, 0.9, SILVER, caps=(False, True))
tube([add(lev[1], (0.0, 0.0, -0.2)), add(lev[1], (0.0, 0.0, 0.05))], 0.16, 4, 0.3, CORK, caps=(False, True))


# --- pose, colour the body, centre, scale, write -----------------------------------------------------------------------
def rot(p):
    a = math.radians(LEAN_Z)
    x, y, z = p[0] * math.cos(a) - p[1] * math.sin(a), p[0] * math.sin(a) + p[1] * math.cos(a), p[2]
    e = math.radians(TIP_X)  # about x: the top (+y) turns towards the camera (+z)
    y, z = y * math.cos(e) - z * math.sin(e), y * math.sin(e) + z * math.cos(e)
    b = math.radians(TURN_Y)
    return (x * math.cos(b) + z * math.sin(b), y, -x * math.sin(b) + z * math.cos(b))


for f in faces:
    f["P"] = [list(rot(p)) for p in f["P"]]
    f["n"] = list(rot(f["n"]))

# the camera's direction in the model's frame at the roster view yaw (the sprite camera looks down 16 degrees)
yv, ev = math.radians(VIEW_YAW), math.radians(16.0)
VIEW = (-math.sin(yv) * math.cos(ev), math.sin(ev), math.cos(yv) * math.cos(ev))
for f in faces:
    if f["rgb"] is None:
        f["rgb"] = WINE if dot(f["n"], VIEW) > EDGE else WINE_DARK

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
    "about": "BARITONE HORN: a low-poly British-style three-valve baritone horn in band-jacket wine with silver valve "
             "caps and pearl finger buttons, upright, bell up, built by studio/scripts/models/baritone_horn_model.py, "
             "centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "BARITONE HORN",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Built for a roster view yaw of 20.",
    "source": {"module": "studio/scripts/models/baritone_horn_model.py",
               "note": "generated by studio/scripts/models/baritone_horn_model.py from the photo references in "
                       "studio/reference/models/baritone_horn/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BARITONE HORN.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BARITONE HORN.json:", len(out_faces), "faces")
