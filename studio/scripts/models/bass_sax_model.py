"""Builds the BASS SAX low-poly model and writes studio/crates/bf-content/data/models/BASS SAX.json.

Made from the photo references in studio/reference/models/bass_sax/ (see NOTES.md there): a B flat bass saxophone,
about 1.4 m tall. A long straight conical body tube, a tight bow over the top into a slimmer tube that runs back
down beside it, a small U-bend there and the neck rising out of it to the mouthpiece (the looped crook that sets a
bass apart from a baritone); at the bottom a wide U-bow into the fat bell tube, which rises beside the body, leans
forward and flares into the upturned bell. Big round pad cups up the body and on the bell tube, pearl touch pieces,
long rods, three-spoke guards over the low keys, and a floor peg under the bow.

The lacquer is the fighter's navy with brass keywork, rings and bell rim, a gold wash inside the bell (as on the
Met's instrument), pale leather pads and white pearls. The pads are drawn as open cups seen pad side out (a brass
rim round pale leather), larger than life, because they are what the fighter throws; tubes and bell are a little
fatter than the photos so the instrument still reads at ball size.

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).
The instrument is seen from the player's right, as in the two side photos: mouthpiece to the left, bell to the
right. It is built in units of its own height, centred on its bounding box and scaled to fit a unit sphere.

Standard library only. Run: py studio/scripts/models/bass_sax_model.py
"""

import json
import math
import os
import re

NAVY = (48.0, 64.0, 112.0)
NAVY_MID = (62.0, 82.0, 144.0)
NAVY_HI = (88.0, 116.0, 200.0)
NAVY_DARK = (24.0, 28.0, 84.0)
BRASS = (230.0, 172.0, 62.0)
BRASS_DIM = (166.0, 122.0, 48.0)
GOLD_IN = (244.0, 204.0, 104.0)
GOLD_DEEP = (150.0, 104.0, 44.0)
BORE = (34.0, 26.0, 30.0)
LEATHER = (226.0, 212.0, 182.0)
PEARL = (248.0, 248.0, 240.0)
EBONITE = (26.0, 24.0, 30.0)
CORK = (176.0, 124.0, 72.0)
STEEL = (196.0, 200.0, 212.0)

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


def tube(path, radii, rgb, spec, sides=10, caps=(False, False), inward=False, hi=None):
    """A round tube along `path` with a radius at each point. `rgb` is one colour or one for each segment;
    `inward` turns the faces to the axis (the inside of the bell); `hi` paints the strip of faces that looks
    most towards the camera and up-left with a lighter colour (the lacquer's gloss)."""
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
                    c = NAVY_MID
            if inward:
                face(quad, c, spec, out=sub(mid, centroid(quad)))
            else:
                face(quad, c, spec, mid)
    if caps[0]:
        face(rings[0], rgb[0] if isinstance(rgb, list) else rgb, spec, out=mul(fr[0][0], -1.0))
    if caps[1]:
        face(rings[-1], rgb[-1] if isinstance(rgb, list) else rgb, spec, out=fr[-1][0])


GLOSS = unit((-0.40, 0.30, 0.87))      # where the lacquer's gloss sits: towards the camera, up and left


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


def spread(a, b, n):
    return [lerp(a, b, i / n) for i in range(n + 1)]


def cup(axis_pt, tube_r, d, r, guard=False):
    """An open pad cup standing off a tube: a brass rim and wall, the pale leather pad, a brass boss in its
    middle. `axis_pt` is the point on the tube's axis under it, `d` the way it faces."""
    d = unit(d)
    base = add(axis_pt, mul(d, tube_r * 0.8))
    top = add(axis_pt, mul(d, tube_r + 0.016))
    tube([base, top], [r * 0.78, r], BRASS_DIM, 0.7, sides=10)
    disc(top, d, r, BRASS, 0.95)
    disc(add(top, mul(d, 0.002)), d, r * 0.74, LEATHER, 0.0, emit=True)
    disc(add(top, mul(d, 0.004)), d, r * 0.24, BRASS, 0.95, sides=6)
    if guard:
        # a three-spoke guard standing on three feet over the cup, as on the Selmer's low keys
        ref = (0.0, 1.0, 0.0)
        u = unit(cross(ref, d))
        v = cross(d, u)
        hub = add(top, mul(d, 0.022))
        for k in range(3):
            a = math.radians(90 + 120 * k)
            out = add(mul(u, math.cos(a)), mul(v, math.sin(a)))
            foot = add(add(axis_pt, mul(d, tube_r * 0.7)), mul(out, r * 1.3))
            knee = add(add(top, mul(d, 0.02)), mul(out, r * 1.05))
            bar(hub, knee, 0.0055, BRASS, 0.95, sides=4, caps=False)
            bar(knee, foot, 0.0055, BRASS, 0.95, sides=4, caps=False)
        disc(add(hub, mul(d, 0.004)), d, 0.011, BRASS, 0.95, sides=6)


