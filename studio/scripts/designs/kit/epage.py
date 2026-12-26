"""The Euphonium page: which designs, in what order, with what words."""
from e2 import *
PREFIX = 'E'; TITLE = 'Euphonium Colour Designs'; OUTDIR = S + '/epage'
SWAY = [-24, -16, -8, 0, 8, 16, 24]; RB = 128
ORDER = [
 ('Plain and simple', [('inside_', 'Amber inside'), ('flare_', 'Amber flare'), ('stack', 'Amber bell'), ('wrap_', 'Amber wrap'), ('valves_', 'Amber valves'), ('slides_', 'Amber slides'),
                       ('lacq', 'Amber lacquer')]),
 ('With a third tone', [('gold_wash', 'Gold wash'), ('silver_trim', 'Silver and amber'), ('silver_bell', 'Silver with an amber bell'), ('black_', 'Black and amber'), ('black_bell', 'Black bell'),
                        ('split', 'Two halves'), ('white_', 'White and amber'), ('neon', 'Neon')]),
 ('Fades', [('long_note', 'Long note'), ('sunrise', 'Dipped'), ('mortar', 'Mortar'), ('sunburst', 'Sunburst bell'), ('halftone', 'Thickening rings'), ('four_valves', 'Four valves')]),
 ('Patterns and decals', [('bee', 'Bumblebee'), ('growing', 'Hornet'), ('checker', 'Harlequin'), ('tent', 'Circus stripes'), ('racing', 'Racing stripe'), ('taxi', 'Taxi'), ('cone', 'Road cone'),
                          ('counted', 'Counted valves'), ('bullseye', 'Bullseye'), ('sunflower', 'Sunflower'), ('honeycomb', 'Honeycomb'), ('honey_drip', 'Honey drip'), ('fizz', 'Ginger beer')]),
]
NOTES = {
 'inside_': 'The smallest change. Only the inside of the bell, which faces the viewer, is bright amber. Everything else stays brass.',
 'flare_': 'The flare of the bell is amber inside and out, from the ring below it up to the rim.',
 'stack': 'The whole bell is amber enamel, from the bottom bow up to the rim and inside. The tubing and valves stay brass.',
 'wrap_': 'The big oval of tubing is amber, from the valves round the top, down the side and through the bottom bow. The bell stays brass.',
 'valves_': 'Only the four valve casings are amber, the three on top and the fourth on the side.',
 'slides_': 'The valve slides, the thin loops of tubing under the valves, are amber.',
 'lacq': 'The Bass Sax way. All the tubing and the valve casings are amber enamel with brass rings and caps, and the inside of the bell is pale.',
 'gold_wash': 'A silver-plated euphonium with the inside of its bell washed in amber, as brass band instruments often are.',
 'silver_trim': 'Silver plate with the working parts in amber: the four valves, their slides and the bell rim.',
 'silver_bell': 'Silver tubing with an amber bell and amber valve caps.',
 'black_': 'Black tubing with amber valves, an amber rim and amber inside the bell.',
 'black_bell': 'The brass euphonium with a black bell, an amber rim and amber inside it. Black valve caps.',
 'split': 'The two halves of the air path in two colours: everything before the bell is black, the bell is amber, and the valves between them stay brass.',
 'white_': 'White tubing with amber valves, an amber rim and amber inside the bell.',
 'neon': 'A neon sign of a euphonium. The tubing and the bell rim glow amber, and the bell and valves are black.',
 'long_note': 'The colour travels with the air. It starts black at the mouthpiece and warms through brown and amber round the tubing to pale amber at the rim.',
 'sunrise': 'A silver euphonium dipped in amber. The bottom half is amber and it fades to silver by the valves.',
 'mortar': 'After its attack, the Bell Mortar. A black barrel with the bell lit from inside, white-hot at the throat and cooling to the rim.',
 'sunburst': 'The inside of the bell is a sunburst, like the finish on a guitar: pale in the middle, through amber to dark brown at the rim. The outside stays brass.',
 'halftone': 'A fade made of rings. Amber rings round a black bell start hair-thin at the bottom and thicken until they close up at the rim.',
 'four_valves': 'Each valve has its own shade, from pale amber for the first to brown for the fourth, and the slides take the shade of their valve.',
 'bee': 'Black and amber rings up the bell, with amber inside.',
 'growing': 'Black and amber rings along the whole instrument, from the valves round the tubing to the rim. Each ring is as long as the tube is wide, so they grow with it.',
 'checker': 'Black and amber chequers wrapped round the bell and carried on inside it, small at the bottom and large at the rim.',
 'tent': 'Amber and white stripes run the length of the bell and widen with it, like a circus tent, inside as well.',
 'racing': 'An amber bell with a black racing stripe, edged in white, up the line that faces the viewer.',
 'taxi': 'An amber euphonium with a black and white chequered band round the bell and black valve caps.',
 'cone': 'The bell is a cone, so here it is a road cone: amber with two white bands, standing on a black bottom bow.',
 'counted': 'Amber valve casings with black bands that count them, one on the first valve up to four on the fourth.',
 'bullseye': 'Amber and black rings inside the bell, round an amber middle, on a black bell.',
 'sunflower': 'The inside of the bell is a sunflower: amber petals round the dark throat. The outside stays brass.',
 'honeycomb': 'The whole bell is honeycomb, with cells in three ambers that grow toward the rim.',
 'honey_drip': 'A black euphonium with honey pouring over the rim of its bell and running down the outside in drips. Amber valves.',
 'fizz': 'The bell as a glass of ginger beer: brown at the bottom bow, amber with bubbles up the bell, and a white head of foam at the top and inside.',
}
FAV = {'gold_wash', 'neon', 'mortar', 'growing', 'sunflower', 'honeycomb', 'honey_drip', 'fizz'}
INTRO = ('__COUNT__ ways to bring the Euphonium\'s amber <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural brass. '
         'Amber is close to brass, as the Trumpet\'s yellow was, so it is used as bright enamel that stands apart from the metal, and black, white and silver do a lot of the work. '
         'Designs follow the shape: the tall bell that widens all the way up, its inside, which faces the viewer, the big oval of tubing beside it, and the four valves with their slides.')
MIX = 'E11 with the inside of E19'
REFSUB = 'The Euphonium today, and the Organ design you picked.'
TODAY = dict(title='Euphonium today', note='Brass all over with a silver mouthpiece and pearl buttons. Its amber only tints the glass of the ball.')
REF = dict(code='O33', title='Organ, Equaliser', note='Your pick for the Organ: the pipes are the bars of a sound meter in a black case, lit in rose blocks.')
def base(): return job().build()
