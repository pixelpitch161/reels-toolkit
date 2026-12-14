"""Builds the BASS TRUMPET low-poly model and writes studio/crates/bf-content/data/models/BASS TRUMPET.json.

Made from the photo references in studio/reference/models/bass_trumpet/ (see NOTES.md there): a German-style bass
trumpet in C with four rotary valves (Thein), lacquered brass with silver valve parts, about 80 cm from the mouthpiece
to the rim, its bell about a quarter of that across. A trumpet's layout, longer and fatter: the silver mouthpiece and
the lead pipe running straight back along the middle; the bell pipe along the top from the big flared bell to the
long bow at the mouthpiece end, which swings down into the bottom tube; the bottom tube along the bottom to the bow at
the bell end, which comes back up into the valve block; nested slide loops between them (the main tuning slide's long
oval, a short loop at the mouthpiece end, a loop at the bell end); four rotary valves in a row in the middle, their
silver caps facing the camera, silver levers hanging below them on a silver axle with spoon-shaped finger paddles;
silver slide sleeves, the long thumb rod, a brace and the thumb hook with its cork.

It is built in the pixels of the main photo (Thein_bass_trumpet_in_C_with_4_rotary_valves, at 1200 px wide), traced
from it: x runs to the right (the mouthpiece's rim at x = 60, the bell's rim at x = 1088), the photo's y runs down,
and z points towards the camera (the side the photo shows: the lead pipe and the valve caps towards us). The code
turns the photo's y into y up. The horn lies flat, as TRUMPET's model lies in its ball (TRUMPET.json: mouthpiece at
-x, bell at +x, valve tops up, lead pipe towards the camera), and is built for the same roster view (yaw 0, the
camera looking down 16 degrees).

Drawn fatter than life so it reads in a ball: the tubing 1.7 times thicker (FAT), the rotor caps and casings about
1.25 times bigger, the paddles about 1.5 times, the thin silver rods several times thicker; the bell and the length are
kept. The water key is left off (a stray line at ball size).

Axes: x runs left to right as the camera sees it, y is up, z points to the camera (the sprite camera looks from +z).

Standard library only. Run: python studio/scripts/models/bass_trumpet_model.py
"""

import json
import math
import os
import re

BRASS = (230.0, 166.0, 78.0)  # the lacquer: rose-gold brass, a little warmer than TRUMPET's
BRASS_LIT = (240.0, 196.0, 110.0)  # the inside of the bell and its rolled rim
BRASS_DEEP = (196.0, 128.0, 56.0)  # the inside of the bell down towards the throat
THROAT = (30.0, 20.0, 10.0)  # the bell's throat and the mouthpiece's cup, seen into (unshaded, as TRUMPET's is)
SILVER = (212.0, 214.0, 224.0)  # TRUMPET's silver
SILVER_DIM = (150.0, 154.0, 166.0)
CORK = (120.0, 84.0, 60.0)

FAT = 1.7  # tubing drawn this much thicker than life
R_TUBE = 10.5 * FAT  # the main tubing's radius (photo px: about 21 px across)
R_SLIDE = 9.0 * FAT  # the slide loops'
TIP_X = 0.0  # degrees: the horn lies flat, as TRUMPET's model does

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


def P(x, y, z=0.0):
    """A point given in the photo's pixels (y down) as the model's (y up)."""
    return (float(x), float(-y), float(z))


def face(pts, rgb, spec, inside=None, out=None, two=False, emit=False):
    """A flat face; its normal points away from `inside` (a point inside the solid) or along `out`. Degenerate faces
    are dropped."""
    c = cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))
    if math.sqrt(c[0] ** 2 + c[1] ** 2 + c[2] ** 2) < 1e-9:
        return
    n = unit(c)
    d = sub(centroid(pts), inside) if inside is not None else out
    if d is not None and dot(n, d) < 0:
        n = (-n[0], -n[1], -n[2])
        pts = pts[::-1]
    faces.append({"P": [list(p) for p in pts], "rgb": rgb, "spec": spec, "n": list(n), "two": two, "emit": emit})


