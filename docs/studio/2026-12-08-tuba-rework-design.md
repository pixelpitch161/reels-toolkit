# Tuba rework: design

The first fighter of the fighter-by-fighter rework. Aedan picked the attacks on the mechanics page
(2026-12-08 21:51Z: "TS2 TA1 TA2 TO1 TB2 TU3 TX2") and their looks on the visuals page (22:58Z: "VG2 VO3 VB1
VU3", 23:31Z: "VA4"). Every pick was built as a working try-out in the real engine and watched as real fight
clips, so this design is short: it says which try-outs become the real Tuba and what changes on the way.

## What the Tuba becomes

- **Style: Bouncer and Heavyweight (TS2, TX2).** It walks the enemy to the ropes and spits what it swallows
  into the nearest rope. Small knocks bounce off it, at most once a beat, and anything heavy still sends it
  flying. Its footfalls mark the floor.
- **The swallow, done right (TA1).** A two-beat breath that drags the enemy in from across the ring, inside a
  cone 40 degrees to either side of the bell, then a hard straight spit.
- **The gust (TA2).** A breath that catches nobody still fires: the pah blows the enemy back into the ropes.
- **OOMPAH: the rampage (TO1).** Eight beats of wind-up and charge, one charge every two beats.
- **BRASS WALL: the brass pen (TB2).** A ring of brass round the enemy for six beats. A door opens on the
  Tuba's side only while it breathes in.
- **SUBSONIC: the belly flop (TU3).** Under 250 HP it leaps and comes down on the enemy.

Looks: Wind tunnel for the breath (VA4, with the Cyclone's gulp, spit and landing), Brass shout for the gust
(VG2), Brass meteor for the rampage (VO3), Portcullis for the pen (VB1, with its iron slam), Subsonic boom for
the flop (VU3), and the Heavyweight's clank and footfalls. Every special move plays its own notes, as in the
clips.

## The wall fix (Aedan, 23:31Z)

Today in the try-out, when the Tuba spits the enemy at a rope it is already standing close to, the enemy has no
room: it bounces off the Tuba instead of the rope, flies back across the ring, and the big impact with its
shockwave only happens on the far wall. Change: the big impact always lands on the rope the Tuba throws the
enemy at. If the enemy is already against that rope when it is spat, the impact happens there at once, and the
far wall is then an ordinary bounce.

## How it is built

- The reworked Tuba is **form 2**. Fights made before keep their own rules and replay exactly as they did.
  New fights in the app get form 2 once this merges.
- The picked try-outs move out of the workbench into the Tuba's own brain, kind and look files. The try-out
  switches (the `lab` rule and its codes), the ideas that were not picked and the looks that were not picked
  are removed for the Tuba. The clip tool and the stage directions stay for the next fighters' pages.
- Ability names stay (OOMPAH, BRASS WALL, SUBSONIC). Their descriptions in the app are rewritten to say what
  they now do.

Approaches considered: (1) promote the try-out code as it is and strip the switches, (2) rewrite the Tuba from
scratch against the design, (3) leave it behind the `lab` rule. Chosen: 1. It is the code Aedan watched, so the
merged Tuba looks and plays like the clips; 2 risks drifting from what was picked, and 3 leaves a test switch
in real fights.

## Re-balance (ground rule GH5)

With these picks the Tuba wins about 47 of 60 even fights against the six test rivals, where it won 2 before.
After the build its damage numbers are tuned until it sits near half against those six, then every pairing
with a Tuba is checked with `ballfight pairs --only TUBA`. The same check is repeated after each later fighter.

## Checks

- An old Tuba fight replays to the same result as before.
- Form 2 tests: the breath catches inside its cone and not outside it, the spit's big impact lands on the rope
  it was thrown at (both with room and without), the pen's door opens only during a breath, the flop only
  fires under 250 HP, small knocks are shrugged off at most once a beat.
- `ballfight specials --only TUBA` hears every special move.
- `cargo fmt`, clippy, the `no_std_maths` test and the app's engine tests before the merge.

## Not in this build

No install. No other fighter changes. The Euphonium's pages go on in parallel.

## My calls (say so if any is wrong)

- The Wind tunnel keeps the Cyclone's swollen Tuba, spit and landing, as shown in the round 2 clips.
- The numbers are the ones in the clips you watched; only damage moves in the re-balance.
- The carried-over fix for the stray "forms" and "rework" lines in a new fight's rule list goes in with this
  build.

## As built (Dec 9)

Built as designed (`bf-sim/src/brain/tuba.rs`, `bf-content/src/fighters/tuba/form2.rs` and `form2_ink.rs`,
`TubaSound::form2`). One call on the re-balance: "near half against those six" and ground rule 9 ("wins between 35%
and 65% against the other 45") could not both hold. With the try-out damage numbers times 1.15 the Tuba won half
against the six rivals (60 of 120) but 81% of its fights against the whole roster. The build follows the ground
rule: damage times 0.85, 63% against the roster, 22 of 120 against the six (20 of them against the Bass Drum).
