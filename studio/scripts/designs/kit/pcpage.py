"""The Piccolo page: which designs, in what order, with what words."""
from pc1 import *
PREFIX = 'PC'; TITLE = 'Piccolo Colour Designs'; OUTDIR = S + '/pcpage'; WIDE = True
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('butter_keys', 'Butter keys'), ('yellow_fittings', 'Yellow fittings'), ('yellow_metal', 'Yellow metal'), ('yellow_head', 'Yellow head joint'),
                       ('yellow_body', 'Yellow body'), ('butter', 'Butter'), ('inverted', 'Inverted'), ('boxwood', 'Boxwood')]),
 ('With a third tone', [('gold_trim', 'Gold trim'), ('ivory', 'Ivory'), ('silver_tube', 'Silver piccolo'), ('tuxedo', 'Tuxedo'), ('neon', 'Neon'), ('graphite', 'Graphite'),
                        ('split', 'Split'), ('glass', 'Yellow glass')]),
 ('Fades', [('sunrise', 'Sunrise'), ('fuse', 'Lit fuse'), ('honey', 'Honey'), ('glow_keys', 'Glowing keys')]),
 ('Patterns and decals', [('bee', 'Bumblebee'), ('hazard', 'Hazard tape'), ('candy', 'Lemon candy'), ('pencil', 'Pencil'), ('bolt', 'Lightning'), ('checker', 'Chequered flag'),
                          ('fireflies', 'Fireflies'), ('shattered', 'Shattered glass')]),
]
NOTES = {
 'butter_keys': 'The smallest change. The seven key cups and their arms are butter yellow on the black wood. The rest stays silver.',
 'yellow_fittings': 'The crown, the lip plate and the rings at the joints and the foot are butter yellow. The keys stay silver.',
 'yellow_metal': 'Every metal part is a pale yellow metal instead of silver: keys, rings, crown and lip plate, all still shining as metal does.',
 'yellow_head': 'The head joint, from the crown to the tenon ring, is butter-yellow enamel. The body stays black wood.',
 'yellow_body': 'The reverse: a black head joint and a butter-yellow body under the silver keys.',
 'butter': 'The whole tube in butter-yellow enamel with all the silver fittings as they are.',
 'inverted': 'The piccolo turned inside out: a yellow tube with black keys, black rings, a black crown and a black lip plate.',
 'boxwood': 'Old piccolos and fifes were made of boxwood, a honey-yellow wood. Here with a grain, black horn rings, an ivory lip plate and silver keys.',
 'gold_trim': 'Black wood with real gold rings, crown and lip plate, and butter-yellow keys.',
 'ivory': 'An ivory tube with black rings, crown and lip plate, and butter-yellow keys.',
 'silver_tube': 'Many piccolos are all metal. A silver tube with butter-yellow keys and lip plate.',
 'tuxedo': 'A white head joint on a black body, with a black crown and lip plate and butter-yellow keys.',
 'neon': 'A black piccolo traced in light. Every ring, the crown, the lip plate, the mouth hole and the keys glow yellow.',
 'graphite': 'Dark graphite metal with glowing white rings, crown and lip plate, and butter-yellow keys.',
 'split': 'Cut along its length: yellow on the side facing you and on top, black wood underneath, so it reads as two colours wherever it turns.',
 'glass': 'A tube of pale yellow glass with a bright white shine along the top and deeper amber at its edges, with silver keys. A nod to the Piccolo\'s glass-floor special.',
 'sunrise': 'Black wood at the head, and the body brightens toward the foot through red and orange to yellow and cream, like the sun coming up.',
 'fuse': 'A black piccolo burning like a fuse: the foot end glows white-hot and cools through yellow, orange and red to black.',
 'honey': 'Honey poured over the crown, coating the head and running down the black wood in drips of different lengths, with honey-gold rings.',
 'glow_keys': 'Each key glows, and its light spills onto the black wood round it in a soft yellow pool.',
 'bee': 'Yellow and black bands down the body like a bumblebee, with black keys and a white lip plate.',
 'hazard': 'Yellow and black hazard stripes wound round the body, with black keys and yellow rings.',
 'candy': 'Yellow and white stripes spiral from crown to foot like a lemon candy stick, with black fittings and keys.',
 'pencil': 'A yellow pencil: a pink eraser for the crown, a silver ferrule, and a sharpened wooden foot with a graphite tip.',
 'bolt': 'A yellow lightning bolt with a white-hot core zigzags down the black wood from crown to foot.',
 'checker': 'A black and white chequered head joint on a yellow body, like the flag at the finish line. Black keys and fittings.',
 'fireflies': 'Small yellow lights with soft glows scattered over the black wood, like fireflies at night.',
 'shattered': 'Black wood cracked all over like broken glass, with yellow light shining through every crack, and yellow keys. A nod to the glass-floor special.',
}
FAV = {'butter_keys', 'boxwood', 'gold_trim', 'neon', 'fuse', 'honey', 'hazard', 'pencil', 'bolt', 'shattered'}
INTRO = ('__COUNT__ ways to bring the Piccolo\'s butter yellow <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural black wood and silver. '
         'The Piccolo is a short wooden tube: a head joint with the crown and the lip plate, a ring where it joins the body, and the body with its row of seven keys and a ring at the foot. '
         'Yellow on black is a strong pair, so most designs keep some black, and white, ivory, gold and silver join in as third tones. '
         'The Piccolo is thicker than the Flute, about 3 pixels wide in the fight ball, so designs with lots of black or bright yellow show there too. A yellow tube is close to the yellow-tinted ball, so it reads less in the ball than on the VS card.')
MIX = 'PC1 with the gold rings of PC9'
REFSUB = 'The Piccolo today, and the Timpani design you picked.'
TODAY = dict(title='Piccolo today', note='Black grenadilla wood with silver keys and fittings. Its butter yellow only tints the glass of the ball.')
REF = dict(code='TI11', title='Timpani, Tempered steel', note='Your pick for the Timpani: the kettle shades like tempered steel, from blue at the bottom through purple and straw to copper at the collar.')
SEARCH = 'A review page of 28 colour designs for the Piccolo fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
