# BASS SAX model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, the PNG ones saved as JPEG to keep the repo small;
fetched 2026-12-01). Each file page names its author and licence.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Bass_saxophone_MET.jpg` | https://commons.wikimedia.org/wiki/File:Bass_saxophone_MET.jpg | Metropolitan Museum of Art (maker: Elkhart Band Instrument Co.), CC0 | A vintage American B flat bass saxophone in satin silver with a gold wash inside the bell, hanging upright against dark grey, seen from the player's right. The cleanest outline: the main reference for proportions. |
| `photos/WANZ_Instrument_2024-09_IMG_7848_bass_saxophone_edit.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7848_bass_saxophone_(edit).png | Debbie Rawson for Wikimedia Aotearoa New Zealand (uploader Jonathanischoice), CC BY 4.0 | A modern Selmer bass saxophone in gold lacquer on its stand, whole, from the player's right: the top loop, the long neck and mouthpiece, the low pad cups with their guards, the bow and the bell in profile. The main reference for the neck and the low keys. |
| `photos/WANZ_Instrument_2024-09_IMG_7846_bass_saxophone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7846_bass_saxophone.png | as above | The same instrument from behind, three-quarter: the top bow, the down tube, the small U-bend at its foot and the neck rising out of it. The main reference for the loop. |
| `photos/WANZ_Instrument_2024-09_IMG_7845_bass_saxophone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7845_bass_saxophone.png | as above | The same from the player's left: the plain back of the body, strap rings, the black thumb hook, brown pad leather edge-on. |
| `photos/WANZ_Instrument_2024-09_IMG_7844_bass_saxophone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7844_bass_saxophone.png | as above | Three-quarter front, looking into the bell: the rolled rim, the round mouth, how the bell stands forward of the body. |
| `photos/WANZ_Instrument_2024-09_IMG_7842_bass_saxophone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7842_bass_saxophone.png | as above | Close view of the upper keywork: domed pad cups, the brown leather under their edges, rods and posts. |
| `photos/WANZ_Instrument_2024-09_IMG_7841_bass_saxophone.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7841_bass_saxophone.png | as above | Close view of the middle of the body beside the bell: the white pearl touch pieces, pad cups, a bell key guard and the double ring round the bell tube. |

Seen and not kept: https://commons.wikimedia.org/wiki/File:Basssaxophon-01.jpg (Keilwerth, gold lacquer, on a stage
stand) and https://commons.wikimedia.org/wiki/File:Bass_Saxophone_in_MIM_Phoenix.jpg (silver, museum floor).

## What the photos show

H is the height from the top of the top bow to the underside of the bottom bow (about 1.4 m).

- **Layout.** A tall narrow J: the long body tube on the player's side, a wide U-bow at the bottom, and the
  shorter, fatter bell tube in front. The mouthpiece points back to the player, the bell forward and up.
- **Body tube.** Dead straight and conical, about 0.045 H across under the top bow and 0.075 H at the bottom bow,
  with a bright ring at each joint.
- **The loop at the top** (what tells a bass from a baritone at a glance): the body ends in a tight bow over the top
  (about 0.085 H across); a slimmer tube (0.03 H) runs back down beside the body for 35 to 40 % of the height; a
  small U-bend there turns it up again into the neck. On the vintage instrument the neck is short and bends level
  at about 70 % of the height; on the Selmer it climbs almost to the top and bends back about 70 degrees, so the
  mouthpiece tip ends level with the top and about 0.25 H behind the body.
- **Bottom bow.** A smooth U in the bottom 12 % of the height, 0.18 to 0.20 H across, the two tubes nearly touching.
- **Bell.** The bell tube rises beside the body to about 45 % of the height (0.085 H across, growing to 0.105 H),
  leans forward 15 to 30 degrees and flares over its last 0.1 H to a rolled rim about 0.18 to 0.20 H across. The
  rim's top edge is at 67 % (vintage) to 75 % (Selmer) of the height, so the top quarter stands clear above it.
- **Pads.** One line of round cups up the front of the body, 13 or 14 of them, 0.03 H across at the top growing
  to 0.05 H; on the Selmer three big low cups on the bell tube and one on the bow, each under a three-spoke
  guard. The leather is tan to brown and shows only when a cup stands open.
- **Other fittings.** Round white pearl touch pieces (about 0.012 H) in two groups for the two hands, long rods
  on posts, a black thumb hook and strap rings on the player's side, a double reinforcing ring round the bell
  tube. Neither instrument is photographed with a spike out; the Selmer has a short brass stub under the bow
  that looks like its socket. Modern bass saxophones are played standing on such a peg.
- **Colours.** Gold lacquer (Selmer) or satin silver with a gold-washed bell (vintage), black mouthpiece with a
  metal ligature and a cork band.

## Model and previews

`studio/scripts/models/bass_sax_model.py` builds it in units of H from round tubes swept along the centre lines
measured off the two side photos, seen from the player's right as they are (mouthpiece left, bell right), and leans
the top 10 degrees toward the player as it is held. The proportions are the vintage outline with the Selmer's
long neck and guarded low keys.

Changed on purpose, so it reads at ball size and as this fighter:

- **Colour.** The lacquer is the fighter's navy rgb(48, 64, 112), with two lighter navy strips where the gloss
  sits, brass for the rings, rods, cups, guards, ligature and the rolled rim, the vintage gold wash inside the
  bell, and a steel peg with a rubber foot.
- **Pads.** Eight cups up the body instead of thirteen, each about one and a half times life size, plus three
  guarded low cups and a small one on the bow, drawn open with the pad side out: a brass rim round pale leather with a brass boss, the same
  picture as the bumpers the fighter throws. The leather and the pearls are unshaded (`emit`), so they stay pale
  whichever way the ball turns.
- **Pearls.** Six, in two groups of three, about one and a half times life size.
- **Tubes and bell.** About a fifth fatter than the photos; the rim is 0.26 H across.
- **Peg.** Drawn out, 0.1 H long.

`render_r100_yaw30.png` is radius 100 px at x2 and `render_r40_yaw30_x3.png` radius 40 px at x3, as the other
models' previews are; `render_r100_yaw0.png` and `render_r22_yaw0_x4.png` (the size of the ball in a video) are at
the fighter's own yaw of 0. All drawn with the series rasteriser (`series/instrument-history/piano_lowpoly.py`:
`render_geo` + `outline`) through the sprite camera of `projects/which_instrument_wins/sprites.py` (elevation
16 degrees), read only.

One correction after comparing the first render with the photos: the tubes were too thin (the instrument read as
a dark line with a bell at ball size) and the neck and bell reached too far out to the sides (0.65 H wide against
about 0.48 H in the photos). The tubes were fattened, the neck's straight run and the bell's lean shortened, the
upper cups cut from five to four so they stop touching, the pearls enlarged, the gloss strips and the unshaded
leather added, the peg shortened and the lean added.
