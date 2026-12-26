"""Builds the VIBRAPHONE low-poly model and writes studio/crates/bf-content/data/models/VIBRAPHONE.json.

Made from the photo references in studio/reference/models/vibraphone/ (see NOTES.md there): a concert vibraphone in the
fighter's own colours. Rose-anodised aluminium bars in two rows (naturals in front, accidentals behind), aligned on
their inner ends along a cream damper felt and tapering on the outside; bright aluminium resonator tubes under them in
an arch (the front row falling from the low end, the back row rising again to the high end, as the audience sees it); a
near-black frame with end boxes, the motor with its fan on the high one; legs on wheels; and one long pedal bar on its
rod near the floor. The mallets are not part of the model: the picture code draws them.

Axes: x runs low (left, -x) to high (right, +x) as the player sees it, y is up, z points to the viewer (the sprite
camera looks from +z). The model is centred on its bounding box, moved up a little (LIFT) so that its pedal stands clear
of the health number, and scaled to 1.18 times (FILL) what would fit a unit sphere: its corners are its far points, and
turned as the fighter turns it (view -10, swing 8) it still lies inside the glass.

Standard library only. Run: python studio/scripts/models/vibraphone_model.py
"""

import json
import math
import os
import re

# the bars: the fighter's rose gold (244, 184, 160) and its dark (138, 90, 78)
ROSE = (250.0, 178.0, 150.0)
ROSE_GLINT = (255.0, 220.0, 198.0)
ROSE_LOW = (206.0, 128.0, 104.0)
ROSE_END = (184.0, 106.0, 86.0)
ROSE_SIDE = (138.0, 90.0, 78.0)
# aluminium, painted on (the renderer's light leaves an upright silver face dull grey)
ALU_WHITE = (236.0, 242.0, 248.0)
ALU_LIGHT = (196.0, 210.0, 226.0)
ALU_MID = (152.0, 168.0, 192.0)
ALU_DARK = (84.0, 98.0, 126.0)
ALU_SHADE = (66.0, 76.0, 100.0)
BLACK = (52.0, 42.0, 40.0)
BLACK_LIT = (70.0, 60.0, 62.0)
DECK = (34.0, 24.0, 26.0)
WHEEL = (26.0, 22.0, 26.0)
FELT = (250.0, 236.0, 204.0)

FILL = 1.18  # the radius of its bounding sphere
LIFT = 0.06  # how far it sits above the middle, before the scaling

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


def face(pts, rgb, spec=0.0, inside=None, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid)."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    if inside is not None:
        d = sub(centroid(pts), inside)
        if n[0] * d[0] + n[1] * d[1] + n[2] * d[2] < 0:
            n = (-n[0], -n[1], -n[2])
            pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "emit": emit})


def box8(c, rgb, spec=0.0, skip=(), emit=False, colours=None):
    """A hexahedron from 8 corners: c[0..3] the bottom ring, c[4..7] the top ring, in the same order. `colours` gives
    single sides their own colour. Side names: s0 = back, s1 = right, s2 = front, s3 = left, for a ring that starts at
    the back left corner and runs to the back right."""
    inside = centroid(c)
    sides = {"top": [c[4], c[5], c[6], c[7]], "bottom": [c[0], c[1], c[2], c[3]]}
    for i in range(4):
        j = (i + 1) % 4
        sides["s%d" % i] = [c[i], c[j], c[4 + j], c[4 + i]]
    for name, pts in sides.items():
        if name not in skip:
            face(pts, (colours or {}).get(name, rgb), spec, inside, emit)


def box(x0, x1, y0, y1, z0, z1, rgb, spec=0.0, skip=(), emit=False, colours=None):
    """An axis-aligned box."""
    c = [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1), (x0, y1, z0), (x1, y1, z0), (x1, y1, z1), (x0, y1, z1)]
    box8(c, rgb, spec, skip, emit, colours)


# --- the sloped bed of bars -------------------------------------------------------------------------------------
N = 8  # naturals, F to F: one octave stands for three
SHARPS = (0, 1, 2, 4, 5)  # the accidentals sit after these naturals: 3 and 2, as on the real one
PITCH = 0.158
BAR_W = (0.117, 0.110)  # low, high
LONG, SHORT = 0.48, 0.27
MID_GAP = 0.055  # the damper felt lies in it
SLOPE = math.radians(27.0)
Y0, Z0 = 1.05, 0.0  # the middle line of the bed
THICK = 0.04
SS, CS = math.sin(SLOPE), math.cos(SLOPE)
XL = -PITCH * N / 2
XR = -XL


