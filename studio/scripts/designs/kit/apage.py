"""The Accordion page: which designs, in what order, with what words."""
from a3 import *
PREFIX = 'A'; TITLE = 'Accordion Colour Designs'; OUTDIR = S + '/apage'
SWAY = [-21, -14, -7, 0, 7, 14, 21]; RB = 128
ORDER = [
 ('Plain and simple', [('sharps_', 'Pink sharps'), ('pink_cs', 'Pink Cs'), ('tips', 'Pink key tips'), ('keys_', 'Pink keys'), ('bellows_', 'Pink bellows'), ('body_', 'Pink body'),
                       ('trimset', 'Pink fittings'), ('lacq', 'Pink lacquer')]),
 ('With a third tone', [('white', 'White and pink'), ('bubblegum', 'Bubblegum'), ('gold', 'Black, gold and pink'), ('reversed_', 'Reversed keys'), ('neon', 'Neon')]),
 ('Fades', [('key_fade', 'Keyboard fade'), ('dusk', 'Dusk'), ('octave_steps', 'Octave steps'), ('crossfade', 'Crossfade'), ('sharps_fade', 'Sharps fade'), ('middle', 'Middle glow'),
            ('dipped', 'Dipped keys'), ('underglow', 'Underglow'), ('body_fade', 'Body fade'), ('squeeze', 'Squeeze fade')]),
 ('Patterns and decals', [('candy', 'Candy stripes'), ('octaves', 'Octave blocks'), ('checker', 'Chequered keys'), ('dots', 'Dotted keys'), ('wave', 'Sound wave'), ('zigzag', 'Zigzag'),
                          ('sawtooth', 'Bellows teeth'), ('levels', 'Level meters')]),
]
NOTES = {
 'sharps_': 'The black keys are pink. Everything else stays as it is.',
 'pink_cs': 'Only the C keys are pink, the way a harp marks its C strings. The other keys are white with black sharps.',
 'tips': 'The free end of every white key, the part that sticks out past the black keys, is pink.',
 'keys_': 'All the white keys are pink, with the black keys left black.',
 'bellows_': 'The folds of the bellows are pink. They show at the top and as the Accordion sways.',
 'body_': 'The black casing at both ends is pink. Keys, grille and bellows stay natural.',
 'trimset': 'The small parts are pink: the black keys, the row of register switches, the cloth behind the chrome grille and the slats on the bass end.',
 'lacq': 'The Bass Sax way. The whole casing is pink lacquer with deeper pink bellows, and the keyboard stays natural.',
 'white': 'A white casing and white keys with pink sharps and pink bellows.',
 'bubblegum': 'Pink keys with white sharps, set in a white casing with pink bellows.',
 'gold': 'Black casing edged in gold, with a gold grille and switch strip. Pink sharps and pink bellows.',
 'reversed_': 'The keyboard is reversed: the white keys are black and the sharps are pink. Pink bellows.',
 'neon': 'A black Accordion traced in light. The line between every key, the grille bars, the switch lights and the edges of the casing glow pink.',
 'key_fade': 'The keyboard fades key by key from white at the top to deep pink at the bottom.',
 'dusk': 'The keys run from pale pink at the top through plum to black at the bottom, under white sharps.',
 'octave_steps': 'The fade goes in steps, one shade for each group of keys between the gaps in the black keys.',
 'crossfade': 'Two fades cross. The white keys go from white at the top to deep pink at the bottom while the sharps go from deep pink to white.',
 'sharps_fade': 'Only the black keys change, from pale pink at the top through plum to black at the bottom.',
 'middle': 'The keyboard glows pink in the middle and fades to white at both ends.',
 'dipped': 'Each white key looks dipped in paint: pink at its free end, fading to white before the black keys.',
 'underglow': 'A pink glow from under the black keys that fades to white at the tips of the white keys. Plum sharps.',
 'body_fade': 'The casing fades from pink at the top to black at the bottom, with dark pink bellows.',
 'squeeze': 'The colour runs along the squeeze: a pink keyboard end, bellows darkening fold by fold, and a black bass end.',
 'candy': 'Every other white key is pink, and the bellows are striped pink and white to match.',
 'octaves': 'The keys are pink and white in blocks, changing at each gap in the black keys.',
 'checker': 'The free ends of the white keys are chequered pink and white, three squares to a key.',
 'dots': 'A pink casing and bellows, with a pink dot near the tip of every white key.',
 'wave': 'A pink wave runs the length of the keyboard across the ends of the white keys.',
 'zigzag': 'A pink zigzag runs down the keyboard, turning every two keys like the folds of the bellows.',
 'sawtooth': 'The ends of the white keys are pink with a toothed edge outlined in white, like the bellows seen from the side. Plum sharps.',
 'levels': 'A dark keyboard where each white key is a level meter, lit in pink blocks from its tip.',
}
FAV = {'tips', 'white', 'neon', 'key_fade', 'crossfade', 'underglow', 'sawtooth'}
INTRO = ('__COUNT__ ways to bring the Accordion\'s pink <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural '
         'black casing, white and black keys, chrome grille and dark bellows. In the game the Accordion is seen from its keyboard side, so the keyboard is its biggest surface and the '
         'designs are laid out on the keys themselves: key by key down the keyboard, along each key from its tip, and by the groups the black keys make. '
         'The casing, the bellows folds and the row of switches carry the rest. Some add a third tone (white or gold).')
MIX = 'A9 with the keys of A14'
REFSUB = 'The Accordion today, and the Drums design you picked.'
TODAY = dict(title='Accordion today', note='Black casing, white and black keys, chrome grille and dark bellows. Its pink only tints the glass of the ball.')
REF = dict(code='D31', title='Drums, Record', note='Your pick for the Drums: the bass drum head as a record with an orange label, black shells and orange hoops.')
def base(): return job().build()
