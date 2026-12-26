"""The Piano page: which designs, in what order, with what words."""
from p2 import *
PREFIX = 'P'; TITLE = 'Piano Colour Designs'; OUTDIR = S + '/ppage'; WIDE = True
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('lining', 'Blue lining'), ('case', 'Blue case'), ('case_gold', 'Blue case, gold lining'), ('lacq', 'Blue lacquer'), ('plate', 'Blue plate'), ('glow', 'Stage light')]),
 ('With a third tone', [('white', 'White grand'), ('walnut', 'Walnut'), ('goldline', 'Black, gold and blue'), ('neon', 'Neon')]),
 ('Fades', [('lid_fade', 'Opening fade'), ('lid_fade_rev', 'Hinge fade'), ('burst', 'Lid burst'), ('bars', 'Thickening stripes'), ('rim_fade', 'Round the bend'), ('tail_fade', 'Tail fade'),
            ('rise', 'Rising'), ('board_fade', 'Plate fade')]),
 ('Patterns and decals', [('keys_rim', 'Wraparound keys'), ('keys_lid', 'Keyboard lid'), ('belt', 'Racing belt'), ('coach', 'Coachlines'), ('checker', 'Chequered belt'), ('awning', 'Awning stripes'),
                          ('fan', 'Fan'), ('harlequin', 'Harlequin'), ('stave', 'Rising scale'), ('nocturne', 'Nocturne')]),
]
NOTES = {
 'lining': 'Black lacquer outside, gold plate inside. The underside of the lid and the inside walls of the case are lined in blue.',
 'case': 'The curved wall of the case is blue lacquer. Lid, legs and gold plate stay natural.',
 'case_gold': 'Blue lacquer case with the underside of the lid in gold to match the plate.',
 'lacq': 'The Bass Sax way. The whole piano is blue lacquer, case, lid, legs and music desk, with the gold plate left natural.',
 'plate': 'All black outside. The iron plate and soundboard under the strings are blue instead of gold.',
 'glow': 'Black piano lit from inside. Blue light glows off the inside walls and washes up the lid, brightest at the hinge and fading to black at the open edge.',
 'white': 'White case, lid and legs with a blue lining and the gold plate.',
 'walnut': 'A figured walnut case, lid and legs with a blue lining and the gold plate.',
 'goldline': 'Black lacquer with a gold line round the case and a gold coachline inside the lid, framing a blue lining.',
 'neon': 'Black piano traced in light: the lid outline, the top and bottom edges of the case, the strings and the pedals glow blue.',
 'lid_fade': 'The lid lining runs from black at the hinge through navy to blue at the open edge.',
 'lid_fade_rev': 'The reverse. Blue at the hinge and inside walls, darkening to black at the open edge of the lid.',
 'burst': 'A burst that follows the outline of the lid: blue in the middle of the lining, darkening to black at its edges.',
 'bars': 'A fade made of stripes. Blue stripes along the lid start hair-thin at the hinge and thicken until they close up at the open edge.',
 'rim_fade': 'The colour runs round the curve of the case: blue at the keyboard end, deepening through navy to black at the tail.',
 'tail_fade': 'Case and lid lining together fade along the length of the piano, blue at the keyboard end to black at the tail.',
 'rise': 'The colour rises. The case goes from black at its bottom edge to blue at the top, and the lid lining carries on from blue to pale blue at the open edge.',
 'board_fade': 'All black outside. The plate under the strings runs from gold at the keyboard end to blue at the tail.',
 'keys_rim': 'A keyboard wrapped round the whole curved wall of the case, white keys with blue sharps.',
 'keys_lid': 'The lid lining painted as a giant keyboard, white keys with blue sharps at the keyboard end.',
 'belt': 'A blue belt with white pinstripes round the middle of the case, and a matching blue and white border inside the lid.',
 'coach': 'Fine blue double lines: round the top of the case and following the outline of the lid. Blue legs.',
 'checker': 'A blue and white chequered belt round the case with a plain blue lining.',
 'awning': 'Broad blue and white stripes on the lid lining, board by board, and round the case.',
 'fan': 'Blue rays fan out along the lid lining from the tail to the keyboard end, the way the lid itself widens.',
 'harlequin': 'Blue and black diamonds on the lid lining inside a gold border.',
 'stave': 'A navy lining with a five-line stave running the length of the lid and a scale of pale notes climbing it.',
 'nocturne': 'Night sky on the lid lining. Black at the hinge rising to blue at the open edge, scattered with stars, with a gold crescent moon.',
}
FAV = {'lining', 'glow', 'goldline', 'keys_rim', 'nocturne'}
INTRO = ('__COUNT__ ways to bring the Piano\'s blue <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural '
         'black lacquer and gold plate. In the game the Piano is seen from the tail with the lid up, so its two big surfaces are the underside of the lid (the lining) and the curved wall of the case. '
         'Each design is laid out on those: along the lid from hinge to open edge, round its outline, round the bend of the case, and along the plate under the strings. '
         'Some add a third tone (white or walnut).')
MIX = 'P19 with the lid of P28'
REFSUB = 'The Piano today, and the Clarinet design you picked.'
TODAY = dict(title='Piano today', note='Black lacquer with a gold plate under the strings. Its blue only tints the glass of the ball.')
REF = dict(code='C11', title='Clarinet, Neon', note='Your pick for the Clarinet: black, picked out in glowing lavender rings, tone holes, key cups and bell rim.')
def base(): return job().build()
