# The bold VS card: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Draw the approved bold VS card (ball fly-ins, live panels, camera punch, shatter, balls that drop into the ring) for fights with the Bold look, leaving the classic card byte-exact.

**Architecture:** `TitleCard` gains an optional `bold: Option<Box<bold::Bold>>`. With it, `draw_logged`, `door_offset` and `cover_frame` go to the new module `title/bold.rs`; without it nothing changes. The bold card reuses the classic parts (panels, close-up sprites, words, crack, slam effects) and adds its own on top. The ring turns the card bold when the fight is bold, hands it where the fighters stand at the start of bar 1, and hides its own fighters until then.

**Tech stack:** Rust 1.99.1, crates `bf-picture` (card, ring), `bf-content` (preview). No new dependencies.

**Spec:** `docs/studio/2026-12-03-vs-card-2-design.md`

## Global constraints

- A classic fight draws exactly as before: `tests/picture/title_frames.rs` and the classic unit tests pass untouched.
- Bold card when `ff.bold()`; no new fight file field. `title_lines`, `title_balls`, `middle` apply to it too.
- Everything hangs on the grid: `g.title`, `g.t_doors.0` (the shatter), `g.bar` (the landing), `g.t_close`, `g.dur`.
- Deterministic and `&self` only: shards and sparks from `picture.shard_seed` through a local hash, no clock, no interior mutability.
- Pixel look: whole-pixel shifts, nearest-neighbour sampling, flat adds, hard edges. No bilinear, no rotation of the whole picture.
- Windows only, tests in the cloud, only what changed.

## Review focus

