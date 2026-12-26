"""Builds the OPHICLEIDE low-poly model and writes studio/crates/bf-content/data/models/OPHICLEIDE.json.

Made from the photo references in studio/reference/models/ophicleide/ (see NOTES.md there): a 19th-century brass
bass ophicleide, about 1.1 m tall. One conical brass tube folded once like a bassoon: a narrow tube runs down from
the crook's socket to a tight U-bow at the bottom, and a wide tube rises beside it and opens into a flared bell that
points straight up, well above the narrow tube's top. The crook leaves the socket, makes one full loop beside the
narrow tube, passes behind the wide tube and comes out on the far side as a tapered leadpipe with a cup mouthpiece
pointing back and sideways to the player. Ten big flat round key cups sit on raised tone-hole chimneys, six on the
wide tube and four on the narrow one, each on a lever with a pivot saddle and a spatula touchpiece: nine are shut,
and the largest, just below the bell, stands open over its dark hole.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
The wide tube is on the -x side, the narrow tube and the crook's loop on the +x side, the keys on the front (+z) and
on the wide tube's outer (-x) side, the mouthpiece out to -x and -z. Everything is drawn stouter than life so it
reads at ball size: both tubes about twice as thick for their height, the key cups 2.3 to 2.8 times across (each
with a dark pad ring round it), the crook about 3 times as thick and its loop about twice as big.
The colours are baked round the fighter's tarnished brass rgb(120, 104, 0): a lit streak with gloss down the
front-left of each tube, dark in the fold between the tubes and round the back; cups, levers and mouthpiece in a
paler brass and nickel. The model is built upright, tipped towards the camera a few degrees (TILT) so the bell's
dark mouth shows, then centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: py studio/scripts/models/ophicleide_model.py
"""

import json
import math
import os
import re

BRASS = (120.0, 104.0, 0.0)
BRASS_DARK = (60.0, 50.0, 0.0)
BRASS_MID = (168.0, 142.0, 34.0)
BRASS_LIT = (204.0, 170.0, 66.0)
BRASS_HI = (232.0, 192.0, 96.0)
CUP = (255.0, 238.0, 168.0)
LEVER = (228.0, 202.0, 120.0)
LEVER_ARM = (190.0, 160.0, 60.0)
NICKEL = (214.0, 216.0, 206.0)
MOUTH = (242.0, 232.0, 198.0)
PAD = (34.0, 26.0, 18.0)
HOLE = (14.0, 10.0, 4.0)
BELL_IN = (46.0, 38.0, 2.0)
BELL_DEEP = (20.0, 15.0, 2.0)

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