# --- tubes --------------------------------------------------------------------------------------------------------
def frames(path, closed=False):
    """A tangent and a normal at each point of the path (the normal carried along by parallel transport, starting
    from +z, i.e. towards the camera, wherever the path allows)."""
    k = len(path)
    ts = []
    for i in range(k):
        if closed:
            a, b = path[i - 1], path[(i + 1) % k]
        else:
            a, b = path[max(i - 1, 0)], path[min(i + 1, k - 1)]
        ts.append(unit(sub(b, a)))
    ref = (0.0, 0.0, 1.0) if abs(ts[0][2]) < 0.9 else (0.0, 1.0, 0.0)
    n = unit(sub(ref, mul(ts[0], dot(ref, ts[0]))))
    ns = []
    for t in ts:
        n = unit(sub(n, mul(t, dot(n, t))))
        ns.append(n)
    return ts, ns


def tube(path, radius, sides=8, spec=0.85, rgb=BRASS, closed=False, caps=(False, False)):
    """A tube along the path (a list of points) with a `sides`-sided section; radius is a number or one per point.
    Open ends can be capped."""
    k = len(path)
    rs = radius if isinstance(radius, (list, tuple)) else [radius] * k
    ts, ns = frames(path, closed)
    rings = []
    for p, t, n, r in zip(path, ts, ns, rs):
        b = cross(t, n)
        ring = []
        for j in range(sides):
            a = 2 * math.pi * (j - 0.5) / sides  # facet 0 faces along n (+z where it can)
            ring.append(add(p, add(mul(n, r * math.cos(a)), mul(b, r * math.sin(a)))))
        rings.append(ring)
    last = k if closed else k - 1
    for i in range(last):
        i2 = (i + 1) % k
        mid = mul(add(path[i], path[i2]), 0.5)
        for j in range(sides):
            j2 = (j + 1) % sides
            face([rings[i][j], rings[i][j2], rings[i2][j2], rings[i2][j]], rgb, spec, mid)
    if not closed:
        if caps[0]:
            face(rings[0], rgb, spec, out=mul(ts[0], -1.0))
        if caps[1]:
            face(rings[-1], rgb, spec, out=ts[-1])


def arc(cx, cy, rx, ry, a0, a1, n, z):
    """n + 1 points (photo px) on an ellipse in the plane z, from angle a0 to a1 (degrees; 90 is down the photo)."""
    return [P(cx + rx * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
              cy + ry * math.sin(math.radians(a0 + (a1 - a0) * i / n)), z) for i in range(n + 1)]


def loop(x_left, x_right, y_top, y_bot, z, r, rgb=BRASS, ends=("round", "round")):
    """A slide loop: a stadium of two straight legs (y_top and y_bot) and half-round ends; an end that is "open" is
    left off (the legs run into the valve block there)."""
    ry = (y_bot - y_top) / 2
    cy = y_top + ry
    right = arc(x_right - ry, cy, ry, ry, -90.0, 90.0, 6, z)  # the right end, from the top leg to the bottom leg
    left = arc(x_left + ry, cy, ry, ry, 90.0, 270.0, 6, z)  # the left end, from the bottom leg to the top leg
    if ends == ("round", "round"):
        tube(right + left, r, 8, 0.85, rgb, closed=True)
    elif ends[0] == "open":
        tube([P(x_left, y_top, z)] + right + [P(x_left, y_bot, z)], r, 8, 0.85, rgb)
    else:
        tube([P(x_right, y_bot, z)] + left + [P(x_right, y_top, z)], r, 8, 0.85, rgb)


# --- the bell: a surface of revolution about the axis y = Y_BELL, z = 0 (radius against x), traced from the photo -----
Y_BELL = 290.0
BELL = [(1088.0, 133.0), (1080.0, 130.0), (1055.0, 120.0), (1020.0, 97.0), (970.0, 67.0), (920.0, 49.0),
        (870.0, 37.0), (770.0, 22.0), (640.0, R_TUBE + 2.0)]
NB = 16
BELL_IN = 3.0  # the wall's thickness seen at the rim
X_THROAT = 920.0  # the inside is drawn down to here, then closed with a dark throat


