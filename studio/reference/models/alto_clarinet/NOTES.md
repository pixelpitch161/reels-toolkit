# ALTO CLARINET model: photo references

Photos from Wikimedia Commons, in `photos/` (1280 px wide copies, or the original where it is smaller; fetched on the
owner's PC on 2026-12-22). Reuse needs the author's credit and, for CC BY-SA, the same licence. The ALTO CLARINET is the
modern one in E flat: a dark wooden body about two thirds of a bass clarinet's length, a short curved metal neck and an
upturned metal bell. The main references are `yamaha-ycl631-front.jpg` (the whole instrument straight on),
`buffet-prestige-1503-side.jpg` (the true side profile, which the measurements were taken in) and
`player-profile-neck.jpg` (the neck and the mouthpiece). The model keeps the shape, not the maker: a gold bar stands
where the maker's name is, with no lettering.

| File | Commons page | Author | Licence | What it shows |
|---|---|---|---|---|
| photos/yamaha-ycl631-front.jpg | https://commons.wikimedia.org/wiki/File:Yamaha_Alto_Clarinet_YCL-631_II.jpg | Yamaha Corporation | CC BY-SA 4.0 | Yamaha YCL-631 II, whole instrument straight on, white background. Best overall proportions: neck bend, body, key clusters and the J-shaped silver bell in one clean view. |
| photos/yamaha-ycl631-angle.jpg | https://commons.wikimedia.org/wiki/File:Yamaha_Alto_Clarinet_YCL-631_II_v2.jpg | Yamaha Corporation | CC BY-SA 4.0 | Same Yamaha, tilted three-quarter view. Shows the bell mouth opening, the neck's curve and the depth of the keywork. |
| photos/buffet-prestige-1503-side.jpg | https://commons.wikimedia.org/wiki/File:BC_Alto_Prestige_1503.jpg | Buffet Crampon | CC BY-SA 4.0 | Buffet Crampon Prestige 1503 (low-E♭ alto) lying on its side, with floor peg. Clear profile of mouthpiece, ligature, neck, the long key rods and the bell's U-turn. |
| photos/student-alto-front.jpg | https://commons.wikimedia.org/wiki/File:Alto_clarinet.jpg | MToolen (edited by User:Gisbert K.) | CC BY-SA 3.0 | Older student-line alto with plastic body, whole instrument on white. Neck bends more sharply, near 90°; useful as a variant and for the bell join. |
| photos/player-profile-neck.jpg | https://commons.wikimedia.org/wiki/File:She_loves_Alto_Clarinet.jpg | User:Wuselig (edited by User:Gisel…) | CC BY-SA 4.0 | Player in profile with a Yamaha alto on a neck strap. Best view of the neck and mouthpiece up close, and of how it is held (angled forward, bell by the knees). |
| photos/keywork-bell-side.jpg | https://commons.wikimedia.org/wiki/File:Wiki_loves_Music_-_Hamburg-5477.jpg | Wuselig | CC BY-SA 4.0 | Close-up from the side of the lower body in the hands: ring keys, little-finger key clusters, tenon ring and the bell's side curve. |
| photos/keywork-bell-front.jpg | https://commons.wikimedia.org/wiki/File:Wiki_loves_Music_-_Hamburg-5482.jpg | Wuselig | CC BY-SA 4.0 | Close-up from the front: upper and lower joint keywork, and the bell seen nearly straight into its mouth. |
| photos/buffet-vs-german-alto.jpg | https://commons.wikimedia.org/wiki/File:Altklarinetten_BC%2BDietz.jpg | Gisbert König (editing and collage) | CC BY-SA 4.0 | Collage: modern Buffet Boehm alto to low E♭ (left, the shape we want) beside a straight German-system Dietz alto with a gold bell (right) for contrast. |
| photos/low-clarinets-size-lineup.jpg | https://commons.wikimedia.org/wiki/File:6_tiefe_Klarinetten.jpg | Gisbert König (edition and collage) | CC BY-SA 4.0 | Collage of six low clarinets to scale. The leftmost is the alto; to its right a slightly longer basset-horn-size instrument, then bass clarinets, a contra-alto and a contrabass. Best for size against the bass clarinet. |

- No dedicated close-up of only the neck and mouthpiece exists in the Commons category; player-profile-neck.jpg and buffet-prestige-1503-side.jpg show it most clearly.
- No photo shows an alto beside a soprano B♭ clarinet; low-clarinets-size-lineup.jpg covers size against the bass clarinet.
- Left out: Alt + Kontraalt.jpg (a straight German-system alto, not the modern shape), the Met museum altos (19th-century), and Hamburg-5478 to 5484 except the two above (near duplicates).

## What the photos show

Measured in the Buffet's side view, turned upright, at 1100 px tall.

- **Body.** Dark grenadilla, nearly black, 705 px long and 28 px wide: about 25 times as long as it is wide. Two joints
  meet 0.52 of the way down; silver rings stand at both ends and at that joint.
- **Neck.** Silver, straight up out of the body and then curving back toward the player, a collar at each end. It holds
  the mouthpiece 67 px behind the body and 120 px over its top.
- **Mouthpiece.** Black, with two silver ligature bands and the pale cane reed on its underside.
- **Bell.** A silver U, 47 px under the body, that comes up in front of it and flares to a mouth 90 px across, 73 px in
  front of the body, its rim level with a point 610 px down the body. Inside it is as bright as outside.
- **Keywork.** All silver: round pad cups down the front, larger toward the bell, two wide ones beside it; a register key
  alone near the top and two teardrop throat keys; the little fingers' long leaves over the middle joint and, fanned out,
  lower down; long hinge rods on ball posts along both sides.
- **Size.** Held on a strap, angled forward, the bell by the player's knees.

## Model and previews

`studio/scripts/models/alto_clarinet_model.py` writes `studio/crates/bf-content/data/models/ALTO CLARINET.json` (851
faces), in CLARINET.json's frame: 5 degrees off upright, as it stands on its peg, the mouthpiece up at the left, the bell down in
front, centred on its bounding box and scaled into a unit sphere. The numbers marked PHOTO in the script are the ones
above.

Changed on purpose, so it reads at ball size and as this fighter:

- **Length.** The body is a fifth shorter than life (`LONG`), so the neck, the keys and the bell are bigger in the ball.
- **Width.** The body is 2.35 times as thick (`FAT`): at a ball's size life's tube is 2 pixels wide.
- **Bell.** Its mouth is wider than life and turned a little to the camera, as in the Yamaha's front view, so its inside
  shows; in a true side view it is a thin edge.
- **Keys.** Fewer and larger than life: the cups, leaves and rods that give the silhouette, not every key; the finger cups
  are kept small (`CUPS`) so the dark wood shows round them.
- **Lean.** It first lay at a playing angle (27 degrees), and the ball's own shine hid the neck and the mouthpiece;
  upright they stand clear of it.

`render_vs_card_x3.png` is the model as the game shows it on the VS card (`ballfight frame
studio/fights/dev/alto_clarinet_vs_target_dummy.toml --frame 20 --up`, the ball cropped); `render_fight_x9.png` is the
ball in the same fight at frame 400 (`--up`, cropped and tripled again).
