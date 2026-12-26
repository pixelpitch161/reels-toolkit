"""Builds the SUB-CONTRABASS SAX low-poly model and writes
studio/crates/bf-content/data/models/SUB-CONTRABASS SAX.json.

Made from the photo references listed in studio/reference/models/sub_contrabass_sax/NOTES.md: the full-size
B flat subcontrabass saxophone by Benedikt Eppelsheim (2012), about 2.25 m tall, an octave under the bass. It is a
tower, not the J of the smaller horns: the body tube runs dead straight from the bottom bow to the very top, well
over the player's head, and turns over there in a tight bow into a slim tube that comes back down the player's
side; a small U-bend at hand height turns that into the long crook, which climbs across the front of the body to a
sharp bend and runs out level to the mouthpiece. From the bottom bow the fat bell tube rises beside the body and,
near the top, curves forward (away from the player) into a big bell that opens forward and a little up, like a
ship's ventilator. Big domed pad cups on the bell tube and the body, long rods, pearl touch pieces at hand height,
and a black tripod floor stand, because nobody holds this one.

The lacquer is the fighter's black (provisional: every colour is a named constant below) with brass keywork,
rings, cup caps and bell rim and a gold wash inside the bell; a pale leather edge shows under every cup cap and
the pearls are white. Tubes, bell and cups are fatter than the photos so the instrument still reads at ball size.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
The instrument is seen from the player's right, as in the main photo: mouthpiece to the left, bell to the right.
It is built in units of its own height, centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: py studio/scripts/models/sub_contrabass_sax_model.py
"""

import json
import math
import os
import re

# --- the colours (the fighter's colour is BLACK with its two gloss strips and its dark; swap these four to
# re-colour the lacquer) -----------------------------------------------------------------------------------------
BLACK = (34.0, 32.0, 40.0)
BLACK_MID = (70.0, 68.0, 84.0)
BLACK_HI = (120.0, 118.0, 140.0)
BLACK_DARK = (20.0, 18.0, 26.0)
BRASS = (230.0, 172.0, 62.0)
BRASS_DIM = (166.0, 122.0, 48.0)
BRASS_HI = (250.0, 214.0, 120.0)
GOLD_IN = (244.0, 204.0, 104.0)
GOLD_DEEP = (150.0, 104.0, 44.0)
BORE = (34.0, 26.0, 30.0)
LEATHER = (226.0, 212.0, 182.0)
PEARL = (248.0, 248.0, 240.0)
EBONITE = (26.0, 24.0, 30.0)
CORK = (176.0, 124.0, 72.0)
STAND = (58.0, 60.0, 70.0)
STAND_HI = (96.0, 100.0, 114.0)
RUBBER = (22.0, 22.0, 26.0)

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


def ring(c, r, u, v, sides):
    return [add(c, add(mul(u, r * math.cos(a)), mul(v, r * math.sin(a))))
            for a in (2 * math.pi * (k + 0.5) / sides for k in range(sides))]


GLOSS = unit((-0.40, 0.30, 0.87))      # where the lacquer's gloss sits: towards the camera, up and left


def tube(path, radii, rgb, spec, sides=10, caps=(False, False), inward=False, hi=None, mid_col=None):
    """A round tube along `path` with a radius at each point. `rgb` is one colour or one for each segment;
    `inward` turns the faces to the axis (the inside of the bell); `hi` paints the strip of faces that looks
    most towards the camera and up-left with a lighter colour (the lacquer's gloss), with `mid_col` (the
    lacquer's middle tone when left out) round it."""
    fr = frames(path)
    rings = [ring(c, r, f[1], f[2], sides) for c, r, f in zip(path, radii, fr)]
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
                elif lit > 0.45:
                    c = BLACK_MID if mid_col is None else mid_col
            if inward:
                face(quad, c, spec, out=sub(mid, centroid(quad)))
            else:
                face(quad, c, spec, mid)
    if caps[0]:
        face(rings[0], rgb[0] if isinstance(rgb, list) else rgb, spec, out=mul(fr[0][0], -1.0))
    if caps[1]:
        face(rings[-1], rgb[-1] if isinstance(rgb, list) else rgb, spec, out=fr[-1][0])


def bar(p0, p1, r, rgb, spec, sides=5, caps=True):
    tube([p0, p1], [r, r], rgb, spec, sides=sides, caps=(caps, caps))


