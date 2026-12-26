"""TURNTABLES: one DJ deck seen from above at an angle, worked by a white-gloved hand. Feet (0-47), the plinth top (48,
x -0.35..0.82, z -0.46..0.46 at y -0.1) and sides (49-52), the platter (53) with its strobe dots round the edge (54-97,
silver and grey in turn), the record (98 top rim, 99 under, 100-127 edge; 128 the grooved top we see, 129-157), the gold
label (158) with its dark centre (159-160) and spindle (161-168), the tonearm base and pivot (169-194), the arm (195-218),
headshell (219-230), counterweight and rest (231-264), start/stop and buttons (265-288, red LED 271-276), the target
light (289-304), the glove (305-346) and the black sleeve (347-354). Fighter colour lime."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'TURNTABLES'
COL = (190.0, 245.0, 60.0); DARK = (96.0, 140.0, 20.0)
LIME = COL; LIME_D = (110.0, 170.0, 30.0); LIME_L = (226.0, 255.0, 160.0)
BLACK = (18.0, 18.0, 20.0); VINYL = (20.0, 20.0, 22.0); WHITE = (244.0, 242.0, 236.0); GOLD = (212.0, 168.0, 70.0)
SILVER = (190.0, 192.0, 198.0); PLINTHC = (46.0, 46.0, 50.0); GREY = (90.0, 90.0, 96.0)
FEET = list(range(0, 48)); PLINTH = [48]; PLINTH_SIDES = [49, 50, 51, 52]; PLATTER = [53]
STROBE = list(range(54, 98)); STROBE_LIT = STROBE[0::2]; STROBE_DARK = STROBE[1::2]
REC_RIM = [98]; REC_EDGE = list(range(99, 128)); REC = 128; REC_EDGE2 = list(range(129, 158))
LABEL = 158; LABEL_C = [159, 160]; SPINDLE = list(range(161, 169))
ARM_BASE = list(range(169, 195)); ARM = list(range(195, 219)); HEAD = list(range(219, 231)); WEIGHT = list(range(231, 265))
BUTTONS = list(range(265, 271)) + list(range(277, 289)); LED = list(range(271, 277)); LIGHT = list(range(289, 305))
GLOVE = list(range(305, 347)); SLEEVE = list(range(347, 355))
_m = load(NAME); _F = _m['faces']
RC = np.array(_F[REC]['P']).mean(0); RX, RZ = float(RC[0]), float(RC[2])
RR = float(np.mean([np.linalg.norm(np.array(p) - RC) for p in _F[REC]['P']]))
LC = np.array(_F[LABEL]['P']).mean(0); LX, LZ = float(LC[0]), float(LC[2])
LR = float(np.mean([np.linalg.norm(np.array(p) - LC) for p in _F[LABEL]['P']]))
PX0, PX1, PZ0, PZ1 = -0.35, 0.82, -0.46, 0.46


def job(): return Job(NAME)


class RP:
    __slots__ = ('x', 'z', 'r', 'a', 'rho')


def record(j, f, nr=16, na=4):
    """The record's grooved top from f(p): p.r 0 centre .. 1 edge (of the record), p.a angle, p.x/p.z world."""
    def g(c):
        p = RP(); p.x = c.x; p.z = c.z; p.r = math.hypot(c.x - RX, c.z - RZ) / RR; p.a = math.atan2(c.z - RZ, c.x - RX); p.rho = c.rho
        return f(p)
    j.paint_disc(REC, g, nr=nr, na=na)


def label(j, f, nr=8, na=3):
    def g(c):
        p = RP(); p.x = c.x; p.z = c.z; p.r = math.hypot(c.x - LX, c.z - LZ) / LR; p.a = math.atan2(c.z - LZ, c.x - LX); p.rho = c.rho
        return f(p)
    j.paint_disc(LABEL, g, nr=nr, na=na)


def plinth(j, f, cell=0.02):
    """The plinth top from f(u, v, x, z): u 0 left .. 1 right, v 0 back .. 1 front (z grows to the front)."""
    j.paint_quads(PLINTH, lambda c: f((c.x - PX0) / (PX1 - PX0), (c.z - PZ0) / (PZ1 - PZ0), c.x, c.z), cell)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
