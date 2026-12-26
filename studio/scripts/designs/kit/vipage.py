"""The Viola page: which designs, in what order, with what words."""
from vi1 import *
PREFIX = 'VA'; TITLE = 'Viola Colour Designs'; OUTDIR = S + '/vipage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('teal_scroll', 'Teal scroll'), ('teal_top', 'Teal top'), ('teal_ribs', 'Teal sides'), ('teal_board', 'Teal fingerboard'),
                       ('teal_purfling', 'Teal purfling'), ('teal_fittings', 'Teal fittings')]),
 ('With a third tone', [('night', 'Night glow'), ('porcelain', 'Porcelain'), ('peacock_gold', 'Peacock and gold'), ('half_half', 'Half and half'),
                        ('ivory_fittings', 'Ivory fittings'), ('cream_bound', 'Cream binding')]),
 ('Fades', [('teal_burst', 'Teal burst'), ('lagoon', 'Lagoon'), ('diagonal', 'Diagonal fade'), ('glow_fholes', 'Glowing f-holes')]),
 ('Patterns and decals', [('alto_clef', 'Alto clef'), ('waves', 'Waves'), ('harlequin', 'Harlequin'), ('vines', 'Vines'),
                          ('peacock_eye', 'Peacock feather'), ('stripes', 'Diagonal stripes'), ('circuit', 'Circuit board'), ('stained_glass', 'Stained glass')]),
]
NOTES = {
 'teal_scroll': 'The smallest change: the scroll and pegbox are painted teal, the rest stays varnished wood.',
 'teal_top': 'The whole front of the viola is teal, with wood sides, scroll and fittings.',
 'teal_ribs': 'Teal sides with a pale teal edge and a thin teal rim on the top, so the wood looks framed.',
 'teal_board': 'A deep teal fingerboard instead of black ebony.',
 'teal_purfling': 'A thin teal line just inside the edge of the top, where the purfling runs.',
 'teal_fittings': 'A teal chinrest and tailpiece with teal peg ends.',
 'night': 'A black viola with a teal edge and f-holes that glow pale teal, like a lit-up electric viola.',
 'porcelain': 'A white top and sides with a teal edge and teal f-holes, black fingerboard, chinrest and tailpiece.',
 'peacock_gold': 'Teal all over, deepening at the edge, with a gold purfling line, gold fine tuners and gold peg ends.',
 'half_half': 'Split down the middle: teal on one side, black on the other, with a cream seam.',
 'ivory_fittings': 'A teal top with an ivory chinrest, tailpiece and pegs.',
 'cream_bound': 'Cream binding round the edge with a teal line inside it, teal sides and a teal scroll.',
 'teal_burst': 'A sunburst in reverse: warm wood in the middle fading to teal at the edges.',
 'lagoon': 'Glowing pale teal in the middle fading through deep teal to black at the edge.',
 'diagonal': 'Teal sweeps in from the lower corner and fades into the wood.',
 'glow_fholes': 'The f-holes glow pale teal and light up the wood round them.',
 'alto_clef': 'A teal alto clef, the viola\'s own clef, on the lower bout.',
 'waves': 'Teal waves with white foam fill the lower body.',
 'harlequin': 'Teal and black harlequin diamonds with cream lines between them.',
 'vines': 'A teal vine with pale leaves climbs round the edge of the top.',
 'peacock_eye': 'A peacock feather eye in teal, gold and blue on the lower bout, with a gold quill.',
 'stripes': 'Bold teal and black stripes slant across the wood.',
 'circuit': 'Glowing teal circuit tracks on a black top, like a digital viola.',
 'stained_glass': 'Stained glass panes of teal, pale teal and amber held in black lead lines.',
}
FAV = {'teal_top', 'night', 'porcelain', 'peacock_gold', 'teal_burst', 'lagoon', 'alto_clef', 'waves', 'harlequin', 'stained_glass'}
INTRO = ('__COUNT__ ways to bring the Viola\'s teal <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto its red-brown varnished wood. '
         'Designs follow the real viola: the arched top with its f-holes, the edge where the purfling and binding run, the sides, the scroll, '
         'the fingerboard and the black chinrest, tailpiece and pegs. The top is the biggest shape in the fight ball, so most designs are on it. '
         'Black, white, cream, ivory and gold come in as a third tone.')
MIX = 'VA14 with the gold purfling of VA9'
REFSUB = 'The Viola today, and the Contrabass design you picked.'
TODAY = dict(title='Viola today', note='A plain red-brown varnished viola with black fittings. Its teal only tints the glass of the ball.')
REF = dict(code='CB11', title='Contrabass, Royal gold', note='Your pick for the Contrabass: deep blue with a gold edge, gold f-hole lines and gold tuner plates.')
SEARCH = 'A review page of 24 colour designs for the Viola fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