def disc(c, n, r, rgb, spec, sides=10, emit=False):
    """A flat round plate at `c` facing along `n`."""
    n = unit(n)
    ref = (0.0, 1.0, 0.0) if abs(n[1]) < 0.9 else (1.0, 0.0, 0.0)
    u = unit(cross(ref, n))
    v = cross(n, u)
    face(ring(c, r, u, v, sides), rgb, spec, out=n, emit=emit)


def arc(cx, cy, r, a0, a1, n, z=0.0):
    """Points on a circle in the x-y plane from angle a0 to a1 (degrees), n steps."""
    return [(cx + r * math.cos(math.radians(lerp(a0, a1, i / n))),
             cy + r * math.sin(math.radians(lerp(a0, a1, i / n))), z) for i in range(n + 1)]


def half_turn(p0, p1, way, n):
    """A half circle from `p0` to `p1` that bulges along `way` (a U-bend between two tube ends)."""
    mid = mul(add(p0, p1), 0.5)
    arm = sub(p0, mid)
    r = math.sqrt(dot(arm, arm))
    way = unit(way)
    return [add(mid, add(mul(arm, math.cos(math.pi * i / n)), mul(way, r * math.sin(math.pi * i / n))))
            for i in range(n + 1)]


def spread(a, b, n):
    return [lerp(a, b, i / n) for i in range(n + 1)]


def cup(axis_pt, tube_r, d, r):
    """A closed pad cup standing off a tube, as the photos show them: a short brass wall, the pale edge of the
    leather pad showing all round, and a domed brass cap with a boss in its middle. `axis_pt` is the point on
    the tube's axis under it, `d` the way it faces."""
    d = unit(d)
    base = add(axis_pt, mul(d, tube_r * 0.8))
    top = add(axis_pt, mul(d, tube_r + 0.014))
    tube([base, top], [r * 0.80, r], BRASS_DIM, 0.7, sides=10)
    disc(top, d, r, LEATHER, 0.0, emit=True)
    # the dome: two rings and a flat crown
    c1 = add(top, mul(d, 0.002))
    c2 = add(top, mul(d, 0.012))
    c3 = add(top, mul(d, 0.018))
    tube([c1, c2, c3], [r * 0.84, r * 0.70, r * 0.36], [BRASS, BRASS_HI], 0.95, sides=10)
    disc(c3, d, r * 0.36, BRASS_HI, 0.95, sides=10)
    disc(add(c3, mul(d, 0.003)), d, r * 0.15, BRASS_DIM, 0.8, sides=6)


def band(c, t, r, w, rgb=BRASS):
    """A ferrule ring round a tube at `c` along `t`."""
    t = unit(t)
    tube([sub(c, mul(t, w / 2)), add(c, mul(t, w / 2))], [r, r], rgb, 0.95, sides=10, caps=(True, True))


# --- the tubes ------------------------------------------------------------------------------------------------------
BOW_Y = 0.105         # where the bottom bow meets the two straight tubes
BODY_TOP = 0.945      # where the body tube meets the top bow
BELL_X = 0.128        # the bell tube's axis; the body tube's is x = 0
DOWN = (-0.074, -0.012)   # the down tube of the top loop (x, z): on the player's side, a little behind
LOOP_Y = 0.43         # the small U-bend at the foot of the down tube (hand height)
CROOK0 = (-0.020, LOOP_Y, 0.066)    # the foot of the crook, in front of the body
BEND = (-0.100, 0.665, 0.058)       # where the crook turns level
UP = (0.0, 1.0, 0.0)


def body_r(y):
    return lerp(0.047, 0.031, (y - BOW_Y) / (BODY_TOP - BOW_Y))


def bell_tube_r(y):
    return lerp(0.052, 0.062, (y - BOW_Y) / (0.66 - BOW_Y))


# the body tube, bottom to top
ys = spread(BOW_Y, BODY_TOP, 10)
tube([(0.0, y, 0.0) for y in ys], [body_r(y) for y in ys], BLACK, 0.6, hi=BLACK_HI)

# the bottom bow, from the body round to the bell tube
bow = arc(BELL_X / 2, BOW_Y, BELL_X / 2, 180, 360, 8)
tube(bow, spread(0.047, 0.052, 8), BLACK, 0.6, hi=BLACK_HI)

