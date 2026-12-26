# VOICE model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, or the original where it is smaller; fetched on the
owner's PC on 2026-12-18). Each file page names its author and licence. The VOICE's mic is the classic handheld
dynamic vocal mic of every stage (round mesh ball grille, a band round its middle, a dark tapered handle, the cable
socket at its foot), so the references are photos of the best-known one, a Shure SM58. The model keeps its shape, not
its name: no logo or lettering is drawn.

| File | Source | Author, licence | What it shows |
| --- | --- | --- | --- |
| `photos/Shure_SM58_side_view.jpg` | https://commons.wikimedia.org/wiki/File:Shure_SM58.jpg (469 x 1351) | Iain Fergusson (Iainf), crop of SM58&Beta58a.jpg; CC BY 2.5 | The whole mic upright, straight from the side, on white: grille, band, cup, handle, seam, foot. The main reference: the profile was measured from it in its own pixels. |
| `photos/SM58_and_Beta58a.jpg` | https://commons.wikimedia.org/wiki/File:SM58%26Beta58a.jpg | Iain Fergusson (Iainf), CC BY 2.5 | The same mic beside a Beta 58A: the same build with a blue band and a lighter handle. The check that the proportions are the type's, not one photo's. |
| `photos/Shure_SM58-1708032215.jpg` | https://commons.wikimedia.org/wiki/File:Shure_SM58-1708032215.jpg | Autom, CC BY-SA 4.0 | The mic lying down, seen three-quarters from the head: the band is a raised, bevelled ring, the cup under it is smooth satin silver, the upper handle part is glossier than the lower one with a fine seam between them. |
| `photos/Shure_sm58_grille_closeup.jpg` | https://commons.wikimedia.org/wiki/File:Shure_sm58.jpg | ChrisHH, CC BY-SA 3.0 | The grille close up: a woven steel mesh with diamond-shaped cells, about 16 across the visible half, dark foam showing through every hole. The reference for the mesh pattern and its colours. |
| `photos/Microphone_Shure_SM58_4900485245.jpg` | https://commons.wikimedia.org/wiki/File:Microphone_(Shure_SM58)_(4900485245).jpg | Marcel Grieder, CC BY 2.0 | The mic in a stand clip on stage, the silver XLR plug in its foot: the reference for the silver ring at the foot. |

## What the photos show

Measured in the main photo (469 x 1351 px; the mic's axis at x 232, about 1300 px long, the real mic about 162 mm):

- **Grille.** About 385 px across (0.30 of the length; about 50 mm). Its top half is a dome, very nearly a half sphere
  of radius 193 px (its top is 188 px above the band's middle, a touch flat). Its lower half is fuller than a sphere:
  still 186 px in radius 80 px under the band, then turning in fast to 150 px where it meets the cup, 150 px under
  the band.
- **Band.** A bright, smooth ring round the grille's widest part, 34 px tall (py 201 to 235), about 8 px proud of the
  mesh, bevelled at its edges; it is lighter than the mesh, which is darker for the holes.
- **Mesh.** Steel wire woven in diamond cells, about 16 cells across the half you see, dark foam through the holes.
  The mesh reads as light silver speckled dark, not as grey.
- **Cup.** Under the grille, a smooth satin silver cup about 37 px tall, narrowing from about 154 px in radius to the
  handle's 133 px.
- **Handle.** Charcoal, matte. A short upper part (py 405 to 577, radius 131 down to 127; the logo sits on it), a fine
  dark seam, then the long lower part tapering from 125 px to about 90 px at the foot (py 1316): the handle is about
  0.68 of the length.
- **Foot.** The end is flat; the XLR socket sits in it, and on stage the cable's silver plug shows there as a ring.

## Model and previews

`studio/scripts/models/voice_model.py` writes `studio/crates/bf-content/data/models/VOICE.json` (1136 faces). The
profile is the main photo's, in its pixels, turned round the axis in 16 segments, in the stand-in's frame and format:
upright, tipped 10 degrees towards the camera, centred on its bounding box and scaled into a unit sphere, so the game
uses it unchanged.

- **Grille.** Each cell of the turned grille is four triangles round its middle: silver wire above and below, a dark
  hole left and right, so the cells join into a diamond weave like the photo's (8 cells across the visible half,
  12 rows from the top to the cup). The holes are a mid blue-grey, not black, so the head reads silver even at fight size.
- **Band, cup.** The band is its own raised ring, the brightest part (drawn 11 px proud and 40 px tall, against 8 and 34 in life, so it shows as a bright line); the cup a satin silver collar under the grille.
- **Handle.** Charcoal with a lighter stripe down the side the light falls on, the dark seam between its two parts.
- **Foot.** A silver ring round a dark socket face.

Changed on purpose, so it reads at ball size and as this fighter:

- **Width.** Every radius is drawn 1.12 times life (`WIDE`), so the grille and the handle read at ball size (the mic
  is about 2.9 times as long as its grille is wide, against 3.4 in life).
- **Mesh.** The weave has 16 cells round (life has about 32): finer cells turned into grey noise at ball size.
- **Logo.** No lettering on the handle.
- **Foot.** A silver ring at the foot, as a plug in the socket shows on stage; the bare mic's foot is just the
  handle's end.

`render_vs_card_x3.png` is the model as the game shows it on the VS card (`ballfight frame
studio/fights/dev/voice_vs_target_dummy.toml --frame 20 --up`, the ball cropped); `render_fight_x9.png` is the ball in
the same fight at frame 400 (`--up`, cropped and tripled again).

Compared with the main photo on 2026-12-18:

1. The first pass (holes a darker grey, the band 8 px proud, the wire's shine 0.8) matched the photo's profile, but on
   the VS card the band hardly showed against the mesh, the shiny wire facets sparkled like a disco ball and the
   handle was nearly black. The band was made brighter and prouder, the wire's shine lowered, the handle lightened
   to the photo's charcoal.
2. At fight size the second pass's head was a dark grey blob, so the holes were lightened to a mid blue-grey.
3. Now it reads as the photo's mic standing in the rose ball: a round silver mesh head with a diamond weave and a
   bright band across it, the head about a third of the length, a fine seam under the cup and the long charcoal
   handle tapering to its foot. At fight size it is a silver ball on a dark stick, which is the stage mic's
   silhouette. The foot's silver ring faces away from the camera and hardly shows.
