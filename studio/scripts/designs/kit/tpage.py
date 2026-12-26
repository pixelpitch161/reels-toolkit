"""The Trumpet page: which designs, in what order, with what words."""
from t2 import *
PREFIX = 'TR'; TITLE = 'Trumpet Colour Designs'; OUTDIR = S + '/tpage'; WIDE = True
SWAY = [-15, -10, -5, 0, 5, 10, 15]; RB = 128
ORDER = [
 ('Plain and simple', [('bell_', 'Yellow bell'), ('section', 'Yellow bell section'), ('valves_', 'Yellow valves'), ('slides_', 'Yellow slides'), ('lead_', 'Yellow leadpipe'), ('lacq', 'Yellow lacquer')]),
 ('With a third tone', [('black_', 'Black and yellow'), ('black_bell', 'Black bell'), ('split', 'Two halves'), ('silver', 'Silver and yellow'), ('white_', 'White and yellow'), ('white_bell', 'White bell'),
                        ('neon', 'Neon')]),
 ('Fades', [('dipped', 'Dipped'), ('ember', 'Ember'), ('long_note', 'Long note'), ('halftone', 'Thickening rings'), ('three_valves', 'Three valves')]),
 ('Patterns and decals', [('bee', 'Bumblebee'), ('checker', 'Harlequin bell'), ('tent', 'Circus stripes'), ('racing', 'Racing stripe'), ('counted', 'Counted valves'), ('hazard', 'Hazard stripes'),
                          ('taxi', 'Taxi'), ('garland', 'Garland'), ('honeycomb', 'Honeycomb'), ('daffodil', 'Daffodil')]),
]
NOTES = {
 'bell_': 'The flare of the bell is bright yellow enamel, inside and out, from the last brace to the rim. The rest stays brass.',
 'section': 'The whole bell section is yellow, from the first valve round the back bend and out to the rim. Leadpipe, slides and valves stay brass.',
 'valves_': 'Only the three valve casings are yellow.',
 'slides_': 'The parts that move are yellow: the main tuning slide and the three valve slides.',
 'lead_': 'The leadpipe is yellow, from the mouthpiece to the tuning slide.',
 'lacq': 'The Bass Sax way. All the tubing and the valve casings are yellow enamel, with brass caps and rim and a pale inside to the bell.',
 'black_': 'Black tubing with yellow valves, a yellow rim and yellow inside the bell.',
 'black_bell': 'The brass trumpet with a black bell flare, a yellow rim and yellow inside the bell. Black valve caps.',
 'split': 'The two halves of the air path in two colours: the leadpipe side and the slides are black, the bell section is yellow, and the valves between them stay brass.',
 'silver': 'A silver trumpet with a yellow bell flare and yellow valve caps.',
 'white_': 'White tubing with yellow valves and yellow inside the bell.',
 'white_bell': 'A yellow trumpet with a white bell flare and white valve caps.',
 'neon': 'A neon sign of a trumpet. The tubing, valve caps and bell rim glow yellow, and the bell flare and valve casings are black.',
 'dipped': 'Dipped bell first. Everything is yellow at the bell end and fades back to brass by the valves.',
 'ember': 'The bell heats up toward its rim: black at the last brace, through brown and amber to yellow at the edge, with a pale rim.',
 'long_note': 'The colour travels with the air. It starts black at the mouthpiece and warms through amber along the leadpipe and round the bell section to pale yellow at the rim.',
 'halftone': 'A fade made of rings. Yellow rings round a black bell start hair-thin at the last brace and thicken until they close up at the rim.',
 'three_valves': 'Each valve and its own slide share a shade: pale yellow for the first, yellow for the second and amber for the third.',
 'bee': 'Black and yellow rings round the bell flare, growing with the bell.',
 'checker': 'Black and yellow chequers wrapped round the bell flare, small at the throat and large at the rim.',
 'tent': 'Yellow and white stripes run the length of the bell flare and widen with it, like a circus tent.',
 'racing': 'A yellow bell section with a black racing stripe, edged in white, along the line that faces the viewer.',
 'counted': 'Yellow valve casings with black bands that count them: one on the first valve, two on the second, three on the third.',
 'hazard': 'Slanted black and yellow hazard stripes on the three valve casings and round the end of the bell.',
 'taxi': 'A yellow trumpet with a black and white chequered band round the bell and black valve caps.',
 'garland': 'A black end to the bell with a scalloped yellow edge, after the engraved garlands on old trumpets. Yellow rim, black valve caps.',
 'honeycomb': 'The bell flare is honeycomb, with cells in yellow, amber and pale yellow that grow toward the rim.',
 'daffodil': 'The bell as a daffodil: yellow that pales toward the rim, ending in an orange frill.',
}
FAV = {'bell_', 'black_', 'neon', 'ember', 'halftone', 'taxi', 'honeycomb'}
INTRO = ('__COUNT__ ways to bring the Trumpet\'s yellow <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural brass. '
         'The Trumpet\'s yellow is close to brass, so here it is used as bright enamel paint that stands apart from the metal, and black, white and silver do more of the work than usual. '
         'Designs follow the tubing: the leadpipe, the three valves and their slides, the bell section, and above all the flare of the bell, where rings and stripes grow with it. '
         'The Trumpet is slim, so in a fight it is mostly the bell and the valves that show.')
MIX = 'TR7 with the bell of TR19'
REFSUB = 'The Trumpet today, and the Accordion design you picked.'
TODAY = dict(title='Trumpet today', note='Brass all over with a silver mouthpiece and pearl buttons. Its yellow only tints the glass of the ball.')
REF = dict(code='A14', title='Accordion, Keyboard fade', note='Your pick for the Accordion: the keyboard fades key by key from white at the top to deep pink at the bottom.')
def base(): return job().build()