def band(c, t, r, w, rgb=BRASS):
    """A ferrule ring round a tube at `c` along `t`."""
    t = unit(t)
    tube([sub(c, mul(t, w / 2)), add(c, mul(t, w / 2))], [r, r], rgb, 0.95, sides=10, caps=(True, True))


# --- the tubes ------------------------------------------------------------------------------------------------------
BOW_Y = 0.10          # where the bottom bow meets the two straight tubes
BODY_TOP = 0.925      # where the body tube meets the top bow
BELL_X = 0.124        # the bell tube's axis; the body tube's is x = 0
DOWN_X = -0.068       # the down tube of the top loop
NECK_X = -0.132       # the neck's riser
LOOP_Y = 0.64         # the small U-bend at the foot of the loop


def body_r(y):
    return lerp(0.050, 0.031, (y - BOW_Y) / (BODY_TOP - BOW_Y))


# the body tube, bottom to top
ys = spread(BOW_Y, BODY_TOP, 8)
tube([(0.0, y, 0.0) for y in ys], [body_r(y) for y in ys], NAVY, 0.6, hi=NAVY_HI)

# the bottom bow, from the body round to the bell tube
bow = arc(BELL_X / 2, BOW_Y, BELL_X / 2, 180, 360, 8)
tube(bow, spread(0.050, 0.056, 8), NAVY, 0.6, hi=NAVY_HI)

# the bell tube: straight up beside the body, then leaning forward (and a little to the camera) into the flare
BELL = [
    (BELL_X, BOW_Y, 0.056), (BELL_X + 0.001, 0.26, 0.060), (BELL_X + 0.003, 0.42, 0.064),
    (BELL_X + 0.014, 0.52, 0.069), (BELL_X + 0.036, 0.595, 0.076), (BELL_X + 0.062, 0.650, 0.088),
    (BELL_X + 0.078, 0.682, 0.108), (BELL_X + 0.088, 0.700, 0.130),
]


def bell_pt(x, y):
    return (x, y, 0.30 * max(0.0, x - BELL_X - 0.003))


bell_path = [bell_pt(x, y) for x, y, _ in BELL]
bell_r = [r for _, _, r in BELL]
tube(bell_path, bell_r, NAVY, 0.6, sides=12, hi=NAVY_HI)
# the rolled rim, brass
fr_rim = frames(bell_path)[-1]
rim_c = bell_path[-1]
tube([rim_c, add(rim_c, mul(fr_rim[0], 0.006))], [0.130, 0.139], BRASS, 0.95, sides=12)
tube([add(rim_c, mul(fr_rim[0], 0.006)), add(rim_c, mul(fr_rim[0], 0.003))], [0.139, 0.126], BRASS, 0.95, sides=12,
     inward=True)
# the inside of the bell: a gold wash down to the dark bore
inner_path = [add(rim_c, mul(fr_rim[0], 0.003))] + bell_path[-2:2:-1]
inner_r = [0.126] + [r - 0.006 for r in bell_r[-2:2:-1]]
tube(inner_path, inner_r, [GOLD_IN, GOLD_IN, GOLD_DEEP, BORE], 0.8, sides=12, inward=True)
face(ring(inner_path[-1], inner_r[-1], frames(inner_path)[-1][1], frames(inner_path)[-1][2], 12), BORE, 0.0,
     out=(0.3, 1.0, 0.2))

# the top bow, from the body over to the down tube
top = arc(DOWN_X / 2, BODY_TOP, -DOWN_X / 2, 0, 180, 8)
tube(top, spread(0.031, 0.023, 8), NAVY, 0.6, sides=10, hi=NAVY_HI)
# the down tube
tube([(DOWN_X, BODY_TOP, 0.0), (DOWN_X, LOOP_Y, 0.0)], [0.023, 0.020], NAVY, 0.6, hi=NAVY_HI)
# the small U-bend at its foot, turning the bore back up
loop_r = (DOWN_X - NECK_X) / 2
tube(arc((DOWN_X + NECK_X) / 2, LOOP_Y, loop_r, 0, -180, 8), spread(0.020, 0.018, 8), NAVY, 0.6, hi=NAVY_HI)

