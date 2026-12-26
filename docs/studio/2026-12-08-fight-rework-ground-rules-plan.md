# Fight rework ground rules: implementation plan

> **For agentic workers:** executed natively in the design's own thread (Aedan's standing rule: once a design is
> approved, build through to merge without waiting). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** fighters steer with intent, fights have exchanges, rope slams and heat, numbers read out of 1000, and all
46 fighters get a starter brain, all behind a switch that only new fights carry.

**Architecture:** a new `brain` module in `bf-sim` owns footwork, the kit of moves, the pacing rules and tells. It is
reached from four places in the engine (`move_step`, `knock`, `damage`, `abilities_step`) and does nothing unless
`rules.rework` is set, so a fight without the switch takes today's code path. The picture reads new events (`tell`,
`dash`, `dodge`, `slam`, `setup`) and the recording's `rework` rule. The Studio writes the switch into new fights.

**Tech stack:** Rust (toolchain pinned in `studio/rust-toolchain.toml`), `bf_core::dmath` for every transcendental
function (determinism across machines), the existing event and recording formats.

**Spec:** `docs/studio/2026-12-08-fight-rework-ground-rules-design.md`

## Global constraints

- A fight without `rework` must give the same recording, bit for bit, as before this branch.
- Brain code uses only fight state, `Fight::rng` and `bf_core::dmath`/`geom` (no `f64::sin`, `sqrt` is allowed: it is
  exact in IEEE 754).
- Never edit `projects/`, `reelkit/`, `series/`. GUITAR and SAX never appear.
- Engine units stay as today (HP 100). Times ten happens only where a number is shown.
- Tests: only what changed. No install, no version bump.
- Every new event is emitted only under `rework`.

## Review focus

1. A ball whose speed reaches zero: its heading must survive (the kinds read `b.v` for direction). Footwork never
   lets the pace fall below 0.02.
2. A fighter that another step drives (walking, strut, dive, swan, anchored, held, stunned, hopper, walker): the
   brain must not fight it. `drive` returns the engine's own speed untouched for those.
3. A slam that kills: the K.O. must be credited and end the fight like any hit (it goes through `Fight::damage`).
4. Both fighters dodging or resting for ever: GP6 (dead air) must break any stand-off within two bars.
5. A special that waits for position for ever: the set-up gate must open at its deadline (two bars).

## File map

| File | Responsibility |
|---|---|
| `bf-sim/src/rules.rs` | `rework: Option<i64>`, `forms: Option<[i64; 2]>`, read, checked, listed when set |
| `bf-sim/src/brain/mod.rs` | `State` on `Fight`, `Body`, `Want`, the four engine entry points |
| `bf-sim/src/brain/blocks.rs` | the kit: hunt, keep, circle, cut_off, charge, herd, dodge |
| `bf-sim/src/brain/pacing.rs` | exchanges, follow-ups, heat, dead air, heavy knocks, rope slams, special set-up gate |
| `bf-sim/src/brain/tells.rs` | `Tell`, publishing, expiry, the kinds' existing announcements read as tells |
| `bf-sim/src/brain/starter.rs` | the 46-row starter table and the starter plan |
| `bf-sim/src/brain/tests.rs` | scripted fights for each block and rule |
| `bf-sim/src/fight.rs` | the four calls into `brain` |
| `bf-picture/src/bold/rework.rs` | tells, dash, dodge and slam marks |
| `bf-picture/src/lib.rs`, `ring/hud.rs`, `ui/hud.rs`, `bold/hits.rs` | numbers times ten under `rework` |
| `bf-content/src/pair_rules.rs` or `bf-app/src/engine/convert.rs` | new Studio fights carry `rework` and `forms` |
| `bf-cli` | `ballfight pairs` (still-target check and all-pairs table) |
| `studio/tools/rework/` | clip maker for fighter pages, silent-special check |

## Stage 1: engine

### Task 1: the switch

**Files:** modify `bf-sim/src/rules.rs`.

**Produces:** `Rules::rework: Option<i64>`, `Rules::forms: Option<[i64; 2]>`, `Rules::reworked(&self) -> bool`
(`rework == Some(1)`), `Rules::form(&self, k: usize) -> i64` (0 without rework, else `forms[k]`, default 1).

- [ ] Test `rework_is_read_checked_and_listed`: `apply({"rework": 1, "forms": [1, 1]})` sets both; `to_values`
  lists `rework` and `forms` then, and neither on `Rules::new`; `rework = 2`, `forms = [0, 1]`, `forms` without
  `rework`, and a non-integer are errors naming `rules.rework` / `rules.forms`.
- [ ] Implement, run `cargo test -p bf-sim rules::`, commit.