def bell_ring(x, r):
    out = []
    for j in range(NB):
        a = math.pi / 2 + 2 * math.pi * (j - 0.5) / NB  # facet 0 faces the camera (+z)
        out.append((x, -Y_BELL + r * math.sin(a), r * math.cos(a)))
    return out


outer = [bell_ring(x, r) for x, r in BELL]
for i in range(len(BELL) - 1):
    xm = (BELL[i][0] + BELL[i + 1][0]) / 2
    for j in range(NB):
        j2 = (j + 1) % NB
        face([outer[i][j], outer[i][j2], outer[i + 1][j2], outer[i + 1][j]], BRASS, 0.9, (xm, -Y_BELL, 0.0))
inner_prof = [(x, r - BELL_IN) for x, r in BELL if x >= X_THROAT]
inner = [bell_ring(x, r) for x, r in inner_prof]
for i in range(len(inner_prof) - 1):
    for j in range(NB):
        j2 = (j + 1) % NB
        quad = [inner[i][j], inner[i][j2], inner[i + 1][j2], inner[i + 1][j]]
        c = centroid(quad)
        away = add(c, mul(unit((0.0, c[1] + Y_BELL, c[2])), 1.0))  # a point outside the wall: the normal looks in
        face(quad, BRASS_LIT if i <= 1 else BRASS_DEEP, 0.6, away)
# the rolled rim: a flat lip from the inside edge out past the outer surface, and its outer edge turned back
lip_top = bell_ring(BELL[0][0] + 1.0, BELL[0][1] + 5.0)
lip_bot = bell_ring(BELL[0][0] - 6.0, BELL[0][1] + 4.0)
for j in range(NB):
    j2 = (j + 1) % NB
    face([inner[0][j], inner[0][j2], lip_top[j2], lip_top[j]], BRASS_LIT, 0.8, out=(1.0, 0.0, 0.0))
    face([lip_top[j], lip_top[j2], lip_bot[j2], lip_bot[j]], BRASS_LIT, 0.8, (BELL[0][0] - 3.0, -Y_BELL, 0.0))
face(inner[-1], THROAT, 0.0, out=(1.0, 0.0, 0.0), emit=True)

# --- the bell section: the bell pipe along the top, the long bow at the mouthpiece end, the bottom tube, the bow at
# the bell end, back up into the valve block (behind the slides) ------------------------------------------------------
Z_BACK = -10.0
BOW_L = arc(240.0, 402.0, 76.0, 114.0, 270.0, 90.0, 8, Z_BACK)  # from the top (y 288) round to the bottom (y 516)
BOW_R = arc(790.0, 436.0, 78.0, 80.0, 90.0, -90.0, 8, Z_BACK)  # from the bottom (y 516) round to (y 356)
SECTION = ([P(650.0, Y_BELL, Z_BACK), P(450.0, 289.0, Z_BACK)] + BOW_L + [P(520.0, 516.0, Z_BACK)] + BOW_R
           + [P(700.0, 356.0, Z_BACK), P(625.0, 362.0, Z_BACK)])
tube(SECTION, R_TUBE, 8, 0.85)
# the bell's joint: a band round the bell pipe where the flare starts
tube([P(626.0, Y_BELL, 0.0), P(648.0, Y_BELL, 0.0)], R_TUBE + 3.0, 8, 0.9, BRASS_LIT, caps=(True, True))

# --- the slide loops: the main tuning slide's long oval (behind the valves), a short loop at the mouthpiece end, a
# loop at the bell end, with silver sleeves where they slide --------------------------------------------------------
loop(315.0, 728.0, 336.0, 486.0, -2.0, R_SLIDE)  # the main tuning slide
loop(245.0, 440.0, 376.0, 438.0, 6.0, R_SLIDE * 0.9, ends=("round", "open"))  # the short loop, mouthpiece end
loop(600.0, 760.0, 372.0, 496.0, 8.0, R_SLIDE * 0.95, ends=("open", "round"))  # the loop at the bell end
tube([P(272.0, 318.0, 10.0), P(560.0, 318.0, 10.0)], R_SLIDE * 0.95, 8, 0.95, SILVER, caps=(True, True))  # sleeve
tube([P(276.0, 318.0, 10.0), P(276.0, 336.0, 2.0)], R_SLIDE * 0.8, 6, 0.85)  # its crook into the main slide
tube([P(560.0, 318.0, 10.0), P(590.0, 318.0, 6.0), P(612.0, 340.0, 2.0)], R_SLIDE * 0.8, 6, 0.85)
for xa, xb in ((285.0, 360.0),):
    tube([P(xa, 512.0, -4.0), P(xb, 512.0, -4.0)], R_TUBE + 2.5, 8, 0.95, SILVER, caps=(True, True))