# the bell tube: straight up beside the body, then curving forward (and a little to the camera) into the flare
BELL = [
    (BELL_X, BOW_Y, 0.052), (BELL_X + 0.001, 0.30, 0.056), (BELL_X + 0.002, 0.50, 0.059),
    (BELL_X + 0.004, 0.64, 0.062), (BELL_X + 0.014, 0.715, 0.066), (BELL_X + 0.036, 0.778, 0.074),
    (BELL_X + 0.064, 0.822, 0.088), (BELL_X + 0.088, 0.848, 0.110), (BELL_X + 0.104, 0.862, 0.134),
]
BELL_TURN = 0.50      # how far the bell swings to the camera for each unit it runs forward


def bell_pt(x, y):
    return (x, y, BELL_TURN * max(0.0, x - BELL_X - 0.004))


bell_path = [bell_pt(x, y) for x, y, _ in BELL]
bell_r = [r for _, _, r in BELL]
tube(bell_path, bell_r, BLACK, 0.6, sides=12, hi=BLACK_HI)
# the rolled rim, brass
fr_rim = frames(bell_path)[-1]
rim_c = bell_path[-1]
RIM = bell_r[-1]
tube([rim_c, add(rim_c, mul(fr_rim[0], 0.008))], [RIM, RIM + 0.012], BRASS, 0.95, sides=12)
tube([add(rim_c, mul(fr_rim[0], 0.008)), add(rim_c, mul(fr_rim[0], 0.004))], [RIM + 0.012, RIM - 0.004], BRASS_HI, 0.95,
     sides=12, inward=True)
# the inside of the bell: a gold wash down to the dark bore
inner_path = [add(rim_c, mul(fr_rim[0], 0.004))] + bell_path[-2:3:-1]
inner_r = [RIM - 0.004] + [r - 0.006 for r in bell_r[-2:3:-1]]
tube(inner_path, inner_r, [GOLD_IN, GOLD_IN, GOLD_DEEP, BORE], 0.8, sides=12, inward=True)
face(ring(inner_path[-1], inner_r[-1], frames(inner_path)[-1][1], frames(inner_path)[-1][2], 12), BORE, 0.0,
     out=fr_rim[0])

# the top bow: over the top from the body to the down tube on the player's side
body_top = (0.0, BODY_TOP, 0.0)
down_top = (DOWN[0], BODY_TOP, DOWN[1])
tube(half_turn(body_top, down_top, UP, 8), spread(0.031, 0.024, 8), BLACK, 0.6, sides=10, hi=BLACK_HI)
# the down tube
down_foot = (DOWN[0], LOOP_Y, DOWN[1])
tube([down_top, (DOWN[0], 0.70, DOWN[1]), down_foot], [0.024, 0.022, 0.021], BLACK, 0.6, hi=BLACK_HI)
# the small U-bend at its foot, turning the bore back up and to the front
tube(half_turn(down_foot, CROOK0, (0.0, -1.0, 0.0), 8), spread(0.021, 0.020, 8), BLACK, 0.6, hi=BLACK_HI)

# the crook: up across the front of the body, a sharp bend, then level out to the player
RISE = 12.0           # degrees the level run climbs towards the mouthpiece
a = math.radians(RISE)
aim = unit((-math.cos(a), math.sin(a), -0.10))       # the way the neck points after its bend
up_dir = unit(sub(BEND, CROOK0))
BEND_R = 0.040
crook = [CROOK0, add(CROOK0, mul(up_dir, 0.10))]
leg_end = sub(BEND, mul(up_dir, BEND_R))
crook.append(leg_end)
for i in range(1, 6):
    t = i / 6
    # a quadratic bend round the corner at BEND
    p0, p1, p2 = leg_end, BEND, add(BEND, mul(aim, BEND_R))
    crook.append(add(add(mul(p0, (1 - t) ** 2), mul(p1, 2 * t * (1 - t))), mul(p2, t * t)))
crook.append(add(BEND, mul(aim, BEND_R)))
neck_end = add(BEND, mul(aim, 0.085))
crook.append(neck_end)
tube(crook, spread(0.020, 0.0165, len(crook) - 1), BLACK, 0.6, sides=8, hi=BLACK_HI)
# the cork, the mouthpiece and its ligature
cork_end = add(neck_end, mul(aim, 0.018))
tube([neck_end, cork_end], [0.017, 0.017], CORK, 0.1, sides=8)
mp = [add(cork_end, mul(aim, s)) for s in (-0.006, 0.012, 0.052, 0.086, 0.108)]
tube(mp, [0.024, 0.029, 0.027, 0.018, 0.006], EBONITE, 0.5, sides=8, caps=(True, True))
for s0, s1 in ((0.014, 0.026), (0.034, 0.046)):
    tube([add(cork_end, mul(aim, s0)), add(cork_end, mul(aim, s1))], [0.0315, 0.0305], BRASS, 0.95, sides=8,
         caps=(True, True))

