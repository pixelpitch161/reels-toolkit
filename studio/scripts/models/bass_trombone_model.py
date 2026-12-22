"""Builds the BASS TROMBONE low-poly model and writes studio/crates/bf-content/data/models/BASS TROMBONE.json.

Made from the photo references in studio/reference/models/bass_trombone/ (see NOTES.md there): a modern B flat bass
trombone with two rotary valves (F and D), a 9.5 inch bell. The main photo (Yamaha_YBL-822G_bass_trombone.jpg, 1280
x 405) shows it from the side its valve caps face: the U of the tuning slide at the back (left), the bell pipe along
the top to the big bell in the middle, the slide along the bottom with the mouthpiece on its upper tube and the
slide's bow at the far end (right). The model is built in that photo's pixels: x runs to the right (the tuning bend's
back at x = 0, the bell's rim at x = 718), the photo's y runs down, and z points towards the camera. The code turns
the photo's y into y up.

The parts, back to front: the tuning slide's U bend with a nickel brace and a heavy counterweight on it; inside the
bend the two valves' extra loops (F and D), filling it; the two rotary valves side by side in the neck pipe along the
bottom, each a fat casing with a dark cap and a bright ring facing the camera; the neck pipe running on into the
slide's lower tube; the hand brace from the bell pipe down to the slide; the bell pipe along the top, flaring into the
big rose-brass bell; the nickel slide behind the bell section (its plane further from the camera), with the silver
mouthpiece on its upper tube, two braces and the bow with its rubber bumper at the far end.

Drawn for a sprite only about 55 pixels across, inside a near-white ball, so everything is fat and short:

- the bell section's tubing about 2.7 times life thickness, the slide's tubes about 3.5 times, the valves' casings
  and caps about 2 times, the bend and the slide's two tubes set further apart than life;
- the bell 1.7 times life across (its pipe kept a tube), so it reads much bigger than TROMBONE's;
- the slide shortened (closed, first position) to about 0.77 of the bell section's length (life is 1.25), so the
  horn is not a needle;
- posed in three-quarter view: turned 30 degrees so the bell's mouth opens towards the camera (YAW), leaned 38
  degrees so the bell and the slide point up to the right (LEAN), and centred on the smallest sphere round it, so
  the outline fills as much of the ball as it can (about 0.3 of the sprite's circle; TROMBONE's fills 0.06).

Colours: rose brass for the bell (darker inside, a dark unshaded throat, an unshaded gleam down the flare where it
faces the camera), warm yellow brass for the tubing, cool nickel silver for the slide, the braces and the
counterweight, dark valve caps with a bright ring. After posing, every face on the side away from the renderer's
light gets the much darker shade of its colour (a dark stripe down each tube), and faces that face the light square
on a lighter one, so the horn stands out against the pale ball.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).

Standard library only. Run: python studio/scripts/models/bass_trombone_model.py [output.json]
"""

import json
import math
import os
import re
import sys

# the colours: lit, plain and the dark stripe (away from the light) of each material
MATS = {
    "bell": ((244.0, 168.0, 96.0), (226.0, 142.0, 70.0), (166.0, 90.0, 42.0)),  # rose brass
    "bell_in": ((208.0, 128.0, 70.0), (178.0, 102.0, 54.0), (118.0, 62.0, 30.0)),  # the inside, darker than the outside
    "rim": ((250.0, 200.0, 130.0), (236.0, 170.0, 96.0), (150.0, 90.0, 44.0)),  # the bell's rolled rim
    "brass": ((242.0, 196.0, 104.0), (226.0, 170.0, 74.0), (132.0, 88.0, 30.0)),  # yellow brass tubing
    "nickel": ((228.0, 234.0, 236.0), (206.0, 212.0, 214.0), (112.0, 122.0, 130.0)),  # the slide and braces
    "silver": ((240.0, 242.0, 248.0), (222.0, 224.0, 232.0), (120.0, 124.0, 136.0)),  # mouthpiece, cap rings
    "cap": ((70.0, 66.0, 74.0), (52.0, 48.0, 56.0), (34.0, 30.0, 38.0)),  # the dark valve caps
    "weight": ((236.0, 240.0, 242.0), (204.0, 210.0, 214.0), (104.0, 112.0, 120.0)),  # the nickel counterweight
    "rubber": ((50.0, 44.0, 44.0), (40.0, 36.0, 36.0), (28.0, 24.0, 24.0)),  # the bumper on the slide's bow
}
THROAT = (30.0, 16.0, 8.0)  # the bell's throat and the mouthpiece's cup, seen into (unshaded, as the brass models')
SPEC = {"bell": 0.9, "bell_in": 0.5, "rim": 0.9, "brass": 0.85, "nickel": 0.95, "silver": 0.95, "cap": 0.6,
        "weight": 0.8, "rubber": 0.0}

