"""The Trombone page: which designs, in what order, with what words."""
from tb1 import *
PREFIX = 'TB'; TITLE = 'Trombone Colour Designs'; OUTDIR = S + '/tbpage'
SWAY = [-15, -10, -5, 0, 5, 10, 15]; RB = 128
ORDER = [
 ('Plain and simple', [('mint_bell', 'Mint bell'), ('mint_slide', 'Mint slide'), ('mint_lacquer', 'Mint lacquer'), ('mint_fittings', 'Mint fittings'),
                       ('two_tone', 'Two tone'), ('dipped', 'Dipped'), ('half_bell', 'Half and half'), ('silver', 'Silver')]),
 ('With a third tone', [('jade', 'Jade'), ('black_mint', 'Black and mint'), ('black_bell', 'Black bell'), ('midnight', 'Midnight'), ('pearl', 'Pearl'),
                        ('neon', 'Neon'), ('rose_brass', 'Rose brass'), ('chrome_mint', 'Chrome')]),
 ('Fades', [('verdigris', 'Verdigris'), ('bell_fade', 'Bell fade'), ('glowing_rim', 'Glowing rim'), ('deep', 'Deep water'), ('sea_glass', 'Sea glass')]),
 ('Patterns and decals', [('positions', 'Seven positions'), ('gores', 'Gores'), ('ripple', 'Ripple'), ('flames', 'Mint flames'), ('checker', 'Chequered rim'),
                          ('wave', 'Wave')]),
]
NOTES = {
 'mint_bell': 'The smallest change with the biggest effect: the bell\'s flare is mint enamel, on an otherwise brass trombone.',
 'mint_slide': 'The slide in mint: both outer tubes and the crook at the end, with a jade bumper. The bell stays brass.',
 'mint_lacquer': 'Every brass part in a glossy mint lacquer, keeping the silver slide crook, stockings and mouthpiece.',
 'mint_fittings': 'The trombone stays brass, and every silver fitting turns mint: the slide crook, stockings, tuning-slide rings, mouthpiece and the bell rim.',
 'two_tone': 'Split where a trombone comes apart: the bell section (bell, gooseneck and tuning slide) in mint lacquer, the slide section in brass.',
 'dipped': 'Dipped in mint at both ends: the rim of the bell with a straight edge, and the crook at the end of the slide.',
 'half_bell': 'The bell split down its length, half brass and half mint, so it changes as the trombone turns.',
 'silver': 'A silver-plated trombone with a mint enamel bell.',
 'jade': 'Deep jade lacquer, the fighter\'s dark green, with a bright mint bell, a gold rim and gold fittings.',
 'black_mint': 'Black lacquer with brass fittings and a mint bell.',
 'black_bell': 'A black bell on a brass trombone, with a mint band and rim round the edge of the bell.',
 'midnight': 'All black, with glowing mint fittings: the slide crook, stockings, tuning-slide rings and a band round the bell.',
 'pearl': 'A white pearl body with a mint bell, a gold rim and gold fittings.',
 'neon': 'A black trombone traced in light. The bell rim, the slide crook, the stockings and the tuning-slide rings glow mint.',
 'rose_brass': 'Many trombones have a bell of rose brass, a pinker metal with more copper in it. Here a rose-brass bell with a mint slide.',
 'chrome_mint': 'Bright chrome all over with mint enamel on the long outer slide tubes and the bell rim.',
 'verdigris': 'Old brass grows a blue-green patina called verdigris. Here it creeps over the brass in patches, thickest on the bell.',
 'bell_fade': 'The bell fades from brass at its narrow end to mint at the rim.',
 'glowing_rim': 'The bell glows from its rim, white-hot at the edge and fading back into brass, as if the note is still ringing.',
 'deep': 'A black trombone whose bell lightens from black through deep teal to mint at the rim, like looking up out of deep water.',
 'sea_glass': 'The whole trombone shades from deep teal at the tuning slide to pale mint at the slide crook, like sea glass.',
 'positions': 'A trombonist plays seven slide positions. Here each one is marked with a mint ring round the outer slide.',
 'gores': 'The bell is cut into eight panels from the neck to the rim, mint and brass in turn, with a mint rim.',
 'ripple': 'Mint rings ripple out along the bell like sound spreading from it.',
 'flames': 'Mint flames with black edges lick back from the rim of the bell over the brass.',
 'checker': 'A band of black and mint chequers round the rim of the bell, with a mint slide crook.',
 'wave': 'The edge of the bell is mint below a white wave line, like a sound wave drawn round it.',
}
FAV = {'mint_bell', 'mint_lacquer', 'jade', 'black_bell', 'neon', 'rose_brass', 'verdigris', 'deep', 'flames', 'checker'}
INTRO = ('__COUNT__ ways to bring the Trombone\'s mint <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural brass and silver. '
         'Designs follow how it is built: the bell, the slide with its silver crook and stockings, and the bell section with the gooseneck and the tuning slide. '
         'The bell is the part you see most: it is the only big shape in the fight ball, so it carries most designs. The slide tubes are thin lines, so their colour shows as a line on the VS card and in the close-up. '
         'Black, white, chrome, jade and rose brass come in as third tones. The ball glass is tinted mint, so black, brass or rose bells stand out in the ball more than mint ones.')
MIX = 'TB11 with the flames of TB25'
REFSUB = 'The Trombone today, and the Piccolo design you picked.'
TODAY = dict(title='Trombone today', note='Brass with a silver slide crook, stockings and fittings. Its mint only tints the glass of the ball.')
REF = dict(code='PC9', title='Piccolo, Gold trim', note='Your pick for the Piccolo: black wood with gold rings, crown and lip plate, and butter-yellow keys.')
SEARCH = 'A review page of 27 colour designs for the Trombone fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
