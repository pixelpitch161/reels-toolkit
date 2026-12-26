"""Builds the CIMBASSO low-poly model and writes studio/crates/bf-content/data/models/CIMBASSO.json.

Made from the photo references in studio/reference/models/cimbasso/ (see NOTES.md there): a modern cimbasso in F with
five rotary valves (Cervený CFC-652, Melton-Meinl Weston), lacquered brass with nickel-silver valve work. A tall
upright bundle of tubing standing on a peg: the long outer U from the bottom bow, a shorter U nested inside it, the
column of five rotary valves in the middle with their caps towards the camera, the finger paddles beside them and a
wooden grip on the other side, an inverted crook over the top and the lead pipe rising to the silver mouthpiece. Out
of the top the bell tube crooks back into the bell section, a long trombone U lying on its side: the lower tube runs
back from the body to the bow, and the bell pipe runs forward above it, over the body, to a big trombone bell that
points forward at the viewer and to the right, towards the light.

It is built in the pixels of the square-on side photo (WANZ IMG 7822, at 1280 px wide), where the bell's rim is 310 px
across and the body about 930 px tall; the turn of the bell section and the face of the valve column follow the
three-quarter photo (IMG 7807) and the Baden-Baden stage photos (caps to the camera, bell forward and to one side).

Changed on purpose, so it reads at ball size and as this fighter (see NOTES.md): the body's tubing 1.8 times thicker
than life (FAT) and packed side by side, so the bundle reads as one solid column rather than a ladder of outlines; the
bundle 1.5 times wider (WIDE) and its height about 0.85 of life; the bell section's tubing 2.5 times life and the bell
1.13 times; the valve caps about 1.8 times life, the paddles and the grip bigger; the peg shorter; the bell section
turned TURN degrees from the camera to the right (towards the light) so the bell reads as an open bell with its pipe
still showing. Rose brass lacquer, nickel silver for the valve work, slide
sleeves, stays and peg, a rosewood grip, a dark unshaded throat inside a light rolled rim.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
Centred on its bounding box and scaled to fit a unit sphere, for the roster view (yaw 0, the camera 16 degrees above).

Standard library only. Run: python studio/scripts/models/cimbasso_model.py
"""

import json
import math
import os
import re

BRASS = (252.0, 172.0, 112.0)  # rose brass lacquer: pinker and redder than every yellow-brass horn in the roster
BRASS_LIT = (252.0, 208.0, 162.0)  # the inside of the bell near the rim, and the rolled rim
BRASS_DEEP = (206.0, 118.0, 76.0)  # the inside of the bell down towards the throat
THROAT = (30.0, 16.0, 12.0)  # the bell's throat and the mouthpiece's cup, seen into (unshaded)
SILVER = (214.0, 216.0, 226.0)  # nickel silver, as the other brass models have it
SILVER_DIM = (156.0, 160.0, 172.0)
WOOD = (150.0, 66.0, 48.0)  # the rosewood grip
RUBBER = (44.0, 42.0, 48.0)  # the peg's foot

FAT = 1.8  # tubing drawn this much thicker than life
WIDE = 1.5  # the body's bundle drawn this much wider than life
R_MAIN = 13.0 * FAT  # the main tubing (photo px: about 26 px across)
R_INNER = 12.0 * FAT  # the nested U and the knuckles
R_BELLPIPE = 15.0 * 2.5  # the bell section (about 30 px across), drawn 2.5 times life
TURN = 35.0  # degrees: the bell section turned from pointing straight at the camera towards the right (the light)
RISE = 4.0  # degrees: the bell pipe rises towards the bell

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


def tube(path, radius, sides=8, spec=0.85, rgb=BRASS, closed=False, caps=(False, False)):
    """A tube along the path (a list of points) with a `sides`-sided section; radius is a number or one per point.
    Open ends can be capped."""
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


def arc(c, u, v, r, a0, a1, n):
    """n + 1 points on a circle round c of radius r in the plane of the unit vectors u and v, from angle a0 to a1
    (degrees; 0 is along u, 90 along v)."""
    out = []
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        out.append(add(c, add(mul(u, r * math.cos(a)), mul(v, r * math.sin(a)))))
    return out