YAW = -30.0  # degrees about y: the bell's mouth (+x) turned towards the camera
LEAN = 38.0  # degrees about z: the front (+x) raised, the bell and the slide up to the right
TIP = 0.0  # degrees about x: the top tipped a little towards the camera
LIGHT = (0.36, 0.8, 0.48)  # the sprite renderer's light (bf-picture sprite.rs), for the baked shades
# faces whose posed normal is further than this (cosine) from the light take the dark stripe; the bell's flare faces
# away from the light where the camera sees it, so only its far side is dark
DARK_BELOW = {"bell": -0.45}
LIT_ABOVE = 0.82  # and those nearer than this the lit shade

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


def P(x, y, z=0.0):
    """A point given in the photo's pixels (y down) as the model's (y up)."""
    return (float(x), float(-y), float(z))


def face(pts, mat, inside=None, out=None, two=False, emit=None):
    """A flat face of material `mat` (or an unshaded colour `emit`); its normal points away from `inside` (a point
    inside the solid) or along `out`. Degenerate faces are dropped."""
    c = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))
    if math.sqrt(c[0] ** 2 + c[1] ** 2 + c[2] ** 2) < 1e-9:
        return
    n = unit(c)
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": list(pts), "mat": mat, "n": n, "two": two, "emit": emit})


# --- tubes --------------------------------------------------------------------------------------------------------
def tube(path, radius, mat="brass", sides=8, closed=False, caps=(False, False), ref=(0.0, 0.0, 1.0)):
    """A tube along the path with a `sides`-sided section (the section carried along without twisting); radius is a
    number or one per point. Open ends can be capped."""
    k = len(path)
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * k
    ts = []
    for i in range(k):
        if closed:
            a, b = path[i - 1], path[(i + 1) % k]
        else:
            a, b = path[max(i - 1, 0)], path[min(i + 1, k - 1)]
        ts.append(unit(sub(b, a)))
    if abs(dot(ref, ts[0])) > 0.9:
        ref = (0.0, 1.0, 0.0)
    n = unit(sub(ref, mul(ts[0], dot(ref, ts[0]))))
    rings = []
    for p, t, r in zip(path, ts, rs):
        n = unit(sub(n, mul(t, dot(n, t))))
        b = cross(t, n)
        rings.append([add(p, add(mul(n, r * math.cos(a)), mul(b, r * math.sin(a))))
                      for a in (2 * math.pi * (j + 0.5) / sides for j in range(sides))])
    last = k if closed else k - 1
    for i in range(last):
        i2 = (i + 1) % k
        mid = mul(add(path[i], path[i2]), 0.5)
        for j in range(sides):
            j2 = (j + 1) % sides
            face([rings[i][j], rings[i][j2], rings[i2][j2], rings[i2][j]], mat, mid)
    if not closed:
        if caps[0]:
            face(rings[0], mat, out=mul(ts[0], -1.0))
        if caps[1]:
            face(rings[-1], mat, out=ts[-1])


def arc(cx, cy, rx, ry, a0, a1, n, z):
    """n + 1 points (photo px) on an ellipse in the plane z, from angle a0 to a1 (degrees; 90 is down the photo)."""
    return [P(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
              cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n)), z) for i in range(n + 1)]


def disc(c, r, normal, mat, sides=12, emit=None, two=False):
    """A flat round face of radius r centred on c, facing `normal`."""
    t = unit(normal)
    u = unit(cross(t, (0.0, 1.0, 0.0) if abs(t[1]) < 0.9 else (1.0, 0.0, 0.0)))
    v = cross(t, u)
    pts = [add(c, add(mul(u, r * math.cos(a)), mul(v, r * math.sin(a))))
           for a in (2 * math.pi * j / sides for j in range(sides))]
    face(pts, mat, out=t, emit=emit, two=two)
    return pts


def ring(c, r0, r1, normal, mat, sides=12):
    """A flat annulus between radii r0 and r1, centred on c, facing `normal`."""
    t = unit(normal)
    u = unit(cross(t, (0.0, 1.0, 0.0) if abs(t[1]) < 0.9 else (1.0, 0.0, 0.0)))
    v = cross(t, u)
    for j in range(sides):
        a, b = 2 * math.pi * j / sides, 2 * math.pi * (j + 1) / sides
        pts = [add(c, add(mul(u, r * math.cos(x)), mul(v, r * math.sin(x)))) for r, x in
               ((r0, a), (r1, a), (r1, b), (r0, b))]
        face(pts, mat, out=t)


