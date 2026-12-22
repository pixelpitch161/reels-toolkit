# CIMBASSO model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies of the side and close-up photos, 1024 or 800 px wide
for the others, the PNG ones saved as JPEG to keep the repo small; fetched on the owner's PC on 2026-12-22). Each file
page names its author and licence. The fighter is a modern cimbasso in F with rotary valves (a valved contrabass
trombone, its design and voice say so), so the Červený and Melton-Meinl Weston horns are the references; the Stowasser
is an older upright cimbasso, for comparison only. Commons has no freely licensed photo of a player holding one; the
Baden-Baden photo shows it on stage among the seated orchestra, which gives its size against people.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/WANZ_Instrument_2024-09_IMG_7822_cimbasso.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7822_cimbasso.png (original 3752 x 5620) | Jonathanischoice, CC BY 4.0 | A Červený CFC-652 cimbasso in F (five rotary valves) on a contrabassoon stand, square-on from the side: the upright body leaning on the stand, the peg in its cup, and the bell section over the top, a trombone U lying on its side with the bell forward (left) and the bow back (right). The main reference for sizes: the model is measured in its pixels at 1280 px wide. |
| `photos/WANZ_Instrument_2024-09_IMG_7807_cimbasso.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7807_cimbasso.png | Jonathanischoice, CC BY 4.0 | The same horn from three quarters in front: the bell turned towards the camera and to the right, its pipe running back to the bow behind, the bundle of tubing with the valve column and a wooden grip. The model's view follows it. |
| `photos/WANZ_Instrument_2024-09_IMG_7811_cimbasso.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7811_cimbasso.png | Jonathanischoice, CC BY 4.0 | The same horn from the front, the bell looking straight at the camera above the body: the width of the bundle, the nested U's at the bottom, the silver stays across the long bow, the peg. |
| `photos/WANZ_Instrument_2024-09_IMG_7834_cimbasso.jpg` | https://commons.wikimedia.org/wiki/File:WANZ_Instrument_2024-09_IMG_7834_cimbasso.png | Jonathanischoice, CC BY 4.0 | Close-up of the valve column: the rotor caps one above the other, each with a cross-shaped linkage plate, the long flat finger paddles beside them, brass knuckles between, nickel-silver levers and rods. |
| `photos/Cimbasso_in_f_Melton_Meinl_Weston.jpg` | https://commons.wikimedia.org/wiki/File:Cimbasso_in_f.jpg | Jonathan Harker, CC BY-SA 4.0 | A Melton-Meinl Weston cimbasso in F with five rotary valves and a second-valve slide trigger, on a stand: the same layout from another maker, yellow lacquer, the bell turned forward over the body. |
| `photos/Baden-Baden-Philharmonie-Salve_Cimbasso-04-2026-gje.jpg` | https://commons.wikimedia.org/wiki/File:Baden-Baden-Philharmonie-Salve_Cimbasso-04-2026-gje.jpg | Gerd Eichmann, CC BY 4.0 | The Baden-Baden Philharmonic's new cimbasso on its stand on stage among the orchestra's seated players: its size against people (the bell above a seated player's head), rose-brass lacquer with nickel-silver valve work. The same series has close-ups with the valve caps towards the camera and the bell big and open, forward and to one side. |
| `photos/Cimbasso_in_Bb_by_Stowasser_SCCHMM-95928_white_bg.jpg` | https://commons.wikimedia.org/wiki/File:Cimbasso_in_Bb_by_Stowasser_SCCHMM-95928_(white_bg).jpg | University of Edinburgh (photographed by Raymond Parks), CC BY 3.0 | A cimbasso in B flat by Stowasser, about 1930 to 1950, square-on: an older upright form with four rotary valves, a long narrow bundle and the bell section over the top. For comparison only. |

## What the photos show

Sizes in pixels of IMG 7822 at 1280 px wide.

- **Layout.** An upright body of parallel tubes about 930 px long, from the bottom bow to the crook at the top, standing
  on a peg; out of its top the bell section, a trombone U lying on its side: the lower tube runs back about 680 px to
  the bow, the bow is about 232 px from the lower tube to the bell pipe, and the bell pipe runs forward above it to
  the bell, whose rim stands about 240 px in front of the body. The bell section is the trombone's; the body is where
  the slide would be, folded up into valves.
- **Body.** Several nested U's: the long outer U from the bottom bow, shorter ones inside it, the valve slides' legs
  running up beside the valve column; nickel-silver stays across the long bow near the bottom (IMG 7811); about
  160 px wide across the outer legs, the tubing about 26 px across.
- **Valves.** Five rotary valves one above the other in the middle of the body (from about 0.2 to 0.45 of its height
  below the top), their round nickel-silver caps facing the same way, each with a linkage plate; long flat finger
  paddles beside them on one side, a wooden grip (rosewood on the Červený, on two silver brackets) on the other.
- **Lead pipe.** Rises out of the bundle on the paddle side and leans out to the silver mouthpiece near the top of
  the body, towards the player.
- **Bell.** About 310 px across at the rim. Traced radius against the distance back from the rim: 155 at the rim,
  about 100 at 100 px, 65 at 200, 45 at 300, 34 at 400, 24 at 560; a nickel-silver garland where the flare starts
  (about 580 px back), then a near cylinder (about 30 px across) to the bow. Two silver stays between the bell pipe
  and the lower tube.
