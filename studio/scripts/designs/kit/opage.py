"""The Organ page: which designs, in what order, with what words."""
from o3 import *
PREFIX = 'O'; TITLE = 'Organ Colour Designs'; OUTDIR = S + '/opage'; WIDE = True
SWAY = [-21, -14, -7, 0, 7, 14, 21]; RB = 128
ORDER = [
 ('Plain and simple', [('rose_feet', 'Rose mouths'), ('rose_pipes', 'Rose pipes'), ('rose_metal', 'Rose metal'), ('alternate', 'Every other pipe'), ('rose_case', 'Rose case'),
                       ('rose_columns', 'Rose columns'), ('rose_gallery', 'Rose gallery'), ('backlight', 'Backlight')]),
 ('With a third tone', [('noir', 'Black and rose'), ('tuxedo', 'Tuxedo'), ('sugar', 'Sugar'), ('gilded', 'Gilded'), ('ebony_ivory', 'Ebony and ivory'), ('neon_chapel', 'Neon chapel'),
                        ('stained', 'Stained glass'), ('cathedral', 'Cathedral')]),
 ('Fades', [('dipped_tops', 'Dipped tops'), ('rising', 'Rising'), ('tide', 'Tide line'), ('across', 'Low to high'), ('bay_shades', 'Five shades'), ('round_bays', 'Round towers'),
            ('halo', 'Halo'), ('mouth_glow', 'Glowing mouths'), ('ombre', 'Ombre case')]),
 ('Patterns and decals', [('arch_tips', 'Arch tips'), ('matchsticks', 'Matchsticks'), ('lipstick', 'Lipsticks'), ('painted', 'Painted pipes'), ('hoops', 'Hoops'), ('chevrons', 'Chevrons'),
                          ('harlequin', 'Harlequin'), ('equaliser', 'Equaliser'), ('fairground', 'Fairground')]),
]
NOTES = {
 'rose_feet': 'The smallest change. The pipe feet and the first inch above each mouth are rose, and so is the clock face. Everything else stays natural.',
 'rose_pipes': 'Every pipe is rose enamel in the natural wooden case, on the stone gallery.',
 'rose_metal': 'The pipes are cast in rose metal instead of painted, so they keep the shine and shadow of the tin ones. The carved figures are gold.',
 'alternate': 'Every other pipe is rose and the ones between stay tin, counted from the edge of each bay.',
 'rose_case': 'The Bass Sax way. All the woodwork is rose lacquer, with tin pipes and the stone gallery left natural.',
 'rose_columns': 'Only the six columns between the bays and the three little towers on top are rose, with a pale rose clock face.',
 'rose_gallery': 'The organ stays natural and the stone gallery it stands on is rose, legs and all.',
 'backlight': 'A rose light glows from inside the case, behind the tin pipes. It shows between the pipes and over the top of each bay.',
 'noir': 'Rose pipes in a black case on a dark gallery.',
 'tuxedo': 'A black case with white pipes on a white gallery. Rose is the trim: pipe feet, clock face and the three tower drums.',
 'sugar': 'A white case with gold figures, rose pipes and a white gallery.',
 'gilded': 'A rose case with gold columns, gold towers and gold figures round the natural tin pipes.',
 'ebony_ivory': 'The pipes as a keyboard, black and white in turn, in a rose case with gold figures.',
 'neon_chapel': 'A black case with black pipes. Rose light glows behind them, at every pipe mouth and in the clock.',
 'stained': 'A black case with gold figures. Each bay is lit from behind in its own shade, palest in the middle, like five windows.',
 'cathedral': 'Black and gold with rose light. Gold columns, towers and figures on a black case, a rose glow behind the pipes, and every pipe tipped in rose above a gold ring.',
 'dipped_tops': 'Each pipe is dipped in rose at the top and fades down to tin, so the colour follows the arch of every bay.',
 'rising': 'Rose rises from the mouth of each pipe and fades to tin near the top.',
 'tide': 'Rose fills the front to one level line across all five bays, with a white line at the surface and tin above.',
 'across': 'The colour runs across the pipes the way the notes do: dark plum on the left, through rose, to white on the right.',
 'bay_shades': 'Each bay has its own shade: deep rose at the sides, rose next to them and pale rose in the middle.',
 'round_bays': 'In each bay the middle pipes are pale and the edge pipes are dark, so every bay looks like a round tower.',
 'halo': 'Light spreads from the clock. The pipes are white next to it and pass through pale rose, rose and plum in an arch across the front, ending in tin at the corners.',
 'mouth_glow': 'In a black case, dark pipes glow white-hot at the mouth and cool through rose to dark metal by halfway up.',
 'ombre': 'The woodwork and the gallery fade together, from dark plum at the feet of the gallery to pale rose at the towers. Pipes stay tin.',
 'arch_tips': 'A rose tip and a thin gold ring at the top of every pipe, tracing the arch of each bay.',
 'matchsticks': 'White pipes with rose heads, like five boxes of matches.',
 'lipstick': 'Each pipe is a lipstick: a black tube, a gold collar and a rose tip. Gold feet.',
 'painted': 'After the stencilled pipes of Victorian organs. Each pipe is rose below, with a white band between two gold rings, tin above and a rose tip.',
 'hoops': 'Rose and white hoops round every pipe, measured down from its top so the bands arch with each bay.',
 'chevrons': 'Rose and tin bands that point down the middle of each bay, like a row of arrowheads.',
 'harlequin': 'Rose and white chequers, one square to a pipe, over all five bays.',
 'equaliser': 'The pipes are the bars of a sound meter in a black case. Each lights up in rose blocks to its own level, paler toward the top.',
 'fairground': 'A fairground organ. White case with a rose top, gold columns, towers and figures, harlequin pipes, and rose legs under a white gallery.',
}
FAV = {'rose_case', 'backlight', 'ebony_ivory', 'cathedral', 'halo', 'mouth_glow', 'matchsticks', 'harlequin', 'fairground'}
INTRO = ('__COUNT__ ways to bring the Organ\'s rose <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural tin pipes, dark wooden case and stone gallery. '
         'Designs follow how it is built: five bays of pipes that each rise to the middle, six columns between them, three little towers on top, a clock on the front, and a back wall that shows between the pipes. '
         'Black, white and gold join in as third tones. The Organ is wide, so most designs still read in the fight ball.')
MIX = 'O9 with the pipes of O27'
REFSUB = 'The Organ today, and the Trumpet design you picked.'
TODAY = dict(title='Organ today', note='Tin pipes in a dark wooden case on a stone gallery. Its rose only tints the glass of the ball.')
REF = dict(code='TR15', title='Trumpet, Ember', note='Your pick for the Trumpet: the bell heats up toward its rim, from black through amber to yellow.')
def base(): return job().build()
