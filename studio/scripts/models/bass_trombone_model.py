"""Builds the BASS TROMBONE low-poly model and writes studio/crates/bf-content/data/models/BASS TROMBONE.json.

Made from the photo references in studio/reference/models/bass_trombone/ (see NOTES.md there): a modern B flat bass
trombone with two rotary valves (F and D), a 9.5 inch bell. The main photo (Yamaha_YBL-822G_bass_trombone.jpg, 1280
x 405) shows it from the side its valve caps face: the U of the tuning slide at the back (left), the bell pipe along
the top to the big bell in the middle, the slide along the bottom with the mouthpiece on its upper tube and the
slide's bow at the far end (right). The model is built in that photo's pixels: x runs to the right (the tuning bend's
back at x = 0, the bell's rim at x = 718), the photo's y runs down, and z points towards the camera. The code turns
the photo's y into y up.

The parts, back to front: the tuning slide's U bend with a heavy nickel counterweight round its upper leg; inside
the bend the two valves' extra loops, the big F loop behind and the D loop in front, filling it; the two rotary valves
side by side in the neck pipe along the bottom, each a fat casing with a dark cap and a bright ring facing the camera;
the neck pipe swinging back from the valves into the slide's lower tube; the hand brace from the bell pipe across to
the slide; the bell pipe along the top, flaring into the big rose-brass bell; the nickel slide well behind the bell
section (its plane far enough back that the bell's rim clears it), with the silver mouthpiece on its upper tube, two
braces and the bow with its rubber bumper at the far end.

No part passes through another except where the two are joined: every part is registered by name (PARTS) and
check_clear() stops the build if two parts that are not joined (JOINED) come closer than GAP.

Drawn for a sprite only about 55 pixels across, inside a near-white ball, so everything is fat and short:

- the bell section's tubing about 2.7 times life thickness, the slide's tubes about 3.5 times, the valves' casings
  and caps about 2 times, the bend and the slide's two tubes set further apart than life;
- the bell 1.7 times life across (its pipe kept a tube), so it reads much bigger than TROMBONE's;
- the slide shortened (closed, first position) to about 0.77 of the bell section's length (life is 1.25), so the
  horn is not a needle;
- posed in three-quarter view: turned 30 degrees so the bell's mouth opens towards the camera (YAW), leaned 38
  degrees so the bell and the slide point up to the right (LEAN), and centred on the smallest sphere round it, so
  the outline fills as much of the ball as it can (about 0.27 of the sprite's circle; TROMBONE's fills 0.06).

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
# the solid parts by name, for the clearance check: each a list of ("tube", path, radii) or ("cyl", p0, p1, radius)
# or ("bell", profile)
PARTS = {}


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
def tube(path, radius, mat="brass", sides=8, closed=False, caps=(False, False), ref=(0.0, 0.0, 1.0), part=None):
    """A tube along the path with a `sides`-sided section (the section carried along without twisting); radius is a
    number or one per point. Open ends can be capped. `part` names it for the clearance check (see PARTS)."""
    k = len(path)
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * k
    if part is not None:
        PARTS.setdefault(part, []).append(("tube", list(path) + ([path[0]] if closed else []),
                                           list(rs) + ([rs[0]] if closed else [])))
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
Z_S = -236.0  # the slide's plane, behind the bell section: far enough that the bell's rim clears its upper tube
Y_SU = 214.0  # the slide's upper tube (the mouthpiece's)
Y_SL = 368.0  # its lower tube (the neck pipe's)
X_REC = 384.0  # the slide's receiver end (the mouthpiece's end)
X_LOW = 452.0  # where the neck pipe joins the slide's lower tube
X_SL = 860.0  # where the slide's straight tubes end and its bow starts
VALVES = (200.0, 302.0)  # the two rotary valves' x, on the neck pipe
R_CASE = 42.0  # their casings' radius (life about 20)
Z_CASE = (-40.0, 30.0)  # their casings' back and front
Z_F = -42.0  # the F loop's plane, behind the valves' casings' middle
Z_D = 24.0  # the D loop's plane, in front of the bend's tubing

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
LIP = 7.0  # the rolled rim stands this far out from the bell's last radius
PARTS["bell"] = [("bell", [(BELL[0][0] + 2.0, BELL[0][1] + LIP)] + BELL)]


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
lip = bell_ring(BELL[0][0] + 2.0, BELL[0][1] + LIP)
lip_back = bell_ring(BELL[0][0] - 7.0, BELL[0][1] + LIP - 1.0)
for j in range(NB):
    j2 = (j + 1) % NB
    face([inner[0][j], inner[0][j2], lip[j2], lip[j]], "rim", out=(1.0, 0.0, 0.0))
    face([lip[j], lip[j2], lip_back[j2], lip_back[j]], "rim", (BELL[0][0] - 3.0, -Y_B, 0.0))

# --- the bell section's tubing: the bell pipe back to the tuning bend, round it, the neck pipe forward through the two
# valves and on, swinging back into the slide's plane and into the slide's lower tube ------------------------------
BEND = arc(X_BEND, Y_B + R_BEND, R_BEND, R_BEND, 270.0, 90.0, 10, 0.0)  # top, round the back, to the bottom
NECK_END = [P(350.0, Y_N, 0.0), P(380.0, Y_N + 4.0, -30.0), P(404.0, Y_N + 12.0, -100.0), P(424.0, Y_SL - 4.0, -176.0),
            P(X_LOW, Y_SL, Z_S)]
SECTION = [P(300.0, Y_B), P(200.0, Y_B)] + BEND + [P(200.0, Y_N)] + NECK_END
tube(SECTION, [31.0, 29.0] + [R_TUBE] * (len(BEND) + 1) + [R_TUBE] * 3 + [R_TUBE * 0.95] * 2, "brass",
     part="section")
# a nickel ferrule where the tuning slide's upper leg meets the bell pipe
tube([P(192.0, Y_B), P(220.0, Y_B)], 35.0, "nickel", caps=(True, True), part="section")
# the heavy counterweight: a fat nickel sleeve with brass end rings round the tuning slide's upper leg, by the bend
X_W = (124.0, 162.0)
tube([P(X_W[0], Y_B), P(X_W[1], Y_B)], 42.0, "weight", 10, caps=(True, True), part="section")
for x in X_W:
    tube([P(x - 5.0, Y_B), P(x + 5.0, Y_B)], 45.0, "brass", 10, caps=(True, True), part="section")


# --- the valves' extra loops (F and D), filling the bend: the big F loop behind, the D loop in front ---------------
def stadium(x0, x1, y0, y1, z, r, part, mat="brass"):
    ry = (y1 - y0) / 2
    cy = y0 + ry
    right = arc(x1 - ry, cy, ry, ry, -90.0, 90.0, 6, z)
    left = arc(x0 + ry, cy, ry, ry, 90.0, 270.0, 6, z)
    tube(right + left, r, mat, 8, closed=True, part=part)


stadium(60.0, 270.0, 184.0, 270.0, Z_F, R_LOOP, "F loop")  # the F loop, big, behind
stadium(110.0, 290.0, 194.0, 270.0, Z_D, R_LOOP * 0.85, "D loop")  # the D loop, smaller, in front
# the knuckles: from each valve's casing up into its loop
tube([P(VALVES[0], Y_N - 34.0, -30.0), P(VALVES[0], 270.0, Z_F)], R_LOOP * 0.85, "brass", 8, part="F knuckle")
tube([P(284.0, Y_N - 34.0, 12.0), P(284.0, 251.0, Z_D)], R_LOOP * 0.8, "brass", 8, part="D knuckle")

# --- the two rotary valves: casings along z on the neck pipe, a bright ring and a dark cap with a silver boss -------
for i, x in enumerate(VALVES):
    v = "valve %d" % (i + 1)
    tube([P(x, Y_N, Z_CASE[0]), P(x, Y_N, Z_CASE[1])], R_CASE, "brass", 12, caps=(True, False))
    tube([P(x, Y_N, Z_CASE[1]), P(x, Y_N, Z_CASE[1] + 8.0)], R_CASE + 4.0, "silver", 12, caps=(False, False))
    ring(P(x, Y_N, Z_CASE[1] + 8.0), R_CASE - 6.0, R_CASE + 4.0, (0.0, 0.0, 1.0), "silver", 12)
    disc(P(x, Y_N, Z_CASE[1] + 11.0), R_CASE - 6.0, (0.0, 0.0, 1.0), "cap", 12)
    tube([P(x, Y_N, Z_CASE[1] + 11.0), P(x, Y_N, Z_CASE[1] + 19.0)], 10.0, "silver", 6, caps=(False, True))
    PARTS[v] = [("cyl", P(x, Y_N, Z_CASE[0]), P(x, Y_N, Z_CASE[1] + 19.0), R_CASE + 4.0)]
# the lever: a nickel paddle under the valves for the left thumb, clear of the casings
Y_LEV = Y_N + R_CASE + 16.0
tube([P(VALVES[0] - 30.0, Y_LEV, 40.0), P(VALVES[1] + 30.0, Y_LEV, 40.0)], 8.0, "nickel", 6, caps=(True, True),
     part="lever")
tube([P(VALVES[1] + 30.0, Y_LEV, 40.0), P(VALVES[1] + 70.0, Y_N + 6.0, 40.0)], 8.0, "nickel", 6,
     caps=(False, True), part="lever")

# --- the hand brace: from the bell pipe across to the slide's upper tube --------------------------------------------
tube([P(352.0, Y_B + 20.0, -12.0), P(360.0, Y_SU - 16.0, Z_S + 14.0)], 9.0, "nickel", 6, caps=(True, True),
     part="hand brace")

# --- the slide: behind the bell section, two nickel tubes (inner then the fatter outer slide), its bow and bumper,
# two braces, the mouthpiece on the upper tube -------------------------------------------------------------------
X_OUT = 500.0  # where the outer slide starts
for y in (Y_SU, Y_SL):
    tube([P(X_REC if y == Y_SU else X_LOW, y, Z_S), P(X_OUT, y, Z_S)], 24.0, "nickel", 8, caps=(y == Y_SU, False),
         part="slide")
    tube([P(X_OUT, y, Z_S), P(X_SL, y, Z_S)], 30.0, "nickel", 8, caps=(True, False), part="slide")
    tube([P(X_OUT - 6.0, y, Z_S), P(X_OUT + 10.0, y, Z_S)], 34.0, "silver", 8, caps=(True, True), part="slide")
R_BOW = (Y_SL - Y_SU) / 2
tube(arc(X_SL, Y_SU + R_BOW, R_BOW, R_BOW, -90.0, 90.0, 8, Z_S), 30.0, "nickel", 8, part="slide")
tube([P(X_SL + R_BOW + 18.0, Y_SU + R_BOW, Z_S), P(X_SL + R_BOW + 36.0, Y_SU + R_BOW, Z_S)], 15.0, "rubber", 6,
     caps=(False, True), part="slide")
for x in (474.0, 580.0):  # the inner slide's brace (the grip) and the outer slide's
    tube([P(x, Y_SU, Z_S), P(x, Y_SL, Z_S)], 10.0 if x < 500 else 8.0, "nickel", 6, part="slide")
# the mouthpiece: shank, cup and rim pointing back along the upper tube, the cup's dark hollow facing back
MP = [(X_REC, 16.0), (350.0, 13.0), (326.0, 17.0), (306.0, 27.0), (298.0, 29.0)]
tube([P(x, Y_SU, Z_S) for x, _ in MP], [r for _, r in MP], "silver", 10, caps=(False, False), part="slide")
disc(P(298.0, Y_SU, Z_S), 22.0, (-1.0, 0.0, 0.0), None, 10, emit=THROAT)
ring(P(298.0, Y_SU, Z_S), 22.0, 29.0, (-1.0, 0.0, 0.0), "silver", 10)


# --- the clearance check: no part passes through another, except where they are joined -------------------------------
JOINED = {("section", "bell"), ("section", "valve 1"), ("section", "valve 2"), ("section", "slide"),
          ("F knuckle", "valve 1"), ("F knuckle", "F loop"), ("D knuckle", "valve 2"), ("D knuckle", "D loop"),
          ("F knuckle", "section"), ("D knuckle", "section"),  # the knuckles leave the neck pipe inside the casings
          ("hand brace", "section"), ("hand brace", "slide"), ("hand brace", "bell")}
GAP = 3.0  # the least gap, in photo px, between parts that are not joined


def spheres(item):
    """Balls (centre, radius) covering a part's piece: along a tube every few pixels; over a cylinder's or the bell's
    surface (radius 0)."""
    out = []
    if item[0] == "tube":
        _, path, rs = item
        for (a, ra), (b, rb) in zip(zip(path, rs), zip(path[1:], rs[1:])):
            n = max(1, int(math.dist(a, b) / 3.0))
            out += [(add(a, mul(sub(b, a), t / n)), ra + (rb - ra) * t / n) for t in range(n + 1)]
    elif item[0] == "cyl":
        _, p0, p1, r = item
        ax = sub(p1, p0)
        u = unit(cross(ax, (0.0, 1.0, 0.0)))
        v = unit(cross(ax, u))
        for t in range(11):
            for k in range(5):
                rr = r * k / 4
                for j in range(24):
                    a = 2 * math.pi * j / 24
                    if k == 4 or t in (0, 10):
                        rim = add(mul(u, rr * math.cos(a)), mul(v, rr * math.sin(a)))
                        out.append((add(add(p0, mul(ax, t / 10)), rim), 0.0))
    else:
        prof = sorted(item[1])
        for (xa, ra), (xb, rb) in zip(prof, prof[1:]):
            n = max(1, int((xb - xa) / 4.0))
            for t in range(n + 1):
                x, r = xa + (xb - xa) * t / n, ra + (rb - ra) * t / n
                out += [((x, -Y_B + r * math.sin(a), r * math.cos(a)), 0.0)
                        for a in (2 * math.pi * j / 48 for j in range(48))]
    return out


def clearance(item, c, r):
    """How far the ball (c, r) is from a part's piece (negative: inside it)."""
    if item[0] == "tube":
        return min(math.dist(c, p) - rp - r for p, rp in spheres(item))
    if item[0] == "cyl":
        _, p0, p1, rc = item
        ax = sub(p1, p0)
        ln = math.sqrt(dot(ax, ax))
        t = dot(sub(c, p0), ax) / ln
        d = math.dist(c, add(p0, mul(ax, t / ln)))
        over = max(-t, t - ln, 0.0)
        return math.hypot(over, max(d - rc, 0.0)) - r if (over > 0 or d > rc) else -1.0
    return 1e9  # the bell, a thin shell: measured from the points over its surface (spheres) instead


def check_clear():
    names = sorted(PARTS)
    worst = []
    for i, m in enumerate(names):
        for n in names[i + 1:]:
            if (m, n) in JOINED or (n, m) in JOINED:
                continue
            g = min(min(clearance(a, c, r) for a in PARTS[m] for c, r in spheres(b))
                    for b in PARTS[n])
            g = min(g, min(clearance(b, c, r) for b in PARTS[n] for a in PARTS[m] for c, r in spheres(a)))
            worst.append((g, m, n))
    bad = [w for w in worst if w[0] < GAP]
    if bad:
        raise SystemExit("parts pass through each other: " + "; ".join("%s and %s (%.1f px)" % (m, n, g)
                                                                         for g, m, n in sorted(bad)))
    return min(worst)


TIGHTEST = check_clear()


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
print("BASS TROMBONE.json:", len(out_faces), "faces; the tightest gap between parts: %.1f px (%s and %s)"
      % TIGHTEST)
