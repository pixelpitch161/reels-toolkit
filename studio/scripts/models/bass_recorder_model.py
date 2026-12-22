"""Builds the BASS RECORDER model and writes studio/crates/bf-content/data/models/BASS RECORDER.json.

The BASS RECORDER is the wooden, flute-like recorder (a duct flute), not a tape machine. It is built from real photos
(studio/reference/models/bass_recorder/NOTES.md): its profile was measured in the main photo's pixels (a single-key
baroque bass recorder in F by J. C. Denner, straight from the front, 803 x 1385 px) and turned round its axis. From the
top down: the head joint, the thickest part, with a recorder's BEAK at the top (its round end cut away by a sloping
curve on the back) and the WINDOW on the front, a black slot with the pale sloping labium under it; the turned bulge
of the joint between head and middle, an ivory ring either side; the slimmer middle joint with seven dark finger
holes down the front, the lowest one under ONE brass key (a round pad cup with a short lever up the side); the foot
joint with its turned bulge, an ivory ring, a narrow neck, a bead and the bell flaring to an ivory rim round the dark
bore.

Changed for the ball (it is seen about 42 px long): every radius is drawn WIDE (3.5) times life, the finger holes,
the window and the key larger still so they read; the bocal (the bent brass crook most bass recorders blow through)
is left off and the head is given the direct-blown beak of the smaller recorders, so it reads as a recorder at a
glance.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
Built upright with its front (window, holes) to +z, then turned 20 degrees to the viewer's right (YAW), tipped back
24 degrees so its front faces the light (TILT) and leaned 14 degrees so the beak is up-right and the foot down-left, clear of
the highlight on the ball's glass (LEAN); centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: python studio/scripts/models/bass_recorder_model.py
"""

import json
import math
import os
import re

# colours, from the photos (lit a little brighter than life, as the other models are)
WOOD = (252.0, 214.0, 160.0)      # pale warm pearwood
WOOD_SH = (236.0, 188.0, 132.0)   # its shaded side, a stripe down the side away from the light
CUT = (232.0, 188.0, 132.0)       # the beak's sloping cut, end grain
IVORY = (255.0, 250.0, 234.0)     # the creamy rings
BLACK = (22.0, 18.0, 16.0)        # the window and the windway
LABIUM = (255.0, 242.0, 210.0)    # the labium's pale ramp
HOLE = (40.0, 26.0, 18.0)         # the finger holes
BRASS = (255.0, 200.0, 60.0)      # the key
BORE = (34.0, 22.0, 14.0)         # the dark bore at the foot

raw = []  # (points, rgb, spec, inside point or None, outward normal hint or None)


def add(pts, rgb, spec, inside=None, normal=None):
    raw.append(([tuple(p) for p in pts], rgb, spec, inside, normal))


N = 16  # segments round the recorder
OFF = math.pi / N  # half a segment: a flat face looks at the camera


def ang(k):
    return OFF + 2 * math.pi * k / N


def ring_pt(r, a, y):
    """A point on a circle round the vertical axis; angle 0 faces the camera (+z), +90 degrees is to the right."""
    return (r * math.sin(a), y, r * math.cos(a))


# --- the main photo's measurements, in its pixels: py down from the photo's top, r the half-width -----------------
# (the head's top at py 97, the bell's rim at py 1355: 1258 px long; the head 37 px in radius, the middle 27 to 24)
WIDE = 3.5       # every radius, for the ball's size
RAISE = 8.0      # decals (holes, window, labium) stand this many photo px proud of the wood (0.012 of the unit sphere)


def Y(py):
    return (700.0 - py) / 100.0  # y up, in hundreds of photo pixels


def R(r):
    return WIDE * r / 100.0


def wood(k, row):
    a = math.degrees(ang(k)) % 360
    return WOOD_SH if 250 < a < 305 else WOOD


