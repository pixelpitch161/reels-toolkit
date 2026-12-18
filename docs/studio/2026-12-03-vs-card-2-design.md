# The bold VS card: design

Date: 2026-12-03. Status: waiting for Aedan's approval. Thread: "Brainstorm a more interesting intro VS card".

Idea page with the moving sketch of this card ("Your card", top of the page):
https://claude.ai/artifact/Q7SJ9G7bUopcW5TKH7qq99
Sketch source: `/mnt/project-files/ballfight-studio/vs-card/` (`ideas.js`, function `pick`).

## Why

Aedan asked for a more interesting intro VS card. Today's card reads well, but nothing on it moves between the
three slams: the balls sit still, the panels are flat and the doors slide away. The card is the first two seconds
of every video and its cover picture, so it is the hook.

Aedan picked from sixteen sketched ideas: **C1, X1, X3, X5, X6**.

## What Aedan picked

- **C1 Same card, louder.** Today's layout and beat order. Each ball flies in and bounces to a stop as its name
  slams, a shockwave runs through its panel, the crack races to both edges spitting gold sparks, and on beat 4 the
  balls lunge at each other.
- **X1 The card shatters.** The card breaks like glass and the pieces fall away, instead of doors.
- **X3 Live panels.** Each fighter's panel pattern drifts, flashes on every beat and catches a sweep of light.
- **X5 Balls drop into the ring.** The card's big balls shrink and land on the fighters' starting spots. No cut
  between card and fight.
- **X6 Camera punch.** The picture jolts closer on every slam, with a white flash on VS, and creeps in slowly the
  rest of the time.

## Goals

- All five picks in one card that reads as one piece, for all 45 fighters, with no work per fighter.
- The card keeps its length (bar 0, four beats), its beat order (left name, VS, right name, beat 4) and its
  layout, so the music, the title hits, the 3-2-1 countdown and the fight are untouched.
- The video still loops cleanly, and there is still a good still frame for the cover.

## Not goals

- No change to the fight, the sound, the balance, the HUD or the countdown.
- No new card layout, no new text on the card (nicknames X2 were not picked).
- No per-fighter content. Every fighter's existing colour, panel pattern, close-up ball and two-line or moved-ball
  opt-ins keep working.

## Would make it a failure

- Any existing fight file or golden frame drawing differently (the classic card must stay byte-exact).
- The card running longer than bar 0 or shifting a slam off its beat.
- Effects that look like a different art style. Engine 1's pixel look stays: no 3D, no smooth gradients or soft
  glows that the rest of the picture does not have.
- A render check that can stop a render (standing rule: checks fix or note, never stop).

## Approaches considered

1. **A second card behind the Bold look (chosen).** The fight file already has `picture.effects = "classic" |
   "bold"`, and the app writes `bold` for every fight it makes. The new card is drawn when a fight is bold; classic
   fights get today's card from today's code path, untouched. One switch Aedan already knows, no new setting, old
   videos re-render exactly, and the byte-exact port of `title.py` keeps its golden tests.
2. **Replace the card for everyone.** Simpler code, but every old fight file would re-render differently and the
   golden frames that pin the port to Python would have to be thrown away. Rejected.
3. **Effects laid over the finished classic card.** The camera punch and the shatter could be done to finished
   frames, but balls that fly in, panels that move and balls that leave the card cannot. Rejected: it only covers
   half the picks.

## The card, beat by beat

Times are in beats of bar 0 unless given in seconds. `beat` and `bar` come from the show's grid, as today.

| When | What you see |
|---|---|
| The whole card | Each panel's pattern drifts slowly, brightens for an instant on every beat, and a slanted band of light sweeps across it. The camera creeps in about 3.5% over the bar. |
| Beat 1 | The left name slams in as today. The left ball flies in from off the top left and bounces to a stop on its spot (about 0.18 s in the air, then a short squash and two small bounces). A shockwave of three rings spreads through the left panel from the name. The camera jolts in about 8% and settles in about 0.25 s. |
| Beat 2 | VS slams in as today, with a one-frame white flash and a camera jolt of about 12%. The crack runs from the middle to both edges in about 0.12 s, hot gold at first, throwing gold sparks along its length. |
| Beat 3 | The right name slams in. The right ball flies in from off the right edge and bounces to a stop. Shockwave through the right panel, camera jolt about 8%. |
| Beat 4 | VS pulses as today. Both balls lunge about 13 px (of 180, so about 26 px of 360) toward each other and back. |
| 3 beats + 0.10 s (where the doors start today) | A short flash, then the card shatters outward from the middle like glass: about 56 shards, each carrying its piece of the card picture, flying out, turning, falling and fading over about 0.4 s. The shards furthest from the middle leave a moment later. The names and VS break with the card. The two balls are not part of the glass: they stay whole and fall in an arc toward the ring, shrinking as they go. |
| Bar 1, beat 1 (the "3") | The balls land exactly on the fighters' starting spots at the ring's size, each with a small ring of dust, and from that frame on they are the ring's own fighters. |
| Last 0.30 s of the video | The shards fly back together over the ring (the shatter in reverse, no gravity), with empty moving panels on them, no balls. Then the left name falls in as a ghost exactly as today, so frame 0's slam is still the loop's reset. |

