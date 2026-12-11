# SUB-CONTRABASS SAX model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, the PNG one saved as JPEG to keep the repo small;
fetched on the owner's PC on 2026-12-09). Each file page names its author and licence.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Full-size_Subcontrabass_Saxophone_crop.jpg` | https://commons.wikimedia.org/wiki/File:Full-size_Subcontrabass_Saxophone_(crop).jpg (cropped from https://commons.wikimedia.org/wiki/File:Full-size_Subcontrabass_Saxophone.jpg) | TAWhite, CC BY-SA 3.0 | Todd "Big Horn" White playing his full-size B flat subcontrabass saxophone by Benedikt Eppelsheim, 9 October 2012, seen from the player's right, whole, on its tripod stand. The main reference: outline, proportions, the top bow, the forward bell, the crook and the stand. |
| `photos/Todd_White_with_his_collection.jpg` | https://commons.wikimedia.org/wiki/File:Todd_White_with_his_collection.jpg | TAWhite, CC BY-SA 3.0 (2014) | The same instrument from the front, far left of the back row, beside the smaller saxophones: one tall fat column, the round bell mouth near the top facing the viewer, the top bow showing above it. The reference for the front and for its size against the others. |
| `photos/Subcontrabass_saxophone_MIM_Brussels_crop.jpg` | https://commons.wikimedia.org/wiki/File:Subcontrabass_saxophone_at_the_Musical_Instrument_Museum,_Brussels_(crop).png | Chad K, CC BY 2.0 (2014) | The compact-wrap subcontrabass by J'Élle Stainer (about 2010) in gold lacquer. Used only for the giant pad cups, the huge bell and the gold lacquer, not for the layout: it is folded low and wide, and this fighter is the tall one. |

## What the photos show

H is the height from the top of the top bow to the underside of the bottom bow (about 2.25 m; the instrument
stands well over its player's head).

- **Layout.** A tower, not a J. Two tubes rise side by side from a small bottom bow: the slimmer body tube on the
  player's side, which runs dead straight to the very top, and the fatter bell tube in front, which stops a little
  short of the top and turns forward. The whole is about 0.4 H from mouthpiece tip to bell rim.
- **Top bow.** The body tube ends at the very top in a tight rounded bow, seen nearly end-on from the side: it
  turns over front to back into a slim tube that comes back down beside the body.
- **Crook and neck.** That slim tube runs down to a small U-bend at about hand height (40 to 45 % of the height);
  from it the long crook climbs diagonally across the front of the body to a sharp bend of about 100 degrees, and
  the neck runs out from there almost level to the player. The mouthpiece is at about 69 % of the height.
- **Bell.** The bell tube leans forward near the top and ends in a wide rolled-rim bell that opens forward (away
  from the player) and a little up, like a periscope or a ship's ventilator. Its centre is at 80 to 85 % of the
  height (89 % in the main photo, taken from low down); the top bow shows above its top edge.
- **Bottom.** A small bow joins the two tubes and sits in a black tripod stand whose legs splay wide on rubber
  feet; a black column of the stand runs up behind the instrument with a strap round it. Nobody holds this one.
- **Pads.** Big round domed brass cups, about as wide as the tube they sit on, low on both tubes and up the bell
  tube; smaller ones high on the body.
- **Other fittings.** Long rods on posts up the body, pearl touch pieces at hand height, a ring at each joint,
  engraving on the bell tube.
- **Colours.** Gold lacquer all over; black ebonite mouthpiece with two gold ligature bands and a cork; black stand.

## Model and previews

`studio/scripts/models/sub_contrabass_sax_model.py` builds it in units of H from round tubes swept along centre
lines read off the main side photo, seen from the player's right as it is (mouthpiece left, bell right). It is the
bass sax script's method and file format. The whole instrument leans 5 degrees so that it fills the ball: the model
is 1.96 of the ball's 2.0 tall.

Changed on purpose, so it reads at ball size and as this fighter:

- **Colour.** The lacquer is the fighter's black rgb(34, 32, 40) (provisional), with two lighter strips where the
  gloss sits, rgb(70, 68, 84) and rgb(120, 118, 140). Brass for the rings, rods, cup caps, ligature and the rolled
  rim, a gold wash inside the bell down to a dark bore, and a dark steel grey stand with black rubber feet. Every
  colour is a named constant at the top of the script.
- **Width.** 0.61 of the height from mouthpiece tip to bell rim, against about 0.4 in the photos: the level neck
  and the forward bell are what tell this outline from the bass sax, so they are kept long enough to see.
- **Tubes and bell.** About 30 % fatter than the photos; the rim is 0.29 H across.
- **Pads.** Eight cups: three giant ones up the bell tube, one on the front of the bottom bow, one low on the body
  and three above the crook's bend, each about one and a half times life size. They are drawn closed: a domed
  brass cap with a boss, and the pale edge of the leather pad showing all round it. The leather edge and the
  pearls are unshaded (`emit`), so they stay pale whichever way the ball turns.
- **Pearls.** Six, in two groups of three, about one and a half times life size.
- **Rings.** One at every joint, two extra round the body and a double one round the bell tube, so the black
  tubes still show their form.
- **Stand.** A short tripod with its legs pulled in (0.27 H across the feet in place of the photo's wide splay),
  so the stand does not cost the instrument any height in the ball. The column stands behind and barely shows.
- **Engraving.** Left out.

`render_r100_yaw0.png`, `render_r100_yaw-12.png` and `render_r100_yaw20.png` are radius 100 px at x2;
`render_r22_yaw0_x4.png` (the size of the ball in a video) is radius 22 px at x4 on the usual dark ground and
`render_r22_yaw0_x4_light.png` the same on a pale ground. A negative yaw turns the bell to the camera. They were
drawn with a standalone copy of the series rasteriser (`series/instrument-history/piano_lowpoly.py`: `render_geo` +
`outline`) and the sprite camera of `projects/which_instrument_wins/sprites.py` (elevation 16 degrees), both read
only; the copy drew the BASS SAX model the same as that model's own `render_r100_yaw0.png`. The copy is not in
the repo.

Corrections after comparing the first render with the photos: it was 0.72 of its height wide and only 1.74 of the
ball's 2.0 tall, so it read as a squat bundle and not as a tower. The neck's level run and the mouthpiece were
shortened, the bell's reach forward cut by a third (the rim kept wide), the stand's feet pulled in and its floor
raised, and the 5 degree lean added; it now stands 1.96 tall.

To watch for: the black lacquer nearly disappears on a dark ground at ball size (only the brass, the leather
edges and the gloss strip show), and reads clearly on a pale one. If the fight's ground or the ball behind it is
dark, lighten `BLACK_MID` and `BLACK_HI` or give the ball a paler colour.
