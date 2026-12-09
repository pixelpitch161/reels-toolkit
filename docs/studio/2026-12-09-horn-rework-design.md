# French Horn rework: design

The fourth fighter of the fighter-by-fighter rework, after the Tuba, the Euphonium and the Flute. The Horn was
done in a new way at Aedan's ask (2026-12-09 06:55Z): first the standard attack alone, with its way of moving
built in and its effects finished, then the specials built on it. He picked the attack on the round 2 page
(14:24Z: "RA1") and the specials on the round 3 page (15:11Z: "RS1 RR2 RF1 / Final Flick should be renamed"),
and chose the new name on a card (15:11Z: FLASHOVER). Every pick was built as a working try-out in the real
engine and watched as real fight clips with sound, so this design is short: it says which try-outs become the
real French Horn and what changes on the way.

## What the French Horn becomes

- **Standard attack: the flamethrower (RA1).** The bell breathes fire for three beats, then takes one beat of
  breath. The jet reaches about three units and does about 8 of 1000 every sixteenth to anyone in it, who keeps
  burning for a beat after. The stream leans on whoever is in it. The bell turns slowly (120 degrees a second)
  while it burns, so getting round the side of the jet is the answer.
- **How it moves (part of RA1).** It stands off at the length of its flame and walks the jet onto the enemy.
  While it takes its breath it circles away.
- **STOPPED HORN: backdraft (RS1).** The hand goes into the bell and the jet is shut. For two beats the pressure
  builds while the bell slowly follows the enemy; halfway through it locks. Then it all comes out at once: a
  cone of fire out to 4.3 units that hits for 150 and throws the enemy into the ropes (40 more if they hit
  one). The floor shows the cone the whole time and flashes when it locks.
- **HORN RIP: rocket rip (RR2).** Three straight dashes from rope to rope at full speed, bell backward like a
  rocket. Each locks its line on the enemy, shows it as a red dashed lane, waits most of a beat, then goes.
  A hit rams for 70 and knocks the enemy aside; each dash leaves a trail of fire on the floor for three beats.
- **FLASHOVER (RF1), renamed from FINAL FLICK.** The low-health move. The ropes catch fire from the corners,
  then the whole floor burns from the ropes inward. Only a circle in the middle is safe: it shrinks from 4.4
  to 1.45 over four beats and holds for four. Anyone outside it burns for 11 every sixteenth. The Horn walks to
  the middle and hoses the enemy out of the safe circle.

The looks and the sound are the ones in the clips: the jet that snakes and lights the floor and both fighters,
embers, wavering air and a floor that glows then scorches; the flames and smoke licking round the stopped bell
and the wave of fire; the afterburner's jet, trail and rope sparks; the fire running along the ropes and the
sea of flames round the lit circle. Every special plays its own notes and noise as in the clips, and the
flamethrower's held note stops when the jet does.

## How it is built

- The reworked Horn is **form 2**. Fights made before keep their own rules and replay exactly as they did. New
  fights in the app get form 2 once this merges.
- The picked try-outs move out of the workbench into the Horn's own brain, look and sound files: RA1 from
  `brain/horn2.rs` and `fighters/horn/lab2.rs`, the three specials from `brain/horn3.rs` and `lab3.rs`, the
  sounds from `sound.rs` (`lab2`, `lab3`). The rocket rip draws and sounds through the afterburner's events, so
  that part of the RA2 code comes along. The try-out switches (the `lab` codes), the ideas that were not picked
  and today's echo rings are removed for form 2. The clip tool, the stage directions and the effects kit
  (`fighters/horn/vfx.rs`) stay.
- **The new name.** The low move is shown as FLASHOVER in form 2 fights: on its side banner, the stats panel,
  the VS card and anywhere else the move's name shows, and in the composer's list of the Horn's moves. Old
  fights keep FINAL FLICK, so they replay as they were. STOPPED HORN and HORN RIP keep their names. The three
  descriptions in the app are rewritten to say what the moves now do.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) rewrite the Horn from
scratch against the design, (3) leave it behind the `lab` rule. Chosen: 1, as for the Tuba, the Euphonium and
the Flute. It is the code Aedan watched, so the merged Horn looks and plays like the clips; 2 risks drifting
from what was picked, and 3 leaves a test switch in real fights.

## Re-balance (ground rule GH5)

Today's Horn wins 60 of 60 even fights against the six test rivals, in about 20 s. The picked set together
(RA1 with RS1, RR2 and FLASHOVER) wins 50 of 60: Trumpet, Violin, Piccolo, Bass Drum and Harp 10 of 10 each,
Clarinet 0 of 10, average fight 33 s. After the build its damage numbers are tuned until it wins between 35%
and 65% of its fights against the whole roster (`ballfight pairs --only HORN`), the rule the earlier builds
followed. Two things stay in view. The Clarinet beats every version of the flamethrower, so that pairing is
looked at by itself and reported. And a Horn that is winning seldom gets low, so FLASHOVER fired in about one
fight in five in this measurement; it will show more once the damage comes down, and the build reports how
often.

## Checks

- An old Horn fight replays to the same result as before.
- Form 2 tests: the jet fires three beats and rests one, reaches about three units and burns on; the backdraft
  shuts the jet for two beats, locks halfway and its cone does 150 and throws; the rocket rip dashes three
  times, each lane shown before it goes, rams for 70 at most once a dash and leaves a fire trail; FLASHOVER
  only comes at low health, its safe circle shrinks from 4.4 to 1.45 and only burns those outside it; the low
  move is named FLASHOVER in a form 2 fight and FINAL FLICK in an old one.
- `ballfight specials --only HORN` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No other fighter changes. The Horn's colour design H18 is built in its own thread (PR #66) and is
not touched here.

## My calls (say so if any is wrong)

- The numbers are the ones in the clips you watched; only damage moves in the re-balance.
- FLASHOVER shows only in fights made after this merges, so an old video replays with the name it had.
- On the page the rocket rip used the round 2 afterburner's look (jet out of the bell, fire trail, sparks off
  the ropes) with red lanes before each dash. It keeps that look.
- The build runs in its own thread, as the earlier ones did, so the next fighter can start at once.