# --- the layout (photo px, y down) --------------------------------------------------------------------------------
Y_B = 112.0  # the bell's axis and the bell pipe
Y_N = 346.0  # the neck pipe along the bottom of the bell section, through the valves
X_BEND = 112.0  # the tuning bend's centre; its back is at x = X_BEND - R_BEND
R_BEND = (Y_N - Y_B) / 2
R_TUBE = 29.0  # the bell section's tubing (life about 10 px: 2.6 times)
R_LOOP = 23.0  # the valves' loops
Z_S = -78.0  # the slide's plane, behind the bell section
Y_SU = 214.0  # the slide's upper tube (the mouthpiece's)
Y_SL = 368.0  # its lower tube (the neck pipe's)
X_REC = 384.0  # the slide's receiver end (the mouthpiece's end)
X_SL = 860.0  # where the slide's straight tubes end and its bow starts
VALVES = (204.0, 296.0)  # the two rotary valves' x, on the neck pipe
R_CASE = 42.0  # their casings' radius (life about 20)

# --- the bell: a surface of revolution about the axis y = Y_B, z = 0 (radius against x) -----------------------------
BELL = [(718.0, 212.0), (713.0, 200.0), (703.0, 172.0), (690.0, 142.0), (674.0, 113.0), (652.0, 89.0),
        (622.0, 66.0), (584.0, 54.0), (530.0, 45.0), (460.0, 38.0), (380.0, 34.0), (300.0, 31.0)]
NB = 18
WALL = 4.0
X_THROAT = 640.0  # the inside is drawn down to here, then closed with the dark throat
X_GLEAM = 584.0  # the flare from here to the rim carries the gleam
GLEAM = (236.0, 158.0, 92.0)  # a streak of lit rose brass down the flare where it faces the camera (unshaded, as
# TUBA's and BARITONE HORN's glints: the flare faces away from the renderer's light, so without it the bell is brown)
VIEW = (0.0, math.sin(math.radians(16.0)), math.cos(math.radians(16.0)))  # towards the sprite camera


def bell_ring(x, r):
    return [(x, -Y_B + r * math.sin(a), r * math.cos(a))
            for a in (math.pi / 2 + 2 * math.pi * (j + 0.5) / NB for j in range(NB))]


outer = [bell_ring(x, r) for x, r in BELL]
for i in range(len(BELL) - 1):
    xm = (BELL[i][0] + BELL[i + 1][0]) / 2
    for j in range(NB):
        j2 = (j + 1) % NB
        face([outer[i][j], outer[i][j2], outer[i + 1][j2], outer[i + 1][j]], "bell", (xm, -Y_B, 0.0))
        if BELL[i][0] >= X_GLEAM:
            faces[-1]["row"] = i  # the flare: a gleam may run down it
inner_prof = [(x, r - WALL) for x, r in BELL if x >= X_THROAT]
inner = [bell_ring(x, r) for x, r in inner_prof]
for i in range(len(inner_prof) - 1):
    for j in range(NB):
        j2 = (j + 1) % NB
        quad = [inner[i][j], inner[i][j2], inner[i + 1][j2], inner[i + 1][j]]
        c = centroid(quad)
        away = add(c, unit((0.0, c[1] + Y_B, c[2])))  # a point outside the wall: the normal looks in
        face(quad, "bell_in", away)
face(inner[-1], None, out=(1.0, 0.0, 0.0), emit=THROAT)
# the rolled rim: a bright lip from the inside edge out past the outer surface
lip = bell_ring(BELL[0][0] + 2.0, BELL[0][1] + 7.0)
lip_back = bell_ring(BELL[0][0] - 7.0, BELL[0][1] + 6.0)
for j in range(NB):
    j2 = (j + 1) % NB
    face([inner[0][j], inner[0][j2], lip[j2], lip[j]], "rim", out=(1.0, 0.0, 0.0))
    face([lip[j], lip[j2], lip_back[j2], lip_back[j]], "rim", (BELL[0][0] - 3.0, -Y_B, 0.0))

