"""The Bass Guitar page: which designs, in what order, with what words."""
from bg1 import *
PREFIX = 'BG'; TITLE = 'Bass Guitar Colour Designs'; OUTDIR = S + '/bgpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('black_guard', 'Black pickguard'), ('mirror_guard', 'Mirror pickguard'), ('matching_head', 'Matching headstock'),
                       ('white_body', 'White body, violet guard')]),
 ('With a third tone', [('black_uv', 'Black and ultraviolet'), ('uv_gold', 'Gold pickguard'), ('lilac', 'Lilac'), ('midnight', 'Midnight'),
                        ('tortoise', 'Tortoiseshell')]),
 ('Fades', [('uv_burst', 'Ultraviolet burst'), ('pale_burst', 'Pale burst'), ('uv_to_magenta', 'Violet to magenta'), ('black_light', 'Black light')]),
 ('Patterns and decals', [('checker', 'Checkerboard'), ('flames', 'Flames'), ('sparkle', 'Metal flake')]),
]
NOTES = {
 'black_guard': 'Today\'s ultraviolet body with a black pickguard in place of the white one.',
 'mirror_guard': 'A chrome mirror pickguard on the ultraviolet body.',
 'matching_head': 'A matching ultraviolet headstock, as the old custom-colour basses had, pearl pickguard.',
 'white_body': 'Turned round: a white body with an ultraviolet pickguard.',
 'black_uv': 'A black body and black headstock with an ultraviolet pickguard.',
 'uv_gold': 'Ultraviolet with a gold pickguard and gold bridge.',
 'lilac': 'A pale lilac body with an ultraviolet pickguard.',
 'midnight': 'A midnight navy body and headstock with a pale violet pickguard.',
 'tortoise': 'A tortoiseshell pickguard on the ultraviolet body.',
 'uv_burst': 'A sunburst going from black at the edge to bright violet in the middle, black pickguard.',
 'pale_burst': 'Ultraviolet at the edge fading to white in the middle, black pickguard.',
 'uv_to_magenta': 'Ultraviolet at the bottom shading to magenta at the horns.',
 'black_light': 'A black guitar with a glowing ultraviolet edge, like under a black light.',
 'checker': 'An ultraviolet and black checkerboard body with a white pickguard.',
 'flames': 'Ultraviolet and magenta flames rising from the bottom of a black body.',
 'sparkle': 'Deep violet metal flake with white and lilac sparkles.',
}
FAV = {'black_guard', 'matching_head', 'white_body', 'black_uv', 'midnight', 'tortoise', 'uv_burst', 'black_light', 'checker', 'sparkle'}
INTRO = ('__COUNT__ ways to bring the Bass Guitar\'s ultraviolet <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto a real bass. '
         'Its body is already ultraviolet today, so these designs move the colour round its real parts: the body, the pickguard and the headstock, with a maple neck and chrome. '
         'Black, white, gold, lilac, navy and tortoiseshell come in as a third tone.')
MIX = 'BG5 with the tortoiseshell pickguard of BG9'
REFSUB = 'The Bass Guitar today, and the Ophicleide design you picked.'
TODAY = dict(title='Bass Guitar today', note='An ultraviolet body, the same as its fighter colour, with a white pickguard and a maple neck.')
REF = dict(code='OP6', title='Ophicleide, Silver and olive', note='Your pick for the Ophicleide: silver plate with olive key plates and an olive rim.')
SEARCH = 'A review page of 16 colour designs for the Bass Guitar fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
SHOWN = 'BASS GUITAR'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
