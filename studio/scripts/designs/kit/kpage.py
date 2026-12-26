"""The Drums page: which designs, in what order, with what words."""
from k3 import *
PREFIX = 'D'; TITLE = 'Drums Colour Designs'; OUTDIR = S + '/kpage'; WIDE = True
SWAY = [-30, -24, -18, -12, -6, 0, 6, 12, 18, 24, 30]; RB = 128
ORDER = [
 ('Plain and simple', [('wrap_', 'Orange wrap'), ('hoops_', 'Orange hoops'), ('snare', 'Orange snare'), ('front_head', 'Orange front head'), ('heads', 'Orange heads'),
                       ('cymbals_', 'Orange cymbals'), ('lacq', 'Orange lacquer'), ('amber', 'Amber acrylic')]),
 ('With a third tone', [('black', 'Black and orange'), ('white', 'White and orange'), ('blackhead', 'Black front head'), ('neon', 'Neon')]),
 ('Fades', [('fade', 'Shell fade'), ('fade_black', 'Fade to black'), ('burst', 'Burst'), ('head_burst', 'Sunburst head'), ('steps', 'Stepped burst'), ('size_fade', 'Small to large'),
            ('heat', 'Hot cymbals'), ('eclipse', 'Eclipse')]),
 ('Patterns and decals', [('target', 'Target'), ('band', 'Centre band'), ('triband', 'Three bands'), ('spiral', 'Spiral'), ('rays', 'Sun rays'), ('star', 'Star'), ('sparkle', 'Sparkle wrap'),
                          ('checker', 'Chequered'), ('hazard', 'Hazard stripes'), ('speaker', 'Speaker'), ('vinyl', 'Record'), ('sun', 'Sunset'), ('planet', 'Gas giant'), ('slice', 'Orange slice')]),
]
NOTES = {
 'wrap_': 'The four wooden shells are wrapped in orange. The silver snare, chrome hoops, white heads and brass cymbals stay natural, and the spot on the bass drum turns orange.',
 'hoops_': 'The wooden kit as it is, with every hoop in orange and an orange spot on the bass drum.',
 'snare': 'The smallest change. Only the snare drum and the spot on the bass drum are orange.',
 'front_head': 'The natural kit with the big front head of the bass drum in orange, inside a white edge.',
 'heads': 'Every drum head is orange, the bass drum\'s front and the tops of the toms and snare. Wooden shells stay natural.',
 'cymbals_': 'The natural kit with all three cymbals in orange and an orange spot on the bass drum.',
 'lacq': 'The Bass Sax way. Every shell, the snare included, is orange lacquer with deeper orange hoops, white heads and a big orange spot.',
 'amber': 'See-through orange plastic shells, like the acrylic kits of the 1970s, glowing where the light comes through. The heads are tinted amber and the far hoop shows through the bass drum.',
 'black': 'Black shells with orange hoops. The bass drum head is black with an orange ring and spot.',
 'white': 'White shells with orange hoops and an orange bass drum head.',
 'blackhead': 'The natural wooden kit with a black bass drum head carrying an orange ring and spot.',
 'neon': 'A black kit traced in light: every hoop, two rings on the bass drum head and the edge of each cymbal glow orange.',
 'fade': 'Each shell fades from natural wood at the bottom to orange at the top, and the bass drum head does the same.',
 'fade_black': 'Each shell runs from orange at the top to black at the bottom. The bass drum head has no white edge and fades the same way.',
 'burst': 'A burst finish. Each shell is orange round the middle and darkens to black at both hoops, and the bass drum head glows from a pale centre to a black rim.',
 'head_burst': 'The natural wooden kit. The bass drum head is a sunburst, yellow in the middle through orange to dark brown at the rim.',
 'steps': 'A burst in steps. Rings on the bass drum head go from white in the middle through yellow and orange to dark at the rim, and the shells are banded light at the top to dark at the bottom.',
 'size_fade': 'The colour deepens with the size of the drum: a yellow small tom, a lighter orange second tom, an orange snare, a deep orange floor tom and a burnt orange bass drum.',
 'heat': 'Each cymbal runs from brass at the bell to orange at the edge. Orange hoops and spot on the natural wooden kit.',
 'eclipse': 'Black shells. The bass drum head is an eclipse: a black disc with a bright rim and a corona fading from yellow through orange to black.',
 'target': 'Orange and white rings on the bass drum head, with a broad orange band between white on each shell.',
 'band': 'An orange band between white pinstripes round the middle of each wooden shell. The bass drum head carries the same band as a ring.',
 'triband': 'Three bands round every shell, yellow, orange and burnt orange, and the same three as rings on the bass drum head.',
 'spiral': 'Orange and white stripes spiral round each shell like a barber pole, and a two-armed spiral winds out from the middle of the bass drum head.',
 'rays': 'Orange and yellow rays fan out from the middle of the bass drum head. Plain orange shells.',
 'star': 'A white star in a white ring on an orange bass drum head. Orange shells with white hoops.',
 'sparkle': 'An orange sparkle wrap on the shells, flecked with yellow and white glints, and a sparkle ring on the bass drum head.',
 'checker': 'A black and white chequered band round each orange shell, and a chequered ring round the orange bass drum head.',
 'hazard': 'Black shells with a band of orange hazard stripes, and a ring of slanted stripes round the bass drum head like a spinning saw.',
 'speaker': 'The bass drum as a speaker: a black surround, an orange cone and a black dust cap. Black shells, chrome hoops.',
 'vinyl': 'The bass drum head as a record, black with grooves and a sheen, and an orange label in the middle. Black shells with orange hoops.',
 'sun': 'A setting sun on a black bass drum head, yellow at the top to red at the bottom and cut by black bars that thicken downward. Black shells and heads, orange hoops.',
 'planet': 'The bass drum head as a banded planet in orange, cream and brown, with a red storm spot. Natural wooden shells with orange hoops.',
 'slice': 'Every head is a slice of orange: rind, white pith and segments. The big one is the bass drum and the toms and snare are smaller slices. Orange shells for the peel.',
}
FAV = {'amber', 'neon', 'burst', 'eclipse', 'vinyl', 'planet', 'slice'}
INTRO = ('__COUNT__ ways to bring the Drums\' orange <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the kit alongside its natural '
         'wooden shells, silver snare, chrome hoops, white heads and brass cymbals. The big front head of the bass drum faces the camera, so it is the kit\'s billboard, and round designs '
         '(rings, bursts, rays and pictures) are built outward from its middle. On the shells colour runs round the drum or from hoop to hoop. '
         'Some add a third tone (black or white).')
MIX = 'D9 with the bass drum head of D31'
REFSUB = 'The Drums today, and the Piano design you picked.'
TODAY = dict(title='Drums today', note='Wooden shells, a silver snare, white heads and brass cymbals, with a red spot on the bass drum. Its orange only tints the glass of the ball.')
REF = dict(code='P21', title='Piano, Racing belt', note='Your pick for the Piano: a blue belt with white pinstripes round the case, and a matching border inside the lid.')
def base(): return job().build()
