# BASS TROMBONE model: photo references

Photos from Wikimedia Commons, in `photos/` (the copies Commons serves at most 1280 px wide, or the original where it
is smaller; the PNG one saved as JPEG to keep the repo small; fetched on the owner's PC on 2026-12-22). Each file
page names its author and licence. Every photo is of a B flat bass trombone with two valves; the fighter is a bass
trombone, so its tenor cousin TROMBONE (`data/models/TROMBONE.json`) is only the thing it must not look like.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Yamaha_YBL-822G_bass_trombone.jpg` | https://commons.wikimedia.org/wiki/File:Yamaha_Bass_trombone_YBL-822_G_horizontal.tif (1490 x 472; Commons' JPEG copy, 1280 px wide) | Yamaha Corporation, CC BY-SA 4.0 | A Yamaha YBL-822G, B flat with dependent rotary valves in F and D, whole, from the side its valve caps face, on white: the tuning slide's U at the back (left), the bell pipe along the top to the bell, the slide along the bottom to its bow (right), the mouthpiece on the slide's upper tube, the two valves with their loops inside the bend. The main reference: measured in its own pixels (below). |
| `photos/Yamaha_YBL-830_bass_trombone.jpg` | https://commons.wikimedia.org/wiki/File:Yamaha_Bass_trombone_YBL-830_horizontal.tif (1242 x 393; Commons' JPEG copy) | Yamaha Corporation, CC BY-SA 4.0 | A Yamaha YBL-830 (independent valves in F and G flat) from the same side: the two valves side by side in the neck pipe under two round white caps, the loops nested inside the bend. The check for the main photo's proportions and the reference for the two caps side by side. |
| `photos/Bach_50B2L_valve_section.jpg` | https://commons.wikimedia.org/wiki/File:Corporation-Bach-50BL-09.12.2021-9-scaled.jpg (1300 x 1920) | Daniel Alessi, www.swisstbone.com, CC BY 4.0 | A Bach 50B2L's valve section close up: two rotary valves, each under a big flat dark nickel cap with a bright ring and a boss in its middle; their loops in a U above them; the brace and the lever below. The reference for the caps (dark with a bright ring) and the loops. |
| `photos/Thein_Universal_valve_section.jpg` | https://commons.wikimedia.org/wiki/File:Thein-Universal-Basstrombone-08.03.2022-2.jpg (1208 x 1920) | Daniel Alessi, www.swisstbone.com, CC BY 4.0 | A Thein "Universal" bass trombone's valve section: two fat brass valve casings stacked in the neck pipe, the big loop swinging round inside the bend, nickel slide sleeves and the tuning slide's braces. The reference for how fat the casings are and how the loops fill the bend. |
| `photos/Rath_R9D_bass_trombone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7780_Rath_R9D_bass_trombone_(crop).jpg (6016 x 2083; Commons' copy, 1280 px wide) | Jonathanischoice (photo Debbie Rawson, WANZ), CC BY 4.0 | A Rath R9D, whole, from the side, with a red-gold (rose brass) bell, yellow-brass tubing and a nickel slide: the reference for the colours, the bell's rose brass against the yellow tubing. |
| `photos/WANZ_7794_Shires_bass_trombone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7794_Shires_bass_trombone.png (3545 x 5725; Commons' copy 1280 px wide, saved as JPEG) | Jonathanischoice (photo WANZ), CC BY 4.0 | A Shires bass trombone (9.5 inch bell) standing on its bell in a stand, seen at an angle: the bell's size against the slide, the slide's bow with its bumper, the hand brace and the mouthpiece. The reference for a three-quarter view. |

## What the photos show

Measured in the main photo (1280 x 405 px, the YBL-822G; x from the left, y from the top). L is the length from
the tuning bend's back (x 18) to the slide's bow (x 1250): 1232 px, about 1.18 m (the 9.5 inch bell is 250 px
across, about 0.96 mm a pixel). The photo is turned about 2.5 degrees (the slide runs down to the right); the
numbers are along the horn.

- **Bell section.** From the tuning bend's back (x 18) to the bell's rim (x about 715): 700 px, 0.57 L.
- **Tuning slide.** The U at the back: from the bell pipe (top, y about 134) round to the neck pipe (bottom, y
  about 298), 164 px tall (0.13 L), its curve about 80 px deep. A brace across its legs.
- **Bell pipe.** Along the top on the bell's axis (y about 145), about 26 px across at the bend, a near cylinder to
  x 480 (50 px across at x 500), then the flare: 74 px across at x 600, 98 at x 640, 155 at x 680.
- **Bell.** Its rim from y 20 to 269, 250 px across (0.20 L), at x 700 to 730.
- **Valves.** Two rotary valves in the neck pipe, inside the bend at x about 255 and 305, their round caps (about
  40 px across) facing the camera; their loops fill the space between the bell pipe, the bend and the neck pipe.
- **Mouthpiece.** Silver, on the slide's upper tube at x 360 to 400 (y about 220), pointing back.
- **Slide.** From the receiver (x 360) to the bow (x 1240): 880 px, 0.71 L, 1.26 times the bell section. Two tubes
  about 17 px across, their centres 73 px apart (y about 235 and 308); two braces between them at x about 430 and
  500; a bumper on the bow.
- **Colours.** The Yamahas are yellow brass all over with a nickel inner slide; the Rath has a rose-brass bell, yellow
  tubing and a nickel slide; the Bach's caps are dark nickel with a bright ring.

## Model and previews

`studio/scripts/models/bass_trombone_model.py` writes `studio/crates/bf-content/data/models/BASS TROMBONE.json`
(1057 faces, replacing the stand-in, which was TROMBONE's model). It is the Bass Trumpet's method and file format
(round tubes swept along paths, a bell of revolution with its inside, a rolled rim and a dark unshaded throat),
laid out in the main photo's pixels (x to the right, y down, z to the camera). The slide's plane is behind the bell
section's, as on the horn, far enough back (236 px) that the big bell's rim clears the slide's upper tube. Posed, then centred and scaled into a unit sphere, so the game uses it unchanged.

Changed on purpose, so it reads in a ball about 55 px across and is never taken for TROMBONE:

- **Fatness.** The bell section's tubing about 2.7 times life thickness, the slide's tubes about 3.5 times, the
  valves' casings and caps about 2 times; the bend 234 px tall (164 in life) and the slide's tubes 154 px apart (73),
  so the loops and the slide's U stay open.
- **Bell.** 1.7 times life across (424 px), with a bright rolled rim, so the bell is the biggest thing in the ball.
- **Slide.** Shortened, closed in first position: 583 px from the receiver to the bumper, about 0.77 of the bell section
  (1.26 in life), so the horn is not a needle.
- **Valves.** Two fat casings side by side in the neck pipe, each with a dark cap and a bright silver ring and boss
  facing the camera (the Bach's caps); their loops as two nested ovals filling the bend; a thumb lever below them.
- **Counterweight.** A fat nickel sleeve with brass end rings round the tuning slide's upper leg, by the bend
  (larger than any real one). The tuning slide's brace is left off: it would have to cross the loops.
- **Pose.** Three-quarter view: turned 30 degrees so the bell's mouth opens towards the camera, leaned 38 degrees so
  the bell and the slide point up to the right, the bend down to the left; centred on the smallest sphere round it
  (not its bounding box). It covers about 0.27 of the sprite's circle (TROMBONE 0.06; TUBA 0.32, EUPHONIUM 0.31,
  BASS TRUMPET 0.18).
- **Colours.** Rose brass for the bell (226, 142, 70), its inside darker (178, 102, 54) round the dark throat,
  yellow brass for the tubing (226, 170, 74), nickel silver for the slide and braces (206, 212, 214), dark caps
  (52, 48, 56). After posing, faces turned away from the renderer's light take a much darker shade of their colour
  (a dark stripe down each tube) and faces turned to it a lighter one; the bell's flare, which faces away from the
  light where the camera sees it, carries an unshaded gleam of lit rose brass instead (as TUBA's and BARITONE HORN's).
- **Left off.** The water key, the slide lock and the valves' linkage: stray lines at ball size.

`preview_400px.png` is the model in a 400 px ball, `preview_56px_x4.png` in 56 px balls (enlarged four times,
nearest pixel) at the roster view's yaw -16, 0 and 16, with TROMBONE drawn the same way below it. Both are drawn
with a port of the game's sprite renderer (bf-picture `sprite.rs`: its camera 16 degrees above, its light from the
upper right and front, seven bands, the ink outline; the sprite 0.8 of the ball's radius, as `sprite_k` gives it) on
a pale (216, 252, 240) disc. They are not the game's own frames.

Checks: no part passes through another except where they are joined (the script registers every part and stops
if two that are not joined come within 3 px; the tightest gap is 4 px, the thumb lever under the first valve);
every number is finite; every vertex is within 1.0 of the origin (the farthest is 1.0); the normals are unit
vectors pointing out of the solid.

Compared with the photos and with TROMBONE on 2026-12-22:

1. The first pass (turned 36 degrees, leaned 26, the slide 0.85 of the bell section) lay nearly flat in the ball:
   with the camera 16 degrees above, the parts turned towards it drop on the screen and undid most of the lean. At
   56 px it was a thin band across the middle with a dark brown bell.
2. Leaned 38 degrees and turned 30; the bend taller, the slide's tubes further apart and shorter, the bell bigger,
   the tubing fatter, and the model centred on its smallest sphere instead of its bounding box: from 0.22 to 0.30
   of the circle covered.
3. The bell's flare and inside were lightened and given the gleam, the slide's tubes made fatter, the counterweight
   made bigger and nickel so it shows against the brass loops. Now at 56 px it reads as a big trombone: a large
   rose-brass bell opening at the viewer, the slide's long grey U behind it going up to the right, the tangle of
   yellow loops with two dark valve caps at the back, filling the ball's middle; TROMBONE beside it is a thin
   diagonal line with a small gold bell.
4. The owner saw that the valve work went through the horn's own tubing. It did: the counterweight and the tuning
   slide's brace ran through both loops, the two loops ran through each other and into the bend, the knuckles stuck
   out of the casings and the bell's rim cut through the slide's upper tube. Now every part is registered and the
   build checks the gap between every two parts that are not joined. The loops were made smaller and put in two
   planes (F behind the casings' middle, D in front of the bend), the counterweight moved onto the tuning slide's
   upper leg as a sleeve, the brace left off, the knuckles run from inside the casings straight into their loops, the
   slide moved back to 236 px behind the bell section, and the neck pipe swings back to it from the valves. At 56 px it
   reads as before; it covers 0.27 of the sprite's circle (0.30 before), as the deeper horn is a little smaller in the
   sphere.
