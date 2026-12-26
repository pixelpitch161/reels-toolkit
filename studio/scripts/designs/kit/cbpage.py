"""The Contrabass page: which designs, in what order, with what words."""
from cb1 import *
PREFIX = 'CB'; TITLE = 'Contrabass Colour Designs'; OUTDIR = S + '/cbpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('blue_scroll', 'Blue scroll'), ('blue_top', 'Blue top'), ('blue_ribs', 'Blue sides'), ('blue_board', 'Blue fingerboard'),
                       ('blue_purfling', 'Blue purfling'), ('blue_fittings', 'Blue fittings')]),
 ('With a third tone', [('cream_bound', 'Cream binding'), ('pearl_white', 'Pearl white'), ('tuxedo', 'Tuxedo'), ('black_blue', 'Black and blue'),
                        ('royal_gold', 'Royal gold'), ('two_tone', 'Two-tone')]),
 ('Fades', [('blue_burst', 'Blue burst'), ('midnight', 'Midnight'), ('rising', 'Rising tide'), ('glow_fholes', 'Glowing f-holes')]),
 ('Patterns and decals', [('flames', 'Flames'), ('checker_band', 'Checker band'), ('pinstripe', 'Pinstripe curls'), ('bass_clef', 'Bass clef'),
                          ('starry', 'Starry night'), ('racing', 'Racing stripe'), ('deco_rays', 'Deco rays'), ('staff', 'Music staff')]),
]
NOTES = {
 'blue_scroll': 'The smallest change: the scroll and pegbox are painted blue, the rest stays wood.',
 'blue_top': 'The whole front of the bass is blue, with wood sides and fittings.',
 'blue_ribs': 'Blue sides and back with a thin blue edge on the front, so the wood top looks framed.',
 'blue_board': 'A deep blue fingerboard and tailpiece instead of black ebony.',
 'blue_purfling': 'A thin blue line just inside the edge of the top, where the purfling runs.',
 'blue_fittings': 'Blue tailpiece and tuner plates with a pale blue endpin.',
 'cream_bound': 'Cream binding round the edge with a blue line inside it, a blue scroll and ivory tuner keys.',
 'pearl_white': 'A pearl white top with a blue edge and dark blue f-holes, like a rockabilly bass.',
 'tuxedo': 'A black top with a white edge, a black scroll and a blue fingerboard and tailpiece.',
 'black_blue': 'A black top with a blue edge and blue round the f-holes.',
 'royal_gold': 'Deep blue all over with a gold edge, gold lines beside the f-holes and gold tuner plates.',
 'two_tone': 'Blue on the upper body and wood below, split by a cream line across the waist.',
 'blue_burst': 'A sunburst in reverse: warm wood in the middle fading to blue at the edges.',
 'midnight': 'Bright blue in the middle fading through navy to black at the edge.',
 'rising': 'Blue at the bottom of the body rising up into the wood, like water filling it.',
 'glow_fholes': 'The f-holes glow pale blue and light up the wood round them.',
 'flames': 'Blue and white hot-rod flames climb from the bottom of a black body.',
 'checker_band': 'A black and white checker band across the lower body, edged in blue.',
 'pinstripe': 'Hot-rod blue pinstripe curls on the lower body, with a cream line round the edge.',
 'bass_clef': 'A big blue bass clef on the lower right of the top.',
 'starry': 'A navy body full of white stars, with a cream crescent moon.',
 'racing': 'A blue and white racing stripe straight down the middle, with a white tailpiece.',
 'deco_rays': 'Art deco blue rays fan out from the bottom of the body, from a gold-ringed half circle.',
 'staff': 'Cream staff lines across the lower body with four blue notes on them.',
}
FAV = {'blue_top', 'cream_bound', 'pearl_white', 'tuxedo', 'royal_gold', 'blue_burst', 'midnight', 'glow_fholes', 'flames', 'starry'}
INTRO = ('__COUNT__ ways to bring the Contrabass\' blue <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its tall wooden body. '
         'Designs follow the real bass: the big spruce top with its f-holes, the edge where the purfling and binding run, the sides, the scroll, '
         'the ebony fingerboard and tailpiece and the brass tuning machines. The top is the biggest shape in the fight ball, so most designs are on it. '
         'Black, white, cream and gold come in as a third tone.')
MIX = 'CB13 with the edge of CB7'
REFSUB = 'The Contrabass today, and the Turntables design you picked.'
TODAY = dict(title='Contrabass today', note='A plain varnished wood body with a black fingerboard and brass tuners. Its blue only tints the glass of the ball.')
REF = dict(code='TT18', title='Turntables, Hypno spiral', note='Your pick for the Turntables: a lime and black spiral record.')
SEARCH = 'A review page of 24 colour designs for the Contrabass fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
