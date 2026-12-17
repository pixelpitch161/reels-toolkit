"""The Bagpipes page: which designs, in what order, with what words."""
from bp1 import *
PREFIX = 'BP'; TITLE = 'Bagpipes Colour Designs'; OUTDIR = S + '/bppage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('green_cover', 'Green cover'), ('bright_watch', 'Brighter tartan'), ('green_drones', 'Green drones'), ('green_mounts', 'Green mounts'),
                       ('buffalo', 'Buffalo check')]),
 ('Tartans', [('clan_green', 'Clan green'), ('dress', 'Dress tartan'), ('hunting', 'Hunting tartan'), ('granite', 'Granite tartan')]),
 ('With a third tone', [('ivory_mounts', 'Ivory mounts'), ('gilded', 'Gold mounts'), ('leather', 'Black leather'), ('white_cover', 'White cover'), ('neon', 'Neon')]),
 ('Fades', [('dusk', 'Navy to green'), ('drone_fade', 'Drone fade'), ('lit_drones', 'Sounding drones')]),
 ('Patterns and decals', [('argyle', 'Argyle'), ('knotwork', 'Celtic knot'), ('thistle', 'Thistle'), ('saltire', 'Saltire'), ('hose_stripes', 'Hose stripes'),
                          ('houndstooth', 'Houndstooth')]),
]
NOTES = {
 'green_cover': 'The bag cover is plain green, like a velvet cover. The drones stay black with silver mounts.',
 'bright_watch': 'Today\'s dark navy and green tartan with its green turned up to the fighter\'s bright green.',
 'green_drones': 'The three drones, chanter and blowpipe in green-stained wood, with silver mounts and today\'s tartan bag.',
 'green_mounts': 'Today\'s pipes with the silver mounts and the chanter sole in green.',
 'buffalo': 'A big green and black check on the bag.',
 'clan_green': 'A green tartan with black and navy bands and a thin white line.',
 'dress': 'A dress tartan: white ground with green and black bands, as pipers wear for formal occasions.',
 'hunting': 'A hunting tartan: dark green and brown with black and a thin bright green line.',
 'granite': 'A grey and black tartan with a green stripe and a white line.',
 'ivory_mounts': 'A green cover with ivory piping, and ivory mounts and tassels, like old pipes with real ivory fittings.',
 'gilded': 'A dark green cover with gold piping, gold mounts and gold tassels.',
 'leather': 'A black leather bag with green piping round the middle and green tassels.',
 'white_cover': 'A white cover with a green and black tartan hem along the bottom.',
 'neon': 'A black bag with a glowing green grid, glowing green mounts and drone tops.',
 'dusk': 'The cover fades from navy at the bottom to green at the top.',
 'drone_fade': 'The drones fade from black at the stocks to green at the tops. The bag stays tartan.',
 'lit_drones': 'The drones glow green toward the tops as if they were sounding, over a dark navy bag.',
 'argyle': 'Green and navy argyle diamonds with white lines, the knitwear pattern.',
 'knotwork': 'A Celtic knot band round the bag: two green cords weaving over and under each other on navy.',
 'thistle': 'A thistle, the emblem of Scotland, on the front of a navy bag: green head and leaves with a white crown.',
 'saltire': 'A green bag with a white diagonal cross, after the Scottish flag.',
 'hose_stripes': 'Green, black and white bands like a piper\'s kilt hose.',
 'houndstooth': 'Green and black houndstooth.',
}
FAV = {'bright_watch', 'clan_green', 'dress', 'gilded', 'neon', 'lit_drones', 'knotwork', 'thistle', 'saltire', 'argyle'}
INTRO = ('__COUNT__ ways to bring the Bagpipes\' green <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the pipes alongside their own look: '
         'a dark navy and green tartan bag, black wood drones and silver mounts. Designs follow how a set of pipes is dressed: the bag cover (tartans, piping, decals), '
         'the three drones, chanter and blowpipe, and the mounts and tassels. The bag is the biggest shape in the fight ball, so most designs are on it.')
MIX = 'BP6 with the drones of BP17'
REFSUB = 'The Bagpipes today, and the Electric Guitar design you picked.'
TODAY = dict(title='Bagpipes today', note='A dark navy and green tartan bag with black drones and silver mounts.')
REF = dict(code='EG12', title='Electric Guitar, Racing stripes', note='Your pick for the Electric Guitar: a green body with two yellow racing stripes edged in black.')
SEARCH = 'A review page of 23 colour designs for the Bagpipes fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in five groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
