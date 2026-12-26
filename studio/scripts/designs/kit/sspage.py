"""The Soprano Sax page: which designs, in what order, with what words."""
from ss1 import *
PREFIX = 'SP'; TITLE = 'Soprano Sax Colour Designs'; OUTDIR = S + '/sspage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('green_bell', 'Green bell'), ('green_body', 'Green body'), ('green_pearls', 'Green pearls')]),
 ('With a third tone', [('black_green', 'Black and green'), ('silver_green', 'Silver and green'), ('green_gold', 'Green and gold'),
                        ('white_green', 'White and green'), ('black_gold', 'Black, green and gold')]),
 ('Fades', [('gold_to_green', 'Gold to green'), ('green_to_black', 'Green to black'), ('lime_glow', 'Lime glow'), ('neon_tube', 'Neon tube')]),
 ('Patterns and decals', [('hornet', 'Hornet bands'), ('hive', 'Hive'), ('spiral', 'Spiral'), ('sparkle', 'Metal flake')]),
]
NOTES = {
 'green_bell': 'Gold horn with a hornet green bell.',
 'green_body': 'Green body, neck and bell with gold keys and a gold rim.',
 'green_pearls': 'Gold horn with glowing green pearl touches and a green rim.',
 'black_green': 'A black horn with green keys, green pearls and a green rim.',
 'silver_green': 'Silver plate with a green bell.',
 'green_gold': 'Green all over with bright gold keys, rods and rim.',
 'white_green': 'A white horn with a green neck, keys, pearls and rim.',
 'black_gold': 'A black body, green neck and bell, gold keys.',
 'gold_to_green': 'Gold at the neck fading to green at the bell.',
 'green_to_black': 'Black at the neck fading to green at the bell, black keys.',
 'lime_glow': 'A black horn whose bell glows lime green, with lime pearl touches.',
 'neon_tube': 'The whole horn glows green, brightest at the bell, with dark keys.',
 'hornet': 'Black and green hornet bands down the whole horn.',
 'hive': 'A green honeycomb over a black horn, for its hive attack.',
 'spiral': 'A green stripe spiralling down the gold horn.',
 'sparkle': 'Green metal flake with lime and white sparkles.',
}
FAV = {'green_bell', 'green_body', 'black_green', 'green_gold', 'gold_to_green', 'lime_glow', 'neon_tube', 'hornet', 'hive', 'spiral'}
INTRO = ('__COUNT__ ways to bring the Soprano Sax\'s hornet green <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real straight soprano. '
         'It is gold lacquer today with pearl touches. It is a thin straight horn, so the colour runs down its length: the body, the neck, the little bell, the keys and the pearls. '
         'Black, white, silver and gold come in as a third tone, and a few designs follow its hornet swarm.')
MIX = 'SP4 with the hornet bands of SP13'
REFSUB = 'The Soprano Sax today, and the Cornet design you picked.'
TODAY = dict(title='Soprano Sax today', note='Gold lacquer all over, with pearl key touches and a black mouthpiece.')
REF = dict(code='CO9', title='Cornet, Wine and rose', note='Your pick for the Cornet: deep wine tubing and valves with a rose bell and brass caps.')
SEARCH = 'A review page of 16 colour designs for the Soprano Sax fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'SOPRANO SAX'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
