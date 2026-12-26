# BASS RECORDER model: photo references

The BASS RECORDER is the wooden, flute-like recorder (a duct flute blown through a beak), not a tape machine; the
fighter's tape-recorder moves are a pun on its name, the model is the instrument.

Photos from Wikimedia Commons, in `photos/` (the copies Commons serves at most 1280 px wide; fetched on the owner's
PC on 2026-12-22). Each file page names its author and licence. Every photo is of a bass recorder in F or G; the
tenor, alto, soprano and sopranino beside the bass in `Different_Sizes_of_Recorders.jpg` were used only for the
shape of the beak (see below).

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Bass_recorder_in_F_Denner_Berlin_1106375.jpg` | https://commons.wikimedia.org/wiki/File:Musikinstrumenten-Museum_Berlin_-_Bassblockfl%C3%B6te_in_F_-_1106375.jpg (803 x 1385) | Irmgard Otto (Musikinstrumenten-Museum Berlin), CC BY-SA 4.0 | A baroque bass recorder in F by J. C. Denner, upright, straight from the front, on white: the head with its window, the turned bulge at the joint, six finger holes on the front, one key on the foot, the turned foot and bell. The main reference: the profile was measured from it in its own pixels. |
| `photos/Different_Sizes_of_Recorders.jpg` | https://commons.wikimedia.org/wiki/File:Different_Sizes_of_Recorders.JPG (848 x 2767) | Saskii (English Wikipedia), public domain | Bass, tenor, alto, soprano and sopranino side by side, from the front, with a ruler. The bass's window is a dark slot with a pale shield-shaped labium under it. **The tenor and alto are used only for the beak**: the round end of the head narrowing and cut away on the back, the shape every direct-blown recorder has. |
| `photos/Yamaha_Bass_Recorder_YRB-61.jpg` | https://commons.wikimedia.org/wiki/File:Yamaha_Bass_Recorder_YRB-61.tif (780 x 2050; Commons' JPEG copy, 500 px wide) | Yamaha Corporation, CC BY-SA 4.0 | A modern maple bass recorder from the front: the reference for the colour (warm pale-to-red wood), the black window over the pale labium, brass keys, the turned bulges and the bell. |
| `photos/Bass_recorder_in_G_Berlin_1106525.jpg` | https://commons.wikimedia.org/wiki/File:Musikinstrumenten-Museum_Berlin_-_Ba%C3%9Fblockfl%C3%B6te_in_G_-_1106525.jpg (524 x 974) | Irmgard Otto (Musikinstrumenten-Museum Berlin), CC BY-SA 4.0 | A bass recorder in G, a plain cylindrical head: the window as wide as about 0.35 of the head with the labium sloping down from it, a single key over the lowest hole at the foot, a belled foot. |
| `photos/Bass_recorder_flet_ubt.jpg` | https://commons.wikimedia.org/wiki/File:2006_01_02_flet_ubt.jpeg (1600 x 1200) | Tomasz Sienicki (tsca), CC BY 2.5 | A bass recorder taken apart, lying on a table: the brass keys close up (a round pad cup on a lever), the joints' tenons, and the bell's flare from the side. |
| `photos/Bass_Recorder_MET_Schell.jpg` | https://commons.wikimedia.org/wiki/File:Bass_Recorder_MET_midp2009.125.jpg (353 x 1163) | The Metropolitan Museum of Art, instrument by Johann Schell; CC0 | A German bass recorder upright from the front: turned rings at the joints, the finger holes in two groups of three, the key's fontanelle on the foot, the foot's bulge and bell. The check that the main photo's proportions are the type's. |

Most bass recorders in the photos are blown through a bent brass crook (the bocal) into a cap on top of the head.
That crook would read as a bassoon or a saxophone at ball size, so the model leaves it off and gives the head the
beak of a direct-blown recorder (bass recorders are also made that way); the beak's shape is from the smaller
recorders in `Different_Sizes_of_Recorders.jpg`.

## What the photos show

Measured in the main photo (803 x 1385 px, the Denner bass in F; its axis near x 390; py from the photo's top, r the
half-width):

- **Length.** From the top of the head (py 97) to the bell's rim (py 1355): 1258 px.
- **Head joint.** py 97 to the joint at py 462, 365 px (0.29 of the length). The cap on top is 47 px in radius; the
  head under it 37 to 40 px, the thickest of the three joints (length 17 times its width).
- **Window.** Its top at py 218, about 52 px tall and 26 px wide (0.35 of the head's width), the labium a pale
  ramp below it.
- **Joint.** A ring at py 462 (r 40), a turned bulge from py 470 to 585, widest (r 44) at py 545, a ring at py 578.
- **Middle joint.** py 590 to 1025, slimmer: r 28 at the top to 24 at the foot. Six finger holes on the front in two
  groups of three, at py 666, 715, 763 and 898, 950, 998, about 10 px across; the seventh, the lowest, is under the
  key.
- **Key.** One brass key on the front of the foot's bulge, its lever running up from py 1015 to the pad near py 1120.
- **Foot.** A bulge from py 1025 to 1140 (r 36), a ring, a neck (r 22) from py 1150, a bead (r 28) at py 1180 to
  1210, then the bell flaring from r 20 at py 1220 to r 48 at its rim, py 1335 to 1355.
- **Colour.** The museum photos are black and white; the colour is the Yamaha's and the coordinator's pale warm
  pearwood (about 226, 184, 128 lit), with creamy ivory rings (246, 236, 212).

## Model and previews

`studio/scripts/models/bass_recorder_model.py` writes `studio/crates/bf-content/data/models/BASS RECORDER.json`
(725 faces, replacing the temporary stand-in, which was the bassoon's model). The profile is the main photo's, in
its pixels, turned round the axis in 16 segments, in the stand-in's frame and format: built upright with the front
(window, holes) to the camera, turned 20 degrees to the viewer's right so the key and the roundness show, tipped
back 24 degrees so the front catches the light and leaned 14 degrees so the beak is up-right and the foot down-left (clear of
the glass's highlight, which would hide the window); centred on its
bounding box and scaled into a unit sphere, so the game uses it unchanged.

- **Head.** The thickest joint. At its top the beak: the round end narrows to the tip, and everything behind a plane
  that rises from the back of the head (at py 290) to just in front of the axis at the tip is cut away (43 faces of
  end grain), with the windway's dark slot on the cut behind the tip.
- **Window.** A black slot 0.6 of the head's width wide and 92 px tall, under it the pale labium sloping down to a
  point (a shield, as in the photos).
- **Rings.** Four creamy ivory rings proud of the wood: either side of the head-to-middle bulge, under the foot's
  bulge and at the bell's rim.
- **Middle joint.** Slimmer than the head, with six dark finger holes down the front in two groups of three.
- **Key.** The seventh hole under one round brass pad cup on the foot's bulge (with a raised middle), a short lever
  running up along the right of the front to a touch-piece by the sixth hole.
- **Foot.** The turned bulge, an ivory ring, the neck, a bead, the bell flaring to its ivory rim round the dark bore.
- **Shading.** A darker pearwood stripe (196, 150, 98) down the side away from the light.

Decals (the holes, the window, the labium, the key) are wrapped round the wood in strips so they follow its curve,
8 photo px proud of it (0.0127 of the unit sphere), so none lies in the plane of the wood under it.

Changed on purpose, so it reads at ball size and as this fighter:

- **Width.** Every radius is drawn 3.5 times life (`WIDE`): the recorder is about 4.5 times as long as its head is wide (17 in
  life). At 1.8 it was a needle in the fight.
- **Bocal.** Left off; the head has a direct-blown recorder's beak instead of the crook's cap.
- **Holes.** About 30 px in radius on the drawn recorder and spread a little further apart than in life, so the row reads.
- **Window.** 0.6 of the head's width (0.35 in life) and nearly as tall as wide, so it reads as a black mark.
- **Rings.** 36 px tall (about 12 in life).
- **Key.** One key only, its pad larger than life.
- **Colour.** The pearwood is drawn paler than the photos' lit wood, as the sprite's light darkens everything that does not face up.

`render_vs_card_x3.png` is the model as the game shows it on the VS card (`ballfight frame
studio/fights/dev/bass_recorder_vs_target_dummy.toml --frame 20 --up`, the ball cropped); `render_fight_x9.png` is its ball in a
fight, enlarged nine times. In the fight it wears a tape reel and a red lamp, which the look draws.

Checks: every number is finite; every vertex is within 1.0 of the origin (the farthest is 1.0); the normals point out of
the solid.

Compared with the photos on 2026-12-22:

1. The first pass drew the window as one flat quad across the curve of the head: its middle sank under the wood and
   only one corner showed, so the window looked like an eye. Decals are now cut into strips that follow the curve.
   The holes, about 10 px across as in life, did not show at 42 px.
2. The second pass made the holes 1.5 times life, the window taller, the beak narrower and cut further forward so
   its slope shows on the left of the silhouette. At 42 px the labium (a pale wood colour) and the key were lost.
3. The labium was made near-ivory and the key's pad larger, brighter and turned towards the camera; the radii went
   from 1.7 to 1.8 times life. Now at 400 px it reads as the photos' recorder: the beak, the black window with the
   pale labium under it, the ivory rings round the bulge at the joint, the row of six holes, the brass key and the
   belled foot. At 42 px it is a pale wooden stick leaning left with a dark window near its top, a dotted row of
   holes, a yellow fleck for the key and a flared foot.
4. In the game's own renderer that model was a thin brown needle whose window lay under the glass's highlight. The radii went
   to 3.5 times life, the window, rings and holes grew with them, the instrument was tipped back into the light and leaned the
   other way. Now the beak, the black window, the holes and the brass key read at fight size.
