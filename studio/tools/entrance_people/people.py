"""A crowd of pixel-art people for look try-outs (numpy only). Everyone is drawn natively at their size, in three tones a
material plus a crisp 1 px rim of light, with no soft edges (alpha is 0 or 255).

    import sys; sys.path.insert(0, '/home/claude/lab/kit')
    from people import person, crowd, rows, umbrella, sign_at, OUTFITS

    warm = {'rim': (255, 214, 150),        # the edge light's colour
            'rim_dir': (0, -1),            # where it comes FROM on the screen (left out: up; for the sides: toward the ring)
            'amb': (.56, .50, .66),        # times every colour
            'key': (.42, .36, .26)}        # added to amb on the lit side
    far  = rows(-6, 366, 66, 5, 4, 4, teams=(c1, c2), view='front', curve=12, dark=(60, .5, 120, .95))
    near = rows(-6, 366, 560, 3, 11, 13, gap=3.2, teams=(c1, c2), view='back', dark=(560, 1, 640, .5), seed=7)
    crowd(img, far + near, t, beat, energy=.4, light=warm, outfit='hats30')          # every frame; changes img

    rgba, (ax, ay) = person(3, 'back', 12, 'winter', team=(255, 140, 50), pose='arms', light=warm)

person(seed, view, r, outfit, team, pose, light, **over)
    view    'back', 'front', 'side_l' (stands left of the ring, looks right), 'side_r'
    r       the head's radius, 3 to 13 (bigger works, the hands then stay as at 13). A person is about 4.2 r wide
    outfit  OUTFITS: modern winter rain hats30 gaslight seventies eighties formal pyjama western summer street future marching
    team    a fighter's colour: a scarf, a hat, a shirt or more of it takes the colour, shaded
    pose    'idle' 'arms' 'one' 'clap' 'phone' 'point' 'lean' 'sign' 'shock' 'sit' 'wave' and 'fold' (arms folded, front)
    over    lift=0..1 how far raised arms are up; legs=True a whole standing body (8 r below the head's middle);
            body=5.6 where the body is cut off, in r; dx=1 the head this many pixels aside; mouth='open'/'shut';
            phase=0..3 the held-up scarf's swing; clap: lift=0 hands apart, 1 together;
            or anything of the look: hat='cowboy', hair='afro', top='suit', hat_c=, top_c=, hair_c=, skin= (rgb),
            scarf=1, scarf_c=, face='beard'/'moustache'/'glasses'/'sunglasses'/None, pat='hstripe'/'dots'/'check'...
    Seeds that follow each other hardly ever show the same kind twice: seeds 0..10 show most of an outfit's kinds.

crowd(img, spots, t, beat, energy, light, outfit, view, dark, ring, glow)
    spots   dicts {x, y (the head's middle), r, seed, team, view, outfit, pose, light}; what is missing falls back to the
            arguments. Without a pose they do as they like (hop, sway, cheer, clap, film); with one they keep it. Also:
            'energy', 'dark', 'still': True (no hop), 'umbrella': True, False or a colour, and everything of `over`.
    dark    a number 0..1, (y0, k0, y1, k1) from row y0 to y1, or a function (x, y) -> number: dims light and rim
    ring    (x, y) of the ring's middle: the rim then comes from there for everyone whose light has no 'rim_dir'
    glow    phones light up what is round them
sign_at(r)  where to draw the sign over someone in the pose 'sign' (they stand still for it)
umbrella(r, colour, light, second=)   to be placed on the same point as the head it is held over
rows(...)   blocks of seats, see there. Many people with bare arms up need gap >= 3
"""
import math
import colorsys
import numpy as np

W, H = 360, 640

# ------------------------------------------------------------------------------------------------ small tools

def _h(seed, k):
    """A steady pseudo random number 0..1 for a seed and a purpose."""
    x = (int(seed) * 0x9E3779B1 + int(k) * 0x85EBCA77 + 0x1234567) & 0xFFFFFFFF
    x ^= x >> 15
    x = (x * 0x2C1B3C6D) & 0xFFFFFFFF
    x ^= x >> 12
    x = (x * 0x297A2D39) & 0xFFFFFFFF
    x ^= x >> 15
    return x / 4294967296.0


def _pick(seq, seed, k):
    return seq[int(_h(seed, k) * len(seq)) % len(seq)]


def _sh(m, dx, dy):
    """Mask m moved by dx, dy (the bottom edge goes on, so a cut-off body has no lower edge)."""
    o = np.zeros_like(m)
    h, w = m.shape
    ys, yd = (0, dy) if dy >= 0 else (-dy, 0)
    xs, xd = (0, dx) if dx >= 0 else (-dx, 0)
    o[yd:h - ys, xd:w - xs] = m[ys:h - yd, xs:w - xd]
    if dy < 0:
        o[h + dy:, xd:w - xs] = m[h - 1:, xs:w - xd]
    return o


def _mix(a, b, k):
    return tuple(a[i] + (b[i] - a[i]) * k for i in range(3))


# ------------------------------------------------------------------------------------------------ the pen