Notes on combining the picks (my calls, shown to Aedan on the page):

- C1 as sketched ended with the doors blown apart in a white flash. X1's shatter is the same moment, so only the
  shatter stays. There are no doors on the bold card.
- X5 as sketched had the balls ride out as the doors opened. With the shatter they drop out of the breaking card.
- The loop's end is the shatter in reverse instead of the doors shutting. The closing card carries no balls,
  because on frame 0 the left ball is still off screen and the right ball has not arrived.

## Constraints the builder must hold

- **Classic stays byte-exact.** `bf_picture::title` today is a port of `projects/ballfight/title.py` pinned by
  `tests/picture/title_frames.rs` and the reference frames in `reference/frames/flute_vs_trombone/title/`. Nothing
  a classic fight draws may change by a byte.
- **Selection.** Bold card when `ff.bold()` (the same test `PictureCtx::bold` uses), classic otherwise. No new
  fight file field. `title_lines`, `title_balls` and `middle` opt-ins apply to the bold card too.
- **Same public shape.** The ring asks the card for `door_offset(t) == 0.0` to know the card covers the HUD
  (`ring/frame.rs`), and `cover_frame()` for the cover (`bf-export/src/job.rs`, `bf-content/src/picture.rs`
  `title_preview`). The bold card must answer both: "covers the HUD" until the shatter starts, and a cover frame
  with both names, VS and both balls up and no jolt in progress (the last calm frame before beat 4's lunge is the
  natural one).
- **Timeline.** Everything is tied to the grid (`g.title`, `g.t_doors`, `g.t_close`, `g.beat`), so it holds at
  every tempo. The shatter starts at `g.t_doors.0`. The balls land at the start of bar 1.
- **Deterministic.** Same fight file, same frames. The shard layout and the sparks take their randomness from
  the picture's seeds (`picture.shard_seed`, `fx_seed`), not from the clock. Frames may be drawn from several
  threads at once, as today.
- **Pixel look.** The frame is 360 x 640. The camera jolt must not smear or shimmer the pixel art: scale with
  nearest-neighbour about the frame's centre (or draw the card's parts at the scaled size), never bilinear.
  Flashes and brightening are flat adds, sparks are 1 or 2 px squares, shard edges are hard.
- **Balls into the ring.** The falling ball must end on the same screen position and radius as the ring's fighter
  on that frame, through the ring's camera, and the ring must not draw its own fighters (or their HP numbers)
  under the card's balls before the landing frame, so there is never a double ball. The hand-over is the builder's
  to design; a cross-fade of a frame or two at landing is fine.
- **Safe zone.** A jolt briefly pushes the names past the safe zone. The safe zone check only notes; it must
  not fail or stop a render because of the card.
- **Windows only**, no new dependencies.

## Left to the builder

- Where the code lives (a sibling module beside the classic card, sharing `layout`, `panels`, `words`, `fx` where
  they can be shared without touching classic output).
- Exact curves, shard count and shapes, spark counts, dust ring, how the pattern drift tiles for each of the 45
  panel patterns (patterns are baked once per card today; a drift can be a scroll of a baked, wrapped pattern or a
  phase passed to the pattern, whichever keeps all 45 working without per-fighter edits).
- Render cost: the card is two seconds of video; anything up to roughly today's per-frame cost for the fight
  itself is fine.

## Testing (cloud only, only what changed)

- The existing classic title tests and golden frames pass untouched.
- New tests for the bold card: its timeline at two tempos (slams on their beats, shatter start, landing frame),
  `cover_frame` has all three words and both balls, covers-the-HUD answer, determinism (same bytes twice, and
  from two threads), opt-ins (`title_lines`, `title_balls`, `middle`) draw without error for a two-line name.
- Every roster fighter's bold card draws without error (one cheap frame each).
- By eye: a strip of stills and one short clip of bar 0 and bar 1 for Flute v Trombone and for one fighter pair
  with a two-line name, attached to the thread.

## After approval

Build in this thread on `claude/project-thread-cp071e` (branched from the build branch
`claude/project-thread-h102zt`), through to merge into the build branch. No install unless Aedan asks.
