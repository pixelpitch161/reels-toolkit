# Sub-contrabass Sax: design

A new fighter, and the first one designed to the rework standard from the start (a brain of its own, 1000 HP).
Aedan picked its mechanics on page 1 (2026-12-09 03:26Z: "ZA1 ZA3 ZS1 ZB2 ZU2 ZV1 ZL1 ZK1") and its looks on
page 2 (04:08Z: "YA3 YT1 YS2 YR3 YM3 YW1 YY3 / For 164 years, I'd like the ground to be a blueprint with YY3's
assembly"). Every pick was built as a working try-out in the real engine and watched as real fight clips, so
this design is short: it says which try-outs become the real fighter and what is still to be made.

## What the Sub-contrabass Sax is

The largest and lowest saxophone: 2.74 m tall, lowest note about 26 Hz. A slow, heavy fighter that owns the
whole ring. Ball colour pitch black (34, 32, 40), the horn in black lacquer with gold keys.

- **Style: Giant steps (ZS1).** One stride a beat. Every footfall stomps whoever stands next to it.
- **26 HERTZ (ZA1), the attack at range.** Four wavefronts leave the bell in a cone, each one a hit.
- **TIMBER (ZA3), the attack up close.** With the enemy inside 2.5 it stands up as a tower, the lane locks, it
  falls on the enemy and gets up where its bell landed.
- **The ropes hum (ZB2).** While it plays, all four sides of the ropes bite an enemy that touches them.
- **Level 2, 13 METRES (ZU2).** The whole floor shakes and hurts the enemy anywhere except in a calm patch
  round the sax.
- **Level 3, WORLD RECORD (ZV1).** It grows to record size and every footfall is a big stomp.
- **Low health, 164 YEARS (ZL1).** A lane follows the enemy while the years count from 1846, locks, and in
  2010 the whole horn is built down it at once.

Looks: Black tide for 26 HERTZ (YA3), Demolition for TIMBER (YT1), Shock rings for the footfalls (YS2), Red hot
ropes (YR3), Subwoofer for 13 METRES (YM3), Tape measure for WORLD RECORD (YW1), and for 164 YEARS the
assembly of YY3 on the blueprint paper floor, as in the clip sent with this design. Kept from the looks page
in every case: the tower leans from the moment its lane locks, and the year sits beside the ball, off the lane.
No look flashes the whole screen white.

## What is still to be made

The try-outs fight and draw already. A real fighter also needs:

- **Its own voice.** The try-out borrows the Bass Sax voice an octave down. The build gives it a voice of its
  own, made from how the horn works (a very long, wide conical tube, a huge reed, a slow and breathy start to
  each note), with all its playing techniques open in Play. Every special move plays its own notes, as in the
  clips.
- **Its model**, made on the PC from real photos of the J'Elle Stainer and Eppelsheim horns, with the photos
  saved beside it.
- **Its panel on the VS card**, and its texts in the app (what each move does).
- **A lighter tone for its name and HP bar** on the fight screen. Pitch black is too dim to read there. The
  ball itself stays pitch black.
- **Its place in the roster**: offered in the app, counted in the tests, and its line in the Windows picture
  check.

## How it is built

- The picked try-outs move out of the workbench into the fighter's own brain, kinds, look and sound files. The
  try-out switches, the ideas that were not picked (FAULT LINE, Long breath, Back to the ropes, Biggest ball,
  OCTAVE DOWN, PATENT DRAWING, three falls, the other colours) and the looks that were not picked are removed.
  The clip tool and the stage directions stay for the next fighters' pages.
- It exists only as a rework fighter. There is no old-style version of it to keep working.
- The Soprillo Sax is being designed in parallel and touches the same shared lines. Whichever of the two is
  approved second merges second.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) write the fighter from
scratch against this design, (3) ship it as it is, behind the try-out switch. Chosen: 1. It is the code Aedan
watched, so the merged fighter looks and plays like the clips. 2 risks drifting from what was picked, and 3
leaves a test switch and a borrowed voice in real fights.

## Balance (ground rule GH5)

With the full picked set it wins 32 of 60 even fights against the six test rivals: 10 of 10 against the Piccolo
and the Harp, 6 of 10 against the Trumpet and the Violin, and 0 of 10 against the Bass Drum and the Clarinet,
which both fight on top of it. After the build every pairing is checked with `ballfight pairs`, and damage is
tuned until it wins between 35% and 65% against the rest of the roster. The check is lenient, as for every new
fighter.

## Checks

- Tests for the brain: 26 HERTZ hits inside its cone and not outside it, TIMBER only starts inside 2.5 and hits
  along its locked lane, the ropes only bite while it plays, 13 METRES spares the calm patch, WORLD RECORD
  ends, 164 YEARS only fires at low health and hits only in its lane.
- `ballfight specials` hears every special move.
- Fights made before this build replay to the same result.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No change to any other fighter.

## My calls (say so if any is wrong)

- The 0 of 10 against the Bass Drum and the Clarinet is left for the roster-wide balance pass to judge. If it
  stays at 0 after tuning damage, I will say so with the numbers and propose one change instead of adding a
  move you did not pick.
- The numbers (speeds, reaches, timings) are the ones in the clips you watched. Only damage moves in the
  balance pass.
- 164 YEARS keeps the plain look's blueprint floor, grid and year plate, with YY3's pieces, sparks and frame
  on top, and the work light of YY3 down the lane.
- The name on screen is SUB-CONTRABASS SAX.
