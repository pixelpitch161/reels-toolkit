"""Builds the VOICE model and writes studio/crates/bf-content/data/models/VOICE.json.

The VOICE is a pale rose ball with a classic handheld dynamic stage mic standing upright in it. The mic is built from
real photos (studio/reference/models/voice/NOTES.md): its profile was measured in the main photo's pixels (a straight
side view of a stage mic, 469 x 1351 px) and turned round its axis. From the top down: the round mesh grille, a domed
head with rows of wire and dark holes in a diamond weave; the bright silver band round its widest part; the grille's
fuller lower half; the satin silver cup that holds it; the dark charcoal handle, a short upper part, a thin seam and
the long lower part tapering to the foot; and the silver ring of the cable socket round the dark socket face.

Changed for the ball: every radius is drawn 1.12 times life (WIDE), so the grille and the handle read at ball size;
the logo on the handle is left off.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
Built upright, tipped a little towards the camera (TILT), centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: python studio/scripts/models/voice_model.py
"""

import json
import math
import os
import re

# colours, from the photos (lit a little brighter than life, as the other models are)
WIRE = (206.0, 208.0, 216.0)      # the grille's steel wire
HOLE = (96.0, 98.0, 110.0)        # the dark foam seen through the holes
BAND = (238.0, 240.0, 246.0)      # the bright band round the grille's middle
CUP = (190.0, 192.0, 200.0)       # the satin silver cup under the grille
HANDLE = (66.0, 66.0, 74.0)       # the charcoal handle
HANDLE_HI = (94.0, 94.0, 104.0)    # its side towards the light
SEAM = (24.0, 24.0, 28.0)         # the seam between the handle's two parts
RING = (200.0, 202.0, 210.0)      # the socket's silver ring
SOCKET = (30.0, 30.0, 34.0)       # the socket face

faces = []


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    m = math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2)
    return (v[0] / m, v[1] / m, v[2] / m)


def centroid(pts):
    k = len(pts)
    return (sum(p[0] for p in pts) / k, sum(p[1] for p in pts) / k, sum(p[2] for p in pts) / k)


