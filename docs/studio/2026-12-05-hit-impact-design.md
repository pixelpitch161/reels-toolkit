# Hit impact: design (2026-12-05)

Status: approved by Aedan (2026-12-05 23:49Z, "Approve") and built in `bf-picture/src/bold/hits.rs`.

## Why

Aedan, 2026-12-04 05:53Z: "Brainstorm damage numbers and other ways to make hits more impactful". About half of
viewers watch with the sound off, so a hit has to read from the picture alone.

Measured in five real fights (558 hits): 71% take under 1.6 HP, 28% take 1.6 to 6 HP, and only 6 hits (about one
a fight) take 6 HP or more. The biggest took 15 HP. A number on every hit would mostly read -1 or -2, which is
why fast hits add up into one number (D2).

## What Aedan picked

From two idea sheets of loops drawn on real 1.14 frames: round 1 https://claude.ai/artifact/1UiMFY3LfA4WxXgm3TSBaN
and round 2 https://claude.ai/artifact/VRToky9iLQgsLXdmQ6TH4F (source in the project files under
`ballfight-studio/hit-impact/`). His words, 2026-12-05 23:46Z: "D1, D2, I2, B2, A1, K2 / D8, D9".

- **D1, pop-up numbers.** Every hit's damage jumps off the ball that was hit and fades in about 0.65 s. A tap
  (under 1.6 HP) is a small white number, a solid hit a bigger one in a pale version of the hitter's colour, and a
  heavy hit (6 HP or more) a big gold one that shakes.
- **D2, combo total.** Hits by one fighter on the other less than 0.4 s apart add up into one number that swells
  with every hit. When the run ends it slams gold with the hit count under it (`-14` and `8 HITS` for a drum roll).
- **D8, HP ring on the ball.** A thin ring round each ball shows its HP all fight. A hit tears its piece of the
  ring off and flings it away.
- **D9, CRIT!** A hit of at least 3 times the hitter's usual hit (its median hit of this fight) and at least 4 HP
  gets a red CRIT!, its number in red, and a small `NX USUAL` line.
- **I2, white flash.** The ball that was hit turns white for one frame (two on a heavy hit), then flickers in the
  hitter's colour.
- **B2, bar jolt and crack.** The hit fighter's half of the HUD jolts down and back, more for bigger hits. A heavy
  hit also cracks its HP bar for a second.
- **A1, camera flashes.** A heavy hit sets off a scatter of camera flashes across the crowd over about 0.3 s.
- **K2, K.O. blow.** During the K.O. freeze, the finishing hit's number slams in big and red, and the loser's HP
  bar shatters into pieces that fall away.

Ideas he saw and left out: D3 to D6, D7, D10, I1, I3 to I14, B1, B3, B4, A2 to A5, K1, K3 to K7.

## Goals

- Every hit shows what it took, readable on a phone with the sound off, without covering the fighters.
- The rare big hits and the K.O. stand out from the many small ones.

## Non-goals

- The fight. Nothing in `bf-sim`: no damage, timing, sound or balance change. Picture only.
- Classic. Every classic frame stays byte for byte what it is (the reference frames depend on it).
- New sounds for these effects.

## Anti-goals

- Clutter: a stack of `-1`s over a fast hitter. That is what D2 is for.
- Numbers on top of the move banners, the HUD or the K.O. and WINS! captions.
- A full-screen flash. Nothing here may come near the flash check (a quarter of the frame changing).

## How the picks fit together (my calls)

1. **One number per hit, by priority.** Each hit shows at most one number: the K.O. blow (K2) first, then CRIT!
   (D9), then a combo run (D2), otherwise the plain pop-up (D1). A crit inside a combo ends that combo's number and
   pops on its own.
2. **Where numbers go.** Beside the ball that was hit, on the side away from the hitter, a little above it, kept
   inside the safe zone and clear of the side banners and the HUD (pushed down or sideways if they would touch).
3. **Sizes.** The game's own 5x7 pixel font with its dark outline: tap 2x, solid 3x, heavy 4x, combo end and crit
   one size up, K.O. blow 6x. Numbers are rounded, never below 1. Blocked hits (shields) show no number; the S9
   shield flare already marks them.
4. **The HP ring (D8)** sits just outside the ball, thin (2 px at 360), in the fighter's colour over a dark well,
   drawn under the haste, shield and status marks so those stay readable. It fills clockwise from the top. It is
   hidden while the VS card's balls are in play and on the loser after the K.O. (the ball shatters anyway).
5. **The white flash (I2)** is limited to one per ball every 0.1 s, so a drum roll flickers instead of strobing.
6. **The bar jolt (B2)** moves only the hit fighter's half of the HUD: 2, 3 or 6 px (at 360) for a tap, solid or
   heavy hit, settling in about 0.25 s.
7. **Times are in seconds**, so the 60 fps option shows the same effects, only smoother.
8. **Bold only.** All of it is part of the bold effects (`p.bold`), drawn by the ring like S4, with nothing to do in
   any fighter's look. A new fighter gets it for free.
9. **An off switch in the fight file only**: `picture.hit_fx = false` turns all eight off for one fight. No new
   control in the app. If you want a switch on a screen, say so.

## Where it goes

- `bf-picture/src/bold/hits.rs` (new): the numbers (D1, D2, D9, K2) worked out once from the hit events into
  `Shared`, and their drawing; the ring (D8); the flash (I2); the crowd flashes (A1).
- `bf-picture/src/ring/hud.rs`: calls `bold_hits_hud` after `fight_hud` for the bar jolt and crack (B2) and the
  shattering bar (K2), behind `p.bold`.
- `bf-core` fight file: the optional `picture.hit_fx` key.
- `docs/studio/bold-effects.md`: the table of what the ring does for every fighter gets the new rows.

## Checks

Unit tests for the parts that can be pinned: the priority of numbers, combo grouping at 0.4 s, the crit rule, the
flash limit, and that classic frames are unchanged. Then a bold render of a few fights (one with a heavy hit, one
with a drum roll or other fast run, the K.O.) at 30 and 60 fps, judged by eye, with stills sent to Aedan. Tests run
on the PC or in the cloud, whichever is faster. Build through to merge into the build branch without stopping; no
install unless asked.

## As built

- A number follows the ball that was hit while it shows. Hits landing together count as one hit in `N HITS`, and
  hits landing together with the finishing hit join the K.O. number.
- A run's number stays in a pale version of the hitter's colour while it grows and turns gold only when it ends.
  It does not grow when it ends, and its `N HITS` line stays small (Aedan, 2026-12-06).
- Hits that `Look::bold_hit_size` silences still get a number (and tear the ring) but no flash, jolt or crowd flash.
