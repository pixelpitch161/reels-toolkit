"""The Bassoon page: which designs, in what order, with what words."""
from bn1 import *
PREFIX = 'BN'; TITLE = 'Bassoon Colour Designs'; OUTDIR = S + '/bnpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('green_rings', 'Green rings'), ('green_bocal', 'Green bocal'), ('green_boot', 'Green boot'), ('green_bell', 'Green bell joint'),
                       ('green_metal', 'Green metalwork'), ('green_stain', 'Green-stained maple')]),
 ('With a third tone', [('black_green', 'Black and green'), ('ivory_green', 'Ivory and green'), ('forest_gold', 'Forest and gold'), ('two_woods', 'Two woods'),
                        ('silver_green', 'Silver and green'), ('ivory_bands', 'Ivory bands')]),
 ('Fades', [('maple_to_green', 'Maple to green'), ('green_to_black', 'Green to black'), ('lime_jade', 'Jade to lime'), ('glow_tip', 'Glowing bell')]),
 ('Patterns and decals', [('bamboo', 'Bamboo'), ('barber_pole', 'Barber pole'), ('vine', 'Climbing vine'), ('racing_stripe', 'Racing stripe'),
                          ('camo', 'Camo'), ('snake', 'Snakeskin'), ('checker', 'Checkerboard')]),
]
NOTES = {
 'green_rings': 'The smallest change: the silver rings between the joints and the bell rim turn green.',
 'green_bocal': 'The curved metal bocal that holds the reed is green.',
 'green_boot': 'The wide boot joint at the bottom is green, maple above.',
 'green_bell': 'The top of the long joint up to the bell rim is green.',
 'green_metal': 'Every silver part turns green: rings, bocal, key cups and rods, on today\'s maple.',
 'green_stain': 'The maple is stained green, with the grain still showing through.',
 'black_green': 'Black wood with green rings and a green bocal.',
 'ivory_green': 'Ivory white wood with green rings, keys and bocal.',
 'forest_gold': 'Deep forest green with gold rings, keys and bocal.',
 'two_woods': 'A green long joint beside a maple wing joint and boot, with black rings.',
 'silver_green': 'A silver horn with green rings, keys and hand rest.',
 'ivory_bands': 'Maple with wide green bands edged in ivory round every joint.',
 'maple_to_green': 'Maple at the foot darkening, then rising into green at the bell.',
 'green_to_black': 'Green at the foot fading up into black at the bell.',
 'lime_jade': 'Jade at the foot brightening to lime at the bell, with white rings.',
 'glow_tip': 'Black, with the bell joint glowing green up to a mint rim.',
 'bamboo': 'A bamboo cane: green with pale nodes all the way up.',
 'barber_pole': 'Green and white stripes spiralling up every joint.',
 'vine': 'A green vine winds up the maple, with leaves along it.',
 'racing_stripe': 'Dark maple with a green and white stripe running down the front.',
 'camo': 'Green camouflage with black rings.',
 'snake': 'Green snake scales with gold rings.',
 'checker': 'Green and black checks with white rings.',
}
FAV = {'green_rings', 'green_bocal', 'green_stain', 'black_green', 'ivory_green', 'forest_gold', 'green_to_black', 'glow_tip', 'bamboo', 'barber_pole'}
INTRO = ('__COUNT__ ways to bring the Bassoon\'s green <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its red-brown maple. '
         'Designs follow the real instrument: the wide boot joint at the bottom, the tall long joint up to the ivory bell rim, the short wing joint '
         'beside it, the silver rings between the joints, the curved bocal with its reed, and the keys. '
         'It is a slim fighter, so bold bands and whole joints read best in the ball. Black, ivory, silver and gold come in as a third tone.')
MIX = 'BN9 with the bamboo nodes of BN17'
REFSUB = 'The Bassoon today, and the Tenor Sax design you picked.'
TODAY = dict(title='Bassoon today', note='Red-brown maple joints with silver rings, keys and bocal. Its green only tints the glass of the ball.')
REF = dict(code='TS13', title='Tenor Sax, Lantern', note='Your pick for the Tenor Sax: dark brown with glowing yellow key cups and a lit-up bell.')
SEARCH = 'A review page of 23 colour designs for the Bassoon fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BASSOON'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
