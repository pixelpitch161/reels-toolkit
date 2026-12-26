# Bar Fight implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to
> implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Project rule: once a design is approved,
> build through to merge into the build branch without stopping for approval.

**Goal:** a second game, Bar Fight, inside BALLFIGHT Studio: teams of 1 to 4 balls of one instrument a side trade two-bar turns
of shots on a page of music until the last ball pops between 0:49 and 0:53, found, judged, drawn, scored, rendered and run from
the desk and autopilot like boxing.

**Architecture:** a new engine crate `bf-barfight` (depends only on `bf-core`, like `bf-sim`) turns a fight file and a seed into a
typed `Match` (turn log). `bf-story` judges a `Match` into the same `Candidate` (story + verdict) boxing uses, through new
closure-based entry points that boxing's own functions now wrap. `bf-picture` gets a 2D page scene (`page/`) and `bf-sound` /
Composer 2 a turn-based arrangement, both reading the `Match`; `bf-content` builds them from a fight file; `bf-export` gets a Bar
Fight render job; `bf-cli` and `bf-app` dispatch on the fight file's new `game` key. Boxing stays byte-identical everywhere.

**Tech stack:** Rust 1.99.1 (edition 2024, `studio/rust-toolchain.toml`), the workspace's own crates; `bf_core::rng::Generator`
for every random draw, `bf_core::dmath` for every transcendental; egui 0.37 for the desk; ffmpeg through `bf-export`.

**Spec:** `docs/studio/2026-12-17-bar-fight-design.md` (sections 5 to 9 are the rules; Appendix A the 49 attacks, Appendix B the
147 specials, also as `docs/studio/bar-fight/attacks.csv` and `specials.csv`). Read it before any task. Repo map:
`docs/studio/HANDOFF.md`, `studio/CLAUDE.md`.

## Global constraints

- Determinism: same fight file + seed = same match, frames and audio, bit for bit. Random draws only from
  `bf_core::rng::Generator` (seeded once per match from the seed); maths only through `bf_core::dmath` (`bf-core/tests/no_std_maths.rs`
  scans engine crates: add `bf-barfight` to its `ENGINE_CRATES`). No `rand`, no `HashMap` iteration order in results.
- Boxing unchanged: boxing fight files, recordings, frames, audio, searches and every existing test stay as they are. New fight-file
  keys are written only for Bar Fight. Existing hash and golden tests must pass untouched.
- Names: the app says "Bar Fight" (Mode row, Episodes, autopilot plan); the line-up card stamp and titles say "BAR FIGHT"; captions
  "<A> vs <B> BAR FIGHT", "comment the next bar fight", tag "#barfight". File words: `game = "bar_fight"`, table `[bar_fight]`.
- Numbers (design section 9): 1000 HP a side, split 1000 / 500+500 / 333+333+334 / 250x4; a turn is two bars, turn n aims in bar
  `2n` (1-based) and its first hit lands on the one of bar `2n+1`, i.e. `t_one(n) = 2n * bar`; later hits on eighth notes of that
  bar; LV2 from 0:12, LV3 from 0:24 (the turn's aim bar starts at or after), LOW once when the side's total is under 250; LV2/LV3
  back two of the side's own turns after firing; K.O. counts when the one of the turn containing the K.O. lands in 49..=53 s.
- Video as today: 61 s, drawn 360x640 and scaled x3 to 1080x1920, 30 or 60 fps, loops, safe zone `bf_picture::config::SAFE`;
  audio at -14 LUFS with each fighter `polish::OVER_BAND` (3 dB) over the band; render checks never stop a render.
- Bar Fight is outside the every-arena rule (one look: paper and ink); it must not change any boxing arena drawing.
- Gates per task: `cargo fmt --check`, `cargo clippy -p <changed crates> --all-targets -- -D warnings`, the changed crates' tests in
  the cloud (`cargo test --release -p <crate>`); UI snapshots and bf-harness run on the PC through `PC-Tests:` lines in the last
  commit message (at most 10). Never edit `projects/`, `reelkit/`, `series/`. Scratch files under
  `crates/bf-content/examples/shots8_audio.rs` and `pw1_audio.rs` are not for the repo: never `git add -A`.
- Work in `studio/`, branch `claude/project-thread-i606ot`, PRs into `claude/project-thread-h102zt`. Commit per task by path.

## Review focus

1. **Bar counts at the edges** (24, 25, 26, 37, 42, 44 bars): every count but 25 has a K.O. turn; the desk never makes a 25-bar Bar
   Fight (moves to 24 or 26). Tests: Task 2 `ko_turns_match_design_table`, Task 20 `bar_fight_avoids_25_bars`.
2. **Team size 1 and 4**: 1 ball a side alternates A1, B1, A1; a frozen last ball loses its side's turn; 4 a side splits 250 each and
   cycles all four. Tests: Task 9 `duel_order`, `four_a_side_order`, `frozen_last_ball_loses_turn`.
3. **Cover at the ends** (0 = 2 pieces, 1 = 17 pieces): with every enemy hidden the shooter opens a way instead of passing; fights
   still fit at both ends. Tests: Task 8 `opens_a_hole_when_all_hidden`, Task 10 tuning report at cover 0 and 1.
4. **Old files and drafts**: boxing fight files, `queue.json`, `autopilot.toml`, history without the new keys load as Boxing and
   write back byte-identical. Tests: Task 1 `boxing_text_unchanged`, Task 20 `old_drafts_load_as_boxing` (+ `tests/compat.rs` stays green).
5. **A fighter with no Bar Fight kit** (TARGET DUMMY, a future fighter): refused in plain words before any fight, never a panic.
   Tests: Task 4 `fighter_without_kit_refused`, Task 9 `setup_refuses_a_fighter_without_kit`, Task 17 `every_ported_fighter_has_a_kit`.

---

## Stage 1: the engine (`crates/bf-barfight`)

Units are the page's (720 by 640, a ball's radius 22); HP is shown HP (1000 a side). `Side::A` is the left fighter (`fighters[0]`).

### Task 1: the game switch in the fight file, and the new crate

**Files:** `crates/bf-core/src/fightfile/{mod.rs,read.rs,write.rs,key.rs,tests.rs}`, `crates/bf-core/tests/no_std_maths.rs`,
`studio/Cargo.toml`, create `crates/bf-barfight/{Cargo.toml,src/lib.rs}`.

**Produces:** in `bf_core::fightfile`: `pub enum Game { Boxing, BarFight }` (`Default` Boxing; `fn word(self) -> &'static str`
"boxing"/"bar_fight"; `fn from_word(&str) -> Option<Game>`), `pub struct BarSettings { pub balls: u8, pub cover: f64, pub mix: f64 }`
with `pub const DEFAULT: BarSettings = BarSettings { balls: 3, cover: 0.5, mix: 0.5 }`, `pub const BALLS: (u8, u8) = (1, 4)`;
`FightFile` gains `pub game: Game` and `pub bar: BarSettings`. Crate `bf-barfight` (lib `bf_barfight`) in the workspace members and
`[workspace.dependencies]`, depending on `bf-core`, `serde` (derive), `serde_json`.