class _Fig:
    """One figure being drawn: an index picture (material, tone). Parts are put into a group; `flush` gives the group its
    rim of light and its contact shadow on what is behind it. Tones: 0 dark, 1 middle, 2 light, 3 rim, 4 half rim."""

    def __init__(self, r, view, ldir, above, below, half):
        self.r, self.p, self.view = r, 1.0 / r, view
        self.x0, self.y0 = half, above
        ys, xs = np.mgrid[-above:below + 1, -half:half + 1].astype(np.float32)
        self.X, self.Y = xs, ys
        self.U, self.V = xs / r, ys / r
        self.o = (0, 0)
        self.mat = np.zeros(xs.shape, np.uint8)
        self.tone = np.zeros(xs.shape, np.uint8)
        self.gm = np.zeros(xs.shape, np.uint8)
        self.gt = np.zeros(xs.shape, np.uint8)
        self.mats = [((0, 0, 0), 'none')]
        z = {'back': .28, 'front': .80, 'side': .50}[view]
        n = math.sqrt(1 + z * z)
        self.L, self.nor, self.lamp = ldir, None, None
        self.l3 = (ldir[0] / n, ldir[1] / n, z / n)
        yy, xx = np.indices(xs.shape)
        self.bay = np.where((yy + xx) % 2 == 0, .035, -.035).astype(np.float32) if r >= 7 else np.zeros(xs.shape, np.float32)

    def m(self, c, kind='cloth'):
        c = tuple(int(v) for v in c)
        if (c, kind) in self.mats:
            return self.mats.index((c, kind))
        self.mats.append((c, kind))
        return len(self.mats) - 1

    def at(self, ox, oy):
        """Moves the origin (whole pixels)."""
        self.o = (ox, oy)
        self.U, self.V = (self.X - ox) / self.r, (self.Y - oy) / self.r

    def el(self, u0, v0, ru, rv, g=.35):
        """An ellipse: its mask and its shade as a ball."""
        a = (self.U - u0) / (ru + g * self.p)
        b = (self.V - v0) / (rv + g * self.p)
        d = a * a + b * b
        s = .5 + .5 * (a * self.l3[0] + b * self.l3[1] + np.sqrt(np.maximum(0, 1 - d)) * self.l3[2])
        m = d <= 1
        if self.r <= 6 and min(ru, rv) * self.r > 2.4:        # a small round thing has no single pixels sticking out
            m &= (_sh(m, 1, 0) | _sh(m, -1, 0)) & (_sh(m, 0, 1) | _sh(m, 0, -1))
        return m, s

    def cap(self, a, b, wa, wb):
        """A tapering limb from a to b: mask, shade, how far along."""
        vx, vy = b[0] - a[0], b[1] - a[1]
        n = vx * vx + vy * vy + 1e-9
        k = np.clip(((self.U - a[0]) * vx + (self.V - a[1]) * vy) / n, 0, 1)
        dx, dy = self.U - a[0] - k * vx, self.V - a[1] - k * vy
        w = np.maximum(wa + (wb - wa) * k, .5 * self.p) + .12 * self.p
        d = np.sqrt(dx * dx + dy * dy) / w
        s = .5 + .5 * (dx / w * self.l3[0] + dy / w * self.l3[1] + np.sqrt(np.maximum(0, 1 - d * d)) * self.l3[2])
        return d <= 1, s, k

    def put(self, mask, mat, shade):
        """Paints mask in a material; shade is a tone (int) or a field 0..1."""
        if isinstance(shade, (int, np.integer)):
            self.gt[mask] = shade
        else:
            s = shade[mask] + self.bay[mask] if isinstance(shade, np.ndarray) else shade + self.bay[mask]
            self.gt[mask] = (s > .40).astype(np.uint8) + (s > .72)
        self.gm[mask] = mat

    def tint(self, mask, mat):
        """Changes the material, keeps the shade."""
        self.gm[mask & (self.gm > 0)] = mat

    def dim(self, mask, by=1):
        t = self.gt[mask]
        self.gt[mask] = np.where(t >= by, t - by, 0)

    def brt(self, mask):
        self.gt[mask] = np.minimum(self.gt[mask] + 1, 2)

    def px(self, x, y, w, h, mat, tone):
        """A block of whole pixels, from the origin."""
        x, y = int(x) + self.o[0] + self.x0, int(y) + self.o[1] + self.y0
        self.gm[max(y, 0):max(y + h, 0), max(x, 0):max(x + w, 0)] = mat
        self.gt[max(y, 0):max(y + h, 0), max(x, 0):max(x + w, 0)] = tone

    def stamp(self, art, x, y, mat, flip=False):
        """A tiny hand-set drawing (o light, # middle, - dark), its bottom middle at x, y."""
        w, h = max(len(a) for a in art), len(art)
        x0 = int(x) + self.o[0] + self.x0 - (w // 2 if not flip else (w - 1) // 2)
        y0 = int(y) + self.o[1] + self.y0 - h + 1
        for j, line in enumerate(art):
            for i, c in enumerate(line.ljust(w, '.')):
                if c == '.':
                    continue
                xx = x0 + (w - 1 - i if flip else i)
                if 0 <= y0 + j < self.gm.shape[0] and 0 <= xx < self.gm.shape[1]:
                    self.gm[y0 + j, xx] = mat
                    self.gt[y0 + j, xx] = 'x#o'.find(c) if c != '-' else 0

    def flush(self, shadow=True, rim=True, fade=False):
        g = self.gm > 0
        if not g.any():
            return
        r = self.r
        if shadow:
            s = _sh(g, 0, 1)
            if r >= 8:
                s |= _sh(g, 0, 2)
            if r >= 6:
                s |= _sh(g, 1, 0) | _sh(g, -1, 0)
            hit = s & ~g & (self.mat > 0)
            t = self.tone[hit]
            self.tone[hit] = np.where(t >= 3, 0, np.where(t > 0, t - 1, 0))
        if rim:
            edge = g & ~(_sh(g, 1, 0) & _sh(g, -1, 0) & _sh(g, 0, 1) & _sh(g, 0, -1))
            k = 1 if r < 5 else 2 if r < 9 else 3
            b = g.astype(np.float32)
            acc = b.copy()
            for i in range(1, k + 1):
                acc += _sh(b, i, 0) + _sh(b, -i, 0)
            b = acc.copy()
            for i in range(1, k + 1):
                b += _sh(acc, 0, i) + _sh(acc, 0, -i)
            gx = _sh(b, 1, 0) - _sh(b, -1, 0)      # points to the outside
            gy = _sh(b, 0, 1) - _sh(b, 0, -1)
            n = np.sqrt(gx * gx + gy * gy) + 1e-3
            c = (gx * self.L[0] + gy * self.L[1]) / n
            # the light must reach the pixel: its neighbour toward the light is open
            sx, sy = round(self.L[0] * 1.2), round(self.L[1] * 1.2)
            sx, sy = max(-1, min(1, sx)), max(-1, min(1, sy))
            opened = ~_sh(g, -sx, -sy)
            if sx and sy:
                opened |= ~_sh(g, -sx, 0) | ~_sh(g, 0, -sy)
            emit = np.array([k2 == 'emit' for _, k2 in self.mats])[self.gm]
            if self.nor is not None:
                edge &= ~self.nor
                self.nor = None
            lo, hi = (.10, .42) if r >= 5 else (.30, .72)
            full = edge & (c > hi) & ~emit
            half = edge & (c > lo) & ~full & ~emit
            thin = edge & opened & (n < 1.5) & ~emit
            if r >= 5:
                full |= thin
            else:
                half |= thin & ~full
            if fade and self.L[1] < .3:
                half = (half & (self.V < 2.7)) | (full & (self.V >= 2.4) & (self.V < 3.0))
                full &= self.V < 2.4
            self.gt[full] = 3
            self.gt[half] = 4
        self.mat[g] = self.gm[g]
        self.tone[g] = self.gt[g]
        self.gm[:] = 0


# ------------------------------------------------------------------------------------------------ hands, set by hand
# the thumb on the left (toward the head, for the hand on the right)

_OPEN = {
    3: ["oo",
        "o#"],
    4: ["o.o",
        "ooo",
        ".##"],
    5: [".o.o",
        "oo.o",
        "oooo",
        ".o##"],
    6: ["..o.o",
        "o.o.o",
        "o.ooo",
        ".oo##",
        "..##."],
    8: ["...o...",
        "..oo.o.",
        "..oo.oo",
        "o.oo#oo",
        "oo.ooo#",
        ".oooo##",
        "..o###."],
    10: ["....o....",
         "..o.oo.o.",
         "..o.oo.oo",
         "..oo#o#oo",
         "o.oo#o#oo",
         "oo.ooooo#",
         ".ooooo###",
         "..ooo###.",
         "...o###.."],
    12: ["....oo.....",
         ".oo.oo.oo..",
         ".oo.oo.oo.o",
         ".oo.oo.oo.o",
         "..oo#oo#o#o",
         "o.oo#oo#o#o",
         "oo.ooooooo#",
         ".oo#oooo###",
         "..oooooo##.",
         "...oooo###.",
         "....oo###.."],
}
_FIST = {
    3: ["oo",
        "##"],
    4: ["ooo",
        "o##"],
    5: ["ooo",
        "o##",
        "###"],
    6: [".ooo",
        "oooo",
        "o#o#",
        "-###"],
    8: [".oo.o.",
        "oooooo",
        "o#oo##",
        "oooo##",
        "-o####",
        ".####."],
    10: [".oo.oo..",
         "ooooooo.",
         "oo#oo#o#",
         "oo#oo###",
         "ooooo###",
         "-#o####.",
         ".#####.."],
    12: [".ooo.oo..",
         "oooooooo.",
         "ooo#oo#o#",
         "ooo#oo###",
         "oooooo###",
         "o--oo####",
         ".#######.",
         "..#####.."],
}


def _hand(table, r):
    return table[max(k for k in table if k <= max(r, 3))]


# ------------------------------------------------------------------------------------------------ colours

SKINS = [(246, 200, 168), (232, 176, 140), (206, 146, 108), (168, 110, 78), (126, 80, 58), (92, 60, 48)]
HAIRC = [(46, 38, 50), (80, 52, 42), (120, 78, 50), (152, 72, 44), (216, 174, 104), (166, 162, 172), (60, 44, 44),
         (200, 106, 52)]
DYED = [(232, 90, 150), (60, 180, 190), (142, 90, 210), (110, 200, 110)]
CREAM, WHITE, INK = (232, 216, 188), (232, 230, 236), (52, 48, 62)
STRAW, GOLD, BRASS = (230, 196, 126), (238, 194, 88), (214, 166, 80)

PAL = {
    'modern': [(84, 96, 128), CREAM, (178, 74, 66), (74, 106, 164), (112, 120, 72), (214, 160, 64), (74, 70, 88),
               (126, 160, 132), (124, 72, 124), WHITE, (228, 126, 100)],
    'winter': [(58, 78, 130), (150, 48, 64), (50, 106, 92), CREAM, (212, 160, 66), (150, 192, 220), (190, 98, 56),
               (132, 134, 150), (154, 134, 190)],
    'rain': [(244, 196, 54), (232, 124, 52), (46, 136, 142), (60, 78, 130), (164, 194, 208), (204, 62, 58),
             (110, 128, 74)],
    'hats30': [(124, 90, 66), (184, 142, 96), (122, 120, 128), (76, 72, 86), (62, 72, 104), (130, 52, 62), (68, 96, 78),
               (204, 184, 150)],
    'gaslight': [(66, 62, 78), (48, 88, 78), (108, 62, 100), (136, 96, 62), (150, 146, 158), (136, 46, 60),
                 (190, 144, 72), (218, 206, 186)],
    'seventies': [(232, 122, 46), (138, 84, 50), (222, 168, 52), (132, 150, 62), CREAM, (142, 48, 58), (54, 140, 138),
                  (226, 130, 150)],
    'eighties': [(244, 74, 154), (54, 206, 226), (250, 224, 74), (140, 78, 212), (60, 220, 170), WHITE, (62, 56, 84),
                 (252, 140, 56), (70, 104, 232)],
    'formal': [(58, 54, 72), (50, 58, 104), (34, 130, 98), (174, 38, 66), (212, 172, 92), (184, 188, 204),
               (108, 64, 148)],
    'pyjama': [(146, 176, 220), (232, 166, 186), (156, 212, 186), (182, 162, 220), CREAM, (206, 90, 90),
               (244, 224, 156)],
    'western': [(188, 58, 52), (78, 108, 160), (194, 152, 104), (124, 82, 54), (62, 152, 152), CREAM, (214, 160, 66),
                (70, 62, 74)],
    'summer': [(114, 184, 226), (244, 124, 104), (250, 220, 100), WHITE, (150, 214, 180), (70, 92, 150),
               (240, 160, 184), (244, 158, 74)],
    'street': [(62, 58, 74), WHITE, (212, 52, 52), (56, 92, 200), (50, 142, 94), (146, 148, 160), (240, 130, 48),
               (124, 74, 180), (246, 206, 66)],
    'future': [(82, 92, 118), (218, 222, 234), (54, 54, 76), (120, 128, 156), (70, 90, 130), (96, 76, 128)],
    'marching': [(184, 44, 52), (48, 66, 140), (40, 116, 84), (110, 60, 140)],
}
GLOW = [(70, 244, 232), (255, 84, 206), (180, 255, 90), (255, 196, 70), (120, 150, 255)]

# every outfit: a list of kinds of people. hair, hat, top, and what else they have
_A = dict
SETS = {
    'modern': [
        _A(hair='short', top='hoodie'), _A(hair='long', top='tee'), _A(hair='short', hat='cap', top='jersey'),
        _A(hair='bun', top='denim'), _A(hair='curls', top='tee', pat='hstripe'), _A(hair='tail', top='jacket'),
        _A(hair='bald', top='shirt', face='beard'), _A(hair='bob', top='sweater'),
        _A(hair='afro', top='tee'), _A(hair='short', hat='beanie', top='varsity'),
        _A(hair='none', hat='scarfhead', top='sweater'), _A(hair='side', top='shirt', face='glasses'),
        _A(hair='braids', top='hoodie'), _A(hair='wavy', top='jacket')],
    'winter': [
        _A(hair='short', hat='bobble', top='puffer', scarf=1), _A(hair='long', hat='beanie', top='coat', scarf=1),
        _A(hair='short', hat='trapper', top='puffer'), _A(hair='tail', hat='earmuffs', top='puffer', scarf=1),
        _A(hair='none', hat='furhood', top='puffer'), _A(hair='curls', hat='bobble', top='coat', scarf=1),
        _A(hair='short', hat='ushanka', top='coat'), _A(hair='braids', hat='chullo', top='sweater', scarf=1),
        _A(hair='bob', hat='beret', top='coat', scarf=1), _A(hair='short', hat='beanie', top='puffer', face='beard'),
        _A(hair='wavy', hat='earmuffs', top='sweater', scarf=1), _A(hair='none', hat='scarfhead', top='coat')],
    'rain': [
        _A(hair='none', hat='hood', top='raincoat'), _A(hair='short', hat='souwester', top='raincoat', c=0),
        _A(hair='none', hat='hoodpoint', top='poncho'), _A(hair='long', top='raincoat'),
        _A(hair='short', hat='cap', top='raincoat'), _A(hair='bob', hat='bucket', top='raincoat'),
        _A(hair='none', hat='hood', top='poncho'), _A(hair='short', hat='fedora', top='coat', hat_c=(110, 92, 80)),
        _A(hair='tail', hat='sunvisor', top='raincoat'), _A(hair='none', hat='hoodpoint', top='raincoat'),
        _A(hair='curls', top='coat', scarf=1)],
    'hats30': [
        _A(hair='short', hat='fedora', top='coat'), _A(hair='short', hat='flatcap', top='waistcoat'),
        _A(hair='bob', hat='cloche', top='coat', fur=1), _A(hair='short', hat='newsboy', top='braces'),
        _A(hair='short', hat='fedora', top='suit', face='moustache'), _A(hair='lowbun', hat='cloche', top='dress'),
        _A(hair='slick', top='suit'), _A(hair='short', hat='boater', top='suit', suit_c=(204, 184, 150)),
        _A(hair='waves', top='coat', fur=1), _A(hair='short', hat='bowler', top='coat', face='moustache'),
        _A(hair='short', hat='flatcap', top='coat', scarf=1), _A(hair='waves', hat='beret', top='dress'),
        _A(hair='bald', top='braces', face='moustache')],
    'gaslight': [
        _A(hair='short', hat='bowler', top='coat', face='moustache'), _A(hair='short', hat='tophat', top='tails'),
        _A(hair='lowbun', hat='bonnet', top='shawl'), _A(hair='updo', hat='feather', top='victorian'),
        _A(hair='short', hat='flatcap', top='waistcoat', face='beard'), _A(hair='updo', top='shawl'),
        _A(hair='short', hat='tophat', top='cape', face='moustache'), _A(hair='curls', hat='bonnet', top='victorian'),
        _A(hair='short', hat='boater', top='waistcoat', face='moustache'), _A(hair='bald', top='tails', face='beard'),
        _A(hair='short', hat='deerstalker', top='cape'), _A(hair='updo', hat='widehat', top='victorian')],
    'seventies': [
        _A(hair='afro', top='bigcollar'), _A(hair='long', hat='headband', top='tee', pat='sun'),
        _A(hair='bighair', top='bigcollar', face='sunglasses'), _A(hair='curls', top='fringe', face='moustache'),
        _A(hair='afro', hat='headband', top='tee', pat='hstripe'), _A(hair='long', hat='floppy', top='dress'),
        _A(hair='mullet', top='bigcollar', pat='vstripe', face='sideburns'), _A(hair='afro', hat='pick', top='denim'),
        _A(hair='wavy', top='tee', pat='sun', face='sunglasses'), _A(hair='bob', top='bigcollar', pat='dots'),
        _A(hair='short', hat='newsboy', top='jacket', face='moustache'), _A(hair='bald', top='bigcollar', face='beard')],
    'eighties': [
        _A(hair='bighair', top='windbreaker'), _A(hair='mullet', hat='headband', top='vest'),
        _A(hair='sidetail', top='tee', pat='slash'), _A(hair='mohawk', top='denim', dye=1),
        _A(hair='flattop', top='windbreaker'), _A(hair='curls', hat='headband', top='jacket'),
        _A(hair='bighair', hat='bow', top='tee', pat='dots'), _A(hair='spiky', top='jacket', dye=.5),
        _A(hair='short', hat='capback', top='windbreaker'), _A(hair='curls', hat='headphones', top='tee', pat='slash'),
        _A(hair='quiff', top='varsity', face='sunglasses'), _A(hair='wavy', hat='headband', top='windbreaker')],
    'formal': [
        _A(hair='slick', top='suit', bow=1), _A(hair='updo', top='gown', jewel=1), _A(hair='short', hat='tophat', top='tails', bow=1),
        _A(hair='wavy', top='gown', jewel=1), _A(hair='bald', top='suit', bow=1, face='glasses'),
        _A(hair='updo', hat='tiara', top='gown', jewel=1), _A(hair='side', top='suit', bow=1, face='moustache'),
        _A(hair='bob', top='gown', jewel=1), _A(hair='afro', top='suit', bow=1), _A(hair='lowbun', top='stole', jewel=1),
        _A(hair='curls', top='gown', jewel=1), _A(hair='tail', top='suit', bow=1)],
    'pyjama': [
        _A(hair='short', hat='nightcap', top='robe'), _A(hair='curlers', top='robe'),
        _A(hair='messy', top='pyjama', pat='vstripe'), _A(hair='long', hat='sleepmask', top='pyjama', pat='dots'),
        _A(hair='none', hat='earhood', top='onesie'), _A(hair='bun', top='robe'),
        _A(hair='bald', hat='nightcap', top='pyjama', pat='vstripe', face='moustache'), _A(hair='none', hat='towel', top='robe'),
        _A(hair='pigtails', top='pyjama', pat='dots'), _A(hair='curlers', hat='hairnet', top='pyjama', pat='check'),
        _A(hair='messy', top='robe', face='beard'), _A(hair='braids', top='pyjama', pat='check')],
    'western': [
        _A(hair='short', hat='cowboy', top='check'), _A(hair='long', hat='cowboy', top='denim'),
        _A(hair='braids', top='check'), _A(hair='short', hat='cowboy', top='vestw', face='moustache'),
        _A(hair='tail', hat='cowboy', top='yoke'), _A(hair='bald', top='braces', face='beard'),
        _A(hair='long', hat='gambler', top='poncho'), _A(hair='lowbun', hat='bonnet', top='dress', pat='dots'),
        _A(hair='short', hat='gambler', top='waistcoat', face='moustache'), _A(hair='curls', top='fringe'),
        _A(hair='braids', hat='cowboy', top='fringe'), _A(hair='short', hat='cap', top='check', face='beard')],
    'summer': [
        _A(hair='long', hat='sunhat', top='dress'), _A(hair='short', hat='cap', top='vest'),
        _A(hair='bun', top='vest'), _A(hair='short', hat='boater', top='tee', pat='palm', face='sunglasses'),
        _A(hair='tail', hat='sunvisor', top='vest'), _A(hair='bald', top='vest', face='sunglasses'),
        _A(hair='short', hat='bucket', top='tee', pat='palm'), _A(hair='wavy', hat='flower', top='dress'),
        _A(hair='afro', top='vest', pat='hstripe'), _A(hair='short', hat='capback', top='bare'),
        _A(hair='bob', hat='sunhat', top='dress', pat='dots'), _A(hair='pigtails', top='tee', pat='hstripe'),
        _A(hair='messy', top='bare', face='sunglasses')],
    'street': [
        _A(hair='short', hat='cap', top='hoodie'), _A(hair='none', hat='hoodie', top='hoodie'),
        _A(hair='short', hat='bucket', top='tee'), _A(hair='afro', hat='headphones', top='hoodie'),
        _A(hair='short', hat='capback', top='jersey'), _A(hair='dreads', top='tee', pat='print'),
        _A(hair='buzz', top='puffer'), _A(hair='tail', hat='cap', top='varsity'), _A(hair='short', hat='beanie', top='tee', pat='print'),
        _A(hair='cornrows', top='jersey'), _A(hair='bun', hat='headphones', top='jacket'),
        _A(hair='flattop', top='windbreaker'), _A(hair='long', hat='bucket', top='hoodie')],
    'future': [
        _A(hair='short', hat='ledvisor', top='cyber'), _A(hair='bob', top='cyber', dye=1),
        _A(hair='none', hat='helmet', top='cyber'), _A(hair='mohawk', top='cyber', dye=1),
        _A(hair='bun', hat='ledvisor', top='cyber', dye=.5), _A(hair='none', hat='hoodpoint', top='cyber'),
        _A(hair='undercut', hat='headphones', top='cyber', dye=1), _A(hair='bald', hat='implant', top='cyber'),
        _A(hair='pigtails', hat='ledvisor', top='cyber', dye=1), _A(hair='long', hat='halo', top='cyber', dye=.5),
        _A(hair='flattop', hat='ledvisor', top='cyber')],
    'marching': [
        _A(hair='short', hat='shako', top='uniform'), _A(hair='long', hat='shako', top='uniform'),
        _A(hair='short', hat='bearskin', top='uniform'), _A(hair='bun', hat='pillbox', top='uniform'),
        _A(hair='tail', hat='shako', top='uniform'), _A(hair='short', hat='peaked', top='uniform', face='moustache'),
        _A(hair='braids', hat='pillbox', top='uniform'), _A(hair='short', hat='spike', top='uniform', face='moustache'),
        _A(hair='curls', hat='garrison', top='uniform'), _A(hair='short', hat='bicorne', top='uniform'),
        _A(hair='lowbun', hat='peaked', top='uniform')],
}
OUTFITS = tuple(SETS)
_PHONES = {'modern', 'winter', 'rain', 'summer', 'street', 'future'}
_SCARVES = {'modern', 'winter', 'rain', 'hats30', 'gaslight', 'street', 'formal', 'western', 'seventies'}


def _sat(c, k=1.0, s=1.0):
    h, l, q = colorsys.rgb_to_hls(*(min(max(v, 0), 255) / 255 for v in c))
    return tuple(int(255 * v) for v in colorsys.hls_to_rgb(h, min(1, l * k), min(1, q * s)))


def _look(seed, outfit, team):
    """What a person is and wears: the same for the same seed, from every side."""
    kinds, pal = SETS[outfit], PAL[outfit]
    n = len(kinds)
    # each run of n seeds shows every kind once, each run in another order
    block, i = divmod(int(seed), n)
    order = sorted(range(n), key=lambda k: _h(block * 977 + 13, k + 40)) if block else range(n)
    a = dict(kinds[order[i]])
    lk = _A(hat=None, pat=None, face=None, scarf=0, outfit=outfit)
    lk.update(a)
    j = int(_h(seed, 1) * len(pal))
    lk['top_c'] = pal[a['c']] if 'c' in a else pal[j]
    lk['top2_c'] = pal[(j + 1 + int(_h(seed, 2) * (len(pal) - 1))) % len(pal)]
    lk.setdefault('hat_c', pal[(j + 2 + int(_h(seed, 3) * (len(pal) - 3))) % len(pal)])
    lk['skin'] = _pick(SKINS, seed, 4)
    dark_skin = SKINS.index(lk['skin']) >= 3
    hc = _pick(HAIRC, seed, 5)
    if dark_skin and hc[0] > 130:
        hc = HAIRC[int(_h(seed, 6) * 2)]
    if lk['hair'] in ('afro', 'dreads', 'cornrows', 'flattop') and _h(seed, 7) < .85:
        lk['skin'] = SKINS[3 + int(_h(seed, 8) * 3)]
        hc = HAIRC[0 if _h(seed, 9) < .6 else 1]
    if _h(seed, 10) < lk.get('dye', 0):
        hc = _pick(DYED, seed, 11)
    lk['hair_c'] = hc
    lk['bw'] = 1.72 + .42 * _h(seed, 12)
    if lk['hair'] in ('long', 'bun', 'bob', 'tail', 'braids', 'updo', 'lowbun', 'pigtails', 'wavy', 'waves', 'sidetail',
                      'curlers') or lk['top'] in ('gown', 'dress', 'stole', 'shawl', 'victorian'):
        lk['bw'] = 1.56 + .26 * _h(seed, 12)
    if lk['top'] in ('puffer', 'cape', 'poncho', 'raincoat'):
        lk['bw'] += .12
    if lk['face'] == 'beard' and _h(seed, 13) < .5:
        lk['bw'] += .12
    lk['glow'] = _pick(GLOW, seed, 14)
    lk['legs_c'] = _pick([(70, 84, 124), (64, 60, 78), (112, 92, 74), (92, 96, 112), (54, 52, 72)], seed, 15)
    lk['trim'] = CREAM
    if lk.get('suit_c') and lk['top'] == 'suit':
        lk['top_c'] = lk['suit_c']
    elif lk['top'] in ('suit', 'tails'):
        lk['top_c'] = _pick([(66, 62, 84), (58, 68, 112), (66, 62, 84), (226, 218, 208), (120, 42, 62), (46, 92, 90)], seed, 16)
        if outfit == 'hats30':
            lk['top_c'] = _pick([(96, 92, 106), (76, 84, 116), (126, 98, 76), (84, 78, 92)], seed, 16)
    elif lk['top'] == 'denim':
        lk['top_c'] = _pick([(76, 108, 166), (58, 82, 134), (120, 150, 196)], seed, 16)
    elif lk['top'] == 'fringe':
        lk['top_c'] = _pick([(176, 122, 74), (140, 92, 58)], seed, 16)
    if lk['hat'] in ('sunhat', 'boater', 'floppy') and _h(seed, 17) < .7:
        lk['hat_c'] = STRAW
    elif lk['hat'] in ('cowboy', 'gambler'):
        lk['hat_c'] = _pick([(170, 118, 74), (106, 72, 52), (222, 200, 164), (74, 66, 78), (140, 92, 60)], seed, 17)
    elif lk['hat'] == 'tophat' or lk['hat'] == 'bowler':
        lk['hat_c'] = _pick([(62, 58, 76), (84, 76, 92), (92, 70, 60)], seed, 17)
    elif lk['hat'] in ('fedora', 'flatcap', 'newsboy'):
        lk['hat_c'] = _pick([(126, 94, 70), (124, 122, 132), (82, 78, 94), (176, 140, 100), (92, 104, 84)], seed, 17)
    elif lk['hat'] in ('headphones', 'ledvisor', 'helmet'):
        lk['hat_c'] = _pick([(70, 68, 88), (216, 218, 228), (212, 60, 60)], seed, 17)
    elif lk['hat'] in ('ushanka', 'trapper', 'furhood', 'bearskin'):
        lk['hat_c'] = _pick([(132, 94, 66), (92, 72, 64), (170, 160, 160)], seed, 17)
        if lk['hat'] == 'bearskin':
            lk['hat_c'] = (62, 54, 70)
    if lk['hat'] in ('furhood', 'hoodie', 'hood', 'hoodpoint', 'earhood') and lk['top'] != 'cyber':
        lk['hat_c'] = lk['top_c']
    if outfit == 'marching':
        lk['hat_c'] = (62, 54, 70) if lk['hat'] in ('bearskin', 'bicorne', 'spike') or _h(seed, 18) < .5 else WHITE
        lk['top_c'] = pal[0]
        lk['legs_c'] = WHITE
    lk['scarf_c'] = lk['hat_c'] if _h(seed, 19) < .5 else lk['top2_c']
    if team is not None:
        t = tuple(int(v) for v in team[:3])
        hi = max(t)
        if hi < 130:
            t = _sat(t, 130 / max(hi, 1))
        t = _sat(t, .84 + .24 * _h(seed, 20), .92 + .12 * _h(seed, 21))
        lk['team'] = t
        can = [('top', 5)]
        if lk['top'] in ('suit', 'tails', 'fringe', 'braces', 'waistcoat', 'denim', 'bare', 'vestw', 'coat', 'victorian'):
            can = [('top', 1.2)] if lk['top'] in ('coat', 'victorian', 'waistcoat', 'vestw') else []
        if lk['hat'] in ('cap', 'capback', 'beanie', 'bobble', 'bucket', 'beret', 'cloche', 'headband', 'nightcap', 'chullo',
                         'scarfhead', 'towel', 'bow', 'headphones', 'newsboy', 'bonnet', 'sunvisor', 'floppy', 'sleepmask'):
            can.append(('hat', 3))
        if outfit in _SCARVES and lk['top'] not in ('gown', 'poncho', 'stole', 'cape'):
            can.append(('scarf', 3.2))
        if lk['hat'] in ('fedora', 'boater', 'bowler', 'tophat', 'sunhat', 'cowboy', 'gambler', 'widehat', 'shako', 'pillbox'):
            lk['band_c'] = t
        if not can:
            can = [('scarf', 1)] if lk['top'] != 'bare' else [('scarf', 1)]
        x = _h(seed, 22) * sum(w for _, w in can)
        for what, w in can:
            x -= w
            if x <= 0:
                break
        both = _h(seed, 23) < .30
        got = {what} | ({k for k, _ in can} if both else set())
        if outfit in ('marching', 'future'):
            got = {'top'}
        if 'top' in got:
            lk['top_c'] = t
            lk['top2_c'] = CREAM if _h(seed, 24) < .6 else _sat(t, .45)
            if lk['hat'] in ('furhood', 'hoodie', 'hood', 'hoodpoint', 'earhood') and lk['top'] != 'cyber':
                lk['hat_c'] = t
        if 'hat' in got:
            lk['hat_c'] = t
        if 'scarf' in got:
            lk['scarf'], lk['scarf_c'] = 1, t
        elif lk['scarf']:
            lk['scarf_c'] = CREAM if 'top' in got else t
        lk['glow'] = t if max(t) > 200 else _sat(t, 1.25)
        lk['bow_c'] = t
    return lk


# ------------------------------------------------------------------------------------------------ the head

def _bumpy(f, u0, v0, ru, rv, n, amp, ph=0.0):
    """A ball with a scalloped edge (curls): mask, shade."""
    a, b = (f.U - u0) / ru, (f.V - v0) / rv
    d = np.sqrt(a * a + b * b)
    th = np.arctan2(b, a)
    e = 1 + amp * np.abs(np.cos(n * .5 * th + ph)) - amp * .5
    m, s = f.el(u0, v0, ru, rv)
    return d <= e + .3 * f.p, s


def _locks(f, s, n=3.2, k=.13):
    """Darker and lighter strands down the hair."""
    if f.r < 5:
        return s
    w = max(2, round(f.r / n))
    c = np.floor((f.X - f.o[0] + 60 * w + w // 2) / w) % 2
    return s + np.where(c == 0, k, -k)


HAIR_LOW = {'long', 'bob', 'wavy', 'waves', 'braids', 'pigtails', 'tail', 'dreads', 'curls', 'mullet', 'lowbun', 'sidetail'}


def _hair_volume(f, kind, M, view, hatted):
    """The hair around and behind the skull."""
    U, V, au, el, put, r = f.U, f.V, np.abs(f.U), f.el, f.put, f.r
    B, F, S = view == 'back', view == 'front', view == 'side'
    neck = (au < .60) & (V > .55) if F else (U > -.18) & (V > .45) if S else np.zeros_like(U, bool)
    dx = -.22 if S else 0.0
    if kind in ('long', 'dreads', 'wavy', 'mullet'):
        end = {'long': 2.35, 'dreads': 2.0, 'wavy': 2.0, 'mullet': 1.55}[kind]
        uu = U - dx
        w = 1.03 + .06 * V
        if kind == 'wavy':
            w = 1.16 + .14 * np.sin(V * 5.2 + .6)
        if kind == 'mullet':
            w = .86 + .0 * V
        low = end - .34 * uu * uu
        if kind == 'dreads':
            c = np.floor((f.X - f.o[0] + 40 * max(2, r // 4)) / max(2, r // 4)).astype(int)
            low = end - .3 * uu * uu - .30 * (c % 2) + .15 * (c % 3 == 0)
        m = (V > -.1) & (V < low) & (np.abs(uu) < w + .3 * f.p) & ~neck
        s = .72 - .20 * V - .22 * np.abs(uu) ** 3
        put(m, M, _locks(f, s, 3.6 if kind != 'dreads' else 5))
        if kind == 'wavy' and not hatted:
            m, s = _bumpy(f, dx * .4, -.10, 1.2, 1.16, 9, .10)
            put(m & (V < .4), M, _locks(f, s, 3.6, .08))
    elif kind in ('bob', 'waves'):
        m, s = el(dx * .5, .06, 1.20, 1.14)
        m &= (V < .92 - .1 * U * U) & ~neck
        if kind == 'waves':
            s = s + .16 * np.sin(V * 9 + U * 2)
            m = m & (V < .78)
        else:
            s = _locks(f, s, 3.4, .10)
        put(m, M, s)
    elif kind == 'curls':
        m, s = _bumpy(f, dx * .5, .02, 1.36, 1.26, 13, .12)
        s = s + (.15 * np.sin(U * 8.0 + 1) * np.cos(V * 8.0) if r >= 5 else 0)
        put(m & ~((V > .85) & neck), M, s)
    elif kind == 'afro':
        m, s = _bumpy(f, dx * .5, -.34, 1.62, 1.46, 17, .06)
        s = s + (.13 * np.sin(U * 9.0 + 1) * np.cos(V * 9.0) if r >= 6 else 0)
        put(m & ~((V > .8) & neck), M, s)
    elif kind == 'bighair':
        m, s = _bumpy(f, dx, -.22, 1.52, 1.38, 11, .13, .4)
        m2 = (V > 0) & (V < 1.55 - .25 * au) & (np.abs(U - dx) < 1.50 + .10 * np.sin(V * 7))
        s2 = .62 - .28 * V + 0 * U
        put(m2 & ~neck, M, _locks(f, s2, 3.0, .12))
        put(m & ~neck, M, _locks(f, s, 3.0, .12))
    elif kind in ('pigtails', 'braids'):
        for q in (-1, 1):
            if S and q > 0:
                continue
            if kind == 'pigtails':
                u0 = q * 1.30 if not S else -1.05
                m, s = el(u0, .62, .40, .80)
                put(m, M, _locks(f, s, 4, .08))
                m, s = el(q * 1.02 if not S else -.9, -.08, .17, .17)
                put(m, f.m(f.lk['top2_c']), s)
            else:
                u0 = q * (.62 if B else .86) if not S else -.62
                m, s, k = f.cap((u0, .5), (u0 + .08 * q, 2.25), .27, .20)
                notch = (np.floor((V - .5) * max(3.2, r / 3.2)) % 2 == 0)
                put(m, M, .62 + np.where(notch, .16, -.14) - .10 * V)
                m, s = el(u0 + .08 * q, 2.2, .17, .12)
                put(m, f.m(f.lk['top2_c']), 2)
    elif kind == 'tail':
        if S:
            m, s, k = f.cap((-.8, -.35), (-1.45, .4), .30, .36)
            put(m, M, s)
            m, s, k = f.cap((-1.45, .4), (-1.35, 1.5), .36, .12)
            put(m, M, s)
    elif kind == 'sidetail':
        q = 1 if not S else -1
        m, s, k = f.cap((q * .85, -.75), (q * 1.6, -.35), .34, .42)
        put(m, M, s)
        m, s, k = f.cap((q * 1.6, -.35), (q * 1.62, .9), .42, .16)
        put(m, M, _locks(f, s, 4, .1))
    elif kind == 'bun':
        m, s = el(0 if not S else -.72, -1.08 if not S else -.86, .52, .46)
        put(m, M, s)
    elif kind == 'updo':
        m, s = el(0 if not S else -.42, -.98 if not S else -.88, .76, .60)
        put(m, M, s + (.12 * np.sin(U * 8 + V * 5) if r >= 6 else 0))
    elif kind == 'mohawk':
        if S:
            a = np.arctan2(V + .02, U)
            d = np.hypot(U, V)
            teeth = .16 * np.abs(((a * 3.2) % 1) - .5) * 2
            m = (d < 1.62 - teeth) & (d > .7) & (V < .35) & ((U < .55) | (V < -.75)) & (a < -.6) | (d < 1.5 - teeth) & (U < -.6) & (V < .4)
            put(m, M, .8 - .3 * (1.6 - d))
        else:
            m = (au < .30 + .12 * np.clip(-V - .8, 0, 1)) & (V > -1.80 - .16 * np.cos(U * 16)) & (V < 0)
            put(m, M, _locks(f, .62 - .17 * V, 4, .14))
    elif kind == 'flattop':
        m = (au < .98) & (V > -1.52) & (V < -.3)
        put(m, M, .82 - .25 * (V + 1.52) + (.10 * np.sin(U * 9) * np.cos(V * 9) if r >= 6 else 0))
    elif kind == 'quiff':
        m, s = el(.15 if not S else .42, -.95, .78, .48)
        put(m, M, _locks(f, s, 4, .1))
    elif kind == 'spiky':
        th = np.arctan2(V + .1, U)
        d = np.hypot(U, V + .1)
        m = (d < 1.02 + .52 * (1 - 2 * np.abs((th * 2.1 + .25) % 1 - .5))) & (V < .1)
        put(m, M, .5 + .35 * (d - .6))
    elif kind == 'messy':
        th = np.arctan2(V + .1, U)
        d = np.hypot(U, V + .1)
        m = (d < 1.08 + .24 * (1 - 2 * np.abs((th * 2.6 + .1) % 1 - .5))) & (V < .45)
        put(m, M, _locks(f, .75 - .3 * (V + .6), 4, .1))
    elif kind == 'curlers':
        m, s = el(dx * .3, -.12, 1.2, 1.16)
        put(m & (V < .62), M, 0)


def _hair_back(f, kind, M, SK):
    """The hair seen from behind, over the skull."""
    U, V, au, el, put, r = f.U, f.V, np.abs(f.U), f.el, f.put, f.r
    m, s = el(0, -.05, 1.03, 1.06)
    if kind == 'none':
        return
    if kind in ('bald',):
        put(m & (V > .02 + .16 * (1 - au)) & (V < .62 - .16 * au), M, .60 - .5 * V)
        return
    if kind in ('long', 'wavy', 'dreads', 'bob', 'waves', 'curls', 'afro', 'bighair', 'braids', 'mullet'):
        if kind in ('long', 'dreads', 'bob', 'mullet', 'braids'):
            put(m & (V < .9), M, _locks(f, s, 3.4, .09))
            if kind == 'braids' and r >= 5:
                f.dim((np.abs(f.X - f.o[0]) < .5) & (V < .85) & (V > -.9) & m, 2)
        return
    if kind in ('mohawk', 'undercut'):
        put(m & (V < .5 - .2 * au), f.m(_mix(f.lk['skin'], (46, 38, 50), .62), 'hair'), s - .12)
        if kind == 'mohawk':
            put((au < .31) & (V < .75) & (V > -1.2), M, _locks(f, .85 - .35 * (V + .5), 4, .12))
        else:
            put(m & (V < -.12 + .1 * U), M, _locks(f, s + .1, 4, .1))
        return
    if kind == 'cornrows':
        put(m & (V < .62 - .2 * au), M, np.where(np.floor((f.X - f.o[0] + 90) / max(1, r // 5)) % 2 == 0, .75 - .3 * V, .2))
        for q in (-1, 0, 1):
            a, s2, k = f.cap((q * .42, .5), (q * .5, 1.25), .13, .10)
            put(a, M, s2)
        return
    if kind == 'curlers':
        n = [(0, -.92), (0, -.38), (0, .16), (-.66, -.66), (.66, -.66), (-.72, -.08), (.72, -.08)]
        P = f.m((238, 130, 170))
        for i, (a, b) in enumerate(n):
            m2 = (np.abs(U - a) < .29) & (np.abs(V - b) < .20 + .01 * r / 10)
            put(m2, P, 2)
            put(m2 & (V > b + .04), P, 1)
            if r >= 8:
                put(m2 & (np.abs(np.abs(U - a) - .27) < .6 * f.p), P, 0)
        return
    low = {'buzz': .42, 'slick': .62}.get(kind, .60)
    nape = V < low - .22 * au * au + (.10 if kind in ('short', 'side') else 0) * (au < .5)
    if kind in ('bun', 'updo', 'tail', 'lowbun', 'sidetail', 'pigtails'):
        nape = V < .78 - .35 * au * au
    s2 = s - (.25 if kind == 'buzz' else 0)
    put(m & nape, M, _locks(f, s2, 3.2, .05) if kind != 'slick' else s2 + .22 * ((np.abs(U - .3) < .14) & (V < 0)))
    if kind in ('short', 'side') and r >= 8:      # a parting and the whorl
        q = -1 if kind == 'side' else 1
        f.dim(m & nape & (np.abs(U * q - .28 - .25 * (V + .5)) < .55 * f.p) & (V < -.35) & (V > -.95), 1)
    if kind == 'pigtails' and r >= 5:
        f.dim((np.abs(f.X - f.o[0]) < .5) & (V < .7) & (V > -.9) & m, 2)
    if kind == 'tail':
        m3, s3, k = f.cap((.02, -.02), (.10, 1.2), .30, .36)
        put(m3, M, _locks(f, .86 - .22 * V, 5, .10))
        m3, s3, k = f.cap((.10, 1.2), (.16, 2.1), .36, .10)
        put(m3, M, _locks(f, .80 - .20 * V, 5, .10))
        m3, s3 = el(.02, -.05, .20, .13)
        put(m3, f.m(f.lk['top2_c']), 2)
    if kind == 'lowbun':
        f.flush_part = True
        m3, s3 = el(0, .50, .56, .42)
        put(_sh(m3, 0, -1) & ~m3 & m, M, 0)
        put(m3, M, s3 + .05)
    if kind == 'updo':
        f.dim(m & (np.abs(V + .48 - .1 * U * U) < .6 * f.p) & (au < .75), 2)
    if kind == 'bun' and r >= 5:
        f.dim(m & (np.abs(V + .72 - .2 * U * U) < .6 * f.p) & (au < .6), 2)


def _face(f, lk, M, SK, view, mouth, hatted):
    """Skin, features and the front hair, seen from the front or the side (looking right)."""
    U, V, au, el, put, r = f.U, f.V, np.abs(f.U), f.el, f.put, f.r
    F = view == 'front'
    kind = lk['hair']
    ink = f.m(_mix(lk['skin'], (30, 14, 34), .82), 'flat')
    brow = f.m(_mix(lk['hair_c'], (30, 16, 30), .35), 'flat')
    if F:
        m, s = el(0, .06, .92, 1.0)
        jaw = V < 1.06 - .55 * np.maximum(0, au - .35) ** 1.5
        if kind not in ('long', 'bob', 'waves', 'wavy', 'afro', 'curls', 'bighair', 'none', 'dreads') and r >= 4:
            e, es = el(-.93, .16, .19, .22)
            e2, es2 = el(.93, .16, .19, .22)
            put(e | e2, SK, 1)
        put(m & jaw, SK, np.where(el(f.L[0] * .22, .06 + f.L[1] * .22, .94, .98)[0], 1., .55))
        cap, cs = el(0, -.07, 1.04, 1.05)
        q = 1 if _h(f.seed, 31) < .5 else -1
        hl = {'bob': -.22 + 0 * U, 'long': -.52 + .55 * au ** 2, 'wavy': -.50 + .55 * (U * q - .25) ** 2,
              'bald': -9 + 0 * U, 'none': -9 + 0 * U, 'buzz': -.55 + .30 * U * U,
              'afro': -.52 + .35 * U * U, 'curls': -.40 + .10 * np.cos(U * 9), 'mohawk': -9 + 0 * U,
              'dreads': -.5 + .3 * U * U, 'pigtails': -.25 + .12 * np.cos(U * 7), 'cornrows': -.62 + .4 * U * U,
              'waves': -.42 + .5 * (U * q - .3) ** 2, 'spiky': -.42 + .10 * np.cos(U * 12),
              'curlers': -.45 + .2 * U * U, 'messy': -.32 + .14 * np.cos(U * 8 + 1),
              }.get(kind, -.46 + .22 * U * q + .30 * U * U)
        side = (au > .80) & (V < (.45 if kind in ('long', 'bob', 'wavy', 'waves', 'bighair', 'dreads', 'afro', 'curls') else .08))
        if kind in ('bald', 'mohawk', 'none'):
            side = (au > .86) & (V < .3) & (V > -.2) if kind != 'none' else side & False
        hm = cap & ((V < hl) | side)
        cs2 = cs - .06
        if kind == 'curls' or kind == 'afro':
            cs2 = cs2 + (.13 * np.sin(U * 9.0 + 1) * np.cos(V * 9.0) if r >= 6 else 0)
        put(hm, M, _locks(f, cs2, 3.4, .07) if kind not in ('curls', 'afro') else cs2)
        if kind == 'mohawk':
            put((au < .24) & (V < -.45) & (V > -1.8), M, _locks(f, .75 - .1 * V * 0, 5, .12))
        if kind == 'curlers':
            P = f.m((238, 130, 170))
            for a in (-.72, 0, .72):
                m2 = (np.abs(U - a) < .32) & (np.abs(V + .78 - .25 * a * a) < .24)
                put(m2, P, 2)
                put(m2 & (V > -.72 + .25 * a * a), P, 1)
        # a shadow of the hair on the brow
        if r >= 6 and kind not in ('bald', 'none'):
            f.dim(_sh(hm, 0, 1) & ~hm & m & (f.gm == SK), 1)
        ex, ey = max(1, round(.40 * r)), int(math.floor(.10 * r + .5))
        look = 0
    else:
        m, s = el(0, 0, .97, 1.05)
        n, ns = el(.97, .24, .20, .17)
        j, js = el(.42, .58, .52, .46)
        put(m | j | n, SK, np.where(el(.12 + f.L[0] * .22, .12 + f.L[1] * .24, 1.05, .98)[0], 1., .55))
        cap, cs = el(-.05, -.07, 1.02, 1.05)
        edge = {'bald': -9, 'none': -9, 'mohawk': -9}.get(kind, 0)
        hm = cap & (((V < -.40 - .15 * U) | (U < .14 - .22 * (V + .4))) & (V < (.62 if kind not in HAIR_LOW else 1.0)) | False)
        if edge:
            hm = cap & (U < -.25) & (V > .05) & (V < .5) if kind == 'bald' else hm & False
        put(hm, M, _locks(f, cs, 3.4, .07))
        if kind == 'mohawk':
            put(cap & (np.abs(V + .9) < .25), M, 1)
        if kind == 'curlers':
            P = f.m((238, 130, 170))
            for a, b in ((-.7, -.45), (-.1, -.86), (.45, -.72), (-.75, .1)):
                m2 = (np.abs(U - a) < .29) & (np.abs(V - b) < .20)
                put(m2, P, 2)
                put(m2 & (V > b + .05), P, 1)
        if kind not in ('long', 'bob', 'waves', 'wavy', 'afro', 'curls', 'bighair', 'none', 'dreads') and r >= 4:
            e, es = el(-.10, .16, .15, .22)
            put(e, SK, 1)
            if r >= 8:
                e, es = el(-.10, .18, .06, .10)
                put(e, SK, 0)
        ex, ey = max(1, round(.55 * r)), int(math.floor(.06 * r + .5))
    eyes = ((-ex, ex) if F else (ex,))
    fc = lk['face']
    if r >= 4:
        ew, eh = (1, 1) if r < 8 else (1, 2) if r < 11 else (2, 2) if r < 13 else (2, 3)
        shut = _h(f.seed, 33) < .12
        for x in eyes:
            xx = x if x > 0 or ew == 1 else x - ew + 1
            if shut and r >= 8:
                f.px(x - 1, ey + 1, 3, 1, ink, 1)
            else:
                f.px(xx, ey, ew, eh, ink, 1)
                if r >= 11:
                    f.px(xx + (1 if x < 0 else 0), ey, 1, 1, f.m((250, 246, 250), 'flat'), 2)
            if r >= 8:
                bw = 3 if r < 12 else 4
                up = 2 if mouth != 'open' else 3
                f.px(x - bw // 2 - (1 if x < 0 and bw == 4 else 0) + (1 if x < 0 and bw == 4 else 0), ey - up, bw, 1, brow, 1)
    mx = 0 if F else round(.62 * r)
    if r >= 6:
        ny = ey + max(1, round(.26 * r))
        if F:
            f.px(0, ny, 1 if r < 10 else 2, 1, SK, 0)
    my = round(.60 * r) if F else round(.62 * r)
    lip = f.m(_mix(lk['skin'], (150, 30, 50), .62), 'flat')
    hole = f.m((96, 22, 42), 'flat')
    if fc == 'beard':
        if F:
            b = (V > .34 + .0 * au) & (V < 1.16 - .35 * au * au) & (au < .90) & ((au > .62) | (V > .46))
        else:
            b = ((V > .40) & (U > .10) & (U < .92) & (V < 1.12 - .2 * (U - .4) ** 2)) | ((U > .02) & (U < .30) & (V > -.1) & (V < .9))
        put(b, M, .55 - .25 * (V - .4) + (.10 * np.sin(U * 11) if r >= 8 else 0))
    if r >= 5 or mouth == 'open' and r >= 4:
        if mouth == 'open':
            w, h = (1, 1) if r < 5 else (2, 2) if r < 7 else (3, 2) if r < 9 else (5, 3) if r < 12 else (5, 4)
            f.px(mx - w // 2, my - h // 2, w, h, hole, 1)
            if r >= 9:
                f.px(mx - w // 2 + (0 if F else 0), my - h // 2, w, 1, f.m((246, 240, 240), 'flat'), 2)
                f.px(mx - w // 2 + 1, my - h // 2 + h - 1, w - 2, 1, f.m((214, 84, 96), 'flat'), 2)
        elif r >= 6:
            w = 2 if r < 8 else 3 if r < 11 else 5
            f.px(mx - w // 2, my, w, 1, lip if fc != 'beard' else hole, 1)
            if w == 5 and F and _h(f.seed, 34) < .7:       # a smile
                f.px(mx - 3, my - 1, 1, 1, lip, 1)
                f.px(mx + 3, my - 1, 1, 1, lip, 1)
    if fc == 'moustache':
        y0 = .42
        if F:
            b = (np.abs(V - y0 - .10 * au) < .11 + .3 * f.p) & (au < .50) if r >= 6 else (np.abs(f.Y - f.o[1] - round(.5 * r)) < .5) & (au < .45)
        else:
            b = (np.abs(V - y0 - .05) < .11 + .3 * f.p) & (U > .42) & (U < .98)
        put(b, M, 1)
        if r >= 8 and F:
            put((np.abs(V - .38) < .6 * f.p) & (np.abs(au - .52) < .7 * f.p), M, 1)
    if fc == 'sideburns' and F:
        put((au > .70) & (au < .92) & (V > 0) & (V < .62), M, 1)
    if fc == 'glasses' and r >= 6:
        G = f.m((64, 56, 74), 'flat')
        w = 1 if r < 8 else 2 if r < 11 else 3
        for x in eyes:
            f.px(x - w, ey - 1, 2 * w + 1, 1, G, 1)
            f.px(x - w, ey + (1 if r < 8 else 2), 2 * w + 1, 1, G, 1)
            f.px(x - w, ey - 1, 1, 3 if r < 8 else 4, G, 1)
            f.px(x + w, ey - 1, 1, 3 if r < 8 else 4, G, 1)
        if F:
            f.px(-ex + w, ey, 2 * (ex - w) + 1, 1, G, 1)
    if fc == 'sunglasses' and r >= 4:
        G = f.m((48, 38, 60), 'flat')
        w = max(1, round(.24 * r))
        h = 1 if r < 6 else 2 if r < 9 else 3 if r < 12 else 4
        for x in eyes:
            f.px(x - w, ey, 2 * w + 1, h, G, 1)
            if r >= 8:
                f.px(x - w + 1, ey, 2, 1, f.m((210, 150, 190), 'flat'), 2)
        if F:
            f.px(-ex, ey, 2 * ex, 1, G, 1)
        else:
            f.px(0, ey, ex, 1, G, 1)
    if lk.get('jewel') and r >= 5:
        G = f.m(GOLD)
        for x in ((-1, 1) if F else (0,)):
            f.px(round(x * .95 * r) if F else round(-.1 * r), round(.48 * r), 1, 1 if r < 9 else 2, G, 2)


# ------------------------------------------------------------------------------------------------ hats

def _hatline(hat, view):
    """Above this height the hat hides the hair."""
    if hat in (None, 'headband', 'headphones', 'earmuffs', 'bow', 'flower', 'tiara', 'pick', 'sleepmask', 'ledvisor', 'implant',
               'halo', 'sunvisor', 'feather', 'hairnet'):
        return None
    return -.2 if view == 'front' else 0.0


def _dome(f, u0, v0, ru, rv, low):
    m, s = f.el(u0, v0, ru, rv)
    return m & (f.V < low), s


def _hat(f, hat, lk, view, M):
    """Everything on heads."""
    U, V, au, el, put, r, p = f.U, f.V, np.abs(f.U), f.el, f.put, f.r, f.p
    B, F, S = view == 'back', view == 'front', view == 'side'
    c = lk['hat_c']
    C = f.m(c)
    D = f.m(lk.get('band_c') or _sat(c, .52))
    k = -.22 if F else 0.0             # hats sit higher over a face
    one = .62 * p
    fine = r >= 6
    if hat in ('cap', 'capback'):
        low = .26 if B else -.22 if F else -.06
        m, s = _dome(f, -.03 * S, -.14, 1.08, 1.02, low)
        put(m, C, s)
        if fine:
            f.dim(m & (np.abs(f.X - f.o[0]) < .5) & (V > -1.0))
            f.dim(m & (np.abs(au - .55 - .25 * (V + .6)) < one) & (V > -.8) & (r >= 9))
        front = (hat == 'cap') != B
        if B or (F and hat == 'capback'):
            put(m & (V > low - .18), C, 0 if hat == 'cap' else 1)
        if (B and hat == 'cap') or (F and hat == 'capback'):          # the gap over the strap
            a, s2 = el(0, low - .02, .34, .24)
            a &= V < low - .5 * p
            put(a & m, M, 0)
            put(a & m & _sh(~a, 0, 1), C, 2)
        elif S:
            q = 1 if hat == 'cap' else -1
            v = (np.abs(V + .10 - .10 * np.abs(U)) < .10 + .3 * p) & (U * q > .55) & (U * q < 1.78)
            put(v, C, .9 - .3 * (V + .1) / .1)
        else:                                      # the visor toward us
            a, s2 = el(0, low + .02, .98 if B else 1.02, .30)
            a &= V > low - .13
            put(a, C, .92 - 1.6 * (V - low + .1))
            if F and r >= 4:
                f.under = low + .30
        if fine:
            f.px(0, -round(1.16 * r), 1, 1, C, 2)
        if F and hat == 'cap' and r >= 8:                 # a badge
            a, s2 = el(0, -.62, .22, .20)
            put(a, f.m(CREAM), 1)
    elif hat in ('beanie', 'bobble', 'chullo'):
        low = .34 if B else -.14 if F else .16
        a = low - .36
        m, s = _dome(f, 0, -.16, 1.10, 1.14, low)
        put(m, C, s)
        rib = np.floor((f.X - f.o[0] + 80) / max(1, r // 6)) % 2 == 0
        if hat != 'chullo':
            cuff = (V >= a) & (V < low) & (au < 1.12 + .3 * p)
            T = f.m(lk['trim']) if hat == 'bobble' and _h(f.seed, 41) < .5 else C
            put(cuff, T, 2 if r < 6 else np.where(rib, .9, .60))
            put(cuff & (V > low - 1.2 * p) & (r >= 5), T, 1 if r < 8 else 0)
            put(m & (np.abs(V - a + .5 * p) < one), C, 0)
        if hat == 'bobble':
            T = f.m(lk['trim'])
            a2, s2 = _bumpy(f, 0, -1.48, .46, .42, 9, .18)
            put(a2, T, s2)
        if hat == 'chullo':
            T = f.m(lk['trim'])
            for i, vv in enumerate((-.62, -.18)):
                z = np.abs(V - vv - .10 * np.abs((U * 3.2) % 1 - .5) * 2) < .08 + .3 * p
                f.tint(m & z, T)
            for q in ((-1, 1) if not S else (-.1,)):
                e = (np.abs(U - q * .92) < .24) & (V > low - .1) & (V < .72)
                put(e, C, 1)
                e = (np.abs(U - q * .98) < .09 + .2 * p) & (V > .7) & (V < 1.6)
                put(e, T, 1)
            put((np.abs(U) < .12 + .2 * p) & (V < -1.2) & (V > -1.7), T, 2)
        if hat == 'beanie' and fine:
            f.dim(m & (V < a) & (np.abs(np.abs(U) - .42 * np.sqrt(np.clip((V + 1.3) / 1.1, 0, 1))) < one))
    elif hat in ('trapper', 'ushanka'):
        low = .20 if B else -.18 if F else .1
        fur = f.m(_sat(c, 1.35) if hat == 'trapper' else c)
        T = f.m(lk['top2_c']) if hat == 'trapper' else f.m(_sat(c, .75))
        m, s = _dome(f, 0, -.20, 1.10, 1.08, low)
        put(m, T, s)
        for q in ((-1, 1) if not S else (0,)):
            e, s2 = el(q * 1.0, .38, .36 if not S else .5, .62)
            put(e & (V > low - .3), fur, s2)
        if hat == 'ushanka' or F:
            b, s2 = _bumpy(f, 0, low - .38, 1.22, .40, 15, .10)
            put(b, fur, s2 + .06)
        else:
            b = (V > low - .3) & (V < low) & (au < 1.12)
            put(b, fur, .85 - 1.5 * (V - low + .3))
    elif hat == 'earmuffs':
        o, s = el(0, -.10, 1.16, 1.18)
        i, _ = el(0, -.02, 1.02, 1.04)
        put(o & ~i & (V < .0), f.m((90, 84, 104)), 1)
        for q in ((-1, 1) if not S else (0,)):
            e, s2 = _bumpy(f, q * 1.08, .12, .40, .44, 9, .14)
            put(e, C, s2 + .06)
    elif hat in ('hood', 'hoodie', 'hoodpoint', 'furhood', 'earhood'):
        ru, rv = 1.24, 1.24
        m, s = el(0, -.05, ru, rv)
        nk = (au < 1.05 + .28 * np.maximum(0, V - .55)) & (V > .3) & (V < 1.42 - .1 * au)
        if hat == 'hoodpoint':
            pt = (V < -.55) & (V > -1.72) & (np.abs(U + .10 * (S * 2)) < (V + 1.80) * .92)
            m = m | pt
            s = np.where(pt & (V < -1.1), .85, s)
        put(nk, C, .48 - .25 * (V - .8))
        put(m, C, s)
        if B:
            f.dim(m & (np.abs(f.X - f.o[0]) < .5) & (r >= 5))
            f.dim(nk & (np.abs(V - 1.18 + .15 * au) < one) & fine)
            if hat == 'raincoat' and fine:
                pass
        if hat == 'earhood':
            T = f.m((242, 170, 190))
            for q in (-1, 1):
                e, s2 = el(q * .78, -1.08, .36, .40)
                put(e, C, s2 + .05)
                e, s2 = el(q * .80, -1.04, .16, .20)
                if not B:
                    put(e, T, 1)
        if not B:
            o = el(0, .14, .84, .92)[0] if F else el(.38, .12, .74, .92)[0]
            f.hoodhole = o
        if hat == 'furhood':
            fur = f.m((206, 180, 150))
            if B:
                a, s2 = _bumpy(f, 0, -.05, ru + .16, rv + .16, 19, .08)
                put(a & ~m & (V < .75), fur, s2)
            else:
                f.furhole = fur
    elif hat in ('bucket', 'souwester'):
        lo, hi = (.42, -.05) if not F else (-.02, -.45)
        m = (V < hi + .06) & (V > -1.02) & (au < .92 + .13 * (V + 1.0))
        top = _dome(f, 0, -.55, .96, .62, hi)[0]
        put(m | top, C, .86 - .42 * (V + 1.0) + .1 * U * f.L[0])
        if hat == 'bucket':
            br = (V >= hi) & (V < lo) & (au < 1.05 + 1.05 * (V - hi))
            put(br, C, .95 - 1.1 * (V - hi))
            put((np.abs(V - hi) < one) & (au < 1.05), C, 0)
            if fine:
                f.dim(br & (np.abs(V - hi - .24) < one))
        else:                                      # long at the back
            a, s2 = el(0, hi + (.16 if not F else .06), 1.50, .50 if not F else .32)
            a &= V > hi - .1
            put(a, C, .98 - .9 * (V - hi))
            put((np.abs(V - hi + .04) < one) & (au < 1.0), C, 0)
    elif hat in ('sunhat', 'floppy', 'widehat'):
        w = {'sunhat': 1.95, 'floppy': 1.85, 'widehat': 2.0}[hat]
        v0 = .04 + k
        m, s = _dome(f, 0, v0 - .42, .94, .84, v0 + .05)
        put(m, C, s)
        b, s2 = el(0, v0 + .06, w, .52)
        droop = .20 * (au / w) ** 2 * (1 if hat != 'widehat' else -.7)
        b = (np.abs(V - v0 - .06 - droop) < .50 * np.sqrt(np.clip(1 - (U / w) ** 2, 0, 1)) + .3 * p) & (au <= w)
        if F:
            b &= V < v0 + .36 + droop
        put(b, C, .96 - .85 * (V - v0 - droop + .30))
        cr = m & (V < v0 - .18)
        put(cr, C, s)
        band = (V > v0 - .42) & (V < v0 - .12) & (au < .98)
        R = f.m(lk.get('band_c') or lk['top2_c'])
        put(band & m, R, np.where(au < .5, .6, .3) + 0 * U)
        if hat == 'widehat':
            for a, z in ((-.62, 1), (-.15, 0), (.4, 1)):
                e, s3 = _bumpy(f, a, v0 - .30, .30, .28, 6, .25)
                put(e, f.m((226, 110, 130) if z else CREAM), s3)
        if fine and hat != 'widehat':
            f.dim(b & ~cr & (np.abs(V - v0 - .28 - droop) < one) & (au < w * .75))
    elif hat in ('fedora', 'gambler'):
        v0 = .02 + k
        w = 1.62 if hat == 'fedora' else 1.72
        m = (V > v0 - 1.22 + .10 * np.cos(U * 3.4)) & (V < v0) & (au < .84 + .14 * (V - v0 + 1.2))
        if hat == 'gambler':
            m = (V > v0 - .92) & (V < v0) & (au < .92)
        else:                                       # the pinch
            m &= ~((au < .20 + .1 * p) & (V < v0 - 1.22 + .22)) if r >= 6 else True
            if r < 6:
                m = (V > v0 - 1.12) & (V < v0) & (au < .84 + .14 * (V - v0 + 1.2)) & ~((V < v0 - 1.12 + p) & (au > .84 - p))
        put(m, C, .88 - .30 * (V - v0 + 1.2) - .34 * au ** 3 + .15 * U * f.L[0])
        if fine and hat == 'fedora':
            f.dim(m & (np.abs(U + .02) < one) & (V < v0 - .62))
        band = m & (V > v0 - .42)
        R = f.m(lk.get('band_c') or _sat(c, .45))
        put(band, R, np.where(au < .55, .62, .35) + 0 * U)
        curl = -.16 * (au / w) ** 3
        b = (np.abs(V - v0 - .05 - curl) < .27 * np.sqrt(np.clip(1 - (U / w) ** 2, 0, 1)) + .35 * p) & (au <= w)
        put(b, C, .95 - 1.5 * (V - v0 - curl + .10))
        if F:
            f.under = v0 + .42
    elif hat in ('flatcap', 'newsboy', 'deerstalker'):
        big = hat == 'newsboy'
        v0 = (.08 if B else -.10 if F else .0)
        q = 0 if not S else .14
        m, s = _dome(f, q, v0 - .42, 1.18 if not big else 1.34, .66 if not big else .78, v0 + (.02 if not big else .0))
        put(m, C, s)
        band = (V > v0 - .16) & (V < v0 + .10) & (au < 1.02)
        put(band, C, 0 if B else 1)
        if fine:
            for a in ((0,) if not big else (-.62, 0, .62)):
                f.dim(m & ~band & (np.abs(U - a * (1 + .6 * (V - v0 + .4))) < one))
        if big:
            e, s2 = el(q, v0 - 1.22, .14, .10)
            put(e, C, 2)
        if F:
            a, s2 = el(0, v0 + .02, .92, .24)
            a &= V > v0 - .04
            put(a, C, .85 - 2.0 * (V - v0))
            f.under = v0 + .30
        if S:
            v = (np.abs(V - v0 - .02 - .10 * (U - .6)) < .09 + .3 * p) & (U > .5) & (U < 1.52)
            put(v, C, .7)
        if hat == 'deerstalker':
            put((au < .16 + .2 * p) & (V < v0 - .95) & (V > v0 - 1.28), f.m(_sat(c, .6)), 2)
            for q2 in ((-1, 1) if not S else (-.15,)):
                e, s2 = el(q2 * 1.0, v0 + .22, .22, .44)
                put(e, C, .5)
            if B:
                a, s2 = el(0, v0 + .12, .92, .24)
                put(a & (V > v0), C, .85 - 1.6 * (V - v0))
            if fine:
                ch = (np.floor((f.X + 90) / max(2, r // 5)) + np.floor((f.Y + 90) / max(2, r // 5))) % 2 == 0
                f.dim(m & ch)
    elif hat == 'cloche':
        low = .52 if B else -.02 if F else .30
        m, s = el(0, -.10, 1.12, 1.16)
        fl = (V > low - .34) & (V < low) & (au < 1.10 + .22 * (V - low + .34) / .34)
        m = m & (V < low - .1)
        put(m, C, s)
        put(fl, C, .80 - 1.2 * (V - low + .30))
        band = (V > low - .58) & (V < low - .28) & (au < 1.13)
        R = f.m(lk.get('band_c') or lk['trim'])
        put(band & (m | fl), R, np.where(au < .55, .82, .55) + 0 * U)
        e, s2 = _bumpy(f, .74 if not S else -.1, low - .44, .32, .30, 7, .2)
        put(e, f.m(lk['top2_c']), s2 + .1)
        if F:
            f.under = low + .18
    elif hat in ('bowler', 'boater', 'tophat'):
        v0 = -.04 + k
        w = {'bowler': 1.38, 'boater': 1.58, 'tophat': 1.42}[hat]
        if hat == 'bowler':
            m, s = _dome(f, 0, v0 - .30, .97, .88, v0 + .02)
            sh = s
        elif hat == 'boater':
            m = (V > v0 - .82) & (V < v0) & (au < .94)
            sh = np.where(V < v0 - .62, .95, .62) - .3 * au ** 3 + .1 * U * f.L[0]
        else:
            m = (V > v0 - 2.05 + .10 * (1 - U * U)*-1) & (V < v0) & (au < .84 + .13 * np.clip((v0 - .5 - V) / 1.5, 0, 1) + .3 * p)
            sh = .58 - .30 * au ** 2 + .30 * (np.abs(U - .38 * (1 if f.L[0] >= 0 else -1)) < .16) + .4 * (V < v0 - 1.86)
        put(m, C, sh)
        band = m & (V > v0 - (.40 if hat != 'boater' else .46)) & (V < v0 - .02)
        R = f.m(lk.get('band_c') or (_sat(c, .45) if hat != 'boater' else lk['top2_c']))
        put(band, R, np.where(au < .6, .60, .3) + 0 * U)
        curl = -.17 * (au / w) ** 4 if hat != 'boater' else 0
        b = (np.abs(V - v0 - .06 - curl) < .20 * np.sqrt(np.clip(1 - (U / w) ** 2, 0, 1)) + .4 * p) & (au <= w)
        put(b, C, .96 - 1.9 * (V - v0 - curl + .06))
        if F:
            f.under = v0 + .34
    elif hat == 'bonnet':
        R = f.m(lk['trim'])
        T = f.m(lk.get('band_c') or lk['top2_c'])
        if B:
            a, s2 = _bumpy(f, 0, .42, 1.18, .62, 11, .12)
            put(a & (V > .3), R, .62 - .3 * (V - .5))
            m, s = el(0, -.16, 1.24, 1.18)
            put(m & (V < .72), C, s)
            if fine:
                for a0 in (-.6, 0, .6):
                    f.dim(m & (V < .4) & (V > -1.1) & (np.abs(U - a0 * np.sqrt(np.clip((V + 1.4) / 1.4, 0, 1.2))) < one))
            put(m & (V > .34) & (V < .60), T, .55)
            for q in (-1, 1):
                e, s2, _ = f.cap((0, .62), (q * .30, 1.55), .13, .10)
                put(e, T, .62)
                e, s2 = el(q * .30, .62, .26, .17)
                put(e, T, s2 + .1)
        else:
            q = 0 if F else -.2
            m, s = _bumpy(f, q, -.08, 1.36, 1.34, 15, .08)
            f.hoodhole = el(0, .10, .86, .96)[0] if F else el(.36, .10, .72, .98)[0]
            put(m & (V < 1.0), C, s)
            f.furhole = R
            f.chin = T
    elif hat == 'cowboy':
        v0 = .04 + k
        w = 2.05
        m = (V > v0 - 1.14 - .10 * np.cos(U * 5.5)) & (V < v0) & (au < .80 + .16 * (V - v0 + 1.15))
        put(m, C, .88 - .32 * (V - v0 + 1.15) - .3 * au ** 3 + .14 * U * f.L[0])
        if fine:
            f.dim(m & (np.abs(U) < .13) & (V < v0 - .70))
        band = m & (V > v0 - .42) & (V < v0 - .10)
        R = f.m(lk.get('band_c') or _sat(c, .5))
        put(band, R, np.where(au < .5, .6, .35) + 0 * U)
        curl = -.46 * (au / w) ** 2.4
        b = (np.abs(V - v0 - .10 - curl) < .29 * np.sqrt(np.clip(1 - (U / w) ** 4, 0, 1)) * (1 - .45 * (au / w)) + .3 * p) & (au <= w)
        put(b, C, .95 - 1.35 * (V - v0 - curl + .10))
        if F:
            f.under = v0 + .42
    elif hat == 'nightcap':
        low = .28 if B else -.26 if F else .1
        q = 1 if _h(f.seed, 42) < .5 or S else -1
        q = -1 if S else q
        T = f.m(lk['trim'])
        m, s = _dome(f, 0, -.26, 1.06, .98, low)
        a1, s1, k1 = f.cap((0, -.75), (q * .95, -1.35), .66, .40)
        a2, s2, k2 = f.cap((q * .95, -1.35), (q * 1.55, -.35), .38, .16)
        st = np.floor((V * 1.1 - U * q * .9 + 9) * 1.9) % 2 == 0
        for a, ss in ((a2, s2), (a1, s1), (m, s)):
            put(a, C, ss)
            f.tint(a & st, T if r >= 5 else C)
        cuff = (V > low - .30) & (V < low) & (au < 1.12)
        put(cuff, T, .9 - 1.3 * (V - low + .3))
        e, s3 = _bumpy(f, q * 1.58, -.12, .30, .28, 7, .16)
        put(e, T, s3 + .08)
    elif hat == 'towel':
        m, s = el(0, -.62, 1.16, .92)
        m2, s2 = _dome(f, 0, -.10, 1.10, 1.1, .30 if not F else -.1)
        put(m2, C, s2)
        put(m, C, s)
        for a0 in (-.5, .1, .6):
            f.dim((m | m2) & (np.abs(U - a0 - .45 * (V + .6)) < one) & (V < .0) & (r >= 5))
        e, s2 = el(.18, -1.32, .44, .34)
        put(e, C, s2)
    elif hat == 'hairnet':
        m, s = _dome(f, 0, -.12, 1.24, 1.2, .5 if B else -.3 if F else .2)
        net = (np.abs((U * 2.4 + V * 2.4) % 1 - .5) < .10 + .1 * p) | (np.abs((U * 2.4 - V * 2.4) % 1 - .5) < .10 + .1 * p)
        put(m & net & (r >= 7), f.m((236, 208, 220)), 1)
        put((np.abs(V - (.5 if B else -.3 if F else .2)) < .8 * p) & (au < 1.14), f.m((236, 208, 220)), 2)
    elif hat == 'sleepmask':
        v0 = -.40 if not B else -.05
        put((np.abs(V - v0) < .09 + .3 * p) & el(0, -.05, 1.05, 1.07)[0], C, 1)
        if F:
            for q in (-1, 1):
                e, s2 = el(q * .40, v0, .40, .26)
                put(e, C, s2)
        if S:
            e, s2 = el(.72, v0, .30, .26)
            put(e, C, s2)
    elif hat == 'headband':
        v0 = -.28 if not F else -.42
        hm = f.gm > 0
        put((np.abs(V - v0 - .14 * (1 - U * U)) < .13 + .3 * p) & hm & (au < 1.10), C, np.where(au < .6, 2, 1) / 2 - .05)
        if B and r >= 5:
            for q in (-1, 1):
                a, s2, _ = f.cap((.0, v0 + .2), (q * .34, v0 + 1.0), .10, .12)
                put(a, C, 2 if q < 0 else 1)
            e, s2 = el(0, v0 + .16, .16, .15)
            put(e, C, 2)
    elif hat == 'headphones':
        ru, rv, cy = 1.22, 1.24, -.10
        o = el(0, cy, ru, rv)[0]
        i = el(0, cy + .02, ru - .20 - .4 * p, rv - .20 - .4 * p)[0]
        if S:
            put((np.abs(U + .1) < .12 + .3 * p) & (V > -1.32) & (V < 0), C, 1)
        else:
            put(o & ~i & (V < .02), C, 1)
        for q in ((-1, 1) if not S else (-.09,)):
            e, s2 = el(q * 1.10, .12, .32 if not S else .40, .46)
            put(e, C, s2)
            e, s2 = el(q * 1.14, .12, .13, .22)
            if fine:
                put(e, f.m(lk['glow'] if lk['outfit'] == 'future' else CREAM, 'emit' if lk['outfit'] == 'future' else 'cloth'), 1)
    elif hat == 'bow':
        for q in (-1, 1):
            e, s2 = el(.0 + q * .44, -1.14 + (.1 if F else 0), .46, .34)
            put(e, C, s2)
        e, s2 = el(0, -1.12 + (.1 if F else 0), .17, .20)
        put(e, C, 0)
    elif hat == 'flower':
        q = .72 if not S else -.1
        for a, b in ((0, -.2), (.2, 0), (0, .2), (-.2, 0)):
            e, s2 = el(q + a, -.62 + b, .17, .17)
            put(e, f.m((250, 130, 160)), 2 if b < 0 else 1)
        e, s2 = el(q, -.62, .10, .10)
        put(e, f.m((255, 226, 110)), 2)
    elif hat == 'tiara':
        G = f.m((250, 232, 180))
        v0 = -.86 if not F else -.66
        put((np.abs(V - v0) < .06 + .4 * p) & (au < .72), G, 2)
        for a in (-.45, 0, .45):
            put((np.abs(U - a) < .07 + .3 * p) & (V < v0) & (V > v0 - (.34 if a == 0 else .22)), G, 2)
    elif hat == 'feather':
        F1 = f.m(lk['top2_c'])
        a, s2, kk = f.cap((.35, -1.0), (1.05, -2.0), .16, .24)
        put(a, F1, s2)
        a, s2 = el(.0, -1.25, .55, .26)
        put(a, f.m(lk['hat_c']), s2)
    elif hat == 'pick':
        G = f.m((212, 60, 60))
        put((np.abs(U - .75) < .28) & (V > -1.95) & (V < -1.55), G, 2)
        put((np.abs(U - .75) < .28) & (V >= -1.6) & (V < -1.35) & (f.X % 2 == 0), G, 1)
    elif hat == 'scarfhead':
        m, s = el(0, -.03, 1.14, 1.18)
        d = (V > .3) & (V < 1.55 - .28 * au) & (au < .98 + .34 * (V - .3))
        put(d, C, .58 - .22 * V)
        put(m, C, s)
        if not B:
            f.hoodhole = el(0, .12, .80, .90)[0] if F else el(.36, .10, .72, .92)[0]
        if fine and B:
            f.dim((m | d) & (np.abs(U - .5 * (V - .2) * .6) < one) & (V > .2))
            f.dim((m | d) & (np.abs(U + .55 - .25 * V) < one) & (V > -.1) & (V < 1.1))
    elif hat == 'beret':
        q = .22 if not S else -.30
        m, s = el(q, -.72 + .5 * k, 1.28, .58)
        put(m, C, s)
        put((np.abs(V + .36 - .5 * k) < .10 + .3 * p) & (au < 1.03), C, 0)
        put((np.abs(U - q) < .07 + .3 * p) & (V < -1.24 + .5 * k) & (V > -1.48 + .5 * k), C, 2)
    elif hat == 'sunvisor':
        v0 = -.05 if B else -.34 if F else -.20
        put((np.abs(V - v0) < .12 + .3 * p) & (au < 1.10), C, .7)
        if F:
            a, s2 = el(0, v0 + .08, 1.08, .30)
            put(a & (V > v0), C, .95 - 1.4 * (V - v0))
            f.under = v0 + .36
        if S:
            v = (np.abs(V - v0 - .06) < .10 + .3 * p) & (U > .55) & (U < 1.8)
            put(v, C, .8)
    elif hat == 'shako' or hat == 'pillbox':
        v0 = -.06 + k
        h = 1.55 if hat == 'shako' else .72
        G = f.m(GOLD)
        T = f.m(lk['top_c'])
        if hat == 'shako':
            e, s2 = _bumpy(f, 0, v0 - h - .62, .34, .80, 9, .10)
            put(e, T if lk['hat_c'][0] > 150 else f.m(WHITE), s2 + .08)
        m = (V > v0 - h) & (V < v0 + .06) & (au < .92 + .10 * np.clip((v0 - V) / h, 0, 1) + .2 * p)
        put(m, C, .66 - .34 * au ** 2.5 + .28 * (V < v0 - h + .22) + .12 * U * f.L[0])
        put(m & (np.abs(V - v0 + h - .20) < .08 + .2 * p), G, 1)
        put(m & (V > v0 - .16), T if hat == 'pillbox' else G, 1)
        if F:
            e, s2 = el(0, v0 - h * .52, .30, .32)
            put(e, G, s2 + .1)
            a, s2 = el(0, v0 + .10, .94, .24)
            put(a & (V > v0 + .02), f.m((50, 44, 62)), .9 - 1.8 * (V - v0))
            f.under = v0 + .42
        elif S:
            v = (np.abs(V - v0 - .06) < .09 + .3 * p) & (U > .6) & (U < 1.55)
            put(v, f.m((50, 44, 62)), 1)
        elif r >= 6 and hat == 'shako':
            x = np.abs(np.abs(U) - .72 * np.sqrt(np.clip((V - v0 + h - .2) / (h - .3), 0, 1))) < one
            put(m & x & (V > v0 - h + .3) & (V < v0 - .2), G, 1)
    elif hat == 'bearskin':
        m, s = _bumpy(f, 0, -.92, 1.20, 1.36, 21, .06)
        m &= V < (.22 if not F else -.12)
        put(m, C, s + (.12 * np.sin(U * 10) * np.cos(V * 8) if r >= 6 else 0))
        e, s2 = el(1.12, -1.1, .16, .55)
        put(e, f.m(lk['top_c']), s2)
        if not B:
            put((np.abs(V - .72) < .5 * p) & (au < .8), f.m(GOLD), 1)
    elif hat == 'peaked':
        v0 = -.02 + k
        m, s = el(0, v0 - .58, 1.36, .46)
        put(m, C, s)
        put((V > v0 - .42) & (V < v0) & (au < 1.02), f.m(lk['top_c']), np.where(au < .6, .8, .5) + 0 * U)
        put((np.abs(V - v0 + .40) < .5 * p) & (au < 1.02), f.m(GOLD), 1)
        if F:
            a, s2 = el(0, v0 + .06, .98, .26)
            put(a & (V > v0 - .02), f.m((50, 44, 62)), .9 - 1.8 * (V - v0))
            e, s2 = el(0, v0 - .52, .20, .20)
            put(e, f.m(GOLD), 2)
            f.under = v0 + .40
        if S:
            put((np.abs(V - v0 - .02 - .1 * (U - .6)) < .09 + .3 * p) & (U > .6) & (U < 1.55), f.m((50, 44, 62)), 1)
    elif hat == 'spike':
        v0 = .02 + k
        G = f.m(GOLD)
        m, s = _dome(f, 0, v0 - .26, 1.08, .98, v0 + .02)
        put(m, C, s + .08)
        put((au < .16 * np.clip((V - v0 + 2.05) / .8, 0, 1) + .4 * p) & (V > v0 - 2.0) & (V < v0 - 1.18), G, 2)
        e, s2 = el(0, v0 - 1.22, .30, .12)
        put(e, G, 1)
        put((np.abs(V - v0) < .10 + .3 * p) & (au < 1.16), G, 1)
        if F:
            e, s2 = _bumpy(f, 0, v0 - .55, .36, .32, 8, .15)
            put(e, G, s2 + .1)
            f.under = v0 + .30
    elif hat == 'garrison':
        v0 = -.10 + k
        m = (V < v0 + .1) & (V > v0 - .92 + .55 * (au / 1.1) ** 2) & (au < 1.08)
        put(m, C, .85 - .4 * (V - v0 + .9))
        put(m & (np.abs(V - v0 + .30 - .25 * au) < .07 + .2 * p), f.m(GOLD), 1)
        f.dim(m & (np.abs(U) < one) & (V < v0 - .4))
    elif hat == 'bicorne':
        v0 = -.10 + k
        w = 1.95
        m = (V < v0 + .18 - .10 * (au / w)) & (V > v0 - 1.0 + .85 * (au / w) ** 1.6) & (au < w)
        put(m, C, .80 - .45 * (V - v0 + .9))
        lace = m & ~(_sh(m, 0, 1) & _sh(m, 0, -1))
        put(lace & (V < v0), f.m(GOLD), 1)
        e, s2 = el(.55, v0 - .45, .22, .24)
        put(e, f.m(lk['top_c']), s2 + .1)
    elif hat in ('ledvisor', 'implant', 'halo', 'helmet'):
        G = f.m(lk['glow'], 'emit')
        if hat == 'ledvisor':
            if B:
                hm = f.gm > 0
                put((np.abs(V + .02) < .10 + .2 * p) & (au < 1.08) & hm, C, 1)
                for q in (-1, 1):
                    e, s2 = el(q * 1.02, .0, .15, .24)
                    put(e, C, 1)
                    put((np.abs(U - q * 1.10) < .55 * p + .02) & (np.abs(V) < .16), G, 1)
            else:
                a = (np.abs(V - .10) < .20 + .2 * p) & (au < 1.02 if F else (U > -.1) & (U < 1.06))
                put(a, C, 1)
                put(a & (np.abs(V - .10) < .10 + .2 * p) & (U > (-.9 if F else .1)) & (U < .92), G, 1)
        elif hat == 'implant':
            put((np.abs(U - .45) < .08 + .3 * p) & (V < .3) & (V > -.7), G, 1)
            if fine:
                put((np.abs(V + .2) < .5 * p) & (U > -.1) & (U < .5), G, 1)
        elif hat == 'halo':
            e = lambda q: (U / (1.36 - q)) ** 2 + ((V + round(1.5 * r) * p) / (.42 - q)) ** 2 < 1
            q = max(.17, 1.02 * p)
            put(e(0) & ~(e(q) if q < .40 else e(0) & False), G, 1)
        else:
            m, s = el(0, -.04, 1.22, 1.24)
            put(m & (V < 1.02), C, s)
            if B:
                put(m & (np.abs(au - .55) < .06 + .3 * p) & (V < .7) & (V > -.95 + .2 * au), C, 0)
                put(m & (np.abs(f.X - f.o[0]) < .5 + (r > 9) * 1.0) & (V > -.8) & (V < .35), G, 1)
            else:
                a = el(0 if F else .35, .10, .92 if F else .82, .52)[0]
                put(a, f.m((44, 40, 66), 'flat'), 1)
                put(a & (np.abs(V + .10 + .12 * U * (1 if F else 0)) < .05 + .3 * p), G, 1)


def _head(f, lk, view, mouth, hx, hy):
    f.at(hx, hy)
    U, V, au, r = f.U, f.V, np.abs(f.U), f.r
    M = f.m(lk['hair_c'], 'hair')
    SK = f.m(lk['skin'], 'skin')
    f.under = f.hoodhole = f.furhole = f.chin = None
    hat, kind = lk['hat'], lk['hair']
    line = _hatline(hat, view)
    if line is not None and kind not in HAIR_LOW and kind not in ('none', 'bald', 'short'):
        kind = 'short'
    vol = f.gm
    _hair_volume(f, kind, M, view, line is not None)
    lk = dict(lk, hair=kind)
    f.lk = lk
    if view == 'back':
        m, s = f.el(0, 0, .97, 1.05)
        if kind not in ('long', 'wavy', 'curls', 'afro', 'bob', 'waves', 'bighair', 'dreads', 'none') and hat not in (
                'trapper', 'ushanka', 'headphones', 'earmuffs', 'scarfhead', 'chullo') and r >= 4:
            for q in (-1, 1):
                e, s2 = f.el(q * .96, .16, .18, .24)
                f.put(e, SK, 1)
        if kind not in ('long', 'wavy', 'bob', 'waves', 'curls', 'afro', 'bighair', 'dreads', 'mullet'):
            f.put(m, SK, .46 - .3 * V if kind != 'bald' else s - .04)
        _hair_back(f, kind, M, SK)
    else:
        _face(f, lk, M, SK, view, mouth, line is not None)
    if line is not None:
        closed = view != 'back' and hat in ('hood', 'hoodie', 'hoodpoint', 'furhood', 'earhood', 'bonnet', 'scarfhead')
        f.gm[V < (line - .45 if not closed else -.92)] = 0
    f.flush()
    if hat:
        if hat in ('headband', 'ledvisor', 'sleepmask'):       # they lie on the hair: take its shape
            f.gm[:] = np.where(f.mat > 0, f.mat, 0) * (np.hypot(U, V) < 1.9)
            keep = f.gm.copy()
            _hat(f, hat, lk, view, M)
            f.gm[(f.gm == keep)] = 0
            f.flush(shadow=False, rim=False)
        else:
            _hat(f, hat, lk, view, M)
            if f.hoodhole is not None:
                ring = f.hoodhole
                if f.furhole is not None:
                    big = ring.copy()
                    for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        big |= _sh(ring, a, b)
                    if r >= 8:
                        b2 = big.copy()
                        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                            b2 |= _sh(big, a, b)
                        big = b2
                    f.put(big & (f.gm > 0), f.furhole, .85 - .25 * V)
                else:
                    big = ring.copy()
                    for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        big |= _sh(ring, a, b)
                    f.gt[big & (f.gm > 0)] = np.minimum(f.gt[big & (f.gm > 0)], 1 if r < 6 else 2)
                f.gm[ring] = 0
                f.nor = ring | _sh(ring, 1, 0) | _sh(ring, -1, 0) | _sh(ring, 0, 1) | _sh(ring, 0, -1)
            if f.under is not None and r >= 5:       # the brim's shadow on the brow
                pass
            f.flush()
            if f.chin is not None:
                for q in (-1, 1):
                    e, s2 = f.el(q * .26, 1.06, .26, .17)
                    f.put(e, f.chin, s2 + .1)
                f.flush()
    f.at(0, 0)


# ------------------------------------------------------------------------------------------------ the body

SLEEVE = {'tee': 'short', 'jersey': 'short', 'hoodie': 'long', 'denim': 'long', 'jacket': 'long', 'shirt': 'long',
          'sweater': 'long', 'varsity': 'long', 'puffer': 'long', 'coat': 'long', 'raincoat': 'long', 'poncho': 'long',
          'waistcoat': 'long', 'braces': 'roll', 'suit': 'long', 'tails': 'long', 'dress': 'none', 'shawl': 'long',
          'victorian': 'long', 'cape': 'long', 'bigcollar': 'long', 'fringe': 'long', 'windbreaker': 'long', 'vest': 'none',
          'gown': 'none', 'stole': 'none', 'robe': 'long', 'pyjama': 'long', 'onesie': 'long', 'check': 'roll', 'vestw': 'long',
          'yoke': 'long', 'bare': 'none', 'cyber': 'long', 'uniform': 'long'}

_NUM = {'1': ["##", ".#", ".#", ".#", ".#"], '7': ["###", "..#", ".#.", ".#.", ".#."], '4': ["#.#", "#.#", "###", "..#", "..#"],
        '3': ["###", "..#", ".##", "..#", "###"], '8': ["###", "#.#", "###", "#.#", "###"], '0': ["###", "#.#", "#.#", "#.#", "###"],
        '9': ["###", "#.#", "###", "..#", "###"], '2': ["###", "..#", "###", "#..", "###"], '5': ["###", "#..", "###", "..#", "###"]}


def _limbs(pose, view, bw, lift, seed):
    """For the left (-1) and right (1) arm: None (hanging) or (elbow, hand, hand's shape, in front of all?)."""
    B, F, S = view == 'back', view == 'front', view == 'side'
    j = _h(seed, 50) * .5 - .25
    j2 = _h(seed, 51) * .5 - .25
    k = lift
    e0, h0 = (bw + .12, 2.75), (bw - .15, 3.6)

    def go(e, h, shape, front=False, q=1):
        a = (q * (e0[0] + (e[0] - e0[0]) * k), e0[1] + (e[1] - e0[1]) * k)
        b = (q * (h0[0] + (h[0] - h0[0]) * k), h0[1] + (h[1] - h0[1]) * k)
        return a, b, shape, front

    side = 1 if _h(seed, 52) < .5 else -1
    up = {}
    if pose == 'arms':
        for q in (-1, 1):
            z = j if q > 0 else j2
            up[q] = go((bw + .42, .55 + .3 * z), (bw + .12 + z, -1.28 + .5 * z), 'open', q=q)
    elif pose == 'one':
        up[side] = go((bw + .34, .50), (bw - .05 + .4 * j, -1.35), 'fist', q=side)
    elif pose == 'clap':
        gap = .20 if k >= 1 else .75
        for q in (-1, 1):
            if B:
                up[q] = ((q * (bw + .25), .10), (q * (gap + .05), -1.62), 'open', False)
            else:
                up[q] = ((q * (bw - .08), 2.80), (q * (gap - .02), 2.10), 'flat', True)
    elif pose == 'phone':
        up[side] = go((bw + .22, .75), (1.52, -.98), 'phone', q=side)
        if F or _h(seed, 53) < .3 and False:
            pass
    elif pose == 'point':
        if S:
            up[1] = ((1.35, 1.55), (2.75, .95), 'point', True)
        else:
            up[side] = go((bw + .62, 1.10), (bw + 1.35, -.30), 'point', q=side)
    elif pose == 'sign':
        for q in (-1, 1):
            up[q] = go((bw + .20, .30), (1.12, -1.50), 'fist', q=q)
    elif pose == 'wave':
        for q in (-1, 1):
            up[q] = go((bw + .42, .25), (bw + .10, -1.45), 'fist', q=q)
    elif pose == 'shock':
        for q in (-1, 1):
            if B:
                up[q] = ((q * (bw + .62), .62), (q * .98, -.22), 'flat', True)
            else:
                up[q] = ((q * (bw + .30), 2.05), (q * .92, .95), 'flat', True)
    elif pose == 'lean':
        for q in (-1, 1):
            if B:
                up[q] = ((q * (bw + .55), 2.05), (q * (bw - .1), 2.9), 'none', False)
            else:
                up[q] = ((q * (bw + .12), 3.05), (q * .62, 3.35), 'fist', True)
    elif pose == 'sit':
        for q in (-1, 1):
            up[q] = ((q * (bw + .06), 2.85), (q * .86, 3.82), 'flat', True)
    elif pose == 'fold':
        for q in (-1, 1):
            up[q] = ((q * (bw - .16), 2.86), (q * -.50, 2.52 if q > 0 else 2.74), 'none', True)
    if S and pose in ('idle', 'lean', 'sit', 'fold'):
        up = {1: ((.02, 3.0), (1.10, {'lean': 2.75, 'sit': 3.62}.get(pose, 3.25)), 'fist', True)}
    elif S and pose == 'clap':
        g = 0 if k >= 1 else .35
        up = {-1: ((.9, 2.7), (1.55 + g, 1.75), 'flat', False), 1: ((.55, 2.75), (1.50 - g, 1.80), 'flat', True)}
    elif S and pose == 'shock':
        up = {1: ((.75, 2.35), (.70, .85), 'flat', True)}
    elif S and pose in ('arms', 'wave', 'sign'):
        a, b = {'arms': ((1.50, -1.25), (-.55, -1.45)), 'wave': ((1.72, -1.55), (-1.30, -1.62)), 'sign': ((1.12, -1.50), (-1.12, -1.50))}[pose]
        up = {-1: ((1.30, .45), a, up[1][2], False), 1: ((-1.05, .50), b, up[1][2], True)}
    elif S and pose in ('one', 'phone'):
        up = {1: ((1.20, .95), (1.62, -.85), up[side][2], True)}
    return up


def _sleeved(f, a, b, thick, SL, SK, sleeve, cuff):
    """One piece after the other: upper arm, forearm."""
    s, e, h = a
    tw = thick
    m2, s2, k2 = f.cap(e, h, .33 * tw, .24 * (1 + (tw - 1) * .8))
    m1, s1, k1 = f.cap(s, e, .43 * tw, .35 * tw)
    long = sleeve == 'long'
    f.put(m2, SL if long else SK, s2)
    if sleeve == 'roll':
        f.put(m2 & (k2 < .22), SL, s2)
    if long and cuff is not None:
        f.put(m2 & (np.abs(k2 - .84) < .05 + .25 * f.p), cuff, s2)
    f.put(m1, SK if sleeve == 'none' else SL, s1)
    if sleeve == 'short':
        f.put(m1 & (k1 > .72) & ~m2, SK, s1)
        f.put(m2, SK, s2)
        m1b, s1b, k1b = f.cap(s, (s[0] + (e[0] - s[0]) * .62, s[1] + (e[1] - s[1]) * .62), .46, .46)
        f.put(m1b, SL, s1b)
    return m1 | m2


def _phone_size(r):
    return (3, 4) if r < 5 else (3, 5) if r < 7 else (5, 8) if r < 10 else (7, 11) if r < 12 else (9, 14)


def _phone(f, x, y, view, q):
    """A lit phone in a hand at pixel x, y."""
    r = f.r
    f.lamp = (x, y - max(2, r // 2))
    w, h = _phone_size(r)
    x0, y0 = x - w // 2, y - h + max(1, r // 4)
    K = f.m((58, 54, 78) if view != 'front' else (112, 110, 142), 'flat')
    f.px(x0, y0, w, h, K, 1)
    if view == 'front':
        f.px(x0 + (1 if w > 3 else 0), y0 + (1 if h > 5 else 0), 2 if r >= 10 else 1, 2 if r >= 10 else 1, f.m((255, 250, 226), 'emit'), 1)
        return
    A, C, E = f.m((150, 140, 250), 'emit'), f.m((250, 250, 255), 'emit'), f.m((120, 226, 244), 'emit')
    b = 0 if r < 5 else 1
    iw, ih = w - 2 * b, h - 2 * b
    f.px(x0 + b, y0 + b, iw, ih, E, 1)
    f.px(x0 + b, y0 + b, iw, max(1, round(ih * .42)), A, 1)
    f.px(x0 + b, y0 + b + round(ih * .42), iw, max(1, round(ih * .2)), C, 1)
    if r >= 10:
        f.px(x0 + b + 1, y0 + b + 1, 1, 1, C, 1)
        f.px(x0 + b + iw - 2, y0 + b + ih - 2, 1, 1, C, 1)


def _body(f, lk, view, pose, lift, length, legs, bx, seed, phase):
    f.at(bx, 0)
    f.seed = seed
    U, V, r, p, put = f.U, f.V, f.r, f.p, f.put
    au = np.abs(U)
    B, F, S = view == 'back', view == 'front', view == 'side'
    kind = lk['top']
    c, c2 = lk['top_c'], lk['top2_c']
    C, C2 = f.m(c), f.m(c2)
    CD = f.m(_sat(c, .60))
    SK = f.m(lk['skin'], 'skin')
    one = .55 * p
    fine = r >= 6
    bw = lk['bw'] if not S else lk['bw'] * .80
    sleeve = SLEEVE[kind]
    thick = 1.22 if kind in ('puffer',) else 1.12 if kind in ('coat', 'raincoat', 'robe', 'onesie', 'poncho', 'cape') else 1.0
    SL = C
    cuff = None
    if kind in ('varsity',):
        SL = f.m(CREAM if sum(abs(c[i] - CREAM[i]) for i in range(3)) > 160 else INK)
    if kind in ('waistcoat', 'vestw'):
        SL = f.m(WHITE if kind == 'waistcoat' else c2)
    if kind == 'uniform':
        cuff = f.m(GOLD)
    if kind in ('suit', 'tails'):
        cuff = f.m(WHITE)
    if kind == 'cyber':
        cuff = f.m(lk['glow'], 'emit')
    limbs = _limbs(pose, view, bw, lift, seed)
    # the torso: a neck, sloping shoulders, sides
    a = au / bw
    slope = .34 if kind not in ('puffer', 'suit', 'tails', 'uniform', 'cyber') else .18
    top = 1.04 + slope * a + (1.06 - slope) * a ** 4
    if kind in ('puffer', 'hoodie', 'coat', 'raincoat'):
        top = top - .05
    tuck = .42 if kind not in ('poncho', 'cape') else 0
    wide = np.where(U < 0, bw - (tuck if limbs.get(-1) and not limbs[-1][3] and not S else 0), bw - (tuck if limbs.get(1) and not limbs[1][3] and not S else 0))
    side = wide - .04 * np.maximum(0, V - 2.2)
    if kind in ('poncho', 'cape', 'shawl'):
        side = wide + .16 * np.maximum(0, V - 1.9)
    if kind == 'puffer' and r >= 5:
        side = side + .06 * np.abs(np.sin((V - 1.35) * math.pi / .78))
    hip = 4.35 if legs else length + 1
    T = (V >= top) & (au <= side + .2 * p) & (V <= hip)
    d = V - top
    # trunk and hanging arms, each round for itself
    ac = bw - .31
    onarm = ((U * -1 > bw - .62) if limbs.get(-1) is None else U > 99) | ((U > bw - .62) if limbs.get(1) is None else U > 99)
    onarm = onarm & (V > 1.9) if not S and kind not in ('poncho', 'cape', 'shawl') else onarm & False
    t = np.minimum(1, au / (bw - .55))
    if B:
        lit = .36 * np.exp(-np.maximum(d, 0) / .42) + .16 * U / bw * f.L[0]
        fall = 1 / (1 + np.exp(-(V - 2.80 + .85 * t ** 2) * 5))
        sh = .60 + lit - .34 * fall - .08 * t ** 4
        sa = .58 + lit - .34 / (1 + np.exp(-(V - 3.5) * 5)) - .24 * np.clip((ac - .02 - au) / .30, 0, 1) + .10 * np.sign(U) * f.L[0]
    else:
        lit = .16 * np.exp(-np.maximum(d, 0) / .3) + .22 * U / bw * f.L[0]
        sh = .84 + lit - .28 / (1 + np.exp(-(V - 2.05 + .5 * t ** 2) * 7)) - .12 * t ** 4
        sa = .60 + .30 * np.exp(-np.maximum(d, 0) / .42) + lit * .3 - .12 / (1 + np.exp(-(V - 3.4) * 5)) - .26 * np.clip((ac - .02 - au) / .30, 0, 1) + .10 * np.sign(U) * f.L[0]
    sh = np.where(onarm, sa, sh)
    bare = kind in ('vest', 'gown', 'dress', 'stole', 'bare')
    nk = (au < .44 + .1 * p) & (V > .5) & (V < 1.45)
    if S:
        nk = (np.abs(U + .05 - .0) < .44 + .1 * p) & (V > .5) & (V < 1.45)

    # legs first, they are behind
    if legs:
        LG = f.m(lk['legs_c'])
        SHOE = f.m(_pick([(60, 52, 66), WHITE, (120, 78, 54), (180, 60, 60)], seed, 60))
        skirt = kind in ('gown', 'dress', 'shawl', 'victorian', 'stole')
        if pose == 'sit':
            pass
        elif skirt:
            m = (V > 4.0) & (V < 7.3) & (au < bw - .55 + .30 * (V - 4.0))
            put(m, C, _locks(f, .66 - .13 * (V - 4), 3, .10))
            for q in (-1, 1):
                m, s = f.el(q * .45, 7.4, .36, .20)
                put(m, SHOE, s)
        else:
            for q in (-1, 1):
                w = .50
                m, s, k = f.cap((q * .55, 4.3), (q * (.62 + .1 * _h(seed, 61)), 7.0), w, .36)
                put(m, LG, s - .16)
                m, s = f.el(q * .72, 7.35, .46, .26)
                put(m, SHOE, s)
            f.dim((au < one) & (V > 4.6) & (V < 7.2) & (f.gm > 0), 2)
        f.flush()
        f.at(bx, 0)

    hands = []

    def arm(q, e, h, shape, over=False):
        sx = (bw - .42) * q if not S else (.05 if q > 0 else .45)
        st = (sx, 1.62)
        if S and pose in ('arms', 'wave', 'sign') and q > 0:
            st = (-.35, 1.62)
        if over and not S:
            st = ((bw - .36) * q, 1.98)
        _sleeved(f, (st, e, h), None, thick * (.90 if over else 1), SL if not bare else C, SK, sleeve, cuff if shape != 'none' else None)
        hands.append((q, h, shape))

    def hand(q, h, shape):
        x, y = round(h[0] * r), round(h[1] * r)
        if shape == 'open':
            f.stamp(_hand(_OPEN, r), x, y, SK, q < 0)
        elif shape in ('fist', 'phone', 'point'):
            f.stamp(_hand(_FIST, r), x, y + max(0, r // 5), SK, q < 0)
        elif shape == 'flat':
            m, s = f.el(h[0], h[1], .36, .34)
            put(m, SK, s + .1)
            if r >= 8:
                for i in range(3):
                    f.dim(m & (np.abs(U - h[0] - (i - 1) * .22) < one) & (V < h[1] - .02 if pose != 'sit' else V > h[1]))

    for q, L in limbs.items():
        if not L[3] and not (F and pose != 'clap' and False):
            arm(q, L[0], L[1], L[2])
    if B or True:
        for q, h, shape in hands:
            hand(q, h, shape)
            if shape == 'point':
                e = limbs[q][0]
                vx, vy = h[0] - e[0], h[1] - e[1]
                n = math.hypot(vx, vy)
                m, s, k = f.cap((h[0] + vx / n * .1, h[1] + vy / n * .1), (h[0] + vx / n * .85, h[1] + vy / n * .85), .10, .08)
                put(m, SK, 2)

    # skin of the neck, then the cloth
    put(nk, SK, .40 + 0 * U if B else np.where(V < 1.08, .2, .62) + 0 * U)
    if bare:
        put(T, SK, sh)
        if kind in ('vest', 'dress'):
            cut = 1.70 if B else 1.78
            cloth = T & (au < bw - .50) & ((V > cut - .55 * np.minimum(1, au / .85) ** 3) | (np.abs(au - .78) < .20 + .2 * p))
            if S:
                cloth = T & (V > 1.55)
            put(cloth, C, sh)
        elif kind in ('gown', 'stole'):
            cut = (2.05 + .55 * (1 - np.minimum(1, au / .9))) if B else (2.02 - .16 * np.cos((au - .5) * 4.4))
            cloth = T & (au < bw - .48) & (V > cut)
            strap = T & (np.abs(au - .62 - .10 * (V - 1.4)) < .05 + .3 * p) & (V < 2.2)
            put(cloth | strap, C, sh + (.10 if not S else .0))
            if fine:
                f.dim(cloth & (np.abs(U) < one))
        elif kind == 'bare':
            if B and r >= 6:
                f.dim(T & (np.abs(U) < one) & (V > 1.7) & (V < 4))
                f.dim(T & (np.abs(np.abs(U) - .62 + .2 * (V - 2.2)) < one) & (V > 1.9) & (V < 2.6))
            if F and r >= 6:
                f.dim(T & (np.abs(U) < one) & (V > 1.9) & (V < 3))
                f.dim(T & (np.abs(V - 2.45 - .1 * np.cos(U * 4)) < one) & (au < .95) & (au > .1))
        cl = T & (f.gm == C)
    else:
        put(T, C, sh)
        cl = T
    if SL != C and not bare:                    # hanging sleeves of another cloth
        for q in (-1, 1):
            if limbs.get(q) is None and not S:
                f.tint(T & (U * q > bw - .62 + .10 * np.maximum(0, 1.9 - V)), SL)

    # patterns
    pat = lk['pat']
    if kind == 'check' or pat == 'check':
        n = max(2, round(r * .36))
        gx = np.floor((f.X - f.o[0] + 90 * n + n // 2) / n) % 2 == 0
        gy = np.floor((f.Y + 90 * n) / n) % 2 == 0
        if r >= 5:
            f.dim(cl & gx & gy, 1)
            if r >= 8:
                l = ((f.X - f.o[0] + 90 * n) % (2 * n) == 0) | ((f.Y + 90 * n) % (2 * n) == 0)
                f.tint(cl & l, f.m(CREAM if sum(c) < 520 else INK))
        else:
            f.dim(cl & ((f.X + f.Y) % 4 == 0))
    elif pat == 'hstripe':
        n = max(1, round(r * .26))
        f.tint(cl & (np.floor((f.Y - round(1.5 * r) + 60 * n) / n) % 2 == 0), C2)
    elif pat == 'vstripe':
        n = max(2, round(r * .34))
        f.tint(cl & ((np.abs(f.X - f.o[0]) + n // 2) % n < max(1, r // 9)), C2)
    elif pat == 'dots':
        n = max(3, round(r * .46))
        x, y = f.X - f.o[0] + 90 * n, f.Y + 90 * n
        row = np.floor(y / n) % 2
        w = 1 if r < 9 else 2
        f.tint(cl & ((x + row * (n // 2 + n % 2)) % n < w) & (y % n < w), C2)
    elif pat in ('print', 'sun', 'palm', 'slash') and not S:
        if pat == 'print' and r >= 5:
            m, s = f.el(0, 2.55, .72, .60)
            f.tint(m & cl, C2)
            if r >= 8:
                m, s = f.el(-.16, 2.45, .24, .24)
                f.tint(m & cl, C)
                m, s = f.el(.30, 2.75, .20, .16)
                f.tint(m & cl, C)
        elif pat == 'sun':
            d2 = np.hypot(U, V - 3.0)
            if r >= 5:
                n = .30
                f.tint(cl & (d2 < 1.25) & (V < 3.0) & (np.floor(d2 / n) % 2 == 0), C2)
                f.tint(cl & (V > 3.0) & (V < 3.0 + .16) & (au < 1.25), C2)
        elif pat == 'slash':
            z = U * .8 + V
            f.tint(cl & (np.abs(z - 2.5) < .20 + .2 * p), C2)
            f.tint(cl & (np.abs(z - 3.05) < .10 + .3 * p), f.m(_pick(GLOW, seed, 64)))
        elif pat == 'palm':
            for i in range(7):
                a0, b0 = (_h(seed, 70 + i) * 2 - 1) * (bw - .3), 1.7 + i * .42
                m, s = f.el(a0, b0, .24, .16)
                f.tint(m & cl, C2)
                if r >= 8:
                    m, s = f.el(a0 + .05, b0 - .02, .08, .07)
                    f.tint(m & cl, f.m(GOLD))

    # the lines between arms and trunk
    if r >= 5 and not S and kind not in ('poncho', 'cape', 'shawl', 'puffer') or (kind == 'puffer' and r >= 5):
        for q in (-1, 1):
            if limbs.get(q) is None:
                ln = T & (np.abs(U * q - (bw - .60 + .05 * (V - 2.4))) < one) & (V > 2.25)
                f.dim(ln, 1 if r < 8 else 2)
                if sleeve == 'short':
                    f.put(T & (U * q > bw - .60) & (V > 3.0), SK, sh)
                    f.dim(ln)
                if sleeve == 'roll':
                    f.put(T & (U * q > bw - .60) & (V > 3.3), SK, sh)

    # collars, seams and all that tells the clothes apart
    neckline = T & (d < .22) & (au < .72)
    if kind in ('tee', 'jersey', 'sweater', 'onesie'):
        if not B:
            m, s = f.el(0, 1.06, .46, .26)
            put(m & (V > .9), SK, 1)
            ring = f.el(0, 1.06, .60, .40)[0] & ~m & T
            put(ring, C2 if kind == 'jersey' else C, 1 if kind != 'sweater' else 2)
        else:
            put(T & (d < .14 + .2 * p) & (au < .66), C2 if kind == 'jersey' else C, 1 if kind != 'sweater' else 2)
        if kind == 'jersey' and not S:
            C2 = f.m(CREAM if sum(c) < 470 else (70, 58, 84))
            for q in (-1, 1):
                f.tint(T & (np.abs(U * q - (bw - .42)) < .09 + .2 * p) & (V < 2.6), C2)
            if r >= 7:
                n1, n2 = _pick('123457890', seed, 65), _pick('0123457', seed, 66)
                num = [_NUM[n1]] + ([_NUM[n2]] if _h(seed, 67) < .5 else [])
                z = 1 if r < 10 else 2
                w = sum(len(g[0]) for g in num) + len(num) - 1
                x0, y0 = -(w * z) // 2 + 1, round(2.0 * r)
                for g in num:
                    for jj, line in enumerate(g):
                        for ii, ch in enumerate(line):
                            if ch == '#':
                                gx, gy = x0 + ii * z + f.o[0] + f.x0, y0 + jj * z + f.y0
                                q2 = f.gm[gy:gy + z, gx:gx + z]
                                q2[q2 > 0] = C2
                                f.gt[gy:gy + z, gx:gx + z] = 2 if jj < 2 else 1
                    x0 += (len(g[0]) + 1) * z
        if kind == 'sweater' and r >= 5:
            f.tint(T & (np.abs(V - 2.35 - .10 * np.abs((U * 2.2) % 1 - .5) * 2) < .10 + .2 * p), C2)
            f.tint(T & (np.abs(V - 2.75) < .05 + .3 * p), C2)
    elif kind in ('hoodie',):
        if lk['hat'] != 'hoodie':
            if B:
                m, s = f.el(0, 1.30, .98, .62)
                m &= V > .92
                put(m & T | m & (V > 1.0), C, .92 - .55 * (V - 1.0))
                put(m & ~f.el(0, 1.22, .98, .56)[0], C, 0)
                i, s = f.el(0, 1.08, .62, .28)
                put(i & (V > .95), CD, 0)
            else:
                m = f.el(0, 1.16, .88, .46)[0] & (V > .7)
                i = f.el(0, 1.04, .52, .36)[0]
                put(m & ~i, C, .85 - .5 * (V - 1.0))
                put(i & (V > .85), SK, 1)
        if F and fine:
            for q in (-1, 1):
                put((np.abs(U - q * .28) < one) & (V > 1.55) & (V < 2.3), f.m(CREAM), 1)
            f.dim(T & (np.abs(V - 3.35) < one) & (au < .9))
    elif kind in ('shirt', 'check', 'denim', 'yoke', 'bigcollar', 'fringe', 'braces', 'pyjama'):
        big = kind == 'bigcollar'
        CC = f.m({'yoke': c2, 'pyjama': c2, 'bigcollar': _sat(c, 1.22), 'braces': WHITE}.get(kind, _sat(c, 1.12)))
        if kind == 'yoke':
            f.tint(T & (V < 1.95 + .28 * np.abs(((U + .001) / .8) % 1 - .5) * 2) & (au < bw - .1), CC)
        if B:
            put((V > .92) & (V < 1.24 + (.18 * au if big else 0)) & (au < (.66 if not big else .98)) & (T | nk), CC, .82 - 1.0 * (V - .95))
            put((np.abs(V - 1.24 - (.18 * au if big else 0) - .5 * p) < one) & (au < (.62 if not big else .94)) & T, C, 0)
            if fine and kind not in ('yoke',):
                f.dim(T & (np.abs(V - 1.86 - .06 * np.cos(U * 2)) < one) & (au < bw - .62), 1)
            if kind == 'denim' and r >= 8:
                for q in (-1, 1):
                    f.dim(T & (np.abs(U * q - .62 + .08 * (V - 2)) < one) & (V > 1.9), 1)
        else:
            m = (V > .92) & (V < 1.75) & (au < .30 * (1.80 - V) / .8 + .06)
            put(m, SK, .6)
            w = .26 if not big else .52
            z = (V > .95) & (V < 1.72 + (.25 if big else 0)) & (np.abs(au - .26 - .10 - .12 * (V - .95)) < w * (1 - .45 * (V - .95)))
            put(z & ~m & (T | nk), CC, 2 if r < 8 else np.where(V < 1.6, .85, .6) + 0 * U)
            if r >= 5:
                f.dim(T & (np.abs(U) < one) & (V > 1.75), 1)
                if r >= 9:
                    put(T & (np.abs(U - 1.0 * p) < one) & (np.mod(f.Y, max(3, r // 3)) == 0) & (V > 1.9), CC, 2)
        if kind == 'fringe':
            if r >= 5:
                y = 2.25 - .25 * au
                fr = T & (V > y) & (V < y + .62) & (f.X % 2 == 0)
                f.dim(fr, 1)
                f.dim(T & (np.abs(V - y) < one), 2)
                f.brt(fr & False)
        if kind == 'braces' or kind == 'waistcoat':
            BR = f.m(lk.get('team') or _pick([(150, 60, 56), (112, 78, 56), INK], seed, 68))
            f.tint(T & (V > 0) & True & (au < 9), f.m(WHITE) if lk['top_c'] != lk.get('team') else C)
            if B:
                ln = np.where(V < 2.7, np.abs(au - .72 * (2.7 - V) / 1.45), np.abs(au)) < .10 + .25 * p
            else:
                ln = np.abs(au - .72) < .10 + .25 * p
            put(T & ln & (V > 1.1), BR, 1)
    elif kind in ('waistcoat', 'vestw'):
        v = au < bw - .56
        W1 = SL
        f.tint(T & ~v, W1)
        put((V > .92) & (V < 1.20) & (au < .60) & (T | nk), W1, 2)
        if F:
            m = (V > 1.0) & (V < 2.3) & (au < .50 * (2.35 - V) / 1.3)
            put(m, W1, 2)
            put(m & (au < .12 + .2 * p) & (V > 1.15), f.m(lk.get('bow_c') or (150, 52, 60)), 1)
            if r >= 7:
                put(T & (np.abs(U) < one) & (V > 2.4), C, 0)
        if B and fine:
            f.dim(T & (np.abs(U) < one) & (V > 1.5))
            put(T & (np.abs(V - 3.0) < .07 + .2 * p) & (au < .5), C, 0)
    elif kind in ('jacket', 'varsity', 'windbreaker'):
        RB = f.m(c2 if kind != 'jacket' else _sat(c, .62))
        if B:
            put((V > .90) & (V < 1.24) & (au < .72) & (T | nk), RB, .85 - 1.2 * (V - .95))
            if kind == 'windbreaker':
                z = V - .42 * au
                f.tint(T & (z > 1.55) & (z < 2.05), RB)
                f.tint(T & (z > 2.05) & (z < 2.05 + .16 + .2 * p), f.m(_pick(GLOW, seed, 64)))
            elif kind == 'varsity' and r >= 6:
                m = f.el(0, 2.55, .60, .56)[0] & ~f.el(0, 2.55, .26, .20)[0] & ~((U > .1) & (np.abs(V - 2.55) < .2))
                f.tint(m & T, f.m(CREAM))
            elif fine:
                f.dim(T & (np.abs(V - 1.80) < one) & (au < bw - .62))
        else:
            IN = f.m(WHITE if sum(c) < 560 else INK)
            m = T & (au < .34 + .04 * (V - 1)) & (V > 1.0)
            put(m, IN, np.where(V < 1.9, .85, .55) + 0 * U)
            put((V > .9) & (V < 1.34) & (au < .30), SK, 1)
            put(T & (np.abs(au - .40 - .04 * (V - 1)) < .10 + .2 * p), RB if kind != 'jacket' else C, 0 if kind == 'jacket' else 1)
            if kind == 'windbreaker':
                z = V - .42 * au
                f.tint(T & ~m & (z > 1.55) & (z < 2.05), RB)
    elif kind in ('puffer',):
        n = .74
        ph = (V - 1.30 - np.where(onarm, -.30 + .2 * ((au - ac) / .32) ** 2, .22 * (1 - t * t))) % n
        if r >= 4:
            f.brt(T & (ph < .26) & (V > 1.6) & (V < 4.0) & (np.where(onarm, np.abs(au - ac) < .16, t < .80)) & (r >= 6))
            f.dim(T & (ph > n - max(.12, 1.02 * p)) & (V > 1.5), 1 if r < 6 else 2)
        put((V > .72) & (V < 1.24) & (au < .84) & ((V > .85) | (au < .8)), C, .95 - .9 * (V - .75))
        put((np.abs(V - 1.26) < one) & (au < .80), C, 0)
        if F:
            m = (au < .34) & (V > .74) & (V < 1.1)
            put(m, SK, 0)
            f.dim(T & (np.abs(U) < one) & (V > 1.1), 2)
    elif kind in ('coat', 'raincoat', 'robe', 'suit', 'tails', 'cape'):
        fur = lk.get('fur')
        CC = f.m((196, 168, 140) if fur else {'robe': _sat(c, 1.25), 'suit': _sat(c, 1.18), 'tails': _sat(c, 1.18), 'cape': _sat(c, .7)}.get(kind, _sat(c, .74)))
        if kind == 'cape' and fine:
            z = np.abs(V - 2.55 - .12 * np.cos(U * 1.6)) < one
            f.dim(T & z, 2)
        if B:
            if fur:
                m, s = _bumpy(f, 0, 1.16, 1.02, .48, 13, .12)
                put(m & (V > .78), CC, s + .05)
            elif kind in ('suit', 'tails'):
                put((V > .90) & (V < 1.28) & (au < .60), f.m(WHITE), 2)
                put((V >= 1.26) & (V < 1.52) & (au < .84) & T, CC, 1.10 - 1.2 * (V - 1.06))
            else:
                put((V > .84) & (V < 1.30) & (au < .82 - .12 * (V - .8)) & (T | nk | (V > .9)), CC, .9 - 1.1 * (V - .9))
                put((np.abs(V - 1.32) < one) & (au < .74) & T, C, 0)
            if fine:
                f.dim(T & (np.abs(U) < one) & (V > 2.2) & (V < 3.4), 1)
                f.dim(T & (np.abs(U) < one) & (V > 3.9), 2)
            if kind in ('robe', 'coat') and r >= 5:
                bl = T & (np.abs(V - 3.55) < .13 + .2 * p) & (au < bw - .60)
                put(bl, CC if kind == 'robe' else CD, .5)
        else:
            iw = {'robe': (.44, 2.6), 'suit': (.52, 2.75), 'tails': (.60, 2.75), 'coat': (.40, 1.9)}.get(kind, (.32, 1.6))
            m = (V > .95) & (V < iw[1]) & (au < iw[0] * (iw[1] - V) / (iw[1] - 1.1) + .05)
            put(m & (T | nk), f.m(WHITE) if kind in ('suit', 'tails') else SK if kind == 'robe' else C2, np.where(V < 1.9, .85, .6) + 0 * U)
            put((V > .9) & (V < 1.16) & (au < .30), SK, 1)
            z = (V > 1.0) & (V < iw[1] + .1) & (np.abs(au - iw[0] * (iw[1] - V) / (iw[1] - 1.1) - .16) < .15 + .1 * p)
            put(z & T, CC, 2 if r < 8 else np.where(V < 1.9, .85, .6) + 0 * U)
            if fur:
                m2, s = _bumpy(f, 0, 1.30, 1.05, .60, 13, .12)
                put(m2 & (V > .9) & ~((au < .36) & (V < 1.45)), CC, s)
            if lk.get('bow') or kind == 'tails':
                BC = f.m(lk.get('bow_c') or INK)
                w = max(1, round(.26 * r))
                y = round(1.24 * r)
                f.px(-w, y, 2 * w + 1, 1 if r < 6 else 2, BC, 1)
                if r >= 8:
                    f.px(-w, y - 1, 1, 4, BC, 1)
                    f.px(w, y - 1, 1, 4, BC, 1)
                    f.px(0, y, 1, 2, BC, 0)
            elif kind == 'suit' and r >= 4:
                put((au < .10 + .3 * p) & (V > 1.2) & (V < 2.5), f.m(lk.get('bow_c') or (150, 52, 60)), 1)
            if kind in ('coat', 'raincoat') and r >= 5:
                f.dim(T & (np.abs(U - .1) < one) & (V > iw[1]), 2)
                if r >= 7:
                    for v0 in (2.2, 2.8, 3.4):
                        put(T & (np.abs(au - .30) < .09) & (np.abs(V - v0) < .09), f.m(BRASS), 2)
            if kind == 'robe' and r >= 5:
                put(T & (np.abs(V - 3.4) < .14 + .2 * p) & (au < bw - .60), CC, 1)
        if kind == 'raincoat' and r >= 6:            # wet shine
            for q in (-1, 1):
                f.gt[T & (np.abs(d - .30) < one) & (np.abs(U * q - bw * .66) < .30)] = 2
    elif kind == 'poncho':
        n = 1.9
        z = V - (.30 * (1 - a) if not S else 0)
        if lk['outfit'] == 'western':
            for v0, w, cc in ((2.3, .13, C2), (2.7, .08, f.m(CREAM)), (3.2, .13, C2)):
                f.tint(T & (np.abs(V + .22 * au - v0 - .25) < w + .2 * p), cc)
        else:
            for a0 in (-.8, .8):
                f.dim(T & (np.abs(U - a0 * (1 + .25 * (V - 2))) < one) & (V > 1.9) & (r >= 6))
        put((V > .90) & (V < 1.2) & (au < .66) & (T | nk), CD, 1)
    elif kind in ('shawl', 'stole'):
        SC = C2 if kind == 'shawl' else f.m((226, 206, 190))
        if B:
            m = (V > top - .04) & (V < 3.35 - 1.15 * au) & (au < bw + .1)
        else:
            m = T & (V < 3.0) & (au > .28 + .36 * np.maximum(0, 2.2 - V) * .3) & (V < 3.4 - .5 * au)
        put(m, SC, sh + .08)
        ed = m & ~_sh(m, 0, -1)
        put(ed, SC, 2)
        if fine:
            put(_sh(ed, 0, 1) & (f.X % 2 == 0) & T, SC, 1)
            f.dim(m & (np.abs(V - 2.0 + .6 * au) < one) & B)
        if F:
            put((V > .9) & (V < 1.4) & (au < .28), f.m(WHITE) if kind == 'shawl' else SK, 1)
    elif kind == 'victorian':
        for q in (-1, 1):                               # puffed shoulders
            if limbs.get(q) is None and not S:
                m, s = f.el(q * (bw - .28), 1.86, .52, .62)
                put(m, C, s)
        put((V > .72) & (V < 1.18) & (au < .54), f.m(CREAM), .9 - 1.0 * (V - .8))
        if r >= 5:
            f.dim(T & (np.abs(U) < one) & (V > 1.3), 2)
            for q in (-1, 1):
                f.dim(T & (np.abs(U * q - .56 + .16 * (V - 1.6)) < one) & (V > 1.5) & (r >= 8), 1)
        if F and r >= 6:
            m, s = f.el(0, 1.34, .16, .14)
            put(m, f.m(GOLD), 2)
    elif kind == 'cyber':
        G = f.m(lk['glow'], 'emit')
        put((V > .78) & (V < 1.20) & (au < .74), CD, .9 - .9 * (V - .8))
        put((np.abs(V - 1.00 - .04 * au) < .05 + .32 * p) & (au < .76), G, 1)
        if not S:
            z = np.abs(V - 2.05 + .55 * au * (1 if B else -1) * -1 - (0 if B else .55))
            f.tint(T & (V < 1.72 + .25 * a) & (au > .8), CD)
            if B:
                put(T & (np.abs(au - .0) < .3 * p + .04) & (V > 1.55) & (V < 3.4), G, 1)
                if r >= 6:
                    put(T & (np.abs(V - 1.86 - .35 * au) < .36 * p + .03) & (au > .15) & (au < .95), G, 1)
            else:
                put(T & (np.abs(V - 1.62 - .5 * (au)) < .3 * p + .04) & (au > .3) & (au < bw - .55), G, 1)
                f.dim(T & (np.abs(U) < one) & (V > 1.3), 2)
    elif kind == 'uniform':
        WB, G = f.m(WHITE), f.m(GOLD)
        put((V > .80) & (V < 1.20) & (au < .62), G if not F else C, .9 - 1.0 * (V - .85))
        if F:
            put((np.abs(V - 1.20) < .06 + .25 * p) & (au < .62), G, 1)
        if S:
            put(T & (np.abs(U + .5 - .55 * (V - 1.4)) < .16 + .2 * p), WB, np.where(V < 2.4, .8, .55) + 0 * U)
        else:
            for q in (-1, 1):
                z = np.abs(U * q - .92 + .72 * (V - 1.25))
                put(T & (z < .17 + .15 * p) & (au < bw - .5 if limbs.get(q) is None else T), WB, np.where(V < 2.2, .85, .55) + 0 * U)
            m, s = f.el(0, 2.52, .24, .24)
            if fine:
                put(m, G, s + .15)
        if not S:
            for q in (-1, 1):                          # the epaulettes
                if limbs.get(q) is None or True:
                    m, s = f.el(q * (bw - .34), 1.42, .44, .20)
                    put(m & (V > 1.1), G, s + .1)
                    if r >= 6:
                        put((np.abs(U * q - (bw - .20)) < .30) & (V > 1.5) & (V < 1.85) & (f.X % 2 == 0), G, 1)
        if F and r >= 7:
            for v0 in (1.55, 3.05, 3.45):
                put((np.abs(U) < .09) & (np.abs(V - v0) < .09) & T, G, 2)
    if lk.get('jewel') and r >= 5 and kind in ('gown', 'stole'):
        z = np.abs(V - 1.32 - (.12 * (1 - (au / .6) ** 2) if F else 0)) < .4 * p + .02
        put(z & (au < .55) & T, f.m((250, 236, 214)), 2)

    f.flush(fade=True)

    if pose == 'sit':                                 # the lap comes toward us
        f.at(bx, 0)
        K = C if skirt else LG
        for q in ((-1, 1) if S else ()):
            x = 1.45 + .14 * q
            m, s, k = f.cap((x, 4.3), (x - .1, 6.5), .42, .30)
            put(m, K if not skirt else SK, s - .10 * (q < 0))
            m, s = f.el(x + .12, 6.80, .50, .25)
            put(m, SHOE, s)
            m, s, k = f.cap((-.2, 4.12), (x, 4.16), .56, .46)
            put(m, K, s - .10 * (q < 0))
            f.flush(rim=q > 0)
        for q in ((-1, 1) if not S else ()):
            m, s, k = f.cap((q * .84, 4.6), (q * .80, 6.5), .44, .32)
            put(m, K if not skirt else SK, s - .22)
            m, s = f.el(q * .88, 6.80, .44, .27)
            put(m, SHOE, s)
        if skirt and not S:
            m = (V > 3.7) & (V < 5.6) & (au < 1.42 - .1 * np.maximum(0, 4.1 - V) ** 2)
            put(m, K, _locks(f, .62 - .12 * (V - 4), 3, .08))
        f.flush(rim=False)
        for q in ((-1, 1) if not S else ()):
            m, s = f.el(q * .80, 4.22, .66, .56)
            put(m, K, s - .02)
            f.flush(rim=False)

    if lk.get('scarf'):
        SC = f.m(lk['scarf_c'])
        S2 = f.m(CREAM if sum(abs(lk['scarf_c'][i] - CREAM[i]) for i in range(3)) > 150 else _sat(lk['scarf_c'], .5))
        n = max(2, round(.34 * r))
        q = 1 if _h(seed, 56) < .5 else -1
        u0 = q * (.45 if not S else -.4)
        if S:
            u0 = .55
        m = (np.abs(U - u0 - .06 * q * (V - 1.2)) < .30 + .1 * p) & (V > 1.1) & (V < 2.95)
        put(m, SC, np.where(V < 2.2, .85, .58) + 0 * U)
        f.tint(m & (np.floor((f.Y - round(1.3 * r) + 90 * n) / n) % 3 == 2), S2)
        if r >= 5:
            put(m & (V > 2.95 - 1.3 * p) & (f.X % 2 == 0), S2, 1)
        f.flush()
        f.at(bx, 0)
        m, s = f.el(0, 1.10, 1.10 if not S else .90, .42)
        m &= V > .66
        put(m, SC, s + .06)
        if r >= 5:
            f.dim(m & (np.abs(V - 1.16 - .12 * np.cos(U * 2.0)) < one), 1)
        f.flush()
    f.at(bx, 0)
    f.over_arms = [(q, L) for q, L in limbs.items() if L[3]]
    f.hands = hands

    def late():
        """What is drawn after the head."""
        for q, L in f.over_arms:
            hands.clear()
            f.at(bx, 0)
            arm(q, L[0], L[1], L[2], True)
            for q2, h, shape in hands:
                hand(q2, h, shape)
                if shape == 'point':
                    m, s, k = f.cap((h[0] + .15, h[1] - .1), (h[0] + .85, h[1] - .32), .10, .08)
                    put(m, SK, 2)
            f.flush()
        if pose == 'phone' and lift > .6:
            for q, L in limbs.items():
                f.at(bx, 0)
                _phone(f, round(L[1][0] * r), round(L[1][1] * r) - max(1, r // 3), view, q)
                f.flush(shadow=False, rim=False)
                # fingers round it
                w = 1 if r < 7 else 2
                x, y = round(L[1][0] * r), round(L[1][1] * r)
                pw = _phone_size(r)[0]
                f.px(x - pw // 2 - (1 if r >= 7 else 0), y - max(1, r // 6), w, max(1, r // 5), SK, 2)
                f.px(x - pw // 2 + pw - (1 if r >= 7 else 1), y - max(1, r // 6), w, max(1, r // 5), SK, 1)
                f.flush(shadow=False, rim=False)
        if pose == 'wave' and lift > .6:
            _banner(f, lk, limbs, r, phase)
    return late


def _banner(f, lk, limbs, r, phase):
    """A scarf held overhead in both hands."""
    c = lk.get('team') or lk['scarf_c']
    C = f.m(c)
    C2 = f.m(CREAM if sum(abs(c[i] - CREAM[i]) for i in range(3)) > 150 else _sat(c, .5))
    a, b = sorted((limbs[-1][1], limbs[1][1]))
    x0, x1 = a[0] - .10, b[0] + .10
    U, V = f.U, f.V
    k = np.clip((U - x0) / (x1 - x0), 0, 1)
    mid = (a[1] + b[1]) / 2 - .10 + .42 * (1 - (2 * k - 1) ** 2) * (.5 + .5 * math.cos(phase * math.pi / 2)) - .10 * math.sin(phase * math.pi / 2) * np.sin(k * 6.3)
    m = (U >= x0) & (U <= x1) & (np.abs(V - mid) < .36 + .1 * f.p)
    s = .92 - .75 * (V - mid + .36) / .72 + .12 * np.sin(k * 12 + phase)
    f.put(m, C, s)
    n = max(3, round(.62 * f.r))
    f.tint(m & (np.floor((f.X + 90 * n + n // 2) / n) % 3 == 1), C2)
    for x, q in ((x0, -1), (x1, 1)):                  # hanging ends
        sw = .12 * math.sin(phase * math.pi / 2 + q)
        e = (np.abs(U - x - q * .16 - sw * (V - a[1])) < .27) & (V > a[1] - .35) & (V < a[1] + .95)
        f.put(e, C, .62 - .3 * (V - a[1]))
        f.tint(e & (np.abs(V - a[1] - .52) < .12 + .2 * f.p), C2)
        f.put(e & (V > a[1] + .95 - 1.2 * f.p) & (f.X % 2 == 0), C2, 1)
    f.flush(shadow=False)


# ------------------------------------------------------------------------------------------------ putting it together

LIGHT = {'rim': (255, 214, 150), 'rim_dir': None, 'amb': (.56, .50, .66), 'key': (.42, .36, .26)}
_SHAPES, _SPRITES = {}, {}


def _dir(d, view):
    if d is None:
        d = {'side_l': (.8, -.6), 'side_r': (-.8, -.6)}.get(view, (0, -1))
    a = round(math.atan2(d[1], d[0]) / (math.pi / 8)) % 16
    return a


def _shape(seed, view, r, outfit, team, pose, a16, over):
    key = (seed, view, r, outfit, team, pose, a16, over)
    got = _SHAPES.get(key)
    if got is not None:
        return got
    o = dict(over)
    ang = a16 * math.pi / 8
    ldir = (math.cos(ang), math.sin(ang))
    flip = view == 'side_r'
    if flip:
        ldir = (-ldir[0], ldir[1])
    v = 'side' if view in ('side_l', 'side_r') else view
    lk = _look(seed, outfit, team)
    lift = o.pop('lift', 1.0)
    legs = o.pop('legs', False)
    dx = o.pop('dx', 0)
    phase = o.pop('phase', 0)
    length = o.pop('body', 5.6 if v == 'back' else 4.6)
    mouth = o.pop('mouth', None)
    lk.update(o)
    if v == 'front' and pose == 'idle' and r >= 4 and _h(seed, 55) < .28 and lk['top'] not in ('poncho', 'cape'):
        pose = 'fold'
    if pose == 'sit' and v == 'back':
        pose = 'idle'
    if pose == 'sit':
        legs = True
    if mouth is None:
        cheer = pose in ('arms', 'one', 'shock', 'wave') or pose in ('clap', 'point') and _h(seed, 57) < .6
        mouth = 'open' if cheer or pose == 'idle' and _h(seed, 58) < .12 else 'shut'
    if legs:
        length = 8.0
    above, below, half = int(4.6 * r) + 3, int(round(length * r)), int(4.4 * r) + 2
    f = _Fig(r, v, ldir, above, below, half)
    f.seed, f.lk = seed, lk
    hy = 0
    hx = dx
    if pose == 'lean':
        hy = round(.28 * r)
        hx = dx if v != 'side' else dx + round(.45 * r)
    late = _body(f, lk, v, pose, lift, length, legs, 0, seed, phase)
    _head(f, lk, v, mouth, hx, hy)
    late()
    mat, tone = f.mat, f.tone
    if flip:
        mat, tone = mat[:, ::-1], tone[:, ::-1]
    ys, xs = np.nonzero(mat)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    got = (mat[y0:y1, x0:x1].copy(), tone[y0:y1, x0:x1].copy(), f.mats, (half - x0, above - y0),
           (f.lamp[0] * (-1 if flip else 1), f.lamp[1]) if f.lamp else None)
    if len(_SHAPES) > 6000:
        _SHAPES.clear()
    _SHAPES[key] = got
    return got


def _palette(mats, light):
    """Every material's five colours in this light."""
    amb, key, rim = (np.array(light[k], np.float32) for k in ('amb', 'key', 'rim'))
    out = np.zeros((len(mats), 5, 3), np.float32)
    for i, (c, kind) in enumerate(mats):
        c = np.array(c, np.float32)
        if kind == 'emit':
            out[i] = c
            continue
        if kind == 'flat':
            t = c * (amb + .45 * key)
            out[i, :3] = t
        else:
            a, b = (.40, .68) if kind != 'skin' else (.46, .72)
            out[i, 0] = c * a * np.array((.96, .90, 1.10), np.float32) * amb + np.array((9, 6, 16)) * amb
            out[i, 1] = c * b * (amb + .30 * key) + np.array((7, 5, 11)) * amb
            out[i, 2] = c * (amb + key) + np.array((6, 5, 8)) * amb
        out[i, 3] = rim * .84 + out[i, 2] * .34
        out[i, 4] = rim * .50 + out[i, 2] * .50
    return np.clip(out, 0, 255).astype(np.uint8)


def _full(light, view=None):
    if light is None:
        return LIGHT
    l = dict(LIGHT)
    l.update(light)
    return l


def person(seed, view='back', r=8, outfit='modern', team=None, pose='idle', light=None, **over):
    """One person: (rgba uint8 HxWx4, (ax, ay)), (ax, ay) the head's middle in the sprite."""
    r = max(2, int(round(r)))
    light = _full(light)
    team = tuple(int(v) for v in team[:3]) if team is not None else None
    mat, tone, mats, at, _ = _shape(int(seed), view, r, outfit, team, pose, _dir(light['rim_dir'], view),
                                    tuple(sorted(over.items())))
    out = np.empty(mat.shape + (4,), np.uint8)
    out[..., :3] = _palette(mats, light)[mat, tone]
    out[..., 3] = np.where(mat > 0, 255, 0)
    return out, at


def umbrella(r, colour=(200, 60, 60), light=None, lean=0.0, second=None):
    """An open umbrella over a head of radius r: (rgba, (ax, ay)), (ax, ay) where its holder's head's middle is.
    lean -1..1 tips it to a side; second: a colour for every other panel."""
    r = max(2, int(round(r)))
    light = _full(light)
    a16 = _dir(light['rim_dir'], 'back')
    key = ('umbrella', r, tuple(int(v) for v in colour), a16, round(lean, 1), second)
    got = _SHAPES.get(key)
    if got is None:
        ang = a16 * math.pi / 8
        f = _Fig(r, 'back', (math.cos(ang), math.sin(ang)), int(4.4 * r) + 4, 2 * r, int(3.6 * r) + 3)
        U, V, p = f.U, f.V, f.p
        C, C2 = f.m(colour), f.m(second or _sat(colour, .80))
        S = f.m((120, 116, 134))
        f.put((np.abs(U - 1.15) < .05 + .3 * p) & (V > -2.0) & (V < 1.6), S, 1)
        f.flush(shadow=False)
        v0, w, h = -1.55, 2.75, 1.55
        u, v = U - .20 - .3 * lean, V - v0 - .16 * lean * U
        k = np.sqrt(np.clip(1 - (v / h) ** 2, 1e-4, 1))
        a = np.arcsin(np.clip(u / (w * k), -1, 1)) / (math.pi / 2) * 3          # -3..3: six panels
        low = .26 * np.abs(np.cos(a * math.pi)) - .06 * np.abs(a) / 3
        m = (np.abs(u) <= w * k) & (v > -h) & (v < .02 + low)
        s = .95 - .52 * (v + h) / h + .16 * u / w * f.L[0]
        pan = np.floor(a + 3).astype(int)
        f.put(m, C, s)
        f.tint(m & (pan % 2 == 1), C2)
        if r >= 5:
            rib = np.abs(a - np.round(a)) * w * k * .52 * np.cos(a * math.pi / 6) < .5 * p
            f.dim(m & rib & (np.abs(a) < 2.6))
        f.put((v > .02 + low - 1.1 * p) & m, C, 0 if r >= 6 else 1)
        f.put((np.abs(u) < .5 * p + .02) & (v <= -h + p) & (v > -h - .30), S, 2)
        f.flush()
        ys, xs = np.nonzero(f.mat)
        y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
        got = (f.mat[y0:y1, x0:x1].copy(), f.tone[y0:y1, x0:x1].copy(), f.mats, (f.x0 - x0, f.y0 - y0), None)
        _SHAPES[key] = got
    mat, tone, mats, at, _ = got
    out = np.empty(mat.shape + (4,), np.uint8)
    out[..., :3] = _palette(mats, light)[mat, tone]
    out[..., 3] = np.where(mat > 0, 255, 0)
    return out, at


def sign_at(r):
    """Where a sign held in the pose 'sign' goes, from the head's middle: (half the space between the fists, the row of the
    sign's bottom edge). Draw the sign after the person; its lowest rows cover the fists' tops."""
    r = max(2, int(round(r)))
    return round(1.12 * r), round(-1.50 * r) - max(1, r // 4)


# ------------------------------------------------------------------------------------------------ the crowd

_KNOWN = {'x', 'y', 'r', 'seed', 'team', 'view', 'outfit', 'pose', 'light', 'dark', 'still', 'umbrella', 'energy'}
_GLOWS = {}


def _act(seed, b, energy, outfit, team, view, r):
    """What someone does at beat b: pose, lift, hop (pixels), sway (pixels), the banner's phase."""
    def h(k):
        return _h(seed, 100 + k)
    pose, lift, hop, sway, phase = 'idle', 1.0, 0, 0, 0
    if h(0) < .12 + .80 * energy:
        amp = max(1, round((1 if r < 6 else 2 if r < 11 else 3) * (.45 + .55 * energy)))
        u = (b / (1 if h(1) < .30 + .6 * energy else 2) + .10 * h(2)) % 1
        hop = round(amp * math.sin(math.pi * min(1, u * 1.7)))
    elif h(1) < .7:
        z = math.sin(math.pi * b / (1 if h(2) < .4 else 2) + 6.28 * h(3))
        sway = 1 if z > .5 else -1 if z < -.5 else 0
    cyc = 6 + 10 * h(4)
    q = b / cyc + h(5)
    n, u = int(math.floor(q)), q % 1
    if outfit in _PHONES and h(6) < .05 + .13 * energy:
        part, pose2 = .55 + .4 * energy, 'phone'
    else:
        part = min(.92, energy * (.20 + 1.0 * h(7)))
        x = _h(seed * 31 + n, 120)
        pose2 = 'arms' if x < .40 else 'one' if x < .68 else 'clap' if x < .86 else 'point' if x < .91 else 'wave'
        if pose2 == 'wave' and (team is None or outfit not in _SCARVES or outfit == 'formal'):
            pose2 = 'arms'
    if u < part:
        pose = pose2
        age, left = u * cyc, (part - u) * cyc
        if min(age, left) < .22:
            lift = .5
        if pose == 'clap':
            lift = 1.0 if (b * 2) % 1 < .5 else 0.0
        if pose == 'wave':
            phase = int(b * 2) % 4
            lift = 1.0
    return pose, lift, hop, sway, phase


def _ltup(light):
    return tuple(tuple(round(float(v), 3) for v in light[k]) for k in ('rim', 'amb', 'key'))


def _blit(img, rgb, mask, x0, y0):
    h, w = mask.shape[:2]
    H_, W_ = img.shape[:2]
    xa, ya, xb, yb = max(0, -x0), max(0, -y0), min(w, W_ - x0), min(h, H_ - y0)
    if xa < xb and ya < yb:
        np.copyto(img[y0 + ya:y0 + yb, x0 + xa:x0 + xb], rgb[ya:yb, xa:xb], where=mask[ya:yb, xa:xb], casting='unsafe')


def _shine(img, x, y, r, k):
    """The soft light of a phone on what is round it."""
    n = max(3, round(2.3 * r))
    g = _GLOWS.get((n, k))
    if g is None:
        yy, xx = np.mgrid[-n:n + 1, -n:n + 1]
        d = np.clip(1 - np.hypot(xx, yy) / n, 0, 1) ** 1.7
        d = np.floor(d * 7 + np.where((xx + yy) % 2 == 0, .3, .7)) / 7
        g = _GLOWS[(n, k)] = (d[..., None] * np.array((74, 84, 122)) * k).astype(np.int16)
    x0, y0 = x - n, y - n
    H_, W_ = img.shape[:2]
    xa, ya, xb, yb = max(0, -x0), max(0, -y0), min(2 * n + 1, W_ - x0), min(2 * n + 1, H_ - y0)
    if xa < xb and ya < yb:
        d = img[y0 + ya:y0 + yb, x0 + xa:x0 + xb]
        d[...] = np.minimum(d.astype(np.int16) + g[ya:yb, xa:xb], 255)


def _darkness(dark, x, y):
    if dark is None:
        return 1.0
    if callable(dark):
        k = dark(x, y)
    elif isinstance(dark, (tuple, list)):
        ya, ka, yb, kb = dark
        u = min(1.0, max(0.0, (y - ya) / (yb - ya)))
        k = ka + (kb - ka) * u
    else:
        k = dark
    return max(0, round(float(k) * 16)) / 16


def _sprite(seed, view, r, outfit, team, pose, light, k, over):
    a16 = _dir(light['rim_dir'], view)
    key = (seed, view, r, outfit, team, pose, a16, over, _ltup(light), k)
    got = _SPRITES.get(key)
    if got is None:
        mat, tone, mats, at, lamp = _shape(seed, view, r, outfit, team, pose, a16, over)
        l = light
        if k != 1:
            l = dict(light, amb=[v * k for v in light['amb']], key=[v * k for v in light['key']], rim=[v * k for v in light['rim']])
        if len(_SPRITES) > 8000:
            _SPRITES.clear()
        got = _SPRITES[key] = (_palette(mats, l)[mat, tone], (mat > 0)[..., None], at, lamp)
    return got


def crowd(img, spots, t, beat, energy=0.3, light=None, outfit='modern', view='back', dark=None, ring=None, glow=True):
    """Draws the people at `spots` into img (360x640x3, uint8 or float 0..255), far to near, moving to the beat."""
    b = t / beat
    base = _full(light)
    for s in sorted(spots, key=lambda q: q['y']):
        x, y, r = int(round(s['x'])), int(round(s['y'])), max(2, int(round(s['r'])))
        if x < -5 * r or x > img.shape[1] + 5 * r or y < -9 * r or y > img.shape[0] + 5 * r:
            continue
        seed, team = int(s.get('seed', 0)), s.get('team')
        team = tuple(int(v) for v in team[:3]) if team is not None else None
        o, v = s.get('outfit', outfit), s.get('view', view)
        l = base if s.get('light') is None else dict(base, **s['light'])
        if ring is not None and l['rim_dir'] is None:
            l = dict(l, rim_dir=(ring[0] - x, ring[1] - y))
        k = _darkness(s.get('dark', dark), x, y)
        pose, lift, hop, sway, phase = _act(seed, b, s.get('energy', energy), o, team, v, r)
        if s.get('pose') is not None:
            pose, lift = s['pose'], 1.0
            if pose == 'clap':
                lift = 1.0 if (b * 2) % 1 < .5 else 0.0
            phase = int(b * 2) % 4 if pose == 'wave' else 0
        if s.get('still') or pose == 'sign':
            hop = sway = 0
        over = {q: w for q, w in s.items() if q not in _KNOWN}
        if lift != 1:
            over['lift'] = lift
        if phase:
            over['phase'] = phase
        if sway and r >= 8:
            over['dx'] = sway
        elif sway:
            x += (sway + 1) // 2
        rgb, m, (ax, ay), lamp = _sprite(seed, v, r, o, team, pose, l, k, tuple(sorted(over.items())))
        if lamp is not None and lift > .6 and glow:
            _shine(img, x + lamp[0], y - hop + lamp[1], r, 1.0 if v != 'front' else .6)
        _blit(img, rgb, m, x - ax, y - hop - ay)
        um = s.get('umbrella', o == 'rain' and pose == 'idle' and _h(seed, 130) < .24)
        if um:
            c = um if um is not True else team if team is not None and _h(seed, 131) < .7 else _pick(PAL['rain'], seed, 132)
            c = tuple(int(q) for q in c[:3])
            key = ('u', r, c, _dir(l['rim_dir'], 'back'), _ltup(l), k)
            got = _SPRITES.get(key)
            if got is None:
                u, at = umbrella(r, c, dict(l, amb=[q * k for q in l['amb']], key=[q * k for q in l['key']], rim=[q * k for q in l['rim']]))
                got = _SPRITES[key] = (u[..., :3].copy(), u[..., 3:] > 0, at, None)
            _blit(img, got[0], got[1], x - got[2][0], y - hop - got[2][1])
    return img


def rows(x0, x1, y0, n_rows, r0, r1, gap=2.5, jitter=.22, seed=0, teams=None, split=180, fans=.85, spread=3.9, curve=0, **common):
    """Spots for a block of rows, from far (heads at y0, radius r0) to near (radius r1), staggered like seats.
    gap: from row to row, in heads' radii; spread: from person to person, in radii; jitter: how far off their place, in
    radii; teams: (left colour, right colour), meeting at x = split; fans: how many wear the colour; curve: how many
    pixels the rows' ends are higher than their middle. Everything else goes into every spot (view, outfit, light, ...)."""
    out = []
    y = float(y0)
    for i in range(n_rows):
        r = r0 + (r1 - r0) * (i / max(1, n_rows - 1))
        ri = max(2, int(round(r)))
        step = spread * r
        x = x0 + (step * .5 if i % 2 else 0) + step * .25 * _h(seed * 131 + i, 1)
        j = 0
        while x <= x1:
            sd = (seed * 7919 + i * 101 + j) % 1000003
            px = x + (_h(sd, 201) - .5) * 2 * jitter * r
            u = (px - (x0 + x1) / 2) / max(1, (x1 - x0) / 2)
            py = y + (_h(sd, 202) - .5) * 2 * jitter * r - curve * u * u
            team = None
            if teams is not None and _h(sd, 203) < fans:
                mix = min(1, max(0, .5 + (px - split) / (7.0 * r)))
                team = teams[1] if _h(sd, 204) < mix else teams[0]
            out.append(dict({'x': round(px), 'y': round(py), 'r': ri, 'seed': sd, 'team': team}, **common))
            x += step
            j += 1
        y += gap * r
    return out


# ------------------------------------------------------------------------------------------------ the contact sheet

def _place(img, spr, x, y):
    a, (ax, ay) = spr
    _blit(img, a[..., :3], a[..., 3:] > 0, x - ax, y - ay)


def _mock(outfit='modern', c1=(255, 140, 50), c2=(130, 170, 255), t=1.3):
    """A 360x640 dark picture: two rows of big backs below, a far stand above, warm light from the ring."""
    yy, xx = np.mgrid[0:H, 0:W]
    d = np.abs(xx - 180) / 175 + np.abs(yy - 292) / 143
    g = np.clip(1.5 - d * .62, 0, 1) ** 2
    im = np.clip(np.array((16, 11, 26)) + g[..., None] * np.array((96, 60, 44)), 0, 255)
    im[d < 1] = (112, 88, 146)
    im[(d < 1) & (d > .965)] = (240, 214, 176)
    im = im.astype(np.uint8)
    far = rows(-6, 366, 66, 5, 4, 4, seed=3, teams=(c1, c2), view='front', curve=12, outfit=outfit, dark=(60, .5, 120, .95))
    big = rows(-6, 366, 560, 2, 12, 12, gap=3.4, seed=8, teams=(c1, c2), view='back', outfit=outfit, dark=(560, 1.0, 640, .5))
    return crowd(im, far + big, t, .5, .5, {'rim': (255, 206, 130), 'amb': (.52, .45, .60), 'key': (.46, .36, .22)})


def sheet(path='/home/claude/lab/kit/people_sheet.png', zoom=3):
    """Everything on one picture, three times as big."""
    from PIL import Image, ImageDraw, ImageFont
    font = ImageFont.load_default()
    bg = (30, 22, 44)
    wide = 1060
    parts = []

    def strip(h, label):
        a = np.zeros((h, wide, 3), np.uint8)
        a[:] = bg
        a[0] = (52, 40, 74)
        parts.append((a, label))
        return a

    teams = [(255, 140, 50), (130, 150, 255), (90, 220, 190), (240, 200, 60), (190, 110, 255), (240, 80, 90)]
    # backs at r = 10 on the left, fronts at r = 6 in the middle, four fans of two sides on the right
    for j, o in enumerate(OUTFITS):
        a = strip(76, o)
        for i in range(10):
            _place(a, person(i, 'back', 10, o), 84 + i * 47, 34)
        for i in range(10):
            _place(a, person(i, 'front', 6, o), 578 + i * 30, 34)
        for i in range(4):
            _place(a, person(20 + i, 'back' if i < 2 else 'front', 6, o, teams[j % 6] if i % 2 else teams[(j + 1) % 6]), 900 + i * 31, 34)
    ps = ['idle', 'arms', 'one', 'clap', 'phone', 'point', 'lean', 'sign', 'shock', 'wave']
    a = strip(100, 'poses')
    for i, q in enumerate(ps):
        _place(a, person(40 + i, 'back', 8, 'modern', teams[i % 6], q), 86 + i * 46, 46)
        _place(a, person(40 + i, 'front', 8, 'street', teams[i % 6], q), 562 + i * 46, 46)
    a = strip(100, 'side l, r')
    for i, q in enumerate(ps):
        _place(a, person(60 + i, 'side_l', 8, 'hats30', teams[i % 6], q), 86 + i * 46, 46)
        _place(a, person(60 + i, 'side_r', 8, 'winter', teams[i % 6], q), 562 + i * 46, 46)
    a = strip(100, 'sit, legs')
    for i in range(10):
        _place(a, person(80 + i, 'front', 8, OUTFITS[i], teams[i % 6] if i % 2 else None, 'sit'), 86 + i * 46, 32)
        _place(a, person(80 + i, 'front' if i % 2 else 'back', 8, OUTFITS[(i + 5) % 14], None, 'idle', legs=True), 562 + i * 46, 32)
    a = strip(120, 'sizes')
    x = 62
    for v in ('back', 'front'):
        for q in (3, 4, 5, 6, 8, 10, 13):
            for i in range(2):
                x += round(2.5 * q)
                _place(a, person(i * 2 + q, v, q, ('modern', 'hats30')[i], teams[(q + i) % 6], 'idle' if i else 'arms'), x, 58)
                x += round(2.5 * q)
    a = strip(100, 'umbrella')
    x = 64
    for i, q in enumerate((3, 4, 5, 6, 8, 10, 13)):
        x += round(3.4 * q)
        _place(a, person(i, 'back' if i % 2 else 'front', q, 'rain'), x, 62)
        _place(a, umbrella(q, PAL['rain'][i], second=(240, 236, 230) if i % 2 == 0 else None), x, 62)
        x += round(3.4 * q)
    for i, (rd, c) in enumerate((((0, -1), (255, 214, 150)), ((1, -1), (120, 240, 255)), ((-1, 0), (255, 120, 200)), ((0, 1), (255, 240, 210)),
                                 ((1, 1), (150, 255, 140)))):
        for k, v in enumerate(('back', 'front')):
            _place(a, person(i + 3, v, 10, OUTFITS[i], None, 'idle', {'rim': c, 'rim_dir': rd}), 580 + i * 88 + k * 44, 50)
    a = strip(H + 8, 'mock')
    for i, (o, c1, c2) in enumerate((('modern', (255, 140, 50), (130, 170, 255)), ('hats30', (240, 200, 60), (180, 100, 250)))):
        a[4:4 + H, 100 + i * 420:100 + i * 420 + W] = _mock(o, c1, c2)
    im = Image.fromarray(np.concatenate([p for p, _ in parts]))
    im = im.resize((im.width * zoom, im.height * zoom), 0)
    dr = ImageDraw.Draw(im)
    y = 0
    for p, label in parts:
        dr.text((10, y * zoom + 12), label.upper(), fill=(210, 190, 240), font=font)
        y += p.shape[0]
    im.save(path)
    return im.size


if __name__ == '__main__':
    print(sheet())
