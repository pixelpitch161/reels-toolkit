"""CONTRABASSOON: four tall maple tubes side by side (tubes 0-3, left to right) joined by U-bends: a wooden one at the top
left (4-11, tubes 0-1), silver ones at the bottom (12-19, tubes 1-2) and top right (20-27, tubes 2-3). The silver bell
(28-30, flare 30) points down from tube 3. Silver rings band every tube at four heights (31-44), four long key rods
(52, 56, 59, 62) with key discs, the bocal and reed at the top left (50, 51) and a floor peg (66).
The fighter colour is a deep red."""
from paint import *
from rend import *
from ukulele import show as _show
import ukulele as _U

NAME = 'CONTRABASSOON'
COL = (150.0, 34.0, 44.0); DARK = (90.0, 16.0, 24.0)
RED = (196.0, 36.0, 48.0); RED_D = (120.0, 20.0, 30.0); RED_L = (236.0, 110.0, 110.0); SCARLET = (236.0, 40.0, 40.0)
MAPLE = (104.0, 34.0, 30.0); MAPLE_D = (78.0, 24.0, 22.0); MAPLE_L = (150.0, 78.0, 54.0)
SILVER = (214.0, 216.0, 226.0); NICKEL = (178.0, 182.0, 196.0); GOLD = (232.0, 186.0, 80.0); BRASS = (220.0, 168.0, 72.0)
BLACK = (24.0, 22.0, 26.0); WHITE = (244.0, 242.0, 236.0); CREAM = (240.0, 228.0, 200.0); IVORY = (232.0, 226.0, 210.0)
NAVY = (30.0, 40.0, 76.0); GUNMETAL = (70.0, 74.0, 84.0)
_m = load(NAME); _F = _m['faces']
LEGS = [0, 1, 2, 3]; TOP_BEND = list(range(4, 12)); LOW_BEND = list(range(12, 20)); TOP_BEND_R = list(range(20, 28))
BENDS = TOP_BEND + LOW_BEND + TOP_BEND_R
BELL = [28, 29]; FLARE = [30]; RINGS = list(range(31, 45)); RODS = [52, 56, 59, 62]
KEYS = [53, 54, 55, 57, 58, 60, 61, 63, 64]; BOCAL = [50]; REED = [51]; PEG = [66]
WOOD = LEGS + TOP_BEND


def job(): return Job(NAME)


def en(col, c, hi=None):
    if c.lit > 0.88: t = hi or (mix(col, (255, 248, 210), 0.5) if sum(col) > 300 else mix(col, (255, 255, 255), 0.22))
    elif c.lit > 0.35: t = col
    elif c.lit > -0.2: t = shade(col, 0.86)
    else: t = shade(col, 0.66)
    return Flat(t, emit=True, spec=0.0)


def tubes(j, sel, col, ds=0.025, nk=1):
    def f(c):
        r = col(c) if callable(col) else col
        return None if r is None else r if isinstance(r, (Flat, Lac)) else en(r, c)
    j.paint(sel, f, ds=ds, nk=nk)


def show(designs, out, cols=3):
    _U.NAME = NAME; _U.COL = COL
    return _show(designs, out, cols=cols)