# --- the bell section's tubing: the bell pipe back to the tuning bend, round it, the neck pipe forward through the two
# valves and on, turning back into the slide's plane, into the slide's lower tube ---------------------------------
BEND = arc(X_BEND, Y_B + R_BEND, R_BEND, R_BEND, 270.0, 90.0, 10, 0.0)  # top, round the back, to the bottom
NECK_END = [P(360.0, Y_N, 0.0), P(392.0, Y_N + 3.0, -22.0), P(420.0, Y_SL, Z_S + 18.0), P(446.0, Y_SL, Z_S)]
SECTION = [P(300.0, Y_B), P(200.0, Y_B)] + BEND + [P(200.0, Y_N)] + NECK_END
tube(SECTION, [31.0, 29.0] + [R_TUBE] * (len(BEND) + 1) + [R_TUBE, R_TUBE, R_TUBE * 0.95, R_TUBE * 0.95], "brass")
# ferrules: nickel bands where the tuning slide's legs meet the section
for x, y in ((206.0, Y_B), (150.0, Y_N)):
    tube([P(x - 14.0, y), P(x + 14.0, y)], (31.0 if y == Y_B else R_TUBE) + 4.0, "nickel", caps=(True, True))
# the tuning slide's brace with the heavy counterweight clamped on it
tube([P(150.0, Y_B + 24.0, 0.0), P(150.0, Y_N - 22.0, 0.0)], 9.0, "nickel", 6, caps=(True, True))
tube([P(150.0, Y_B + 58.0, 10.0), P(150.0, Y_N - 56.0, 10.0)], 40.0, "weight", 10, caps=(True, True))
for y in (Y_B + 58.0, Y_N - 56.0):  # its brass end rings
    tube([P(150.0, y - 6.0, 10.0), P(150.0, y + 6.0, 10.0)], 43.0, "brass", 10, caps=(True, True))

# --- the valves' extra loops (F and D), filling the bend: two stadiums one inside the other, behind the brace -------
def stadium(x0, x1, y0, y1, z, r, mat="brass"):
    ry = (y1 - y0) / 2
    cy = y0 + ry
    right = arc(x1 - ry, cy, ry, ry, -90.0, 90.0, 6, z)
    left = arc(x0 + ry, cy, ry, ry, 90.0, 270.0, 6, z)
    tube(right + left, r, mat, 8, closed=True)


stadium(48.0, 338.0, 172.0, 296.0, -34.0, R_LOOP)  # the F loop, big
stadium(170.0, 330.0, 196.0, 268.0, -12.0, R_LOOP * 0.9)  # the D loop, smaller, nearer the camera
# the knuckles: from each valve's top up into the loops
for x in VALVES:
    tube([P(x + 10.0, Y_N - 30.0, 6.0), P(x + 24.0, 268.0, -10.0)], R_LOOP * 0.85, "brass", 8)

# --- the two rotary valves: casings along z on the neck pipe, a bright ring and a dark cap with a silver boss -------
for x in VALVES:
    tube([P(x, Y_N, -40.0), P(x, Y_N, 30.0)], R_CASE, "brass", 12, caps=(True, False))
    tube([P(x, Y_N, 30.0), P(x, Y_N, 38.0)], R_CASE + 4.0, "silver", 12, caps=(False, False))
    ring(P(x, Y_N, 38.0), R_CASE - 6.0, R_CASE + 4.0, (0.0, 0.0, 1.0), "silver", 12)
    disc(P(x, Y_N, 41.0), R_CASE - 6.0, (0.0, 0.0, 1.0), "cap", 12)
    tube([P(x, Y_N, 41.0), P(x, Y_N, 49.0)], 10.0, "silver", 6, caps=(False, True))
# the levers: a nickel paddle under the valves for the left thumb
tube([P(VALVES[0] - 30.0, Y_N + 56.0, 34.0), P(VALVES[1] + 30.0, Y_N + 56.0, 34.0)], 8.0, "nickel", 6,
     caps=(True, True))
tube([P(VALVES[1] + 30.0, Y_N + 56.0, 34.0), P(VALVES[1] + 52.0, Y_N + 20.0, 34.0)], 8.0, "nickel", 6,
     caps=(False, True))

# --- the hand brace: from the bell pipe down to the slide's upper tube ---------------------------------------------
tube([P(352.0, Y_B + 26.0, -6.0), P(362.0, Y_SU - 14.0, Z_S + 10.0)], 9.0, "nickel", 6, caps=(True, True))