def face(pts, rgb, spec, inside=None, two=False, out=None):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`."""
    n = unit(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])))
    if inside is not None:
        d = sub(centroid(pts), inside)
    else:
        d = out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": list(rgb), "spec": spec, "n": list(n), "two": two})


def box8(c, rgb, spec, skip=()):
    """A hexahedron from 8 corners: c[0..3] the bottom ring, c[4..7] the top ring, in the same order."""
    inside = centroid(c)
    sides = {"top": [c[4], c[5], c[6], c[7]], "bottom": [c[0], c[1], c[2], c[3]]}
    for i in range(4):
        j = (i + 1) % 4
        sides["s%d" % i] = [c[i], c[j], c[4 + j], c[4 + i]]
    for name, pts in sides.items():
        if name not in skip:
            face(pts, rgb, spec, inside)


def bar(p0, p1, r, rgb, spec, sides=4, caps=True):
    """A straight bar (rod, lever) from p0 to p1 with a `sides`-sided section of radius r."""
    d = sub(p1, p0)
    L = math.sqrt(dot(d, d))
    ax = (d[0] / L, d[1] / L, d[2] / L)
    ref = (0.0, 0.0, 1.0) if abs(ax[2]) < 0.9 else (0.0, 1.0, 0.0)
    u = unit(cross(ax, ref))
    v = cross(u, ax)

    def ring(c):
        return [(c[0] + r * (u[0] * math.cos(t) + v[0] * math.sin(t)),
                 c[1] + r * (u[1] * math.cos(t) + v[1] * math.sin(t)),
                 c[2] + r * (u[2] * math.cos(t) + v[2] * math.sin(t)))
                for t in (2 * math.pi * (k + 0.5) / sides for k in range(sides))]

    a, b = ring(p0), ring(p1)
    mid = ((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2, (p0[2] + p1[2]) / 2)
    for k in range(sides):
        q = (k + 1) % sides
        face([a[k], a[q], b[q], b[k]], rgb, spec, mid)
    if caps:
        face(a, rgb, spec, out=(-ax[0], -ax[1], -ax[2]))
        face(b, rgb, spec, out=ax)


# --- the baked brass tones: a streak with gloss towards LDIR, dark away from it --------------------------------------
LIT_AZ = math.radians(-40)   # the lit side: front-left, between the front keys and the side keys
LIT_H = (math.sin(LIT_AZ), 0.0, math.cos(LIT_AZ))
LDIR = unit((LIT_H[0] * 0.906, 0.42, LIT_H[2] * 0.906))


def pick(d, row):
    if d > 0.85:
        return (BRASS_HI if row % 3 else BRASS_LIT), 0.8
    if d > 0.55:
        return BRASS_MID, 0.7
    if d > -0.3:
        return BRASS, 0.5
    return BRASS_DARK, 0.2


def tone(n, row):
    """For a bent tube (bow, crook): by the facet's whole normal."""
    return pick(dot(n, LDIR), row)


def tone_upright(n, row):
    """For the two upright tubes: by the way the facet faces round the tube, so the bell's flare keeps its streak."""
    h = math.sqrt(n[0] ** 2 + n[2] ** 2) or 1.0
    return pick(0.906 * (n[0] * LIT_H[0] + n[2] * LIT_H[2]) / h, row)


def plain(rgb, spec):
    return lambda n, row: (rgb, spec)


def sweep(path, radii, sides, colour, u0=LIT_H, cap0=None, cap1=None):
    """A tube along `path` (a list of points) with a radius at each point. `colour(normal, row)` gives each facet's
    (rgb, spec). The section is carried along the path without twisting; one facet faces `u0` at the start."""
    k = len(path)
    tans = [unit(sub(path[min(i + 1, k - 1)], path[max(i - 1, 0)])) for i in range(k)]
    u = u0
    rings = []
    for i in range(k):
        t = tans[i]
        u = unit(sub(u, mul(t, dot(u, t))))
        v = cross(t, u)
        r = radii[i]
        rings.append([add(path[i], add(mul(u, r * math.cos(a)), mul(v, r * math.sin(a))))
                      for a in (2 * math.pi * (j + 0.5) / sides for j in range(sides))])
    for i in range(k - 1):
        mid = mul(add(path[i], path[i + 1]), 0.5)
        for j in range(sides):
            q = (j + 1) % sides
            quad = [rings[i][j], rings[i][q], rings[i + 1][q], rings[i + 1][j]]
            n = unit(cross(sub(quad[1], quad[0]), sub(quad[2], quad[0])))
            if dot(n, sub(centroid(quad), mid)) < 0:
                n = (-n[0], -n[1], -n[2])
            rgb, spec = colour(n, i)
            face(quad, rgb, spec, mid)
    if cap0 is not None:
        face(rings[0], cap0[0], cap0[1], out=mul(tans[0], -1.0))
    if cap1 is not None:
        face(rings[-1], cap1[0], cap1[1], out=tans[-1])
    return rings


# --- the wide (bell) tube: upright on the -x side, a cone opening into the flared bell -------------------------------
XW = -0.15
Y_BOW = 0.22     # where both tubes meet the U-bow
WIDE = [(0.22, 0.120), (0.48, 0.126), (0.74, 0.133), (1.00, 0.143), (1.24, 0.155), (1.44, 0.170), (1.60, 0.190),
        (1.72, 0.211), (1.82, 0.240), (1.90, 0.278), (1.96, 0.324), (2.00, 0.360)]
Y_RIM = WIDE[-1][0]


def r_wide(y):
    for (ya, ra), (yb, rb) in zip(WIDE, WIDE[1:]):
        if ya <= y <= yb:
            return lerp(ra, rb, (y - ya) / (yb - ya))
    return WIDE[0][1] if y < WIDE[0][0] else WIDE[-1][1]


sweep([(XW, y, 0.0) for y, _ in WIDE], [r for _, r in WIDE], 12, tone_upright)

# the bell's rim wire, its lip, and the dark inside going down the throat
RIM_R = WIDE[-1][1]
N_BELL = 12


def bell_ring(r, y):
    return [(XW + r * math.cos(a), y, r * math.sin(a)) for a in (2 * math.pi * (j + 0.5) / N_BELL for j in range(N_BELL))]


rim_lo, rim_hi = bell_ring(RIM_R + 0.008, Y_RIM - 0.03), bell_ring(RIM_R + 0.008, Y_RIM + 0.006)
lip_in = bell_ring(RIM_R - 0.03, Y_RIM + 0.006)
in_mid, in_low = bell_ring(0.68 * RIM_R, Y_RIM - 0.10), bell_ring(0.50 * RIM_R, Y_RIM - 0.24)
for j in range(N_BELL):
    q = (j + 1) % N_BELL
    axis = (XW, Y_RIM, 0.0)
    face([rim_lo[j], rim_lo[q], rim_hi[q], rim_hi[j]], BRASS_HI if j % 2 else BRASS_LIT, 0.8, axis)
    face([rim_hi[j], rim_hi[q], lip_in[q], lip_in[j]], BRASS_HI, 0.6, out=(0.0, 1.0, 0.0))
    for a, b, col in ((lip_in, in_mid, BELL_IN), (in_mid, in_low, BELL_DEEP)):
        c = centroid([a[j], a[q], b[q], b[j]])
        face([a[j], a[q], b[q], b[j]], col, 0.0, out=(XW - c[0], 0.6, -c[2]))
face(in_low, HOLE, 0.0, out=(0.0, 1.0, 0.0))

# --- the narrow tube: beside it on the +x side, leaning out a little, from the bow up to the crook's socket -----------
XN0, XN1 = 0.065, 0.20
Y_SOCKET = 1.34
RN0, RN1 = 0.090, 0.065


def c_narrow(y):
    return (lerp(XN0, XN1, (y - Y_BOW) / (Y_SOCKET - Y_BOW)), y, 0.0)


def r_narrow(y):
    return lerp(RN0, RN1, (y - Y_BOW) / (Y_SOCKET - Y_BOW))


NARROW_YS = [Y_BOW, 0.50, 0.78, 1.06, Y_SOCKET]
sweep([c_narrow(y) for y in NARROW_YS], [r_narrow(y) for y in NARROW_YS], 8, tone_upright)
AX_N = unit(sub(c_narrow(Y_SOCKET), c_narrow(Y_BOW)))

# the socket at its top: a nickel collar the crook plugs into, and a band where the tube's two lengths join
sweep([c_narrow(Y_SOCKET - 0.07), c_narrow(Y_SOCKET + 0.03)], [RN1 + 0.014, RN1 + 0.014], 8, plain(NICKEL, 0.8),
      cap0=(NICKEL, 0.5), cap1=(NICKEL, 0.5))
sweep([c_narrow(0.985), c_narrow(1.015)], [r_narrow(1.0) + 0.008] * 2, 8, plain(BRASS_LIT, 0.8))

# --- the U-bow at the bottom, its two nickel ferrules and the guard knob ---------------------------------------------
BOW_C = ((XW + XN0) / 2, Y_BOW, 0.0)
BOW_R = (XN0 - XW) / 2
N_BOW = 8
bow_path = [(BOW_C[0] - BOW_R * math.cos(math.pi * k / N_BOW), BOW_C[1] - BOW_R * math.sin(math.pi * k / N_BOW), 0.0)
            for k in range(N_BOW + 1)]
sweep(bow_path, [lerp(WIDE[0][1], RN0, k / N_BOW) for k in range(N_BOW + 1)], 10, tone)
sweep([(XW, Y_BOW - 0.005, 0.0), (XW, Y_BOW + 0.035, 0.0)], [WIDE[0][1] + 0.009] * 2, 12, plain(NICKEL, 0.8))
sweep([c_narrow(Y_BOW - 0.005), c_narrow(Y_BOW + 0.035)], [RN0 + 0.009] * 2, 8, plain(NICKEL, 0.8))
bar((BOW_C[0], Y_BOW - BOW_R - 0.075, 0.0), (BOW_C[0], Y_BOW - BOW_R - 0.125, 0.0), 0.03, BRASS_MID, 0.6, sides=6)

# --- the crook: out of the socket, one full loop on the +x side, behind the wide tube, out to the mouthpiece ---------
LOOP_R = 0.165
SOCK = c_narrow(Y_SOCKET + 0.03)
LOOP_C = (SOCK[0] + LOOP_R, SOCK[1] + 0.07)
N_LOOP = 16
crook = [SOCK]
for k in range(N_LOOP + 1):
    # clockwise as the camera sees it: up from the socket, over the top to the right, round and back up behind it
    a = 2 * math.pi * k / N_LOOP
    crook.append((LOOP_C[0] - LOOP_R * math.cos(a), LOOP_C[1] + LOOP_R * math.sin(a), -0.13 * k / N_LOOP))
S_R = 0.15
N_S = 6
for k in range(1, N_S + 1):
    # then an S the other way: on up, over to the left and behind the wide tube
    a = math.radians(100) * k / N_S
    crook.append((SOCK[0] - S_R + S_R * math.cos(a), LOOP_C[1] + S_R * math.sin(a), -0.13 - 0.15 * k / N_S))
LEAD_END = (-0.52, 1.44, -0.37)
lead0 = crook[-1]
for k in range(1, 4):
    crook.append(tuple(lerp(lead0[i], LEAD_END[i], k / 3) for i in range(3)))
CROOK_R0, CROOK_R1 = 0.050, 0.040
sweep(crook, [lerp(CROOK_R0, CROOK_R1, i / (len(crook) - 1)) for i in range(len(crook))], 8, tone, u0=(0.0, 0.0, 1.0))

# the cup mouthpiece on the leadpipe's end: shank, cup and rim in pale brass, the cup's dark hollow on its end
MP_D = unit(sub(LEAD_END, lead0))
mp_at = lambda s: add(LEAD_END, mul(MP_D, s))
sweep([mp_at(-0.02), mp_at(0.03), mp_at(0.08), mp_at(0.125), mp_at(0.14), mp_at(0.16)],
      [0.046, 0.044, 0.062, 0.085, 0.092, 0.092], 8, lambda n, row: ((NICKEL, 0.9) if row == 0 else (MOUTH, 0.7)),
      u0=(0.0, 0.0, 1.0), cap0=(NICKEL, 0.5), cap1=(MOUTH, 0.6))
mp_u = unit(cross(MP_D, (0.0, 1.0, 0.0)))
mp_v = cross(MP_D, mp_u)
face([add(mp_at(0.163), add(mul(mp_u, 0.06 * math.cos(a)), mul(mp_v, 0.06 * math.sin(a))))
      for a in (2 * math.pi * j / 8 for j in range(8))], HOLE, 0.0, out=MP_D)

# --- the braces between the tubes, the finger hook and the neck-strap ring -------------------------------------------
for y in (0.62, 1.22):
    cn = c_narrow(y)
    bar((XW + r_wide(y) - 0.02, y, 0.0), (cn[0] - r_narrow(y) + 0.02, y, 0.0), 0.022, LEVER, 0.7, caps=False)
hk = c_narrow(1.12)
hook = [(hk[0] + r_narrow(1.12) - 0.01, 1.10, 0.0), (hk[0] + 0.11, 1.13, 0.0), (hk[0] + 0.15, 1.19, 0.0),
        (hk[0] + 0.15, 1.25, 0.0)]
for a, b in zip(hook, hook[1:]):
    bar(a, b, 0.016, LEVER, 0.7)
# the strap ring: a small hexagon of rod standing off the wide tube's outer side
RING_AZ = math.radians(-88)
ring_n = (math.sin(RING_AZ), 0.0, math.cos(RING_AZ))
ring_c = add((XW, 1.31, 0.0), mul(ring_n, r_wide(1.31) + 0.045))
ring_pts = [add(ring_c, add(mul(ring_n, 0.05 * math.cos(a)), (0.0, 0.05 * math.sin(a), 0.0)))
            for a in (2 * math.pi * j / 6 for j in range(6))]
for j in range(6):
    bar(ring_pts[j], ring_pts[(j + 1) % 6], 0.014, NICKEL, 0.8)


# --- the keys ------------------------------------------------------------------------------------------------------
W_CHIM = 0.028   # how far a tone hole's chimney stands off the tube
W_PAD = 0.040    # the pad's outer face, where the cup starts
W_CUP = 0.072    # the cup's flat top
CUP_SIDES = 8
OPEN_ANGLE = math.radians(30)
marks = []   # (label, the middle of each cup's top), printed in the finished model's coordinates


def key(tube, y, az_deg, rc, dirn, piv, touch, is_open=False):
    """A key on `tube` ('wide' or 'narrow') at height y, facing az_deg round the tube (0: the front, +: towards +x).
    A raised chimney, a dark pad and a flat round cup of radius rc; a lever from the cup's middle along the tube
    (dirn +1 up, -1 down) over a pivot saddle `piv` from the cup's centre to a spatula touchpiece at `touch`.
    An open key's cup and lever arm are swung up about the pivot, showing the dark hole."""
    az = math.radians(az_deg)
    if tube == "wide":
        axis, cen, rad, xdir = (0.0, 1.0, 0.0), (XW, y, 0.0), r_wide(y), (1.0, 0.0, 0.0)
    else:
        axis, cen, rad = AX_N, c_narrow(y), r_narrow(y)
        xdir = unit(cross(axis, (0.0, 0.0, 1.0)))
    n = add(mul((0.0, 0.0, 1.0), math.cos(az)), mul(xdir, math.sin(az)))
    t = mul(axis, float(dirn))
    b = cross(n, t)
    origin = add(cen, mul(n, rad))

    def M(p):
        return add(origin, add(mul(t, p[0]), add(mul(b, p[1]), mul(n, p[2]))))

    hinge_u, hinge_w = piv, W_CUP + 0.004
    ca, sa = math.cos(OPEN_ANGLE), math.sin(OPEN_ANGLE)

    def H(p):
        # the moving part: swung about the pivot's axle when the key stands open
        if not is_open:
            return M(p)
        du, dw = p[0] - hinge_u, p[2] - hinge_w
        return M((hinge_u + du * ca + dw * sa, p[1], hinge_w + dw * ca - du * sa))

    def ring(r, w, f):
        return [f((r * math.cos(a), r * math.sin(a), w)) for a in (2 * math.pi * (j + 0.5) / CUP_SIDES
                                                                   for j in range(CUP_SIDES))]

    def drum(r, w0, w1, f, side, top=None, bottom=None, crown=0.0):
        lo, hi = ring(r, w0, f), ring(r, w1, f)
        inside = f((0.0, 0.0, (w0 + w1) / 2))
        for j in range(CUP_SIDES):
            q = (j + 1) % CUP_SIDES
            face([lo[j], lo[q], hi[q], hi[j]], side[0] if j % 2 else side[1], side[2], inside)
        if top is not None and crown:
            # a low dome: a fan of facets up to the middle, so the upper ones catch the light
            apex = f((0.0, 0.0, w1 + crown))
            for j in range(CUP_SIDES):
                face([hi[j], hi[(j + 1) % CUP_SIDES], apex], top[0], top[1], inside)
        elif top is not None:
            face(hi, top[0], top[1], inside)
        if bottom is not None:
            face(lo, bottom[0], bottom[1], inside)

    # the chimney (sunk into the tube so it meets the curve), with its dark hole if the key is open
    drum(0.80 * rc, -0.07, W_CHIM, M, (BRASS_MID, BRASS, 0.6))
    if is_open:
        outer, inner = ring(0.80 * rc, W_CHIM, M), ring(0.60 * rc, W_CHIM, M)
        for j in range(CUP_SIDES):
            q = (j + 1) % CUP_SIDES
            face([outer[j], outer[q], inner[q], inner[j]], BRASS_LIT, 0.6, out=n)
        face(inner, HOLE, 0.0, out=n)
    # the pad, a step wider than the cup so a dark ring shows round it, and the cup
    drum(1.13 * rc, W_CHIM, W_PAD, H, (PAD, PAD, 0.0), top=(PAD, 0.0), bottom=(PAD, 0.0) if is_open else None)
    drum(rc, W_PAD, W_CUP, H, (NICKEL, LEVER, 0.9), top=(CUP, 0.9), crown=0.22 * rc)
    marks.append(("%s tube, %s key, facing %+d deg" % (tube, "OPEN" if is_open else "shut", az_deg),
                  H((0.0, 0.0, W_CUP))))
    # the lever: a ridge across the cup from its far edge to the pivot, then on to the touchpiece
    w_arm = W_CUP + 0.022
    bar(H((-0.5 * rc, 0.0, w_arm)), H((piv, 0.0, w_arm)), 0.015, LEVER_ARM, 0.7)
    bar(M((piv, 0.0, w_arm)), M((touch, 0.0, w_arm - 0.012)), 0.015, LEVER_ARM, 0.7, caps=False)
    # the pivot saddle: a dark block on the tube with the axle's ends showing either side of the lever
    box8([M((piv - 0.02, -0.04, -0.04)), M((piv + 0.02, -0.04, -0.04)), M((piv + 0.02, 0.04, -0.04)),
          M((piv - 0.02, 0.04, -0.04)),
          M((piv - 0.02, -0.04, w_arm - 0.012)), M((piv + 0.02, -0.04, w_arm - 0.012)),
          M((piv + 0.02, 0.04, w_arm - 0.012)), M((piv - 0.02, 0.04, w_arm - 0.012))], BRASS, 0.4,
         skip=("bottom",))
    bar(M((piv, -0.055, w_arm - 0.02)), M((piv, 0.055, w_arm - 0.02)), 0.012, NICKEL, 0.9)
    # the spatula touchpiece
    box8([M((touch, -0.016, w_arm - 0.03)), M((touch + 0.08, -0.03, w_arm - 0.03)),
          M((touch + 0.08, 0.03, w_arm - 0.03)), M((touch, 0.016, w_arm - 0.03)),
          M((touch, -0.016, w_arm)), M((touch + 0.08, -0.03, w_arm)),
          M((touch + 0.08, 0.03, w_arm)), M((touch, 0.016, w_arm))], LEVER, 0.9)


# the wide tube: the open key just below the bell, three shut keys down the front, two on the outer side
key("wide", 1.47, 14, 0.115, -1, 0.170, 0.22, is_open=True)
key("wide", 1.08, -18, 0.100, +1, 0.140, 0.17)
key("wide", 0.70, -18, 0.100, +1, 0.140, 0.175)
key("wide", 0.34, -18, 0.090, +1, 0.130, 0.165)
key("wide", 0.93, -88, 0.085, +1, 0.130, 0.19)
key("wide", 0.50, -88, 0.085, +1, 0.130, 0.18)
# the narrow tube: three shut keys down the front, one on its outer side
key("narrow", 0.92, 0, 0.075, +1, 0.115, 0.15)
key("narrow", 0.64, 0, 0.075, +1, 0.115, 0.14)
key("narrow", 0.36, 0, 0.075, +1, 0.115, 0.14)
key("narrow", 0.50, 85, 0.060, +1, 0.100, 0.15)

# --- tip towards the camera, centre, scale, write ------------------------------------------------------------------
TILT = math.radians(6)
ct, st = math.cos(TILT), math.sin(TILT)


def tilt(p):
    # about the x axis: the top (+y) leans towards the camera (+z), so the bell's mouth shows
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
    "about": "OPHICLEIDE: a low-poly brass bass ophicleide in tarnished brass, folded once with an up-pointing "
             "bell, a looped crook and ten big key cups (the one below the bell standing open), built by "
             "studio/scripts/models/ophicleide_model.py, centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "OPHICLEIDE",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines are not part of the model.",
    "source": {"module": "studio/scripts/models/ophicleide_model.py",
               "note": "generated by studio/scripts/models/ophicleide_model.py from the photo references in "
                       "studio/reference/models/ophicleide/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "OPHICLEIDE.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("OPHICLEIDE.json:", len(out_faces), "faces")
for label, p in marks:
    q = tilt(p)
    print("  %-38s x %+.2f  y %+.2f  z %+.2f" % ((label,) + tuple((q[i] - mid[i]) / rad for i in range(3))))