X = (1.0, 0.0, 0.0)
Y = (0.0, 1.0, 0.0)
Z = (0.0, 0.0, 1.0)


def disc(c, r, n_out, rgb, spec, sides=10, emit=False, two=False, up=None):
    """A flat round face of radius r centred on c, facing along n_out."""
    u = unit(cross(n_out, Y)) if abs(n_out[1]) < 0.9 else X
    v = cross(n_out, u)
    pts = [add(c, add(mul(u, r * math.cos(2 * math.pi * (j + 0.5) / sides)),
                      mul(v, r * math.sin(2 * math.pi * (j + 0.5) / sides)))) for j in range(sides)]
    face(pts, rgb, spec, out=n_out, emit=emit, two=two)


# ======================================================================================================================
# THE BODY: an upright bundle in the plane z = 0, the bottom bow's lowest point at y = 0. Photo IMG 7822: the body is
# about 930 px from the bottom bow to the crook over the top; drawn about 0.85 times that, and 1.5 times wider (WIDE).
# ======================================================================================================================
XO = 80.0 * WIDE  # the outer U's legs (life: about 160 px apart)
XI = XO - R_MAIN - R_INNER + 3.0  # the nested U's legs, packed against the outer ones
Y_OUT_TOP = 770.0  # where the outer left leg turns over into the crook over the top
Y_BELL_CROOK = 790.0  # where the outer right leg turns back into the bell section
X_VALVE = 0.0  # the valve column
Z_VALVE = 6.0
VALVE_YS = [468.0, 530.0, 592.0, 654.0, 716.0]  # five rotary valves, bottom to top
R_CAP = 37.0  # the caps (life: about 20 px in radius, drawn about 1.8 times)

# the outer U: the bottom bow, the left leg up to the crook over the top, the right leg up to the bell crook
bow = arc((0.0, XO, 0.0), X, Y, XO, 180.0, 360.0, 10)  # from the left leg's foot round under to the right leg's
OUTER = [(-XO, Y_OUT_TOP, 0.0), (-XO, 520.0, 0.0), (-XO, 260.0, 0.0)] + bow + [(XO, 260.0, 0.0), (XO, 520.0, 0.0),
                                                                                (XO, Y_BELL_CROOK, 0.0)]
tube(OUTER, R_MAIN, 8, 0.85)
# the crook over the top: from the outer left leg over to the top of the valve column
top_c = ((-XO + X_VALVE) / 2, Y_OUT_TOP, -4.0)
top_r = (X_VALVE + XO) / 2
tube(arc(top_c, mul(X, -1.0), Y, top_r, 0.0, 180.0, 10) + [(X_VALVE, VALVE_YS[-1] + 10.0, -4.0)], R_INNER, 8, 0.85)

# the nested U: its bow higher up, its left leg rising behind the valve knuckles to the lead pipe, its right leg into
# the bottom of the valve column
Z_IN = 12.0
ibow = arc((0.0, 190.0 + XI, Z_IN), X, Y, XI, 180.0, 360.0, 8)
INNER = [(-XI, 660.0, Z_IN), (-XI, 400.0, Z_IN)] + ibow + [(XI, 360.0, Z_IN), (X_VALVE, 415.0, Z_VALVE),
                                                            (X_VALVE, VALVE_YS[0], Z_VALVE)]
tube(INNER, R_INNER, 8, 0.85)
# the nested U's right side carries on up beside the valves (the valve slides' long legs), crooking into the top valve
tube([(XI, 360.0, Z_IN), (XI, VALVE_YS[-1], Z_IN)] + arc((XI / 2, VALVE_YS[-1], Z_IN), X, Y, XI / 2, 0.0, 90.0, 4),
     R_INNER, 8, 0.85)
