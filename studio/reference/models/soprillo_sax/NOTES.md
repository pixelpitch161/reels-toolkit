# SOPRILLO SAX model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, or the original where it is smaller; the PNG one
saved as JPEG to keep the repo small; fetched on the owner's PC on 2026-12-09). Each file page names its author and
licence.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Eppelsheim_Soprillo_Saxophone_2000s_rotate.jpg` | https://commons.wikimedia.org/wiki/File:Eppelsheim_Soprillo_Saxophone_2000s_(rotate).jpg (original 430 x 800) | Museum of Making Music, CC BY-SA 3.0 | A gold-lacquer B flat soprillo by Benedikt Eppelsheim (about 2000), upright with the bell down, from the front, whole. The main reference: layout, keys, colours. |
| `photos/Soprillo_Saxophone.jpg` | https://commons.wikimedia.org/wiki/File:Soprillo_Saxophone.jpg (original 640 x 384) | SOhio142 at English Wikipedia, public domain | A silver-plated soprillo lying on a cloth, seen from above and the side, its mouthpiece under a metal cap. The reference for the straight tube, the key work along the side and the short sharp bell; not for the colour. |
| `photos/Eight_saxophone_sizes_smaller.jpg` | https://commons.wikimedia.org/wiki/File:Eight_saxophone_sizes_smaller.png | Jonathanischoice, CC BY 4.0 | Eight saxophones from soprillo to contrabass side by side; the far left one is an Eppelsheim soprillo, upright and dark-keyed. The reference for its size against the others. |
| `photos/Todd_White_with_his_collection.jpg` | https://commons.wikimedia.org/wiki/File:Todd_White_with_his_collection.jpg | TAWhite, CC BY-SA 3.0 | Todd "Big Horn" White with his collection; the B flat soprillo is in the front row beside the sopranino. It shows the soprillo next to the subcontrabass it fights in `big_top`. |

## What the photos show

L is the length from the mouthpiece tip to the bell rim (about 33 cm; 30 cm without the mouthpiece).

- **Layout.** One straight tube, no curve anywhere: a slim cone that widens evenly from the mouthpiece to just above
  the bell.
- **Mouthpiece.** Black ebonite, about a tenth of L and fatter than the tube under it, held by a gold ligature whose
  two screws stand out to one side. The top octave key sits on the mouthpiece itself, the soprillo's own oddity.
- **Pad cups.** One column of round cups down the front from about a quarter to three quarters of L, each about as
  wide as the tube; dark pads show in them from the front.
- **Palm keys.** Two round touches on long stalks at the top (about 22 to 30 % of L), well clear of the tube, on the
  same side as the ligature screws.
- **Side plate.** A big mirror-bright oval plate on that side at about the middle.
- **Other side.** Two round touches on stalks stick out the other way, about halfway and two thirds down.
- **Low keys.** Flat spatulas low down on the palm-key side, just above the bell; long rods on posts run down both
  sides.
- **Bell.** Short and sharp: it flares only in the last tenth of L, to a rolled rim about twice the tube's width.
- **Colours.** Gold lacquer all over (the museum horn; the lying one is silver plate), dark pads, black mouthpiece
  with a gold ligature.

## Model and previews

`studio/scripts/models/soprillo_sax_model.py` builds it in centimetres from round tubes swept along its axis, read
off the museum photo, and writes `crates/bf-content/data/models/SOPRILLO SAX.json` (632 faces). It is the soprano sax
script's method and file format. The horn is held 28 degrees off vertical like the soprano and the clarinet,
mouthpiece up and to the left, bell down and to the right, keys to the camera. The model's left and right are the
museum photo's as seen (palm keys, plate and spatulas on the right of the picture); the script's comment calls that
side "the player's right", which on a real horn is the player's left, but the drawing matches the photo.

Changed on purpose, so it reads at ball size and as this fighter:

- **Fatness.** The tube is drawn about four times fatter than life (`GIRTH = 4.0`, against the soprano's 1.6), so the
  smallest sax reads as a stubby horn inside a ball and not as a stick.
- **Keys.** The cups, palm-key touches and side touches grow with it (`KEYS = 2.2`), so they still stand clear of
  the fat tube. The pad column keeps eight cups, three of them with a pearl.
- **Mouthpiece.** Kept fat and black with a wide gold ligature band, so the black tip reads at the top end.
- **Left-side touches.** At about 60 and 69 % of L where the photo has them nearer 47 and 66 %; the pair and their
  side are right, and the shift does not show at ball size, so it was left.

`render_vs_card_x2.png` is the model as the game shows it, in its ball beside a fighter card, at x2. The white disc
on its top end is only the ball's glint, not part of the model.

Compared with the photos on 2026-12-09: the layout matches (straight gold tube, fat black mouthpiece with a gold
ligature and the octave key on it, one column of front pad cups, palm keys on stalks at the top, the side plate, the
low spatulas, a small flared bell), so the script was not changed.
