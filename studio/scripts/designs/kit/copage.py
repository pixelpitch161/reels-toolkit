"""The Cornet page: which designs, in what order, with what words."""
from co1 import *
PREFIX = 'CO'; TITLE = 'Cornet Colour Designs'; OUTDIR = S + '/copage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('rose_bell', 'Rose bell'), ('rose_rim', 'Rose rim'), ('rose_wrap', 'Rose wrap'), ('rose_brass_bell', 'Rose with a brass bell')]),
 ('With a third tone', [('silver_rose', 'Silver and rose'), ('black_rose', 'Black and rose'), ('cream_rose', 'Cream and rose'), ('rose_gold', 'Rose and gold'),
                        ('wine_rose', 'Wine and rose'), ('navy_rose', 'Navy, brass and rose')]),
 ('Fades', [('brass_to_rose', 'Brass to rose'), ('blush', 'Blush'), ('black_to_rose', 'Black to rose'), ('sunset', 'Sunset')]),
 ('Patterns and decals', [('candy_stripe', 'Candy stripe'), ('checker_rim', 'Checker rim'), ('polka', 'Polka dots'), ('sparkle', 'Metal flake')]),
]
NOTES = {
 'rose_bell': 'Brass horn with the bell in rose lacquer.',
 'rose_rim': 'Brass with a rose band round the rim and rose buttons.',
 'rose_wrap': 'Brass bell and valves, with all the tubing wrapped round them in rose.',
 'rose_brass_bell': 'Turned round: a rose horn with a bright brass bell.',
 'silver_rose': 'Silver plate with a rose bell.',
 'black_rose': 'A black horn with a rose bell and rose buttons.',
 'cream_rose': 'A cream horn with rose valves, buttons and rim.',
 'rose_gold': 'Rose all over with gold valves and rim, pearl buttons.',
 'wine_rose': 'Deep wine tubing and valves with a rose bell and brass caps.',
 'navy_rose': 'Navy tubing and valves, a brass bell and a rose rim.',
 'brass_to_rose': 'The bell fades from brass at the valves to rose at the rim.',
 'blush': 'A rose horn whose bell fades to pale blush at the rim.',
 'black_to_rose': 'Black from the mouthpiece fading into a rose bell.',
 'sunset': 'Brass at the mouthpiece warming through rose to deep wine at the rim.',
 'candy_stripe': 'A rose and white stripe spiralling down the bell like a candy cane.',
 'checker_rim': 'A rose horn with a black and white checker rim and silver caps.',
 'polka': 'White polka dots on a rose bell.',
 'sparkle': 'Rose metal flake with pale pink and white sparkles on the bell.',
}
FAV = {'rose_bell', 'rose_wrap', 'black_rose', 'rose_gold', 'wine_rose', 'brass_to_rose', 'sunset', 'candy_stripe', 'checker_rim', 'polka'}
INTRO = ('__COUNT__ ways to bring the Cornet\'s rose pink <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real cornet. '
         'It is lacquered brass today and the game sees it from the side, so the bell carries most of the colour, and the tubing wrapped round the three valves carries the rest. '
         'Black, white, cream, silver, wine, navy and gold come in as a third tone.')
MIX = 'CO6 with the candy stripe of CO15'
REFSUB = 'The Cornet today, and the Flugelhorn design you picked.'
TODAY = dict(title='Cornet today', note='Lacquered brass all over, with pearl valve buttons.')
REF = dict(code='FH17', title='Flugelhorn, Camo', note='Your pick for the Flugelhorn: sage, forest and olive camouflage over the whole horn.')
SEARCH = 'A review page of 18 colour designs for the Cornet fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'CORNET'
WIDE = True
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