# a third U inside the nested one, its legs packed against it, up into the bottom of the valve column: the bundle
R3 = 11.0 * FAT
X3 = XI - R_INNER - R3 + 3.0
ibow3 = arc((0.0, 300.0 + X3, Z_IN - 6.0), X, Y, X3, 180.0, 360.0, 6)
Y3_TOP = VALVE_YS[-1] + 24.0  # its legs run up behind the valve column (the valve slides) to the top valve
tube([(-X3, Y3_TOP, Z_IN - 6.0), (-X3, 380.0, Z_IN - 6.0)] + ibow3 + [(X3, 380.0, Z_IN - 6.0),
                                                                    (X3, Y3_TOP, Z_IN - 6.0)], R3, 8, 0.85,
     caps=(True, True))

# silver stays across the outer U, low down (IMG 7811: two bars across the long bow), and a silver sleeve on each leg
for ys in (130.0,):
    tube([(-XO, ys, 4.0), (XO, ys, 4.0)], 7.0, 6, 0.95, SILVER, caps=(True, True))
for xs in (-XO, XO):
    tube([(xs, 520.0, 0.0), (xs, 570.0, 0.0)], R_MAIN + 3.0, 8, 0.95, SILVER, caps=(True, True))

# --- the valve column: five rotary valves, casings with their axes towards the camera, silver caps with a boss; the
# knuckles from each valve across to the nested U's left leg, and the finger paddles on the left ----------------------
for i, y in enumerate(VALVE_YS):
    tube([(X_VALVE, y, -26.0), (X_VALVE, y, 22.0)], R_CAP - 3.0, 10, 0.85, BRASS, caps=(True, False))  # the casing
    tube([(X_VALVE, y, 22.0), (X_VALVE, y, 30.0)], R_CAP, 10, 0.95, SILVER, caps=(False, True))  # the cap
    tube([(X_VALVE, y, 30.0), (X_VALVE, y, 37.0)], 10.0, 6, 0.9, SILVER_DIM, caps=(False, True))  # its boss
    # the knuckle out to the left, and a short one to the right into the outer right leg
    tube([(X_VALVE - R_CAP + 6.0, y + 6.0, Z_VALVE), (-XI - 8.0, y + 14.0, Z_VALVE)], R_INNER * 0.8, 8, 0.85)
    if i % 2 == 1:
        tube([(X_VALVE + R_CAP - 6.0, y - 4.0, Z_VALVE), (XO, y - 14.0, 0.0)], R_INNER * 0.8, 8, 0.85)
    # the lever: a silver arm from the boss out to the left, ending in a spoon-shaped paddle beside the column
    px = -XO - 34.0
    tube([(X_VALVE, y, 37.0), (-XO + 6.0, y - 8.0, 37.0)], 3.8, 4, 0.9, SILVER, caps=(True, False))
    spoon = [(px + 26.0 * math.cos(2 * math.pi * j / 8), y - 10.0 + 13.0 * math.sin(2 * math.pi * j / 8), 38.0)
             for j in range(8)]
    face(spoon, SILVER, 0.95, out=Z, two=True)

# --- the wooden grip on the right (IMG 7807, the Baden-Baden photos): a rosewood bar on two silver brackets ---------
GX = XO + 34.0
tube([(GX, 500.0, 10.0), (GX, 700.0, 10.0)], 13.0, 8, 0.4, WOOD, caps=(True, True))
for yb in (520.0, 680.0):
    tube([(XO, yb, 6.0), (GX, yb, 10.0)], 4.5, 4, 0.9, SILVER, caps=(False, False))

# --- the lead pipe and the mouthpiece: the nested U's left leg rises, leans out to the left and back towards the
# player, a silver receiver and mouthpiece at the top --------------------------------------------------------------
LEAD = [(-XI, 660.0, Z_IN), (-XI, 720.0, Z_IN), (-XI - 30.0, 770.0, 16.0), (-XI - 70.0, 792.0, 10.0)]
tube(LEAD, R_INNER * 0.85, 8, 0.85)
mp_a = (-XI - 70.0, 792.0, 10.0)
mp_dir = unit((-0.85, 0.42, -0.3))
mp = [(0.0, 11.0), (34.0, 11.0), (36.0, 9.0), (62.0, 9.0), (80.0, 15.0), (92.0, 21.0), (96.0, 21.0)]
tube([add(mp_a, mul(mp_dir, s)) for s, _ in mp], [r for _, r in mp], 10, 0.95, SILVER)
tip = add(mp_a, mul(mp_dir, 96.0))
disc(tip, 16.0, mp_dir, THROAT, 0.0, emit=True)

