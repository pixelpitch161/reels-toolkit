"""The Flute page: which designs, in what order, with what words."""
from f2 import *
PREFIX = 'F'; TITLE = 'Flute Colour Designs'; OUTDIR = S + '/fpage'; WIDE = True
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('keys_', 'Ice keys'), ('key_scale', 'Key scale'), ('head_', 'Ice head joint'), ('foot_', 'Blue foot joint'), ('ice', 'Ice flute'), ('three', 'Three joints'),
                       ('steel', 'Blue steel'), ('blued', 'Blue enamel')]),
 ('With a third tone', [('ebony', 'Ebony'), ('neon', 'Neon'), ('gold_lip', 'Gold lip plate'), ('gold', 'Gold flute'), ('ice_gold', 'Ice and gold'), ('midnight', 'Midnight'),
                        ('porcelain', 'Porcelain'), ('black_head', 'Black ends'), ('black_keys', 'Black keys')]),
 ('Fades', [('breath', 'Breath'), ('frost', 'Frost'), ('deep', 'Deep water'), ('comet', 'Comet'), ('frost_ends', 'Frosted ends'), ('glint', 'Glint'), ('scale', 'Scale'), ('touch', 'Touch')]),
 ('Patterns and decals', [('wand', 'Magic wand'), ('beam', 'Beam'), ('bound', 'Bound'), ('notes', 'Note by note'), ('tone_rings', 'Tone rings'), ('candy', 'Candy stripe'), ('hoops', 'Hoops'),
                          ('tipped', 'Dipped ends'), ('bamboo', 'Ice cane'), ('lighthouse', 'Lighthouse')]),
]
NOTES = {
 'keys_': 'The smallest change. The seven key cups and the lip plate are bright ice blue. The tube stays silver.',
 'key_scale': 'The seven keys run from dark blue near the head to white at the foot, like a scale going up. The tube stays silver.',
 'head_': 'The head joint, the part you blow across, is ice-blue enamel. A silver ring marks where it meets the silver body.',
 'foot_': 'The short foot joint at the far end is steel blue, and its one key is ice blue.',
 'ice': 'The whole tube is ice-blue enamel, with silver rings at the joints and ends and silver keys.',
 'three': 'A flute comes apart in three pieces, and each has its own blue: palest for the head joint, mid blue for the body, steel blue for the foot.',
 'steel': 'The tube is metal in the Flute\'s dark blue-grey, so it still shines and shades as silver does. Keys and lip plate are bright ice blue.',
 'blued': 'Steel-blue enamel from end to end, with glowing ice-blue rings at the joints and ends, and ice-blue keys.',
 'ebony': 'A black wooden flute, as flutes were before silver ones, with silver rings and ice-blue keys and lip plate.',
 'neon': 'A black flute traced in light. The keys, the lip plate and a ring at each joint and end glow ice blue. A cousin of your Clarinet pick.',
 'gold_lip': 'Silver flutes are often given a gold lip plate. Here the lip plate, crown and joint rings are gold and the keys are ice blue.',
 'gold': 'A gold flute with ice-blue keys, lip plate and rings.',
 'ice_gold': 'An ice-blue tube with every fitting in gold: keys, lip plate, rings and crown.',
 'midnight': 'Dark navy enamel with silver rings and lip plate, and ice-blue keys.',
 'porcelain': 'A white tube with steel-blue keys, rings and lip plate, like blue-and-white china.',
 'black_head': 'A black head joint and foot joint with an ice-blue body between silver rings. The keys are black, except the last one.',
 'black_keys': 'An ice-blue tube with black keys, lip plate and rings.',
 'breath': 'Colour starts at the mouth hole, white where the breath goes in, and fades down the tube to plain silver past the first keys.',
 'frost': 'A soft fade from white at the crown through ice blue to steel blue at the foot.',
 'deep': 'A stronger fade, from white at the crown down through blue to near black at the foot. The keys glow.',
 'comet': 'Black at the head, brightening along the tube to white at the foot, with the keys glowing along the bright part.',
 'frost_ends': 'Both ends are frosted white and fade to bare silver in the middle.',
 'glint': 'White in the middle and darkening to navy at both ends, like a streak of light along the tube.',
 'scale': 'The tube gets a step lighter at every key, from navy at the head to white at the foot, like a scale climbing note by note.',
 'touch': 'A navy flute that lights up white under the three keys being pressed, fading away along the tube on both sides.',
 'wand': 'Black with white tips, like a magician\'s wand. The keys and lip plate are black, so only the two tips show.',
 'beam': 'The head joint is a black grip with silver bands, and the rest of the flute is a blade of pale blue light.',
 'bound': 'A black flute with bands of ice-blue thread wound round it, the way bamboo flutes are bound.',
 'notes': 'The body is cut into one block for each key, alternating ice blue and steel blue. The head joint stays silver.',
 'tone_rings': 'A steel-blue tube with a pale ring round it under every key.',
 'candy': 'White and steel-blue stripes wind round the tube from end to end.',
 'hoops': 'Even bands of ice blue and steel blue from end to end.',
 'tipped': 'Both ends are dipped in navy with a white line at the edge. The keys are navy and the rest stays silver.',
 'bamboo': 'Segments like a cane of bamboo, each fading from white to blue, with a dark ring at every joint. The segments get shorter where the keys are.',
 'lighthouse': 'Broad navy and white bands like a lighthouse, with a black lantern and a white light at the foot end.',
}
FAV = {'three', 'neon', 'gold_lip', 'comet', 'scale', 'touch', 'beam', 'candy', 'lighthouse'}
INTRO = ('__COUNT__ ways to bring the Flute\'s ice blue <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural silver. '
         'The Flute is one long thin tube, so the designs run along its length: the head joint with the lip plate, the body with its row of keys, and the short foot joint. '
         'Its ice blue is very close to silver, so it is drawn as bright pale enamel, and the darker blues, black, white and gold carry the contrast. '
         'As with the Clarinet, the Flute is only about 2 pixels wide in the fight ball, so these designs show in the close-up and on the VS card and hardly at all in the ball.')
MIX = 'F24 with the gold fittings of F13'
REFSUB = 'The Flute today, and the Marimba design you picked.'
TODAY = dict(title='Flute today', note='A plain silver tube with silver keys. Its ice blue only tints the glass of the ball.')
REF = dict(code='M34', title='Marimba, Stage curtain', note='Your pick for the Marimba: the pipes hang in two purples like a stage curtain, in a black frame.')
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
