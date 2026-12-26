"""The Marimba page: which designs, in what order, with what words."""
from m2 import *
for k in ('stand_', 'hanging'): D.pop(k)
PREFIX = 'M'; TITLE = 'Marimba Colour Designs'; OUTDIR = S + '/mpage'; WIDE = True
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('underglow', 'Glow under the bars'), ('octaves', 'Every C'), ('sharps', 'Purple sharps'), ('bars_', 'Purpleheart bars'), ('purple_keys', 'Two purples'),
                       ('pipes_', 'Purple pipes'), ('anodised', 'Anodised pipes'), ('frame_', 'Purple frame')]),
 ('With a third tone', [('piano', 'Piano keys'), ('black_bars', 'Black bars'), ('black_gold', 'Black and gold'), ('black_frame', 'Black frame'), ('silver', 'Silver pipes'),
                        ('white_', 'White frame'), ('banded', 'Striped frame'), ('neon', 'Neon')]),
 ('Fades', [('keys_fade', 'Low to high'), ('pipes_fade', 'Pipe fade'), ('glissando', 'Glissando'), ('crossfade', 'Crossfade'), ('octave_steps', 'Octave steps'), ('scale', 'Scales'),
            ('struck', 'Struck'), ('dipped', 'Dipped pipes'), ('waterline', 'Tide line'), ('frost', 'Frost')]),
 ('Patterns and decals', [('alternate', 'Every other bar'), ('stripe', 'Centre stripe'), ('ends', 'Dipped ends'), ('checker', 'Harlequin'), ('hoops', 'Hoops'), ('tipped', 'Tipped pipes'),
                          ('candy_pipes', 'Candy stripes'), ('curtain', 'Stage curtain'), ('amethyst', 'Amethyst')]),
]
NOTES = {
 'underglow': 'The smallest change. A purple light glows under the bars and shows in the gaps between them.',
 'octaves': 'Every C bar is purple, so the five octaves are marked along the keyboard. The rest stays rosewood.',
 'sharps': 'The back row of bars, the sharps, is purple. The front row stays rosewood.',
 'bars_': 'Every bar is purple, each a slightly different shade as the wooden ones are. Purpleheart is a real timber of this colour.',
 'purple_keys': 'A keyboard in two purples: pale bars in the front row and deep purple sharps behind.',
 'pipes_': 'The resonator pipes under the bars are painted purple. Bars and frame stay natural.',
 'anodised': 'The pipes are purple metal instead of paint, so they keep the shine and shadow the brass ones have.',
 'frame_': 'The wooden frame round the bars is purple. Bars, pipes and stand stay natural.',
 'piano': 'The bars as a piano keyboard, white in front and black behind, over purple pipes.',
 'black_bars': 'Black bars in a dark frame over purple pipes.',
 'black_gold': 'Black bars with purple sharps in a dark frame, over the natural brass pipes.',
 'black_frame': 'Rosewood bars in a black frame, with purple pipes.',
 'silver': 'Purple bars over silver pipes, as on marimbas with aluminium resonators.',
 'white_': 'Purple bars in a white frame on a white stand, over the brass pipes.',
 'banded': 'A purple frame with a white stripe running round it. Bars and pipes stay natural.',
 'neon': 'A black marimba traced in light. The ends of every bar and the foot of every pipe glow, so the two curves of the instrument show.',
 'keys_fade': 'The bars fade with the notes, from dark plum at the low end to pale lilac at the high end.',
 'pipes_fade': 'The pipes fade with the notes, from dark plum for the long low pipes to pale lilac for the short high ones.',
 'glissando': 'Bars and pipes fade together, dark at the low end and pale at the high end.',
 'crossfade': 'Bars and pipes fade in opposite directions: the bars from pale to dark, the pipes under them from dark to pale.',
 'octave_steps': 'Each octave of bars is one shade, stepping from dark plum to white across the five octaves.',
 'scale': 'Within each octave the bars run from pale at C to dark at B, then start again. The sharps are black.',
 'struck': 'Every bar is palest in the middle, where it is struck, and deep purple at its ends.',
 'dipped': 'Each pipe is dipped in purple at its foot and fades up to brass, so the colour follows the sloping line of the pipes.',
 'waterline': 'Purple fills the pipes up to one level line with a white edge. Only the long low pipes reach down into it.',
 'frost': 'The pipes are white at the top and deepen to purple at their feet, under purple bars in a white frame.',
 'alternate': 'Every other bar is purple and the ones between stay rosewood.',
 'stripe': 'A purple stripe runs along the keyboard across the middle of every bar.',
 'ends': 'Both ends of every bar are purple, leaving rosewood in the middle.',
 'checker': 'Purple and white chequers, two squares to a bar.',
 'hoops': 'Purple hoops round every pipe at the same heights, so they line up as bands across the whole set.',
 'tipped': 'The foot of every pipe is purple above a white ring, tracing the sloping line of the pipes.',
 'candy_pipes': 'The pipes alternate purple and white.',
 'curtain': 'The pipes hang like a stage curtain, in two purples for the folds with a brass fringe left at the bottom. The frame is black.',
 'amethyst': 'Bars and pipes in a scatter of purples, from pale lilac to dark plum, like a cut stone.',
}
FAV = {'octaves', 'piano', 'neon', 'crossfade', 'scale', 'struck', 'dipped', 'curtain'}
INTRO = ('__COUNT__ ways to bring the Marimba\'s purple <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural rosewood bars, brass pipes and wooden frame. '
         'Designs follow how it is built: two rows of bars like a keyboard, shorter toward the high notes, and a resonator pipe under each bar, long at the low end and short at the high end. '
         'The pipes are the biggest surface, and in the fight ball they show most.')
MIX = 'M9 with the pipes of M24'
REFSUB = 'The Marimba today, and the Euphonium design you picked.'
TODAY = dict(title='Marimba today', note='Rosewood bars over brass pipes in a wooden frame on a black stand. Its purple only tints the glass of the ball.')
REF = dict(code='E18', title='Euphonium, Mortar', note='Your pick for the Euphonium: a black instrument with the bell lit from inside, white-hot at the throat.')
def base(): return job().build()
