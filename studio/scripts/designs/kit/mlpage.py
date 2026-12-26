"""The Mellophone page: which designs, in what order, with what words."""
from ml1 import *
PREFIX = 'ML'; TITLE = 'Mellophone Colour Designs'; OUTDIR = S + '/mlpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('blue_bell', 'Blue bell'), ('blue_rim', 'Blue rim'), ('blue_slides', 'Blue slides'), ('silver_valves_blue', 'Blue with silver valves')]),
 ('With a third tone', [('black_blue', 'Black and blue'), ('brass_blue', 'Brass and blue'), ('gold_trim', 'Gold trim'), ('white_corps', 'White corps horn'),
                        ('navy_silver', 'Navy and silver')]),
 ('Fades', [('silver_to_blue', 'Silver to blue'), ('blue_to_ice', 'Blue to ice'), ('black_to_blue', 'Black to blue'), ('glowing_bell', 'Glowing bell')]),
 ('Patterns and decals', [('bands', 'Blue bands'), ('checker_rim', 'Checker rim'), ('flames', 'Flames'), ('stars', 'Stars'), ('sparkle', 'Metal flake')]),
]
NOTES = {
 'blue_bell': 'Silver horn with the whole bell in royal blue lacquer, lighter blue inside.',
 'blue_rim': 'Silver horn with a blue band round the bell rim, blue inside and blue buttons.',
 'blue_slides': 'Silver bell and valves with all the tubing loops in blue, so the wrap reads as a blue frame.',
 'silver_valves_blue': 'A royal blue horn with the three silver valves standing out.',
 'black_blue': 'A black horn whose bell turns blue where it flares.',
 'brass_blue': 'Gold brass tubing and valves with a blue bell, gold inside.',
 'gold_trim': 'Royal blue with gold valves, buttons, bell rim and a gold inside.',
 'white_corps': 'A white drum-corps horn with a blue rim and a blue inside.',
 'navy_silver': 'Navy tubing and valves with a bright silver flare and blue inside.',
 'silver_to_blue': 'Silver at the valves fading to royal blue at the rim.',
 'blue_to_ice': 'Deep blue tubing brightening through royal blue to ice blue at the rim.',
 'black_to_blue': 'Black from the mouthpiece fading into a royal blue bell.',
 'glowing_bell': 'A navy horn whose bell glows electric blue from inside, brightest at the rim.',
 'bands': 'Blue bands round the silver bell, closer together where it flares.',
 'checker_rim': 'A royal blue horn with a black and white checker band round the rim.',
 'flames': 'Blue flames licking back from the rim over a black horn.',
 'stars': 'A royal blue bell scattered with white stars.',
 'sparkle': 'Royal blue metal flake with light blue and white sparkles on the bell.',
}
FAV = {'blue_bell', 'blue_slides', 'black_blue', 'brass_blue', 'gold_trim', 'white_corps', 'silver_to_blue', 'glowing_bell', 'checker_rim', 'stars'}
INTRO = ('__COUNT__ ways to bring the Mellophone\'s royal blue <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real marching mellophone. '
         'It is plain silver today, and the game sees it from the side, so the big bell flare carries most of the colour; the tubing loops, the three valves and the inside of the bell '
         '(it shows as the ball sways) carry the rest. Black, white, navy, brass and gold come in as a third tone.')
MIX = 'ML7 with the checker rim of ML15'
REFSUB = 'The Mellophone today, and the Snare Drum design you picked.'
TODAY = dict(title='Mellophone today', note='Plain silver plate all over, with white valve buttons.')
REF = dict(code='SN6', title='Snare Drum, Blackout hardware', note='Your pick for the Snare Drum: the pink sparkle shell with black hoops, lugs and rods.')
SEARCH = 'A review page of 18 colour designs for the Mellophone fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'MELLOPHONE'
WIDE = True
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today', 'probe'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
