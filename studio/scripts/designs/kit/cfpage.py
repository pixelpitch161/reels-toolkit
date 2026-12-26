"""The Contrabassoon page: which designs, in what order, with what words."""
from cf1 import *
PREFIX = 'CF'; TITLE = 'Contrabassoon Colour Designs'; OUTDIR = S + '/cfpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('red_bell', 'Red bell'), ('red_bends', 'Red bends and bell'), ('red_rings', 'Red rings'), ('two_red_pipes', 'Two red pipes'),
                       ('red_lacquer', 'Red lacquer')]),
 ('With a third tone', [('black_red', 'Black and red'), ('black_gold_red', 'Black, gold and red'), ('ivory_red', 'Ivory and red'),
                        ('gold_and_maple', 'Gold and maple'), ('gunmetal_red', 'Red and gunmetal'), ('red_and_navy', 'Red and navy'),
                        ('glowing_rings', 'Glowing rings')]),
 ('Fades', [('rising_red', 'Rising red'), ('red_to_black', 'Red to black'), ('organ_pipes', 'Organ pipes'), ('molten_bell', 'Molten bell')]),
 ('Patterns and decals', [('bands', 'Red bands'), ('racing_stripe', 'Racing stripes'), ('candy_stripes', 'Candy stripes'),
                          ('barber_pole', 'Barber poles'), ('checker_band', 'Checkered band'), ('chevrons', 'Chevrons'), ('flames', 'Flames'),
                          ('scales', 'Ruby scales')]),
]
NOTES = {
 'red_bell': 'The smallest change: only the silver bell hanging from the right tube turns deep red.',
 'red_bends': 'The silver U-bends and the bell turn red, the maple tubes stay as they are.',
 'red_rings': 'Every silver ring round the four tubes turns red, with a red flare.',
 'two_red_pipes': 'The second and fourth tubes and the bell in bright red, the others in maple.',
 'red_lacquer': 'Deep red lacquer over all the wood, the silver kept.',
 'black_red': 'Black tubes with red bends and a red bell, silver keys.',
 'black_gold_red': 'Black tubes, gold keywork and bends, red rings and a red flare.',
 'ivory_red': 'Ivory tubes with red rings, red bends and a red bell.',
 'gold_and_maple': 'The maple kept, with gold metalwork, red rings and a red flare.',
 'gunmetal_red': 'Bright red tubes with gunmetal bends, keys and bell.',
 'red_and_navy': 'Tubes in red and navy turn by turn, with a red bell.',
 'glowing_rings': 'A black horn whose rings and flare glow red, gunmetal bell and bends.',
 'rising_red': 'Maple at the top warming into red towards the floor.',
 'red_to_black': 'Red at the foot fading to black at the top, with black bends.',
 'molten_bell': 'A black horn with a bell glowing like molten metal, hottest at the rim.',
 'organ_pipes': 'Four reds from deep to scarlet, left to right, like organ pipes.',
 'bands': 'Wide red bands between the silver rings, maple in between.',
 'racing_stripe': 'Black tubes, each with a red racing stripe edged in white down its front.',
 'candy_stripes': 'Red and white stripes slanting across all four tubes.',
 'barber_pole': 'Each tube twisted with red and white like a barber pole.',
 'checker_band': 'A black horn with a red and ivory checkered band round the middle.',
 'chevrons': 'Red chevrons pointing up the black tubes.',
 'flames': 'Red flames climbing the black tubes from the floor.',
 'scales': 'Ruby scales over all four tubes, with gold metalwork.',
}
FAV = {'red_bell', 'red_lacquer', 'black_red', 'black_gold_red', 'ivory_red', 'organ_pipes', 'molten_bell', 'bands', 'racing_stripe', 'candy_stripes'}
INTRO = ('__COUNT__ ways to bring the Contrabassoon\'s deep red <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its dark maple and silver. '
         'Designs follow the real instrument: four tall tubes standing side by side, the U-bends that join them, the silver rings round every tube and the bell hanging down on the right. '
         'Black, ivory, gold, gunmetal and navy come in as a third tone.')
MIX = 'CF6 with the racing stripes of CF18'
REFSUB = 'The Contrabassoon today, and the Bass Trumpet design you picked.'
TODAY = dict(title='Contrabassoon today', note='Dark maple tubes with silver bends, rings and bell. Its deep red only tints the glass of the ball.')
REF = dict(code='BT16', title='Bass Trumpet, Valkyrie wing', note='Your pick for the Bass Trumpet: a white Valkyrie wing on a fire-orange bell.')
SEARCH = 'A review page of 24 colour designs for the Contrabassoon fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'CONTRABASSOON'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