- **Peg.** A long steel rod under the bottom bow (about 300 px on this stand) into a rubber cup.
- **Colours.** The Červený and the Meinl Weston are yellow lacquer; the Baden-Baden horn is rose brass, redder and
  pinker, with a copper-rose inside the bell. Nickel-silver caps, levers, paddles, garland, stays and sleeves.

## Model and previews

`studio/scripts/models/cimbasso_model.py` writes `studio/crates/bf-content/data/models/CIMBASSO.json` (1289 faces). It
is BASS TRUMPET's script's method and file format (round tubes swept along paths, a bell of revolution with a lighter
inside, a rolled rim and a dark unshaded throat), built in IMG 7822's pixels with y up and z towards the camera,
centred on its bounding box and scaled to fit a unit sphere, for the roster view (yaw 0, the camera 16 degrees above).
The body stands in the camera's plane with the valve caps towards the camera (as in the Baden-Baden close-ups); the
bell section is turned 35 degrees from the camera to the right (as in IMG 7807), so the bell reads as a big open bell
and its pipe still shows, like a bazooka. Seen from the side (yaw 90) it matches IMG 7822's outline.

Changed on purpose, so it reads at ball size and as this fighter:

- **Solid bundle.** The body's tubing is drawn 1.8 times thicker than life (`FAT`) and the U's are packed against each
  other, with the valve slides' legs filling in behind the valve column. The sprite camera inks only silhouettes and
  big depth steps, so tubes that touch read as one rose-brass column with tubes in it; spaced like life, the body was a
  ladder of dark outlines at 60 px.
- **Width and height.** The bundle is 1.5 times wider than life (`WIDE`) and about 0.85 of life's height, the peg about a
  third of life's length, and the lower tube of the bell section 460 px instead of 680, so the whole is less tall and
  thin inside the ball.
- **Bell section.** Its tubing is drawn 2.5 times life and the bell 1.13 times (rim 350 px across). At 1.8 times the
  bell pipe and the lower tube were only ink at 60 px; at 2.5 they show colour and the pipe reads as a fat bazooka
  tube. The rim's rolled lip is drawn wider and light, the throat dark and unshaded.
- **Facing the light.** The bell points to the right, towards the renderer's light (it comes from the upper right,
  in front). Turned to the left (as in the Baden-Baden close-ups) the bell's mouth was in shadow and read as a brown
  blob; turned right its lit rim and dark throat read as an open bell.
- **Valves.** Five caps about 1.8 times life (37 px in radius) with a boss, stacked so they touch: at 60 px a silver
  stripe down the middle of the body, at 400 px five caps. The cross-shaped linkage plates are left off; each cap has a
  silver lever out to a spoon-shaped paddle on the left. The grip is a rosewood bar on two brackets on the right.
- **Colour.** Rose-brass lacquer (252, 172, 112), redder and pinker than every yellow-brass model in the roster
  (TRUMPET 228, 178, 72; TUBA 228, 176, 84; BASS TRUMPET's rose-gold 230, 166, 78), so it reads apart from all of them;
  the inside of the bell lighter near the rim (252, 208, 162) and deeper down (206, 118, 76). Nickel silver (214, 216,
  226) for the caps, levers, paddles, garland, sleeves, stays, mouthpiece and peg.
- **Left off.** The valve slide triggers, the water keys, the cross linkage plates and the second wooden grip.

`preview.png` is drawn with a plain standard-library copy of the sprite camera and shading (the camera of
`projects/which_instrument_wins/sprites.py`, the banded light and ink outline of `piano_lowpoly`'s `render_geo` and
`outline`), not the game itself: from the left, the model at 400 px; in a ball at 60 px (radius 30, x4) and at 44 px
(radius 22, x4); and BASS TRUMPET and TUBA at 60 px for comparison.

`render_vs_card_x3.png` is the model as the game shows it on the VS card (`ballfight frame
studio/fights/dev/cimbasso_vs_target_dummy.toml --frame 20 --up`, the ball cropped); `render_fight_x9.png` is the ball
in the same fight at frame 200 (`--up`, cropped and tripled again).

Compared with the photos on 2026-12-22:

1. The first pass (tubing 1.7 times life, the bundle 1.3 times wider and open like life, the bell turned left, rim
   310 px) matched IMG 7807's layout at 400 px, but at 60 px the body was a ladder of dark outlines and the bell a dark
   brown blob. The U's were packed into a solid bundle, the valve slides' legs added behind the valves, the bundle
   widened, the bell section's tubing fattened, the bell enlarged and turned to the light, the rim lip widened and the
   lacquer lightened.
2. Now, at 60 and 44 px: a tall rose-brass column standing on a peg, a silver stripe of valve caps down its middle, a
   fat tube rising out of its top, curling back and coming forward to a big open bell at the upper right, with a light
   rim and a dark throat. At 400 px the five caps, the paddles, the grip, the mouthpiece, the nested U's, the silver
   stays and garland read as on the Červený. Against BASS TRUMPET (lying flat, ochre gold) and TUBA (a compact gold
   tuba, bell up) it is upright, redder and has its bell pointing at the viewer, so the three read apart.
