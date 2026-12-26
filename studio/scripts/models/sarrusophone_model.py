"""Builds the SARRUSOPHONE low-poly model and writes studio/crates/bf-content/data/models/SARRUSOPHONE.json.

Made from the photo references in studio/reference/models/sarrusophone/ (see NOTES.md there): a contrabass
sarrusophone, a conical brass tube folded into a tall paperclip with the bell pointing up. Its layout and heights are
photo 01's (a French E flat contrabass), its crook and its brass photo 03's. From left to right as the camera sees it:
the left loop tube; a dark gap with the narrow first tube standing in its shadow and the long key rod before it; the
middle tube, joined to the left one by the top bend and turning back into the narrow one just above the bow; and the
bell tube, the widest, joined to the left one by the big bow at the foot. The crook comes out from behind the left
tube, bends down and out in a long S and ends in a double reed. The keys are two big domed pad cups on the bell tube,
two small ones on the middle tube, and pale teardrop touchpieces, four for the right hand and three for the left.

Axes: x runs left to right as the camera sees it, y is up (the bow's foot near 0, the bell's rim near 2), z points to
the camera (the sprite camera looks from +z). Heights are nearly life's; everything across is drawn 2 to 3 times
wider than life so the tubes read at ball size, and the crook, the reed and the touchpieces wider still (NOTES.md
lists each change). Every face is unshaded (`emit`): the renderer's own light leaves an upright tube dull, so the
polished brass, a bright stripe front-left and a dark edge where a tube turns away, is baked into the colours.
The model is tipped towards the camera (TILT) so the bell's dark mouth shows, and set so that the smallest ball round
it is the unit sphere.

Standard library only. Run: python studio/scripts/models/sarrusophone_model.py
"""

import json
import math
import os
import re

# --- colours --------------------------------------------------------------------------------------------------------
# Every colour here is final (the faces are unshaded, `emit`): the light is baked in, sampled from photo 03's brass.
HI = (255.0, 236.0, 178.0)      # the bright stripe the light makes down a polished tube
LIGHT = (226.0, 178.0, 92.0)
GOLD = (202.0, 150.0, 66.0)
AMBER = (166.0, 112.0, 42.0)
DEEP = (122.0, 74.0, 24.0)
EDGE = (76.0, 42.0, 14.0)       # where a tube turns away from the camera
SHADE = (52.0, 28.0, 12.0)      # the shadow a part throws on what is behind it
CUP_HI = (255.0, 244.0, 204.0)  # the pad cups
CUP_MID = (246.0, 210.0, 128.0)
CUP_LO = (218.0, 170.0, 86.0)
CUP_SIDE = (150.0, 98.0, 38.0)
TOUCH = (255.0, 240.0, 192.0)   # the touchpieces and the clamp bands, the palest brass
ARM = (112.0, 68.0, 24.0)       # lever arms and rods
ARM_HI = (196.0, 146.0, 68.0)
ROD = (142.0, 92.0, 34.0)
COPPER_HI = (226.0, 156.0, 106.0)  # inside the bell: the pink copper of photo 03
COPPER = (176.0, 108.0, 66.0)
THROAT = (84.0, 44.0, 24.0)
BORE = (28.0, 14.0, 8.0)
CANE_HI = (255.0, 240.0, 190.0)  # the reed
CANE = (240.0, 212.0, 146.0)
BARK = (206.0, 158.0, 84.0)
THREAD = (150.0, 34.0, 30.0)
THREAD_LO = (104.0, 20.0, 22.0)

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


def lerp(a, b, t):
    return a + (b - a) * t


def mix(a, b, t):
    return tuple(lerp(x, y, t) for x, y in zip(a, b))


def face(pts, rgb, inside=None, out=None):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    d = sub(centroid(pts), inside) if inside is not None else out
    if dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "n": list(n)})


# --- the baked light ------------------------------------------------------------------------------------------------
KEY = unit((-0.34, 0.40, 0.84))   # the light: over the camera's left shoulder


def ramp(d):
    if d > 0.86:
        return HI
    if d > 0.74:
        return LIGHT
    if d > 0.60:
        return GOLD
    if d > 0.38:
        return AMBER
    if d > 0.12:
        return DEEP
    return EDGE


def bent(n, row=0):
    """The brass of a bend, by the facet's whole normal."""
    return ramp(dot(n, KEY) * 0.92)