# the neck: up beside the loop almost to the top, then bent back to the player
NECK_BEND_Y, BEND_R, BEND_A = 0.855, 0.05, 66.0
neck = [(NECK_X, LOOP_Y, 0.0), (NECK_X, 0.75, 0.0)]
neck += arc(NECK_X - BEND_R, NECK_BEND_Y, BEND_R, 0, BEND_A, 6)
a = math.radians(BEND_A)
aim = (-math.sin(a), math.cos(a), 0.0)       # the way the neck points after its bend
neck_end = add(neck[-1], mul(aim, 0.040))
neck.append(neck_end)
tube(neck, spread(0.018, 0.013, len(neck) - 1), NAVY, 0.6, sides=8, hi=NAVY_HI)
# the cork, the mouthpiece and its ligature
cork_end = add(neck_end, mul(aim, 0.014))
tube([neck_end, cork_end], [0.014, 0.014], CORK, 0.1, sides=8)
mp = [add(cork_end, mul(aim, s)) for s in (-0.004, 0.012, 0.045, 0.075, 0.098)]
tube(mp, [0.019, 0.022, 0.021, 0.014, 0.005], EBONITE, 0.5, sides=8, caps=(True, True))
tube([add(cork_end, mul(aim, 0.018)), add(cork_end, mul(aim, 0.040))], [0.0245, 0.0235], BRASS, 0.95, sides=8,
     caps=(True, True))

# --- rings at the joints --------------------------------------------------------------------------------------------
UP = (0.0, 1.0, 0.0)
band((0.0, BOW_Y + 0.012, 0.0), UP, body_r(BOW_Y) + 0.004, 0.022)
band((BELL_X, BOW_Y + 0.012, 0.0), UP, 0.056 + 0.0045, 0.022)
band((0.0, BODY_TOP - 0.006, 0.0), UP, body_r(BODY_TOP) + 0.0035, 0.016)
band((DOWN_X, BODY_TOP - 0.006, 0.0), UP, 0.023 + 0.003, 0.014)
band((DOWN_X, LOOP_Y + 0.008, 0.0), UP, 0.020 + 0.003, 0.014)
band((NECK_X, LOOP_Y + 0.012, 0.0), UP, 0.018 + 0.0035, 0.022)
# the double reinforcing ring round the bell tube
band((BELL_X + 0.004, 0.445, 0.0), UP, 0.065 + 0.004, 0.010)
band((BELL_X + 0.005, 0.468, 0.0), UP, 0.066 + 0.004, 0.010)
# the stays that hold the loop to the body
bar((DOWN_X, 0.70, 0.0), (0.0, 0.70, 0.0), 0.006, BRASS_DIM, 0.8, sides=4)
bar((NECK_X, 0.72, 0.0), (DOWN_X, 0.72, 0.0), 0.005, BRASS_DIM, 0.8, sides=4)
bar((0.02, 0.36, 0.0), (BELL_X - 0.02, 0.36, 0.0), 0.007, BRASS_DIM, 0.8, sides=4)

# --- the pad cups ---------------------------------------------------------------------------------------------------
# up the body: four in the upper stack, four larger ones below
UPPER = (0.38, 0.0, 0.92)
for y in (0.885, 0.817, 0.749, 0.681):
    cup((0.0, y, 0.0), body_r(y), UPPER, 0.030)
LOWER = (0.10, 0.0, 0.99)
for y, r in ((0.585, 0.034), (0.493, 0.036), (0.398, 0.038), (0.300, 0.040)):
    cup((0.0, y, 0.0), body_r(y), LOWER, r)
# the low keys on the bell tube, with their guards, and one on the front of the bottom bow
BELL_SIDE = (0.42, 0.0, 0.91)
for y, r in ((0.385, 0.044), (0.262, 0.046)):
    cup((BELL_X + 0.002, y, 0.0), 0.061, BELL_SIDE, r, guard=True)
cup((BELL_X - 0.012, 0.122, 0.0), 0.055, (0.25, -0.15, 0.95), 0.042, guard=True)
cup((0.010, 0.165, 0.0), 0.049, (-0.30, -0.10, 0.95), 0.035)