# --- the peg: a silver rod under the bottom bow with a rubber foot ----------------------------------------------------
tube([(0.0, 10.0, 0.0), (0.0, -80.0, 0.0)], 7.5, 6, 0.9, SILVER, caps=(False, False))
tube([(0.0, -80.0, 0.0), (0.0, -102.0, 0.0)], 11.0, 8, 0.2, RUBBER, caps=(True, True))
tube([(-6.0, 20.0, 0.0), (6.0, 20.0, 0.0)], R_MAIN + 4.0, 8, 0.95, SILVER, caps=(True, True))  # its socket on the bow

# ======================================================================================================================
# THE BELL SECTION: a trombone U lying on its side. The outer right leg crooks over and back into the lower tube,
# which runs back (away from the bell) to the bow; the bell pipe runs forward above it, rising a little, to the bell.
# FWD is the bell's direction: towards the camera, turned TURN degrees to the right. IMG 7822: the bow is about 232 px
# from the lower tube to the bell pipe, the lower tube about 680 px from the body to the bow, the bell's rim about
# 240 px in front of the body; the bell 310 px across.
# ======================================================================================================================
t = math.radians(TURN)
FWD = (math.sin(t), 0.0, math.cos(t))
BACK = mul(FWD, -1.0)
R_CROOK = 56.0
L_LOW = 460.0  # the lower tube, from the crook to the bow
R_BOW = 108.0
c0 = (XO, Y_BELL_CROOK, 0.0)
# the crook: up out of the right leg, turning to run back
cc = add(c0, mul(BACK, R_CROOK))
crook = arc(cc, mul(BACK, -1.0), Y, R_CROOK, 0.0, 90.0, 6)  # from c0 (beside the centre) round to the top
low0 = crook[-1]
low1 = add(low0, mul(BACK, L_LOW))
tube([(XO, Y_BELL_CROOK - 40.0, 0.0)] + crook + [add(low0, mul(BACK, L_LOW * 0.5)), low1], R_BELLPIPE * 0.92, 8, 0.85)
# the bow: up from the lower tube's end round to the bell pipe's
bc = add(low1, (0.0, R_BOW, 0.0))
bowpts = arc(bc, mul(Y, -1.0), BACK, R_BOW, 0.0, 180.0, 10)
tube(bowpts, R_BELLPIPE, 8, 0.85)
# a silver slide sleeve on the lower tube near the bow (the tuning slide)
tube([add(low1, mul(FWD, 150.0)), add(low1, mul(FWD, 100.0))], R_BELLPIPE + 3.0, 8, 0.95, SILVER, caps=(True, True))

# the bell pipe: from the bow's top forward, rising RISE degrees, to the bell. Its profile, as radius against the
# distance back from the rim (traced from IMG 7822; the narrow end drawn FAT times life)
top0 = bowpts[-1]
rise = math.radians(RISE)
AX = unit((FWD[0] * math.cos(rise), math.sin(rise), FWD[2] * math.cos(rise)))  # the bell's axis
L_BELLPIPE = L_LOW + R_CROOK + 240.0  # long enough that the rim stands about 250 px in front of the body
rim_c = add(top0, mul(AX, L_BELLPIPE))
PROFILE = [(0.0, 175.0), (6.0, 167.0), (22.0, 147.0), (50.0, 126.0), (100.0, 106.0), (170.0, 82.0), (250.0, 62.0),
           (330.0, 49.0), (420.0, 40.0), (520.0, R_BELLPIPE + 2.0), (L_BELLPIPE, R_BELLPIPE)]
NB = 16
UB = unit(cross(AX, Y))  # a unit vector across the bell, level
VB = cross(UB, AX)  # and one up it


