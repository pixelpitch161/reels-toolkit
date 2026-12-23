"""Builds the GLOCKENSPIEL low-poly model and writes studio/crates/bf-content/data/models/GLOCKENSPIEL.json.

Made from the photo references in studio/reference/models/glockenspiel/ (see NOTES.md there): a concert glockenspiel
in its open case, after the Deagan (dark wood, metal corners, a latch and a leather handle on the front, bars over
red-brown felt rails) with the plan of the Malletech (a trapezoid, deep at the low end): two rows of flat steel bars,
the naturals in front, the accidentals behind and a step higher in twos and threes, every bar as wide as the others
and only its length different, two holes with their pins in each, 22.4% from its ends.

It carries 13 bars, one octave (8 and 5), where a real one has about 30: at ball size more of them turn to grey
noise. They are drawn wider for their length than in life, the case is deeper, and the whole is tipped towards the
player so both rows face the camera.

Axes: x runs from the low bars (left, -x) to the high ones (right, +x) as the player sees it, y is up, z points to the
player (the sprite camera looks from +z). The model is centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: python studio/scripts/models/glockenspiel_model.py
"""

import json
import math
import os
import re

STEEL = (224.0, 232.0, 240.0)
STEEL_SIDE = (112.0, 126.0, 150.0)
WELL = (30.0, 22.0, 30.0)
FELT = (178.0, 62.0, 40.0)
CASE = (92.0, 48.0, 34.0)
CASE_RIM = (150.0, 88.0, 56.0)
NICKEL = (240.0, 206.0, 120.0)
LEATHER = (44.0, 28.0, 28.0)
HOLE = (138.0, 150.0, 172.0)

TIP = 52.0  # degrees the instrument is tipped towards the player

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