def upright(n, row=0):
    """The brass of an upright tube, by the way the facet faces round it, so the bell's flare keeps its stripe."""
    h = math.hypot(n[0], n[2]) or 1.0
    k = math.hypot(KEY[0], KEY[2])
    return ramp((n[0] * KEY[0] + n[2] * KEY[2]) / (h * k) * 0.90)


def shaded(f, k=0.55):
    """The same brass in another tube's shadow."""
    return lambda n, row=0: mix(SHADE, f(n, row), k)


def plain(rgb):
    return lambda n, row=0: rgb


SIDE0 = unit((KEY[0], 0.0, KEY[2]))   # one facet of every upright tube faces this way: the stripe


def sweep(path, radii, sides, colour, u0=SIDE0, cap0=None, cap1=None):
    """A round tube along `path` with a radius at each point; `colour(normal, row)` gives each facet's colour. The
    section is carried along without twisting; one facet's middle faces `u0` at the start."""
    k = len(path)
    tans = [unit(sub(path[min(i + 1, k - 1)], path[max(i - 1, 0)])) for i in range(k)]
    u = u0
    rings = []
    for i in range(k):
        t = tans[i]
        u = unit(sub(u, mul(t, dot(u, t))))
        v = cross(t, u)
        rings.append([add(path[i], add(mul(u, radii[i] * math.cos(a)), mul(v, radii[i] * math.sin(a))))
                      for a in (2 * math.pi * (j + 0.5) / sides for j in range(sides))])
    for i in range(k - 1):
        mid = mul(add(path[i], path[i + 1]), 0.5)
        for j in range(sides):
            q = (j + 1) % sides
            quad = [rings[i][j], rings[i][q], rings[i + 1][q], rings[i + 1][j]]
            n = unit(cross(sub(quad[1], quad[0]), sub(quad[2], quad[0])))
            if dot(n, sub(centroid(quad), mid)) < 0:
                n = (-n[0], -n[1], -n[2])
            face(quad, colour(n, i), mid)
    if cap0 is not None:
        face(rings[0], cap0, out=mul(tans[0], -1.0))
    if cap1 is not None:
        face(rings[-1], cap1, out=tans[-1])
    return rings


def bar(p0, p1, r, lit=ARM_HI, dark=ARM, caps=True):
    """A thin square bar (a rod, a lever arm), lighter on the sides the light falls on."""
    ax = unit(sub(p1, p0))
    ref = (0.0, 0.0, 1.0) if abs(ax[2]) < 0.9 else (0.0, 1.0, 0.0)
    u = unit(cross(ax, ref))
    v = cross(u, ax)
    ring = lambda c: [add(c, add(mul(u, r * math.cos(a)), mul(v, r * math.sin(a))))
                      for a in (math.pi * k / 2 for k in range(4))]
    a, b = ring(p0), ring(p1)
    mid = mul(add(p0, p1), 0.5)
    for k in range(4):
        q = (k + 1) % 4
        n = sub(mul(add(add(a[k], a[q]), add(b[q], b[k])), 0.25), mid)
        face([a[k], a[q], b[q], b[k]], lit if dot(n, KEY) > 0 else dark, mid)
    if caps:
        face(a, dark, out=mul(ax, -1.0))
        face(b, dark, out=ax)


# --- the measurements -----------------------------------------------------------------------------------------------
# Heights are photo 01's own pixels (the rim's top at py 62, the bow's foot at py 1439: H = 1377 px = 2.0 units).


def Y(py):
    return 2.0 * (1439.0 - py) / 1377.0


# Across, everything is drawn wider than life (the photo's half-widths in units are px / 688.5).
R_LEFT0, R_LEFT1 = 0.080, 0.092     # the left loop tube, at the top bend and at the bow (life 0.029, 0.040)
R_MID = 0.070                       # the middle tube (life 0.028)
R_THIN = 0.050                      # the narrow first tube, behind the gap
GAP = 0.098                         # between the left and middle tubes, where the narrow tube and the long rod show
GAP2 = 0.052                        # between the middle and the bell tube
X_LEFT = R_LEFT1
X_MID = 2 * R_LEFT1 + GAP + R_MID
X_THIN = 2 * R_LEFT1 + GAP / 2
R_BELL0, R_BELL1 = 0.108, 0.136     # the bell tube at the bow and under the flare (life 0.046, 0.058)
X_BELL = X_MID + R_MID + GAP2 + R_BELL1
Z_LEFT, Z_MID, Z_THIN = -0.03, -0.03, -0.10

