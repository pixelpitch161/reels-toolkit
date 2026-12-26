"""The Alto Sax page: which designs, in what order, with what words."""
from as1 import *
PREFIX = 'AS'; TITLE = 'Alto Sax Colour Designs'; OUTDIR = S + '/aspage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('violet_cups', 'Violet key cups'), ('violet_bell', 'Violet bell'), ('violet_neck', 'Violet neck'), ('violet_pearls', 'Violet pearls'),
                       ('violet_bell_tube', 'Violet bell section'), ('violet_lacquer', 'Violet lacquer')]),
 ('With a third tone', [('gunmetal', 'Gunmetal'), ('royal', 'Royal violet and gold'), ('white_violet', 'White and violet'), ('silver_violet', 'Silver and violet'),
                        ('black_violet_keys', 'Black with violet bell'), ('half_split', 'Violet body, black bell')]),
 ('Fades', [('violet_to_pink', 'Violet to pink'), ('ultraviolet', 'Ultraviolet'), ('brass_to_violet', 'Brass to violet'), ('dusk', 'Dusk')]),
 ('Patterns and decals', [('galaxy', 'Galaxy'), ('lightning', 'Lightning'), ('zebra', 'Zebra'), ('harlequin', 'Harlequin'),
                          ('piano_band', 'Piano band'), ('lava', 'Lava lamp'), ('neon_rings', 'Neon rings'), ('scales', 'Dragon scales')]),
]
NOTES = {
 'violet_cups': 'The smallest change: the key cups down the body are violet on today\'s brass.',
 'violet_bell': 'The bell flare and its rim are violet, inside and out.',
 'violet_neck': 'The curved neck at the top is violet.',
 'violet_pearls': 'Lilac pearl touches with violet key rods.',
 'violet_bell_tube': 'The whole bell section, from the bow up to the rim, is violet.',
 'violet_lacquer': 'Violet lacquer all over the horn, with the keys left in brass, like a coloured-lacquer sax.',
 'gunmetal': 'A gunmetal grey horn with violet key cups, bell inside and pale violet rings.',
 'royal': 'Deep violet lacquer with gold key cups, gold rings and a gold bell inside.',
 'white_violet': 'A white horn with violet key cups, rods and bell inside.',
 'silver_violet': 'Silver plate with a violet neck and a violet bell.',
 'black_violet_keys': 'Black lacquer with violet rings, a violet bell inside and lilac pearls.',
 'half_split': 'A violet body and neck with a black bell section and white rings.',
 'violet_to_pink': 'Deep violet at the foot fading to hot pink at the neck.',
 'ultraviolet': 'The whole horn glows violet, as if under a blacklight.',
 'brass_to_violet': 'Brass at the top fading down into violet at the foot.',
 'dusk': 'Plum at the foot rising through violet to a warm peach at the neck.',
 'galaxy': 'Deep plum and violet swirls scattered with glowing stars.',
 'lightning': 'Glowing violet lightning bolts crackle up a black horn.',
 'zebra': 'Black zebra stripes on violet, with a black bell inside.',
 'harlequin': 'Violet and black harlequin diamonds round the body.',
 'piano_band': 'A band of piano keys wraps the bell section between violet stripes.',
 'lava': 'Pink lava-lamp blobs float in deep violet.',
 'neon_rings': 'Thin glowing violet rings round a black horn, like neon tubes.',
 'scales': 'Violet dragon scales, pale at the tips, covering the body.',
}
FAV = {'violet_cups', 'violet_lacquer', 'gunmetal', 'royal', 'white_violet', 'violet_to_pink', 'ultraviolet', 'galaxy', 'lightning', 'neon_rings'}
INTRO = ('__COUNT__ ways to bring the Alto Sax\'s violet <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its lacquered brass. '
         'Designs follow the real horn: the body tube with its row of key cups, the U-bend at the foot, the bell that faces you, '
         'the curved neck, the rings, pearls and keywork. Coloured lacquers and plated finishes like these are real options on saxophones. '
         'Black, white, silver, gunmetal and gold come in as a third tone.')
MIX = 'AS13 with the gold keys of AS8'
REFSUB = 'The Alto Sax today, and the Bari Sax design you picked.'
TODAY = dict(title='Alto Sax today', note='Plain lacquered brass with brass key cups and pearl touches. Its violet only tints the glass of the ball.')
REF = dict(code='BR16', title='Bari Sax, Black to coral', note='Your pick for the Bari Sax: black at the top fading down to coral at the foot.')
SEARCH = 'A review page of 24 colour designs for the Alto Sax fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'ALTO SAX'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
