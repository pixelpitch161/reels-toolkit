"""The Baritone Horn page: which designs, in what order, with what words."""
from bh1 import *
PREFIX = 'BH'; TITLE = 'Baritone Horn Colour Designs'; OUTDIR = S + '/bhpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('wine_bell', 'Wine bell'), ('wine_inside', 'Wine flare'), ('wine_tubing', 'Wine tubing'), ('wine_valves', 'Wine valves'),
                       ('brass_trim', 'Wine with brass trim'), ('silver_wine', 'Silver and wine')]),
 ('With a third tone', [('black_wine_gold', 'Black, wine and gold'), ('white_wine', 'White and wine'), ('rose_gold_wine', 'Rose gold and wine'),
                        ('gunmetal_wine', 'Gunmetal and wine')]),
 ('Fades', [('blush_bell', 'Blushing bell'), ('rising_wine', 'Rising wine'), ('wine_to_black', 'Black to wine'), ('glowing_bell', 'Glowing bell')]),
 ('Patterns and decals', [('sunburst', 'Sunburst'), ('bell_bands', 'Bell bands'), ('spiral', 'Spiral bell'), ('grapevine', 'Grapevine'),
                          ('racing_stripe', 'Racing stripe')]),
]
NOTES = {
 'wine_bell': 'The real horn\'s brass brought back, with the whole bell in wine.',
 'wine_inside': 'A brass horn whose flare and the inside of the bell are wine.',
 'wine_tubing': 'Brass bell and valves with the long bow and slides in wine.',
 'wine_valves': 'Brass with wine valves and a wine flare, silver slides.',
 'brass_trim': 'Today\'s all-wine horn with a brass flare, brass valve caps and brass trim.',
 'silver_wine': 'Silver plate with a wine bell.',
 'black_wine_gold': 'A black horn with a gold rim and caps and a wine flare.',
 'white_wine': 'A white horn with a wine flare, wine valve bottoms and brass caps.',
 'rose_gold_wine': 'Rose gold with a wine bell.',
 'gunmetal_wine': 'Gunmetal grey with wine valves and a berry flare.',
 'blush_bell': 'A brass horn whose bell blushes into wine towards the rim.',
 'rising_wine': 'Brass at the bottom bow rising through rose into wine at the bell.',
 'wine_to_black': 'A black horn whose bell turns wine towards the rim, gold flare and caps.',
 'glowing_bell': 'A black horn with a bell glowing pink-wine from inside.',
 'sunburst': 'Wine and brass rays fanning round the inside of the bell.',
 'bell_bands': 'Wine bands round the brass bell, wine flare.',
 'spiral': 'A wine spiral winding up the brass bell.',
 'grapevine': 'A vine with bunches of grapes climbing the brass bell, for its wine colour.',
 'racing_stripe': 'A black horn with a wine racing stripe edged in white down the bell and bow.',
}
FAV = {'wine_bell', 'wine_inside', 'brass_trim', 'silver_wine', 'black_wine_gold', 'white_wine', 'blush_bell', 'glowing_bell', 'sunburst', 'grapevine'}
INTRO = ('__COUNT__ ways to bring the Baritone Horn\'s wine <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real horn. '
         'Today the whole model is painted wine, so these designs bring back brass or silver and put the wine where it counts: the tall bell and its inside, the long bow, the slides and the three valves. '
         'Black, white, gold, rose gold and gunmetal come in as a third tone.')
MIX = 'BH1 with the sunburst of BH15'
REFSUB = 'The Baritone Horn today, and the English Horn design you picked.'
TODAY = dict(title='Baritone Horn today', note='The whole horn is painted wine, the same as its fighter colour, with silver valve caps.')
REF = dict(code='EH5', title='English Horn, Black and mauve', note='Your pick for the English Horn: a black body with a mauve bell and pale mauve rings and key cups.')
SEARCH = 'A review page of 19 colour designs for the Baritone Horn fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BARITONE HORN'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
