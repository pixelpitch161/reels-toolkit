"""The Timpani page: which designs, in what order, with what words."""
from ti2 import *
PREFIX = 'TI'; TITLE = 'Timpani Colour Designs'; OUTDIR = S + '/tipage'
SWAY = [-12, -8, -4, 0, 4, 8, 12]; RB = 118
ORDER = [
 ('Copper and steel', [('polished', 'Polished copper'), ('steel_fittings', 'Steel fittings'), ('steel_frame', 'Steel frame'), ('copper_frame', 'Copper frame'),
                       ('silver_kettle', 'Silver kettle'), ('gunmetal', 'Gunmetal'), ('two_tone', 'Two tone'), ('collar_band', 'Collar band'), ('dipped', 'Dipped')]),
 ('Fades', [('rising', 'Rising'), ('tempered', 'Tempered steel'), ('on_the_boil', 'On the boil'), ('storm', 'Storm')]),
 ('Shapes on the kettle', [('gores', 'Gores'), ('rings', 'Rings'), ('melon', 'Pinstripes'), ('chequer', 'Chequered band'), ('studs', 'Studded band'), ('enamelware', 'Enamelware')]),
 ('The head', [('steel_head', 'Steel head'), ('target', 'Target'), ('swirl_head', 'Swirl'), ('star_head', 'Star'), ('black_head', 'Black head'), ('moon_head', 'Moon'), ('eclipse', 'Eclipse')]),
 ('With black', [('black_tie', 'Black tie'), ('noir', 'Noir'), ('thunder', 'Thunder')]),
]
NOTES = {
 'polished': 'The copper kettle as polished copper should look, hammered facets and all, with every fitting in the fighter\'s steel blue: hoop, rods, legs, base and pedal.',
 'steel_fittings': 'The kettle stays the copper it is today. Hoop, rods, legs, base and pedal are steel blue.',
 'steel_frame': 'A polished copper kettle on a steel-blue frame of legs, base, post and pedal, with a black hoop and black rods.',
 'copper_frame': 'The reverse: a steel-blue kettle on a copper frame of legs, base and pedal.',
 'silver_kettle': 'A kettle in the fighter\'s pale steel, with a copper hoop and copper rods.',
 'gunmetal': 'A gunmetal kettle with a copper hoop, copper rods and a copper collar.',
 'two_tone': 'Split at the kettle\'s widest point: steel blue above, polished copper below.',
 'collar_band': 'A broad steel-blue band under the collar, edged with a black line, on polished copper.',
 'dipped': 'Dipped from below: the bottom of the kettle in steel-blue enamel with a straight line across it, copper above.',
 'rising': 'Copper at the collar, cooling down the kettle through steel blue to deep navy at the bottom.',
 'tempered': 'Heated steel turns colours as it is tempered. Blue at the bottom through purple and straw to copper at the collar.',
 'on_the_boil': 'A steel kettle on the boil. The bottom glows white-hot through orange and copper, cooling to steel blue below the collar.',
 'storm': 'Timpani are the orchestra\'s thunder. A black kettle lightens to steel blue at the collar under a glowing head.',
 'gores': 'Eight panels from the collar to the bottom, like the gores of a globe, steel blue and copper in turn.',
 'rings': 'Three steel-blue rings round the kettle, wider toward the collar, on polished copper.',
 'melon': 'Twelve steel-blue pinstripes run down the kettle and meet underneath, on polished copper.',
 'chequer': 'A band of black and steel-blue chequers under the collar, polished copper below.',
 'studs': 'A black band under the collar set with a row of steel studs, on polished copper.',
 'enamelware': 'An enamel kettle like a camping pot: steel-blue enamel, a white collar and a black rim.',
 'steel_head': 'A synthetic head in steel blue with a white ring near its edge. The kettle stays copper.',
 'target': 'The head as a target of steel-blue and white rings.',
 'swirl_head': 'A steel-blue and white spiral on the head, over a polished copper kettle. A cousin of your Sousaphone pick.',
 'star_head': 'A five-pointed steel-blue star on a white head, with a steel hoop and a polished copper kettle.',
 'black_head': 'A black head with a steel-blue ring, a steel hoop and a polished copper kettle.',
 'moon_head': 'Night: a navy kettle under a pale moon of a head with soft steel craters.',
 'eclipse': 'A navy head ringed by a glowing white and steel corona, over a black kettle with a copper collar.',
 'black_tie': 'A black kettle with its copper collar, chrome fittings, and steel-blue legs, base and pedal.',
 'noir': 'All black but for the fighter\'s steel: the hoop, the rods and one pinstripe under the collar.',
 'thunder': 'A bolt of steel blue with a white-hot core strikes down the front of a black kettle.',
}
FAV = {'polished', 'tempered', 'on_the_boil', 'storm', 'gores', 'enamelware', 'swirl_head', 'eclipse', 'thunder'}
INTRO = ('__COUNT__ ways to bring the Timpani\'s steel <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the instrument alongside its natural copper. '
         'Designs follow how it is built: the hammered copper kettle that faces you, the collar and the hoop round the top, the eight tension rods, the head seen edge-on from above, and the legs, base and pedal. '
         'Its pale steel is close to the chrome fittings, so it is drawn as a deeper steel-blue enamel, and the copper is drawn polished, with black and white for contrast. In the fight ball the kettle shows most.')
MIX = 'TI1 with the head of TI22'
REFSUB = 'The Timpani today, and the French Horn design you picked.'
TODAY = dict(title='Timpani today', note='A copper kettle with a calfskin head and chrome fittings. Its steel only tints the glass of the ball.')
REF = dict(code='H18', title='French Horn, Ember', note='Your pick for the French Horn: a black bell, white-hot at the throat and cooling through copper to dark rust at the rim.')
SEARCH = 'A review page of 29 colour designs for the Timpani fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in five groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D), (set(names) ^ set(D))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
