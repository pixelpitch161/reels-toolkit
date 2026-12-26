# ENGLISH HORN model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide JPEG copies, the WebP one saved as JPEG; fetched
2026-12-03). Each file page names its author and licence.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/English_Horn_-_white_background.jpg` | https://commons.wikimedia.org/wiki/File:English_Horn_-_white_background.jpg | Arent Hustvedt, CC BY-SA 4.0 | A modern cor anglais in black wood with silver Conservatoire keywork, whole, on white, lying diagonally with the keys to the camera: the crook bent back at the top, the turned knob, the ring keys and rods, the side spatulas, the pear bell with its metal rim. The main reference for proportions. |
| `photos/Cor_anglais_AM_1998.60.224-1.jpg` | https://commons.wikimedia.org/wiki/File:Cor_anglais_(AM_1998.60.224-1).jpg | Auckland Museum (maker: Gautrot-Marquet), CC BY 4.0 | A 19th-century rosewood cor anglais standing upright on a stand against blue, from the side, with its crook: the straight body, the knob at the top, the crook's bend, the bulb at the bottom with its rim ring. The reference for the upright outline. |
| `photos/Cor_anglais_detail.jpg` | https://commons.wikimedia.org/wiki/File:Cor_anglais_detail.webp | Auckland Museum (maker: Jacques Albert, Brussels, c. 1893 to 1918), CC BY 4.0 | The same make of instrument whole, three-quarter, on white: the long rods along the body, the levers, the bulb and the crook. |
| `photos/Cor_anglais_51371518892.jpg` | https://commons.wikimedia.org/wiki/File:Cor_anglais_(51371518892).jpg | Auckland Museum, CC BY 2.0 | Close view of the bell: the joint ring, the body narrowing into the round bulb (the "Liebesfuss") and the metal rim, narrower than the bulb. The reference for the bell. |
| `photos/Cor_anglais_51373011189.jpg` | https://commons.wikimedia.org/wiki/File:Cor_anglais_(51373011189).jpg | Auckland Museum, CC BY 2.0 | Close view of the keywork: rods on posts with ball ends, plate cups, open tone holes, a lever and the spatula touches. |
| `photos/Cor_anglais_detail_2.jpg` | https://commons.wikimedia.org/wiki/File:Cor_anglais_detail_2.jpg | Auckland Museum, CC BY 4.0 | Close view of the top: the turned knob with a ring at its foot, the octave key, and the bent metal crook (bocal) coming out of it. The reference for the crook. |
| `photos/Anches_hautbois_conservatoire_et_baroque.jpg` | https://commons.wikimedia.org/wiki/File:Anches_hautbois_conservatoire_et_baroque.jpg | Cdang, CC BY-SA 4.0 | Three oboe reeds by a ruler: the cane blades over thread wrapping (purple, blue, red), cork or brass below. No cor anglais reed photo under an allowed licence turned up; its reed is the same picture, a little wider, its thread over the end of the crook. The reference for the reed. |

Seen and not kept: https://commons.wikimedia.org/wiki/File:Englischhorn.jpg (a modern Marigaux, but only 287 px wide
and public domain), https://commons.wikimedia.org/wiki/File:Liebesfuss.jpg (a good close view of the bell, but public
domain, outside the licences asked for), https://commons.wikimedia.org/wiki/File:English_Horn_picture.jpg (the same
photo as the first, with shadows), the Met's Grenser horns (18th-century curved instruments).

## What the photos show

L is the length from the bell's rim to the reed's tip (about 81 cm on a modern instrument).

- **Layout.** A straight conical tube in three joints (the bell joint, the lower joint, the upper joint) with a turned
  knob at the top; the crook comes out of the knob, runs on straight for a little and bends back 35 to 45 degrees
  (towards the player); the reed sits on its end. The crook and reed take the top 0.09 to 0.10 L, the reed about
  0.03 L of it.
- **Body.** About 0.027 L across under the knob, growing to about 0.032 L at the bell joint (the keys make it look
  wider). Metal rings where the joints meet: one at about 0.17 L from the rim (bell joint), one near the middle,
  one under the knob. The knob is a little wider than the body under it (about 0.03 L).
- **Bell.** A pear: it starts to swell about 0.11 L from the rim, is widest (about 0.07 L across, twice the body)
  some 0.05 L from the rim, and closes in again to a rim about 0.048 L across, held by a metal ring.
- **Crook.** Thin metal tube (about 0.008 L across), its bend at about a third of its length.
- **Reed.** Two blades of pale cane, about 0.03 L long and a third of that wide at the tip, flat; below them a wrapping of
  coloured thread over the end of the tube, about as long as the blades.
- **Keys.** Conservatoire system: two long rods up the front of each joint on posts with ball ends; six open ring keys
  in two groups of three (one for each hand) with plate cups between and below; spatula touches standing out at the
  side for the little fingers (two on each joint, one side each); the octave lever up the side to the top; long levers
  from the lower joint down onto the bell joint to the low B and B flat keys; a thumb rest on the back.
- **Colours.** Black grenadilla with a soft sheen (the museum instruments are rosewood), silver keywork, a silver crook,
  tan cane with coloured thread.

## Model and previews

`studio/scripts/models/english_horn_model.py` builds it standing on its bell rim in units of L from round tubes swept
along its centre line, the keys facing the camera and the crook bending to the left, then leans the top 23 degrees to the
left (as OBOE's model lies, the reed up-left and the bell down-right) and tips the top 7 degrees away from the camera. It
is built for the roster view yaw of 0 (as OBOE's, view [0, 22, 0]). 1012 faces.

Changed on purpose, so it reads at ball size and as this fighter:

- **Colour** (Aedan's pick "K4 Mauve keywork"). The wood is rgb(36, 26, 32), with a barely lighter band rgb(44, 32, 40) and a
  faint lighter strip rgb(82, 62, 74) where the gloss sits; all the metal (keys, rods, posts, rings, the crook, the bell's rim)
  is pale mauve rgb(200, 168, 176) with a lighter mauve highlight strip and highlight dots on the plate cups, the posts'
  shaded side a darker mauve; the reed is cane rgb(210, 180, 120) with a lighter tip and its thread wrapping in the
  fighter's dusk mauve rgb(144, 80, 96), with a fine mauve wire over it. The model format has no main or lacquer colour of
  its own (only face colours), so dusk mauve appears on the thread only. Tone holes in the ring keys and the bell's bore
  are an unshaded near-black.
- **Tubes and bell.** About twice as thick as life: the body 0.06 L across at the bottom (0.049 at the top), the bulb
  0.133 L, the rim 0.085 L (the photos' proportions kept: the bulb is twice the body and half as wide again as the rim).
  At the photos' thickness the instrument was a hairline at radius 40.
- **Crook and reed.** The crook about three times as thick as life (it is what tells a cor anglais from an oboe at a
  glance), its bend 40 degrees; the reed about twice life size, the blades' flat side to the camera.
- **Keys.** Ring keys and cups about one and a half times life size, fewer of them than on the instrument (six rings,
  four plates, two low cups, four spatulas), so each stays its own dot.

`render_r100_yaw20.png` is radius 100 px at x2 and `render_r40_yaw20_x3.png` radius 40 px at x3, both drawn with the
series rasteriser (`series/instrument-history/piano_lowpoly.py`: `render_geo` + `outline`) through the sprite camera of
`projects/which_instrument_wins/sprites.py` (elevation 16 degrees), read only, exactly as BARITONE HORN's previews were
(that set-up reproduces BARITONE HORN's committed `render_r100_yaw20.png` pixel for pixel).

Corrections after comparing with the photos:

1. In the first pass the tubes had the photos' proportions at about 1.3 times life (the body 0.043 L across, the bulb
   0.095 L, the crook 0.014 L thick, the reed 0.04 L long). At radius 100 it matched the white-background photo, but at
   radius 40 the body was a two-pixel line, the bell a dark smudge and the reed did not show. Everything was fattened
   to about 1.6 times life, the joint rings and the bell's rim made taller so the mauve shows, the reed made larger.
2. Still too thin at radius 40, and the pear did not read against the dark background. The body, the bulb (made a
   little longer too, 0.13 L) and the knob were fattened again, to about twice life, the crook and the reed enlarged
   again, and the wood's gloss strip lightened so the bulb's round side shows. Now at radius 40 the bent crook with its
   pale reed reads at the top, the dotted line of mauve keys down the front, and the round bulb at the bottom.
3. The broad middle strip of the wood was then darkened again, because it turned the black body grey-mauve; only
   the narrow gloss strip stays lighter.
