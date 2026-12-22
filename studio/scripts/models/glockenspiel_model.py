"""Builds the GLOCKENSPIEL low-poly model and writes studio/crates/bf-content/data/models/GLOCKENSPIEL.json.

Made from the photo references in studio/reference/models/glockenspiel/ (see NOTES.md there): an orchestral
glockenspiel in its shallow black case with brass corners: two rows of flat steel bars over dark blue felt, the
naturals in front, the accidentals behind and a little higher, every bar the same width and only its length
different, two holes with their pins in each, and a pair of mallets with brass heads lying across the bars.

The instrument is tipped towards the player so both rows show at ball size, and it carries 19 bars (11 and 8)
where a real one has 30 or more, so each bar is still a bar there.

Axes: x runs from the low bars (left, -x) to the high ones (right, +x) as the player sees it, y is up, z points to the
player (the sprite camera looks from +z). The model is centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: python studio/scripts/models/glockenspiel_model.py
"""

import json
import math
import os
import re

STEEL = (214.0, 226.0, 236.0)
STEEL_SIDE = (120.0, 136.0, 160.0)
FELT = (22.0, 40.0, 84.0)
CASE = (34.0, 32.0, 44.0)
CASE_RIM = (62.0, 58.0, 76.0)
BRASS = (236.0, 188.0, 84.0)
HOLE = (52.0, 62.0, 84.0)
STICK = (232.0, 206.0, 160.0)

TIP = 46.0  # degrees the instrument is tipped towards the player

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
LOW, HIGH = 77, 107  # F5 (as it sounds) to B7
NATURAL = {0, 2, 4, 5, 7, 9, 11}
notes = list(range(LOW, HIGH + 1))
PITCH = 0.118  # one natural to the next
WIDTH = 0.094  # every bar is as wide as every other
THICK = 0.034
FRONT = 0.46  # the naturals' front ends
SPLIT = 0.03  # the gap between the rows
RAISE = 0.05  # the accidentals sit this much higher


def bar_len(m):
    # an octave up is 1 / sqrt(2) as long: only the length makes the note
    return 0.50 * 2.0 ** (-(m - LOW) / 24.0)


naturals = [m for m in notes if m % 12 in NATURAL][:11]
accidentals = [m for m in notes if m % 12 not in NATURAL and m < naturals[-1]]
x_of = {m: (i - (len(naturals) - 1) / 2) * PITCH for i, m in enumerate(naturals)}
XL, XR = x_of[naturals[0]] - PITCH * 0.5, x_of[naturals[-1]] + PITCH * 0.5


def node(m):
    """Where the row's front rail and back rail run under bar `m`: its two nodes, 22.4% from each end."""
    return 0.224 * bar_len(m)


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
BACK_L = min(b[2] for b in bars[:14]) - 0.05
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
face(inner_lo, FELT, 0.0, mid)
face(outer_lo, CASE, 0.1, (0.0, 0.0, 0.0))
for i in range(4):
    j = (i + 1) % 4
    face([outer_lo[i], outer_lo[j], outer_hi[j], outer_hi[i]], CASE, 0.25, (0.0, -0.08, 0.0))
    face([outer_hi[i], outer_hi[j], inner_hi[j], inner_hi[i]], CASE_RIM, 0.35, mid)
    faces_in = [inner_lo[i], inner_lo[j], inner_hi[j], inner_hi[i]]
    c = centroid(faces_in)
    face(faces_in, CASE, 0.0, (c[0] * 2.0, c[1], c[2] * 2.0))
# brass corners
for i, (sx, sz) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
    x, _, z = outer_hi[i]
    g, w = 0.012, 0.085
    x0, x1 = sorted((x + sx * g, x - sx * w))
    z0, z1 = sorted((z + sz * g, z - sz * w))
    box(x0, x1, DEEP - 0.005, RIM_Y + 0.012, z0, z1, BRASS, 0.9)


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
        r = 0.021
        y = up + THICK + 0.001
        face([(cx + r * math.cos(a), y, z + r * math.sin(a)) for a in [math.pi * (i + 0.5) / 3 for i in range(6)]],
             HOLE, 0.0, (cx, -1.0, z))
        box(cx - 0.007, cx + 0.007, y, y + 0.018, z - 0.007, z + 0.007, BRASS, 0.6, skip=("bottom",))


# --- the mallets ----------------------------------------------------------------------------------------------------
def rod(a, b, r, rgb, spec, sides=6):
    ax = unit(sub(b, a))
    u = unit(cross(ax, (0.0, 1.0, 0.0)))
    v = cross(ax, u)
    ring = [(math.cos(2 * math.pi * i / sides) * r, math.sin(2 * math.pi * i / sides) * r) for i in range(sides)]
    pa = [tuple(a[k] + u[k] * p + v[k] * q for k in range(3)) for p, q in ring]
    pb = [tuple(b[k] + u[k] * p + v[k] * q for k in range(3)) for p, q in ring]
    inside = centroid([a, b])
    for i in range(sides):
        j = (i + 1) % sides
        face([pa[i], pa[j], pb[j], pb[i]], rgb, spec, inside)
    face(pa, rgb, spec, inside)
    face(pb, rgb, spec, inside)


def ball(c, r, rgb, spec, rings=5, sides=9):
    pts = []
    for i in range(rings + 1):
        t = math.pi * i / rings
        pts.append([(c[0] + r * math.sin(t) * math.cos(2 * math.pi * j / sides), c[1] + r * math.cos(t),
                     c[2] + r * math.sin(t) * math.sin(2 * math.pi * j / sides)) for j in range(sides)])
    for i in range(rings):
        for j in range(sides):
            q = [pts[i][j], pts[i][(j + 1) % sides], pts[i + 1][(j + 1) % sides], pts[i + 1][j]]
            if i == 0:
                q = [pts[0][0], q[2], q[3]]
            elif i == rings - 1:
                q = [q[0], q[1], pts[rings][0]]
            face(q, rgb, spec, c)


for (hx, hz), (ex, ez) in (((-0.18, -0.10), (0.42, 0.68)), ((0.16, -0.06), (-0.44, 0.68))):
    head = (hx, RAISE + THICK + 0.075, hz)
    end = (ex, 0.10, ez)
    rod(end, head, 0.019, STICK, 0.2)
    ball(head, 0.072, BRASS, 0.9)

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
    "about": "GLOCKENSPIEL: a low-poly orchestral glockenspiel in its case, built by "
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
