# Euphonium rework: design

The second fighter of the fighter-by-fighter rework, after the Tuba. Aedan picked the attacks on the mechanics
page (2026-12-09 00:53Z: "ES3 EA1 EB1 EB2 EM1 EI1 EN2") and their looks on the visuals page (01:57Z: "LA2 LB3
LM1 LN2", with a second round asked for the switch; 02:38Z: "LI7"). Every pick was built as a working try-out
in the real engine and watched as real fight clips, so this design is short: it says which try-outs become the
real Euphonium and what changes on the way.

## What the Euphonium becomes

- **Style: Parade march (ES3).** It marches the square. It keeps to the ropes and goes from corner to corner,
  a step on the beat and a halt off it, and at each corner it turns toward whichever next corner is further
  from the enemy.
- **The shell: one big shell (EA1).** One shell every two beats in place of up to six small ones: 120 damage of
  1000, a wider blast and a hard knock. Its landing mark creeps after the enemy at a walk while the shell is in
  the air and locks half a beat before it lands. Every hit makes the next blast a little wider, every miss a
  little narrower.
- **Point blank (EB1).** When the enemy is close enough to touch as a shell comes due, the Euphonium does not
  lob. It fires the bell flat into the enemy's face: 60 damage, a throw across the ring, and a recoil that
  kicks the Euphonium back the other way.
- **Craters (EB2).** Every landing leaves a crater for six beats, seven at most on the floor. The enemy wades
  through one at half speed, the Euphonium does not.
- **MARCHING ORDERS: the band marches in (EM1).** A rank of four marchers steps out of the ropes on the
  Euphonium's side and crosses the ring in four beats. Each one that walks into the enemy hits for 70 and
  shoves it along. One lane of five, the one furthest from the enemy, is left open.
- **IDENTITY CRISIS: the switch (EI1).** It lobs a bomb above its own head, 140 damage, and stands holding a
  rising note for two and a half beats. Half a beat before the bomb lands, the two fighters change places. A
  hit of 10 or more on the Euphonium while it holds the note calls the switch off, and the bomb then costs the
  Euphonium 70 if it does not get away.
- **NOT A TUBA: the big one (EN2).** Its low-HP move. One giant shell, four beats in the air. Its mark is two
  thirds of the ring across and follows the enemy exactly for nearly three beats, then locks with a beat and a
  quarter to get out. 400 damage in the middle, falling to 160 at the edge.

Looks: Molten brass for the shell, its mark and its craters (LA2), Dragon breath for the point-blank blast
(LB3), Full parade for the band (LM1), The great bell for the big one (LN2), Brass tubing for the switch (LI7).
Every special move plays its own notes and noises, as in the clips.

## The bomb in the switch (Aedan, 01:57Z)

"It should be more obvious that it lobs a bomb above itself (should at least go higher and maybe be
outlined)." As shown in the round 2 clips: the bomb goes far higher than a shell, hangs at the top, and is a
brass ball with a white and a dark outline, a burning fuse and a dashed line straight down to whoever is under
it. It is the same bomb with the same timing and damage as in the try-out; only the picture changes.

## How it is built

- The reworked Euphonium is **form 2**. Fights made before keep their own rules and replay exactly as they
  did. New fights in the app get form 2 once this merges.
- The picked try-outs move out of the workbench into the Euphonium's own brain, look and sound files. The
  try-out switches (the `lab` codes), the ideas that were not picked and the looks that were not picked
  (including the first three switch looks and LI4 to LI6) are removed for the Euphonium. The clip tool and the
  stage directions stay for the next fighters' pages.
- Ability names stay (MARCHING ORDERS, IDENTITY CRISIS, NOT A TUBA). Their descriptions in the app are
  rewritten to say what they now do.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) rewrite the Euphonium
from scratch against the design, (3) leave it behind the `lab` rule. Chosen: 1, as for the Tuba. It is the code
Aedan watched, so the merged Euphonium looks and plays like the clips; 2 risks drifting from what was picked,
and 3 leaves a test switch in real fights.

## Re-balance (ground rule GH5)

Today's Euphonium wins 1 of 60 even fights against the six test rivals. Each pick on its own, with the one big
shell, wins 41 to 48 of 60. The picks have not been measured together yet. After the build the set is measured
together and its damage numbers are tuned until it wins between 35% and 65% of its fights against the whole
roster (`ballfight pairs --only EUPHONIUM`), the rule the Tuba's build followed. One known hole stays in view:
the Clarinet beat every version except point blank, so the pairing with the Clarinet is looked at by itself.

## Checks

- An old Euphonium fight replays to the same result as before.
- Form 2 tests: the mark creeps and locks half a beat before the landing; point blank only fires when the
  enemy is in touch as a shell comes due; a crater slows the enemy and not the Euphonium and is gone in six
  beats; the band leaves the lane furthest from the enemy open; the switch changes the two places half a beat
  before the bomb lands, and a hit of 10 or more calls it off; the big one only fires at low HP and does 400
  in the middle and 160 at the edge.
- `ballfight specials --only EUPHONIUM` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No other fighter changes. The next fighter's pages go on in parallel.

## My calls (say so if any is wrong)

- The numbers are the ones in the clips you watched; only damage moves in the re-balance.
- The bomb's higher flight is picture only, so the switch plays exactly as in the try-out.
- Brass tubing keeps its three valves as the count, as in the round 2 clip.
- The build runs in its own thread, as the Tuba's did, so the next fighter's first page can start at once.