# --- the bell tube: a cone from the bow up to the flared bell -------------------------------------------------------
Y_BOW = 0.300
BELL = [(Y_BOW, R_BELL0), (0.62, 0.115), (0.90, 0.123), (1.18, 0.130), (1.40, R_BELL1), (1.56, 0.144), (1.67, 0.157),
        (1.755, 0.177), (1.82, 0.203), (1.865, 0.232), (1.895, 0.260)]
R_RIM, Y_RIM = 0.274, 1.915
N_BELL = 16


def r_bell(y):
    for (ya, ra), (yb, rb) in zip(BELL, BELL[1:]):
        if ya <= y <= yb:
            return lerp(ra, rb, (y - ya) / (yb - ya))
    return BELL[0][1] if y < BELL[0][0] else BELL[-1][1]


sweep([(X_BELL, y, 0.0) for y, _ in BELL], [r for _, r in BELL], N_BELL, upright)


def bell_ring(r, y):
    a0 = math.atan2(SIDE0[0], SIDE0[2])
    return [(X_BELL + r * math.sin(a), y, r * math.cos(a))
            for a in (a0 + 2 * math.pi * (j + 0.5) / N_BELL for j in range(N_BELL))]


# the rolled rim: a bead round the mouth, then the copper inside going down to the dark bore
bead = [bell_ring(R_RIM - 0.014, Y_RIM - 0.022), bell_ring(R_RIM + 0.006, Y_RIM - 0.008),
        bell_ring(R_RIM + 0.006, Y_RIM + 0.012), bell_ring(R_RIM - 0.018, Y_RIM + 0.024)]
inner = [bead[-1], bell_ring(0.80 * R_RIM, Y_RIM - 0.022), bell_ring(0.68 * R_RIM, Y_RIM - 0.065),
         bell_ring(0.50 * R_RIM, Y_RIM - 0.20)]
for j in range(N_BELL):
    q = (j + 1) % N_BELL
    axis = (X_BELL, Y_RIM, 0.0)
    for a, b, k in ((bead[0], bead[1], 0), (bead[1], bead[2], 1), (bead[2], bead[3], 2)):
        c = centroid([a[j], a[q], b[q], b[j]])
        n = unit((c[0] - X_BELL, 0.0, c[2]))
        col = (AMBER if dot(n, SIDE0) > 0.2 else DEEP) if k == 0 else (HI if dot(n, SIDE0) > 0.45 else LIGHT)
        face([a[j], a[q], b[q], b[j]], col, axis)
    for k, (a, b) in enumerate(zip(inner, inner[1:])):
        c = centroid([a[j], a[q], b[q], b[j]])
        n = unit((X_BELL - c[0], 0.0, -c[2]))   # the way the inside faces
        far = dot(n, SIDE0)
        col = (COPPER_HI if far > 0.3 else COPPER, COPPER if far > 0.6 else THROAT, BORE)[k]
        face([a[j], a[q], b[q], b[j]], col, out=(n[0], 0.7, n[2]))
face(inner[-1], BORE, out=(0.0, 1.0, 0.0))

# --- the bow: left tube to bell tube --------------------------------------------------------------------------------
X_BOW, W_BOW = (X_LEFT + X_BELL) / 2, (X_BELL - X_LEFT) / 2
D_BOW = Y_BOW - 0.03 - (R_LEFT1 + R_BELL0) / 2      # its depth: a touch flatter than a half circle
N_BOW = 13
LEAD = 0.03                          # every bend runs this far into its straight tubes, so no joint gapes
bow = [(X_LEFT, Y_BOW + LEAD, Z_LEFT)]
for k in range(N_BOW + 1):
    a = math.pi * k / N_BOW
    bow.append((X_BOW - W_BOW * math.cos(a), Y_BOW - D_BOW * math.sin(a), Z_LEFT * (1 - k / N_BOW)))
bow.append((X_BELL, Y_BOW + LEAD, 0.0))
r_bow = [lerp(R_LEFT1, R_BELL0, k / N_BOW) for k in range(N_BOW + 1)]
sweep(bow, [R_LEFT1 - 0.002] + r_bow + [R_BELL0 - 0.002], 12, bent)

