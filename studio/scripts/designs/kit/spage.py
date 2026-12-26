"""The Sousaphone page: which designs, in what order, with what words."""
from s2 import *
PREFIX = 'S'; TITLE = 'Sousaphone Colour Designs'; OUTDIR = S + '/spage'
SWAY = [-15, -10, -5, 0, 5, 10, 15]; RB = 128
ORDER = [
 ('Plain and simple', [('throat_', 'Red throat'), ('rim_', 'Red rim'), ('valves_', 'Red valves'), ('bell_in', 'Red bell'), ('bell_out', 'Red outside'), ('bell_all', 'Red inside and out'),
                       ('coil_', 'Red coil'), ('all_red', 'All red')]),
 ('With a third tone', [('fiberglass', 'White fibreglass'), ('tuxedo', 'Black coil'), ('black_bell', 'Black bell'), ('noir', 'Noir'), ('silver', 'Silver'), ('speaker', 'Loudspeaker'),
                        ('black_mouth', 'Black mouth')]),
 ('Fades', [('bloom', 'Bloom'), ('flare', 'Flare'), ('dipped', 'Dipped bell'), ('crescendo', 'Crescendo'), ('blend', 'Blend')]),
 ('Patterns', [('lifebuoy', 'Lifebuoy'), ('chip', 'Poker chip'), ('bullseye', 'Bullseye'), ('petals', 'Morning glory'), ('peppermint', 'Peppermint'), ('candy_coil', 'Candy coil'),
               ('snake', 'Coral snake')]),
 ('Bell covers', [('cover_plain', 'Red cover'), ('cover_dot', 'Red dot'), ('cover_star', 'Star'), ('cover_heart', 'Heart'), ('cover_clef', 'Bass clef'), ('cover_bar', 'No entry'),
                  ('cover_check', 'Chequered flag'), ('cover_dart', 'Dartboard'), ('cover_yin', 'Yin and yang'), ('cover_swirl', 'Swirl')]),
]
NOTES = {
 'throat_': 'The smallest change. The dark throat in the middle of the bell glows red. Everything else stays as it is.',
 'rim_': 'A red rim round the edge of the bell. The bell stays white and the coil brass.',
 'valves_': 'The three valves and their slides are red, with white buttons. The bell and coil stay natural.',
 'bell_in': 'The inside of the bell, the part that faces you, is red. Its outside stays white.',
 'bell_out': 'The other way round: the outside of the bell and its neck are red, and the inside stays white.',
 'bell_all': 'The whole bell is red, inside and out, on the brass coil.',
 'coil_': 'The coil of tubing is red enamel. The bell stays white, and the valves brass.',
 'all_red': 'Coil and bell are all red, with darker red valves. Only the rim and small fittings stay metal.',
 'fiberglass': 'Marching sousaphones are often white fibreglass all over. Here the whole coil is white, with a red bell, red rim and red valves.',
 'tuxedo': 'A black coil under the white bell, with a red rim, red valves and a red throat.',
 'black_bell': 'The bell is black outside and red inside, on the brass coil.',
 'noir': 'Black coil, black valves and a black bell, so the red inside of the bell stands alone. A white line edges it.',
 'silver': 'A silver-plated coil with an all-red bell.',
 'speaker': 'The bell as a loudspeaker: a black ribbed cone with a red cap in the middle and a red ring round the edge.',
 'black_mouth': 'A red bell that is black inside, with the throat glowing red at the bottom of it.',
 'bloom': 'The inside of the bell fades from dark red at the throat through red to white at the rim.',
 'flare': 'The other way: white-hot at the throat, cooling through red to dark wine at the rim, on a wine-red bell.',
 'dipped': 'The bell looks dipped in red: red at the bottom, fading up to white at the top, inside and out.',
 'crescendo': 'The colour grows along the air path. The coil starts brass at the valves and turns red on its way round, and the bell fades on from red to white at the rim.',
 'blend': 'The coil fades from dark red at the valves to white where it meets the white bell, so coil and bell join without a seam.',
 'lifebuoy': 'The ring of the bell round its dark throat becomes a lifebuoy: white with four red bands.',
 'chip': 'A poker chip: red with white blocks round the edge and a white ring inside.',
 'bullseye': 'Red and white rings round the throat, like a target.',
 'petals': 'Red petals open out from the throat with white between their tips, like the painted horns of old gramophones.',
 'peppermint': 'Red and white stripes curl out from the throat like a peppermint sweet.',
 'candy_coil': 'Red and white bands along the coil. The bands get longer as the tube gets wider, so they look even all the way round.',
 'snake': 'The coil as a coral snake, in bands of red and black with thin white rings between, and a red bell for its mouth.',
 'cover_plain': 'Marching bands stretch a cloth cover over the bell. This one is plain red with a white line near the edge. A cover hides the throat.',
 'cover_dot': 'A white bell cover with a big red dot.',
 'cover_star': 'A red bell cover with a white star.',
 'cover_heart': 'A white bell cover with a red heart.',
 'cover_clef': 'A white bell cover with a red bass clef, the clef a sousaphone reads.',
 'cover_bar': 'A red bell cover with a white bar across it, like a no-entry sign.',
 'cover_check': 'A black and white chequered cover with a red edge.',
 'cover_dart': 'A dartboard cover in black and cream, with red rings and a red bullseye.',
 'cover_yin': 'A yin and yang cover in red and white with a black edge.',
 'cover_swirl': 'A red spiral on a white cover.',
}
FAV = {'bell_in', 'fiberglass', 'speaker', 'bloom', 'lifebuoy', 'chip', 'petals', 'candy_coil', 'cover_clef', 'cover_dart'}
INTRO = ('__COUNT__ ways to bring the Sousaphone\'s red <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural brass coil and white fibreglass bell. '
         'The bell is a big disc that faces you, so most designs use it: either the inside of the flare, a ring round the dark throat, or a cloth bell cover stretched over the mouth, as marching bands fit to show a crest. '
         'The coil grows from thin at the valves to wide at the bell. The bell shows clearly in the fight ball.')
MIX = 'S32 on the black coil of S10'
REFSUB = 'The Sousaphone today, and the Flute design you picked.'
TODAY = dict(title='Sousaphone today', note='A brass coil with a white fibreglass bell. Its red only tints the glass of the ball.')
REF = dict(code='F6', title='Flute, Three joints', note='Your pick for the Flute: each of its three joints in its own blue, from palest ice at the head to steel blue at the foot.')
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