def lathe(profile, rgb_of, spec, cap_top=False, cap_bottom=False):
    """A body of revolution round the vertical axis: `profile` is (py, r) in photo pixels from the top down."""
    prof = [(Y(py), R(r)) for py, r in profile]
    for row in range(len(prof) - 1):
        (ya, ra), (yb, rb) = prof[row], prof[row + 1]
        inside = (0.0, (ya + yb) / 2, 0.0)
        for k in range(N):
            a, b = ang(k), ang(k + 1)
            pts = [ring_pt(ra, a, ya), ring_pt(ra, b, ya), ring_pt(rb, b, yb), ring_pt(rb, a, yb)]
            if ra < 1e-6:
                pts = [pts[0], pts[2], pts[3]]
            elif rb < 1e-6:
                pts = [pts[0], pts[1], pts[2]]
            add(pts, rgb_of(k, row), spec, inside)
    for cap, (y, r), up in ((cap_top, prof[0], 1), (cap_bottom, prof[-1], -1)):
        if cap and r > 1e-6:
            c = (0.0, y, 0.0)
            for k in range(N):
                add([c, ring_pt(r, ang(k), y), ring_pt(r, ang(k + 1), y)], rgb_of(k, 0), spec, normal=(0, up, 0))


def annulus(py, r_out, r_in, rgb, spec, up):
    """A flat ring facing up (+1) or down (-1)."""
    y = Y(py)
    for k in range(N):
        a, b = ang(k), ang(k + 1)
        add([ring_pt(R(r_out), a, y), ring_pt(R(r_out), b, y), ring_pt(R(r_in), b, y), ring_pt(R(r_in), a, y)],
            rgb, spec, normal=(0, up, 0))


def clip(poly, u, keep_above):
    """The part of a convex polygon (u, v) with u >= u (keep_above) or u <= u."""
    out = []
    for i in range(len(poly)):
        a, b = poly[i], poly[(i + 1) % len(poly)]
        ia = (a[0] >= u) if keep_above else (a[0] <= u)
        ib = (b[0] >= u) if keep_above else (b[0] <= u)
        if ia:
            out.append(a)
        if ia != ib:
            t = (u - a[0]) / (b[0] - a[0])
            out.append((u, a[1] + t * (b[1] - a[1])))
    return out


def wrapped(outline, a0, py0, r_life, rgb, spec, strip=6.0):
    """A decal lying on the cylinder of radius r_life (photo px) RAISE px proud: `outline` is a convex (u, v) in
    photo px, u round the surface to the right, v down the axis, about the point at angle a0 and height py0. It is cut
    into strips at most `strip` px wide, so it follows the curve and stays on the wood."""
    rr = R(r_life) + R(RAISE) / WIDE
    u0, u1 = min(u for u, v in outline), max(u for u, v in outline)
    m = max(1, int(math.ceil((u1 - u0) / strip)))
    for i in range(m):
        part = clip(clip(outline, u0 + (u1 - u0) * i / m, True), u0 + (u1 - u0) * (i + 1) / m, False)
        if len(part) < 3:
            continue
        pts = []
        for u, v in part:
            a = a0 + WIDE * u / (rr * 100.0)   # the outline is drawn at the same WIDE scale as the radii
            pts.append(ring_pt(rr, a, Y(py0 + v)))
        add(pts, rgb, spec, normal=ring_pt(1.0, a0 + WIDE * (sum(u for u, v in part) / len(part)) / (rr * 100.0), 0.0))


def disc(a0, py0, r_life, rad, rgb, spec, sides=8):
    # (the outline's u is drawn WIDE like the radii, its v is not: round on the drawn recorder)
    wrapped([(rad * math.cos(2 * math.pi * (i + 0.5) / sides), WIDE * rad * math.sin(2 * math.pi * (i + 0.5) / sides))
             for i in range(sides)], a0, py0, r_life, rgb, spec)


# --- the head joint: the beak at the top, then the window, down to the bead above the joint --------------------------
HEAD = [(97, 22.0), (102, 27.0), (114, 31.0), (140, 35.0), (175, 39.0), (190, 40.0), (196, 41.0), (205, 40.0), (300, 39.0),
        (400, 38.0), (420, 38.0)]
lathe(HEAD, wood, 0.45, cap_top=True)
BEAK_TOP, BEAK_LOW = 97.0, 290.0   # the cut on the back runs from the top down to here


def beak_cut(p):
    """The beak: everything behind a plane that rises from the back at BEAK_LOW to just in front of the axis at the
    top is cut away (moved forward onto the plane)."""
    py = 700.0 - p[1] * 100.0
    if py > BEAK_LOW:
        return p, False
    t = (BEAK_LOW - py) / (BEAK_LOW - BEAK_TOP)
    zc = R(40.0) * (-1.0 + 1.4 * t)           # from the back of the head up to 0.4 r in front of the axis
    if p[2] < zc:
        return (p[0], p[1], zc), True
    return p, False


