# OPHICLEIDE model: photo references

Photos downloaded from Wikimedia Commons on 2026-12-01 (960 px wide thumbnails; one is a crop, as noted) into
`photos/`. Each file page names its author and licence.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Basophicleide_BK-NM-11430-46.jpg` | https://commons.wikimedia.org/wiki/File:Basophicle%C3%AFde,_BK-NM-11430-46.jpg | Rijksmuseum, CC0 | A brass bass ophicleide in B-flat, full length, straight on to the key side: the wide tube on the left opening into the bell, the narrow tube on the right ending in a hooked top, the tight U-bow with nickel ferrules, the mouthpiece sticking out to the left behind the wide tube. Ten keys: the big one under the bell standing open over its chimney, the others shut, each a flat round cup on a lever with a pivot saddle and a spatula. The main reference for proportions and for where the keys sit. |
| `photos/Bass_Ophicleide_in_C_MET_DP249368.jpg` | https://commons.wikimedia.org/wiki/File:Bass_Ophicleide_in_C_MET_DP249368.jpg | The Metropolitan Museum of Art (Crosby Brown Collection), CC0 | A Belgian bass ophicleide in C, full length, from the key side: a strongly flared bell, the crook rising out of the narrow tube's socket, making one full round loop to the outside, passing behind the wide tube and coming out on the far side with an ivory cup mouthpiece; a brace between the tubes, a finger hook, a copper bow. The main reference for the crook and the view. |
| `photos/Bass_Ophicleide_in_C_MET_DP249364.jpg` | https://commons.wikimedia.org/wiki/File:Bass_Ophicleide_in_C_MET_DP249364.jpg | The Metropolitan Museum of Art (Crosby Brown Collection), CC0 | The same instrument from the other side: the whole crook unhidden (socket, loop, the tapered leadpipe, the mouthpiece pointing down and sideways to the player). The crook and mouthpiece reference. |
| `photos/Bass_Ophicleide_in_C_MET_DP261542.jpg` | https://commons.wikimedia.org/wiki/File:Bass_Ophicleide_in_C_MET_DP261542.jpg | The Metropolitan Museum of Art (Crosby Brown Collection), CC0 | The same instrument turned to a three-quarter side view: the two tubes one behind the other, the cups seen edge on and face on down both tubes, the loop seen from its side. The side-view reference. |
| `photos/Ophikleide_in_B_Berlin_1107249.jpg` | https://commons.wikimedia.org/wiki/File:Musikinstrumenten-Museum_Berlin_-_Ophikle%C3%AFde_in_B_-_1107249.jpg | Simon Schnepp (Musikinstrumenten-Museum Berlin), CC BY-SA 4.0 | A polished brass ophicleide in B-flat lying down, three-quarter view, without its crook: how far the cups stand off the tubes, the cups round the tubes' sides, the open tone hole under the bell, the bow's ferrules and guard knob, the gloss streak down the brass. |
| `photos/Oficleide_de_Guichard_y_Hermano_keys_crop.jpg` | https://commons.wikimedia.org/wiki/File:Oficleide_de_Guichard_y_Hermano.jpg | Sguastevi, CC BY-SA 4.0 | A crop (x 640 to 1300, y 700 to 1960 of the 1920 px wide version) of a Guichard y Hermano ophicleide, Madrid, 1827 to 1845: the close view of the key cups and levers. The top key standing open on its chimney, two shut cups with the lever riding across each as a ridge, the pivot saddles (two little posts and an axle), the long levers and their spatulas, a cup on the tube's side seen edge on. |

Also looked at, not stored: the Rijksmuseum's nine-key ophicleide with a very large looped crook and several keys
missing, so the bare tone holes show
(https://commons.wikimedia.org/wiki/File:Ophicle%C3%AFde,_NG-NM-10385-174-C.jpg, CC0), and the Met's Bartsch (Paris)
ophicleide with its keys on long rod axles (https://commons.wikimedia.org/wiki/File:Bass_Ophicleide_in_C_(%3F)_MET_DP249351.jpg,
CC0). Two others in the Commons category were set aside: the Met's dragon-headed one (a decorated bell, not the plain
instrument) and a wooden bass horn filed under the same name.

## What the photos show

- **Size and proportions.** About 1.1 m tall. One conical tube folded once, like a bassoon. The wide tube is about
  6 % of the height across at the bow and grows steadily to about 14 % at the throat of the bell; the bell's rim is
  19 % of the height across on the Rijksmuseum instrument and 25 % on the Met's, whose bell flares like a trumpet's.
  The narrow tube runs up beside it to between 66 % (Met) and 80 % (Rijksmuseum) of the height, so the bell stands
  well clear above it, and is about half as thick as the wide tube beside it.
- **The fold.** A tight U-bow at the bottom, the two tubes all but touching there and drawing a little apart
  towards the top; a ferrule where each tube meets the bow (nickel on the Rijksmuseum one, a copper bow on the Met's),
  a small guard knob under the bow. One or two short braces between the tubes.
- **The crook.** A thin tapered brass tube plugged into a socket on top of the narrow tube. On the Met instrument it
  makes one full round loop, about a tenth of the height across, on the outside of the narrow tube, then passes
  behind the wide tube and comes out on the other side, where the cup mouthpiece (ivory on the Met's, brass on the
  Rijksmuseum's) points back and sideways to the player. The Rijksmuseum's main instrument has only a hooked bend
  instead of a loop; its other one has a loop twice as big.
- **The keys.** Nine to eleven. Each is a flat, slightly domed round cup, 4 to 5 % of the height across on the wide
  tube and smaller on the narrow one, closing a tone hole that stands up from the tube on a short chimney. The lever
  rides across the cup as a ridge, pivots on a saddle (two posts and an axle) a little way along the tube and ends in
  a spatula for the finger. Most cups face the same way as each other, down the front of both tubes, with one or two
  round the side of each tube. All are shut except the largest, on the wide tube just below the bell, which stands
  open: its cup tilted up off the chimney, the dark hole showing under it.
- **Small parts.** A finger hook on the narrow tube, a ring or stud for a neck strap, a band where the bell section
  joins.
- **Colours.** From dull olive-brown tarnish (Met) through matt pale brass (Rijksmuseum) to polished gold (Berlin).
  The fighter's is tarnished brass rgb(120, 104, 0) with dark rgb(60, 50, 0).

## Model and previews

`studio/scripts/models/ophicleide_model.py` writes `studio/crates/bf-content/data/models/OPHICLEIDE.json` (1262
faces). It follows the Rijksmuseum instrument for the body and the keys and the Met's for the crook and the flared
bell. The wide tube stands on the model's -x side and the narrow tube and the crook's loop on its +x side; the keys
face the front (+z), with two more on the wide tube's outer (-x) side and one on the narrow tube's outer (+x) side;
the mouthpiece points out to -x and -z. The model is tipped 6 degrees towards the camera so the bell's dark mouth
shows.

Drawn larger than life on purpose, so they read at ball size (as BASSOON's tubes and crook are): both tubes about
twice as thick for their height, the key cups 2.3 times across on the wide tube and 2.8 times on the narrow one
(each with a dark pad ring round it, a step wider than the cup, so the pale discs stay separate against the brass),
the crook about three times as thick and its loop about twice as big, and the bell's rim 36 % of the height
across.

The colours are baked round the fighter's: the tubes rgb(120, 104, 0), rgb(60, 50, 0) in the fold between the tubes
and round the back, a lit streak rgb(168, 142, 34) to rgb(204, 170, 66) with gloss rgb(232, 192, 96) down the
front-left of each tube (it runs between the front keys and the side keys). Cup tops rgb(255, 238, 168), cup edges
nickel rgb(214, 216, 206), levers and spatulas pale brass, the mouthpiece rgb(242, 232, 198), pads rgb(34, 26, 18),
the open hole and the bell's throat near black.

Where the keys are, in the finished model's coordinates (the middle of each cup; the script prints these):

| Key | x | y | z |
| --- | --- | --- | --- |
| The open key, wide tube, just under the bell, front | -0.01 | +0.37 | +0.33 |
| Wide tube, front row, top | -0.14 | +0.04 | +0.19 |
| Wide tube, front row, middle | -0.14 | -0.30 | +0.14 |
| Wide tube, front row, bottom | -0.14 | -0.63 | +0.09 |
| Wide tube, outer side, upper | -0.28 | -0.08 | -0.01 |
| Wide tube, outer side, lower | -0.26 | -0.47 | -0.05 |
| Narrow tube, front row, top | +0.19 | -0.10 | +0.12 |
| Narrow tube, front row, middle | +0.16 | -0.36 | +0.09 |
| Narrow tube, front row, bottom | +0.13 | -0.61 | +0.07 |
| Narrow tube, outer side | +0.29 | -0.49 | -0.05 |

The middle of the bell's mouth is at (-0.08, +0.90, +0.09), the bottom of the bow at (+0.02, -0.94, -0.11), the
crook's socket at (+0.24, +0.32, +0.02), the loop's middle near (+0.39, +0.39, -0.03) and the mouthpiece's tip near
(-0.56, +0.39, -0.33). The model's box is x -0.59 to +0.59, y -0.94 to +0.94, z -0.41 to +0.41.

`render_r100_yaw30.png` is radius 100 px at x2, `render_r40_yaw30_x3.png` radius 40 px at x3, both drawn with the
series rasteriser (`series/instrument-history/piano_lowpoly.py`: `render_geo` + `outline`) through the sprite camera
of `projects/which_instrument_wins/sprites.py` (elevation 16 degrees), exactly as OCTOBASS's previews were (that
set-up reproduces OCTOBASS's committed previews pixel for pixel). `render_r100_yaw10.png` and
`render_r40_yaw10_x3.png` are the same at yaw 10.

**Best view: yaw 10** (suggested roster `view`: `[10, 18, 0]`). From yaw 0 to about 15 the two tubes stand side by
side over the bow, the loop is a full ring to the right of the narrow tube, the mouthpiece sticks out to the left and
the cups make two rows down the front. By yaw 30 the wide tube and the open key hide half the loop and most of the
narrow tube, though the side keys turn into view; past yaw 40 it reads as one fat tube.

Refinements after comparing with the photos:

1. The first pass was life-size across and its keys were a pale tangle at radius 40: levers, posts and spatulas were
   as bright as the cups. The levers were dimmed to mid brass, the two-post saddles became one small block with the
   axle's ends showing, and each cup got the dark pad ring, so the cups read as separate discs as they do on the
   Rijksmuseum photo.
2. The lowest keys hid the bow, so nothing said "folded": they were moved up clear of it, and the tubes were drawn
   apart towards the top as on the Met photos, which also keeps the narrow tube in sight at yaw 30.
3. The whole instrument was made a fifth stouter again and the cups bigger, since at radius 40 it was a thin stalk.
4. The open key's lever ran down the front into the next cup; the open key was moved round to the front (it was
   over the loop) with a short lever, and the key below it turned to lever upwards.
5. The tip towards the camera was cut from 10 degrees to 6 and the cups were given a low dome: tipped 10 degrees,
   the flat cup tops fell in the renderer's second-darkest band and looked duller than the tubes.