def face(pts, rgb, spec, inside=None, two=False, normal=None):
    """A flat face; its normal points away from `inside` (a point inside the solid), or along `normal`."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    want = normal
    if want is None and inside is not None:
        want = sub(centroid(pts), inside)
    if want is not None and n[0] * want[0] + n[1] * want[1] + n[2] * want[2] < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "two": two})


N = 16  # segments round the mic
OFF = math.pi / N  # half a segment: a flat face looks at the camera


def ring_pt(r, a, y):
    """A point on a circle round the vertical axis; angle 0 faces the camera (+z)."""
    return (r * math.sin(a), y, r * math.cos(a))


def ang(k):
    return OFF + 2 * math.pi * k / N


# --- the main photo's measurements, in its pixels: py down from the photo's top, r the half-width -----------------
# (the mic's axis is at x 232 in the photo; the grille's top at py 30, the band's middle at py 218, the foot at 1330)
WIDE = 1.12  # every radius, for the ball's size


def Y(py):
    return (680.0 - py) / 100.0  # y up, in hundreds of photo pixels


def R(r):
    return WIDE * r / 100.0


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
            face(pts, rgb_of(k, row), spec, inside)
    for cap, (y, r), up in ((cap_top, prof[0], 1), (cap_bottom, prof[-1], -1)):
        if cap and r > 1e-6:
            c = (0.0, y, 0.0)
            for k in range(N):
                face([c, ring_pt(r, ang(k), y), ring_pt(r, ang(k + 1), y)], rgb_of(k, 0), spec, normal=(0, up, 0))


def annulus(py, r_out, r_in, rgb, spec, up):
    """A flat ring facing up (+1) or down (-1)."""
    y = Y(py)
    for k in range(N):
        a, b = ang(k), ang(k + 1)
        face([ring_pt(R(r_out), a, y), ring_pt(R(r_out), b, y), ring_pt(R(r_in), b, y), ring_pt(R(r_in), a, y)],
             rgb, spec, normal=(0, up, 0))


# --- the grille: a woven mesh ball ---------------------------------------------------------------------------------
# The domed head: a sphere of radius 193 px round the band's middle (py 218), a touch flatter (its top is at py 30).
GC, GR, FLAT = 218.0, 193.0, 188.0 / 193.0
DOME = [(GC - FLAT * GR * math.sin(math.radians(d)), GR * math.cos(math.radians(d)))
        for d in (90, 77, 64, 51, 39, 27, 16, 6)]
# The lower half is fuller than a sphere: it stays wide and turns in over its last 40 px to the cup (py 368, r 150).
LOWER = [(GC + 6, 193.0), (GC + 40, 192.0), (GC + 80, 186.0), (GC + 115, 174.0), (GC + 140, 160.0), (GC + 152, 150.0)]


def mesh(rows):
    """Each cell is four triangles round its middle: wire above and below, a hole left and right, so the cells
    join into a diamond weave of silver wire round dark holes."""
    prof = [(Y(py), R(r)) for py, r in rows]
    for row in range(len(prof) - 1):
        (ya, ra), (yb, rb) = prof[row], prof[row + 1]
        inside = (0.0, (ya + yb) / 2, 0.0)
        for k in range(N):
            a, b = ang(k), ang(k + 1)
            a0, b0 = ring_pt(ra, a, ya), ring_pt(ra, b, ya)
            a1, b1 = ring_pt(rb, a, yb), ring_pt(rb, b, yb)
            c = ring_pt((ra + rb) / 2 * 1.01, (a + b) / 2, (ya + yb) / 2)
            if ra > 1e-6:
                face([a0, b0, c], WIRE, 0.5, inside)
            face([b0, b1, c], HOLE, 0.3, inside)
            if rb > 1e-6:
                face([b1, a1, c], WIRE, 0.5, inside)
            face([a1, a0, c], HOLE, 0.3, inside)


mesh(DOME + [(GC - 6, GR * math.cos(math.radians(2)))])
mesh(LOWER)
# between the two halves, under the band: a short plain stretch of grille
lathe([(GC - 6, GR * math.cos(math.radians(2))), (GC + 6, 193.0)], lambda k, row: HOLE, 0.3)

# --- the band: a bright raised ring round the grille's widest part (py 201 to 235, drawn 11 px proud)---------------------
lathe([(196, 192.0), (200, 204.0), (236, 204.0), (240, 192.0)], lambda k, row: BAND, 1.0)

# --- the cup: satin silver, from the grille's foot (r 153) in to the handle (r 133) --------------------------------
lathe([(364, 151.0), (368, 154.0), (386, 147.0), (405, 134.0)], lambda k, row: CUP, 0.9)
annulus(405, 134.0, 131.0, CUP, 0.6, -1)


# --- the handle: charcoal, a short upper part to the seam at py 580, then the long taper to the foot ---------------
def handle(k, row):
    return HANDLE_HI if k in (1, 2) else HANDLE


lathe([(405, 131.0), (500, 129.0), (577, 127.0)], handle, 0.35)
lathe([(577, 127.0), (579, 121.0), (585, 121.0), (587, 125.0)], lambda k, row: SEAM, 0.2)
lathe([(587, 125.0), (800, 116.0), (1050, 104.0), (1316, 90.0)], handle, 0.35)

# --- the foot: the socket's silver ring and the dark socket face inside it -----------------------------------------
lathe([(1316, 90.0), (1330, 88.0)], lambda k, row: RING, 0.9)
annulus(1330, 88.0, 66.0, RING, 0.9, -1)
lathe([(1330, 66.0), (1331, 66.0)], lambda k, row: SOCKET, 0.3, cap_bottom=True)

# --- tip towards the camera, centre, scale, write ---------------------------------------------------------------
TILT = math.radians(10)
ct, st = math.cos(TILT), math.sin(TILT)


def tilt(p):
    # about the x axis: the top (+y) leans towards the camera (+z)
    return (p[0], p[1] * ct - p[2] * st, p[1] * st + p[2] * ct)


for f in faces:
    f["P"] = [list(tilt(p)) for p in f["P"]]
    f["n"] = list(tilt(f["n"]))

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    P = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": False, "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "VOICE: a handheld dynamic stage mic from photos (a woven silver mesh grille with a bright band, a "
             "silver cup, a charcoal tapered handle, the cable socket's ring), built by "
             "studio/scripts/models/voice_model.py, centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "VOICE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/voice_model.py",
               "note": "generated by studio/scripts/models/voice_model.py from photos of a stage mic "
                       "(studio/reference/models/voice/NOTES.md)",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "VOICE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("VOICE.json:", len(out_faces), "faces")
