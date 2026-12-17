"""The Ukulele page: which designs, in what order, with what words."""
from uk1 import *
PREFIX = 'UK'; TITLE = 'Ukulele Colour Designs'; OUTDIR = S + '/ukpage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('pink_head', 'Pink headstock'), ('pink_top', 'Pink top'), ('pink_binding', 'Pink binding'), ('pink_rosette', 'Pink rosette'),
                       ('pink_board', 'Pink fretboard')]),
 ('With a third tone', [('cream_vintage', 'Cream vintage'), ('ivory', 'Ivory top'), ('black_pink', 'Black and pink'), ('tuxedo', 'Tuxedo'),
                        ('rope', 'Rope binding'), ('pink_guard', 'Pink pickguard')]),
 ('Fades', [('pink_burst', 'Pink burst'), ('rose_burst', 'Rose burst'), ('black_burst', 'Black burst'), ('sunset', 'Sunset'), ('dipped', 'Dipped')]),
 ('Patterns and decals', [('hibiscus', 'Hibiscus'), ('palms', 'Palm sunset'), ('waves', 'Surf waves'), ('lei', 'Lei'), ('heart', 'Heart'),
                          ('polka', 'Polka dots'), ('gingham', 'Gingham'), ('tapa', 'Tapa cloth')]),
]
NOTES = {
 'pink_head': 'The smallest change: the headstock goes pink. The body stays natural wood.',
 'pink_top': 'The whole top is pink, with the wood neck, sides and back of today.',
 'pink_binding': 'A pink binding strip round the edge of the wood top, and pink sides.',
 'pink_rosette': 'A pink ring round the soundhole, a pink bridge and pink tuner buttons on today\'s wood ukulele.',
 'pink_board': 'A deep pink fretboard and bridge on the wood ukulele.',
 'cream_vintage': 'Wood top with cream binding and a thin pink line inside it, a pink rosette and a pink headstock with cream buttons.',
 'ivory': 'An ivory top with pink binding and a pink rosette, on a wood neck, sides and back.',
 'black_pink': 'A black body with a thin pink edge and a pink rosette, on the wood neck and headstock.',
 'tuxedo': 'A pink top with a wide black edge, black sides, a black headstock and a white rosette.',
 'rope': 'A twisted rope binding in pink and cream round the wood top, with a matching rope rosette.',
 'pink_guard': 'A pink teardrop pickguard edged in cream, hugging the soundhole as on vintage ukuleles.',
 'pink_burst': 'Natural wood in the middle of the top, fading to pink toward the edge.',
 'rose_burst': 'A sunburst where the bright middle is pink, darkening through deep pink to dark wood at the edge.',
 'black_burst': 'Pink in the middle fading through magenta to a black edge, with a black headstock.',
 'sunset': 'The top fades from deep magenta at the bottom through pink to cream at the neck.',
 'dipped': 'The bottom of the ukulele looks dipped in pink paint, fading up into the natural wood.',
 'hibiscus': 'Two pink hibiscus flowers with cream stamens on the wood top.',
 'palms': 'Palm trees and a low sun in black and cream against a pink sunset.',
 'waves': 'Pink and deep pink surf waves with cream crests across the lower half of the wood top.',
 'lei': 'A lei of pink and white flowers round the soundhole.',
 'heart': 'A big pink heart edged in cream round the soundhole.',
 'polka': 'Pink polka dots all over the wood top.',
 'gingham': 'Pink and white gingham like a picnic cloth, on the wood neck and sides.',
 'tapa': 'Polynesian tapa cloth: bands of black and wood triangles and pink stripes on a pale top, with a black edge.',
}
FAV = {'pink_top', 'cream_vintage', 'tuxedo', 'pink_guard', 'rose_burst', 'sunset', 'hibiscus', 'palms', 'waves', 'heart'}
INTRO = ('__COUNT__ ways to bring the Ukulele\'s pink <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the ukulele alongside its own natural wood. '
         'Designs follow how a ukulele is built and decorated: the flat top that faces you with its round soundhole and rosette, the binding round the edge, '
         'the bridge, the fretboard and the headstock, plus the island decals ukuleles are known for. The top fills most of the fight ball, so most designs are on it. '
         'Cream, white and black come in as a third tone.')
MIX = 'UK17 with the binding of UK6'
REFSUB = 'The Ukulele today, and the Bagpipes design you picked.'
TODAY = dict(title='Ukulele today', note='All natural wood with a dark fingerboard. Its pink only tints the glass of the ball.')
REF = dict(code='BP2', title='Bagpipes, Brighter tartan', note='Your pick for the Bagpipes: today\'s tartan woven in brighter greens.')
SEARCH = 'A review page of 24 colour designs for the Ukulele fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
