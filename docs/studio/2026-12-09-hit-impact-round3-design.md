# Hit impact, round 3: design (2026-12-09)

Status: approved by Aedan (2026-12-09 02:41Z, "Approve") and built in `bf-picture/src/bold/hits.rs`. Follows `2026-12-05-hit-impact-design.md` (D1 D2 D8 D9 I2 B2 A1 K2, built in
`bf-picture/src/bold/hits.rs`).

## Why

Aedan, 2026-12-09 01:17Z: "Review the additions made by the recent hit impact improvements and brainstorm ways to
make them better, including any new ideas."

The hit effects were built before the fight rework (brains, 1000 HP shown, rope slams, dodges, blocks). Measured in
12 rework fights (2,872 hits, hits x0.45):

- In 8 of the 11 fights that end in a K.O., the K.O. number lands on the hit before the finishing hit, and the
  finishing hit gets no number.
- Number sizes still use the old cuts (1.6 and 6 engine HP): 94% of numbers are the smallest size, none is heavy,
  about 2 are CRIT! in 12 fights. The pops (crowd flashes, shake, bar crack) take their size from each fighter's
  look instead, and are heavy from 0 times a fight (Organ v Synth) to 69 (Oboe v Trumpet).
- The white flash hides the fighter, numbers are pale on the pale floor, gold marks finished runs of taps, the HP
  ring is 2 px wide, and a K.O. by a small hit reads "-8".

## What Aedan picked

From the page https://claude.ai/artifact/M45uJtCui3A6wxnSLaH4St (26 ideas, each a real clip next to today; source in
the project files under `ballfight-studio/hit-impact/round3/`). His words, 2026-12-09 02:36Z:
"HF1 HF2 HF3 HC2 HN2 HN3 HR1 HA1 HA2 HK1 HK2 HX1 HX2".

- **HF1, K.O. number on the right hit.** The K.O. number lands on the hit that ends the fight.
- **HF2, one scale for hits.** Each fight is measured against its own hits. Numbers, CRIT!, crowd flashes, shake,
  squash and bar crack all use the same sizes, and a heavy blow comes at most once every 2.5 s.
- **HF3, the flash keeps the fighter.** The hit flash is a half-white wash with a white rim, not a blank disc.
- **HC2, hitter's edge.** White digits with a thick edge in the hitter's colour and a dark line outside it. Only
  heavy numbers are gold.
- **HN2, rope slams named.** A small gold `ROPE SLAM` tag over the number of a rope slam's damage.
- **HN3, combo tiers.** A combo's `N HITS` line steps up and turns gold at 5 hits, and red-orange with a flare at
  10 hits.
- **HR1, bolder ring.** The HP ring is thicker and sits off the ball. The piece a hit takes flashes white, turns
  red and drains away over half a second.
- **HA1, crowd flashes scale.** A few camera flashes on a solid blow, many on a heavy one, a storm for 1.6 s at
  the K.O.
- **HA2, ropes shudder.** A heavy blow anywhere shakes all four ropes.
- **HK1, K.O. number counts the finishing run.** `-65` with `8 HITS` under it instead of `-8`.
- **HK2, ring shatters.** The loser's HP ring bursts into pieces with the ball. The winner's ring turns gold and
  pulses.
- **HX1, DODGE tag** and **HX2, BLOCK tag.** A small word over a fighter that dodges or blocks.

Ideas he saw and left out: HC1, HP1, HP2, HP3 (numbers stay where they are today), HN1, HN4, HR2, HR3, HI1 to HI5.

## Goals

- The number, the word and the show round a hit agree on how big the hit was, in every pairing.
- Big moments are rare enough to mean something. Gold and the heavy show are earned.
- Rework events a viewer cannot read today (rope slam, dodge, block) are named.

## Non-goals

- The fight. Nothing in `bf-sim`: no damage, timing, sound or balance change. Picture only.
- Classic. Every classic frame stays byte for byte what it is.
- Where numbers sit. Placement and the number of numbers stay as built in round 1.
- New sounds.

## Anti-goals

- A tag on every block or dodge in a fight that has 70 of them.
- The K.O. storm tripping the flash check (a quarter of the frame changing).
- A finished combo's text growing when it ends (Aedan, 2026-12-06). HN3 steps up only while the combo is going.

## Approaches

1. **Build the picks properly inside the round 1 code (picked).** `HitFx` already works every number out once from
   the hit events. The scale (HF2) becomes one small type worked out in the same pass and handed to the shared
   pops, so numbers and pops cannot disagree again. Each other pick is a change where its round 1 part already
   lives.
2. Keep the try-out code and remove the switch. Rejected: the try-outs hold 26 ideas behind an environment
   variable, 13 of them not picked, and were written to be filmed, not kept.