# --- rings at the joints --------------------------------------------------------------------------------------------
band((0.0, BOW_Y + 0.012, 0.0), UP, body_r(BOW_Y) + 0.004, 0.022)
band((BELL_X, BOW_Y + 0.012, 0.0), UP, 0.052 + 0.0045, 0.022)
band((0.0, BODY_TOP - 0.006, 0.0), UP, body_r(BODY_TOP) + 0.0035, 0.018)
band((DOWN[0], BODY_TOP - 0.006, DOWN[1]), UP, 0.024 + 0.003, 0.016)
band((DOWN[0], LOOP_Y + 0.008, DOWN[1]), UP, 0.021 + 0.003, 0.014)
band(add(CROOK0, mul(up_dir, 0.012)), up_dir, 0.020 + 0.0035, 0.020)
band(add(BEND, mul(aim, BEND_R + 0.006)), aim, 0.018 + 0.003, 0.014)
# a ring a third of the way up the body, and one at two thirds (the joints of a tube this long)
for y in (0.385, 0.665):
    band((0.0, y, 0.0), UP, body_r(y) + 0.0035, 0.012)
# the double reinforcing ring round the bell tube, and the ring where it starts to curve
band((BELL_X + 0.001, 0.335, 0.0), UP, bell_tube_r(0.335) + 0.004, 0.011)
band((BELL_X + 0.001, 0.360, 0.0), UP, bell_tube_r(0.360) + 0.004, 0.011)
band((BELL_X + 0.004, 0.655, 0.0), UP, 0.062 + 0.0045, 0.016)
# the stays that hold the tubes together
bar((0.02, 0.26, 0.0), (BELL_X - 0.02, 0.26, 0.0), 0.008, BRASS_DIM, 0.8, sides=4)
bar((0.02, 0.60, 0.0), (BELL_X - 0.02, 0.60, 0.0), 0.007, BRASS_DIM, 0.8, sides=4)
bar((DOWN[0], 0.80, DOWN[1]), (0.0, 0.80, 0.0), 0.006, BRASS_DIM, 0.8, sides=4)
bar((DOWN[0], 0.55, DOWN[1]), (0.0, 0.55, 0.0), 0.006, BRASS_DIM, 0.8, sides=4)

# --- the pad cups ---------------------------------------------------------------------------------------------------
# three giant low cups on the bell tube, one on the front of the bottom bow
BELL_SIDE = (0.30, 0.0, 0.95)
for y, r in ((0.555, 0.052), (0.445, 0.054), (0.205, 0.057)):
    cup((BELL_X + 0.002, y, 0.0), bell_tube_r(y), BELL_SIDE, r)
cup((BELL_X * 0.5, BOW_Y - 0.044, 0.0), 0.046, (0.0, -0.30, 0.95), 0.046)
# up the body, on the bell's side of the crook: one low, three above the crook's bend
BODY_SIDE = (0.34, 0.0, 0.94)
for y, r in ((0.305, 0.040), (0.745, 0.034), (0.825, 0.032), (0.900, 0.030)):
    cup((0.0, y, 0.0), body_r(y), BODY_SIDE, r)

# --- rods, pearls and small fittings -----------------------------------------------------------------------------------
ROD = unit((-0.62, 0.0, 0.78))
for (y0, y1), lift in (((0.17, 0.92), 0.006), ((0.47, 0.88), 0.014)):
    p0 = add((0.0, y0, 0.0), mul(ROD, body_r(y0) + lift))
    p1 = add((0.0, y1, 0.0), mul(ROD, body_r(y1) + lift))
    bar(p0, p1, 0.0048, BRASS, 0.95, sides=4)
    for y in (y0, lerp(y0, y1, 1 / 3), lerp(y0, y1, 2 / 3), y1):
        post = add((0.0, y, 0.0), mul(ROD, body_r(y) + lift))
        tube([sub(post, mul(ROD, lift + 0.004)), add(post, mul(ROD, 0.004))], [0.006, 0.006], BRASS_DIM, 0.8,
             sides=5, caps=(False, True))
