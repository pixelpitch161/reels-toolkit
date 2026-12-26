"""The Ophicleide page: which designs, in what order, with what words."""
from op1 import *
PREFIX = 'OP'; TITLE = 'Ophicleide Colour Designs'; OUTDIR = S + '/oppage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('olive_keys', 'Olive keys'), ('olive_bell', 'Olive bell'), ('olive_bow', 'Olive bow and crook'), ('olive_lacquer', 'Olive lacquer')]),
 ('With a third tone', [('black_olive', 'Black and olive'), ('silver_olive', 'Silver and olive'), ('ivory_olive', 'Ivory and olive'),
                        ('olive_gold', 'Olive and gold'), ('verdigris', 'Verdigris'), ('navy_olive', 'Navy and olive'), ('copper_olive', 'Copper and olive')]),
 ('Fades', [('tarnish', 'Tarnish'), ('black_to_olive', 'Black to olive'), ('glowing_bell', 'Glowing bell')]),
 ('Patterns and decals', [('serpent_scales', 'Serpent scales'), ('bell_bands', 'Bell bands'), ('checker_bell', 'Checkered bell'), ('stripes', 'Stripes')]),
]
NOTES = {
 'olive_keys': 'The tarnished brass polished bright, with the big octagonal key plates in olive.',
 'olive_bell': 'Polished brass with the tall bell in olive.',
 'olive_bow': 'Polished brass with the bottom bow, the crook and the key plates in olive.',
 'olive_lacquer': 'Olive lacquer over the whole horn, bright brass keys.',
 'black_olive': 'A black horn with olive key plates and gold keywork and rim.',
 'silver_olive': 'Silver plate with olive key plates and an olive rim.',
 'ivory_olive': 'An ivory horn with olive key plates, bow and crook, brass keywork.',
 'olive_gold': 'Deep olive with gold key plates and keywork.',
 'verdigris': 'An old horn gone green with age, with olive-gold keys.',
 'navy_olive': 'A navy horn with pale olive key plates and gold keywork.',
 'copper_olive': 'Copper with olive key plates and brass keywork.',
 'tarnish': 'Bright brass at the rim tarnishing into dark olive towards the foot.',
 'black_to_olive': 'A black horn whose bell turns olive towards the rim, gold keys.',
 'glowing_bell': 'A black horn whose bell glows olive gold from inside.',
 'serpent_scales': 'It is the keyed serpent, so olive serpent scales cover the bell and branch.',
 'bell_bands': 'Olive bands round the polished brass bell.',
 'checker_bell': 'An olive and black checkered bell on a black horn, gold keys.',
 'stripes': 'Olive and brass stripes running up the bell, black key plates.',
}
FAV = {'olive_keys', 'olive_bell', 'olive_lacquer', 'black_olive', 'silver_olive', 'verdigris', 'tarnish', 'glowing_bell', 'serpent_scales', 'checker_bell'}
INTRO = ('__COUNT__ ways to bring the Ophicleide\'s dark olive gold <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its tarnished brass. '
         'Its colour is almost the brass it is made of today, so these designs polish the brass up bright and put the olive where it shows: the tall bell, the big octagonal key plates, the bottom bow and the crook. '
         'Black, silver, ivory, verdigris green, navy and copper come in as a third tone.')
MIX = 'OP5 with the serpent scales of OP15'
REFSUB = 'The Ophicleide today, and the Baritone Horn design you picked.'
TODAY = dict(title='Ophicleide today', note='Dull tarnished brass, almost the same olive gold as its fighter colour, with silver hinges.')
REF = dict(code='BH19', title='Baritone Horn, Racing stripe', note='Your pick for the Baritone Horn: a black horn with a wine flare and a wine racing stripe edged in white.')
SEARCH = 'A review page of 18 colour designs for the Ophicleide fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'OPHICLEIDE'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