# --- the slide: behind the bell section, two nickel tubes (inner then the fatter outer slide), its bow and bumper,
# two braces, the mouthpiece on the upper tube -------------------------------------------------------------------
X_OUT = 476.0  # where the outer slide starts
for y in (Y_SU, Y_SL):
    tube([P(X_REC if y == Y_SU else 446.0, y, Z_S), P(X_OUT, y, Z_S)], 24.0, "nickel", 8, caps=(y == Y_SU, False))
    tube([P(X_OUT, y, Z_S), P(X_SL, y, Z_S)], 30.0, "nickel", 8, caps=(True, False))
    tube([P(X_OUT - 6.0, y, Z_S), P(X_OUT + 10.0, y, Z_S)], 34.0, "silver", 8, caps=(True, True))  # the lip
R_BOW = (Y_SL - Y_SU) / 2
tube(arc(X_SL, Y_SU + R_BOW, R_BOW, R_BOW, -90.0, 90.0, 8, Z_S), 30.0, "nickel", 8)
tube([P(X_SL + R_BOW + 18.0, Y_SU + R_BOW, Z_S), P(X_SL + R_BOW + 36.0, Y_SU + R_BOW, Z_S)], 15.0, "rubber", 6,
     caps=(False, True))
for x in (430.0, 560.0):  # the inner slide's brace (the grip) and the outer slide's
    tube([P(x, Y_SU, Z_S), P(x, Y_SL, Z_S)], 10.0 if x < 500 else 8.0, "nickel", 6)
# the mouthpiece: shank, cup and rim pointing back along the upper tube, the cup's dark hollow facing back
MP = [(X_REC, 16.0), (350.0, 13.0), (326.0, 17.0), (306.0, 27.0), (298.0, 29.0)]
tube([P(x, Y_SU, Z_S) for x, _ in MP], [r for _, r in MP], "silver", 10, caps=(False, False))
disc(P(298.0, Y_SU, Z_S), 22.0, (-1.0, 0.0, 0.0), None, 10, emit=THROAT)
ring(P(298.0, Y_SU, Z_S), 22.0, 29.0, (-1.0, 0.0, 0.0), "silver", 10)


# --- pose, shade, centre, scale, write -----------------------------------------------------------------------------
def rot_y(p, a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return (p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c)


def rot_z(p, a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2])


def rot_x(p, a):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return (p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c)


def pose(p):
    return rot_x(rot_z(rot_y(p, YAW), LEAN), TIP)


light = unit(LIGHT)
out_faces = []
pts = []
for f in faces:
    f["P"] = [pose(p) for p in f["P"]]
    f["n"] = pose(f["n"])
    pts += f["P"]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
# the centre of the smallest sphere round the points (Badoiu and Clarkson's steps from the bounding box's centre), so
# the horn fills as much of the unit sphere as it can
for step in range(1, 400):
    far = max(pts, key=lambda p: sum((p[i] - mid[i]) ** 2 for i in range(3)))
    mid = [mid[i] + (far[i] - mid[i]) / (step + 1) for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)
rows = {}
for f in faces:
    if "row" in f:
        rows.setdefault(f["row"], []).append(f)
for row in rows.values():  # the gleam: in each ring of the flare, the two facets that face the camera most
    for f in sorted(row, key=lambda g: -dot(g["n"], VIEW))[:2]:
        f["emit"] = GLEAM
for f in faces:
    if f["emit"] is not None:
        rgb, spec, emit = f["emit"], 0.0, True
    else:
        d = dot(f["n"], light)
        lit, plain, dark = MATS[f["mat"]]
        rgb = dark if d < DARK_BELOW.get(f["mat"], -0.12) else (lit if d > LIT_ABOVE else plain)
        spec, emit = SPEC[f["mat"]], False
    out_faces.append({"P": [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]], "emit": emit, "gid": 2,
                      "n": list(f["n"]), "rgb": [float(c) for c in rgb], "spec": spec, "two": f["two"]})

doc = {
    "about": "BASS TROMBONE: a low-poly B flat bass trombone with two rotary valves (F and D), a big rose-brass bell, "
             "yellow-brass tubing, a nickel-silver slide and dark valve caps, in three-quarter view with the bell's "
             "mouth turned towards the camera and the horn leaned up to the right, built by "
             "studio/scripts/models/bass_trombone_model.py, centred on the smallest sphere round it and scaled to "
             "fit a unit sphere",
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
    "name": "BASS TROMBONE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Built for the roster view (yaw 0, swing 16).",
    "source": {"module": "studio/scripts/models/bass_trombone_model.py",
               "note": "generated by studio/scripts/models/bass_trombone_model.py from the photo references in "
                       "studio/reference/models/bass_trombone/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, "..", "..", "crates", "bf-content", "data", "models",
                                                         "BASS TROMBONE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BASS TROMBONE.json:", len(out_faces), "faces")