- A tempo where beat 4 and the shatter crowd each other (200 BPM): the card must still draw every frame and land the balls on bar 1.
- A two-line name or moved balls (`title_lines`, `title_balls`): fly-in, lunge and fall use the layout's balls, not constants.
- A card without a landing (the app's preview, tests): no panic, the balls break with the glass.
- A ball close-up bigger than its box or partly off the frame during the fly-in and the fall: clipped, no panic.
- The last frames of the video: the reverse shatter ends whole, HUD hidden only once the card covers the frame.

## File structure

- Create `studio/crates/bf-picture/src/title/bold.rs`: the bold card's timeline, picture, shatter, falling balls, and its tests.
- Modify `studio/crates/bf-picture/src/title/mod.rs`: the `bold` field, `into_bold`, `is_bold`, `hides_fighters`, and the three dispatches. `lay_over`, `over`, `ease_in`, `ease_out`, `door`'s helpers become `pub(super)` where bold needs them.
- Modify `studio/crates/bf-picture/src/ring/mod.rs` (card creation), `ring/ball.rs` (`ball_on_screen`), `ring/frame.rs` (hide the fighters until the landing).
- Modify `studio/crates/bf-content/src/picture.rs`: the preview of a bold fight file is the bold card's cover frame.
- Modify `studio/docs/bold-effects.md` (or `docs/studio/bold-effects.md`, wherever it lives): one section on the card.

## Task 1: the bold card's switch and timeline

**Files:** create `title/bold.rs`; modify `title/mod.rs`.

**Interfaces (produced):**
- `pub struct Landing { pub at: (f64, f64), pub r: f64 }`
- `impl TitleCard { pub fn into_bold(self, seed: u64, landing: Option<[Landing; 2]>) -> TitleCard; pub fn is_bold(&self) -> bool; pub fn hides_fighters(&self, t: f64) -> bool }`
- in `bold.rs`: `pub fn door_offset(g: &Grid, t: f64) -> f64` (0 until `g.t_doors.0`; `OPEN_PX` scaled by the shatter's progress over `SHATTER_S = 0.5`; `OPEN_PX` after; over the last `g.t_close` it falls back to 0, reaching 0 at `g.dur - 0.10`), `pub fn cover_frame(g: &Grid) -> usize` (the last frame before beat 4: `ceil(3 * beat * fps) - 1`).
- `hides_fighters(t)`: bold, has a landing, and `t < g.bar`.

- [ ] Tests (`bold::tests`): `a_card_is_classic_until_made_bold`, `the_bold_card_covers_the_hud_until_the_shatter` (door_offset 0 before `t_doors.0`, above 0 after, `OPEN_PX` at `bar + 0.2`, 0 on the last frame; at 96, 132, 200 BPM), `the_bold_cover_is_before_beat_four` (words 0..=2 up at that frame, frame < `3 * beat * fps`), `fighters_hide_only_with_a_landing_and_only_before_bar_one`.
- [ ] Implement, run `cargo test -p bf-picture --lib title::`, commit.

## Task 2: the card before it breaks

**Files:** `title/bold.rs`.

**Interfaces (produced):** `impl TitleCard { pub(super) fn draw_bold(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64) }`, and inside the module `fn picture(&self, base: RgbF, t: f64, balls: bool, log) -> RgbF` (the whole card over `base`).

Values (pixels of the 360 x 640 frame; `ts` is the side's name slam, `g.title[0]` or `g.title[2]`):
- Panel drift: the baked panel sampled at a whole-pixel offset along the divider (`layout::dd()`), 36 px/s, the left panel one way and the right the other, centred on the middle of bar 0, mirrored at the frame's edges; the divider's bright edge (`|SIDE| < 2.2`) is re-laid after the shift. During the last `g.t_close` the offset is frame 0's.
- Beat flash: `+255 * 0.14 * exp(-(t mod beat) / 0.09)` on the panel. Name flash: `+255 * 0.30 * (1 - (t - ts) / 0.30)` for 0.30 s.
- Light sweep: a band 68 px wide (`+255 * 0.10`) and a second 16 px wide 92 px behind it (`+255 * 0.07`) over `x + 0.577 * y`, moving 380 px/s, the right panel's 340 px ahead, wrapping every 1040 px.
- Shock rings: three from the name's centre, 0.07 s apart, radius 20 to 400 over 0.60 s (ease out), 10 px wide thinning to 5, `+255 * 0.25 * (1 - k)`.
- Fly-in: from `(cx - 164, cy - 332)` (left) or `(W + 80, cy - 88)` (right) to the ball's spot in 0.18 s (`u * u`), then a bounce `-|sin(15 v)| * 18 * exp(-v / 0.14)`; not drawn before `ts`. From 2.0 s before the end no fly-in is drawn at all (the closing card has no balls).
- Lunge: from beat 4, `26 * sin(pi * min(1, (t - 3 beat) / 0.26))` px toward the other ball.
- Crack sparks: from VS's slam, at `u = 0.5 +- 0.1 i` (i = 0..4) along the divider, each 0.025 s later, 7 sparks each, speed 120 px/s spread 0.4 to 1.2, gravity 240, life 0.40 s, 1 or 2 px squares in `GOLD` (every third white). Landing sparks: 10 from under each ball at `ts + 0.18`, life 0.35 s, the fighter's colour.
- VS flash: `+255 * 0.5 * (1 - (t - t_vs) / 0.09)` for 0.09 s on the whole picture.
- Camera: nearest-neighbour zoom about (180, 320) by `z = 1 + level + sum of a * exp(-(t - t0) / 0.09)` with `a` = 0.08, 0.12, 0.08 on the three slams and `level` stepping to 0.012, 0.024, 0.035 on them. The classic shake stays.
- Pre-flash: `+255 * 0.45 * ramp` over the last 0.05 s before the shatter.

- [ ] Tests: `the_bold_card_is_deterministic_and_thread_safe` (two draws equal; `fn shared<T: Send + Sync>`), `a_ball_is_absent_before_its_name` (frame at `ts - 1/30` equals a draw with no ball in the right ball's box region vs. present at cover frame: compare the box's bytes differ), `the_panels_move` (two frames in the hold differ in a panel-only region), `the_bold_card_draws_at_every_tempo` (every frame of bar 0 and bar 1 at 96, 132, 200 BPM without panic), `two_line_names_and_moved_balls_draw` (a `Layout::new` with `title_lines` and `title_balls`).
- [ ] Implement, run the title tests, commit.

## Task 3: the shatter and the loop's reverse

**Files:** `title/bold.rs`.

**Interfaces (produced):** `struct Shard { tri: [(f64, f64); 3], c: (f64, f64), rot: f64, sp: f64, delay: f64 }`; `fn shards(seed: u64) -> Vec<Shard>` (4 x 7 jittered cells, jitter up to 26 px, two triangles a cell, 56 shards); `fn shatter(out: &mut RgbF, pic: &Rgb8, shards: &[Shard], v: impl Fn(&Shard) -> f64, grav: f64)`. `Bold` holds `frozen: Rgb8` (the card at `g.t_doors.0 - 1/fps`, without balls when there is a landing) and `bare: Rgb8` (the card at `g.dur - g.t_close`: panels only), both made in `into_bold`.

Values: a shard at progress `v` moves `(c - (180, 320)) * 1.6 * v * sp + (0, grav * v * v)`, turns `rot * v` (`rot` within +-2.5 rad), shrinks to `1 - 0.3 v`, fades `1 - v^3`, with a 1.2 px white edge at 0.8 once `v > 0`. Forward: `v = (t - t0 - 0.12 * delay) / 0.40`, `grav = 520`, `delay = dist(c, centre) / 800`. Reverse: `back = 1 - ease_out((t - (dur - t_close)) / (t_close - 0.10))`, `v = back * (0.6 + delay)`, no gravity; at `back = 0` the card is drawn whole with the ghost name, as the classic closing does. The arena under the card brightens from 0.55 to 1 over the first 0.30 s of the shatter (and the other way round at the end). Flash at the break: `+255 * 0.6 * (1 - (t - t0) / 0.12)`.

- [ ] Tests: `whole_shards_are_the_picture` (`shatter` at `v = 0` reproduces `pic` on every pixel), `the_shards_are_gone_by_the_landing_plus` (a frame at `t0 + 0.6` equals the frame under it), `the_last_frame_is_the_whole_card` (last frame: no pixel of the grey frame under it shows, door_offset 0), `the_shards_follow_the_seed` (two seeds, different shards; same seed, same).
- [ ] Implement, run, commit.

## Task 4: the balls drop into the ring

**Files:** `title/bold.rs`, `ring/ball.rs`, `ring/mod.rs`, `ring/frame.rs`, `bf-content/src/picture.rs`.

**Interfaces:**
- `ring/ball.rs`: `pub(super) fn ball_on_screen(&self, cam: &Cam, st: &BallState) -> ((f64, f64), f64)` (the first lines of `draw_ball`: world point at `R + lift`, projected; `rp = R * cam.f / z * scale`).
- `ring/mod.rs`: after `TitleCard::with_layout`, `if p.bold { card = card.into_bold(ff.picture.shard_seed, Some(landing)) }` with `landing[k]` from `p.camera(bar)` and `p.fighter(k, bar)`.
- `ring/frame.rs`: `if self.card.hides_fighters(t) { fs[k].vis = false }` right after `fs` is made.
- `bold.rs`: between the shatter and `g.bar`, each ball is drawn over the shards from where it was at the shatter to its landing: `gk = ease_in_out((t - t0) / (bar - t0))`, position lerped with an arc of `-60 * sin(pi * gk)` px, radius lerped, its close-up sprite resized nearest to `r / ball.r`. From `g.bar` for 0.30 s a dust ring at each landing: an ellipse ring (half-height 0.4 of its radius) growing from `r * 0.6` to `r * 2.4`, 2 px, white fading from 0.9.
- `bf-content/src/picture.rs` `title_preview`: bold fight files call `into_bold(seed, None)`; the preview stays the picture's cover frame card (its existing test).

- [ ] Tests: bold.rs `the_balls_fall_to_their_landings` (the frame before `bar`: the ball's ink edge lies within 3 px of the landing circle; at `bar` the card draws no ball); ring tests: `a_bold_fight_hides_its_fighters_under_the_card` (bold fixture: no `DrawnBall` before bar 1, both from bar 1) and `a_classic_fight_draws_as_before` (already pinned by the golden ring frames: run them).
- [ ] Implement, run `cargo test -p bf-picture` (ring and title) and `cargo test -p bf-content picture`, commit.

## Task 5: look at it, document it

- [ ] Render bar 0 and bar 1 of Flute v Trombone (bold) with `bf-cli`, make a strip of stills and a short clip into `/mnt/project-files/ballfight-studio/vs-card/build/`, check by eye against the sketch, fix what is off.
- [ ] One section in the bold effects doc; `cargo fmt`, `cargo clippy -p bf-picture -p bf-content`.
- [ ] Push, PR #35 ready, merge into the build branch.
