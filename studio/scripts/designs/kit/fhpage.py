"""The Flugelhorn page: which designs, in what order, with what words."""
from fh1 import *
PREFIX = 'FH'; TITLE = 'Flugelhorn Colour Designs'; OUTDIR = S + '/fhpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('sage_bell', 'Sage bell'), ('sage_rim', 'Sage rim'), ('sage_loop', 'Sage loop'), ('sage_brass_bell', 'Sage with a brass bell')]),
 ('With a third tone', [('rose_bell', 'Rose brass bell'), ('forest_brass', 'Forest and brass'), ('black_sage', 'Black and sage'), ('silver_sage', 'Silver and sage'),
                        ('sage_gold', 'Sage and gold'), ('cream_sage', 'Cream and sage')]),
 ('Fades', [('brass_to_sage', 'Brass to sage'), ('forest_to_mint', 'Forest to mint'), ('black_to_sage', 'Black to sage'), ('verdigris', 'Verdigris')]),
 ('Patterns and decals', [('bands', 'Sage bands'), ('checker_rim', 'Checker rim'), ('camo', 'Camo'), ('flames', 'Flames')]),
]
NOTES = {
 'sage_bell': 'Brass horn with the whole widening bell in sage lacquer.',
 'sage_rim': 'Brass with a sage band round the rim and sage buttons.',
 'sage_loop': 'Brass bell and valves, with the long oval loop and leadpipe in sage.',
 'sage_brass_bell': 'Turned round: a sage horn with a bright brass bell.',
 'rose_bell': 'A sage horn with a rose brass (copper) bell, as many real flugelhorns have.',
 'forest_brass': 'Deep forest green tubing and valves, a sage bell and a brass rim.',
 'black_sage': 'A black horn with a sage bell and sage buttons.',
 'silver_sage': 'Silver plate with a sage bell.',
 'sage_gold': 'Sage all over with gold valves, buttons and rim.',
 'cream_sage': 'A cream horn with sage valves, buttons and a darker sage rim.',
 'brass_to_sage': 'The bell fades from brass at the valves to sage at the rim.',
 'forest_to_mint': 'Deep forest green at the mouthpiece brightening to pale mint at the rim.',
 'black_to_sage': 'Black from the mouthpiece fading into a sage bell.',
 'verdigris': 'Brass gone green with age: a sage patina creeping over the bell and tubing.',
 'bands': 'Sage bands round the brass bell, closer together where it flares.',
 'checker_rim': 'A sage horn with a black and white checker rim and silver caps.',
 'camo': 'Sage, forest and olive camouflage over the whole horn.',
 'flames': 'Sage flames licking back from the rim over a black horn.',
}
FAV = {'sage_bell', 'sage_loop', 'rose_bell', 'forest_brass', 'black_sage', 'sage_gold', 'brass_to_sage', 'verdigris', 'checker_rim', 'camo'}
INTRO = ('__COUNT__ ways to bring the Flugelhorn\'s sage green <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real flugelhorn. '
         'It is lacquered brass today and the game sees it from the side, so the long widening bell carries most of the colour, and the oval loop and the three valves carry the rest. '
         'Black, cream, silver, forest green, gold and copper come in as a third tone.')
MIX = 'FH5 with the checker rim of FH16'
REFSUB = 'The Flugelhorn today, and the Mellophone design you picked.'
TODAY = dict(title='Flugelhorn today', note='Lacquered brass all over, with a silver mouthpiece.')
REF = dict(code='ML7', title='Mellophone, Gold trim', note='Your pick for the Mellophone: royal blue with gold valves, buttons, bell rim and inside.')
SEARCH = 'A review page of 18 colour designs for the Flugelhorn fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'FLUGELHORN'
WIDE = True
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