def bed(x, d, h):
    """A point on the bed: `d` from its middle line to the back, `h` above it."""
    return (x, Y0 + d * SS + h * CS, Z0 - d * CS + h * SS)


def t_of(x):
    return min(1.0, max(0.0, (x - XL) / (XR - XL)))


def length(x):
    # the outer edge falls faster at the low end
    return SHORT + (LONG - SHORT) * (1 - t_of(x)) ** 1.25


def slab(x0, x1, d0a, d0b, d1a, d1b, h0, h1, rgb, spec=0.0, skip=(), emit=False, colours=None):
    """A slab on the bed: from d0 (front) to d1 (back), each given at x0 and at x1."""
    c = [bed(x0, d1a, h0), bed(x1, d1b, h0), bed(x1, d0b, h0), bed(x0, d0a, h0),
         bed(x0, d1a, h1), bed(x1, d1b, h1), bed(x1, d0b, h1), bed(x0, d0a, h1)]
    box8(c, rgb, spec, skip, emit, colours)


def bar(cx, w, d0, d1, h, k):
    """One metal bar from d0 to d1: a bevel round its top, lit on the left and dark on the right, and its top in three
    painted lengths, the glint one line of light over the whole row."""
    x0, x1 = cx - w / 2, cx + w / 2
    t, e = h + THICK, 0.014
    low = [bed(x0, d1, h), bed(x1, d1, h), bed(x1, d0, h), bed(x0, d0, h)]
    rim = [bed(x0, d1, t - e), bed(x1, d1, t - e), bed(x1, d0, t - e), bed(x0, d0, t - e)]
    top = [bed(x0 + e, d1 - e, t), bed(x1 - e, d1 - e, t), bed(x1 - e, d0 + e, t), bed(x0 + e, d0 + e, t)]
    inside = bed(cx, (d0 + d1) / 2, h)
    for i, (side, bevel) in enumerate(((ROSE_SIDE, ROSE), (ROSE_SIDE, ROSE_LOW), (ROSE_END, ROSE_LOW),
                                       (ROSE_SIDE, ROSE_GLINT))):
        j = (i + 1) % 4
        face([low[i], low[j], rim[j], rim[i]], side, 0.0, inside)
        face([rim[i], rim[j], top[j], top[i]], bevel, 0.0, inside)
    g = 0.52 + 0.14 * k / (N - 1)
    a0, a1 = d0 + e, d1 - e
    cuts = [0.0, g, g + 0.22, 1.0]
    for i, col in enumerate((ROSE, ROSE_GLINT, ROSE)):
        a, b = a0 + (a1 - a0) * cuts[i], a0 + (a1 - a0) * cuts[i + 1]
        # the glint lies aslant over the bar
        sa, sb = (0.0 if i == 0 else 0.016), (0.0 if i == 2 else 0.016)
        face([bed(x0 + e, a - sa, t), bed(x1 - e, a + sa, t), bed(x1 - e, b + sb, t), bed(x0 + e, b - sb, t)], col, 0.0,
             bed(cx, a, -9))


OVER, OVER_BACK = 0.06, 0.005  # the bars reach this far out over the rails, front and back
RAIL_H = 0.08
# the dark deck under the bars: gaps between bars are shadow, not holes
lx, rx = XL - 0.02, XR + 0.02
slab(lx, rx, OVER - length(lx), OVER - length(rx), length(lx) * 0.94 - OVER_BACK, length(rx) * 0.94 - OVER_BACK,
     -0.05, 0.0, DECK, 0.0)
naturals = []
for i in range(N):
    cx = XL + PITCH * (i + 0.5)
    w = BAR_W[0] + (BAR_W[1] - BAR_W[0]) * i / (N - 1)
    naturals.append((cx, w))
    bar(cx, w, -MID_GAP / 2 - length(cx), -MID_GAP / 2, 0.02, i)
for i in SHARPS:
    cx = XL + PITCH * (i + 1)
    w = BAR_W[0] + (BAR_W[1] - BAR_W[0]) * i / (N - 1)
    bar(cx, w, MID_GAP / 2, MID_GAP / 2 + length(cx) * 0.94, 0.05, i)


