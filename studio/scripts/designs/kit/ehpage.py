"""The English Horn page: which designs, in what order, with what words."""
from eh1 import *
PREFIX = 'EH'; TITLE = 'English Horn Colour Designs'; OUTDIR = S + '/ehpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('mauve_bell', 'Mauve bell'), ('mauve_body', 'Mauve body'), ('mauve_lacquer', 'Mauve lacquer')]),
 ('With a third tone', [('silver_mauve', 'Silver and mauve'), ('black_mauve', 'Black and mauve'), ('gold_mauve', 'Gold and mauve'),
                        ('rose_gold', 'Rose gold'), ('white_mauve', 'White and mauve'), ('twilight', 'Twilight'), ('plum_orchid', 'Plum and orchid')]),
 ('Fades', [('dusk_fade', 'Dusk fade'), ('evening_sky', 'Evening sky'), ('mauve_to_cream', 'Mauve to cream'), ('glowing_bell', 'Glowing bell')]),
 ('Patterns and decals', [('love_bell', 'Love bell'), ('polka_bell', 'Polka-dot bell'), ('joints', 'Mauve joints'), ('spiral', 'Spiral'),
                          ('harlequin', 'Harlequin')]),
]
NOTES = {
 'mauve_bell': 'The smallest change: only the round bulb bell turns mauve.',
 'mauve_body': 'The long body in mauve, the dark wood bell kept.',
 'mauve_lacquer': 'Deep mauve over the whole body and bell, pale mauve rings.',
 'silver_mauve': 'A mauve body with true silver keys, rings and bocal in place of the pinkish silver.',
 'black_mauve': 'A black body with a mauve bell, pale mauve rings and key cups.',
 'gold_mauve': 'Deep mauve with gold keys, rings and bocal.',
 'rose_gold': 'The dark wood kept, with rose-gold keywork and a mauve bell.',
 'white_mauve': 'A white body with a mauve bell, mauve rings and mauve key cups.',
 'twilight': 'A twilight-blue body with a mauve bell and silver keys.',
 'plum_orchid': 'Dark plum with a bright orchid bell, rings and key cups.',
 'dusk_fade': 'Mauve at the bell fading into the dark wood towards the reed.',
 'evening_sky': 'Orchid at the bell, through mauve and dusk to navy at the top, like an evening sky.',
 'mauve_to_cream': 'Mauve at the bell lightening to cream at the top, with gold keys.',
 'glowing_bell': 'A black horn whose bulb bell glows mauve, white hot at the rim.',
 'love_bell': 'Its bulb bell is called a love bell, so a white heart sits on a mauve bell.',
 'polka_bell': 'White polka dots on a mauve bell, deep mauve body.',
 'joints': 'Mauve and dark wood sections taking turns up the body.',
 'spiral': 'A mauve and black spiral winding up the body.',
 'harlequin': 'Mauve and plum diamonds over body and bell, with gold keys.',
}
FAV = {'mauve_bell', 'mauve_lacquer', 'silver_mauve', 'black_mauve', 'rose_gold', 'twilight', 'evening_sky', 'glowing_bell', 'love_bell', 'spiral'}
INTRO = ('__COUNT__ ways to bring the English Horn\'s dusk mauve <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its dark wood and pinkish-silver keys. '
         'Designs follow the real instrument: the long slim body, the round bulb bell at the bottom, the rings and the bent bocal. '
         'Black, white, silver, gold, rose gold, plum and twilight blue come in as a third tone.')
MIX = 'EH5 with the love bell of EH15'
REFSUB = 'The English Horn today, and the Contrabassoon design you picked.'
TODAY = dict(title='English Horn today', note='Dark wood with pinkish-silver keys and a round bulb bell. Its mauve only tints the keys and the glass of the ball.')
REF = dict(code='CF5', title='Contrabassoon, Red lacquer', note='Your pick for the Contrabassoon: deep red lacquer over the maple tubes, silver kept.')
SEARCH = 'A review page of 19 colour designs for the English Horn fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'ENGLISH HORN'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
