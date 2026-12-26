"""The French Horn page: which designs, in what order, with what words."""
from h2 import *
PREFIX = 'H'; SHOWN = 'FRENCH HORN'; TITLE = 'French Horn Colour Designs'; OUTDIR = S + '/hpage'; WIDE = True
SWAY = [-21, -14, -7, 0, 7, 14, 21]; RB = 128
ORDER = [
 ('Plain and simple', [('throat_', 'Copper throat'), ('garland', 'Copper garland'), ('bell_in', 'Copper inside'), ('bell_all', 'Copper bell'), ('rose_bell', 'Rose brass bell'),
                       ('wrap_', 'Copper wrap'), ('slides_', 'Copper slides'), ('valves_', 'Copper valves'), ('all_copper', 'All copper')]),
 ('With a third tone', [('three_metals', 'Three metals'), ('silver', 'Nickel silver'), ('black_bell', 'Black bell'), ('noir', 'Noir'), ('white_bell', 'Cream bell'),
                        ('black_tie', 'Black tie'), ('white_wrap', 'Cream wrap')]),
 ('Fades', [('bloom', 'Bloom'), ('ember', 'Ember'), ('crescendo', 'Crescendo'), ('verdigris', 'Verdigris'), ('clockwise', 'Clockwise')]),
 ('Patterns and decals', [('rings_in', 'Rings'), ('petals', 'Petals'), ('scallops', 'Scalloped garland'), ('parasol', 'Parasol'), ('swirl', 'Swirl'), ('studs', 'Studded garland'),
                          ('check_in', 'Chequers'), ('hoops', 'Striped stem'), ('harlequin', 'Harlequin'), ('dial', 'Dial'), ('ladder', 'Four valves')]),
]
NOTES = {
 'throat_': 'The smallest change. The dark throat of the bell glows copper. Everything else stays brass.',
 'garland': 'Many horns carry a garland, a decorative band round the edge of the bell. Here it is copper, inside the flare, with a copper rim.',
 'bell_in': 'The inside of the bell is painted copper, as the bells of old natural horns were painted inside. The outside stays brass.',
 'bell_all': 'The whole bell is copper enamel, inside and out, down to where it meets the wrap.',
 'rose_bell': 'Copper as metal, not paint. Real horns are sold with a rose brass bell, a brass with more copper in it. It shines and shades as the brass does.',
 'wrap_': 'The round wrap of tubing and the leadpipe are copper. Bell, valves and slides stay brass.',
 'slides_': 'The valve slides lying across the wrap, and the two small loops, are copper.',
 'valves_': 'The four rotary valves, their caps and the four finger paddles are copper.',
 'all_copper': 'Bell, wrap, leadpipe and slides are all copper enamel. Only the valves stay brass.',
 'three_metals': 'How many real horns are built: a rose brass bell, nickel silver valves and slides, and a yellow brass wrap.',
 'silver': 'A nickel silver horn with a copper bell.',
 'black_bell': 'The bell is black outside and copper inside.',
 'noir': 'Black bell, wrap and valves, so the copper slides and the copper inside of the bell stand alone.',
 'white_bell': 'A cream bell, inside and out, with a copper garland round its edge.',
 'black_tie': 'A black bell and wrap. Inside the bell, a copper garland and one copper ring.',
 'white_wrap': 'A cream wrap and leadpipe with copper slides and valves inside it. The bell stays brass.',
 'bloom': 'The inside of the bell fades from dark copper at the throat to cream at the rim.',
 'ember': 'The other way: white-hot at the throat, cooling through copper to dark rust at the rim, in a black bell.',
 'crescendo': 'The colour grows along the air path, from dark rust at the mouthpiece, round the wrap, to pale copper at the rim of the bell.',
 'verdigris': 'Copper left out in the weather turns green. The bell goes from fresh copper at its narrow end to green patina at the flare, with copper still showing through.',
 'clockwise': 'The wrap fades once round like a clock hand sweeping, from dark rust through copper to cream.',
 'rings_in': 'Copper and cream rings inside the bell, round the throat.',
 'petals': 'Copper petals open out from the throat with cream between their tips.',
 'scallops': 'A copper garland with a scalloped inner edge and a cream line following it.',
 'parasol': 'The ten panels of the bell alternate copper and cream, like a parasol.',
 'swirl': 'Copper and cream stripes curl out from the throat. A cousin of your Sousaphone pick.',
 'studs': 'A copper garland set with a ring of cream studs.',
 'check_in': 'Copper and cream chequers inside the bell.',
 'hoops': 'Copper and cream stripes run up the stem of the bell, getting wider as it does, into a copper flare.',
 'harlequin': 'Copper and black diamonds on the stem of the bell, with a black flare and a copper garland.',
 'dial': 'The wrap is marked off in twelve parts, copper and cream in turn, like the edge of a dial.',
 'ladder': 'Each valve has its own shade, with its slide, cap and paddle to match, from pale copper at the top to dark at the bottom.',
}
FAV = {'garland', 'rose_bell', 'three_metals', 'ember', 'verdigris', 'petals', 'scallops', 'swirl', 'hoops', 'ladder'}
INTRO = ('__COUNT__ ways to bring the French Horn\'s copper <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural brass. '
         'Designs follow how it is built: the wide bell, whose inside faces you round the dark throat, the stem that carries it, the round wrap of thin tubing, and the four valves with their slides lying across the wrap. '
         'Copper is close to brass, so it is drawn as bright enamel, and cream, black, nickel silver and one green patina carry the contrast. In the fight ball the bell shows most.')
MIX = 'H24 with the valves and slides of H32'
REFSUB = 'The French Horn today, and the Sousaphone design you picked.'
TODAY = dict(title='French Horn today', note='All brass, with one paddle pressed. Its copper only tints the glass of the ball.')
REF = dict(code='S37', title='Sousaphone, Swirl', note='Your pick for the Sousaphone: a white cloth bell cover with a red spiral.')
SEARCH = 'A review page of 32 colour designs for the French Horn fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
