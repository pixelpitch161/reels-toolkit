"""Synth colour designs: the synth's own black case, white keys and wooden back rail with the fighter's cyan, and
white, silver, cream or wood as a third tone. The sloping control panel is the biggest surface, then the keys and the
end cheeks."""
import sys
from synth import *
D = {}
def design(f): D[f.__name__] = f; return f

KNOB_XZ = [(-0.667, -0.049), (-0.544, -0.049), (-0.42, -0.049), (-0.05, -0.049), (0.073, -0.049), (0.197, -0.049), (0.32, -0.049)] + \
          [(x, z) for z in (-0.181, -0.314) for x in (-0.667, -0.544, -0.42, -0.297, -0.174, -0.05, 0.073, 0.197, 0.32)]
SILVER = (196.0, 198.0, 204.0); GREY = (110.0, 112.0, 120.0)
def cl(k): return min(1.0, max(0.0, k))
def frac(v): return v - math.floor(v)
def xz(u, v): return XL + u * (XR - XL), 0.19 - v * 0.67
def glow(c): return Flat(c, emit=True)

def seg_d(x, y, pts, w):
    best = -9.0
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        dx, dy = bx - ax, by - ay; l2 = dx * dx + dy * dy or 1e-9
        t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / l2))
        best = max(best, w - math.hypot(x - ax - t * dx, y - ay - t * dy))
    return best

def keygap(col, u, gap=0.06):
    """Keep a thin dark gap at each key's edge so the keys still read."""
    return (60.0, 60.0, 64.0) if (u < gap or u > 1 - gap) else col

@design
def today():
    return job().build()

# ------------------------------------------------------------ plain and simple
@design
def cyan_cheeks():
    j = job(); j.face(CHEEKS, CYAN); return j.build()

@design
def cyan_panel():
    j = job(); j.face(PANEL, CYAN_D); j.face(PANEL_SIDES, shade(CYAN_D, 0.7)); return j.build()

@design
def cyan_case():
    j = job(); j.face(FRONT + ENDS, CYAN_D); j.face(CHEEKS, CYAN_D); return j.build()

@design
def cyan_knobs():
    j = job(); j.face(CAPS, CYAN); j.face(KNOB_SIDES, CYAN_D); j.face(SLIDERS, CYAN); return j.build()

@design
def cyan_sharps():
    j = job(); blacks(j, lambda k: CYAN_D); return j.build()

@design
def glow_steps():
    j = job(); j.face(STEPS, CYAN, emit=True); j.face(LIT, WHITE, emit=True); j.face(LCD_SEG, CYAN_L, emit=True); j.face(SCREEN, TEAL, emit=True)
    return j.build()

# ------------------------------------------------------------ with a third tone
@design
def reverse_keys():
    j = job(); whites(j, lambda k, u, v: keygap(BLACK, u)); blacks(j, lambda k: WHITE); j.face(CHEEKS, CYAN)
    return j.build()

@design
def arctic():
    j = job(); j.face(CASE + PANEL + PANEL_SIDES + BACKWALL, WHITE); j.face(CHEEKS, CYAN); j.face(CAPS, CYAN); j.face(KNOB_SIDES, SILVER)
    j.face(STEPS, (200.0, 204.0, 212.0)); j.face(PADS, SILVER); return j.build()

@design
def wood_cyan():
    j = job(); j.face(CHEEKS, WOODC); j.face(PANEL, CYAN_D); j.face(PANEL_SIDES, shade(CYAN_D, 0.7)); j.face(CAPS, BLACK)
    return j.build()

@design
def silver():
    j = job()
    panel(j, lambda u, v: mix(SILVER, (176.0, 178.0, 186.0), h01(int(v * 60))))
    j.face(PANEL_SIDES, shade(SILVER, 0.7)); j.face(CAPS, CYAN); j.face(KNOB_SIDES, BLACK); j.face(CHEEKS, BLACK); j.face(STEPS, BLACK)
    return j.build()

@design
def stripes():
    j = job()
    def f(u, v):
        if v < 0.05: return CYAN
        if v < 0.075: return WHITE
        if 0.93 < v: return CYAN
        if 0.905 < v <= 0.93: return WHITE
        return None
    panel(j, f, 0.012); j.face(CHEEKS, BLACK); return j.build()

