"""The Synth page: which designs, in what order, with what words."""
from sy1 import *
PREFIX = 'SY'; TITLE = 'Synth Colour Designs'; OUTDIR = S + '/sypage'
SWAY = [-26, -18, -9, 0, 9, 18, 26]; RB = 128
ORDER = [
 ('Plain and simple', [('cyan_cheeks', 'Cyan end cheeks'), ('cyan_panel', 'Cyan panel'), ('cyan_case', 'Cyan case'), ('cyan_knobs', 'Cyan knobs'),
                       ('cyan_sharps', 'Cyan sharps'), ('glow_steps', 'Glowing step buttons')]),
 ('With a third tone', [('reverse_keys', 'Reverse keys'), ('arctic', 'Arctic white'), ('wood_cyan', 'Wood cheeks'), ('silver', 'Brushed silver'),
                        ('stripes', 'Panel stripes'), ('ice_keys', 'Ice keys')]),
 ('Fades', [('panel_fade', 'Panel fade'), ('key_fade', 'Key fade'), ('underglow', 'Underglow'), ('halos', 'Backlit knobs')]),
 ('Patterns and decals', [('synthwave', 'Synthwave sunset'), ('waveform', 'Waveforms'), ('piano_roll', 'Piano roll'), ('chord', 'Lit chord'),
                          ('patch_cables', 'Patch cables'), ('tron', 'Neon outline'), ('spectrum', 'Spectrum bars'), ('halftone', 'Halftone')]),
]
NOTES = {
 'cyan_cheeks': 'The smallest change: the two end cheeks beside the keys go cyan.',
 'cyan_panel': 'The whole control panel is cyan, with today\'s black case and grey knobs.',
 'cyan_case': 'The case front, ends and cheeks are deep cyan under today\'s dark panel.',
 'cyan_knobs': 'Cyan knob caps and slider caps on today\'s black synth.',
 'cyan_sharps': 'The black keys turn deep cyan.',
 'glow_steps': 'The two rows of step buttons glow cyan, with a cyan read-out and screen.',
 'reverse_keys': 'Black naturals and white sharps like a vintage keyboard, with cyan end cheeks.',
 'arctic': 'A white case and panel with cyan knobs and end cheeks and silver trim.',
 'wood_cyan': 'Wooden end cheeks like a classic synth, a cyan panel and black knobs.',
 'silver': 'A brushed silver panel with cyan knobs and black end cheeks.',
 'stripes': 'Cyan and white stripes along the front and back edges of the black panel.',
 'ice_keys': 'Pale ice-cyan naturals, white cheeks and knob caps, and cyan sliders.',
 'panel_fade': 'The panel fades from bright cyan at the front to black at the back.',
 'key_fade': 'The white keys fade to cyan from left to right, with one white and one cyan cheek.',
 'underglow': 'A glowing cyan strip runs under the front and ends of the case, fading up into black.',
 'halos': 'A black panel with a glowing cyan ring round the base of every knob.',
 'synthwave': 'A synthwave sunset on the panel: a glowing grid running to the horizon and a striped white sun behind the knobs.',
 'waveform': 'A glowing cyan line across the panel: a sine wave, then a square wave, then a saw.',
 'piano_roll': 'The panel is a piano roll, with glowing cyan notes on dark lanes.',
 'chord': 'A C major chord lit up on the keys in glowing cyan, with a few step buttons lit too.',
 'patch_cables': 'Cyan and white patch cables loop across the panel between black plugs.',
 'tron': 'All black, with glowing cyan outlines round the panel, its sections and the case.',
 'spectrum': 'A glowing spectrum analyser: cyan bars with white peaks rise from the front of the panel.',
 'halftone': 'Cyan halftone dots on the panel, big at the front and shrinking toward the back.',
}
FAV = {'cyan_panel', 'glow_steps', 'reverse_keys', 'arctic', 'wood_cyan', 'panel_fade', 'synthwave', 'waveform', 'patch_cables', 'tron'}
INTRO = ('__COUNT__ ways to bring the Synth\'s cyan <span class="sw" title="its colour and dark shade"><i id="swc"></i><i id="swd"></i></span> onto the synth alongside its own black case and white keys. '
         'Designs follow how a synth is built and customised: the sloping control panel full of knobs, the keys, the wooden or plastic end cheeks, '
         'the step buttons and the case. The panel is the biggest surface and the keys read best in the fight ball. '
         'White, silver and wood come in as a third tone.')
MIX = 'SY17 with the cheeks of SY9'
REFSUB = 'The Synth today, and the Ukulele design you picked.'
TODAY = dict(title='Synth today', note='A black case with grey knobs, white and black keys, a few blue lights and a thin wooden rail at the back.')
REF = dict(code='UK18', title='Ukulele, Palm sunset', note='Your pick for the Ukulele: palm trees and a low sun in black against a pink sunset.')
SEARCH = 'A review page of 24 colour designs for the Synth fighter in a ball-fight game. Each card shows a pixel-art close-up, the fight ball and the versus-card size, with a pick button and a code. Dark page of image cards in four groups; also called a design picker or skin gallery.'
def base(): return job().build()

names = [s for _, items in ORDER for s, _ in items]
assert len(names) == len(set(names)), 'duplicate'
assert set(names) == set(D) - {'today'}, (set(names) ^ (set(D) - {'today'}))
assert set(names) == set(NOTES), (set(names) ^ set(NOTES))
assert FAV <= set(names)
