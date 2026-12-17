"""Builds the VOICE stand-in model and writes studio/crates/bf-content/data/models/VOICE.json.

The VOICE is a new fighter on the try-out workbench (a developer fighter until its move set is picked): a pale ball
with a stage mic standing in it. Until its real model is made from photos, this is a plain low-poly stage mic: a
round silver mesh grille with a bright band round its middle, a flared silver collar, a black handle that tapers
to its foot and the silver ring of the cable socket at the bottom.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
Built upright, tipped a little towards the camera (TILT), centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: python studio/scripts/models/voice_model.py
"""

import json
import math
import os
import re

HANDLE = (34.0, 34.0, 40.0)
HANDLE_HI = (58.0, 58.0, 66.0)
SILVER = (198.0, 200.0, 208.0)
GRILLE = (176.0, 178.0, 188.0)
GRILLE_DARK = (122.0, 124.0, 134.0)
BAND = (222.0, 224.0, 230.0)
SOCKET = (90.0, 92.0, 98.0)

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


def face(pts, rgb, spec, inside=None, two=False):
    """A flat face; its normal points away from `inside` (a point inside the solid)."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    if inside is not None:
        c = centroid(pts)
        d = sub(c, inside)
        if n[0] * d[0] + n[1] * d[1] + n[2] * d[2] < 0:
            n = (-n[0], -n[1], -n[2])
            pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "two": two})


N = 14  # segments round the mic
OFF = math.pi / N  # half a segment: a flat face looks at the camera


def ring_pt(r, a, y):
    """A point on a circle round the vertical axis; angle 0 faces the camera (+z)."""
    return (r * math.sin(a), y, r * math.cos(a))


def ang(k):
    return OFF + 2 * math.pi * k / N


def lathe(profile, rgb_of, spec, cap_top=True, cap_bottom=True):
    """A body of revolution round the vertical axis: `profile` is (y, r) from the bottom up."""
    for row in range(len(profile) - 1):
        (ya, ra), (yb, rb) = profile[row], profile[row + 1]
        inside = (0.0, (ya + yb) / 2, 0.0)
        for k in range(N):
            a, b = ang(k), ang(k + 1)
            pts = [ring_pt(ra, a, ya), ring_pt(ra, b, ya), ring_pt(rb, b, yb), ring_pt(rb, a, yb)]
            if ra < 1e-6:
                pts = [pts[0], pts[2], pts[3]]
            elif rb < 1e-6:
                pts = [pts[0], pts[1], pts[2]]
            face(pts, rgb_of(k, row), spec, inside)
    for cap, (y, r), up in ((cap_bottom, profile[0], -1), (cap_top, profile[-1], 1)):
        if cap and r > 1e-6:
            c = (0.0, y, 0.0)
            for k in range(N):
                face([c, ring_pt(r, ang(k), y), ring_pt(r, ang(k + 1), y)], rgb_of(k, 0), spec, (0.0, y - up, 0.0))


# --- the cable socket at the foot, and the handle tapering up to the collar ------------------------------------
lathe([(-1.00, 0.095), (-0.95, 0.105)], lambda k, row: SOCKET, 0.5)
lathe([(-0.95, 0.105), (-0.90, 0.110)], lambda k, row: SILVER, 0.9, cap_bottom=False)
# the handle: matte black, a lighter stripe down the side the light falls on
lathe([(-0.90, 0.110), (-0.40, 0.128), (0.05, 0.150), (0.12, 0.158)],
      lambda k, row: HANDLE_HI if k in (1, 2) else HANDLE, 0.35, cap_bottom=False)

# --- the collar: a silver cone flaring out to hold the grille ----------------------------------------------------
lathe([(0.12, 0.158), (0.17, 0.185), (0.21, 0.215)], lambda k, row: SILVER, 0.95, cap_bottom=False)

# --- the grille: a mesh ball, darker and lighter panels so it reads as mesh, a bright band round its middle -----
GC, GR = 0.50, 0.32
ROWS = [-80, -62, -44, -26, -9, 9, 26, 44, 62, 80, 90]
GRILLE_P = [(GC + GR * math.sin(math.radians(d)), GR * math.cos(math.radians(d))) for d in ROWS]


def mesh(k, row):
    if row in (4,):  # the band round the middle
        return BAND
    return GRILLE_DARK if (k + row) % 2 else GRILLE


lathe([(GC - GR, 0.0)] + GRILLE_P, mesh, 0.7, cap_top=False, cap_bottom=False)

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
    "about": "VOICE: a stand-in low-poly stage mic (silver mesh grille with a bright band, silver collar, black "
             "handle, cable socket), built by studio/scripts/models/voice_model.py, centred on its bounding box and "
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
    "name": "VOICE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/voice_model.py",
               "note": "generated by studio/scripts/models/voice_model.py (a stand-in for the try-out workbench, no "
                       "photo references)",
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