def bell_ring(s, r):
    c = add(rim_c, mul(AX, -s))
    return [add(c, add(mul(UB, r * math.cos(2 * math.pi * (j + 0.5) / NB)),
                       mul(VB, r * math.sin(2 * math.pi * (j + 0.5) / NB)))) for j in range(NB)]


outer_b = [bell_ring(s, r) for s, r in PROFILE]
for i in range(len(PROFILE) - 1):
    cm = add(rim_c, mul(AX, -(PROFILE[i][0] + PROFILE[i + 1][0]) / 2))
    for j in range(NB):
        j2 = (j + 1) % NB
        face([outer_b[i][j], outer_b[i][j2], outer_b[i + 1][j2], outer_b[i + 1][j]], BRASS, 0.9, cm)
BELL_IN = 4.0
S_THROAT = 170.0  # the inside is drawn down to here, then closed with a dark throat
inner_prof = [(s, r - BELL_IN) for s, r in PROFILE if s <= S_THROAT]
inner_b = [bell_ring(s, r) for s, r in inner_prof]
for i in range(len(inner_prof) - 1):
    for j in range(NB):
        j2 = (j + 1) % NB
        quad = [inner_b[i][j], inner_b[i][j2], inner_b[i + 1][j2], inner_b[i + 1][j]]
        c = centroid(quad)
        axis_pt = add(rim_c, mul(AX, dot(sub(c, rim_c), AX)))
        away = add(c, mul(unit(sub(c, axis_pt)), 1.0))  # a point outside the wall: the normal looks in
        face(quad, BRASS_LIT if i <= 1 else BRASS_DEEP, 0.6, away)
# the rolled rim: a flat lip from the inside edge out past the outer surface, and its edge turned back
lip_top = bell_ring(-2.0, PROFILE[0][1] + 12.0)
lip_bot = bell_ring(9.0, PROFILE[0][1] + 10.0)
for j in range(NB):
    j2 = (j + 1) % NB
    face([inner_b[0][j], inner_b[0][j2], lip_top[j2], lip_top[j]], BRASS_LIT, 0.8, out=AX)
    face([lip_top[j], lip_top[j2], lip_bot[j2], lip_bot[j]], BRASS_LIT, 0.8, add(rim_c, mul(AX, -4.0)))
face(inner_b[-1], THROAT, 0.0, out=AX, emit=True)
# the garland: a silver band round the bell pipe where the flare starts (IMG 7822: about 580 px back from the rim)
g0 = add(rim_c, mul(AX, -560.0))
tube([g0, add(g0, mul(AX, -44.0))], R_BELLPIPE + 4.0, 8, 0.95, SILVER, caps=(True, True))
# two silver stays between the bell pipe and the lower tube
for s in (700.0,):
    a = add(rim_c, mul(AX, -s))
    # the point on the lower tube under it
    d = dot(sub(a, low0), BACK)
    b = add(low0, mul(BACK, d))
    tube([add(a, (0.0, -R_BELLPIPE + 2.0, 0.0)), add(b, (0.0, R_BELLPIPE * 0.9 - 2.0, 0.0))], 6.0, 4, 0.9, SILVER,
         caps=(True, True))


# --- centre, scale, write ----------------------------------------------------------------------------------------------
pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    Pn = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": Pn, "emit": f["emit"], "gid": 2, "n": list(f["n"]), "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "CIMBASSO: a low-poly modern cimbasso in F, an upright bundle of rose-brass tubing on a silver peg with five "
             "silver rotary valve caps towards the camera, finger paddles, a rosewood grip, and the bell section over "
             "the top ending in a big trombone bell that points forward and to the right, built by "
             "studio/scripts/models/cimbasso_model.py, centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "CIMBASSO",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Built for the roster view (yaw 0).",
    "source": {"module": "studio/scripts/models/cimbasso_model.py",
               "note": "generated by studio/scripts/models/cimbasso_model.py from the photo references in "
                       "studio/reference/models/cimbasso/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "CIMBASSO.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("CIMBASSO.json:", len(out_faces), "faces")
