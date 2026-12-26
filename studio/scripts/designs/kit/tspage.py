"""The Tenor Sax page: which designs, in what order, with what words."""
from ts1 import *
PREFIX = 'TS'; TITLE = 'Tenor Sax Colour Designs'; OUTDIR = S + '/tspage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('orange_cups', 'Orange key cups'), ('orange_bell', 'Orange bell'), ('orange_neck', 'Orange neck'), ('orange_keywork', 'Orange keywork'),
                       ('orange_boot', 'Orange boot'), ('orange_lacquer', 'Orange lacquer')]),
 ('With a third tone', [('black_orange', 'Black and orange'), ('creamsicle', 'Creamsicle'), ('silver_orange', 'Silver and orange'), ('tuxedo', 'Tuxedo'),
                        ('tobacco', 'Tobacco and orange'), ('orange_teal', 'Orange and teal'), ('lantern', 'Lantern')]),
 ('Fades', [('tobacco_burst', 'Tobacco burst'), ('bell_fire', 'Fire in the bell'), ('black_fade', 'Orange to black')]),
 ('Patterns and decals', [('seventies', 'Seventies stripes'), ('racing_stripes', 'Racing stripes'), ('checker', 'Checkerboard'), ('leopard', 'Leopard'),
                          ('basketball', 'Basketball'), ('honeycomb', 'Honeycomb'), ('halftone', 'Halftone dots')]),
]
NOTES = {
 'orange_cups': 'The smallest change: the key cups down the body are orange on today\'s dark gold.',
 'orange_bell': 'The bell flare is orange inside and out, with a deeper orange ring at its base.',
 'orange_neck': 'The curved neck at the top is orange.',
 'orange_keywork': 'Orange key rods and bell guard with pale orange pearl touches.',
 'orange_boot': 'The U-bend at the foot is dipped in orange, edged with black rings.',
 'orange_lacquer': 'Orange lacquer all over the horn, with the keys left in gold.',
 'black_orange': 'Black lacquer with orange key cups and an orange bell inside.',
 'creamsicle': 'A cream horn with orange key cups, rings and bell.',
 'silver_orange': 'Silver plate with orange rings, orange pearls and an orange bell inside.',
 'tuxedo': 'Black with white rings and pearls, and an orange bell inside like a pocket square.',
 'tobacco': 'Dark tobacco brown with orange rings and an orange bell inside.',
 'orange_teal': 'Orange lacquer with teal key cups, a teal bell and white rings.',
 'lantern': 'Dark brown with glowing yellow key cups and a warm, lit-up bell.',
 'tobacco_burst': 'Dark tobacco at the foot burning up through orange to gold at the neck, like a sunburst finish.',
 'bell_fire': 'The bell glows like a furnace, hot yellow at the rim and orange down the tube.',
 'black_fade': 'Orange at the foot fading up into black at the neck.',
 'seventies': 'Yellow, orange, rust and brown bands round the horn, split by cream stripes.',
 'racing_stripes': 'Orange with a black and white racing stripe running down the front.',
 'checker': 'Orange and black checks round the body, with a black bell outside.',
 'leopard': 'Pale orange leopard print with dark rosettes.',
 'basketball': 'Pebbled orange with black seams round the body and a black neck.',
 'honeycomb': 'Orange hexagon cells outlined in black.',
 'halftone': 'Orange comic-book dots, small at the top, growing to solid at the foot.',
}
FAV = {'orange_cups', 'orange_lacquer', 'black_orange', 'creamsicle', 'tuxedo', 'lantern', 'tobacco_burst', 'bell_fire', 'seventies', 'racing_stripes'}
INTRO = ('__COUNT__ ways to bring the Tenor Sax\'s orange <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its dark gold vintage lacquer. '
         'Designs follow the real horn: the body tube with its row of key cups, the U-bend at the foot, the bell, '
         'the curved neck, the rings, pearls and keywork. '
         'Black, white, cream, silver, brown and one teal come in as a third tone.')
MIX = 'TS7 with the white rings of TS10'
REFSUB = 'The Tenor Sax today, and the Alto Sax design you picked.'
TODAY = dict(title='Tenor Sax today', note='Dark gold vintage lacquer with gold key cups and pearl touches. Its orange only tints the glass of the ball.')
REF = dict(code='AS10', title='Alto Sax, Silver and violet', note='Your pick for the Alto Sax: silver plate with a violet neck and a violet bell.')
SEARCH = 'A review page of 23 colour designs for the Tenor Sax fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'TENOR SAX'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