def face(pts, rgb, spec, inside, two=False):
    """A flat face; its normal points away from `inside` (a point inside the solid)."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    d = sub(centroid(pts), inside)
    if n[0] * d[0] + n[1] * d[1] + n[2] * d[2] < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [tuple(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": n, "two": two})


def box8(c, rgb, spec, skip=(), top=None):
    """A solid from 8 corners: c[0..3] the bottom ring, c[4..7] the top ring, in the same order. `top` colours the top
    face on its own."""
    inside = centroid(c)
    sides = {"top": [c[4], c[5], c[6], c[7]], "bottom": [c[0], c[1], c[2], c[3]]}
    for i in range(4):
        j = (i + 1) % 4
        sides["s%d" % i] = [c[i], c[j], c[4 + j], c[4 + i]]
    for name, pts in sides.items():
        if name not in skip:
            face(pts, top if name == "top" and top else rgb, spec, inside)


def ring4(x0, x1, z0, z1, y):
    return [(x0, y, z0), (x1, y, z0), (x1, y, z1), (x0, y, z1)]


def box(x0, x1, y0, y1, z0, z1, rgb, spec, skip=(), top=None):
    box8(ring4(x0, x1, z0, z1, y0) + ring4(x0, x1, z0, z1, y1), rgb, spec, skip, top)


# --- the two rows ------------------------------------------------------------------------------------------------
LOW, HIGH = 72, 84  # one octave, C to C
NATURAL = {0, 2, 4, 5, 7, 9, 11}
notes = list(range(LOW, HIGH + 1))
PITCH = 0.150  # one natural to the next
WIDTH = 0.116  # every bar is as wide as every other
THICK = 0.036
FRONT = 0.50  # the naturals' front ends
SPLIT = 0.035  # the gap between the rows
RAISE = 0.06  # the accidentals sit this much higher


def bar_len(m):
    # an octave up is 1 / sqrt(2) as long: only the length makes the note
    return 0.58 * 2.0 ** (-(m - LOW) / 20.0)


naturals = [m for m in notes if m % 12 in NATURAL]
accidentals = [m for m in notes if m % 12 not in NATURAL and m < naturals[-1]]
x_of = {m: (i - (len(naturals) - 1) / 2) * PITCH for i, m in enumerate(naturals)}
XL, XR = x_of[naturals[0]] - PITCH * 0.5, x_of[naturals[-1]] + PITCH * 0.5


def back_of(x):
    """The back ends of the naturals at `x`, a smooth line."""
    u = (x - x_of[naturals[0]]) / (x_of[naturals[-1]] - x_of[naturals[0]])
    m = naturals[0] + u * (naturals[-1] - naturals[0])
    return FRONT - bar_len(m)


bars = []
for m in naturals:
    bars.append((m, x_of[m], FRONT - bar_len(m), FRONT, 0.0))
for m in accidentals:
    x = (x_of[m - 1] + x_of[m + 1]) / 2
    front = back_of(x) - SPLIT
    bars.append((m, x, front - bar_len(m) * 0.94, front, RAISE))

# --- the case: a shallow tray, deep at the low end, shallow at the high end -----------------------------------------
BACK_L = back_of(XL) - SPLIT - bar_len(LOW + 1) * 0.94 - 0.05
BACK_R = back_of(XR) - SPLIT - bar_len(naturals[-1]) * 0.94 - 0.05
FRONT_Z = FRONT + 0.05
WALL = 0.045
FLOOR_Y, RIM_Y, DEEP = -0.05, 0.03, -0.17


def trapezoid(grow, y):
    return [(XL - 0.02 - grow, y, BACK_L - grow), (XR + 0.02 + grow, y, BACK_R - grow),
            (XR + 0.02 + grow, y, FRONT_Z + grow), (XL - 0.02 - grow, y, FRONT_Z + grow)]


outer_lo, outer_hi = trapezoid(WALL, DEEP), trapezoid(WALL, RIM_Y)
inner_hi, inner_lo = trapezoid(0.0, RIM_Y), trapezoid(0.0, FLOOR_Y)
mid = (0.0, DEEP + 0.02, 0.0)
face(inner_lo, WELL, 0.0, mid)
face(outer_lo, CASE, 0.1, (0.0, 0.0, 0.0))
for i in range(4):
    j = (i + 1) % 4
    face([outer_lo[i], outer_lo[j], outer_hi[j], outer_hi[i]], CASE, 0.25, (0.0, -0.08, 0.0))
    face([outer_hi[i], outer_hi[j], inner_hi[j], inner_hi[i]], CASE_RIM, 0.35, mid)
    faces_in = [inner_lo[i], inner_lo[j], inner_hi[j], inner_hi[i]]
    c = centroid(faces_in)
    face(faces_in, CASE, 0.0, (c[0] * 2.0, c[1], c[2] * 2.0))
# the felt rails the bars lie on, under their nodes
XA, XB = x_of[naturals[0]], x_of[naturals[-1]]


def rail(za, zb, y):
    r = 0.026
    lo = [(XL, y - 0.03, za - r), (XR, y - 0.03, zb - r), (XR, y - 0.03, zb + r), (XL, y - 0.03, za + r)]
    box8(lo + [(p[0], y, p[2]) for p in lo], FELT, 0.0, skip=("bottom",))


LA, LB = bar_len(naturals[0]), bar_len(naturals[-1])
rail(FRONT - 0.224 * LA, FRONT - 0.224 * LB, 0.0)
rail(FRONT - 0.776 * LA, FRONT - 0.776 * LB, 0.0)
BA, BB = back_of(XA) - SPLIT, back_of(XB) - SPLIT
rail(BA - 0.21 * LA, BB - 0.21 * LB, RAISE)
rail(BA - 0.73 * LA, BB - 0.73 * LB, RAISE)

# the latch and the handle on the front
zf = FRONT_Z + WALL
box(0.30, 0.38, DEEP + 0.05, RIM_Y + 0.006, zf, zf + 0.02, NICKEL, 0.9)
for x0, x1, y0, y1 in ((-0.24, -0.20, -0.12, -0.03), (0.06, 0.10, -0.12, -0.03), (-0.24, 0.10, -0.15, -0.11)):
    box(x0, x1, y0, y1, zf, zf + 0.035, LEATHER, 0.3)
# metal corners
for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
    x, _, z = outer_hi[i]
    g, w = 0.012, 0.085
    x0, x1 = sorted((x + sx * g, x - sx * w))
    z0, z1 = sorted((z + sz * g, z - sz * w))
    box(x0, x1, DEEP - 0.005, RIM_Y + 0.012, z0, z1, NICKEL, 0.9)


# --- the bars: a flat plate with a bevelled long edge, two holes with a pin in each -----------------------------------
def shade(rgb, k):
    f = 1.0 + 0.035 * math.sin(k * 2.399)
    return tuple(round(min(255.0, c * f), 1) for c in rgb)


for k, (m, cx, z0, z1, up) in enumerate(bars):
    w = WIDTH / 2
    lo = ring4(cx - w, cx + w, z0, z1, up)
    hi = ring4(cx - w * 0.80, cx + w * 0.80, z0 + 0.006, z1 - 0.006, up + THICK)
    box8(lo + hi, shade(STEEL_SIDE, k), 0.6, skip=("bottom",), top=shade(STEEL, k))
    n = 0.224 * (z1 - z0)
    for z in (z0 + n, z1 - n):
        r = 0.022
        y = up + THICK + 0.001
        face([(cx + r * math.cos(a), y, z + r * math.sin(a)) for a in [math.pi * (i + 0.5) / 3 for i in range(6)]],
             HOLE, 0.0, (cx, -1.0, z))
        box(cx - 0.007, cx + 0.007, y, y + 0.008, z - 0.007, z + 0.007, STEEL, 0.6, skip=("bottom",))


# --- tip it towards the player, centre, scale, write -------------------------------------------------------------------
ct, st = math.cos(math.radians(TIP)), math.sin(math.radians(TIP))


def tip(p):
    return (p[0], p[1] * ct - p[2] * st, p[1] * st + p[2] * ct)


for f in faces:
    f["P"] = [tip(p) for p in f["P"]]
    f["n"] = tip(f["n"])

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

doc = {
    "about": "GLOCKENSPIEL: a low-poly concert glockenspiel in its open case, built by "
             "studio/scripts/models/glockenspiel_model.py, centred on its bounding box and scaled to fit a unit sphere",
    "faces": [{"P": [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]], "emit": False, "gid": 2,
               "n": list(f["n"]), "rgb": [float(c) for c in f["rgb"]], "spec": f["spec"], "two": f["two"]} for f in faces],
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
    "name": "GLOCKENSPIEL",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/glockenspiel_model.py",
               "note": "generated by studio/scripts/models/glockenspiel_model.py from the photo references in "
                       "studio/reference/models/glockenspiel/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "GLOCKENSPIEL.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("GLOCKENSPIEL.json:", len(faces), "faces")