# the window: a black slot 0.6 of the head wide, nearly as tall, with the pale labium sloping down from its lower edge
W = 0.6 * 40.0
wrapped([(-W, 0), (W, 0), (W, 92), (-W, 92)], 0.0, 206.0, 40.0, BLACK, 0.1)
wrapped([(-W, 92), (W, 92), (W * 0.7, 160), (0, 190), (-W * 0.7, 160)], 0.0, 206.0, 40.0, LABIUM, 0.3)

# --- the joint between head and middle: an ivory ring, the turned bulge, an ivory ring ----------------------------
IV = lambda k, row: IVORY
lathe([(420, 38.0), (420, 45.0), (456, 45.0), (456, 41.0)], IV, 0.6)
lathe([(456, 41.0), (490, 46.0), (520, 46.0), (550, 41.0)], wood, 0.45)
lathe([(550, 41.0), (550, 43.0), (586, 43.0), (586, 30.0)], IV, 0.6)

# --- the middle joint: slimmer, the seven finger holes down its front -------------------------------------------
MID = [(586, 30.0), (700, 29.0), (850, 29.0), (1000, 28.0), (1046, 28.0)]
lathe(MID, wood, 0.45)
HOLES = [(630, 8.5), (698, 8.5), (766, 8.5), (864, 8.5), (932, 8.5), (1000, 8.0)]   # (py, radius) in photo px


def mid_r(py):
    for (pa, ra), (pb, rb) in zip(MID, MID[1:]):
        if pa <= py <= pb:
            return ra + (rb - ra) * (py - pa) / (pb - pa)
    return MID[-1][1]


for py, rad in HOLES:
    disc(0.0, py, mid_r(py), rad, HOLE, 0.1)

# --- the foot joint: the bulge (the key's pad sits on it), an ivory ring, the neck, a bead, the bell flare --------
FOOT = [(1046, 27.0), (1046, 34.0), (1070, 38.0), (1100, 38.0), (1130, 34.0), (1140, 31.0)]
lathe(FOOT, wood, 0.45)
lathe([(1140, 31.0), (1140, 35.0), (1172, 35.0), (1172, 24.0)], IV, 0.6)
lathe([(1172, 24.0), (1200, 22.0), (1240, 22.0), (1280, 27.0),
       (1300, 34.0), (1320, 42.0)], wood, 0.45)
lathe([(1320, 42.0), (1338, 47.0), (1352, 48.0), (1355, 45.0)], IV, 0.6)
annulus(1355, 45.0, 34.0, IVORY, 0.4, -1)
lathe([(1355, 34.0), (1340, 33.0)], lambda k, row: BORE, 0.1, cap_top=False)
annulus(1340, 33.0, 0.0, BORE, 0.1, -1)

# --- the key: the seventh hole under a round brass pad cup on the bulge, a short lever up the right side ----------
KEY_PY = 1090.0
KEY_A = math.radians(14)
disc(KEY_A, KEY_PY, 38.0, 16.0, BRASS, 0.9, sides=10)
disc(KEY_A, KEY_PY, 38.0 + 3.0, 9.0, (246.0, 206.0, 96.0), 1.0, sides=10)   # the cup's raised middle
# the lever: from the pad up to the middle joint, on the right of the front, then a touch-piece
lev_a = math.radians(32)
wrapped([(-5, 0), (5, 0), (5, 60), (-5, 60)], lev_a, 990.0, 27.0 + 2.0, BRASS, 0.9)
wrapped([(-11, -14), (11, -14), (11, 6), (-11, 6)], lev_a, 990.0, 27.0 + 2.5, BRASS, 0.9)
wrapped([(-5, 0), (5, 0), (5, 30), (-5, 30)], (lev_a + KEY_A) * 0.5, 1050.0, 38.0 + 1.0, BRASS, 0.9)

# --- finish: cut the beak, find each face's outward normal ----------------------------------------------------------


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(v):
    return math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2)


def centroid(pts):
    k = len(pts)
    return (sum(p[0] for p in pts) / k, sum(p[1] for p in pts) / k, sum(p[2] for p in pts) / k)


def best_normal(pts):
    """Newell's normal of a (planar or nearly planar) polygon."""
    nx = ny = nz = 0.0
    for i in range(len(pts)):
        a, b = pts[i], pts[(i + 1) % len(pts)]
        nx += (a[1] - b[1]) * (a[2] + b[2])
        ny += (a[2] - b[2]) * (a[0] + b[0])
        nz += (a[0] - b[0]) * (a[1] + b[1])
    return (nx, ny, nz)