def post(x, d, h):
    """A cord post between two bars: a stub with a silver head."""
    q = 0.011
    slab(x - q, x + q, d - q, d - q, d + q, d + q, 0.0, h, ALU_MID, 0.0, skip=("bottom",), colours={"top": ALU_LIGHT},
         emit=True)


for i in range(N + 1):
    x = XL + PITCH * i
    post(x, -MID_GAP / 2 - length(x) * 0.78, 0.03)
for i in (0, 1, 2, 5, 6):
    x = XL + PITCH * (i + 0.5)
    post(x, MID_GAP / 2 + length(x) * 0.74, 0.05)


def mouth(i):
    """Where the back row has no bar: a tube's mouth in the deck, the motor's axle across it and the fan half open."""
    cx, d, r = XL + PITCH * (i + 1), MID_GAP / 2 + length(XL + PITCH * (i + 1)) * 0.42, 0.062

    def ring(k, q, h):
        return [bed(cx + k * math.cos(math.radians(36 * j)), d + q * math.sin(math.radians(36 * j)), h) for j in
                range(10)]

    under = bed(cx, d, -9)
    face(ring(r, r, 0.004), ALU_MID, 0.0, under, True)
    face(ring(r * 0.78, r * 0.78, 0.006), DECK, 0.0, under, True)
    face(ring(r * 0.72, r * 0.58, 0.008), ALU_WHITE, 0.0, under, True)
    slab(cx - PITCH * 0.5, cx + PITCH * 0.5, d - 0.008, d - 0.008, d + 0.008, d + 0.008, 0.004, 0.014, ALU_MID, 0.0,
         skip=("bottom",), emit=True)


mouth(3)
# the damper felt between the rows
slab(XL, XR, -MID_GAP / 2, -MID_GAP / 2, MID_GAP / 2, MID_GAP / 2, 0.0, 0.05, FELT, 0.0, skip=("bottom",), emit=True)

# --- rails and end boxes ----------------------------------------------------------------------------------------


def rail(sign):
    """The side rail under the outer ends of the bars, front (-1) or back (1)."""
    pts = [bed(x, OVER - length(x) if sign < 0 else length(x) * 0.94 - OVER_BACK - 0.03, 0.0) for x in (lx, rx)]
    (xa, ya, za), (xb, yb, zb) = pts
    t = 0.03
    c = [(xa, ya - RAIL_H, za - t), (xb, yb - RAIL_H, zb - t), (xb, yb - RAIL_H, zb + t), (xa, ya - RAIL_H, za + t),
         (xa, ya, za - t), (xb, yb, zb - t), (xb, yb, zb + t), (xa, ya, za + t)]
    box8(c, BLACK, 0.2, colours={"top": BLACK_LIT})


rail(-1)
rail(1)
END_W = (0.06, 0.23)


def end_box(x0, x1, d0, d1, drop):
    """An end box across the bed's end, its top level with the bars."""
    a, b = bed(0, d0, 0.03), bed(0, d1, 0.03)
    low = a[1] - drop
    c = [(x0, low + 0.10, b[2]), (x1, low + 0.10, b[2]), (x1, low, a[2]), (x0, low, a[2]),
         (x0, b[1], b[2]), (x1, b[1], b[2]), (x1, a[1], a[2]), (x0, a[1], a[2])]
    box8(c, BLACK, 0.2, colours={"top": BLACK_LIT})
    # aluminium corner strips along the front edges, top and bottom
    for y in (a[1] - 0.012, low):
        box(x0 - 0.002, x1 + 0.002, y, y + 0.016, a[2] - 0.02, a[2] + 0.003, ALU_MID, 0.0, emit=True)
    # the pad's edge: a dark line across the top
    m0, m1 = bed(0, d0 + 0.10, 0.032), bed(0, d0 + 0.115, 0.032)
    face([(x0, m0[1], m0[2]), (x1, m0[1], m0[2]), (x1, m1[1], m1[2]), (x0, m1[1], m1[2])], DECK, 0.0,
         (x0, m0[1] - 1, m0[2]))
    return a, b, low


la, lb, llow = end_box(XL - 0.02 - END_W[0], XL - 0.02, -length(XL) + 0.04, length(XL) * 0.7, 0.11)
ha, hb, hlow = end_box(XR + 0.02, XR + 0.02 + END_W[1], -length(XR) - 0.05, length(XR) * 0.7, 0.27)

