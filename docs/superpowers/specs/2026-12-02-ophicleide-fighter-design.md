# OPHICLEIDE fighter: design

Aedan asked (2026-12-02) for three new fighters brainstormed together: BASS SAX, OPHICLEIDE and BARITONE HORN, each
in its own thread. Three move sets for the OPHICLEIDE were drafted as animated loops with pick codes
(https://claude.ai/artifact/TQfePphuSxkJH7JcYwJjkA, source `/mnt/project-files/ballfight-studio/ophicleide/`) and
Aedan picked **B, Keyed Serpent** (2026-12-02 01:24Z). Process rules: once the design is approved, build it through
to a merge into the build branch without stopping; do not install; a lenient balance check; the model is made on
Aedan's PC from real web photos; Engine 1 look, built to the 1.9.0 attack standard (bold effects, side banners).

## Approaches considered

- **Keyed Serpent** (picked): from its name. "Ophicleide" is Greek for "serpent with keys", and it replaced the
  serpent, a black wooden bass horn shaped like a snake. The ball is the snake's head and a brass body follows the
  path the head took. Nothing in the roster has a body that trails its own path.
- Key Cups: from how it works. Padded lids laid on the floor, joined by a tube under the canvas; the lid nearest the
  enemy flips open and blasts air up. Floor traps; the nearest relatives are TIMPANI's kettles and OCTOBASS's pedal.
- Bull in the Salon: from Berlioz's remark that it sounded like a bull loose in a drawing room. Straight charges and
  tosses. The closest of the three to an existing fighter (BASS DRUM's STEAMROLLER).
- X1 WITCHES' SABBATH (a swap-in low-HP move, Dies irae with tolling bells and a closing ring of green fire) was
  offered and not picked.

## The fighter

- Name `OPHICLEIDE`, colour **tarnished brass** rgb(120, 104, 0), dark rgb(60, 50, 0). Its nearest colour by CIELAB
  distance is OBOE (32.3). The sibling threads took midnight blue (24, 28, 84) for BASS SAX and wine (100, 8, 64) for
  BARITONE HORN.
- Distinct from TUBA, EUPHONIUM and SOUSAPHONE (the low brass that replaced it), from FLUTE (snake charmer: cobras
  out of baskets, a theme overlap only) and from the siblings (BASS SAX: pinball bumpers, an acrobat tower, bubbles;
  BARITONE HORN: a note ribbon, a chord triangle, a partner ball).
- Model: a bass ophicleide built from web photos on Aedan's PC: one conical brass tube folded once like a bassoon, a
  flared bell pointing up, a looped crook with a cup mouthpiece, and nine to eleven big flat key cups on long levers,
  all shut but the one below the bell. `bf-content/data/models/OPHICLEIDE.json`, generator
  `studio/scripts/models/ophicleide_model.py`, notes and photos in `studio/reference/models/ophicleide/`.
- Pitched, a bass and baritone voice (B1 to C5 on the real instrument; the fighter plays 35 to 67); idiom `serpent`.

## Weapon: KEYED SERPENT (new kind `serpent`)

The ball is the head. A brass body `len` ball radii long follows the exact path the head took, starting `neck` ball
radii behind the ball's edge (the head itself never bites). Every `every16` sixteenths (a beat; haste divides it)
the keys along the body clap shut for `bite16` sixteenths: an enemy near the body during that window is hit once for
`dmg` and knocked `knock` away from the body. Near is within reach of a key: the body is `body_r` ball radii either
side of its line, and the key nearest the enemy snaps out on its long lever up to `reach` ball radii further. Each
landed bite lengthens the body by `grow` ball radii, from `len0` up to `len_max`. The head slithers: its heading
swings `slither` degrees either side over `slither_beats` beats, so the body lies in curves. It also hunts: it turns
by up to `hunt` degrees a second toward where the enemy will be in `lead` beats, so it crosses the enemy's path and
lays its body across it. Event `clap`; hit kind `clap`.

(The first build had no reach and no hunting: the body only bit an enemy that wandered onto it, about one clap in
ten, and it never knocked out the target dummy inside a video. The lever snap and the hunting were added in the
balance pass, 2026-12-02.)

## Abilities

- **SHED SKIN** (`shed_skin`, unlock 1): the whole body is left where it lies as a pale husk for `beats` beats, and a
  new body grows out behind the head. The husk's keys still clap: once as it is shed, then on every beat, biting an
  enemy that touches it for `dmg` (hit kind `husk`). Event `shed`.
- **CONSTRICT** (`constrict`, unlock 2): the head strikes (hit kind `coil`, `dmg_catch`); if it lands the enemy is
  held (the engine's stun) and drawn a little way off the ropes while the head runs a turn and a quarter round it
  over `coil_beats` beats, so its body winds into a loop. The loop pulls tight for `dmg` (hit kind `constrict`),
  then squeezes for `dmg_beat` on each of the next `hold_beats` beats, and lets go with a knock of `knock`. A
  shielded or untouchable enemy is not caught and nothing more happens. The claps pause meanwhile. Events `coil`,
  `squeeze`, `uncoil`.
- **THE SERPENT** (`great_serpent`, below 25 HP): the ancestor arrives. After `tele` beats of warning a giant black
  wooden serpent comes in from the ropes behind the ophicleide at `speed` times the shared speed, winding (`wiggle`
  degrees) and turning toward the enemy at up to `turn` degrees a second. Its head (`head_r` ball radii) butts the
  enemy for `dmg` and a knock of `knock` along its own heading, up to `hits_max` times, at least `rehit_beats` beats
  apart, then leaves the ring; it is gone after `life_beats` beats at the latest. The ophicleide keeps fighting
  meanwhile. Events `serpent_rise`, `serpent_go`, `serpent_gone`; hit kind `butt`.

Everything is recorded per frame as `SERPENT` (the body's length and clap, a husk, a coil, the great serpent's
head), so the look and the part read the same thing. None of it draws from the generator, so a fight without an
ophicleide is unchanged.

Numbers after the balance pass (it wins about half of 192 quick fights against sixteen fighters; the Studio balances a
pair by handicap): weapon `every16` 4, `len0` 5, `grow` 0.5, `len_max` 10, `neck` 0.5, `body_r` 0.4, `reach` 1,
`bite16` 2, `dmg` 2.6, `knock` 0.6, `slither` 16, `slither_beats` 2, `hunt` 50, `lead` 1.5; SHED SKIN `beats` 8,
`dmg` 2.2, `knock` 0.6, `every_bars` 5; CONSTRICT `dmg_catch` 1, `coil_beats` 2, `dmg` 3.5, `hold_beats` 2,
`dmg_beat` 2, `knock` 1.6, `every_bars` 6; THE SERPENT `tele` 2, `speed` 2.2, `head_r` 1.5, `turn` 140, `wiggle` 26,
`dmg` 5, `knock` 2.2, `hits_max` 3, `rehit_beats` 1, `life_beats` 10.

## Look and sound

- Look: the model as the ball's sprite. The body is a chain of brass segments with a row of key cups along it that
  stand open and snap shut together on the clap, with a tail tip; a bite is the nearest cup snapping out on its
  lever and shutting on the enemy.
  SHED SKIN leaves the body as a pale, hollow outline that still claps. CONSTRICT shows the loop winding, pulling
  tight and pulsing on each squeeze. THE SERPENT is a long black wooden snake with a brass mouthpiece crook, far
  bigger than a ball, casting a shadow as it winds through. Bold effects to the 1.9.0 standard: wind-up warnings,
  hits in three sizes, the low-HP spotlight, the stun mark on a constricted enemy, the names on side banners. The VS
  card panel is rows of brass key cups and levers on dark green cloth.
- Sound: a voice built from the instrument's parts: buzzing lips into a wide conical bore, with the keyed notes
  (those that speak through an open tone hole) a little veiled and breathy next to the full-tube notes, as on the
  real instrument; a soft start, a woolly middle, a bark when pushed. A key clap is a dry pad slap, a bite adds a
  brass snap; CONSTRICT is a tightening creak and a low note that swells on each squeeze; THE SERPENT is the Dies
  irae's opening in bare low octaves. Its personality's motifs are its own: a slow chant in the bass and a slithering
  chromatic run.

## Calls left to the builder

Exact numbers after the lenient check, card text, tags and theme fit follow the other made-from-scratch fighters'
modules (OCTOBASS is the nearest template). The voice follows this build branch's voice interface; when Voice Engine
2 (PR #29) lands, the ophicleide joins its brass family there with its full list of techniques.