# a rod up the bell tube to the low cups
p0 = add((BELL_X, 0.16, 0.0), mul(unit((-0.55, 0.0, 0.83)), bell_tube_r(0.16) + 0.006))
p1 = add((BELL_X, 0.60, 0.0), mul(unit((-0.55, 0.0, 0.83)), bell_tube_r(0.60) + 0.006))
bar(p0, p1, 0.0048, BRASS, 0.95, sides=4)
# the pearl touch pieces at hand height: three for the left hand over the crook's bend, three for the right under it
PEARL_D = unit((-0.84, 0.0, 0.54))
for y in (0.640, 0.595, 0.550, 0.405, 0.360, 0.315):
    stem = add((0.0, y, 0.0), mul(PEARL_D, body_r(y) * 0.8))
    head = add((0.0, y, 0.0), mul(PEARL_D, body_r(y) + 0.018))
    tube([stem, head], [0.012, 0.022], BRASS, 0.9, sides=8)
    disc(head, PEARL_D, 0.022, BRASS, 0.9, sides=8)
    disc(add(head, mul(PEARL_D, 0.002)), PEARL_D, 0.0185, PEARL, 0.9, sides=8, emit=True)
# the octave key on the crook: a small cup above the bend
oct_pt = add(BEND, mul(aim, 0.060))
disc(add(oct_pt, mul(unit((0.1, 0.6, 0.8)), 0.021)), (0.1, 0.6, 0.8), 0.013, BRASS, 0.95, sides=8)

# --- the tripod floor stand ---------------------------------------------------------------------------------------------
FLOOR = BOW_Y - BELL_X / 2 - 0.052 - 0.030      # the floor: the bow hangs a little clear of it
HUB = (BELL_X / 2 - 0.012, FLOOR + 0.062, -0.085)       # the stand's column stands behind the bow
# the column, up the back of the instrument to its cradle
bar((HUB[0], FLOOR + 0.03, HUB[2]), (HUB[0], 0.50, HUB[2]), 0.014, STAND, 0.4, sides=6)
# the cradle arms that hold the two tubes
for y in (0.20, 0.48):
    bar((HUB[0], y, HUB[2]), (0.0, y, -0.03), 0.009, STAND, 0.4, sides=4)
    bar((HUB[0], y, HUB[2]), (BELL_X, y, -0.04), 0.009, STAND, 0.4, sides=4)
# the cup the bottom bow sits in
bar((HUB[0], FLOOR + 0.03, HUB[2]), (BELL_X / 2, BOW_Y - BELL_X / 2 - 0.050, 0.0), 0.011, STAND, 0.4, sides=5)
# three legs: two to the sides in front, one to the back
for dx, dz in ((-0.130, 0.085), (0.110, 0.085), (0.0, -0.10)):
    foot = (HUB[0] + dx, FLOOR + 0.012, HUB[2] + dz + 0.085)
    tube([HUB, foot], [0.012, 0.011], STAND, 0.4, sides=6, hi=STAND_HI, mid_col=STAND)
    tube([add(foot, (0.0, 0.004, 0.0)), add(foot, (0.0, -0.014, 0.0))], [0.016, 0.018], RUBBER, 0.2, sides=8,
         caps=(True, True))

# --- lean, centre, scale, write -------------------------------------------------------------------------------------
LEAN = math.radians(5.0)      # a few degrees, bell side down: it fills the ball better than bolt upright
cl, sl = math.cos(LEAN), math.sin(LEAN)


def lean(p):
    # about the z axis: the top (+y) leans to the right (+x)
    return (p[0] * cl + p[1] * sl, -p[0] * sl + p[1] * cl, p[2])


for f in faces:
    f["P"] = [list(lean(p)) for p in f["P"]]
    f["n"] = list(lean(f["n"]))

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
    "about": "SUB-CONTRABASS SAX: a low-poly full-size B flat subcontrabass saxophone in black lacquer with brass "
             "keywork: the tall straight body with its top bow, the forward bell near the top, the long crook and "
             "level neck, giant domed pad cups, pearls and its tripod floor stand, built by "
             "studio/scripts/models/sub_contrabass_sax_model.py, centred on its bounding box and scaled to fit a "
             "unit sphere",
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
    "name": "SUB-CONTRABASS SAX",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines are not part of the model.",
    "source": {"module": "studio/scripts/models/sub_contrabass_sax_model.py",
               "note": "generated by studio/scripts/models/sub_contrabass_sax_model.py from the photo references "
                       "listed in studio/reference/models/sub_contrabass_sax/NOTES.md",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "SUB-CONTRABASS SAX.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
size = [(hi[i] - lo[i]) / rad for i in range(3)]
print("SUB-CONTRABASS SAX.json:", len(out_faces), "faces; box %.2f x %.2f x %.2f of the unit sphere" % tuple(size))