# --- the left tube, the top bend and the middle tube ----------------------------------------------------------------
Y_TOP = 1.40                         # where the top bend starts
X_TOP, W_TOP = (X_LEFT + X_MID) / 2, (X_MID - X_LEFT) / 2
D_TOP = 0.150
Y_INNER = 0.46                       # where the middle tube turns back into the narrow one
r_left = lambda y: lerp(R_LEFT1, R_LEFT0, (y - Y_BOW) / (Y_TOP - Y_BOW))
sweep([(X_LEFT, y, Z_LEFT) for y in (Y_BOW, 0.9, Y_TOP)], [r_left(y) for y in (Y_BOW, 0.9, Y_TOP)], 12, upright)
N_TOP = 11
sweep([(X_TOP - W_TOP * math.cos(math.pi * k / N_TOP), Y_TOP + D_TOP * math.sin(math.pi * k / N_TOP), Z_LEFT)
       for k in range(N_TOP + 1)], [lerp(R_LEFT0, R_MID, k / N_TOP) for k in range(N_TOP + 1)], 12, bent)
sweep([(X_MID, y, Z_MID) for y in (Y_TOP, 1.0, Y_INNER)], [R_MID] * 3, 12, upright)

# the small inner bend, and the narrow tube going up behind the gap to the crook's socket
N_IN = 6
small = [(lerp(X_MID, X_THIN, (1 - math.cos(math.pi * k / N_IN)) / 2), Y_INNER - 0.070 * math.sin(math.pi * k / N_IN),
          lerp(Z_MID, Z_THIN, k / N_IN)) for k in range(N_IN + 1)]
small = [(X_MID, Y_INNER + LEAD, Z_MID)] + small + [(X_THIN, Y_INNER + LEAD, Z_THIN)]
sweep(small, [R_MID - 0.002] + [lerp(R_MID, R_THIN, k / N_IN) for k in range(N_IN + 1)] + [R_THIN - 0.002], 12, bent)
Y_SOCKET = 1.18
sweep([(X_THIN, Y_INNER, Z_THIN), (X_THIN, Y_SOCKET, Z_THIN)], [R_THIN] * 2, 8, shaded(upright, 0.26))
# the shadow between the middle and the bell tube, so no glass shows through the slit
xs = X_MID + R_MID + GAP2 / 2
for xa, xb, ya, yb, z in ((xs - 0.07, xs + 0.07, Y_INNER - 0.05, Y_TOP + 0.02, -0.06),
                          (X_LEFT, X_MID, Y_INNER - 0.05, 1.30, Z_THIN - R_THIN - 0.08)):
    face([(xa, ya, z), (xb, ya, z), (xb, yb, z), (xa, yb, z)], SHADE, out=(0.0, 0.0, 1.0))

# --- bands: the pale clamps under the top bend, the ferrules at the bow ---------------------------------------------


def band(x, z, y, r, h=0.036, lit=TOUCH, body=CUP_MID):
    sweep([(x, y - h / 2, z), (x, y + h / 2, z)], [r + 0.012] * 2, 12,
          lambda n, row: lit if dot(n, SIDE0) > 0.6 else body if dot(n, SIDE0) > 0.1 else AMBER, cap0=EDGE, cap1=LIGHT)


band(X_LEFT, Z_LEFT, Y_TOP - 0.02, R_LEFT0)
band(X_MID, Z_MID, Y_TOP - 0.02, R_MID)
band(X_LEFT, Z_LEFT, Y_BOW + 0.01, R_LEFT1, 0.030, LIGHT, AMBER)
band(X_BELL, 0.0, Y_BOW + 0.01, R_BELL0, 0.030, LIGHT, AMBER)

# the brace that ties the top bend to the bell tube
bar((X_MID + R_MID, Y_TOP - 0.02, Z_MID), (X_BELL - 0.10, Y_TOP - 0.02, 0.0), 0.020, LIGHT, AMBER, caps=False)

# --- the crook: out of the narrow tube, behind the left tube, then the long S of photo 03 to the reed ---------------
crook = [(X_THIN, Y_SOCKET - 0.03, Z_THIN), (X_THIN, 1.21, Z_THIN), (X_THIN - 0.05, 1.265, Z_THIN - 0.03),
         (X_LEFT, 1.29, Z_THIN - 0.04), (-0.02, 1.295, -0.12), (-0.085, 1.275, -0.09), (-0.13, 1.22, -0.05),
         (-0.16, 1.155, -0.01), (-0.205, 1.11, 0.03), (-0.265, 1.09, 0.06)]
R_CROOK0, R_CROOK1 = 0.066, 0.056
sweep(crook, [lerp(R_CROOK0, R_CROOK1, k / (len(crook) - 1)) for k in range(len(crook))], 10,
      lambda n, row: shaded(bent, 0.45)(n) if row < 3 else bent(n), u0=KEY)