- [ ] Tests in `fightfile/tests.rs`: `bar_fight_round_trips` (a file with `game = "bar_fight"` and `[bar_fight] balls = 2, cover =
  0.25, mix = 1.0` parses, and `parse(to_toml())` equals it); `boxing_text_unchanged` (every fight under `studio/fights/` writes
  back with no `game` or `bar_fight` text); `bad_bar_settings_refused` (balls 0 and 5 give field `bar_fight.balls`; cover 1.5 gives
  `bar_fight.cover`; `game = "darts"` gives `game`); `search_key_differs_by_game` (same file as Boxing and Bar Fight: different
  keys; a boxing key equals today's); `bar_table_needs_bar_game` (`[bar_fight]` with no `game` is refused).
- [ ] Implement: read `game` (top key) and `[bar_fight]` (table, keys `balls`, `cover`, `mix`, each optional, defaults above); write
  both only for `Game::BarFight`; `validate` checks the ranges; `search_key` appends `|game=bar_fight|balls=..|cover=..|mix=..` for
  Bar Fight only. Add `"bf-barfight"` to `ENGINE_CRATES`.
- [ ] Run `cargo test --release -p bf-core` (all green, boxing tests unchanged); commit "Bar Fight: game switch in the fight file".

### Task 2: the turn clock (`src/time.rs`)

**Produces:** `pub struct Clock { pub bars: u32, pub bpm: f64, pub bar: f64 }`; `Clock::of_tempo(tempo_bpm: f64) -> Clock` (the
same snap as boxing: `bf_core::grid::Grid::new(tempo_bpm)`'s `n_bars`, `bpm`, `bar`); `fn t_aim(&self, n: u32) -> f64` =
`(2n-1)*bar`, `t_one(n)` = `2n*bar`, `t_end(n)` = `(2n+1)*bar`, `eighth(n, k: u8)` = `t_one(n) + k*bar/8` (k < 8);
`fn max_turns(&self) -> u32` = `(bars-1)/2`; `fn ko_turns(&self) -> Vec<u32>` (n with `49.0 <= t_one(n) <= 53.0`);
`fn ko_mean(&self) -> f64` (mean of `ko_turns`, 10.5 when empty); consts `LV2_AT = 12.0`, `LV3_AT = 24.0`, `LOW_UNDER = 250.0`,
`HP_SIDE = 1000.0`, `KO_WINDOW = (49.0, 53.0)`; `pub fn bar_fight_bars(bars: u32, theme_bpm: f64) -> u32` (25 becomes 24 when
`theme_bpm` is below the 25-bar tempo, else 26; any other count is kept).

- [ ] Tests: `ko_turns_match_design_table` (bars 24..=44 against design section 9: 24 [10], 25 [], 26 27 [11], 28 29 [12], 30 to 32
  [13], 33 34 [14], 35 36 [15], 37 [15, 16], 38 39 [16], 40 41 [17], 42 [17, 18], 43 [18], 44 [18, 19]); `turn_times_at_30_bars`
  (`t_one(12)` 48.8 and `t_one(13)` 52.9 to 0.05 s); `twenty_five_moves` (`bar_fight_bars(25, 96.0) == 24`, `(25, 100.0) == 26`,
  `(30, 118.0) == 30`).
- [ ] Implement, run `cargo test --release -p bf-barfight`, commit.

### Task 3: the page (`src/page.rs`)

**Produces:** consts `PAGE_W = 720.0`, `PAGE_H = 640.0`, `BALL_R = 22.0`, `CELL = 2.0`; `pub enum Side { A, B }` (in `lib.rs`,
`fn other()`, `fn index()`); `pub struct BallSpot { pub side: Side, pub idx: u8, pub x: f64, pub y: f64 }`;
`pub enum PieceKind { NoteHead, BigNote }`; `pub struct CoverPiece { pub kind: PieceKind, pub x: f64, pub y: f64, pub s: f64, pub rot: f64 }`;
`pub fn spots(balls: u8, rng: &mut Generator) -> Vec<BallSpot>`; `pub fn cover_pieces(cover: f64, mix: f64, rng: &mut Generator) -> Vec<CoverPiece>`;
`pub struct CoverGrid` (360 by 320 cells of `CELL`) with `fn from_pieces(&[CoverPiece]) -> CoverGrid`, `fn solid(&self, x, y) -> bool`,
`fn bite(&mut self, x, y, r, owner: Owner) -> u32` (cells cleared), `fn write(&mut self, &CoverPiece)`, `fn opener_at(&self, x, y) -> Option<Owner>`
(who opened that cell on purpose: `pub struct Owner { pub side: Side, pub turn: u32, pub on_purpose: bool }`), `Clone`.

Rules: base spots are the sketch's (`A: 1 [(120,330)], 2 [(110,220),(150,440)], 3 [(110,170),(170,330),(110,500)], 4
[(100,130),(170,255),(105,385),(170,515)]`; B: `1 [(600,300)], 2 [(610,200),(570,420)], 3 [(610,150),(550,310),(620,470)], 4
[(620,120),(550,240),(615,370),(555,500)]`), each moved by `x +-18`, `y +-24` from the seed, kept in x 60..230 (A) or 490..660 (B),
y 70..570, centres at least `3*BALL_R` apart (up to 8 redraws, else the base spot). Cover: 20 candidates on 4 columns by 5 rows
(`x = 262 + 66c +- 18`, `y = 96 + 108r +- 22`, `s = 0.5 + 0.3u`, a kind key and an order key, all drawn in that fixed order); sort
by order key; keep the first `round(2 + 15*cover)`; NoteHead when the kind key is below `mix`. So the Cover slider only adds or
removes pieces and the Mix slider only changes kinds. Shapes: NoteHead an ellipse `27s` by `19s` turned -20 degrees; BigNote a
head `24s` by `17s` at `(x, y+34s)`, a stem `6s` wide and `96s` tall up from the head's right edge, and a flag `30s` long.

- [ ] Tests: `same_seed_same_page`; `cover_slider_keeps_spots` (pieces at cover 0.3 are the first ones at cover 0.8);
  `mix_changes_kinds_only`; `cover_count_range` (cover 0 gives 2 pieces, 1 gives 17); `balls_in_own_half_and_apart` (1 to 4 a
  side, 200 seeds); `bite_clears_cells` (and `opener_at` reports the owner only for `on_purpose`).
- [ ] Implement, test, commit.

### Task 4: the 49 kits (`src/kit.rs`, `src/table.rs`, `data/power.json`, `tools/bar_fight/make_table.py`)

**Produces:** `pub enum Flight { Straight, Curve, Wave, Homing, Boomerang, Bank, Steps }`; `pub enum Landing { Plain, Area { r: f64 },
Pierce, Chain, Split, Sticky, MakesCover, Dig }`; `pub enum Form` (17: `TwoShots, ThreeShots, ManyShots, BigRing, Beam, Wave,
EveryBall, Crash, Giant, Fan, Swarm, Chain, Trap, Freeze, Shield, Cover, Trick`); `pub enum Trick { Copy, Rewind, Shrink,
SlipThrough, LightsOut }`; `pub enum Level { Lv2, Lv3, Low }`; `pub struct Attack { pub name: &'static str, pub flight: Flight,
pub landing: Landing, pub hits: u8 }`; `pub struct Special { pub level: Level, pub name: &'static str, pub form: Form, pub count: u8,
pub power: f64, pub ignore_cover: bool, pub weaken: bool, pub trick: Option<Trick> }`; `pub struct Kit { pub fighter: &'static str,
pub attack: Attack, pub specials: [Special; 3], pub power: f64 }`; `pub static KITS: [Kit; 49]`; `pub fn kit(name: &str) -> Option<&'static Kit>`
(roster keys: the CSV names upper-cased, French Horn is `HORN`); `pub fn base_damage(l: &Landing) -> f64`.

Numbers (shown HP, at the reference: K.O. turn 13, 3 a side; Task 9 scales them): Plain 130; Area 110 at the centre falling to half
at the edge, `r` 64 (CSV "Area (small)": 44); Pierce 115, x0.75 for each ball after the first; Chain 100, 2 jumps of up to 150, x0.8
a jump; Split 70 on contact then 3 pieces of 45 spread +-28 degrees, reach 130; Sticky 55 now and 95 at the start of the next turn;
MakesCover 110 and a NoteHead piece (s 0.6) written 46 from the ball toward the shooter; Dig 120 through cover, tunnel radius 9.
An attack whose CSV note names a count ("three quick blasts", "six lines") has `hits` = that count, each `base/hits*1.15`, on
consecutive eighths. Specials by form (D = 130): TwoShots 2 x 0.9D on beats 1 and 2; ThreeShots 3 x 0.7D on beats 1 to 3; ManyShots
`count` (4 or 8) x 0.35D on beats or eighths; BigRing 1.7D, ring 100; Beam 1.3D to every ball on its line, through cover, across the
page; Wave 1.0D to every enemy ball, half behind cover; EveryBall 0.9D each enemy ball, from above; Crash 2.0D on one ball from above
plus 0.5D within 50; Giant 2.1D, the fighter's own flight; Fan 5 x 0.55D within +-32 degrees; Swarm 0.85D to up to `count` enemy
balls; Chain 1.0D jumping to every enemy ball within 220, x0.85 a jump; Trap 0.5D now and 1.3D at the start of the next turn; Freeze
0.9D and the ball skips its next turn; Shield a dome on every ball of the side plus the normal shot; Cover a wall of new cover in
front of the side plus the normal shot; Trick by kind (Copy fires the enemy's last special; Rewind heals the side by what it lost in
the enemy's last turn; Shrink 1.0D and `weaken`; SlipThrough 1.4D through all cover; LightsOut 1.6D homing through cover). LOW
specials x1.25. `count` and `ignore_cover` follow the description where it names a number or says over/through all cover ("five
cannon shots", "chase two balls", "soars over all cover"). `power` (per fighter, default 1.0) is read from `data/power.json`
(`include_str!`), written by Task 10.

- [ ] Write `studio/tools/bar_fight/make_table.py` (reads the two CSVs, writes `src/table.rs` with names, flights, landings, forms,
  levels, and `count`/`ignore_cover`/`weaken`/`trick` filled by keyword rules plus a small hand list); run it; hand-check the 147 rows.
- [ ] Tests: `table_matches_csv` (reads `docs/studio/bar-fight/*.csv`: every fighter, attack name, flight, landing, special name,
  level and form equal); `form_counts` (2 SHOTS 23, WAVE 15, FAN 14, 3 SHOTS 12, BIG RING 10, CRASH 10, SHIELD 9, TRAP 9, GIANT 8,
  BEAM 7, FREEZE 6, EVERY BALL 6, SWARM 5, TRICK 5, MANY SHOTS 4, CHAIN 3, COVER 1); `trick_kinds` (the 5 trick specials map to
  Copy, LightsOut, Shrink, SlipThrough, Rewind); `fighter_without_kit_refused` (`kit("TARGET DUMMY")` is `None`).
- [ ] `crates/bf-content/tests/bar_kits.rs` `every_ported_fighter_has_a_kit` (every `registry::PORTED` name) comes with Task 17, when
  bf-content depends on bf-barfight; until then the same 49 names are checked in `table_matches_csv`.
- [ ] Commit.

### Task 5: flights (`src/flight.rs`)

**Produces:** `pub struct Path { pub pts: Vec<[f64; 2]>, pub back_from: Option<usize> }` (points every 2 units; `back_from` is where
a boomerang turns); `pub fn path(f: Flight, variant: u8, from: [f64; 2], to: [f64; 2]) -> Path`; `pub fn variants(f: Flight) -> u8`
(Straight 1, Curve 4, Wave 2, Homing 4, Boomerang 2, Bank 2, Steps 2); `pub fn beats(f: Flight) -> f64` (flight time to the first
contact: Straight 2, Curve 2.5, Wave 3, Homing 3.5, Boomerang 2, Bank 2.5, Steps 3).

Shapes: a path starts on the shooter's rim and runs through the aim point and on (`3*BALL_R` past it, or to the page edge); Curve
bends +-0.25 or +-0.5 of the distance at its middle; Wave swings 24 either side, 2.5 waves, phase 0 or half; Homing leaves at +-35 or
+-70 degrees off the straight line and curves in; Boomerang bends +-0.35 out and comes back mirrored to the shooter; Bank reflects off
the top (y 0) or bottom (y 640) edge; Steps goes in three steps, up-then-across or down-then-across. All points stay on the page.

- [ ] Tests: `straight_reaches_aim`; `curves_bend_both_ways`; `bank_touches_an_edge`; `boomerang_comes_back`; `paths_stay_on_page`
  (every flight and variant, 100 random pairs); `same_input_same_path`.
- [ ] Implement, test, commit.

### Task 6: the world and the normal shot (`src/world.rs`, `src/shot.rs`)

**Produces:** `pub struct BallState { pub side: Side, pub idx: u8, pub x: f64, pub y: f64, pub hp: f64, pub hp0: f64, pub shield: bool,
pub frozen: bool, pub weakened: bool, pub pending: Vec<Pending> }` (`fn alive()`); `pub struct Pending { pub damage: f64, pub by: usize,
pub from_turn: u32 }`; `pub enum StatusKind { Frozen, Thawed, Shield, ShieldBroken, Weakened, Pending, Healed(f64) }`; `pub struct World { pub balls: Vec<BallState>, pub cover: CoverGrid }` (`Clone`);
`pub struct Planned { pub hits: Vec<PlannedHit>, pub bites: Vec<PlannedBite>, pub writes: Vec<CoverPiece>, pub status: Vec<(usize, StatusKind)>,
pub pending: Vec<(usize, Pending)>, pub traces: Vec<Trace> }` with `PlannedHit { slot: u8, ball: usize, damage: f64, x: f64, y: f64 }`
(slot = eighth of the hit bar, 0 = the one), `PlannedBite { slot: u8, x: f64, y: f64, r: f64 }`, `Trace { flight: Flight, path: Path,
contacts: Vec<(f64, u8)> }` (arc-length fraction of each contact and its slot); `pub fn fire(world: &World, shooter: usize, attack: &Attack,
dmg: f64, variant: u8, aim: [f64; 2]) -> Planned` (pure); `pub fn apply(world: &mut World, p: &Planned, owner: Owner) -> Applied`
(`Applied { pub dealt: Vec<(usize, f64)>, pub popped: Vec<usize> }`: damage capped at HP, shields take a whole hit and break).

Rules: walk the path; the first ball (not the shooter) or solid cell is the first contact, on slot 0. Friendly fire everywhere: a
friend is hit like an enemy. Plain: damage to that ball, or a bite of radius 12 when it is cover. Area: every ball within `r` (both
sides), bite `0.6r`. Pierce: through balls (falling off), stops at cover (bite 12). Chain: from the ball hit to the nearest other live
ball within reach (either side), each jump the next eighth. Split: on contact, three pieces from the contact point, each hitting the
first thing within reach, slots 1 to 3. Sticky: damage now and a `Pending` on the ball. MakesCover: damage and a written NoteHead
between the ball and the shooter. Dig: bites (radius 9, every 6 units) along the path through cover and hits the ball. A
boomerang's way back is walked too (slots after the first contact). Multi-hit attacks repeat on consecutive slots.

- [ ] Tests (small hand-made worlds): `plain_hits_first_ball_on_line`; `friend_in_the_way_takes_the_hit`; `area_hits_everything_in_ring`;
  `pierce_hits_two_in_a_row`; `chain_jumps_to_nearest_even_a_friend`; `split_makes_three_pieces`; `sticky_leaves_pending`;
  `makes_cover_writes_between`; `dig_tunnels_through_cover`; `cover_stops_plain_and_bites`; `shield_takes_one_hit`;
  `damage_capped_and_pops`.
- [ ] Implement, test, commit.

### Task 7: the 17 special shapes (`src/special.rs`)

**Produces:** `pub struct SpecialCtx { pub enemy_last: Option<&'static Special>, pub lost_last_enemy_turn: Vec<(usize, f64)> }`;
`pub fn fire_special(world: &World, shooter: usize, kit: &Kit, sp: &Special, dmg: f64, variant: u8, aim: [f64; 2], ctx: &SpecialCtx)
-> Option<Planned>` (`None` when a trick has nothing to work on: Copy with no enemy special yet, Rewind with nothing lost); marks: `Planned` gains `marks: Vec<PlannedMark { slot: u8, x: f64, y: f64, r: f64 }>`
(every special leaves one where it struck: SV2).

Rules: the numbers in Task 4; hits of TwoShots/ThreeShots on beats (slots 0, 2, 4), ManyShots on beats (4) or eighths (8),
EveryBall/Swarm/Chain one ball per eighth in order of distance; Beam hits everything on its line at slot 0 and digs its line;
Wave hits each enemy ball once, in order across, half damage when cover lies between the middle line and the ball; Crash and
EveryBall come from above (ignore cover); Shield sets `shield` on every live ball of the side then fires the normal attack; Cover writes
a wall of NoteHead pieces (s 0.7) on the side's inner edge in front of its balls, then the normal attack; Trap puts a `Pending`;
Freeze sets `frozen`; Shrink and Oboe's ILL WIND set `weakened`; Rewind heals (never revives a popped ball).

- [ ] Tests: one per form (`two_shots_on_beats_one_and_two` ... `trick_copy_needs_an_enemy_special`), each on a fixed world, asserting
  the defining effect (slots, balls hit, cover cut, status set).
- [ ] Implement, test, commit.

### Task 8: the team brain (`src/brain.rs`)

**Produces:** `pub enum Choice { Shot { target: usize, variant: u8 }, Special { level: Level, target: usize, variant: u8 },
Open { blocked: usize, variant: u8 } }`; `pub struct Decision { pub choice: Choice, pub planned: Planned, pub value: f64 }`;
`pub fn decide(world: &World, side: Side, shooter: usize, kit: &Kit, avail: &[Level], dmg: f64, ctx: &SpecialCtx, next: Option<usize>,
rng: &mut Generator) -> Decision`.

Value of an option (on a copy of the world): enemy damage dealt (capped at HP) + 150 per enemy pop + 1000 if it ends the match - 1.0
x friendly damage - 250 per own pop + 40 for a special + a jitter of +-6 from `rng` (drawn once per option, in option order).
Options: the normal attack at every live enemy ball with every variant of its flight (aimed at the ball's centre), and every available
special the same way (Wave, EveryBall, Beam, Shield, Cover and Rewind once, not per target). FR2: an option that hurts a friend is
dropped unless the enemy loses more than the friend. When no option damages an enemy or the best is worth under 60, `Open` options
are added: the normal attack at each enemy ball whose line is blocked by cover; its value is 0.6 x the best value the side's next
shooter (`next`, or itself when alone) would have after that bite. Pick the highest value; ties go to the earlier option.

- [ ] Tests: `takes_the_kill`; `avoids_friend_when_not_worth_it`; `takes_friend_shot_when_enemy_loses_more`;
  `opens_a_hole_when_all_hidden`; `uses_special_when_better`; `same_rng_same_choice`; `no_trick_with_nothing_to_work_on`.
- [ ] Implement, test, commit.

### Task 9: the match (`src/play.rs`, `src/record.rs`, `src/setup.rs`)

**Produces:** `pub struct Setup { pub names: [String; 2], pub kits: [&'static Kit; 2], pub bar: BarSettings, pub clock: Clock,
pub handicap: [f64; 2], pub dmg_scale: f64, pub seed: u64 }`; `Setup::from_fight_file(ff: &FightFile, seed: u64) -> Result<Setup, BarError>`
(plain-words errors: not a Bar Fight file, a fighter with no kit); `pub fn run(setup: &Setup, record: bool) -> Match`;
`pub fn scale(clock: &Clock, balls: u8) -> f64` = `13 / clock.ko_mean() * TEAM[balls-1]`, `TEAM = [1.0, 1.0, 1.05, 1.1]` (Task 10
tunes); the record (serde `Serialize`):

```rust
pub struct Match { pub names: [String; 2], pub seed: u64, pub clock: Clock, pub settings: BarSettings, pub balls: Vec<BallInfo>,
    pub cover: Vec<CoverPiece>, pub opener: Side, pub turns: Vec<Turn>, pub unlocks: Vec<Unlock>, pub winner: Option<Side>,
    pub ko_turn: Option<u32>, pub t_ko: Option<f64> }
pub struct BallInfo { pub side: Side, pub idx: u8, pub x: f64, pub y: f64, pub hp0: f64 }
pub struct Turn { pub n: u32, pub side: Side, pub ball: Option<usize>, pub t_aim: f64, pub t_one: f64, pub t_end: f64, pub play: Play,
    pub aim: Option<Aim>, pub traces: Vec<Trace>, pub hits: Vec<Hit>, pub bites: Vec<Bite>, pub writes: Vec<Write>, pub marks: Vec<Mark>,
    pub status: Vec<Status>, pub hp: Vec<f64>, pub opened: bool, pub through_hole: bool }
pub enum Play { Shot, Special { level: Level, name: String, form: Form }, Open, Lost, Over }
pub struct Aim { pub ball: usize, pub x: f64, pub y: f64, pub ring: f64 }
pub struct Hit { pub t: f64, pub ball: usize, pub by: usize, pub from_turn: u32, pub damage: f64, pub friendly: bool, pub popped: bool,
    pub shielded: bool, pub x: f64, pub y: f64 }
pub struct Bite { pub t: f64, pub x: f64, pub y: f64, pub r: f64 }   pub struct Write { pub t: f64, pub piece: CoverPiece }
pub struct Mark { pub t: f64, pub x: f64, pub y: f64, pub r: f64, pub form: Form }
pub struct Status { pub t: f64, pub ball: usize, pub what: StatusKind }
pub struct Unlock { pub t: f64, pub side: Side, pub level: Level }
```

Rules: `rng = Generator::new(seed)`; draw order: spots, cover, the coin toss (`opener = A` when the first draw is below 0.5), then
brain jitter turn by turn. Turns alternate from the opener; each side's next ball goes round in index order skipping popped balls
and a frozen ball (which then thaws); a side whose only live balls are frozen loses the turn (`Play::Lost`, they thaw). At `t_aim`
pending damage on any ball goes off (hits recorded in this turn with their `from_turn`); a K.O. there ends the match (`Play::Over`).
Available: LV2 when `t_aim >= 12` and LV3 when `t_aim >= 24`, each back from the side's own turn `j+2` after firing on own turn `j`;
LOW once when the side's total is under 250 at `t_aim`. Unlocks: LV2 and LV3 at 12 and 24 for both sides, LOW at the hit that took
the total under 250. Hit time = `clock.eighth(n, slot)`. Damage = base x kit power x `handicap[side]` x `dmg_scale` x `scale` x 0.6
when the shooter is weakened (which then clears). After each hit: pops; when a side has no live ball the other side wins, `ko_turn` =
this turn, `t_ko` = that hit's time; stop. Stop without a winner after `max_turns`. `through_hole`: the turn's trace crosses cells its
own side opened on purpose and it hits an enemy. With `record = false` traces keep only their contacts (the search does not draw).

- [ ] Tests: `same_seed_same_match` (serde JSON equal); `coin_toss_both_ways` (seeds 1..=400: each side opens 40 to 60 percent);
  `duel_order` (1 a side: A1 B1 A1 or B1 A1 B1); `four_a_side_order` (and skips popped); `hp_split` (1000, 500, 333/333/334, 250);
  `hits_on_the_grid` (every hit time is an eighth of its turn's hit bar or its `t_aim`); `ko_ends_match`; `frozen_last_ball_loses_turn`;
  `low_fires_once`; `recharge_two_own_turns`; `unlock_times`; `setup_refuses_a_fighter_without_kit` (TARGET DUMMY: an `Err` in plain
  words); `speed` (release: at least 300 matches a second on one core at 3 a side).
- [ ] Implement, test, commit.

### Task 10: tuning (`crates/bf-barfight/examples/tune.rs`)

**Produces:** `cargo run --release -p bf-barfight --example tune -- [--bars 30] [--balls 3] [--cover 0.5] [--seeds 40] [--write]`:
plays every ordered pair of the 49 kits (`--seeds` each, from seed `1 << 40`), prints per fighter its win share and the K.O. turn
histogram; `--write` repeats `power *= (0.5 / share)^0.5` for 6 rounds and writes `data/power.json` (sorted keys, 3 decimals).
Then it reports, at bars 24, 30, 36, 44 and balls 1 to 4 and cover 0, 0.5, 1, the share of matches whose K.O. falls on a K.O. turn
and the fit share of a simple filter (K.O. turn, 2 lead changes on the totals with 50 HP hysteresis, every ball shot, both sides
fired LV2 and LV3); adjust `TEAM` and the reference 13 in `scale` until the K.O. turn is the most common K.O. at every setting and
the fit share is at least 3 percent.

- [ ] Run it, write `data/power.json`, set `TEAM`; record the report in the task's commit message (win share range, fit shares).
- [ ] Commit "Bar Fight: tuned kits".

## Stage 2: story, search and balance (`bf-story`, `bf-cli`)

### Task 11: closure-based search, stats and balance (`bf-story`)

**Produces:** `pub fn search_by(fight: &(dyn Fn(u64) -> Result<Candidate, String> + Sync), opts: &SearchOpts, progress: &(dyn Fn(SearchProgress) + Sync),
cancel: &AtomicBool) -> SearchResult`; `pub fn stats_by(fight: &(dyn Fn(u64) -> Result<Candidate, String> + Sync), seeds: Range<u64>, workers: usize,
cancel: &AtomicBool) -> Result<Stats, Halt>`; `pub enum KoBy { Median, Mean }`; `pub struct BalanceTarget { pub win_share: f64, pub ko: f64,
pub ko_by: KoBy, pub band_win: (f64, f64), pub band_ko: (f64, f64) }` with `pub const BOXING: BalanceTarget` (today's 0.5, 50.5,
Median, (0.40, 0.60), (49.0, 52.0)); `pub fn auto_balance_by(plan: &BalancePlan, target: &BalanceTarget, fight: &(dyn Fn([f64; 2], u64) ->
Result<Candidate, String> + Sync), start: [f64; 2], workers: usize, progress: &(dyn Fn(BalanceProgress) + Sync), cancel: &AtomicBool)
-> Result<BalanceResult, Halt>`; `pub fn in_band_for(stats: &Stats, target: &BalanceTarget) -> bool`. `search`, `stats_until`,
`auto_balance` and `auto_balance_with` become thin wrappers over these with boxing's `fight_of` and `BOXING`. With `KoBy::Mean`
round B aims the mean K.O. time over the evaluation fights (no K.O. counts as the stats' no-K.O. time).

- [ ] Tests: every existing `cargo test --release -p bf-story` test unchanged and green; `search_by_matches_search` (a boxing set-up
  through both: equal results); `boxing_target_is_today`.
- [ ] Implement, test, commit.

### Task 12: Bar Fight's story and verdict (`bf-story/src/bar.rs`)

**Produces:** `pub struct TurnMark { pub t: f64, pub side: u8, pub ball: u8, pub damage: f64, pub friendly: f64, pub pops: u8,
pub own_pops: u8, pub special: Option<(u8, String)>, pub ko: bool, pub cover_only: bool, pub through_hole: bool, pub lost: bool }`
(damage in shown HP; `special` = level 2, 3 or 0 for LOW, and its name); `Story` gains `pub turns: Vec<TurnMark>` (empty for boxing;
update its literal constructions); `pub struct BarSheet { pub t_ko: (f64, f64), pub min_lead_changes: u32, pub hp_x: f64 }`
(`BarSheet::new()` = (49.0, 53.0), 2, 10.0); `pub fn bar_story(m: &Match) -> Story`; `pub fn judge(m: &Match, sheet: &BarSheet) -> Candidate`;
`pub fn fight_bar(setup: &bf_barfight::Setup, sheet: &BarSheet) -> Result<Candidate, String>`; `pub const LEAD_HYST: f64 = 50.0`.

Story in boxing's units (HP / 10, so `hp_x` 10 shows 1000): `winner` side index, `t_ko` = `t_one(ko_turn)`, `lead_changes`/`lc_t`
on the side totals after each hit with 50 shown HP hysteresis from the first hit, `winner_hp` = winner's total / 10, `firsts` and
`caps` = every special's first use `(t, side, name)`, `lows` = LOW names fired, `lead` = `(t, (A - B)/10)` after each hit, `max_gap` 0,
`turns` (a turn's damage counts every hit with its `from_turn`). Verdict: fits when the K.O. turn's one is in `t_ko`, lead changes >=
`min_lead_changes`, every ball shot before it popped, and each side fired LV2 and LV3. Score, rounded to 2 places: `2*min(4, lc-2)`
+ 3 if a lead change after 40 s + `1.5*(specials fired - 4)` + 2 if both LOWs fired - `2*|t_ko - 51|`; no close-finish term. Misses
in plain words: "K.O. at 47.3 s (needs 49 to 53 s)", "no K.O.", "1 lead change (needs 2)", "a TUBA ball never shot", "TRUMPET never
fired its LV3".

- [ ] Tests: `story_of_a_scripted_match`; `fits_needs_all_four`; `stomp_scores_like_a_close_one` (winner 60 vs 5 HP, otherwise equal:
  equal scores); `one_lead_change_fallback` (`min_lead_changes = 1` lets a 1-change fight fit); `late_pending_ko_counts_in_its_turn`.
- [ ] Implement, test, commit.

### Task 13: the command line runs Bar Fight (`bf-cli`, sample file)

**Files:** `crates/bf-cli/src/main.rs` and `src/cmd/{sim,story,search,balance}.rs` (or where each lives), create
`studio/fights/bar/trumpet_vs_tuba.toml` (game bar_fight, 3 a side, cover 0.5, mix 0.5, a theme at 118 bpm).

Each of `sim`, `story`, `search`, `balance`, `hash` checks `ff.game` first. Bar Fight: `sim` prints one line per turn ("t13 A2
TRUMPET FANFARE -> B1 -212 pop") and `--out x.json` writes the `Match`; `story` prints the story, verdict and a text turn strip;
`search` uses `search_by(&|s| fight_bar(..))`; `balance` uses `auto_balance_by` with `BalanceTarget { win_share 0.5, ko: mean of
t_one(ko_turns), ko_by Mean, band_win (0.40, 0.60), band_ko (49.0, 53.0) }`; `hash --seeds` hashes the JSON.

- [ ] Tests in `bf-cli/tests/e2e.rs`: `bar_fight_sim_story_search` (sim writes JSON with 1 to 19 turns; search `--max 3000` finds
  at least one fit; story of that seed says it fits).
- [ ] Implement, test, commit; push; open the draft PR into `claude/project-thread-h102zt`.

## Stage 3: the picture (`bf-picture/src/page/`, `bf-content`)

Frames are 360 by 640, a pure function of the frame number (`Send + Sync`), drawn with `bf_picture` primitives (`bold/px.rs`
`Surface` shapes and `ink_*`, `font.rs` `text_mask`/`stamp`, `ring/hud.rs` `big_text`, `img::Rgb8`). Paper (244, 236, 218) with a faint
seeded fibre, ink (30, 26, 38), the desk around the page (34, 30, 44). `bf-picture` depends on `bf-barfight`.

### Task 14: the page layer and the follow cam (`page/{mod.rs,paper.rs,camera.rs}`)

**Produces:** `pub struct BarArt { pub names: [String; 2], pub colors: [[u8; 3]; 2], pub darks: [[u8; 3]; 2], pub sprites: [BallSprites; 2],
pub number_size: f64, pub request: Option<RequestArt>, pub fps: u32 }` (`BallSprites`: an RGBA ball image per whole radius 8..=48,
made by Task 17); `pub struct BarPicture` with `fn new(m: Arc<Match>, art: BarArt) -> BarPicture`, `fn nf(&self) -> usize`,
`fn frame(&self, f: usize) -> Rgb8`, `fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog)`, `fn cover_frame(&self) -> Rgb8`;
`pub struct CamKey { pub t: f64, pub cx: f64, pub cy: f64, pub z: f64 }`; `pub fn cam_plan(m: &Match) -> Vec<CamKey>`;
`pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64)`; `pub fn picture_time(m: &Match, t: f64) -> f64` (the hit stop).

The static page is drawn once at twice the page size: paper, five staff systems (lines 9 apart) across the page, bar lines every 180,
a clef at each system's start, the cover pieces in ink. A frame maps page to screen as `sx = (x-cx)*z + 180`, `sy = (y-cy)*z + 320`
(`z` 0.5 shows the whole page). Camera (design 6.1): bar 1 whole page; at each `t_aim` glide to frame the shooter and its target ring
(60 margin, z 0.5..1.4); from launch follow the shot's head, pushing in up to +0.15; at `t_one` punch in +0.12 over a sixteenth and
hold the picture still for that sixteenth (`picture_time` returns `t_one` inside it; the camera uses picture time); stay on the hit until
the next `t_aim`; multi-hit specials hop hit to hit, wide ones (Beam, Wave, BigRing, Fan, EveryBall) pull back to fit what they hit;
after the K.O. push in to 1.8 on the K.O. shooter over the rest of its bar and hold through victory; over the last bar glide back to
bar 1's view. Every move starts on a beat; eased in and out; nothing moves with the beat.

- [ ] Tests: `zoom_in_range` (real matches: 0.5..=1.4, up to 1.8 only after the K.O.); `moves_start_on_beats`; `loop_view_matches`
  (camera at 0 and at 61 - 1/30 equal); `no_bounce_between_moves` (zoom monotonic inside every glide); `hit_stop_is_a_sixteenth`.
- [ ] Implement, test (`cargo test --release -p bf-picture page::`), commit.

### Task 15: balls, holes, shots and specials on the page (`page/{balls.rs,shots.rs,specials.rs,looks.rs}`)

**Produces:** `pub enum Glyph` (a set of ink-drawn shot shapes: note head, eighth, beamed pair, star, bolt, ring, disc, blade, hammer,
cup, hat, leaf, flame, bubble, wave, key, record, spark and others the looks need); `pub struct ShotLook { pub glyph: Glyph, pub size: f64,
pub trail: Trail, pub spin: f64, pub count: u8 }`; `pub fn shot_look(fighter: &str) -> ShotLook` (all 49, each echoing its attack in
Appendix A, e.g. Trumpet three gold note blasts, Bass Trumpet a spinning hammer, Synth a patch cable); drawing functions called by
`BarPicture::frame`.

Draws: balls from `BarArt.sprites` at radius `BALL_R*z`; the target ring closing in on the aim during the aim bar (as big as the shot's
reach); shots along their traces (position from the trace's contact keys and the launch at `t_one - beats*beat`), in the fighter's colour
with an ink edge and trail; bites as torn holes (the desk shows through, ragged seeded edge, thin ink rim) from their time on; written
cover appearing over an eighth; marks that stay (burn, crack, ink ring by form); a pop: the ball's ring shatters (8 shards, half a beat)
and a quarter-rest symbol stays at its spot; frozen balls an ice outline until their skipped turn; shield domes until broken;
pending charges and weakened marks on the ball; each special form's own visual (Beam a thick line, Wave a band sweeping the enemy side,
BigRing expanding rings, Crash a marked spot then a drop, Giant the glyph three times as big, Fan five, Swarm small homing glyphs, Chain
ink links, Trap a glyph sitting on the ball, Freeze ice, Shield domes, Cover a fog wall, LightsOut a slow vignette that never flashes);
a side banner naming the special during its aim bar (light plate, ink words, the fighter's colour edge).

- [ ] Tests: `every_fighter_draws` (each kit vs TUBA, 2 a side, frames at aim, flight, hit and after: no panic, deterministic);
  `hole_stays` (a pixel inside a bite is the desk colour from the bite on); `pop_leaves_a_rest`; `shot_on_its_path`
  (`shot_pos(trace, t)` at a contact time equals the contact point).
- [ ] Implement, test, commit.

### Task 16: the screen (`page/{hud.rs,cards.rs,minimap.rs}`)

Draws (design 6.2), every word logged in `DrawLog` and inside `SAFE`: the top bar (y 100 to 146; per side its name, total and a bar
per ball, the shooter's bar edged red, LV2/LV3/LOW pills lit when ready); eight beat dots under it (the fifth red, the current eighth
filled; hidden on the line-up and after the K.O.); damage numbers with today's hit-impact look (`bold/hits.rs`: make its `text`,
`text_ex`, `text_size` `pub(crate)` and add `pub fn draw_number(img, log, x, y, value, hitter: [u8; 3], size_x: f64, friendly: bool)`),
friendly fire in red; the K.O.: a big gold (255, 214, 96) K.O. number with an ink edge and the losing side's bars breaking; the mini-map
(x 22 to 118, y 414 to 499: page, cover, balls by colour, the camera's view box); the line-up card on bar 1 (both teams, the turn order
numbers 1, 2, 3 in turn order between them, VS, a red BAR FIGHT stamp, the pinned request comment as boxing's card draws it, see
`docs/studio/2026-12-09-intro-card-hooks-design.md`), its balls flying to their page spots over bar 1's last beat; the winner card
over the victory bars (every winning ball, each one's damage, a star on the top scorer, CALLED IT / NOT TODAY and the end ask when there
is a request); over the last bar the card returns so the last frame meets frame 0. No whole-screen flashes.

- [ ] Tests: `words_inside_safe_area` (logged boxes every 0.25 s of a real match); `cover_frame_is_the_line_up`; `ko_number_is_gold`;
  `winner_card_has_every_ball`; `last_frame_meets_first` (mean absolute difference under 6).
- [ ] Implement, test, commit.

### Task 17: building the picture from a fight file (`bf-content/src/bar_picture.rs`, `bf-cli frame`)

**Produces:** `pub fn build_bar_picture(m: Arc<Match>, ff: &FightFile) -> Result<BarPicture, ContentError>`: colours from the roster,
ball sprites per radius as the app's `ball_portrait` makes them (`worn_mesh`, `worn_look`, the roster `view`, `title_closeup` or
`render_sprite`, then `draw_big_ball` with the look's glass and the fighter's colour), `number_size` and request texts from the file;
`bf-content` depends on `bf-barfight`. `ballfight frame <bar file> --seed N --t T --out f.png` draws a Bar Fight frame.

- [ ] Tests: `bf-content/tests/bar_kits.rs` (`every_ported_fighter_has_a_kit`, from Task 4) and `bar_picture.rs`
  (`builds_for_every_fighter` at frame 900, `frames_repeat` byte-equal).
- [ ] Implement, test, commit. Render 8 stills of a found fit (line-up, aim, flight, hit, special, pop, K.O., winner card), look at them,
  fix what reads badly.

## Stage 4: the music (`bf-sound`, Composer 2, `bf-content`)

### Task 18: the Bar Fight score (`bf-sound/src/music/bar.rs`, `layers.rs`, `bf-content/src/composer2/turns.rs`,
`bf-content/src/bar_soundtrack.rs`, `bf-cli sound`)

**Produces:** in bf-sound `pub struct BarScore { pub bar: f64, pub n_bars: usize, pub lineup: Vec<u8>, pub turns: Vec<BarTurn>,
pub ko: Option<(f64, u8)>, pub victory: Option<usize> }` and `pub struct BarTurn { pub side: u8, pub aim_bar: usize, pub special: bool,
pub hits: Vec<f64>, pub pops: Vec<f64>, pub low_sting: Option<f64>, pub ramp: f64 }` (bf-sound does not depend on bf-barfight;
bf-content builds it from the `Match`); a `Bed` method with a default, written once in `LayeredBed`,
`fn play_bar_fight(&self, ctx: &MusicCtx, mix: &mut Mix, score: &BarScore)`; `pub fn score_bar(ctx, bed, sounds, score) -> Result<Mix, MusicError>`
(music only: none of `score()`'s boxing sound effects); in Composer 2 `pub fn write_turns(theme: &str, ctx: &mut MusicCtx, score: &BarScore,
swung: &dyn Fn(f64) -> f64) -> Result<(), ContentError>`; in bf-content `pub fn build_bar_soundtrack(m: &Match, ff: &FightFile) -> Result<Soundtrack, ContentError>`.

Rules (design 7): bar 1 plays the opening groove and the turn order (one note per ball on eighths, the opener's side first, each in
its instrument, then a VS hit by both); an aim bar keeps the band's groove, a special's aim bar is stop time (hi-hat only, the band
crashes back on the one); each hit is one plain kick and snare at its time; a pop rests the whole band for one beat and rings like glass
(`synth::chime` at the bed's pop pitches); only the shooter's side writes a tune on its two bars (no backing for anyone else); the
technique ramp climbs turn by turn and the last three turns before the K.O. window sit at its top (`ramp` 1: coolest riffs and special
techniques, not more notes, drums unchanged); a special: the whole side plays a fanfare together (one bus, unison or chord by team
size) with the band on each hit; a low sting when a side unlocks LOW; the K.O.: tape stop at `t_ko` (music only); two bars of victory
by the whole winning side (`write_solo` for 2 bars), then the opening groove to the end so the 61 s loops. The `MusicCtx` comes from a
boxing-shaped recording the `Match` gives (`HP` side totals / 10 per frame, a `hit` event per hit between sides, a `ko` event) and a
`Show` whose times are set for Bar Fight; levels and master as boxing (`polish::master`, `fix_sound`). `ballfight sound <bar file> --out a.wav`.

- [ ] Tests: `stop_time_is_hat_only`, `band_rests_a_beat_after_a_pop`, `kick_and_snare_on_each_hit`, `silent_after_tape_stop` (bf-sound,
  `testkit::context()`); `only_the_shooter_plays`, `notes_in_their_range`, `victory_is_two_bars`, `opening_plays_the_order`
  (Composer 2, on a scripted score); `bar_soundtrack_levels` (-14 LUFS +-0.5; each side 3 dB +-1.5 over the band by `heard::over_band`;
  the loop join smooth) in bf-content.
- [ ] Implement, test, commit. Render the audio of the Task 17 fit and check the levels report.

## Stage 5: the render (`bf-export`, `bf-cli`)

### Task 19: the Bar Fight render job (`bf-export/src/bar_job.rs`)

**Produces:** `pub fn run_bar_job(ff: &FightFile, m: Arc<Match>, opts: &JobOpts, on: &(dyn Fn(JobEvent) + Sync), cancel: &AtomicBool)
-> Result<PathBuf, ExportError>` with the same stages, events, output folder naming, `cover.png` (the line-up card, `upscale3`),
`caption.txt`, `audio.wav` and encoder as `run_job`, reusing its private helpers (make `draw_in_order_at`, `TempFolder`, `verify_until`
`pub(crate)`-reachable from the new module; do not change `run_job`); checks: safe zone (notes only), loudness, levels, loop picture
and audio, and two new notes-only checks `hits_on_grid` and `ko_in_window`. `ballfight render` and `check` dispatch on the game.

- [ ] Tests: `bar_job_makes_a_clip` (frames 0..60 at 30 fps with the system ffmpeg; skips like boxing's when ffmpeg is missing);
  e2e `bar_fight_whole_render` (`#[ignore]`, whole 61 s).
- [ ] Implement, test, commit. Render the whole fit video in the cloud, look at stills and the levels, post it to Aedan as progress.

## Stage 6: the app (`bf-app`)

### Task 20: the draft carries the game (`model/draft.rs`, `engine/convert.rs`, `state/mod.rs`, `state/fight.rs`)

`Draft` gains `#[serde(default)] pub game: Game` and `#[serde(default)] pub bar: BarSettings`; `convert::build` writes them into the
`FightFile`, `draft_of` reads them; `FightKey` gains the game and the settings; in `refeed` a game change counts like a fighter change
(captions and card re-described, stars and pictures reset); Bar Fight's tempo uses `bar_fight_bars` (never 25 bars).

- [ ] Tests: `draft_round_trip_bar_fight`; `old_drafts_load_as_boxing` (an `autopilot.toml` and a `queue.json` from `tests/compat/`);
  `boxing_file_unchanged` (convert of a boxing draft gives today's TOML); `bar_fight_avoids_25_bars`; `game_change_redescribes`.
- [ ] Implement, `cargo test --release -p bf-app --lib`, commit.

### Task 21: the engine side of the desk (`engine/{balance,search,finder,frames,takes,jobs,content}.rs`)

Every handler branches on the draft's or file's game: balance (`auto_balance_by` with Task 13's target; the app's Fair stays win share
40 to 60 percent), search (`search_by` with `fight_bar`, the game in the search key so caches never mix), finder (autopilot), card frames
and previews (`build_bar_picture` frames at the story's card times), takes (`BarPicture` as a `FrameSource`, `build_bar_soundtrack`),
jobs (`run_bar_job`), describe (Bar Fight captions). "Also accept 1 lead change" sets the Bar Fight sheet's `min_lead_changes` to 1.

- [ ] Tests: `bar_search_finds_fits` (real engine, `--max` small); `bar_balance_runs` (small plan); `one_lead_change_finds_more`;
  `bar_take_plays` (frame source draws, soundtrack length).
- [ ] Implement, test, commit.

### Task 22: the desk (`model/desk.rs`, `screens/{recipe,more,desk}.rs`, `widgets/`)

`RecipeRow` gains `Mode` (first) and `Page`; `RecipeRow::ALL` is replaced by `pub fn rows(game: Game) -> &'static [RecipeRow]` (Boxing:
Mode, Request, Fighters, Show, Balance, Music, Caption; Bar Fight: Mode, Request, Fighters, Page, Balance, Music, Caption), every user
of `ALL` updated (recipe.rs, guide.rs, ui tests small_window.rs, desk_tests.rs, state/tests.rs). Mode: a two-way switch (Boxing /
Bar Fight); flipping runs Balance and Find fights again. Fighters gains Balls a side (1 2 3 4, default 3) in Bar Fight. Page: Cover and
Mix sliders (`widgets::slider::bar_slider`, re-run only on `released`) and a page preview (a new frames command drawing the empty page
for the settings and the pair, like `ArenaPreviews`). Summaries and More titles per row.

- [ ] Tests: `rows_per_game` (desk_tests), `slider_release_reruns` (recipe_tests), `mode_flip_reruns` (state tests). The desk's UI
  snapshots change; they are re-made and checked on the PC in Task 24.
- [ ] Implement, test, commit.

### Task 23: Bar Fight on cards, the timeline, autopilot, Episodes and captions

`StoryView` gains `game: Game` and `turns: Vec<TurnMark>` (`engine/search.rs story_view` fills them). `StoryTag` gains `ThroughTheHole,
TwoInOne, FriendlyFire, LastBallStanding, Stomp`; `pub fn tags_for(game: Game) -> &'static [StoryTag]` replaces `ALL` for the chips;
`tags` for Bar Fight: Comeback (120 shown HP behind), Photo finish (winner 30 shown HP or less: start, set so it marks about as often as
boxing's), Back and forth (4 lead changes), Last-second swing (a lead change in the K.O. turn or the one before), Through the hole,
Two in one, Friendly fire (a side popped its own ball), Last ball standing (2 or more a side, the winners down to one ball), Stomp
(winners 500 shown HP or more). `highlights` for Bar Fight: every pop, every special and the K.O. turn; `card_times`: the middle turn,
the last lead change, the K.O. turn. A turn strip widget (`widgets/turn_strip.rs`, `small` for cards and review, `paint` for the Story
lane; one block per turn in the shooter's colour, height by damage, a white ring per pop, a star per special, gold for the K.O. turn, an
outline for a cover-only turn); cards, review and the timeline pick it by game; result words "TRUMPET wins by 412 HP . K.O. turn 13".
Autopilot: `PairShow` and the plan row gain the game (a Boxing / Bar Fight switch column; Bar Fight rows use 3 a side and the default
cover; their Arena and Mood cells show a dash); health and finding per pair and game. Episodes: `VideoFacts`/`FightDetails`/`EpisodeRow` gain the game (`serde(default)`), a
Mode column and filter; a rematch is the same pair in the same game; a request is done in either game (unchanged). Captions: Bar Fight
titles "<A> vs <B> BAR FIGHT", "comment the next bar fight", "#barfight" (`bf_content::starter`). Wording: `tests/ui/wording.rs` NAMES
gets "BAR FIGHT" and "Bar Fight".

- [ ] Tests: `bar_tags` (each tag from a scripted view), `bar_highlights`, `turn_strip_blocks`, `autopilot_row_game_persists`,
  `episodes_filter_by_game`, `rematch_same_game`, `bar_captions`.
- [ ] Implement, test, commit.

## Stage 7: finish

### Task 24: one real video, the PC checks, HANDOFF, merge

- [ ] HANDOFF: a "Bar Fight (Dec 17)" section (what it is, where the code lives, the CLI, tuning, tests); the design doc's link stays.
- [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the changed crates' tests in the cloud.
- [ ] The PC (Remote Control, `F:\!Ai Stuff\InstrumentBattleMachine`, main folder): `cargo test --release --locked -p bf-app --test ui`
  with `UPDATE_SNAPSHOTS=true` for the changed snapshots, look at them, commit them; `-p bf-app` lib and compat; if the PC cannot be
  reached, list the snapshots for the next install.
- [ ] A whole-branch review (fresh reviewer), fixes, then merge the PR into `claude/project-thread-h102zt`. No install.