faces = []
cut_faces = 0
for pts, rgb, spec, inside, hint in raw:
    new, cut_any, all_cut = [], False, True
    for p in pts:
        q, c = beak_cut(p)
        new.append(q)
        cut_any |= c
        all_cut &= c
    # drop points that the cut made coincide
    clean = []
    for p in new:
        if not clean or norm(sub(p, clean[-1])) > 1e-7:
            clean.append(p)
    if len(clean) > 2 and norm(sub(clean[0], clean[-1])) < 1e-7:
        clean.pop()
    if len(clean) < 3:
        continue
    n = best_normal(clean)
    if norm(n) < 1e-9:
        continue
    n = tuple(c / norm(n) for c in n)
    if all_cut:
        # wholly on the cut plane: it is the beak's sloping face; its outside is up and back
        want, rgb, spec = (0.0, 1.0, -1.4 * R(40.0) / ((BEAK_LOW - BEAK_TOP) / 100.0)), CUT, 0.3
        cut_faces += 1
    elif hint is not None:
        want = hint
    else:
        want = sub(centroid(clean), inside)
    if n[0] * want[0] + n[1] * want[1] + n[2] * want[2] < 0:
        n = (-n[0], -n[1], -n[2])
        clean = clean[::-1]
    faces.append({"P": clean, "rgb": rgb, "spec": spec, "n": n, "two": False})

# the windway: its dark slot on the cut, just behind the beak's tip
zt = R(40.0) * 0.25
slope_n = (0.0, 1.0, -1.4 * R(40.0) / ((BEAK_LOW - BEAK_TOP) / 100.0))
sl = norm(slope_n)
slope_n = tuple(c / sl for c in slope_n)
lift = R(RAISE) / WIDE
ww = []
for (x, py) in ((-0.55, 100.0), (0.55, 100.0), (0.55, 112.0), (-0.55, 112.0)):
    t = (BEAK_LOW - py) / (BEAK_LOW - BEAK_TOP)
    p = (x * R(30.0), Y(py), R(40.0) * (-1.0 + 1.4 * t))
    ww.append(tuple(p[i] + lift * slope_n[i] for i in range(3)))
n = tuple(c / norm(best_normal(ww)) for c in best_normal(ww))
if sum(n[i] * slope_n[i] for i in range(3)) < 0:
    n, ww = tuple(-c for c in n), ww[::-1]
faces.append({"P": ww, "rgb": BLACK, "spec": 0.1, "n": n, "two": False})

# --- pose: turn, tip, lean; centre, scale, write ----------------------------------------------------------------
YAW, TILT, LEAN = math.radians(20), math.radians(-24), math.radians(-14)


def pose(p):
    x, y, z = p
    # turn about y: the front (+z) turns towards the viewer's right (+x)
    x, z = x * math.cos(YAW) + z * math.sin(YAW), -x * math.sin(YAW) + z * math.cos(YAW)
    # tip about x: a positive TILT leans the top (+y) towards the camera (+z)
    y, z = y * math.cos(TILT) - z * math.sin(TILT), y * math.sin(TILT) + z * math.cos(TILT)
    # lean about z: the top goes to the left
    x, y = x * math.cos(LEAN) - y * math.sin(LEAN), x * math.sin(LEAN) + y * math.cos(LEAN)
    return (x, y, z)


for f in faces:
    f["P"] = [pose(p) for p in f["P"]]
    f["n"] = pose(f["n"])

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    P = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": False, "gid": 2, "n": list(f["n"]), "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "BASS RECORDER: a pearwood bass recorder from photos (the wooden duct flute: a beak and a black window "
             "with its pale labium on the thick head joint, ivory rings, seven finger holes down the slimmer middle "
             "joint, the lowest under one brass key, a turned foot with a bell flare), built by "
             "studio/scripts/models/bass_recorder_model.py, centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "BASS RECORDER",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/bass_recorder_model.py",
               "note": "generated by studio/scripts/models/bass_recorder_model.py from photos of bass recorders "
                       "(studio/reference/models/bass_recorder/NOTES.md)",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BASS RECORDER.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BASS RECORDER.json:", len(out_faces), "faces,", cut_faces, "on the beak's cut")
