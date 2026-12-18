"""The Clarinet page: which designs, in what order, with what words."""
from c2 import *
PREFIX = 'C'; TITLE = 'Clarinet Colour Designs'; OUTDIR = S + '/cpage'
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('bell', 'Lavender bell'), ('ends', 'Barrel and bell'), ('keys', 'Lavender keys'), ('joints', 'Lavender joints'), ('lacquer', 'Lavender lacquer'),
                       ('deep', 'Violet and lavender'), ('glow', 'Open holes')]),
 ('With a third tone', [('gold', 'Black and gold'), ('white', 'White'), ('metal_cl', 'Metal clarinet'), ('neon', 'Neon'), ('moonrise', 'Moonrise')]),
 ('Fades', [('long_note', 'Long note'), ('top_down', 'Top down'), ('bell_bloom', 'Bell bloom'), ('bamboo', 'Section fades'), ('registers', 'Registers'),
            ('ring_glow', 'Ring light'), ('halftone', 'Thickening bands')]),
 ('Patterns and decals', [('stripe', 'Racing stripe'), ('two_face', 'Half and half'), ('helix', 'Ribbon'), ('finger_rings', 'Finger bands'), ('liquorice', 'Liquorice stick'),
                          ('checker', 'Chequered collars'), ('macassar', 'Striped ebony'), ('starry', 'Starry night')]),
]
NOTES = {
 'bell': 'Natural black wood and silver keys. Only the bell is lacquered lavender.',
 'ends': 'The two parts players really do swap for coloured ones: a lavender barrel and bell on a natural body.',
 'keys': 'Natural black wood. All the metalwork turns lavender: rings, keys, rods, ligature and bell rim.',
 'joints': 'The two long joints are lavender lacquer. Barrel, bell and mouthpiece stay black and the keys stay silver.',
 'lacquer': 'The Bass Sax way. Barrel, both joints and bell in lavender lacquer with a lighter gloss strip. Black mouthpiece, silver rings and keys.',
 'deep': 'Both joints in deep violet lacquer with the barrel and bell in lavender. Silver keys.',
 'glow': 'Natural black wood. The tone holes are lit lavender from inside and the light spills onto the wood round each one.',
 'gold': 'Natural black wood with gold rings, keys and ligature, and a lavender bell.',
 'white': 'White joints with a lavender barrel and bell, silver keys and a black mouthpiece.',
 'metal_cl': 'A silver body like the old metal clarinets, with every ring and key in lavender. Black mouthpiece.',
 'neon': 'A black clarinet picked out in light: glowing lavender rings, tone holes, key cups and bell rim.',
 'moonrise': 'Black wood at the top sinking through violet and lavender to a white bell.',
 'long_note': 'The colour travels with the air: black wood at the mouthpiece, through deep violet, to lavender at the bell.',
 'top_down': 'The reverse. Lavender at the barrel darkening to natural black wood at the bell.',
 'bell_bloom': 'Natural body. The bell opens from black wood at its throat to lavender at the rim.',
 'bamboo': 'Each section fades by itself, black at its top to lavender at its bottom ring: barrel, upper joint, lower joint, bell.',
 'registers': 'One tone per section, deepening toward the bell as the notes do: pale lilac barrel, lavender upper joint, violet lower joint, deep violet bell.',
 'ring_glow': 'Natural black wood with lavender spreading a short way out from every silver ring.',
 'halftone': 'A fade made of bands. Lavender rings start hair-thin at the barrel and thicken until they close up at the bell.',
 'stripe': 'A lavender stripe with white edges runs the whole length down one side, from the barrel to the bell rim.',
 'two_face': 'Split along the length: one side lavender, the other natural black wood.',
 'helix': 'A lavender ribbon wound round the body from the barrel to the bell.',
 'finger_rings': 'A lavender band round the body at each of the six open tone holes, where the fingers go.',
 'liquorice': "The clarinet's nickname. Black with lavender and white sweet-shop bands.",
 'checker': 'Lavender and deep violet chequers beside each ring and round the bell, on natural wood.',
 'macassar': 'Thin lavender and violet streaks run with the grain down the black wood, like striped ebony.',
 'starry': 'Near-black at the top deepening to violet, scattered with stars, with a pale lilac bell.',
}
FAV = {'deep', 'gold', 'long_note', 'registers', 'liquorice'}
INTRO = ('__COUNT__ ways to bring the Clarinet\'s lavender <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural '
         'black wood and silver keys. Each one is laid out on the Clarinet\'s own parts: mouthpiece, barrel, upper joint, lower joint and bell, the rings between them, the tone holes and the keys. '
         'Some add a third tone (gold, white or silver). One thing to know: the Clarinet is only about two pixels wide inside the fight ball, so no design changes it much there. '
         'These show on the VS card and wherever it is drawn large.')
MIX = 'C6 with the keys of C8'
REFSUB = 'The Clarinet today, and the Violin design you picked.'
TODAY = dict(title='Clarinet today', note='Black wood with silver rings and keys. One key glows because the model was saved with it pressed. Its lavender only tints the glass of the ball.')
REF = dict(code='V30', title='Violin, Baroque', note='Your pick for the Violin: herringbone marquetry down the fingerboard and tailpiece, double purple purfling, ivory pegs.')
def base(): return job().build()
