"""The Oboe page: which designs, in what order, with what words."""
from ob1 import *
PREFIX = 'OB'; TITLE = 'Oboe Colour Designs'; OUTDIR = S + '/obpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('olive_bell', 'Olive bell'), ('olive_top', 'Olive top joint'), ('olive_body', 'Olive body')]),
 ('With a third tone', [('olive_gold', 'Olive and gold'), ('white_olive', 'White and olive'), ('black_gold_bell', 'Gold rings, olive bell'),
                        ('rosewood', 'Rosewood and olive'), ('cream_moss', 'Cream and moss'), ('navy_olive', 'Navy and olive')]),
 ('Fades', [('black_to_olive', 'Olive to black'), ('moss_to_cream', 'Moss to cream'), ('autumn', 'Autumn'), ('lime_glow', 'Glowing bell')]),
 ('Patterns and decals', [('spiral', 'Spiral stripe'), ('bands', 'Olive and gold bands'), ('leaves', 'Leaves'), ('camo', 'Camo'),
                          ('checker', 'Checkerboard'), ('polka', 'Polka dots'), ('herringbone', 'Herringbone')]),
]
NOTES = {
 'olive_bell': 'The smallest change: the flared bell is olive.',
 'olive_top': 'The top joint, where the reed goes in, is olive.',
 'olive_body': 'The whole body is olive, with the silver keys kept.',
 'olive_gold': 'A deep olive body with gold rings and keys.',
 'white_olive': 'A white body with an olive bell and olive keys.',
 'black_gold_bell': 'Today\'s black with gold rings and an olive bell.',
 'rosewood': 'Rosewood joints with an olive bell and pale olive rings, like the wooden oboes some players use.',
 'cream_moss': 'A cream body with moss rings and an olive rim on the bell.',
 'navy_olive': 'A navy body with an olive bell and rings.',
 'black_to_olive': 'Olive at the bell fading up into black at the reed.',
 'moss_to_cream': 'Deep moss at the bell rising through olive to cream at the top, with gold rings.',
 'autumn': 'Amber at the bell, olive in the middle, moss at the top.',
 'lime_glow': 'Black, with the bell glowing lime.',
 'spiral': 'A wide olive stripe spirals up the black body.',
 'bands': 'Olive bands with gold edges round the black body.',
 'leaves': 'Rows of olive leaves on moss green.',
 'camo': 'Olive camouflage with black rings.',
 'checker': 'Olive and white checks with black rings.',
 'polka': 'Cream polka dots on olive.',
 'herringbone': 'Olive and black herringbone with gold rings.',
}
FAV = {'olive_bell', 'olive_body', 'olive_gold', 'white_olive', 'black_gold_bell', 'rosewood', 'black_to_olive', 'lime_glow', 'spiral', 'polka'}
INTRO = ('__COUNT__ ways to bring the Oboe\'s olive <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its black grenadilla body and silver keys. '
         'Designs follow the real instrument: the slim top joint with the reed, the lower joint, the flared bell, the silver rings between them and the keys. '
         'It is the slimmest fighter here, so the bell and whole-body colours read best in the ball. Gold, white, cream, rosewood and navy come in as a third tone.')
MIX = 'OB4 with the spiral of OB14'
REFSUB = 'The Oboe today, and the Bass Clarinet design you picked.'
TODAY = dict(title='Oboe today', note='A black grenadilla body with silver keys and rings. Its olive only tints the glass of the ball.')
REF = dict(code='BC17', title='Bass Clarinet, Night sky', note='Your pick for the Bass Clarinet: a navy body scattered with glowing white stars.')
SEARCH = 'A review page of 20 colour designs for the Oboe fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'OBOE'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