# the motor's fan on the front of the high end box: an aluminium disc with dark blades
fan_x, fan_z = XR + 0.02 + END_W[1] / 2, ha[2] + 0.004
fan_y = (ha[1] + hlow) / 2
FAN_R = 0.088


# the lid's hinge along the box's inner side, with its screws
hinge = XR + 0.02 + 0.035
for u in range(4):
    d = -length(XR) + 0.07 + u * 0.12
    slab(hinge - 0.011, hinge + 0.011, d, d, d + 0.022, d + 0.022, 0.03, 0.04, ALU_MID, 0.0, skip=("bottom",),
         emit=True)
slab(hinge + 0.022, hinge + 0.034, -length(XR) - 0.03, -length(XR) - 0.03, length(XR) * 0.66, length(XR) * 0.66, 0.03,
     0.034, DECK, 0.0, skip=("bottom",))


def disc(cx, cy, z, r, rgb, sides=8, emit=True):
    face([(cx + r * math.cos(2 * math.pi * (i + 0.5) / sides), cy + r * math.sin(2 * math.pi * (i + 0.5) / sides), z)
          for i in range(sides)], rgb, 0.0, (cx, cy, z - 1), emit)


disc(fan_x, fan_y, fan_z, FAN_R, ALU_LIGHT)
for q in range(3):
    a = math.radians(90 + 120 * q)
    pts = [(fan_x, fan_y, fan_z + 0.002)]
    for da in (-0.42, 0.42):
        pts.append((fan_x + FAN_R * 0.86 * math.cos(a + da), fan_y + FAN_R * 0.86 * math.sin(a + da), fan_z + 0.002))
    face(pts, ALU_DARK, 0.0, (fan_x, fan_y, 0), True)
disc(fan_x, fan_y, fan_z + 0.004, FAN_R * 0.24, FELT, 6)

# --- resonator tubes --------------------------------------------------------------------------------------------


def tube(cx, cz, r, y_top, y_bot, cols, shade):
    """An upright tube of twelve sides, painted from its left edge to its right one (dark behind), in the rail's shadow
    from `shade` up."""
    ring = [(cx - r * math.cos(math.radians(30 * k)), cz + r * math.sin(math.radians(30 * k))) for k in range(12)]
    for k in range(12):
        a, b = ring[k], ring[(k + 1) % 12]
        col = cols[k] if k < 6 else ALU_SHADE
        dim = tuple(0.62 * c for c in col)
        for lo_y, hi_y, c in ((y_bot, shade, col), (shade, y_top, dim)):
            face([(a[0], lo_y, a[1]), (b[0], lo_y, b[1]), (b[0], hi_y, b[1]), (a[0], hi_y, a[1])], c, 0.0,
                 (cx, (lo_y + hi_y) / 2, cz), True)
    # the closed bottom
    face([(p[0], y_bot, p[1]) for p in ring], cols[5], 0.0, (cx, y_top, cz), True)


TUBE_R = PITCH * 0.54
FRONT_ENDS = (0.28, 0.36, 0.43, 0.50, 0.56, 0.62, 0.66, 0.68)
BACK_ENDS = (0.35, 0.42, 0.49, 0.55, 0.54, 0.43, 0.30)
FRONT_TUBES = (ALU_MID, ALU_LIGHT, ALU_WHITE, ALU_LIGHT, ALU_MID, ALU_DARK)
BACK_TUBES = (ALU_DARK, ALU_MID, ALU_LIGHT, ALU_MID, ALU_DARK, ALU_DARK)
for i, (cx, w) in enumerate(naturals):
    _, y, z = bed(cx, -length(cx) + OVER + 0.10, -0.05)
    under = bed(cx, OVER - length(cx), 0)[1] - RAIL_H
    tube(cx, z, TUBE_R, y, FRONT_ENDS[i], FRONT_TUBES, under - 0.045)
for i in range(N - 1):
    cx = XL + PITCH * (i + 1)
    _, y, z = bed(cx, MID_GAP / 2 + length(cx) * 0.5, -0.05)
    tube(cx, z, TUBE_R, y, BACK_ENDS[i], BACK_TUBES, 0.70)

# --- legs, stretcher, wheels ------------------------------------------------------------------------------------
LEG = 0.066
WHEEL_R = 0.06