# --- the double reed: thread, then two cane blades spreading to a flat tip ------------------------------------------
TIP = crook[-1]
RD = unit((-1.0, -0.10, 0.10))            # the way the reed points
RN = unit(sub((0.0, 0.35, 1.0), mul(RD, dot((0.0, 0.35, 1.0), RD))))   # its flat face, turned to the camera
RW = cross(RN, RD)
at = lambda s, w=0.0, t=0.0: add(TIP, add(mul(RD, s), add(mul(RW, w), mul(RN, t))))


def lens(s, w, t):
    return [at(s, a * w, b * t) for a, b in ((1, 0), (0.45, 1), (-0.45, 1), (-1, 0), (-0.45, -1), (0.45, -1))]


secs = [lens(-0.03, 0.066, 0.060), lens(0.04, 0.070, 0.060), lens(0.085, 0.060, 0.050), lens(0.16, 0.090, 0.038),
        lens(0.24, 0.116, 0.026), lens(0.335, 0.138, 0.012), lens(0.355, 0.118, 0.008)]
for i, (a, b) in enumerate(zip(secs, secs[1:])):
    mid = centroid(a + b)
    for j in range(6):
        q = (j + 1) % 6
        n = sub(centroid([a[j], a[q], b[q], b[j]]), mid)
        up = dot(n, (0.0, 1.0, 0.4)) > 0
        lit, dark = (THREAD, THREAD_LO) if i < 2 else (CANE, BARK) if i == 2 else (CANE_HI, CANE)
        col = lit if up or j == 1 else dark
        face([a[j], a[q], b[q], b[j]], col, mid)
face(secs[0], THREAD_LO, out=mul(RD, -1.0))
face(secs[-1], CANE_HI, out=RD)

# --- keys -----------------------------------------------------------------------------------------------------------


def cup(x, y, z, rc, sides, arm_from, arm=0.020, shade=SHADE):
    """A domed pad cup standing on a tube's front at (x, y, z): a dark ring of shadow, the cup's edge, a low dome of
    pale facets, and the lever arm from `arm_from` (a point) to its middle."""
    n, u, v = (0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)
    o = (x, y, z)
    P = lambda r, t, w: add(o, add(mul(n, w), add(mul(u, r * math.cos(t)), mul(v, r * math.sin(t)))))
    ts = [2 * math.pi * (j + 0.5) / sides for j in range(sides)]
    w = 0.045 if sides > 8 else 0.028
    face([add(P(1.20 * rc, t, 0.012), (0.0, -0.015, 0.0)) for t in ts], shade, out=n)
    lo, hi = [P(rc, t, 0.0) for t in ts], [P(0.97 * rc, t, w) for t in ts]
    apex = P(0.0, 0.0, w + 0.16 * rc)
    for j in range(sides):
        q = (j + 1) % sides
        face([lo[j], lo[q], hi[q], hi[j]], CUP_SIDE, P(0.0, 0.0, 0.02))
        t = (ts[j] + ts[j] + 2 * math.pi / sides) / 2
        d = math.cos(t - math.radians(125))      # the light comes from the upper left
        tone = CUP_HI if d > (0.55 if sides > 8 else -0.3) else CUP_MID if d > -0.45 else CUP_LO
        face([hi[j], hi[q], apex], tone, P(0.0, 0.0, 0.0))
    edge = P(1.02 * rc, math.pi, w + 0.005 + arm)
    bar(arm_from, edge, arm, AMBER, ARM)
    bar(edge, add(apex, (0.1 * rc, 0.0, 0.5 * arm)), arm, AMBER, ARM)


def rod(x, z, y0, y1, r=0.017, lit=ARM_HI, ends=LIGHT):
    bar((x, y0, z), (x, y1, z), r, lit)
    for y in (y0, y1):
        bar((x, y - 0.018, z), (x, y + 0.018, z), r + 0.012, ends, AMBER)


# the long rod in front of the gap, the short one between the middle and the bell tube
X_ROD, Z_ROD = X_THIN + 0.005, 0.045
X_ROD2, Z_ROD2 = X_MID + R_MID + GAP2 / 2, 0.10
rod(X_ROD, Z_ROD, 0.76, 1.30, lit=ROD, ends=GOLD)
rod(X_ROD2, Z_ROD2, 0.50, 1.30, lit=AMBER, ends=GOLD)

