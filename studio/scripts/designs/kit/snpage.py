"""The Snare Drum page: which designs, in what order, with what words."""
from sn1 import *
PREFIX = 'SN'; TITLE = 'Snare Drum Colour Designs'; OUTDIR = S + '/snpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('pearl_pink', 'Pearl and pink'), ('steel_pink_lugs', 'Steel with pink lugs'), ('maple_pink', 'Maple and pink'),
                       ('pink_head', 'Pink head')]),
 ('With a third tone', [('black_pink', 'Black and pink'), ('blackout', 'Blackout hardware'), ('gold_hardware', 'Gold hardware'),
                        ('brass_black', 'Brass and black'), ('white_pink_navy', 'White, navy and pink'), ('rope_drum', 'Rope drum')]),
 ('Fades', [('pink_to_black', 'Pink to black'), ('maple_to_pink', 'Maple to pink'), ('sparkle_fade', 'Sparkle fade'), ('pink_spot', 'Pink spot')]),
 ('Patterns and decals', [('racing', 'Racing stripes'), ('checker_band', 'Checker band'), ('flames', 'Flames'), ('zebra', 'Zebra'),
                          ('bullseye', 'Bullseye'), ('big_star', 'Big star'), ('heart', 'Heart'), ('lightning', 'Lightning'), ('pow_burst', 'Pow')]),
]
NOTES = {
 'pearl_pink': 'A white pearl shell with pink hoops top and bottom.',
 'steel_pink_lugs': 'A steel shell like a classic metal snare, with the ten lugs in pink.',
 'maple_pink': 'Natural maple wood with its grain, and pink hoops.',
 'pink_head': 'A steel shell with a pink coated head on top, the part you see most.',
 'black_pink': 'A black shell with pink hoops.',
 'blackout': 'Today\'s pink sparkle shell with black hoops, lugs and rods.',
 'gold_hardware': 'A finer pink sparkle shell with gold hoops, lugs and rods.',
 'brass_black': 'A polished brass shell, a black head and pink hoops.',
 'white_pink_navy': 'A white shell, navy hoops and pink lugs, like a marching band drum.',
 'rope_drum': 'An old marching rope drum: a navy shell with cream ropes zigzagging between pink hoops.',
 'pink_to_black': 'The shell fades from pink at the top to black at the bottom.',
 'maple_to_pink': 'Maple at the top fading to pink at the bottom, with black hoops.',
 'sparkle_fade': 'Pink sparkle at the top fading into black sparkle at the bottom.',
 'pink_spot': 'A black shell, and the head glows pink in the middle where the sticks hit.',
 'racing': 'Two pink stripes running front to back over the head and down the white shell, black hoops.',
 'checker_band': 'A black and white checker band round the middle of the pink shell.',
 'flames': 'Pink flames rising from the bottom of a black shell.',
 'zebra': 'A zebra-striped shell with pink hoops and pink sticks.',
 'bullseye': 'Pink rings on the head, a target for the sticks, on a black shell.',
 'big_star': 'A big pink star on the head, a black shell and pink hoops.',
 'heart': 'A pink heart on the head, a white shell and pink hoops.',
 'lightning': 'A pink lightning bolt across the head, a black shell.',
 'pow_burst': 'A comic book POW burst in pink and black on the head, black sticks with pink tips.',
}
FAV = {'pearl_pink', 'maple_pink', 'pink_head', 'blackout', 'gold_hardware', 'rope_drum', 'sparkle_fade', 'racing', 'checker_band', 'pow_burst'}
INTRO = ('__COUNT__ ways to bring the Snare Drum\'s hot pink <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real snare. '
         'Its shell is already pink sparkle today, so these designs move the colour round its real parts: the shell, the two hoops, the ten lugs, the white head on top '
         '(the biggest thing you see) and the sticks. Chrome, white, black, maple, brass and navy come in as a third tone.')
MIX = 'SN10 with the pink head of SN4'
REFSUB = 'The Snare Drum today, and the Bass Guitar design you picked.'
TODAY = dict(title='Snare Drum today', note='A pink sparkle shell, the same as its fighter colour, with chrome hoops, a white head and hickory sticks.')
REF = dict(code='BG11', title='Bass Guitar, Pale burst', note='Your pick for the Bass Guitar: ultraviolet at the edge fading to white in the middle, black pickguard.')
SEARCH = 'A review page of 23 colour designs for the Snare Drum fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'SNARE DRUM'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
