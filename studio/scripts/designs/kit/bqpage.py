"""The Bass Trumpet page: which designs, in what order, with what words."""
from bq1 import *
PREFIX = 'BT'; TITLE = 'Bass Trumpet Colour Designs'; OUTDIR = S + '/bqpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128; WIDE = True
ORDER = [
 ('Plain and simple', [('fire_bell', 'Fire bell'), ('fire_flare', 'Fire flare'), ('fire_wraps', 'Fire wraps'), ('two_tone', 'Fire bell and slides'),
                       ('fire_lacquer', 'Fire lacquer')]),
 ('With a third tone', [('black_fire', 'Black and fire'), ('silver_fire', 'Silver and fire'), ('gunmetal_fire', 'Gunmetal and fire'),
                        ('white_fire', 'White and fire'), ('crimson_gold', 'Crimson and gold')]),
 ('Fades', [('heat', 'Heat'), ('molten_bell', 'Molten bell'), ('fire_to_crimson', 'Fire to crimson'), ('steel_fire', 'Steel to fire')]),
 ('Patterns and decals', [('hot_rod', 'Hot-rod flames'), ('wings', 'Valkyrie wing'), ('tiger', 'Tiger bell'), ('chain_links', 'Chain links'),
                          ('checker', 'Checkered flag'), ('scales', 'Dragon scales'), ('pinstripe', 'Pinstripes')]),
]
NOTES = {
 'fire_bell': 'The smallest change: the whole bell, from the valves to the rim, is fire orange.',
 'fire_flare': 'Only the wide flare at the end of the bell is fire orange.',
 'fire_wraps': 'The long loops of tubing are fire orange, bell and valves in brass.',
 'two_tone': 'A fire bell and fire slides on the brass horn, with black valve caps.',
 'fire_lacquer': 'Fire-orange lacquer over all the tubing, silver keywork kept.',
 'black_fire': 'A black horn with a fire-orange bell.',
 'silver_fire': 'Silver plate with a fire flare and fire valve caps.',
 'gunmetal_fire': 'Gunmetal grey with a fire flare, fire valve caps and a fire mouthpiece.',
 'white_fire': 'A white horn with a fire bell and fire valve caps.',
 'crimson_gold': 'Deep crimson with gold valves and a fire rim.',
 'heat': 'Brass heating up along the bell into fire at the flare.',
 'molten_bell': 'A black horn with a bell glowing like molten metal, hottest at the rim.',
 'fire_to_crimson': 'Crimson at the mouthpiece burning into fire orange at the bell.',
 'steel_fire': 'Cold steel blue at the mouthpiece heating into fire at the bell.',
 'hot_rod': 'A black horn with hot-rod flames licking back from the bell.',
 'wings': 'A white Valkyrie wing spread across a fire-orange bell, for its Valkyrie Ride.',
 'tiger': 'Fire and black tiger stripes on the bell of a black horn.',
 'chain_links': 'Silver chain links round fire-orange loops, for its chain blade.',
 'checker': 'A checkered-flag bell on a black horn.',
 'scales': 'Fire dragon scales on the bell.',
 'pinstripe': 'Black with fire pinstripes running down the bell.',
}
FAV = {'fire_bell', 'fire_lacquer', 'black_fire', 'silver_fire', 'heat', 'molten_bell', 'hot_rod', 'wings', 'tiger', 'chain_links'}
INTRO = ('__COUNT__ ways to bring the Bass Trumpet\'s blazing orange red <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its lacquered brass. '
         'Designs follow the real horn as it lies in the fight: the long bell flaring to the right, the loops of tubing behind, the four valves and the mouthpipe. '
         'Black, white, silver, gunmetal and crimson come in as a third tone, and a few decals nod to its chain blade and Valkyrie Ride.')
MIX = 'BT6 with the hot-rod flames of BT15'
REFSUB = 'The Bass Trumpet today, and the Oboe design you picked.'
TODAY = dict(title='Bass Trumpet today', note='Lacquered brass with silver keywork. Its orange red only tints the glass of the ball.')
REF = dict(code='OB7', title='Oboe, Rosewood and olive', note='Your pick for the Oboe: rosewood joints with an olive bell and pale olive rings.')
SEARCH = 'A review page of 21 colour designs for the Bass Trumpet fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BASS TRUMPET'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