### Task 2: footwork and bodies

**Files:** create `bf-sim/src/brain/mod.rs`; modify `fight.rs` (`Fight::brain`, `launch`, `move_step`), `lib.rs`.

**Produces:**

```rust
pub struct Body { pub speed: f64, pub accel: f64, pub turn: f64, pub weight: f64 }   // multiples of V, 1/s, deg/s
pub struct Want { pub dir: V2, pub pace: f64, pub turn: f64, pub accel: f64, pub ropes: bool }
pub struct Mind { pub body: Body, pub pace: f64, pub side: f64, /* block state */ }
pub struct State { pub on: bool, pub minds: [Mind; 2], pub pacing: Pacing, pub tells: Vec<Tell> }
pub const STAGGER: f64 = 0.45;   // boost above this: no control
pub const MIN_PACE: f64 = 0.02;
impl State { pub fn new(setup: &Setup) -> State }
pub fn drive(f: &mut Fight, k: usize, dt: f64, s: f64) -> Option<f64>;   // None: engine moves the ball as today
pub fn in_control(f: &Fight, k: usize) -> bool;
```

`move_step` under `rework`: for a ball it would move, call `drive`; with `Some(speed)` the ball moves along its
(already turned) heading at `speed`. In control, a ball that would cross a rope is clamped to it with that
velocity component zeroed and no `rope` event; staggered, it bounces as today. Class weight is set as
`Ball::mass` at launch (the ball clash already shares the push by mass).

- [ ] Tests (`brain/tests.rs`): `off_without_rework` (no `rework`: `brain.on` false, a FLUTE v TROMBONE recording
  equals the one made before the field existed, via the existing golden); `turns_at_most_turn_rate`;
  `pace_eases_and_never_reaches_zero`; `stops_at_rope_in_control`; `staggered_ball_bounces`;
  `driven_ball_is_left_alone` (a walker).
- [ ] Implement, run `cargo test -p bf-sim brain::`, commit.

### Task 3: the kit

**Files:** create `bf-sim/src/brain/blocks.rs`, `tells.rs`.

**Produces:** `pub struct View` (me, foe, foe_v, dist, unit to foe, tangent on the mind's side, ring limit, beat
clock `cyc`), `View::of(f, k)`, and pure functions returning `Want`:

```rust
pub fn hunt(v: &View, p: &Hunt, engage: bool) -> Want;      // p: every, lead, win, appr, reach, out, burst
pub fn keep(v: &View, d: f64, pace: f64) -> Want;           // GM2
pub fn circle(v: &View, d: f64, pace: f64) -> Want;         // GM3
pub fn cut_off(v: &View, pace: f64) -> Want;                // GM4, with fly() rope prediction
pub fn herd(v: &View, stand: f64, burst: f64) -> Want;      // GM7
pub fn charge(f: &mut Fight, k: usize, p: &Charge) -> Want; // GM5: wind (beats), run (beats), dash pace; emits tell + dash
pub fn dodge(f: &mut Fight, k: usize, w: Want) -> Want;     // GM8: reaction 0.18 s, miss chance 0.15, emits dodge
pub struct Tell { pub who: usize, pub shape: Shape, pub t0: f64, pub t_hit: f64 }
pub enum Shape { Line { p0: V2, u: V2, len: f64, half: f64 }, Circle { c: V2, r: f64 } }
pub fn publish(f: &mut Fight, tell: Tell);                  // event `tell`: shape, 5 numbers, seconds to landing
```

Values come from the test rig (`ballfight-studio/global-principles/tools/brain.rs` in the project files).
`tells::scan` also reads BASS DRUM's lane (`roll_charge.rl`) and CLARINET's landing spot (`jump.jump_tgt`) as tells.

- [ ] Tests: one scripted fight per block against the target dummy asserting the measurable effect (hunt: distance
  under `reach + 0.4` at each strike beat; keep: mean distance within 0.5 of `d`; circle: angle round the enemy
  advances monotonically for 2 s; cut_off: lands a contact on a straight-flying target sooner than `hunt`; herd:
  enemy's distance from centre grows; charge: events `tell` then `dash` on the beat grid; dodge: a ball inside a
  published line tell leaves it before `t_hit`, and does not when staggered).
- [ ] Implement, run, commit.

### Task 4: pacing

**Files:** create `bf-sim/src/brain/pacing.rs`; modify `fight.rs` (`knock`, `damage`, rope bounce,
`abilities_step`).

**Produces:**

