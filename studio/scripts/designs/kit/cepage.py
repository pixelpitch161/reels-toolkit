"""The Cello page: which designs, in what order, with what words."""
from ce1 import *
PREFIX = 'CE'; TITLE = 'Cello Colour Designs'; OUTDIR = S + '/cepage'
SWAY = [-24, -16, -8, 0, 8, 16, 24]; RB = 120
ORDER = [
 ('Plain and simple', [('orange_board', 'Orange fingerboard'), ('blonde', 'Blonde'), ('purfled', 'Orange purfling'), ('frame', 'Frame'), ('sash', 'Sash')]),
 ('With a third tone', [('neon', 'Neon'), ('ebony', 'Ebony'), ('ivory', 'Ivory'), ('tuxedo', 'Tuxedo'), ('gilded', 'Gilded'), ('navy', 'Navy'), ('racing', 'Racing stripes')]),
 ('Fades', [('classic_burst', 'Classic burst'), ('black_burst', 'Black burst'), ('ember_rise', 'Embers'), ('board_fade', 'Glowing fingerboard'), ('half_light', 'Half light')]),
 ('Patterns and decals', [('flames', 'Flames'), ('tiger', 'Tiger'), ('lava', 'Lava'), ('harlequin', 'Harlequin'), ('checker', 'Checker border'), ('inlay', 'Inlay'),
                          ('bass_clef', 'Bass clef'), ('ripples', 'Ripples')]),
]
NOTES = {
 'orange_board': 'A darker chestnut cello with a bright orange fingerboard, tailpiece and pegs.',
 'blonde': 'A pale spruce top, the way an unvarnished cello looks, with orange sides, neck and scroll.',
 'purfled': 'A chestnut cello with a double orange line just inside the edge, where real cellos have their inlaid purfling.',
 'frame': 'A wide orange border round the top, a thin black line, and chestnut in the middle.',
 'sash': 'An orange sash edged in ivory across the waist, shoulder to hip.',
 'neon': 'A black cello with a glowing orange edge line, glowing f-holes, pegs and fine tuners.',
 'ebony': 'A black cello with orange sides, tailpiece, bridge, pegs and endpin.',
 'ivory': 'An ivory cello with an orange edge line, fingerboard, tailpiece and pegs.',
 'tuxedo': 'A black cello with an ivory shirt front down the middle and an orange bow tie under the fingerboard.',
 'gilded': 'Bright orange varnish with a gold edge line, gold tailpiece, tuners, pegs and endpin.',
 'navy': 'A navy top with a wide orange border and orange sides.',
 'racing': 'A black cello with orange racing stripes running down both sides of the fingerboard.',
 'classic_burst': 'The shading real cellos have: bright orange in the middle darkening to deep brown at the edges.',
 'black_burst': 'The same burst, but the edges go all the way to black.',
 'ember_rise': 'The top glows from hot orange at the bottom to black at the top, like embers, with glowing f-holes.',
 'board_fade': 'The fingerboard glows from black at the scroll to hot orange at the bridge, like a note sliding down. The body is chestnut.',
 'half_light': 'One half of the cello is orange and the other fades to black, like a stage light from the side.',
 'flames': 'Flames lick up the lower bout of a black cello.',
 'tiger': 'Orange with black tiger stripes that taper toward the middle.',
 'lava': 'A black cello cracked with glowing orange lava lines.',
 'harlequin': 'Orange and black diamonds inside an ivory edge.',
 'checker': 'A checkered orange and black border round a chestnut top.',
 'inlay': 'An ebony border inlaid with orange diamonds and ivory dots, after the decorated cellos of the 1600s.',
 'bass_clef': 'An orange cello with an ivory bass clef on the lower bout, the clef cellists read.',
 'ripples': 'Sound rings spread out from the bridge in orange over chestnut.',
}
FAV = {'classic_burst', 'neon', 'tuxedo', 'gilded', 'ember_rise', 'board_fade', 'flames', 'tiger', 'lava', 'bass_clef'}
INTRO = ('__COUNT__ ways to bring the Cello\'s orange <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument. '
         'Its orange is almost the same as its own varnish, so here it is drawn as a brighter, cleaner orange, set against a darker chestnut varnish, '
         'bare spruce, black, ivory, navy or gold. Designs follow how a cello is built: the arched top with its bouts and waist, the f-holes, '
         'the purfling line round the edge, the black fingerboard, the tailpiece and the scroll. The top faces you and fills the fight ball, so most designs are on it.')
MIX = 'CE13 with the fingerboard of CE16'
REFSUB = 'The Cello today, and the Harp design you picked.'
TODAY = dict(title='Cello today', note='Orange-brown varnish with a black fingerboard and tailpiece. Its orange is nearly the varnish colour.')
REF = dict(code='HP17', title='Harp, Dusk', note='Your pick for the Harp: the soundbox fades from black through walnut and maple to ivory.')
SEARCH = 'A review page of 25 colour designs for the Cello fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
