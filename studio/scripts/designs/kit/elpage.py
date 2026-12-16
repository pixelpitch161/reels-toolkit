"""The Electric Guitar page: which designs, in what order, with what words."""
from el1 import *
PREFIX = 'EG'; TITLE = 'Electric Guitar Colour Designs'; OUTDIR = S + '/elpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
SHOWN = 'ELECTRIC GUITAR'
ORDER = [
 ('Plain and simple', [('green_neck', 'Green headstock'), ('green_body', 'Green body'), ('guard_green', 'Green pickguard'), ('bound', 'Green binding'),
                       ('green_hardware', 'Green pickups'), ('split', 'Split')]),
 ('With a third tone', [('black_guard', 'Black pickguard'), ('white_guard', 'White pickguard'), ('bumblebee', 'Black and yellow'), ('chrome', 'Chrome pickguard'),
                        ('cream_classic', 'Cream classic'), ('racing', 'Racing stripes'), ('neon', 'Neon')]),
 ('Fades', [('green_burst', 'Green burst'), ('black_burst', 'Black burst'), ('rise', 'Yellow to green'), ('charged', 'Charged')]),
 ('Patterns and decals', [('lightning', 'Lightning bolt'), ('flames', 'Hot-rod flames'), ('checker', 'Checkerboard'), ('harlequin', 'Harlequin'), ('polka', 'Polka dots'),
                          ('swirl', 'Swirl'), ('circuit', 'Circuit board'), ('scope', 'Oscilloscope')]),
]
NOTES = {
 'green_neck': 'The smallest change: the headstock and tuners go green. The body stays yellow.',
 'green_body': 'The body is green and the headstock stays yellow.',
 'guard_green': 'A green pickguard under the pickups, on the yellow body.',
 'bound': 'A green binding strip round the edge of the yellow body, as many guitars have in white.',
 'green_hardware': 'Green pickup covers, knob, tuners and nut, and a darker green bridge, on today\'s yellow guitar.',
 'split': 'The body is split on a slant, yellow below and green above, with a black line between.',
 'black_guard': 'A green body with a black pickguard edged in white and cream pickup covers.',
 'white_guard': 'A yellow body with a white pickguard and green pickups, the classic look in these colours.',
 'bumblebee': 'A black body with a big yellow pickguard, green binding and a black neck.',
 'chrome': 'A green body with a mirror-chrome pickguard, chrome hardware and a thin yellow edge.',
 'cream_classic': 'A green body with cream binding and pickups, and a natural maple neck.',
 'racing': 'A green body with two yellow racing stripes edged in black, running under the pickups.',
 'neon': 'A black guitar with a glowing green edge, green frets, and yellow dots and pickup poles.',
 'green_burst': 'A sunburst in the fighter\'s colours: yellow in the middle, green toward the edge, deep green at the rim.',
 'black_burst': 'The same burst, but the rim goes all the way to black.',
 'rise': 'The body fades from yellow at the bottom to green at the horns, with a green headstock.',
 'charged': 'The body glows white-green round the bridge and fades to black at the horns, as if the strings were live.',
 'lightning': 'A green lightning bolt edged in black strikes down the yellow body, for its LIGHTNING RIFF.',
 'flames': 'Green hot-rod flames with yellow cores lick up a black body.',
 'checker': 'Yellow and black checkerboard with a green edge.',
 'harlequin': 'Green and yellow diamonds with black lines between.',
 'polka': 'Green polka dots on yellow.',
 'swirl': 'A marbled swirl of green, yellow, black and white, like a dipped custom finish.',
 'circuit': 'A circuit board: dark green with yellow traces and solder pads.',
 'scope': 'An oscilloscope screen: a glowing green wave across a black body with a faint green grid.',
}
FAV = {'guard_green', 'white_guard', 'chrome', 'neon', 'green_burst', 'charged', 'lightning', 'flames', 'circuit', 'scope'}
INTRO = ('__COUNT__ ways to bring the Electric Guitar\'s green <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the guitar alongside its own yellow finish. '
         'Designs follow how an electric guitar is built and customised: the flat body that faces you, with its two horns, the pickguard under the pickups, '
         'the binding round the edge, the headstock, and the pickups, bridge and tuners. The body fills most of the fight ball, so most designs are on it. '
         'Black, white, cream and chrome come in as a third tone.')
MIX = 'EG8 with the binding of EG4'
REFSUB = 'The Electric Guitar today, and the Cello design you picked.'
TODAY = dict(title='Electric Guitar today', note='A yellow guitar with a black fingerboard and black pickups. Its green only tints the glass of the ball.')
REF = dict(code='CE13', title='Cello, Classic burst', note='Your pick for the Cello: bright orange in the middle of the top, darkening to deep brown at the edges.')
SEARCH = 'A review page of 25 colour designs for the Electric Guitar fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