# --- the mouthpiece and the lead pipe: straight back along the middle, in front, then down into the valve block ------
Y_LEAD = 348.0
Z_LEAD = 16.0
mp = [(60.0, 22.0), (68.0, 22.0), (84.0, 15.0), (100.0, 9.0), (130.0, 8.0)]
tube([P(x, Y_LEAD, Z_LEAD) for x, _ in mp], [r for _, r in mp], 10, 0.95, SILVER, caps=(False, False))
cup = [P(60.0, Y_LEAD + 17.0 * math.sin(2 * math.pi * j / 10), Z_LEAD + 17.0 * math.cos(2 * math.pi * j / 10))
       for j in range(10)]
face(cup, THROAT, 0.0, out=(-1.0, 0.0, 0.0), emit=True)  # the cup
rim_o = [P(60.0, Y_LEAD + 22.0 * math.sin(2 * math.pi * j / 10), Z_LEAD + 22.0 * math.cos(2 * math.pi * j / 10))
         for j in range(10)]
for j in range(10):  # the cup's rim, a silver annulus
    j2 = (j + 1) % 10
    face([cup[j], rim_o[j], rim_o[j2], cup[j2]], SILVER, 0.95, out=(-1.0, 0.0, 0.0))
tube([P(128.0, Y_LEAD, Z_LEAD), P(178.0, Y_LEAD, Z_LEAD)], 11.0, 8, 0.95, SILVER_DIM, caps=(True, True))  # receiver
LEAD = [P(178.0, Y_LEAD, Z_LEAD), P(420.0, Y_LEAD, Z_LEAD), P(700.0, Y_LEAD, Z_LEAD)]
LEAD += arc(700.0, 398.0, 50.0, 50.0, -90.0, 90.0, 5, Z_LEAD)[1:] + [P(650.0, 448.0, 12.0)]
tube(LEAD, [9.0 * FAT] * 3 + [10.0 * FAT] * 6, 8, 0.85)

# --- the four rotary valves: casings (their axes towards the camera), silver caps with a boss, the knuckles below ----
VALVES = [442.0, 497.0, 555.0, 612.0]
Y_VALVE = 372.0
R_CASE = 27.0
for x in VALVES:
    tube([P(x, Y_VALVE, -14.0), P(x, Y_VALVE, 20.0)], R_CASE, 10, 0.85, BRASS, caps=(True, False))
    tube([P(x, Y_VALVE, 20.0), P(x, Y_VALVE, 26.0)], R_CASE + 2.0, 10, 0.95, SILVER, caps=(False, True))  # the cap
    tube([P(x, Y_VALVE, 26.0), P(x, Y_VALVE, 31.0)], 7.0, 6, 0.9, SILVER_DIM, caps=(False, True))  # its boss
    tube([P(x, Y_VALVE + 20.0, 4.0), P(x, 458.0, 4.0)], R_SLIDE * 0.85, 6, 0.85)  # the knuckle below
    # the linkage: a silver crank from the boss down to the lever
    tube([P(x + 4.0, Y_VALVE + 8.0, 32.0), P(x + 18.0, 470.0, 32.0)], 3.4, 4, 0.9, SILVER, caps=(True, True))

# --- the levers: a silver axle along the bottom of the valve block, a spoon-shaped paddle hanging from each ----------
Y_AXLE = 472.0
Z_LEVER = 32.0
tube([P(418.0, Y_AXLE, Z_LEVER), P(646.0, Y_AXLE, Z_LEVER)], 6.0, 6, 0.95, SILVER, caps=(True, True))
PADDLES = [(470.0, 524.0), (505.0, 524.0), (540.0, 526.0), (575.0, 540.0)]  # each paddle's x and its spoon's centre y
for px, py in PADDLES:
    tube([P(px, Y_AXLE, Z_LEVER), P(px, py - 12.0, Z_LEVER)], 3.4, 4, 0.9, SILVER, caps=(False, False))
    spoon = [P(px + 11.0 * math.sin(2 * math.pi * j / 8), py + 17.0 * math.cos(2 * math.pi * j / 8), Z_LEVER + 2.0)
             for j in range(8)]
    face(spoon, SILVER, 0.95, out=(0.0, 0.0, 1.0), two=True)

