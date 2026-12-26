"""SYNTH: a black keyboard synth seen from the front and above. The case (0-5: front face 0 faces the viewer, ends 4/5),
the wall behind the keys (6), the sloping control panel (7, the biggest surface) with its sides (8-11), a wooden back
rail (12-17), the end cheeks beside the keys (18-29), the white keys (one slab, 30-35, 22 keys) and 15 black keys
(36-125), 29 knobs (cap / underside / sides), four slider caps (326-349), two rows of step buttons (350-391, 398-445)
with one lit (392-397), a blue LED read-out (446-452), a screen (453), four pads (454-477) and a joystick (478-499).
Fighter colour cyan."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'SYNTH'
COL = (70.0, 228.0, 255.0); DARK = (20.0, 120.0, 150.0)
CYAN = COL; CYAN_D = (24.0, 150.0, 190.0); CYAN_L = (190.0, 246.0, 255.0); TEAL = (10.0, 70.0, 90.0)
CASEC = (24.0, 24.0, 28.0); PANELC = (60.0, 62.0, 68.0); KNOBC = (150.0, 152.0, 160.0)
BLACK = (16.0, 16.0, 20.0); WHITE = (244.0, 242.0, 236.0); WOODC = (176.0, 104.0, 52.0); CREAM = (236.0, 226.0, 200.0)
ORANGE = (255.0, 140.0, 40.0)
_m = load(NAME); _F = _m['faces']
def _rgb(i): return tuple(int(v) for v in _F[i]['rgb'])
FRONT = [0]; ENDS = [4, 5]; CASE = [0, 1, 2, 3, 4, 5]; BACKWALL = [6]; PANEL = [7]; PANEL_SIDES = [8, 9, 10, 11]
WOOD = list(range(12, 18)); CHEEKS = list(range(18, 30)); WHITES = list(range(30, 36)); BLACKS = list(range(36, 126))
KNOBS = [i for i in list(range(126, 326)) + list(range(500, 508))]
CAPS = [i for i in KNOBS if _rgb(i) == (150, 152, 160)]; KNOB_SIDES = [i for i in KNOBS if i not in CAPS]
SLIDERS = list(range(326, 350)); STEPS = list(range(350, 392)) + list(range(398, 446)); LIT = list(range(392, 398))
LCD = [446]; LCD_SEG = list(range(447, 453)); SCREEN = [453]; PADS = list(range(454, 478)); JOY = list(range(478, 500))
XL, XR = -0.83, 0.83; KX0, KX1, NKEYS = -0.75, 0.75, 22


def job(): return Job(NAME)


def key_of(x): return int(min(NKEYS - 1, max(0, math.floor((x - KX0) / (KX1 - KX0) * NKEYS))))


def black_key(i):
    """Index (0..14) of a black key face i, left to right."""
    return (i - 36) // 6


def panel(j, f, cell=0.02):
    """The control panel from f(u, v): u 0 left .. 1 right, v 0 front edge .. 1 back edge."""
    j.paint_quads(PANEL, lambda c: f((c.x - XL) / (XR - XL), (0.19 - c.z) / 0.67), cell)


def front(j, f, cell=0.02):
    """The case front from f(u, v): u 0 left .. 1 right, v 0 bottom .. 1 top."""
    j.paint_quads(FRONT, lambda c: f((c.x - XL) / (XR - XL), (c.y + 0.18) / 0.16), cell)


def whites(j, f):
    """White keys from f(k, u, v): k key 0..21, u 0..1 across that key, v 0 back .. 1 front (the top of the slab), sides get the key colour."""
    w = (KX1 - KX0) / NKEYS
    def g(c):
        k = key_of(c.x); u = (c.x - KX0) / w - k; v = (c.z - 0.19) / 0.32
        return f(k, u, v)
    j.paint_quads(WHITES, g, 0.0085)


def blacks(j, f):
    for k in range(15):
        j.face(list(range(36 + 6 * k, 42 + 6 * k)), f(k))


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
