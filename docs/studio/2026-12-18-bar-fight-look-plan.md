# Bar Fight at Boxing's quality: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans
> to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bar Fight's own page, follow cam, HUD and cards, drawn at Boxing's visual quality: a lit page of paper with
raised glossy ink and scorched bites, Boxing's glass balls with the real instrument models, shots and specials drawn
in light, Boxing's glows, bloom, grade, vignette, dither and text, under a mood held as data.

**Architecture:** Bar Fight draws its world in three stages that mirror the kit's hooks: `backdrop` (the lit page
pass: the room and desk, the page's drop shadow, paper, raised ink, scorched bites, marks, the balls' shadows and
the line-up sheet, lit per pixel by the mood's key pool, ambient, two side-coloured lights and the frame's emitters,
then dithered), `over_world` (shots, rings, sights and sparks as additive light) and `glows`. Until the kit is
merged, Bar Fight's own driver (`page/lit.rs`) runs these stages in the kit's frame order with Boxing's `post` and
`raster` functions, and draws today's ball sprites. Task V9 merges the kit, runs the same stages as
`boxlook::Hooks` through `Kit::draw`, and draws every ball as a kit glass ball through a kit view that matches
`camera::to_screen`. The screen (HUD, mini-map, numbers, the cards' words) goes on after the post, as Boxing's does.

**Tech stack:** Rust 1.99.1; `bf-picture` (no new dependencies); `bf_core::dmath`; Boxing's crate-internal
`post`, `raster`, `config::BAYER`, `ui` (`label`, `panel`, `label::{PANEL_FILL, PANEL_EDGE}`), `font::OUTLINE`,
`ring::hud::big_text`, `bold::{hits, px}`; from Task V9, `bf_picture::boxlook` and `bf_content::ball_art`.

**Spec:**
- `docs/studio/2026-12-17-bar-fight-design.md`, sections 5.2 (the page) and 6 (the video). Section 5.2's "One look:
  paper and ink" now means paper and ink drawn at Boxing's quality.
- `docs/studio/bar-fight/look-spike2.md`: the look, part by part (section 4), what was hard (section 2), the moods.
- Reference values, read and never copied whole: the spike's code
  `/mnt/project-files/ballfight-studio/battle-styles/shots-design/build/look-spike2/bar_look_spike2.rs.txt` and its
  stills `A_*.png` and `B_*.png` in the same folder. Where this plan says "as the spike's `name`", that function
  holds the value.
- The kit: `/mnt/project-files/ballfight-studio/battle-styles/island-design/build/boxing-look-kit/interface.md`.

## Files

Paths are under `studio/crates/`.

| File | Responsibility |
| --- | --- |
| `bf-picture/src/page/mood.rs` (new) | `Mood`, `MOOD_A`, `MOOD_B`, `MOOD` |
| `bf-picture/src/page/lit.rs` (new) | one frame's world (`World`, `Emitter`), the lit page pass, the stages, the driver until V9 |
| `bf-picture/src/page/bites.rs` (new) | the chipped bites, their scorch and their ember |
| `bf-picture/src/page/relief.rs` (new) | the cover as a heightfield at a time: mask, height and soft fields |
| `bf-picture/src/page/skin.rs` (new) | the HUD's drawing at Boxing's quality: ink panel, HP bar, lit pill, lit pip, HUD glow |
| `bf-picture/src/page/world.rs` (new, V9) | the kit: its options and view, the balls and shatters it draws, `Hooks` |
| `bf-picture/src/page/look_tests.rs` (new) | the new look's tests; the helpers they share in `tests.rs` become `pub(super)` |
| `bf-picture/src/page/{mod,paper,shots,balls,looks,specials,hud,minimap,cards,tests}.rs` | changed as each task says |
| `bf-content/src/bar_picture.rs`, `bf-content/tests/bar_picture.rs` | the mood; the kit's ball art and `build_bar_picture_at` (V9) |
| `bf-content/tests/bar_frame_cost.rs` (new) | the frame budget (ignored test, release) |
| `bf-content/tests/bar_look_stills.rs` (new, V11) | the five stills in both moods (ignored test) |
| `bf-export/src/bar_job.rs` | `picture()` through `build_bar_picture_at` (V9) |

## Global Constraints

- **The bar** (the owner, 2026-12-18, verbatim): "The visuals for both modes are nowhere near the standard I was
  expecting. They should both use the same art style, visual quality, and instrument models as the Boxing mode." /
  "I don't mean literally in the same arena, I just mean the art style adapted to the bar fight arena and view" /
  "Do not just copy the hud and such from boxing. Again, it's just the same visual quality/art style, not literally
  a one for one copy".
- **The view stays:** Bar Fight's follow cam, straight down, its current camera plan, no tilt; the K.O. camera as
  designed (CK3). `page/camera.rs` is not changed. Page point (x, y) is on screen at `((x - cx) z + 180,
  (y - cy) z + 320)`, and everything drawn for the page lines up with that to within 1.5 px.
- **The layouts stay:** the top bar, beat dots, numbers, K.O. number, banner, mini-map, line-up card and winner photo
  keep the places and sizes `hud.rs`, `specials.rs`, `minimap.rs` and `cards.rs` give them; only their drawing
  changes. Only the panels' 2 px drop shadow and the outlined words' 1 px grow past the boxes. Every word and panel
  is logged under the same `info` as today, none as a caption, all inside the safe zone.
- **Paper and ink only** (Bar Fight's arena rule, CL1; the every-arena rule binds Boxing only): no venue, ring,
  ropes, crowd, LED boards or Boxing HUD layout. No whole-screen flash. Render checks never stop a render.
- **Mood as data:** every number that differs between the moods is a field of `page::Mood`. `MOOD_A` holds the
  spike's A values and `MOOD_B` its B values beside them; `pub const MOOD: Mood = MOOD_A;` (the owner picked "A: Desk
  lamp", 2026-12-18 17:29Z) is the one line a later change of mind changes. Nothing else branches on the mood.
- **Shadows stay close** (the owner, 2026-12-18 17:36Z, verbatim): "For the desk lamp, the shadows should probably
  stay pretty close to the fighters. In your example, the Tuba's shadows are very far from the fighter and it looks
  weird". A ball's shadow (on the paper, the ink or the desk, and the line-up card's balls on the sheet) is centred
  at most 0.3 drawn radii from the ball's middle on screen, offset away from the key, at every zoom and anywhere on
  the page, in both moods.
- **R66:** page balls are drawn at least 14 px in radius (`FLOOR_R`) and the engine's ball (`BALL_R`, 22) is
  unchanged; bites are scorched chipped holes (R39's grey smudge goes); each fighter's own shot shape (its
  `ShotLook`: glyph, trail, size, spin, count) is drawn in light.
- **The kit** (`bf_picture::boxlook`): assume only what `interface.md` lists, plus the kit thread's three
  confirmations: `KitOptions { pitch: 90.0, sy: 320.0, .. }` gives a straight-down view (screen down is floor +y, no
  NaN); the glass ball is drawn as Boxing's whatever the pitch (its sprite from `BallArt.view`, the glass in screen
  space); the spot's shadow is projected from the spot. Never edit the kit's files. Tasks V1 to V8 do not need it;
  V9 merges it with `git merge <KIT_SHA>` (the controller gives the SHA); V10 and V11 use it.
- **Boxing untouched:** Boxing frames and boxing fight files stay byte-identical, pinned in every task by
  `cargo test --release -p bf-content --test golden_frames`, `cargo test --release -p bf-picture --test picture` and
  `cargo test --release -p bf-cli --test e2e render_is_reproducible`. No Boxing file is edited: nothing in
  `bf-picture/src/` outside `page/`, and nothing in `bf-content/src/` but `bar_picture.rs` (and, in V9, the line of
  `lib.rs` that re-exports it). Where a Boxing helper is private, Bar Fight copies it into its own file, as the spike
  did; no Boxing item's visibility is widened.
- **Determinism** as Boxing's: `bf_core::dmath` for sines and roots, no `HashMap` iteration, every sort stable, a
  frame a pure function of its inputs (any order, any thread; a cache may change speed, never bytes).
- **Frames:** 360 x 640, scaled x3 (`upscale3`); 61 s at 30 or 60 fps; looping (the last frame equals the first,
  byte for byte). Every timing is in seconds, never in frames.
- **Frame budget** (restated 2026-12-22, ruling R81: 1.30.0 took the lens blur out of Boxing's frame, which now costs
  about half of what it did, while Bar Fight's never had one; the budget keeps its milliseconds): in release, on one
  thread, measured in the same run as Boxing's frame (`fights/altosax_vs_tenorsax.toml`, every 61st frame). A Bar
  Fight frame costs on average at most 2.0 x Boxing's average, and at its slowest at most 3.0 x Boxing's average. This
  holds for the sample (`fights/bar/trumpet_vs_tuba.toml`) and for the same fight at cover 1.0 with 4 a side, every
  61st frame. `cargo test --release -p bf-content --test bar_frame_cost -- --ignored --nocapture` checks it, in every
  task that changes the world. Measured on this machine after the join with 1.31.0: Boxing about 75 ms a frame, the
  sample about 104 ms.
- **Tests** pin the new look's behaviour (relations between regions, colour families, logged boxes, geometry,
  timing), never pixel goldens made on this machine (Windows differs). An old flat-look test is replaced where a
  task names it, never just deleted.
- **Repo rules:** never edit `projects/`, `reelkit/` or `series/`. Never commit `studio/crates/bf-content/examples/`
  (untracked scratch). Commit by path, never `git add -A` or `git add .`. Implementers never dispatch subagents.
- **Gates per task,** from `studio/`: `cargo fmt --check`; `cargo clippy -p <each changed crate> --all-targets --
  -D warnings` (bf-app: `cargo clippy -p bf-app --no-deps -- -D warnings -A dead-code`); the changed crates' tests in
  release (bf-app's need `export PKG_CONFIG_PATH=/home/claude/alsa-stub/lib/pkgconfig`); the Boxing pins; the budget
  where it applies.
- **Known Linux-only failures,** left as they are and compared with BASE: 7 bf-core maths tests, 8 bf-picture 1-ulp
  tests, bf-content `the_chord_balance_is_pythons` and `starters::the_crossovers...`, bf-cli `e2e::hash_is_the_replay`,
  4 bf-export Windows-only tests, the bf-app compat path-separator test.
- **UI snapshots** are not re-made here: a task whose change shows in one lists it in its report for the next
  install. None is expected: no snapshot shows a Bar Fight frame, and the desk's Page preview keeps
  `preview::empty_page`'s flat print.

## Review Focus

1. **Dark, pale and look-alike side colours** (a near-black or a cream colour design): shots must still read as
   light and names as words. Tests `a_dark_side_still_shoots_light` (V5) and `dark_sides_still_read` (V7).
2. **Cover 0 and cover 1, 1 and 4 a side:** the relief, its shadows and its cost. Tests
   `the_relief_reads_at_any_cover` (V3) and `bar_frame_cost`'s cover 1.0, 4 a side case (V1).
3. **The zoom's ends, 0.5 and 1.8:** the 14 px floor, the bevel at the K.O. close-up, the kit's view on the follow
   cam's. Tests `the_floor_keeps_wide_balls_readable` (V4), `the_bevel_faces_the_key` at z 1.8 (V3),
   `the_kit_sees_the_page_as_the_follow_cam_does` (V9).
4. **Mood A as well as B** (the owner may switch): both light the page inside the spike's measured bands and keep
   the line-up card readable. Tests `the_page_is_lit_as_the_spike_measured` (V1), `the_card_reads_in_both_moods`
   (V8), the stills in both moods (V11).
5. **The K.O., lights-out and 60 fps:** no whole-screen flash, every timing in seconds. Tests
   `a_hit_sparks_for_six_tenths` (V5), `lights_out_dims_without_a_flash` (V6),
   `the_ko_lights_the_page_without_a_flash` (V10).

---

### Task V1: The mood and the lit page

**Needs the kit:** no.

**Files:**
- Create: `studio/crates/bf-picture/src/page/mood.rs`, `studio/crates/bf-picture/src/page/lit.rs`,
  `studio/crates/bf-picture/src/page/look_tests.rs`, `studio/crates/bf-content/tests/bar_frame_cost.rs`
- Modify: `studio/crates/bf-picture/src/page/mod.rs`, `studio/crates/bf-picture/src/page/tests.rs`,
  `studio/crates/bf-content/src/bar_picture.rs`

**Interfaces:**
- Produces:
  - `pub struct Mood { pub tag: &'static str, pub amb: [f64; 3], pub key: [f64; 3], pub key_off: [f64; 3], pub
    pool: (f64, f64), pub spill: f64, pub follow: f64, pub side_k: f64, pub side_r: f64, pub side_h: f64, pub
    side_out: f64, pub desk: [f64; 3], pub vig: f64, pub glow_k: f64 }` (`Clone, Copy, Debug, PartialEq`), with
    `pub const MOOD_A`, `MOOD_B` and `pub const MOOD: Mood = MOOD_A;`, re-exported from `page`.
  - `BarArt.mood: Mood` (bf-content sets `MOOD`).
  - `pub(crate) struct Emitter { pub at: [f64; 3], pub rgb: [f64; 3], pub r: f64 }`: a point light at a page point
    and height, `rgb` a light multiplier, `r` its reach in page units.
  - `pub(crate) struct World<'a>` from `World::new(d: &'a Draw<'a>, card_t: Option<f64>) -> World<'a>` (`card_t`:
    the video's time, for the cards' parts of the world), holding the frame's `mood`, pool `aim`, `key` position,
    `sides`, `eye` and `emitters: Vec<Emitter>`; the stages `World::backdrop(&self, arr: &mut Img<f32>)`,
    `World::over_world(&self, arr: &mut Img<f32>)`, `World::glows(&self, out: &mut Vec<Glow>)` (`arr` holds 0 to 255
    values, as the kit's).
  - `lit::render(w: &World) -> Rgb8`: the driver until V9.
  - `pub(crate) struct Lit { pub img: Rgb8, pub log: DrawLog }` from `BarPicture::lit(&self, p: f64, card_t:
    Option<f64>, view: (f64, f64, f64)) -> Lit`; `BarPicture::draw(p, view)` gives `lit(p, None, view)`'s image and
    log, and `BarPicture::at(t)` uses `lit(picture_time(m, t), Some(t), view)`.

- [ ] **Step 1: Write the failing tests**

In `look_tests.rs`, with helpers `picture_in(k: usize, mood: Mood) -> BarPicture` (the k-th match with `BarArt {
mood, ..art(30) }`), `before_first_aim(pic: &BarPicture) -> Rgb8` (`pic.draw(p, WHOLE).0` at the picture time just
before the first turn's aim) and `page_stats(img: &Rgb8, view) -> Stats { median, p90, clipped }` (luma of the screen
pixels on the page's rectangle below row 190; clipped: the share with a channel at 254 or more):

```rust
#[test]
fn the_page_is_lit_as_the_spike_measured() {
    // look-spike2 section 2, at the whole page just before the first aim
    for (mood, median, p90, clipped) in [(MOOD_B, 90.0..=175.0, 205.0, 0.04), (MOOD_A, 165.0..=205.0, 225.0, 0.09)] {
        for k in [0, 3, 13] {
            let s = page_stats(&before_first_aim(&picture_in(k, mood)), WHOLE);
            assert!(median.contains(&s.median) && s.p90 <= p90 && s.clipped <= clipped, "{} {k}: {s:?}", mood.tag);
        }
    }
}

#[test]
fn the_pool_follows_the_view() {
    // view (560, 320, 1.0): the paper within 20 px of the screen's middle is >= 30 levels brighter under MOOD_B
    // than under Mood { follow: 0.0, ..MOOD_B }
}

#[test]
fn the_vignette_follows_the_mood() {
    // view (360, 320, 1.0) drawn with MOOD_A and with Mood { vig: 0.58, ..MOOD_A }: the middle 40 x 40 px agree
    // within one level; the two bottom corners' 40 x 40 px (rows 560..600) are at least 5 % darker with 0.58
}

#[test]
fn an_emitter_lights_the_page() {
    // World::backdrop into an Img<f32>, with and without one Emitter { at: [x, y, 38.0], rgb: [0.5, 0.4, 0.3],
    // r: 45.0 } over bare paper: the paper within 10 units of (x, y) rises by >= 20 levels; a 10 x 10 patch
    // 300 units away by < 2 on average
}
```

Rewrite `first_frame_is_the_whole_page` in `tests.rs` (it pinned the flat `DESK` and `PAPER`): keep `cover ==
frame(0)` and the whole-page view; then, in both moods, the desk's rows (outside 158..=481) have a median luma at
least 40 below the page's rows 162..478. `frames_are_pure` stays as it is.

In `bf-content/tests/bar_frame_cost.rs`, `#[ignore] fn bar_frame_cost()`: Boxing's
`fights/altosax_vs_tenorsax.toml` picture (built as `golden_frames.rs`'s `timings` builds one) and the Bar Fight
sample, plus the sample at `cover = 1.0`, `balls = 4` (its match from `bar_match` on the changed file); frames 0, 61,
122 and on, one thread, timed with `std::time::Instant`; prints each mean and slowest in ms, and asserts each Bar
Fight case's mean <= 1.0 x Boxing's mean and slowest <= 1.5 x Boxing's mean.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page::look_tests`
Expected: does not compile (no `Mood`, no `World`).

- [ ] **Step 3: Implement the mood, the world and the driver**

`MOOD_A` and `MOOD_B`, the spike's values:

| field | A (desk lamp) | B (stage light) |
| --- | --- | --- |
| amb | [0.30, 0.28, 0.28] | [0.08, 0.075, 0.12] |
| key | [0.56, 0.52, 0.44] | [0.74, 0.69, 0.58] |
| key_off | [-420, -560, 1250] | [-100, -240, 1500] |
| pool, spill, follow | (330, 1150), 0.30, 0.15 | (90, 330), 0.06, 0.7 |
| side_k, side_r, side_h, side_out | 0.30, 380, 200, 150 | 0.9, 150, 50, 30 |
| desk, vig, glow_k | [86, 52, 38], 0.40, 1.0 | [58, 36, 34], 0.58, 1.4 |

The light (as the spike's `Env::pool`, `Env::light`, `Env::desk`):

```text
aim   = lerp((360, 320), (cx, cy), follow)          key = (aim.x + key_off.x, aim.y + key_off.y, key_off.z)
pool  = spill + (1 - spill)(1 - smoothstep(pool.0, pool.1, |(x, y) - aim|))
light = amb (1 - ao) + key_rgb max(n.l, 0) pool (1 - 0.85 shadow)
      + sum of the 2 sides: side_rgb max(n.v / |v|, 0) / (1 + (|v| / side_r)^2) side_k (1 - 0.4 ao)
      + sum of the emitters: rgb (0.3 + 0.7 max(n.v / |v|, 0)) / (1 + (|v| / r)^2)
pixel = albedo x light + emission, then floor(v / 5 + BAYER) x 5
```

The sides hang at (-side_out, 320, side_h) and (720 + side_out, 320, side_h), each coloured its side's colour over
its largest channel, x 1.1 (Boxing's side lights). The desk lies 1.5 under the paper: lacquered grain in `desk` as
the spike's `desk`, with the page's drop shadow (10 units away from the key, soft over 26, strength 0.75). The page's
edge is bevelled over its outer 1.4 units. The eye is 1400 over the view's centre.

In this task the albedo is today's flat page (`paper.view`, `page.settle`, `specials::marks`, `page.ink`, drawn as
today), and today's balls, rings, sights, shots and dark are drawn as they are over the lit page, before the post.
The driver's order is the kit's: backdrop, today's layers, `over_world`, glows (`raster::apply_glows`, each glow's
intensity x `glow_k`), clip, `bloom(225, 0.22)`, `grade` with the arguments `ring/frame.rs` passes, `vignette(vig,
0.55, 0.5, 0.47)` x `top_scrim(0.45, 100, 90)`, bytes. The banner goes on after the post, where `specials.rs` puts it.

- [ ] **Step 4: Run the tests and the budget**

Run: `cargo test --release -p bf-picture --lib page`, then the budget command.
Expected: PASS; the budget prints both costs and passes.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/mood.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/look_tests.rs studio/crates/bf-picture/src/page/mod.rs \
  studio/crates/bf-picture/src/page/tests.rs studio/crates/bf-content/src/bar_picture.rs \
  studio/crates/bf-content/tests/bar_frame_cost.rs
git commit -m "Bar Fight look V1: the mood and the lit page"
```

---

### Task V2: Bites as scorched holes

**Needs the kit:** no.

**Files:**
- Create: `studio/crates/bf-picture/src/page/bites.rs`
- Modify: `studio/crates/bf-picture/src/page/shots.rs` (the bitten note), `studio/crates/bf-picture/src/page/paper.rs`
  (`smudge` goes), `studio/crates/bf-picture/src/page/lit.rs` (the ember), `studio/crates/bf-picture/src/page/mod.rs`,
  `studio/crates/bf-picture/src/page/tests.rs`, `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `World`, `Emitter` (V1).
- Produces: `bites::Bites::new(m: &Match) -> Bites` (in `Scene`, once); `Bites::done(&self, p: f64) -> impl
  Iterator<Item = &Bite>` (in time order); `pub(crate) struct Bite { pub x: f64, pub y: f64, pub r: f64, pub t: f64,
  pub side: Side, seed: u64 }`; `Bite::edge(&self, x: f64, y: f64) -> f64` (signed distance, page units, to its
  chipped edge, negative inside); `bites::scorched(alb: [f64; 3], on_ink: bool, b: &Bite, x: f64, y: f64) -> [f64;
  3]`; `bites::ember(b: &Bite, x: f64, y: f64, p: f64, col: [f64; 3]) -> [f64; 3]`; consts `SCORCH = [170.0, 128.0,
  92.0]`, `RIM = [78.0, 52.0, 36.0]`, `SINGED_INK = [92.0, 50.0, 30.0]`, `EMBER_S = 0.9`.

- [ ] **Step 1: Write the failing tests**

Replace `hole_stays` (it pinned R39's smudge) in `tests.rs` with `a_bite_leaves_a_scorched_hole`, over the same holes
it walks (every match, a hole not written over later), in `page_layer` (the page's colours before light):

```rust
// at the pixel inside_on_ink finds (a note's ink all round it just before the bite):
assert!(c != INK && scorch_family(c), ...);        // at the bite, an eighth on, at each later aim and at the end
// scorch_family: r > g > b, luma(INK) + 60 <= luma <= luma(PAPER) - 30
// on paper more than 6 units outside the bite's edge, nothing changes as it bites
```

In `look_tests.rs`:

```rust
#[test]
fn a_fresh_bite_glows_in_its_shooters_colour() {
    // on a bite's rim: ember at t + 0.1 s is > 0, its largest channel the shooter colour's largest;
    // at t + 0.9 s and later it is [0.0; 3]
}
```

Re-point `marks_sit_over_bitten_notes`: the colour under a mark over a bite is the scorched colour, not the smudge.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: FAIL in `a_bite_leaves_a_scorched_hole` (the smudge is grey) and does not compile for `ember`.

- [ ] **Step 3: Implement the bites**

As the spike's `BiteFx` and the bites in `Env::sample`: the edge's radius varies by seeded value noise (seed from
the match's seed and the bite's index). Inside the edge the ink is gone. On paper within 6 units of the edge, burn =
`(1 - smoothstep(-0.7 r, 6, d)) (0.6 + 0.6 noise)` mixes toward `SCORCH` by `0.55 burn`, and the torn rim (`|d| <
2.5`) toward `RIM` by `0.5 (1 - smoothstep(0, 2.5, |d|))`. Ink within 5 units of the edge mixes toward `SINGED_INK`
by `0.55 (1 - smoothstep(0, 5, d))`. A fresh bite's ember is emission on its rim (within 4 units):
`(1 - smoothstep(0, 4, |d|)) (1 - smoothstep(0, 0.9, p - t)) (shooter colour x 0.9 + 70)`. `paper::smudge` and the
smudge constants go.

- [ ] **Step 4: Run the tests**

Run: `cargo test --release -p bf-picture --lib page`
Expected: PASS.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/bites.rs studio/crates/bf-picture/src/page/shots.rs \
  studio/crates/bf-picture/src/page/paper.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/mod.rs studio/crates/bf-picture/src/page/tests.rs \
  studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V2: bites as scorched holes"
```

---

### Task V3: The cover in relief

**Needs the kit:** no.

**Files:**
- Create: `studio/crates/bf-picture/src/page/relief.rs`
- Modify: `studio/crates/bf-picture/src/page/lit.rs` (the relief's shading; the paper's albedo without the cover;
  supersampling), `studio/crates/bf-picture/src/page/shots.rs` (written cover goes to the relief),
  `studio/crates/bf-picture/src/page/balls.rs` (the rest goes to the relief),
  `studio/crates/bf-picture/src/page/mod.rs`,
  `studio/crates/bf-picture/src/page/tests.rs`, `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `Bites`, `Bite::edge`, `bites::scorched` (V2); `World` (V1).
- Produces: `relief::Relief::new(m: &Match, bites: &Bites) -> Relief` (once, in `Scene`); `Relief::at(&self, p:
  f64, rect: [f64; 4]) -> Fields` (`rect`: the page rectangle a frame sees, x0, y0, x1, y1); `Fields::ink(&self, x,
  y) -> bool`, `Fields::height(&self, x, y) -> f64` (0 to 1), `Fields::soft(&self, x, y) -> f64`; consts `FS = 2.0`
  (samples a unit), `NOTE_H = 9.0`, `BEVEL_K = 9.0`, `INK_ALB = [26.0, 22.0, 34.0]`; `lit::albedo_view(w: &World) ->
  Rgb8` (the page's colours before light: paper, scorch, marks, and `INK_ALB` where `Fields::ink`); the tests'
  `page_layer` becomes `albedo_view`.

- [ ] **Step 1: Write the failing tests**

In `look_tests.rs`:

```rust
#[test] fn the_cover_stands_up()          // each match at its first aim: height >= 0.8 at its first NoteHead's middle,
                                          // 0.0 at 6 units outside every piece
#[test] fn the_bevel_faces_the_key()      // a lone note head at z 1.8, mood B: its half toward the key (up and left)
                                          // is brighter than its far half by >= 15 levels of luma
#[test] fn notes_cast_their_shadows_away_from_the_key()
                                          // paper 3 to 6 units past a note's edge: away from the key >= 8 levels darker
#[test] fn written_cover_rises_on_its_time()
                                          // each Write's piece middle: height 0.0 an eighth before its time,
                                          // >= 0.8 once written
#[test] fn frames_agree_on_any_thread()   // MATCHES[3] frames 0, 37, 900, 1500, nf - 1: one thread in order ==
                                          // four threads in reverse, byte for byte
#[test] fn the_relief_reads_at_any_cover() // matches played as `play` plays them, with BarSettings' balls 1 and 4 and
                                          // cover 0.0 and 1.0: frames at the first aim, a landing and the end draw;
                                          // at cover 0.0 height is 0.0 everywhere; at 1.0 every piece's middle
                                          // stands >= 0.8
```

In `tests.rs`, `pop_leaves_a_rest`'s ink rows become relief rows: from half a beat after the popping hit, at least
27 of the 31 rows down the spot's middle hold `Fields::ink`. Its ball-colour half stays as it is.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: does not compile (no `relief`).

- [ ] **Step 3: Implement the relief and its shading**

As the spike's `Cover::at`, `Field` and `Env::sample`. The mask is at `FS` samples a unit: the printed cover from
`CoverPiece::contains`, then up to `p`, in time order, bites cut (`Bite::edge < 0`), writes add their pieces (over
their eighth, as `shots.rs` writes them), and rests add the rest glyph at the popped ball's spot (from half a beat
after the popping hit, as `balls.rs` times it today). Height is the mask box-blurred at radius 2, two passes; soft
is box-blurred at radius 5, three passes. `Relief::new` makes the printed mask once; `at` recomputes only inside
`rect` padded by the blurs' reach. Any cache is bounded (64 MB a picture at most) and never changes bytes.

Shading: where the mask is 0.5 or more it is ink at height `NOTE_H x height`. Its normal is `(-BEVEL_K gx, -BEVEL_K
gy, 1)` normalised, from the height's gradient over half a unit. Its albedo is `INK_ALB`, singed near bites (V2).
Its gloss is added as `255 key x (nh^50 x 1.25 tilt + nh^400 x 0.55 + nh^8 x 0.025) x pool (1 - 0.85 shadow)`, with
`tilt = smoothstep(0.02, 0.22, 1 - n.z)` and the half vector toward the eye. Each side adds a rim
`max(n.h, 0)^18 x 0.9 side_k / (1 + (d / side_r)^2)`. On paper, a note's shadow is `soft` sampled
`0.8 NOTE_H d_key / key_z` toward the key, then `clamp((s - 0.08) 1.7, 0, 1)`; the AO is `0.55 soft`. The albedo of
paper is `Paper::new(seed, &[])`'s (the cover now comes from the relief). Sample a pixel 2 x 2 for z < 1.2 where its
footprint crosses an ink edge, a bite's edge or the page's edge; sample once everywhere else, and from z 1.2 up.

- [ ] **Step 4: Run the tests and the budget**

Run: `cargo test --release -p bf-picture --lib page`, then the budget command.
Expected: PASS, the budget included (dense cover is its cover 1.0 case).

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/relief.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/shots.rs studio/crates/bf-picture/src/page/balls.rs \
  studio/crates/bf-picture/src/page/mod.rs studio/crates/bf-picture/src/page/tests.rs \
  studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V3: the cover in relief"
```

---

### Task V4: Floating balls: the size floor and their shadows

**Needs the kit:** no.

**Files:**
- Modify: `studio/crates/bf-picture/src/page/balls.rs`, `studio/crates/bf-picture/src/page/lit.rs`,
  `studio/crates/bf-picture/src/page/hud.rs` (the number's foot), `studio/crates/bf-picture/src/page/minimap.rs`
  (`hides`), `studio/crates/bf-picture/src/page/specials.rs` (sights' ball radius),
  `studio/crates/bf-picture/src/page/cards.rs` (the flight's page radius), `studio/crates/bf-picture/src/page/mod.rs`,
  `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `World`, `Lit` (V1); `Fields` (V3).
- Produces: `balls::FLOOR_R: f64 = 14.0`; `balls::drawn_r(z: f64) -> f64` (`max(BALL_R z, FLOOR_R)`, px);
  `pub(crate) struct PageBall { pub ball: usize, pub side: Side, pub at: (f64, f64), pub r: f64 }` (`r`: drawn, px);
  `balls::on_page(d: &Draw) -> Vec<PageBall>` (every ball standing at `p`, in ball order: the one list the balls,
  their shadows, the numbers, the sights and the mini-map read); `lit::HB: f64 = 38.0` (a ball's middle over the
  paper); `Lit.balls: Vec<ShownBall>` with `pub(crate) struct ShownBall { pub ball: usize, pub s: (f64, f64), pub rp:
  f64, pub on_card: bool }`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn the_floor_keeps_wide_balls_readable() {
    assert_eq!((drawn_r(0.5), drawn_r(14.0 / 22.0), drawn_r(1.0)), (14.0, 14.0, 22.0));
    assert!((drawn_r(1.8) - 39.6).abs() < 1e-9);
    assert_eq!(bf_barfight::page::BALL_R, 22.0);
    // MATCHES[0] after the landing: at WHOLE every standing ball is in Lit.balls with rp 14.0; at z 1.4, rp 30.8
}

#[test]
fn a_ball_casts_its_shadow_away_from_the_key() {
    // a ball on bare paper at z 1.0, mood A: in the ring from rp + 1 to 1.3 rp px round its middle, the quarter away
    // from the key (down and right) is >= 5 levels darker than the quarter toward it
}

#[test]
fn the_shadow_stays_close_under_the_ball() {
    // the owner's 17:36Z note: in both moods, for a ball on bare paper at each page corner (60 units in), the page's
    // middle and the key's own spot, at z 0.5, 1.0 and 1.8: the darkness-weighted centre of the ball's shadow
    // (paper with the ball minus paper without it, outside the drawn ball) lies within 0.3 drawn radii of the ball's
    // middle, and on the side away from the key
}

#[test]
fn numbers_stand_on_the_drawn_ball() {
    // hud::number_foot at z 0.5 and 1.4 is 4 px above the drawn ball: by - drawn_r(z) - 4
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page::look_tests`
Expected: does not compile (no `drawn_r`).

- [ ] **Step 3: Implement the floor and the shadows**

Today's sprites are drawn at `drawn_r(z)`, and so is everything sized by a ball on screen: the aim ring
(`RING_OPEN x drawn_r`), the states, the number's foot, the sights, the flight's landing and the map's `hides`. The
map's rules do not change, because the floor only acts under z 0.636 and the map shows from 0.65. The shadow is as
the spike's `Env::ball_shadow`, with R the drawn radius in page units (`drawn_r(z) / z`), cast from the mood's key,
but with its offset held to 0.3 R (the owner's "stay pretty close to the fighters"; the spike's A stills put the
TUBA's shadow more than a radius away):

```text
k = (HB - h) / (key_z - HB)      off = min(|ball - key_xy| k, 0.3 R)      rs = R (key_z - h) / (key_z - HB)
centre = ball + unit(ball - key_xy) off      (no offset when the ball is under the key)
shadow = 1 - smoothstep(0.45 rs, 1.3 rs, |p - centre|)
ao     = 0.42 (1 - smoothstep(0.1 R, 1.9 R, |p - ball|)) (1 - h / HB)      (x 0.7 on ink)
```

It falls on the paper, on the ink and on the desk.

- [ ] **Step 4: Run the tests**

Run: `cargo test --release -p bf-picture --lib page`
Expected: PASS (`every_fighter_draws` and `the_map_clears_what_the_camera_frames` included).

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/balls.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/hud.rs studio/crates/bf-picture/src/page/minimap.rs \
  studio/crates/bf-picture/src/page/specials.rs studio/crates/bf-picture/src/page/cards.rs \
  studio/crates/bf-picture/src/page/mod.rs studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V4: floating balls, the size floor and their shadows"
```

---

### Task V5: Shots, the aim ring and hits in light

**Needs the kit:** no.

**Files:**
- Modify: `studio/crates/bf-picture/src/page/shots.rs` (`fly`, the hit's burst),
  `studio/crates/bf-picture/src/page/looks.rs`
  (glyphs in light; its `every_glyph_draws`), `studio/crates/bf-picture/src/page/balls.rs` (the aim ring),
  `studio/crates/bf-picture/src/page/lit.rs` (emitters and glows), `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `World::{over_world, glows, emitters}` (V1); `drawn_r`, `on_page`, `HB` (V4).
- Produces: `looks::light_glyph(arr: &mut Img<f32>, glyph: Glyph, c: (f64, f64), size_px: f64, spin: f64, col:
  [f64; 3], k: f64)`; `shots::light_trail(arr: &mut Img<f32>, pts: &[(f64, f64)], trail: Trail, col: [f64; 3],
  fade: f64)` (screen points, oldest first); `shots::sparks(arr: &mut Img<f32>, at: (f64, f64), age: f64, col: [f64;
  3], seed: u64)` (a hit's sparks, `age` in seconds); `lit::lifted(col: [f64; 3]) -> [f64; 3]` (the colour raised to
  at least luma 110, its hue kept; used for every side colour drawn as light or words).

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn every_glyph_draws_in_light()      // looks.rs, replacing every_glyph_draws: each Glyph on black 64 x 64
                                             // adds light, a channel >= 235 at its core; for any two glyphs the
                                             // pixels both light (> 40) are < 0.8 of the pixels either lights
#[test] fn each_fighter_shoots_its_own_shape() // TRUMPET (Eighth, Line, 3) and TUBA (Bell, Ripples) mid-flight at
                                             // z 1.0: lit masks round the heads differ (IoU < 0.8); each head's
                                             // brightest pixel >= 235 luma; in both moods
#[test] fn a_dark_side_still_shoots_light()  // side colours [24, 20, 30] and [250, 246, 236] mid-flight: the core
                                             // >= 235 luma; the halo 2 to 4 px off it differs from the paper beside
                                             // it by >= 25 levels
#[test] fn the_head_lights_the_page()        // mood B, in World::backdrop's output: paper within 20 units of a head
                                             // is >= 10 levels brighter than with the emitters cleared
#[test] fn a_hit_sparks_for_six_tenths()     // shots::sparks on black: light at age 0.3 s, none at 0.6 s or later;
                                             // a frame at 30 fps and one at 60 fps at the same time agree on them
```

`shot_head_meets_its_contacts`, `shot_on_its_path`, `aim_shows_shooter_and_ring` and `every_fighter_draws` stay.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: does not compile (no `light_glyph`).

- [ ] **Step 3: Implement the light**

As the spike's `shots_at`, `capsule` and `render`. Each way keeps its last 90 points along `shot_pos`, drawn by its
fighter's `Trail` kind as additive capsules: a halo `rr x 1.9` in the side's colour, a white-hot core, thickening
toward the head and fading with age. Its `Glyph` at the head is drawn in light at its `ShotLook` size and spin: each
stroke additive, white-hot inside and the side's colour at its rim, with a head glow. A `count` of 3 is three heads,
as today. Each hit files glows and 9 spark capsules over 0.6 s, as the spike's; the ink burst goes. The aim ring
keeps today's timing and radius (`RING_OPEN x drawn_r`), drawn as a cream light ring with its 4 ticks and a glow.
The emitters (spike's `render`), each x `glow_k`:
- the shooter: r 50, colour / 255 x 0.22, until an eighth after its one;
- each head: r 45, (colour / 255 x 0.35 + 0.08) x fade;
- each hit for 0.5 s: r 55, (colour / 255 x 0.35 + 0.15)(1 - age / 0.5)^2.

All are at `HB`. The shooter's glow is `drawn_r x 2.2`, `colour x 0.8 + 50`, Boxing's.

- [ ] **Step 4: Run the tests and the budget**

Run: `cargo test --release -p bf-picture --lib page`, then the budget command.
Expected: PASS.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/shots.rs studio/crates/bf-picture/src/page/looks.rs \
  studio/crates/bf-picture/src/page/balls.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V5: shots, the aim ring and hits in light"
```

---

### Task V6: Specials in light

**Needs the kit:** no.

**Files:**
- Modify: `studio/crates/bf-picture/src/page/specials.rs` (`sights`, `dark`),
  `studio/crates/bf-picture/src/page/balls.rs`
  (the states), `studio/crates/bf-picture/src/page/lit.rs`, `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `light_trail`, `light_glyph`, `lifted` (V5); `World` (V1); `Relief` (V3); `on_page` (V4).
- Produces: `World` gains `dim: f64` (0 to 1, a lights-out's darkness at `p`), which scales the ambient, key and
  side lights by `1 - 0.75 dim`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn every_special_shows_in_light()   // each KITS fighter's specials against TUBA, picked as every_fighter_draws
                                            // picks them: for each form with its own sight (Beam, Wave, EveryBall,
                                            // Crash, BigRing, Freeze, Cover, Shield, Trap), specials::sights adds
                                            // light into an Img<f32> during its sight; >= 7 of those forms seen
#[test] fn lights_out_dims_without_a_flash() // through a LightsOut turn at 30 and 60 fps: the page's median luma at
                                            // full dark <= 0.4 x before it; consecutive frames' mean luma differ by
                                            // <= 8 levels
#[test] fn a_shield_is_a_glass_dome()       // while a Shield spans a ball: light added on a ring at 1.25 drawn radii,
                                            // the ball still in Lit.balls
```

`every_fighter_draws` stays: the banner names the special inside its panel; all in the safe zone; no caption.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page::look_tests`
Expected: FAIL (sights are ink).

- [ ] **Step 3: Implement each form in light**

As look-spike2 section 4 proposes, each in `over_world` (light), `World::emitters` and `glows`:
- Beam: a wide trail with a white core.
- Wave: a moving band of light, with emitters strung along it.
- BigRing: rings of light going out, with emitters.
- Crash: a lit marked spot through the aim bar, then a drop and sparks on the one.
- EveryBall: a drop of light on each ball.
- Freeze (state Frozen): an ice tint on the ball and a frost rim of light.
- Cover: fog in the air, then the cover rises as raised ink (V3).
- LightsOut: `dim` follows today's `dark` easing (in over three beats from the aim, out over three from two beats
  after the one); never a flash.
- Shield: a see-through glass dome (a rim of light and a highlight) at 1.25 drawn radii.
- Trap (state Pending): its glyph lit, pulsing on the beat.
- Weakened: the ball darkened.
- TwoShots, ThreeShots, ManyShots, Fan, Swarm and Chain: their shots' trails (V5). Giant: a bigger trail, with its
  crack mark (V2's marks).

- [ ] **Step 4: Run the tests**

Run: `cargo test --release -p bf-picture --lib page`
Expected: PASS.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/specials.rs studio/crates/bf-picture/src/page/balls.rs \
  studio/crates/bf-picture/src/page/lit.rs studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V6: specials in light"
```

---

### Task V7: The HUD and the mini-map at Boxing's quality

**Needs the kit:** no.

**Files:**
- Create: `studio/crates/bf-picture/src/page/skin.rs`
- Modify: `studio/crates/bf-picture/src/page/hud.rs`, `studio/crates/bf-picture/src/page/minimap.rs`,
  `studio/crates/bf-picture/src/page/specials.rs` (the banner), `studio/crates/bf-picture/src/page/tests.rs`,
  `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `lifted` (V5); `World`, `lit::albedo_view` (V1, V3); `on_page` (V4).
- Produces (all draw on the finished `Rgb8`, after the post):
  - `skin::ink_panel(img: &mut Rgb8, b: [i32; 4], see: f64)`;
  - `skin::hp_bar(img: &mut Rgb8, b: [i32; 4], hp: f64, drain: f64, col: [f64; 3], popped: bool)`;
  - `skin::lit_pill(img: &mut Rgb8, b: [i32; 4], col: [f64; 3], g: f64)`;
  - `skin::lit_pip(img: &mut Rgb8, c: (f64, f64), current: bool, one: bool)`;
  - `skin::hud_glow(img: &mut Rgb8, c: (f64, f64), r: f64, col: [f64; 3], k: f64)`;
  - `skin::LOW = [255.0, 96.0, 52.0]`, `skin::CREAM = [255, 244, 224]`, `skin::GOLD = [255, 214, 96]`.

- [ ] **Step 1: Write the failing tests**

Rewrite in `tests.rs`:
- `ko_number_is_gold`: the K.O. label's box holds > 300 gold-family pixels (r >= 230, 170 <= g <= 235, b <= 150).
  Once the bars have broken, the loser's bar rows hold no bar fill (no side colour within 30 levels, no `LOW`).
- `top_bar_reads_the_record`: the shooter's edge is counted with `reds` (near red), not exact [255, 59, 48]; the
  plates' colour check reads the panel.
- `the_map_boxes_the_view`: the frame check reads the panel's edge [62, 74, 112], not `INK`.

New in `look_tests.rs`:

```rust
#[test] fn a_low_bar_runs_hot()            // a ball at <= 25 % of its HP: its bar's fill shows LOW (within 2);
                                           // above 25 %: none
#[test] fn the_beat_reads_on_lit_pips()    // the current pip is the brightest of the eight; on the one it is red
#[test] fn the_panels_are_see_through()    // mood A: the top bar's panel inside (away from words and bars) is >= 3
                                           // levels brighter with the lit page under it (z 1.0) than with the desk
                                           // (WHOLE)
#[test] fn dark_sides_still_read()         // side colours [24, 20, 30] and [250, 246, 236]: each name's label holds a
                                           // pixel of luma >= 110 and pixels of font::OUTLINE
#[test] fn the_map_shows_the_lit_page()    // the map's inside, while it shows, has >= 12 distinct luma levels and is
                                           // brighter where the pool is than at the page's far edge (mood B)
```

`words_inside_safe_area`, `numbers_show_every_hit`, `the_map_fades_with_the_zoom` and
`the_map_clears_what_the_camera_frames` stay.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: FAIL (flat plates).

- [ ] **Step 3: Implement the skin, then the HUD with it**

Values as the spike's `ink_panel`, `lit_pill`, `hud_glow`, `top_bar` and `dots`:
- Ink panel: a drop shadow [6, 8, 18] at 0.75, 2 px right and down; fill `PANEL_FILL` [16, 20, 38] at `1 - see`;
  a 1 px edge `PANEL_EDGE` [62, 74, 112]; a lit line [40, 50, 84] under the top edge. The top bar and the dots use
  `see` 0.22.
- HP bar: a frame [12, 16, 30] 1 px round it; the well [40, 30, 52] with its inner shade row [26, 20, 36]; the drain
  trail [255, 236, 200]; the fill in the side's colour, or `LOW` while 0 < hp <= 0.25; its top two rows `v x 0.55 +
  115`, the third `v x 0.8 + 50`, the bottom two `v x 0.65`. A popped ball's bar is crossed (dark [12, 16, 30],
  light [120, 110, 140] at 0.6).
- Lit pill: body `v x 0.74 + 22`, lit rows `v x 0.9 + 60`, shade `v x 0.55 + 6`, corners 2.5 px, halo 0.24.
- Pip: unlit, an ink ring; the current one white-hot `CREAM` (on the one [255, 92, 70]) with a 1.2 px highlight and
  a glow.

The parts, at today's places:
- Top bar: per side an ink panel with a lit edge bar in the side's colour; the name in its colour (`lifted`) at
  scale 1, the total at scale 2 in `CREAM`, both `ui::label` with `font::OUTLINE`; an HP bar a ball (drain over
  `DRAIN_S`, the break at the K.O. over `BREAK_S`, as today).
- The shooter's bar is edged in red [255, 59, 48], 3 px out, with a light line [255, 170, 150] on its top and a red
  HUD glow (0.25), until the K.O.
- Pills: locked dark ([12, 16, 30] frame, [30, 28, 46] body, word [96, 94, 116]); ready `lit_pill` (g 0.85); active
  lit, with a glow (0.55) and a cream box [255, 250, 232] at 0.9.
- Beat dots: an ink panel at `DOTS`, the pips at `DOTS_Y`, 13 apart.
- Numbers: `draw_number` as today (place, size, rise, fade, the friendly flag).
- The K.O. number: `ring::hud::big_text` in `GOLD` at `KO_TOP`, with a warm `hud_glow`.
- The banner: an ink panel at `BANNER_Y` with a lit edge in the side's colour, its words `ui::label` with
  `font::OUTLINE`.
- Mini-map: at `MAP`, with its fade as today; inside, the page as the frame's `World` lights it at `MAP_VIEW`
  (1185, -705, 2/15), from `albedo_view` with no relief or supersampling; the balls as lit dots in their colours; the
  red camera box; an ink panel's frame.

- [ ] **Step 4: Run the tests**

Run: `cargo test --release -p bf-picture --lib page`
Expected: PASS.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/skin.rs studio/crates/bf-picture/src/page/hud.rs \
  studio/crates/bf-picture/src/page/minimap.rs studio/crates/bf-picture/src/page/specials.rs \
  studio/crates/bf-picture/src/page/tests.rs studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V7: the HUD and the mini-map at Boxing's quality"
```

---

### Task V8: The cards: the line-up sheet and the winner photo

**Needs the kit:** no.

**Files:**
- Modify: `studio/crates/bf-picture/src/page/cards.rs`, `studio/crates/bf-picture/src/page/lit.rs` (the sheet in the
  backdrop; the wider pool), `studio/crates/bf-picture/src/page/mod.rs`, `studio/crates/bf-picture/src/page/tests.rs`,
  `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `World` and its `card_t` (V1); `skin::*` (V7); `drawn_r`, `ShownBall` (V4); `lifted` (V5).
- Produces: `Cards::sheet(&self, w: &World, arr: &mut Img<f32>)` (the line-up's sheet and balls, in the backdrop
  while the card shows); `Cards::line_up` and `Cards::winner` draw the rest on the finished frame.

- [ ] **Step 1: Write the failing tests**

Rewrite in `tests.rs`:
- `cover_frame_is_the_line_up`: the flight is checked through `Cards::ball_at` (halfway between its row and its spot
  at the flight's middle), not through the plain sprite's colour. Its other checks stay.
- `the_line_up_plays_with_the_music`: before a row's note its number box holds no gold-family pixels, and from its
  note > 20. Its ball's drawn radius is the row's radius x 1.3 on its note (`SWELL`), by the card's layout.
- `winner_card_has_every_ball`: the star check counts gold-family pixels.

New in `look_tests.rs`:

```rust
#[test] fn the_card_reads_in_both_moods()  // frame 0's sheet (8 px in from its edge, words and balls masked out):
                                           // median luma >= 140 in B, >= 170 in A; frame 0 equal at 30 and 60 fps
```

`last_frame_meets_first`, `the_winner_card_stays_until_the_line_up` and `words_inside_safe_area` stay.

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: FAIL (flat cards).

- [ ] **Step 3: Implement the cards**

As the spike's `lineup_sheet`, `lineup_words` and `winner_card`:
- **The line-up's sheet** (in the backdrop, at today's box, while the card shows): lit cream (`CARD` [250, 246,
  236]) with a 16 px soft shadow on the page, a double rule and the worn red BAR FIGHT stamp printed on it. While it
  shows, the pool is wider (`pool.0 x 2`, `pool.1 x 1.6`).
- **Its balls:** today's `BallSprites` (Boxing's VS-card glass balls), drawn on the sheet before the post with soft
  shadows. The row whose note sounds swells (`SWELL`), with a light ring and a glow. The flight over bar 1's last
  beat is as today, landing at `drawn_r`.
- **After the post:** names in the side colours (`lifted`, `font::OUTLINE`); numbers in `CREAM`, turning `GOLD` on
  their note; dotted lines; VS in `big_text`, 35 px, swelling gold on its note; the request's pinned comment as
  today.
- **The winner photo**, at (61, 220)-(299, 376):
  - an ink panel with a lit band in the side's colour, and the name and WINS! (`big_text`, `GOLD`, 28 px, with a
    glow);
  - inside, a stage-lit backdrop (a spot pool on dark);
  - the side's balls (`BallSprites`, r 18) with floor shadows, a popped one greyed with a rest;
  - a gold, ink-edged star with a glow over the top scorer;
  - damages in `CREAM`, the top scorer's in `GOLD`;
  - CALLED IT / NOT TODAY and the end ask as today.

Nothing from the match shows over or round the returned line-up card: no glow, ember, emitter or shadow. The last
frame stays equal to the first.

- [ ] **Step 4: Run the tests**

Run: `cargo test --release -p bf-picture --lib page`
Expected: PASS.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/cards.rs studio/crates/bf-picture/src/page/lit.rs \
  studio/crates/bf-picture/src/page/mod.rs studio/crates/bf-picture/src/page/tests.rs \
  studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V8: the line-up sheet and the winner photo"
```

---

### Task V9: The kit: merge it and draw through it

**Needs the kit:** yes.

**Files:**
- Merge: `<KIT_SHA>`, from the controller.
- Create: `studio/crates/bf-picture/src/page/world.rs`
- Modify:
  - in `studio/crates/bf-picture/src/page/`: `mod.rs`, `lit.rs` (the driver and the sprite page balls go),
    `balls.rs` (states to `Ball` fields), `cards.rs` (the line-up's and the flight's balls become kit balls),
    `tests.rs`, `look_tests.rs`;
  - `studio/crates/bf-content/src/bar_picture.rs`, `studio/crates/bf-content/src/lib.rs` (its `bar_picture`
    re-export gains `build_bar_picture_at`), `studio/crates/bf-content/tests/bar_picture.rs`;
  - `studio/crates/bf-export/src/bar_job.rs`.

**Interfaces:**
- Consumes: the stages (V1 to V8); `on_page`, `drawn_r`, `HB`, `ShownBall` (V4); the kit's `Kit`, `KitOptions`,
  `FloorSpec`, `View`, `Rig`, `Ball`, `Shot`, `PostNow`, `Hooks`, `Drawn`, `BallArt`, `KitError`;
  `bf_content::ball_art(name: &str, design: u32) -> Result<BallArt, ContentError>`.
- Produces:
  - `BarPicture::new(m: Arc<Match>, art: BarArt, balls: [BallArt; 2]) -> Result<BarPicture, KitError>` (side A's
    art, then side B's);
  - `BarPicture::kit_view(&self, view: (f64, f64, f64)) -> View`;
  - `world::bar_kit_options() -> KitOptions`;
  - `pub fn bf_content::build_bar_picture_at(m: Arc<Match>, ff: &FightFile, fps: u32) -> Result<BarPicture,
    ContentError>`, with `build_bar_picture(m, ff)` as `build_bar_picture_at(m, ff, FPS)`;
  - for tests: `fn test_balls() -> [BallArt; 2]` (`DefaultLook`, a one-face `Mesh`, the plain colours).

- [ ] **Step 1: Merge the kit**

Run from `/home/claude/bf`: `git merge --no-edit <KIT_SHA>`. Settle any conflict by reading both sides; edit no kit
file. Run the Boxing pins: they pass as they did at BASE.

- [ ] **Step 2: Write the failing tests**

```rust
#[test]
fn the_kit_sees_the_page_as_the_follow_cam_does() {
    // z in [0.5, 0.87, 1.4, 1.8], centres (360, 320), (120, 500), (615, 178); page points across the screen:
    //   kit_view(v).to_screen(x, y, 0.0) within 1e-6 px of camera::to_screen(v, x, y);
    //   px_per_unit(x, y, 0.0) within 1e-9 of z;
    //   to_screen(x, y, HB) within 1.5 px of camera::to_screen(v, x, y)
}

#[test]
fn kit_balls_sit_where_the_page_puts_them() {
    // MATCHES[0] at the whole page, at a landing and at the K.O. close-up: every on_page ball is in Lit.balls,
    // its s within 1.5 px of camera::to_screen and its rp within 0.5 px of drawn_r(z); no popped ball is
}
```

Also:
- `pop_leaves_a_rest`'s ball half reads `Lit.balls`.
- bf-content `builds_for_every_fighter` also checks that `ball_art` builds for every roster fighter, and that
  `build_bar_picture_at(.., 60)` has `nf() == 3660`.
- `frames_are_pure` (with `shareable::<BarPicture>()`), `the_vignette_follows_the_mood`, `last_frame_meets_first`
  and every earlier test stay.

- [ ] **Step 3: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page`
Expected: does not compile (no `kit_view`; `BarPicture::new` takes two arguments).

- [ ] **Step 4: Draw through the kit**

- **Options:** `bar_kit_options()` is `KitOptions { pitch: 90.0, sy: 320.0, aim_h: 0.0, fov: 2.0, dist1: 27.5
  tan(18 deg) / tan(1 deg), ..KitOptions::default() }`, with `tan` from `dmath`. This is near-orthographic: the same
  ball size as Boxing's at zoom 1, and a ball's middle within 1.5 px of the follow cam's anywhere on screen. If the
  kit refuses it or the first test fails at these values, stop and report it as a kit need; do not edit the kit.
- **`BarPicture::new`:** builds `Kit::new(FloorSpec { size: (720.0, 640.0), ball_r: 22.0 }, grid, balls.into(),
  bar_kit_options())`. The grid is the match's tempo at the art's fps (`Grid::new(bpm).at_fps(fps)`).
  `ppu1 = kit.view((360.0, 320.0), 1.0, 0.0, (0.0, 0.0)).px_per_unit(360.0, 320.0, 0.0)` is kept, and
  `kit_view((cx, cy, z))` is `kit.view((cx, cy), z / ppu1, 0.0, (0.0, 0.0))`.
- **The frame:** `Kit::draw(&Shot { t: p, view: kit_view, rig, surfaces: &[], solids: &[], people: &[], crowd:
  CrowdNow::default(), balls, shatters: &[], flares: None, particles: None, bursts: None, fringes: &[], post:
  PostNow { lens: None, beam: None, tint: [1.0; 3] } }, &BarWorld)`. Then the banner, then the screen.
- **`BarWorld` (`Hooks`):**
  - `backdrop` is `World::backdrop` (depth left far);
  - `over_world` and `glows` are the stages (glows into `fr.glows`, x `glow_k`);
  - `after_grade` multiplies by `post::vignette(vig, 0.55, 0.5, 0.47) / post::vignette(0.45, 0.55, 0.5, 0.47)`
    pixel by pixel, so the mood's vignette holds over the kit's fixed 0.45.
- **The rig:** `kit.rig(colors, p)`, with its spot moved to the mood's key (`pos` the key, `aim` the pool's aim on the
  page, both through `kit.floor().to_world`, since the rig is in world units) and its `points` emptied. The page's
  side lights are the page pass's own.
- **Balls:** a `Ball` for each `on_page` ball:
  - `art`: its side; `at`: `(x, y, HB)`;
  - `scale`: `drawn_r(z) / (22.0 x view.px_per_unit(x, y, HB))`;
  - `glow`: 1.0 for the shooter from its aim to an eighth after its one (eased over a sixteenth), else 0.0; V5's
    own shooter glow goes, since the kit files it;
  - `tint`: `Some([0.78, 0.92, 1.15])` while Frozen; `sink`: 0.35 while Weakened;
  - `shadow` and `contact`: false (the page pass casts its own); `yaw`: `None`.

  The line-up's and the flight's balls are kit balls too, at `view.to_plane(sx, sy, HB)` with the card's radius.
  `Lit.balls` comes from `Drawn.balls`.
- **Content:** `build_bar_picture_at` takes the arts from `ball_art(name, design)` for both sides. It maps a
  `KitError` into `ContentError::Picture`: `KitError::Mesh` as `PictureError::Mesh`, the others as
  `PictureError::Recording`, each message naming the kit's error. bf-export's `picture(m, ff, fps)` calls it.

- [ ] **Step 5: Run the tests, the clips and the budget**

Run: `cargo test --release -p bf-picture`, `cargo test --release -p bf-content`, `cargo test --release -p bf-export`,
the Boxing pins, then the budget command.
Expected: PASS, except the known Linux-only failures. `bar_job_makes_a_clip` and the 60 fps clip pass their flash,
safe zone and loop checks.

- [ ] **Step 6: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/world.rs studio/crates/bf-picture/src/page/mod.rs \
  studio/crates/bf-picture/src/page/lit.rs studio/crates/bf-picture/src/page/balls.rs \
  studio/crates/bf-picture/src/page/cards.rs studio/crates/bf-picture/src/page/tests.rs \
  studio/crates/bf-picture/src/page/look_tests.rs studio/crates/bf-content/src/bar_picture.rs \
  studio/crates/bf-content/src/lib.rs studio/crates/bf-content/tests/bar_picture.rs \
  studio/crates/bf-export/src/bar_job.rs
git commit -m "Bar Fight look V9: draw through the Boxing look kit"
```

---

### Task V10: A shatter at every pop, and the K.O.

**Needs the kit:** yes.

**Files:**
- Modify: `studio/crates/bf-picture/src/page/world.rs` (shatters), `studio/crates/bf-picture/src/page/balls.rs`
  (today's ring shards go), `studio/crates/bf-picture/src/page/lit.rs` (the K.O.'s light),
  `studio/crates/bf-picture/src/page/mod.rs` (`Scene.shatters`), `studio/crates/bf-picture/src/page/look_tests.rs`

**Interfaces:**
- Consumes: `Shatter::new(seed, at, floor, ground, walls)`, `Shot.shatters`, `Kit::floor` (the kit); `Lives::popped`;
  `Emitter`, `World::glows` (V1).
- Produces: `Scene.shatters: Vec<(usize, f64, Shatter)>` (ball, pop time, its shatter), made once in
  `BarPicture::new`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn every_pop_shatters()            // every popped ball of MATCHES: in the frame's shatters from its pop's time
                                           // on, not an instant before; its shards inside the page at shard time 7 s
#[test] fn the_ko_lights_the_page_without_a_flash()
                                           // over the K.O.'s first second at 30 and 60 fps: < 25 % of the screen
                                           // brightens by >= 20 levels from one frame to the next; consecutive frames'
                                           // mean luma differ by <= 8; through the view of +0.1 s, the page within
                                           // 40 units of the popped ball is >= 15 levels brighter at +0.1 s than at
                                           // +1.0 s
```

`last_frame_meets_first` stays (no shard or glow shows on the returned card).

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test --release -p bf-picture --lib page::look_tests`
Expected: FAIL (no shatters).

- [ ] **Step 3: Implement**

- **Every pop** gets `Shatter::new(seed, (x, y, HB), kit.floor(), &|_, _| 0.0, Some((0.0, 0.0, 720.0, 640.0)))`,
  seeded from the match's seed and the ball. It goes in `Shot.shatters` from its pop on, at shard time `p - t_pop`,
  in its side's colour. Its shards stay on the page, as Boxing's glass stays on its canvas. Today's eight ring shards
  go; the rest stays (V3).
- **The K.O.:**
  - the popped ball shatters as every pop does;
  - a white glow at it: `[255, 240, 220]`, r `46 z / 1.4`, intensity `0.9 (1 - smoothstep(0, 0.7, age)) glow_k`;
  - for 0.8 s, an emitter at `HB` over it, `[0.7, 0.66, 0.6] (1 - age / 0.8)`, r 80, lighting the page;
  - the gold number (V7) and the camera as they are (CK3).

- [ ] **Step 4: Run the tests and the clips**

Run: `cargo test --release -p bf-picture --lib page`, `cargo test --release -p bf-export`, then the budget command.
Expected: PASS; the clips' flash checks pass.

- [ ] **Step 5: Gates, then commit**

```bash
git add studio/crates/bf-picture/src/page/world.rs studio/crates/bf-picture/src/page/balls.rs \
  studio/crates/bf-picture/src/page/lit.rs studio/crates/bf-picture/src/page/mod.rs \
  studio/crates/bf-picture/src/page/look_tests.rs
git commit -m "Bar Fight look V10: a shatter at every pop, and the K.O."
```

---

### Task V11: The budget, the stills, the render checks and the docs

**Needs the kit:** yes.

**Files:**
- Create: `studio/crates/bf-content/tests/bar_look_stills.rs`
- Modify: `docs/studio/2026-12-17-bar-fight-design.md` (5.2's last bullet; 6.2's on-screen words rule),
  `docs/studio/HANDOFF.md` (its Bar Fight section)

**Interfaces:**
- Consumes: `build_bar_picture_at`, `ball_art`, `MOOD_A`, `MOOD_B` (V1, V9).

- [ ] **Step 1: Write the stills test**

`#[ignore] fn bar_look_stills()`: when `BF_STILLS_OUT` is set, it writes `A_a.png` to `B_e.png`, each x3. These are
the sample at the spike's five times (23.50 s, 24.433 s, 53.733 s, 0.80 s, 57.00 s) in each mood, rebuilt with
`BarArt { mood, .. }`. Without `BF_STILLS_OUT` it writes nothing.

- [ ] **Step 2: Run the stills and the budget**

Run: `BF_STILLS_OUT=/tmp/bar-look cargo test --release -p bf-content --test bar_look_stills -- --ignored`, then the
budget command.
Expected: ten PNGs; the budget passes. Its numbers go in the report.

- [ ] **Step 3: Look at them beside the spike's**

Open the ten stills and the spike's `A_*.png` and `B_*.png`. List in the report any part that reads worse than the
spike's, with the still. Fix what is this plan's to fix, with a test, before Step 4.

- [ ] **Step 4: Run the render checks end to end**

Run: `cargo test --release -p bf-cli --test e2e bar_fight` (needs `ffmpeg`).
Expected: `bar_fight_frame`, `bar_fight_check_and_clip` and `bar_fight_whole_render` pass, every check `pass`.

- [ ] **Step 5: The docs**

- Design 5.2's last bullet: "One look: paper and ink (staves, notes, ink lines), drawn at Boxing's visual quality:
  a lit page, raised glossy ink, scorched bites, Boxing's glass balls, shots in light; each fighter's own colour on
  its balls and shots."
- Design 6.2's words rule: "words are outlined as Boxing's on Boxing-style ink panels".
- HANDOFF's Bar Fight section: the look; the mood and its one-line switch; that Bar Fight draws through
  `boxlook`; the budget and its test; the stills test.

- [ ] **Step 6: Gates, then commit**

```bash
git add studio/crates/bf-content/tests/bar_look_stills.rs docs/studio/2026-12-17-bar-fight-design.md \
  docs/studio/HANDOFF.md
git commit -m "Bar Fight look V11: stills, render checks and docs"
```
