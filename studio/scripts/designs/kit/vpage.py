"""The Violin page: which designs, in what order, with what words."""
from v3 import *
PREFIX = 'V'; TITLE = 'Violin Colour Designs'; OUTDIR = S + '/vpage'
SWAY = [-24, -18, -12, -6, 0, 6, 12, 18, 24]; RB = 128
ORDER = [
 ('Plain and simple', [('fit', 'Purple fittings'), ('strings', 'Four strings'), ('purfled', 'Purfling'), ('glow', 'Inner glow'), ('top', 'Purple top'), ('stained', 'Purple stain')]),
 ('With a third tone', [('midnight', 'Midnight'), ('tuxedo', 'Tuxedo'), ('black_burst', 'Black burst'), ('ebony_wood', 'Ebony dip'), ('ivory', 'Ivory'), ('neon', 'Neon')]),
 ('Fades', [('burst', 'Purple burst'), ('heartwood', 'Heartwood'), ('dipped', 'Dipped'), ('topdown', 'Top down'), ('dusk', 'Dusk'), ('sidefade', 'Low to high'),
            ('glissando', 'Glissando'), ('contours', 'Contour lines'), ('worn', 'Worn varnish')]),
 ('Patterns and decals', [('frame', 'Wide binding'), ('split', 'Half and half'), ('stripes', 'Racing stripes'), ('chevron', 'Chevrons'), ('flame', 'Tiger flame'), ('harlequin', 'Harlequin'),
                          ('checker', 'Chequered binding'), ('inlay', 'Inlaid'), ('baroque', 'Baroque'), ('ripples', 'Resonance'), ('nocturne', 'Nocturne'), ('fire', "Devil's fiddle")]),
]
NOTES = {
 'fit': 'All natural wood. The parts that are ebony on a real violin turn purple: fingerboard, tailpiece, chinrest and pegs.',
 'strings': 'Natural wood. The fingerboard and tailpiece carry four stripes, one under each string, from deep purple under the low string to pale lilac under the high one. Each peg matches its string.',
 'purfled': 'Natural wood with a double purple inlay line that follows the outline, where a real violin has its purfling. Purple f-holes, pegs and scroll eye.',
 'glow': 'All natural wood. The f-holes are lit purple from inside the body and the light spills onto the top around them.',
 'top': 'The top plate is varnished purple with a black inlay line. Ribs, back, neck and scroll stay natural wood and the fittings stay ebony.',
 'stained': 'The Bass Sax way. The whole body is stained purple with a maple inlay line. Neck, scroll and ebony fittings stay natural.',
 'midnight': 'Black body with purple purfling, f-holes lit purple, purple tailpiece and pegs. Neck and scroll stay wood.',
 'tuxedo': 'Black top with a maple inlay line over natural wood ribs, neck and scroll. Fingerboard, tailpiece, chinrest and pegs in purple.',
 'black_burst': 'A burst in black. Purple glows in the middle of each bout and darkens to black at the edges and ribs. Neck and scroll stay wood.',
 'ebony_wood': 'Natural wood whose lower bout sinks into black. Purple fingerboard, tailpiece, chinrest and pegs.',
 'ivory': 'White body with purple purfling, f-holes and fittings. Neck and scroll stay wood.',
 'neon': 'A black violin traced in light: the outline, f-holes, fingerboard edges, bridge and pegs glow purple.',
 'burst': 'The classic sunburst, in purple. Bare golden wood in the middle of each bout deepens through red to purple at the edges, with purple ribs.',
 'heartwood': 'The reverse burst. Natural wood at the edges with purple welling up through the middle of the plate.',
 'dipped': 'Purple at the bottom of the body thins out through magenta into natural wood by the upper bout.',
 'topdown': 'Purple scroll, neck and upper bout, fading to natural wood at the lower bout.',
 'dusk': 'Natural wood at the shoulders sinking through purple to black at the bottom.',
 'sidefade': 'A fade across the strings: purple on the low-string side to natural wood on the high-string side. The low side of the neck and scroll is purple too.',
 'glissando': 'All natural wood. The fingerboard runs from ebony at the nut through purple to pale lilac at the high end, with a purple tailpiece and pegs.',
 'contours': 'A fade made of lines. Purple bands follow the outline like the height lines of the carved plate, thick at the edge and thinning toward the middle.',
 'worn': 'Purple varnish rubbed back to bare wood where a played violin wears: along the edges, beside the tailpiece under the jaw, and where the hand comes round the upper bout.',
 'frame': 'A broad purple band follows the whole outline with a black line inside it. Purple ribs, natural wood in the middle.',
 'split': 'Split down the centre seam. The low-string half is purple and the high-string half natural wood, right up through the neck, scroll and pegs.',
 'stripes': 'Two purple stripes with ivory pinstripes run the length of the body, one either side of the fingerboard.',
 'chevron': 'Broad purple and wood chevrons mirrored on the centre seam and edged in black.',
 'flame': 'The rippling figure of flamed maple, drawn in purple across the top and mirrored on the centre seam the way a bookmatched plate is.',
 'harlequin': 'Purple and black diamonds across the top inside an ivory line, with natural wood edges and ribs.',
 'checker': 'A purple and black chequered binding round the whole outline with an ivory line inside it, on natural wood. Black ribs.',
 'inlay': 'After the decorated violins of the old Cremona makers: a black channel round the outline set with purple diamonds and ivory dots between two purple lines.',
 'baroque': 'Purple and ivory herringbone marquetry down the fingerboard and tailpiece, as some baroque violins had, with double purple purfling and ivory pegs.',
 'ripples': 'Rings spread across the top from the bridge, where the sound starts. They are strong purple near it and fade as they travel.',
 'nocturne': 'Night sky. Black at the bottom rising to purple at the shoulders, scattered with stars, with a maple crescent moon on the upper bout.',
 'fire': "Black violin with purple fire climbing from the bottom of the body. F-holes lit purple, wood neck and scroll.",
}
FAV = {'black_burst', 'burst', 'midnight', 'harlequin', 'baroque'}
INTRO = ('__COUNT__ ways to bring the Violin\'s purple <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural '
         'varnished wood. Each one is laid out on the Violin\'s own shape: round the outline of the bouts and waist, along the centre seam, from the f-holes and bridge, down the fingerboard and tailpiece. '
         'Some add a neutral third tone (black, ivory or white).')
MIX = 'V9 with the fingerboard of V30'
REFSUB = 'The Violin today, and the Tuba design you picked.'
TODAY = dict(title='Violin today', note='All red-brown varnished wood with ebony fittings. Its purple only tints the glass of the ball. The two loose specks beside it are the ends of its bow.')
REF = dict(code='T3', title='Tuba, Indigo lacquer', note='Your pick for the Tuba. The colour is a finish on the big parts, and the natural material stays on the fittings and inside the bell.')
def base(): return job().build()
def crop_model():
    j = job(); j.hide(FROG + TIP); return j.build()
