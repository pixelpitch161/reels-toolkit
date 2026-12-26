"""The Bari Sax page: which designs, in what order, with what words."""
from bs1 import *
PREFIX = 'BR'; TITLE = 'Bari Sax Colour Designs'; OUTDIR = S + '/bspage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('coral_cups', 'Coral key cups'), ('coral_bell', 'Coral bell'), ('coral_neck', 'Coral neck'), ('coral_rings', 'Coral rings'),
                       ('coral_bow', 'Coral bow'), ('coral_body', 'Coral lacquer')]),
 ('With a third tone', [('black_coral', 'Black and coral'), ('silver_coral', 'Silver and coral'), ('white_coral', 'White with coral neck'),
                        ('two_tone', 'Two-tone'), ('black_keys', 'Black keys'), ('cream_coral', 'Cream and coral')]),
 ('Fades', [('coral_dip', 'Coral dip'), ('sunset_rise', 'Sunset'), ('bell_glow', 'Glowing bell'), ('black_to_coral', 'Black to coral')]),
 ('Patterns and decals', [('candy_rings', 'Candy rings'), ('barber_pole', 'Barber pole'), ('flames', 'Flames'), ('polka', 'Polka dots'),
                          ('tiger', 'Tiger stripes'), ('dipped', 'Dipped'), ('engraved', 'Coral scrollwork'), ('checker_foot', 'Checker foot')]),
]
NOTES = {
 'coral_cups': 'The smallest change: the big key cups down the body are coral on today\'s brass.',
 'coral_bell': 'The bell flare and its rim are coral, inside and out.',
 'coral_neck': 'The looped neck at the top is coral.',
 'coral_rings': 'The rings round the bell, bow and neck and the bumper at the foot are coral.',
 'coral_bow': 'The U-bend at the bottom is coral, like a coloured boot.',
 'coral_body': 'Coral lacquer all over the horn, with the keys left in brass, like a coloured-lacquer sax.',
 'black_coral': 'Black lacquer with coral key cups and a coral bell inside.',
 'silver_coral': 'Silver plate with coral key cups, rings and bell inside.',
 'white_coral': 'A white horn with brass keys, a coral neck, coral rings and a coral bell inside.',
 'two_tone': 'The body tube is coral and the bell side brass, with a black neck and black rings.',
 'black_keys': 'Brass horn with black key cups, rods and guard, and coral rings and bell inside.',
 'cream_coral': 'A cream horn with coral key cups, rings, rods and bell inside.',
 'coral_dip': 'The bottom of the horn is dipped in coral that fades up into the brass.',
 'sunset_rise': 'Deep red at the foot rising through coral to pale peach at the neck.',
 'bell_glow': 'The bell glows coral from inside and warms the brass below it.',
 'black_to_coral': 'Black at the top fading down to coral at the foot.',
 'candy_rings': 'Coral and white rings all the way up the body, like a candy cane.',
 'barber_pole': 'A coral stripe spirals up the brass body like a barber pole.',
 'flames': 'Hot-rod flames in coral and gold climb from the foot of a black horn.',
 'polka': 'Coral polka dots on black, with a coral bell inside.',
 'tiger': 'Black tiger stripes on coral.',
 'dipped': 'The lower half is coral with a white line where it meets the brass.',
 'engraved': 'Coral scrollwork engraved round the bell tube, with coral key cups.',
 'checker_foot': 'A black and coral checker band round the foot, with coral rings.',
}
FAV = {'coral_cups', 'coral_body', 'black_coral', 'silver_coral', 'two_tone', 'sunset_rise', 'black_to_coral', 'candy_rings', 'flames', 'checker_foot'}
INTRO = ('__COUNT__ ways to bring the Bari Sax\'s coral <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its lacquered brass. '
         'Designs follow the real horn: the long body tube with its row of big key cups, the U-bend at the foot, the bell that turns up, '
         'the looped neck, the rings and the keywork. Coloured lacquers and plated finishes like these are real options on saxophones. '
         'Black, white, cream and silver come in as a third tone.')
MIX = 'BR7 with the candy rings of BR17'
REFSUB = 'The Bari Sax today, and the Viola design you picked.'
TODAY = dict(title='Bari Sax today', note='Plain lacquered brass with brass key cups and pearl touches. Its coral only tints the glass of the ball.')
REF = dict(code='VA9', title='Viola, Peacock and gold', note='Your pick for the Viola: teal all over with a gold purfling line, gold fine tuners and gold peg ends.')
SEARCH = 'A review page of 24 colour designs for the Bari Sax fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BARI SAX'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
