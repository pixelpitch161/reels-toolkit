# Soprillo Sax: design

A new fighter, designed to the rework standard from the start (a brain of its own, 1000 HP). Aedan picked its
mechanics on page 1 (2026-12-09 04:01Z: "QA3 QS1 QB2 QU1 QL1 QK1", then 04:38Z: "QV3 QL5") and its looks on
page 2 (06:20Z: "JA2 JS1 JB3 JU3 JV1 JL2 / For Small World, it should go in circles in the small arena without
getting blocked/caught on the ropes or enemy. / For 33 Centimeters, it needs to go much faster, or at least
have the illusion of going much faster. I'm talking dozens of bounces", and 06:45Z on the jab: "Maybe instead
of jabbing, it occasionally teleports and uses the afterimages for that so it looks correct"). Every pick and
all three changes are built
as working try-outs in the real engine and were filmed as real fight clips, so this design is short: it says
which try-outs become the real fighter and what is still to be made.

## What the Soprillo Sax is

The smallest saxophone: 33 cm long, an octave above the soprano. A tiny, quick fighter that never stands
still and makes the ring, and the enemy, small. Ball colour canary yellow (255, 255, 0) (QK1).

- **Style: Flyweight (QS1).** In and out on two beats. **Changed as asked:** the jab is now a teleport. About
  once every four beats, from a little way off, it is gone from where it stood and stands on the far side of
  the enemy, cutting it on the way through for the jab's damage. It only goes when the way there passes through
  the enemy and there is room to land, 5 to 9 times a fight.
- **RUN RINGS (QA3), the main attack.** It laps the enemy and leaves a line behind it. The drawn part is a
  fence the enemy cannot cross. When the ring closes it snaps shut in one big hit.
- **Comes right back (QB2).** Knocked into a rope, the rope fires it straight back at the enemy.
- **Level 2, YOUR OWN SIZE (QU1).** The enemy is shrunk for 8 beats.
- **Level 3, SMALL WORLD (QV3).** The ropes close to a small ring, 38% of the floor, for 8 beats, and the ropes
  are live. **Changed as asked:** while they are closed the Soprillo runs a lap of the small ring every beat.
  It is held on its circle, so neither the ropes nor the enemy can stop or catch it. Each time it passes the
  enemy it clips it for 5 of 1000 and knocks it toward the live ropes, 4 to 6 times a use.
- **Low health, 33 CENTIMETRES (QL5).** It becomes a speck for 8 beats and bounces off the ropes through the
  enemy. Every pass leaves a mark, and at the end all the marks go off in one tally hit. **Changed as asked:**
  it flies three times as fast, 36 to 50 bounces a use (three times as many as before) and 25 to 43 passes through the enemy.
  Each mark is worth less, so one use still takes about 28% of the enemy's health (21 to 35% against the six
  test rivals), most of it in the tally.

Looks: Live wire for RUN RINGS (JA2), Afterimages for the teleport (JS1), Comet for Comes right back (JB3), Under
glass for YOUR OWN SIZE (JU3), Lights out for SMALL WORLD (JV1) and Long exposure for 33 CENTIMETRES (JL2), as
in the four clips at the top of the looks page. New with the changes: the afterimages stand along the way the
teleport went and fade one after the other, with a fold of light where it left, a pop where it lands and a
white cut through the enemy; the circling Soprillo trails a
canary streak round the small ring and cuts a white slash through the enemy each time it clips it, and Long
exposure lets only its newest lines glow so that dozens of lines stay a coloured web instead of turning white.
No look flashes the whole screen white.

## What is still to be made

The try-outs fight and draw already. A real fighter also needs:

- **Its own voice.** The try-out borrows the Soprano Sax voice. The build gives it a voice of its own, made
  from how the horn works (a very short, narrow conical tube, a tiny reed and mouthpiece with the octave key in
  the mouthpiece itself, a bright and piercing tone that is hard to keep steady at the top), with all its
  playing techniques open in Play. Every special move plays its own notes, as in the clips.
- **Its model**, made on the PC from real photos of the Eppelsheim Soprillo, with the photos saved beside it.
- **Its panel on the VS card**, and its texts in the app (what each move does). The level 3 move is named
  SMALL WORLD on the fight screen (the try-out still shows the old name there).
- **Its place in the roster**: offered in the app, counted in the tests, and its line in the Windows picture
  check.

## How it is built

- The picked try-outs move out of the workbench into the fighter's own brain, look and sound files. The try-out
  switches, the ideas that were not picked (EARWORM, POCKET ROCKET, Pest, Dart and freeze, Pocket size, EARS
  RINGING, OCTAVE LEAP, THE WHOLE FAMILY, WIND-UP TOY, HELIUM, ON REPEAT, the other versions of 33 CENTIMETRES,
  WALTZING, DAVID AND GOLIATH, the other colours) and the twelve looks that were not picked are removed. The
  clip tool and the stage directions stay for the next fighters' pages.
- It exists only as a rework fighter. There is no old-style version of it to keep working.
- The Sub-contrabass Sax was approved first and touches the same shared lines (roster counts, the Windows
  picture check). The Soprillo Sax merges after it and redoes those lines on top.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) write the fighter from
scratch against this design, (3) ship it as it is, behind the try-out switch. Chosen: 1. It is the code Aedan
watched, so the merged fighter looks and plays like the clips. 2 risks drifting from what was picked, and 3
leaves a test switch and a borrowed voice in real fights.

## Balance (ground rule GH5)

With the full picked set it wins 50 of 60 even fights against the six test rivals: 10 of 10 against the
Trumpet, the Violin, the Piccolo, the Bass Drum and the Clarinet, and 0 of 10 against the Harp. That is too
strong. After the build every pairing is checked with `ballfight pairs`, and damage is tuned down until it wins
between 35% and 65% against the rest of the roster. The check is lenient, as for every new fighter.

## Checks

- Tests for the brain: the teleport lands inside the ropes on the far side of the enemy and cuts it once, the
  fence of RUN RINGS stops the enemy and the closed ring hits once, a rope fires it
  back, YOUR OWN SIZE ends after 8 beats, SMALL WORLD opens again and the Soprillo keeps circling while it is
  closed whatever is in its way, 33 CENTIMETRES only fires at low health, bounces at least 30 times and ends in
  one tally hit.
- `ballfight specials` hears every special move.
- Fights made before this build replay to the same result.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No change to any other fighter.

## My calls (say so if any is wrong)

- The 0 of 10 against the Harp is left for the roster-wide balance pass to judge. If it stays at 0 after
  tuning, I will say so with the numbers and propose one change instead of adding a move you did not pick.
- The numbers (speeds, reaches, timings) are the ones in the clips you watched. Only damage moves in the
  balance pass.
- While it circles in SMALL WORLD it does not start RUN RINGS or teleport. The clips on the way past are its attack for
  those 8 beats.
- The name on screen is SOPRILLO SAX.