@design
def ice_keys():
    j = job(); whites(j, lambda k, u, v: keygap(CYAN_L, u, 0.05)); j.face(CHEEKS, WHITE); j.face(CAPS, WHITE); j.face(SLIDERS, CYAN)
    return j.build()

# ------------------------------------------------------------ fades
@design
def panel_fade():
    j = job(); panel(j, lambda u, v: ramp([(0.0, CYAN), (0.45, CYAN_D), (1.0, CASEC)], v)); j.face(PANEL_SIDES, shade(CYAN_D, 0.6))
    return j.build()

@design
def key_fade():
    j = job(); whites(j, lambda k, u, v: keygap(mix(WHITE, CYAN, k / (NKEYS - 1)), u, 0.05)); j.face(CHEEKS[:6], WHITE); j.face(CHEEKS[6:], CYAN)
    return j.build()

@design
def underglow():
    j = job(); front(j, lambda u, v: glow(mix(CYAN, CASEC, smooth(cl(v / 0.9)))))
    j.paint_quads(ENDS, lambda c: glow(mix(CYAN, CASEC, smooth(cl((c.y + 0.18) / 0.15)))), 0.02)
    j.face(CHEEKS, CYAN_D); return j.build()

@design
def halos():
    j = job()
    def f(u, v):
        x, z = xz(u, v); d = min(math.hypot(x - kx, z - kz) for kx, kz in KNOB_XZ)
        if d < 0.032: return glow(CYAN_L)
        if d < 0.058: return glow(mix(CYAN, CASEC, smooth((d - 0.032) / 0.026)))
        return CASEC
    panel(j, f, 0.009); j.face(CAPS, BLACK); j.face(CHEEKS, BLACK); return j.build()

# ------------------------------------------------------------ patterns and decals
@design
def synthwave():
    j = job()
    def f(u, v):
        x, z = xz(u, v)
        if v > 0.55:                                    # sky and sun behind the horizon
            sx, sz = 0.0, -0.40; r = math.hypot(x - sx, (z - sz) * 1.0)
            if r < 0.20 and not (z > -0.36 and frac((z + 0.36) / 0.03) > 0.6): return glow(mix(WHITE, CYAN, cl((z + 0.60) / 0.4)))
            return mix(TEAL, CASEC, cl((v - 0.55) / 0.45))
        d = (0.55 - v) / 0.55                           # 0 horizon .. 1 front
        depth = 1.0 / (d + 0.08)
        if frac(depth * 0.9) < 0.10 + 0.15 * d: return glow(CYAN)
        X = x / (d + 0.06) * 0.95 / 0.14
        if abs(X - round(X)) < 0.04 + 0.05 * d and d > 0.06: return glow(CYAN)
        return BLACK
    panel(j, f, 0.009); j.face(CHEEKS, CYAN_D); return j.build()

@design
def waveform():
    j = job()
    def wave(u):
        if u < 0.36: return math.sin(u / 0.36 * 4 * math.pi)
        if u < 0.68: return 1.0 if frac((u - 0.36) / 0.32 * 2) < 0.5 else -1.0
        return 2 * frac((u - 0.68) / 0.32 * 2.5) - 1
    pts = [(XL + k / 600 * (XR - XL), 0.19 - (0.47 + 0.22 * wave(k / 600)) * 0.67) for k in range(601)]
    for k in range(1, len(pts)):                            # vertical edges for the square and saw
        pass
    def f(u, v):
        x, z = xz(u, v)
        if seg_d(x, z, pts[max(0, int(u * 600) - 30):int(u * 600) + 30], 0.016) > 0: return glow(CYAN)
        if abs(v - 0.47) < 0.004: return GREY
        return None
    panel(j, f, 0.01); j.face(CHEEKS, CYAN_D); return j.build()