3. Move the sizes into `bf-sim` as part of the hit event. Rejected: it changes recordings and every fight's
   replay hash for a picture-only matter.

## How the picks fit together (my calls)

1. **The scale (HF2).** Per fight, from its damaging hits. A blow is one fighter's hits on the other that land
   within 1/60 s. With `q(f)` the blow damage at that fraction of the fight's blows, in engine HP:
   `floor = max(1.5 x median, 0.5)`, `solid = max(q(0.65), 0.6)`, `heavy = max(q(0.96), floor)`,
   `crit = max(q(0.985), 1.25 x floor)`. A blow is a heavy candidate if its fighter's look calls it heavy or its
   damage is at least `heavy`. Candidates are taken biggest first, and one is heavy only if no heavy blow already
   stands within 2.5 s of it. The others become solid. In the 12 fights this gives 1 to 16 heavy blows a fight.
   A number's size is the larger of its total against the fight's number totals (solid from `q(0.55)`, heavy from
   `q(0.92)`) and its biggest blow's size. CRIT! needs `crit` and the round 1 rule (3 times the hitter's usual).
   Old fights (no `rework` rule) use the same scale, since it is measured per fight.
2. **Finding the finishing hit (HF1).** By the order of events: the last damaging hit on the loser at or before
   the `ko` event. No comparing of rounded times. The same in `bold/shared.rs` for the pops.
3. **Colours (HC2) and what gold means now.** Every number: white digits, hitter's colour edge, dark outer line.
   Gold digits only on a heavy number. This changes the round 1 rule that every finished combo turns gold: a
   finished combo's total is gold only if it is a heavy total, and it never grows when it ends. CRIT! and the K.O.
   number keep their red.
4. **Combo tiers (HN3).** The `N HITS` line is white under 5 hits, gold and one size up from 5, red-orange with a
   short flare from 10. It keeps its tier and size when the combo ends.
5. **K.O. number (HK1).** When the finishing hit is part of a run of 2 or more hits (round 1's combo rule), the
   K.O. number shows the run's total with `N HITS` under it. The run's own number stops when the K.O. number takes
   over.
6. **HP ring (HR1 and HK2).** Radius 5 px outside the ball, 4.4 px wide (at 360). The lost piece: white for two
   frames, then red, draining over 0.5 s. Round 1's flung piece stays. At the K.O. the loser's ring bursts into 14
   arcs that fly out, and the winner's ring turns gold and pulses until the WINS card.
7. **Crowd (HA1).** 7 flashes on a solid blow, 56 on a heavy one (as today), 190 spread over 1.6 s from the K.O.
   The storm is checked against the flash check on three fights before merging and thinned if it comes near.
8. **Ropes (HA2).** A heavy blow adds a rope shake on all four sides, the same shake a fighter hitting a rope
   makes, a little under a fighter thrown at one (speed 2.4).
9. **Tags (HN2, HX1, HX2).** `ROPE SLAM` in gold, size 1, above its number. `DODGE` in white and `BLOCK` in
   ice blue, size 2, over the fighter for 0.55 s. A fighter shows at most one DODGE and one BLOCK every 1.5 s:
   Trumpet v Clarinet has 34 dodges and shows about 15 tags, Organ v Synth has 70 blocks and shows about 6.
10. **Bold only**, times in seconds, and `picture.hit_fx = false` still turns all of it off, as in round 1.

## Where it goes

- `bf-picture/src/bold/hits.rs`: the scale, the finishing hit, colours, tiers, the K.O. number, the ring, the
  tags, the crowd.
- `bf-picture/src/bold/shared.rs`: pops take their size from the scale and find the finishing hit the same way.
- `bf-picture/src/ring/mod.rs`: the rope shake on heavy blows.
- `docs/studio/bold-effects.md` and `HANDOFF.md`: what changed.
- The try-outs are a reference only: `ballfight-studio/hit-impact/round3/tools/hit-lab-tryouts.patch`.

## Tests

- The scale: a made-up fight's blows give the expected cuts, and no two heavy blows stand within 2.5 s.
- The finishing hit is found when the hit's rounded time is above the K.O. time (the bug's case).
- The K.O. number carries the run's total and count.
- A tag limit test: 10 blocks in a second give one tag.
- Classic frames unchanged. Bold reference frames are renewed where the picture changes on purpose.

## Left to the builder

Exact pixel sizes and timings beyond the numbers above, how the ring pieces fly, and the flare's shape. The
try-out clips on the page are the target look.

## After approval

Build on a branch off the build branch, check with frames from the same four fights as the page, merge into the
build branch. No install unless asked.