```rust
pub const KNOCK_HEAVY: f64 = 0.8;  pub const KNOCK_X: f64 = 2.0;  pub const HEAVY_HP: f64 = 0.04;
pub const REST_BEATS: [f64; 3] = [2.0, 1.5, 1.0];   // by level (GP5)
pub const HEAT: f64 = 0.12;  pub const SLAM_DMG: f64 = 3.0;  pub const SLAM_BOOST: f64 = 1.6;
pub const SLAM_GAP: f64 = 0.9;  pub const DEAD_AIR_BEATS: f64 = 8.0;  pub const SETUP_BEATS: f64 = 8.0;
pub fn on_knock(f: &mut Fight, vic: usize, k: f64) -> f64;   // the knock to apply
pub fn on_hit(f: &mut Fight, att: usize, vic: usize, d: f64);
pub fn on_rope(f: &mut Fight, k: usize, ax: usize, boost: f64);   // slam + throw-back
pub fn may_engage(f: &Fight, k: usize) -> bool;              // GP1 + GP4
pub fn heat(f: &Fight, k: usize) -> f64;                     // pace multiplier
pub fn dead_air(f: &Fight) -> bool;
pub fn holds_special(f: &mut Fight, k: usize, slot: Slot) -> bool;   // GP7 gate, emits `setup` once
```

- [ ] Tests: `heavy_knock_doubles_and_staggers`; `tap_is_unchanged`; `attacker_rests_two_beats_after_heavy_hit`;
  `one_follow_up_then_rest`; `slam_hurts_once_and_throws_back` (and `slam_can_knock_out`);
  `under_quarter_hp_never_rests`; `dead_air_forces_a_charge`; `special_waits_then_fires_at_deadline`.
- [ ] Implement, run, commit.

## Stage 2: starters

### Task 5: the starter table and plan

**Files:** create `bf-sim/src/brain/starter.rs`.

**Produces:** `pub struct Starter { name, class: Class, plan: Plan, every, lead, reach, out, cost: Cost }`,
`pub fn starter(name: &str) -> &'static Starter`, `pub fn want(f: &mut Fight, k: usize) -> Want` (the starter
plan: dead air charge, else follow-up, else the row's block with `may_engage`, heat, the row's cost, then dodge).
`Plan::{Hunt, Keep, Circle, CutOff, Charge, Herd, Own}` where `Own` is a fighter whose weapon moves it.

- [ ] Test `every_fighter_has_a_row` (all 46 roster names, no GUITAR or SAX); `starters_hit_the_dummy` (each
  fighter v TARGET DUMMY, 3 seeds, 30 s: at least one hit); `no_shut_outs` (a sampled 60 pairs, 2 seeds: both
  sides land a hit).
- [ ] Implement, tune rows with the measuring tool of task 9, commit.

## Stage 3: picture and Studio

### Task 6: numbers times ten

**Files:** `bf-picture/src/lib.rs` (`PictureCtx` reads `rework` from the recording's rules: `hp_x() -> f64`),
`ui/hud.rs`, `ring/hud.rs`, `bold/hits.rs`.

- [ ] Test: a `rework` recording's HUD shows `1000` at the start and a 0.7 hit shows `7`; a tick under 0.1 shows
  no lone number; a recording without `rework` draws as before (existing goldens).

### Task 7: tells and marks

**Files:** create `bf-picture/src/bold/rework.rs`, hook in `bold/shared.rs`. Port from the rig's `scratch_look`.

- [ ] Test: a frame during a `tell` differs from the same frame without the event inside the tell's shape only.

### Task 8: the Studio writes the switch

**Files:** `bf-app/src/engine/convert.rs` (`build`), the draft model if an old fight must keep its rules.

- [ ] Test: a new draft's fight file has `pair_rules.rework = 1` and `forms = [1, 1]`; a fight file read without
  them builds without them.

## Stage 4: tools

### Task 9: `ballfight pairs`

**Files:** `bf-cli/src/` (new subcommand).

`ballfight pairs [--seeds N] [--only NAME] [--dummy] [--classic]`: fights at even handicaps and prints per fighter
wins, hits per 10 s, far-apart share, longest wait, slams, K.O. time; `--dummy` is the still-target check.

### Task 10: clip maker and the silent-special list

**Files:** `studio/tools/rework/clips.py` (from the rig's `clips.py`), `studio/tools/rework/silent_specials.py`.

## Stage 5: measure, tune, merge

- [ ] Run `ballfight pairs` over all pairs; tune starter rows and pacing values to the design's targets (two to
  six slams a fight, no shut-outs, no corner pile-ups); record the figures in
  `docs/studio/fight-rework-measurements.md`.
- [ ] `cargo fmt`, `cargo clippy` on the touched crates, the bf-sim and bf-picture tests touched, one parity suite.
- [ ] Update `docs/studio/HANDOFF.md` with the rework rules for later threads.
- [ ] Merge into the build branch.
