"""The Bass Clarinet page: which designs, in what order, with what words."""
from bc1 import *
PREFIX = 'BC'; TITLE = 'Bass Clarinet Colour Designs'; OUTDIR = S + '/bcpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('slate_bell', 'Slate bell'), ('slate_neck', 'Slate neck'), ('slate_lower', 'Slate lower joint'), ('slate_body', 'Slate body')]),
 ('With a third tone', [('blue_metal', 'Blue metalwork'), ('white_slate', 'White and slate'), ('gold_slate', 'Slate and gold'), ('navy_silver', 'Navy and silver'),
                        ('copper_slate', 'Slate and copper'), ('ice_navy', 'Ice and navy')]),
 ('Fades', [('black_to_slate', 'Slate to black'), ('navy_to_ice', 'Navy to ice'), ('bell_glow', 'Glowing bell'), ('frost', 'Frost')]),
 ('Patterns and decals', [('spiral', 'Spiral stripe'), ('ring_bands', 'Ring bands'), ('night_sky', 'Night sky'), ('marble', 'Blue marble'),
                          ('zigzag', 'Zigzag'), ('checker', 'Checkerboard'), ('denim', 'Denim')]),
]
NOTES = {
 'slate_bell': 'The smallest change: the upturned bell at the foot is slate blue.',
 'slate_neck': 'The curved neck at the top is slate blue.',
 'slate_lower': 'The lower joint is slate blue, the upper joint stays black.',
 'slate_body': 'The whole body is slate blue, with the silver keys and bell kept.',
 'blue_metal': 'Every silver part in slate blue: bell, neck, rings and keys, on the black body.',
 'white_slate': 'A white body with a slate bell, neck and keys.',
 'gold_slate': 'A slate body with a gold bell, neck, rings and keys.',
 'navy_silver': 'A navy body with a slate bell and white rings.',
 'copper_slate': 'A deep slate body with copper bell, neck and keys.',
 'ice_navy': 'An ice-blue body with navy bell, neck and keys.',
 'black_to_slate': 'Slate at the foot fading up into black at the neck, with a slate bell.',
 'navy_to_ice': 'Navy at the bell rising through slate to ice at the neck.',
 'bell_glow': 'The bell glows cobalt to ice, and the glow climbs a little way up the black body.',
 'frost': 'White frost creeping up a slate body from the bell.',
 'spiral': 'A wide slate stripe spirals up the black body.',
 'ring_bands': 'Slate and white bands round the black body, like rings on a pole.',
 'night_sky': 'A navy body scattered with glowing white stars.',
 'marble': 'White and slate blue marble.',
 'zigzag': 'Slate zigzag bands round the black body.',
 'checker': 'Slate and white checks with a deep slate bell and neck.',
 'denim': 'Blue denim with gold stitching and copper rivets on the bell and rings.',
}
FAV = {'slate_bell', 'slate_body', 'blue_metal', 'white_slate', 'gold_slate', 'black_to_slate', 'bell_glow', 'spiral', 'night_sky', 'marble'}
INTRO = ('__COUNT__ ways to bring the Bass Clarinet\'s slate blue <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its black body and silver keywork. '
         'Designs follow the real instrument: the long body in two joints, the upturned silver bell at the foot, the curved neck up to the mouthpiece, '
         'the rings and the key cups. It is a slim fighter, so the bell and whole joints read best in the ball. '
         'White, navy, ice, gold and copper come in as a third tone.')
MIX = 'BC7 with the stars of BC17'
REFSUB = 'The Bass Clarinet today, and the Bassoon design you picked.'
TODAY = dict(title='Bass Clarinet today', note='A black body with a silver bell, neck and keys. Its slate blue only tints the glass of the ball.')
REF = dict(code='BN1', title='Bassoon, Green rings', note='Your pick for the Bassoon: the silver rings and the bell rim turn green on the maple.')
SEARCH = 'A review page of 21 colour designs for the Bass Clarinet fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BASS CLARINET'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