def beam(a, b, tx, tz, rgb=BLACK):
    """A square beam from a to b (both on one leg's plane), tx by tz thick."""
    c = []
    for p in (a, b):
        c += [(p[0] - tx / 2, p[1], p[2] - tz / 2), (p[0] + tx / 2, p[1], p[2] - tz / 2),
              (p[0] + tx / 2, p[1], p[2] + tz / 2), (p[0] - tx / 2, p[1], p[2] + tz / 2)]
    box8(c, rgb, 0.2)


def wheel(cx, cz):
    """A caster turned to roll sideways, so that from the front it is a disc with a bright hub."""
    n = 10
    ring = [(cx + WHEEL_R * math.cos(2 * math.pi * (i + 0.5) / n), WHEEL_R + WHEEL_R * math.sin(
        2 * math.pi * (i + 0.5) / n)) for i in range(n)]
    for s in (-1, 1):
        face([(p[0], p[1], cz + s * 0.03) for p in ring], WHEEL, 0.2, (cx, WHEEL_R, cz))
        face([(cx + (p[0] - cx) * 0.42, WHEEL_R + (p[1] - WHEEL_R) * 0.42, cz + s * 0.033) for p in ring], ALU_MID, 0.0,
             (cx, WHEEL_R, cz), True)
    for i in range(n):
        a, b = ring[i], ring[(i + 1) % n]
        face([(a[0], a[1], cz - 0.03), (a[0], a[1], cz + 0.03), (b[0], b[1], cz + 0.03), (b[0], b[1], cz - 0.03)],
             WHEEL, 0.2, (cx, WHEEL_R, cz))


FOOT = 0.20
legs = []
for x, a, b, low in ((XL - 0.02 - END_W[0] / 2, la, lb, llow), (XR + 0.02 + END_W[1] / 2, ha, hb, hlow)):
    beam((x, WHEEL_R * 1.6, FOOT), (x, low + 0.02, a[2] - 0.08), LEG, LEG)
    beam((x, WHEEL_R * 1.6, -FOOT), (x, low + 0.10, b[2] + 0.08), LEG, LEG)
    box(x - LEG / 2, x + LEG / 2, 0.11, 0.11 + LEG * 0.7, -FOOT, FOOT, BLACK, 0.2)
    for z in (-FOOT, FOOT):
        wheel(x, z)
    legs.append(x)

# --- the pedal --------------------------------------------------------------------------------------------------
PW, PH, PZ = 0.42, 0.115, 0.20
py = 0.145
# the black stretcher between the ends runs right behind it and a little higher, so the pedal stands out against it
box(legs[0], legs[1], py - 0.012, py + PH + 0.035, PZ - 0.10, PZ - 0.05, BLACK, 0.2)
box(-PW, PW, py, py + PH, PZ - 0.05, PZ + 0.05, ALU_LIGHT, 0.0, emit=True,
    colours={"top": ALU_WHITE, "bottom": ALU_DARK, "s3": ALU_MID, "s1": ALU_MID})
box(-PW, PW, py + PH * 0.62, py + PH, PZ + 0.05, PZ + 0.054, ALU_WHITE, 0.0, emit=True)
# its rod up to the damper
box(0.16 - 0.022, 0.16 + 0.022, py + PH, 0.62, 0.05, 0.094, BLACK, 0.0, emit=True)

# --- centre, scale, write ---------------------------------------------------------------------------------------
pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
# a little above the middle of the ball, clear of the health number
mid[1] -= LIFT
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)
# its corners are in the corners of a wide, low box: a little past the unit sphere it still fits the glass
rad /= FILL

out_faces = []
for f in faces:
    P = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": f["emit"], "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": False})

doc = {
    "about": "VIBRAPHONE: a low-poly concert vibraphone built by studio/scripts/models/vibraphone_model.py, centred on "
             "its bounding box, a little raised, and scaled to a bounding sphere of radius 1.18",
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
    "name": "VIBRAPHONE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/vibraphone_model.py",
               "note": "generated by studio/scripts/models/vibraphone_model.py from the photo references in "
                       "studio/reference/models/vibraphone/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "VIBRAPHONE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("VIBRAPHONE.json:", len(out_faces), "faces; width : height : depth %.2f : %.2f : %.2f, radius %.3f"
      % tuple([hi[i] - lo[i] for i in range(3)] + [rad]))