# --- the silver work: the long thumb rod, the brace at the mouthpiece end, the thumb hook with its cork
tube([P(292.0, 427.0, 26.0), P(736.0, 427.0, 26.0)], 3.8, 4, 0.9, SILVER, caps=(True, True))  # the thumb rod
tube([P(290.0, 332.0, 14.0), P(290.0, 512.0, 14.0)], 3.8, 4, 0.9, SILVER, caps=(True, True))  # the brace
HOOK = [P(556.0, 332.0, 18.0), P(540.0, 300.0, 18.0), P(508.0, 268.0, 18.0), P(486.0, 252.0, 18.0)]
tube(HOOK, 3.8, 4, 0.9, SILVER, caps=(True, False))
tube([P(486.0, 252.0, 18.0), P(476.0, 245.0, 18.0)], 6.5, 6, 0.3, CORK, caps=(True, True))


# --- pose, centre, scale, write ----------------------------------------------------------------------------------------
def rot(p):
    e = math.radians(TIP_X)  # about x: the top (+y) turns towards the camera (+z)
    return (p[0], p[1] * math.cos(e) - p[2] * math.sin(e), p[1] * math.sin(e) + p[2] * math.cos(e))


for f in faces:
    f["P"] = [list(rot(p)) for p in f["P"]]
    f["n"] = list(rot(f["n"]))

pts = [p for f in faces for p in f["P"]]
lo = [min(p[i] for p in pts) for i in range(3)]
hi = [max(p[i] for p in pts) for i in range(3)]
mid = [(lo[i] + hi[i]) / 2 for i in range(3)]
rad = max(math.sqrt(sum((p[i] - mid[i]) ** 2 for i in range(3))) for p in pts)

out_faces = []
for f in faces:
    Pn = [[(p[i] - mid[i]) / rad for i in range(3)] for p in f["P"]]
    out_faces.append({"P": Pn, "emit": f["emit"], "gid": 2, "n": f["n"], "rgb": [float(c) for c in f["rgb"]],
                      "spec": f["spec"], "two": f["two"]})

doc = {
    "about": "BASS TRUMPET: a low-poly German-style bass trumpet with four rotary valves, lacquered brass with silver "
             "valve caps, levers and paddles, lying flat as TRUMPET's model does (mouthpiece at -x, bell at +x, lead "
             "pipe and valve caps towards the camera), built by studio/scripts/models/bass_trumpet_model.py, centred "
             "on its bounding box and scaled to fit a unit sphere",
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
    "name": "BASS TRUMPET",
    "note": "faces are in the order the model builder made them; the sprite renderer draws them in this order (a later "
            "face wins only where it is strictly nearer). Built for TRUMPET's roster view (yaw 0).",
    "source": {"module": "studio/scripts/models/bass_trumpet_model.py",
               "note": "generated by studio/scripts/models/bass_trumpet_model.py from the photo references in "
                       "studio/reference/models/bass_trumpet/",
               "size": 1.0, "yaw": 0},
}

here = os.path.dirname(os.path.abspath(__file__))
dst = os.path.join(here, "..", "..", "crates", "bf-content", "data", "models", "BASS TRUMPET.json")
with open(dst, "w", encoding="utf-8", newline="\n") as fh:
    text = json.dumps(doc, indent=1, sort_keys=True)
    # one vertex (or normal, or colour) per line, as the other model files have them
    num = r"(-?[0-9.eE+-]+)"
    text = re.sub(r"\[\s*" + num + r",\s*" + num + r",\s*" + num + r"\s*\]", r"[\1, \2, \3]", text)
    fh.write(text + "\n")
print("BASS TRUMPET.json:", len(out_faces), "faces")
