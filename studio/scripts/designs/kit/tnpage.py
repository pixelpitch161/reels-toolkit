"""The Turntables page: which designs, in what order, with what words."""
from tn1 import *
PREFIX = 'TT'; TITLE = 'Turntables Colour Designs'; OUTDIR = S + '/tnpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('lime_label', 'Lime label'), ('lime_vinyl', 'Lime vinyl'), ('lime_plinth', 'Lime deck'), ('lime_glove', 'Lime glove'),
                       ('lime_strobe', 'Lime strobe dots'), ('lime_arm', 'Lime tonearm')]),
 ('With a third tone', [('white_deck', 'White deck'), ('silver_deck', 'Brushed silver'), ('track_sleeve', 'Striped sleeve'), ('splatter', 'Splatter vinyl'),
                        ('split_vinyl', 'Split vinyl'), ('picture_disc', 'Picture disc')]),
 ('Fades', [('vinyl_fade', 'Glowing vinyl'), ('glow_grooves', 'Lit grooves'), ('plinth_fade', 'Deck fade'), ('neon_deck', 'Neon edge')]),
 ('Patterns and decals', [('smiley', 'Acid smiley'), ('spiral', 'Hypno spiral'), ('bullseye', 'Bullseye'), ('checker', 'Checkerboard'),
                          ('hazard', 'Hazard stripes'), ('ripples', 'Sound ripples'), ('camo', 'Camo'), ('sparkle', 'Glitter vinyl')]),
]
NOTES = {
 'lime_label': 'The smallest change: the record label goes from gold to lime.',
 'lime_vinyl': 'A lime coloured vinyl record with a white label, on today\'s black deck.',
 'lime_plinth': 'The deck itself is lime green, with the black record and gold label of today.',
 'lime_glove': 'The DJ\'s glove is lime instead of white.',
 'lime_strobe': 'The strobe dots round the platter edge and the target light glow lime.',
 'lime_arm': 'A lime tonearm, headshell and counterweight.',
 'white_deck': 'A white deck and sleeve with a lime glove and label.',
 'silver_deck': 'A brushed silver deck with lime label and strobe dots and black hardware.',
 'track_sleeve': 'The black sleeve gets lime and white bands and a lime wristband, like a track jacket.',
 'splatter': 'Black vinyl splattered with lime and white, keeping the gold label.',
 'split_vinyl': 'A split colour record: half lime, half black, with a white label.',
 'picture_disc': 'A picture disc with lime rays on white round the outside and on black in the middle.',
 'vinyl_fade': 'The record glows pale lime round the label and fades out to black vinyl at the edge.',
 'glow_grooves': 'Black vinyl with rings of glowing lime grooves and a glowing label.',
 'plinth_fade': 'The deck fades from bright lime at the front left to black at the back.',
 'neon_deck': 'An all-black deck with a glowing lime edge, lime strobe dots and a glowing label.',
 'smiley': 'The whole record is a lime acid-house smiley face.',
 'spiral': 'A lime and black hypnotic spiral that would turn as the record spins.',
 'bullseye': 'The record as a target: rings of lime, white and black.',
 'checker': 'A black and white checkerboard deck with lime sides, glove and label.',
 'hazard': 'Lime and black hazard stripes across the deck, with a white label.',
 'ripples': 'Lime sound ripples spread across the deck from the record.',
 'camo': 'Lime, grey and black camo on the deck, with a pale lime glove.',
 'sparkle': 'Black glitter vinyl sparkling with lime and white flecks.',
}
FAV = {'lime_vinyl', 'lime_plinth', 'white_deck', 'split_vinyl', 'picture_disc', 'glow_grooves', 'neon_deck', 'smiley', 'spiral', 'checker'}
INTRO = ('__COUNT__ ways to bring the Turntables\' lime <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the deck alongside its own black plinth, black vinyl, gold label and white glove. '
         'Designs follow how DJs customise their decks and records: coloured and picture-disc vinyl, the label, the deck itself, the strobe dots, '
         'the tonearm and the DJ\'s glove and sleeve. The record is the biggest shape in the fight ball, so many designs are on it. '
         'White, silver and grey come in as a third tone.')
MIX = 'TT17 with the deck of TT7'
REFSUB = 'The Turntables today, and the Synth design you picked.'
TODAY = dict(title='Turntables today', note='A black deck and record with a gold label and a white-gloved hand. Its lime only tints the glass of the ball.')
REF = dict(code='SY7', title='Synth, Reverse keys', note='Your pick for the Synth: black naturals and white sharps, with cyan end cheeks.')
SEARCH = 'A review page of 24 colour designs for the Turntables fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