@design
def piano_roll():
    j = job()
    def f(u, v):
        lane = int(v * 14); fr = frac(v * 14)
        if fr < 0.07: return (40.0, 42.0, 48.0)
        bar = u * 16
        if frac(bar) < 0.03: return (40.0, 42.0, 48.0)
        s = int(bar)
        if h01(lane, s, 3) < 0.30 or (h01(lane, s - 1, 3) < 0.30 and h01(lane, s, 7) < 0.5):
            return glow(CYAN_L) if fr > 0.80 else glow(CYAN)
        return BLACK
    panel(j, f, 0.009); j.face(CHEEKS, BLACK); return j.build()

@design
def chord():
    j = job(); lit = {7, 9, 11, 14}
    whites(j, lambda k, u, v: keygap(glow(CYAN) if k in lit else WHITE, u, 0.05) if k in lit else None)
    blacks(j, lambda k: CYAN_D if k == 6 else BLACK)
    j.face(STEPS[::12], CYAN, emit=True); j.face(CHEEKS, CYAN_D); return j.build()

CABLES = [((-0.62, -0.05), (-0.30, 0.10), (0.06, -0.31), CYAN), ((-0.42, -0.31), (-0.02, -0.02), (0.30, -0.18), WHITE),
          ((0.19, -0.05), (0.45, 0.06), (0.62, -0.10), CYAN), ((-0.70, -0.18), (-0.50, 0.00), (-0.18, -0.18), WHITE)]
def bez(p0, p1, p2, n=24):
    return [((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0], (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]) for t in (i / n for i in range(n + 1))]
_CB = [(bez(a, b, c), col, a, c) for a, b, c, col in CABLES]
@design
def patch_cables():
    j = job()
    def f(u, v):
        x, z = xz(u, v)
        for pts, col, a, c in reversed(_CB):
            for e in (a, c):
                if math.hypot(x - e[0], z - e[1]) < 0.022: return BLACK
            d = seg_d(x, z, pts, 0.014)
            if d > 0: return shade(col, 0.75) if d < 0.004 else col
        return None
    panel(j, f, 0.008); j.face(CHEEKS, CYAN_D); return j.build()

@design
def tron():
    j = job(); j.face(CASE + PANEL_SIDES + BACKWALL + CHEEKS, BLACK)
    def f(u, v):
        x, z = xz(u, v)
        if min(u * 1.66, (1 - u) * 1.66, v * 0.67, (1 - v) * 0.67) < 0.012: return glow(CYAN)
        for x0, x1, z0, z1 in ((-0.72, 0.38, -0.36, 0.0), (0.48, 0.77, -0.41, -0.16), (0.48, 0.77, 0.01, 0.12), (-0.58, -0.32, 0.06, 0.15)):
            if x0 <= x <= x1 and z0 <= z <= z1 and min(x - x0, x1 - x, z - z0, z1 - z) < 0.007: return glow(CYAN)
        return BLACK
    panel(j, f, 0.009)
    front(j, lambda u, v: glow(CYAN) if abs(v - 0.5) < 0.08 else BLACK, 0.02)
    j.face(CAPS, (40.0, 42.0, 48.0)); blacks(j, lambda k: BLACK); return j.build()

@design
def spectrum():
    j = job()
    def f(u, v):
        b = int(u * 28); fr = frac(u * 28)
        if fr < 0.18: return BLACK
        hgt = 0.25 + 0.6 * abs(math.sin(b * 0.55)) * (0.6 + 0.4 * h01(b, 9))
        seg = frac(v * 18)
        if seg < 0.25: return BLACK
        if v < hgt - 0.06: return glow(CYAN)
        if v < hgt: return glow(WHITE)
        return BLACK
    panel(j, f, 0.008); j.face(CHEEKS, CYAN_D); return j.build()

@design
def halftone():
    j = job()
    def f(u, v):
        x, z = xz(u, v); s = 0.045
        cx = (round(x / s)) * s; cz = (round(z / s)) * s
        r = s * 0.5 * (1 - v) ** 0.8
        return CYAN if math.hypot(x - cx, z - cz) < r else CASEC
    panel(j, f, 0.009); j.face(CHEEKS, CYAN); return j.build()


if __name__ == '__main__':
    names = sys.argv[1:] or list(D)
    show([(n, D[n]()) for n in names], f'/tmp/sy_{names[0]}.png', cols=3)