# --- rods, pearls and small fittings -----------------------------------------------------------------------------------
ROD = unit((-0.42, 0.0, 0.91))
for (y0, y1), lift in (((0.20, 0.90), 0.006), ((0.33, 0.72), 0.014)):
    p0 = add((0.0, y0, 0.0), mul(ROD, body_r(y0) + lift))
    p1 = add((0.0, y1, 0.0), mul(ROD, body_r(y1) + lift))
    bar(p0, p1, 0.0045, BRASS, 0.95, sides=4)
    for y in (y0, (y0 + y1) / 2, y1):
        post = add((0.0, y, 0.0), mul(ROD, body_r(y) + lift))
        tube([sub(post, mul(ROD, lift + 0.004)), add(post, mul(ROD, 0.004))], [0.006, 0.006], BRASS_DIM, 0.8,
             sides=5, caps=(False, True))
# the pearl touch pieces: three for each hand, on the player's side of the cups
PEARL_D = unit((-0.74, 0.0, 0.67))
for y in (0.80, 0.750, 0.70, 0.53, 0.48, 0.43):
    stem = add((0.0, y, 0.0), mul(PEARL_D, body_r(y) * 0.8))
    head = add((0.0, y, 0.0), mul(PEARL_D, body_r(y) + 0.016))
    tube([stem, head], [0.012, 0.021], BRASS, 0.9, sides=8)
    disc(head, PEARL_D, 0.021, BRASS, 0.9, sides=8)
    disc(add(head, mul(PEARL_D, 0.002)), PEARL_D, 0.0175, PEARL, 0.9, sides=8, emit=True)
# the thumb hook and the strap ring on the player's side
y = 0.60
tube([(-body_r(y) + 0.004, y, 0.006), (-body_r(y) - 0.022, y - 0.004, 0.006), (-body_r(y) - 0.030, y + 0.016, 0.006)],
     [0.007, 0.007, 0.006], EBONITE, 0.3, sides=5, caps=(True, True))
y = 0.52
tube(arc(-body_r(y) - 0.012, y, 0.013, 0, 360, 8), [0.0045] * 9, BRASS, 0.95, sides=4)
# the octave key on the neck: a small cup and its arm
disc(add(neck[4], mul(unit((0.3, 0.3, 0.9)), 0.019)), (0.3, 0.3, 0.9), 0.012, BRASS, 0.95, sides=8)
bar((NECK_X + 0.004, 0.70, 0.016), (NECK_X + 0.002, 0.84, 0.017), 0.004, BRASS, 0.95, sides=4)

# --- the floor peg under the bow --------------------------------------------------------------------------------------
PEG_X = BELL_X / 2 + 0.012
peg_top = BOW_Y - BELL_X / 2 - 0.047
tube([(PEG_X, peg_top + 0.035, 0.0), (PEG_X, peg_top - 0.012, 0.0)], [0.014, 0.012], BRASS, 0.95, sides=8,
     caps=(False, True))
bar((PEG_X, peg_top - 0.012, 0.0), (PEG_X, peg_top - 0.075, 0.0), 0.0075, STEEL, 0.9, sides=6)
tube([(PEG_X, peg_top - 0.075, 0.0), (PEG_X, peg_top - 0.095, 0.0)], [0.013, 0.015], EBONITE, 0.2, sides=8,
     caps=(True, True))
# its clamp screw
bar((PEG_X + 0.012, peg_top + 0.006, 0.0), (PEG_X + 0.034, peg_top + 0.006, 0.0), 0.005, BRASS_DIM, 0.8, sides=4)

# --- lean, centre, scale, write -------------------------------------------------------------------------------------
LEAN = math.radians(-10.0)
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
    "about": "BASS SAX: a low-poly B flat bass saxophone in navy lacquer with brass keywork, its looped crook, "
             "upturned bell, big pad cups, pearls and floor peg, built by studio/scripts/models/bass_sax_model.py, "
             "centred on its bounding box and scaled to fit a unit sphere",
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
    "name": "BASS SAX",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Lines are not part of the model.",
    "source": {"module": "studio/scripts/models/bass_sax_model.py",
               "note": "generated by studio/scripts/models/bass_sax_model.py from the photo references in "
                       "studio/reference/models/bass_sax/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BASS SAX.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BASS SAX.json:", len(out_faces), "faces")
