"""The Harp page: which designs, in what order, with what words."""
from hp1 import *
PREFIX = 'HP'; TITLE = 'Harp Colour Designs'; OUTDIR = S + '/hppage'
SWAY = [-18, -12, -6, 0, 6, 12, 18]; RB = 128
ORDER = [
 ('Plain and simple', [('cream_box', 'Cream soundbox'), ('cream_neck', 'Cream neck'), ('cream_column', 'Cream column'), ('concert_ivory', 'Concert ivory'),
                       ('strung', 'Strung'), ('maple', 'Maple'), ('centre_strip', 'Centre strip'), ('walnut', 'Walnut')]),
 ('With a third tone', [('ebony', 'Ebony'), ('black_cream', 'Black and cream'), ('silver', 'Silver'), ('tuxedo', 'Tuxedo'), ('real_strings', 'Coloured strings'),
                        ('gilded', 'Gilded'), ('neon', 'Neon')]),
 ('Fades', [('sunrise', 'Sunrise'), ('dusk', 'Dusk'), ('gilded_strings', 'Gold to cream strings'), ('pillar', 'Pillar of light')]),
 ('Patterns and decals', [('vine', 'Vine'), ('harlequin', 'Harlequin'), ('chevrons', 'Chevrons'), ('starry', 'Starry night'), ('feathers', 'Feathers'),
                          ('twisted', 'Twisted column'), ('banded', 'Banded')]),
]
NOTES = {
 'cream_box': 'The smallest change with the biggest effect: the soundbox, the big slanted body, is cream. Real soundboards are pale spruce.',
 'cream_neck': 'The curved neck along the top and the base are cream. The soundbox stays wood.',
 'cream_column': 'The tall column, its capital and base, and the pedals are cream instead of gold.',
 'concert_ivory': 'A white-and-gold concert harp: every wooden part in ivory, with the gold column.',
 'strung': 'The model has no strings today. Here it gets twelve cream strings from the neck down to the soundbox. Otherwise as it is.',
 'maple': 'A pale maple harp: maple neck, base and soundbox edges, with a cream soundboard down the middle.',
 'centre_strip': 'Real harps have a strip down the soundboard where the strings are fixed. Here a wooden strip with gold eyelets runs down a cream soundboard.',
 'walnut': 'Dark walnut neck, base and soundbox edges, with a cream soundboard.',
 'ebony': 'A black harp with the gold column and cream strings.',
 'black_cream': 'A black harp with a cream column, cream pedals and a thin cream line down the soundbox.',
 'silver': 'Silver instead of gold for the column and pedals, on a cream harp.',
 'tuxedo': 'A white soundbox with a black neck, black base and black column, and cream strings.',
 'real_strings': 'Harpists find their place by colour: every C string is red and every F string black. Here the harp is strung that way, the rest in cream.',
 'gilded': 'Concert harps are often covered in gold leaf. Here the whole frame is gold, with cream strings.',
 'neon': 'A black harp with a glowing cream column and pedals and cream strings.',
 'sunrise': 'The soundbox fades from wood at the base to ivory at the top.',
 'dusk': 'The soundbox fades from black at the base through walnut and maple to ivory at the top, under an ivory neck.',
 'gilded_strings': 'A cream harp whose strings fade from gold for the long bass strings to white for the short treble ones.',
 'pillar': 'The column glows cream-white in the middle and turns back to gold at the top and bottom, like a pillar of light.',
 'vine': 'A gold vine with leaves winds up a cream soundboard, the way old harps were painted.',
 'harlequin': 'Diamonds of cream and wood up the soundbox.',
 'chevrons': 'Cream and black chevrons point up the soundbox, with a black neck and base.',
 'starry': 'A navy soundbox scattered with cream and white stars, under a cream neck.',
 'feathers': 'The soundbox covered in cream feathers edged with gold, after the angel wings of the Harp\'s shield.',
 'twisted': 'The column twisted with a cream and gold spiral from base to capital.',
 'banded': 'Walnut bands across a cream soundbox, with a walnut neck.',
}
FAV = {'cream_box', 'concert_ivory', 'strung', 'ebony', 'real_strings', 'gilded', 'dusk', 'vine', 'chevrons', 'starry'}
INTRO = ('__COUNT__ ways to bring the Harp\'s cream <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural wood and gold. '
         'Designs follow how it is built: the tall gold column, the curved neck along the top, the slanted soundbox that faces you, and the base with its seven pedals. '
         'The soundbox is the biggest surface and shows in the fight ball, so most designs are on it. The model has no strings today, so some designs add them. '
         'Cream is close to the pale wood and the ball glass, so black, walnut, navy and gold carry the contrast.')
MIX = 'HP14 with the strings of HP13'
REFSUB = 'The Harp today, and the Trombone design you picked.'
TODAY = dict(title='Harp today', note='A wooden harp with a gold column and pedals and no strings. Its cream only tints the glass of the ball.')
REF = dict(code='TB15', title='Trombone, Rose brass', note='Your pick for the Trombone: a rose-brass bell and a mint slide on a brass trombone.')
SEARCH = 'A review page of 26 colour designs for the Harp fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