# the big cups on the bell tube (life: py 718 and 1055)
for y in (Y(612), Y(1102)):
    cup(X_BELL, y, r_bell(y) + 0.004, 0.84 * r_bell(y), 12, (X_ROD2, y, Z_ROD2 + 0.02))
# the small cups on the middle tube and the left tube
for y in (1.245, 1.09):
    cup(X_MID, y, Z_MID + R_MID, 0.046, 8, (X_ROD, y, Z_ROD + 0.01), 0.012, EDGE)


PITCH = 0.118    # between touchpieces: two whole pixels at ball size, so they stay apart there


def touches(x_arm, x, y0, count, z, r):
    """A stack of touchpieces from y0 down: round pale plates on thin arms, each on the shadow it throws."""
    for k in range(count):
        y = y0 - PITCH * k
        # a teardrop: a round end to the right, narrowing to its arm on the left
        outline = [(math.cos(t), math.sin(t)) for t in (math.pi * (j - 3) / 5.6 for j in range(7))]
        outline += [(-1.0, 0.75), (-1.9, 0.35), (-1.9, -0.35), (-1.0, -0.75)]
        drop = lambda dx, dy, dz, q: [(x + dx + q * a, y + dy + q * b, z + dz) for a, b in outline]
        face(drop(0.013, -0.012, -0.012, r * 1.32), EDGE, out=(0.0, 0.0, 1.0))
        face(drop(0.0, 0.0, 0.0, r), TOUCH, out=(0.0, 0.0, 1.0))
        bar((x_arm, y, z - 0.03), (x - 1.7 * r, y, z - 0.004), 0.013, AMBER, ARM)


# the right hand's touchpieces, over the slit onto the bell tube, and the left hand's lower down in the gap
touches(X_MID + 0.01, X_ROD2 + 0.056, 1.00, 4, r_bell(0.8) + 0.035, 0.039)
touches(X_LEFT + 0.03, X_THIN + 0.012, 0.705, 3, Z_LEFT + R_LEFT1 + 0.03, 0.038)

# the thumb rest: a hook on the right of the bell tube
hook = [(X_BELL + dx, y, 0.0) for dx, y in ((0.10, 0.80), (0.145, 0.85), (0.155, 0.94), (0.21, 0.975))]
sweep(hook, [0.024, 0.032, 0.036, 0.034], 6, bent, u0=KEY, cap0=DEEP, cap1=DEEP)

# --- tip towards the camera, centre, scale, write ------------------------------------------------------------------
TILT = math.radians(9)
ct, st = math.cos(TILT), math.sin(TILT)


def tilt(p):
    # about the x axis: the top (+y) leans towards the camera (+z), so the bell's mouth shows
    return (p[0], p[1] * ct - p[2] * st, p[1] * st + p[2] * ct)


for f in faces:
    f["P"] = [list(tilt(p)) for p in f["P"]]
    f["n"] = list(tilt(f["n"]))

# the smallest ball round the model: walk from the middle towards the farthest vertex in ever shorter steps
pts = sorted({tuple(p) for f in faces for p in f["P"]})
mid = centroid(pts)
for i in range(1, 3001):
    far = max(pts, key=lambda p: (p[0] - mid[0]) ** 2 + (p[1] - mid[1]) ** 2 + (p[2] - mid[2]) ** 2)
    mid = mix(mid, far, 1.0 / (i + 1))
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    P = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": P, "emit": True, "gid": 2, "n": f["n"], "rgb": [float(round(c)) for c in f["rgb"]],
                      "spec": 0.0, "two": False})

doc = {
    "about": "SARRUSOPHONE: a low-poly contrabass sarrusophone in polished brass, folded three tubes wide with the "
             "bell pointing up, a crook with a double reed, domed pad cups and pale touchpieces, built by "
             "studio/scripts/models/sarrusophone_model.py, tipped a little towards the camera and scaled so that the "
             "smallest ball round it is the unit sphere",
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
    "name": "SARRUSOPHONE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines (strings) are not part of the model.",
    "source": {"module": "studio/scripts/models/sarrusophone_model.py",
               "note": "generated by studio/scripts/models/sarrusophone_model.py from the photo references in "
                       "studio/reference/models/sarrusophone/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "SARRUSOPHONE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("SARRUSOPHONE.json:", len(out_faces), "faces; the ball's radius is %.3f units, its centre %s"
      % (rad, ", ".join("%.3f" % c for c in mid)))
