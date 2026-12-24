# Stage Dive implementation plan

> **Replaced on 2026-12-23** by [2026-12-23-stage-dive-full-health-plan.md](2026-12-23-stage-dive-full-health-plan.md). The crate it builds, `bf-stagedive`, is gone.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to
> implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. Project rule: once a design is approved,
> build through to merge into the build branch without stopping for approval. No install unless Aedan asks.

**Goal:** a third game, Stage Dive, inside BALLFIGHT Studio: fighters on a square festival stage take two-bar turns to walk and
push each other off into the crowd (one on one best of three, squads, mixed pairs, Free For All) until the last dive lands between
0:49 and 0:53, found, judged, drawn, scored, rendered and run from the desk and autopilot like boxing and Bar Fight.

**Architecture:** a new engine crate `bf-stagedive` (depends only on `bf-core`, like `bf-sim` and `bf-barfight`) turns a set-up and
a seed into a typed `Match` (turn log). It is built first, in parallel with Bar Fight, touching no shared file. Then the branch
takes in Bar Fight's shared parts (the fight file's game switch, bf-story's closure entry points, the turn music, the render job,
the Mode row, the turn strip) and widens them for a third game with up to six fighters: `bf-story` judges a `Match` into the same
`Candidate`, `bf-picture` gets a stage scene (`dive/`), `bf-sound` and Composer 2 play its turns, `bf-export` renders it, `bf-cli`
and `bf-app` dispatch on `game = "stage_dive"`. Boxing and Bar Fight stay byte-identical everywhere.

**Tech stack:** Rust 1.99.1 (edition 2024, `studio/rust-toolchain.toml`), the workspace's own crates; `bf_core::rng::Generator`
for every random draw, `bf_core::dmath` for every transcendental; egui 0.37 for the desk; ffmpeg through `bf-export`.

**Spec:** `docs/studio/2026-12-17-stage-dive-design.md` (sections 5 to 9 are the rules, 10 the calls, 11 what is left to the
builder; Appendix A the 49 powers, Appendix B the 147 specials, also as `docs/studio/stage-dive/powers.csv` and `specials.csv`).
Read it before any task. Bar Fight's plan `docs/studio/2026-12-17-bar-fight-plan.md` (on its branch until it merges) names the
shared parts. Repo map: `docs/studio/HANDOFF.md`, `studio/CLAUDE.md`. The sketch kit the stage is drawn from:
`/mnt/project-files/ballfight-studio/battle-styles/island-design/phase9/page/kit14.js` (read-only).

## Global constraints

- Determinism: same set-up + seed = same match, frames and audio, bit for bit. Random draws only from `bf_core::rng::Generator`
  (seeded once per match from the seed); maths only through `bf_core::dmath`; add `bf-stagedive` to `ENGINE_CRATES` in
  `crates/bf-core/tests/no_std_maths.rs`. No `rand`, no `HashMap` iteration order in results (use `BTreeMap`/`BTreeSet`).
- Boxing and Bar Fight unchanged: their fight files, recordings, frames, audio, searches and tests stay as they are. New fight-file
  keys are written only for Stage Dive. Existing hash and golden tests pass untouched.
- Names: the app says "Stage Dive" (Mode row, Episodes, autopilot plan); the line-up card stamp and titles say "STAGE DIVE";
  captions "<A> vs <B> STAGE DIVE", "comment the next stage dive", tag "#stagedive". File words: `game = "stage_dive"`, table
  `[stage_dive]`, kinds `duel`, `squads`, `pairs`, `free_for_all`. The Tenor Sax's low special keeps its name STAGE DIVE.
- Numbers (design sections 5 and 9): bar 1 is the line-up card; turn n is bars 2n and 2n+1: `t_start(n) = (2n-1)*bar`, pushes land
  on `t_one(n) = 2n*bar`; steps on beats 2 and 3 of the first bar; a push that sends someone off is struck on beat 4 so the dive lands
  on the one; a special's further pushes on later eighths of bar 2; LV2 from 0:12, LV3 from 0:24 (the turn starts at or after);
  LV2/LV3 back two of the holder's side's own turns after firing; LOW once a match; a wall stands 4 bars from the one it goes up on;
  a crack gives way on the next turn's one; wet squares add 1 each, 3 at most; sizes light +1, heavy -1, never under 1; stage 5x5
  for 2 fighters, 6x6 for 3-4, 7x7 for 5-8, 5x5 to 8x8 by hand; the K.O. dive lands in 49..=53 s; Fair is 40 to 60 percent wins,
  a Free For All within 7 points of an even share.
- Video as today: 61 s, drawn 360x640 and scaled x3 to 1080x1920, 30 or 60 fps, loops, safe zone `bf_picture::config::SAFE`;
  audio at -14 LUFS with each fighter `polish::OVER_BAND` (3 dB) over the band; render checks never stop a render.
- Aedan's words that bind the build: no crowd sounds; no word popups over the stage (no SO CLOSE!, OOPS!, attack names); the
  winner is shown on the stage only (no winners' dive, no lifting the loser back up); the camera never bounces to the beat; the
  last turns get cooler riffs, not busier music.
- Stage Dive is outside the every-arena rule (one look: the sunset festival stage); it must not change any boxing arena drawing.
- Gates per task: `cargo fmt --check`, `cargo clippy -p <changed crates> --all-targets -- -D warnings`, the changed crates' tests in
  the cloud (`cargo test --release -p <crate>`); UI snapshots and bf-harness run on the PC through `PC-Tests:` lines in the last
  commit message (at most 10). Never edit `projects/`, `reelkit/`, `series/`. Scratch files such as
  `crates/bf-content/examples/shots8_audio.rs`, `pw1_audio.rs`, `island8_audio.rs` are not for the repo: never `git add -A`,
  commit by path.
- Work in `studio/`, branch `claude/project-thread-9b3qp5`, draft PR #126 into `claude/project-thread-h102zt`. Commit per task.
- Parallel build: until the join (start of Task 11) touch nothing outside `crates/bf-stagedive/`, `tools/stage_dive/` and
  `docs/studio/stage-dive*`, except two lines: `"crates/bf-stagedive"` at the end of the workspace members (plus its
  `[workspace.dependencies]` line) and `"bf-stagedive"` in `ENGINE_CRATES`. On merging Bar Fight, keep both games' lines.

## Review focus

1. **Bar counts at the edges** (24, 25, 26, 37, 42, 44 bars): each count but 25 has a K.O. turn; the desk never makes a 25-bar Stage
   Dive. Tests: Task 1 `ko_turns_match_design_table`, Task 20 `stage_dive_avoids_25_bars`.
2. **Head counts at the ends**: a duel (5x5, rounds, the round card, the loser opens), a squad of 4 against 3 after Balance's extra
   fighter, a Free For All of 3 and of 6 (order skips the fallen, LOW for the last two, no lead rule). Tests: Task 9
   `duel_best_of_three`, `round_card_is_one_turn`, `ffa_order_skips_outs`; Task 2 `extra_fighter_takes_a_square_of_its_half`;
   Task 12 `ffa_has_no_lead_rule`.
3. **Crowded and blocked stages**: a mover boxed in by fighters, walls and holes, or with nobody in reach, still pushes (at nobody);
   slides stop short and never stack; nothing panics. Tests: Task 4 `stops_short_never_stacks`, Task 8
   `boxed_in_mover_pushes_at_nobody`, Task 9 `fuzz_matches_keep_invariants`.
4. **Old files and drafts**: boxing and Bar Fight fight files, `queue.json`, `autopilot.toml`, history without the new keys load as
   before and write back byte-identical. Tests: Task 11 `boxing_and_bar_text_unchanged`, Task 20 `old_drafts_load_as_before`.
5. **A fighter with no Stage Dive row** (TARGET DUMMY, the Voice once it lands): refused in plain words before any fight, greyed on
   the desk, skipped by autopilot and the auto fills, never a panic. Tests: Task 3 `fighter_without_row_refused`, Task 9
   `setup_refuses_a_fighter_without_row`, Task 21 `auto_fill_skips_fighters_without_rows`.

---

## Stage 1: the engine (`crates/bf-stagedive`), in parallel with Bar Fight

Coordinates: `Sq { c, r }`, column 0 at the left, row 0 at the back by the LED wall, row n-1 at the front by the crowd. Side 0 (A) is
the left side, side 1 (B) the right; a Free For All has sides 0..k with one fighter each. Fighters are indexed side by side in
line-up order. Where this plan gives a reading of a row or form, it is the plan's call (design section 11) and every task uses it.

### Task 1: the crate and the turn clock (`src/time.rs`)

**Files:** `studio/Cargo.toml`, `crates/bf-core/tests/no_std_maths.rs`, create `crates/bf-stagedive/{Cargo.toml,src/lib.rs,src/time.rs}`
and one-line stub modules for every later task (`stage`, `lineup`, `kit`, `table`, `world`, `walk`, `power`, `special`, `brain`,
`play`, `record`), so no later task edits `lib.rs`.

**Produces:** crate `bf-stagedive` (lib `bf_stagedive`) depending on `bf-core`, `serde` (derive), `serde_json`; in `time.rs`
`pub struct Clock { pub bars: u32, pub bpm: f64, pub bar: f64 }` (Serialize, Clone, Copy, Debug, PartialEq); `Clock::of_tempo(tempo_bpm:
f64) -> Clock` (the boxing snap: `bf_core::grid::Grid::new(tempo_bpm)`'s `n_bars`, `bpm`, `bar`); `fn beat(&self) -> f64` (bar/4);
`fn t_start(&self, n: u32) -> f64`, `t_one(n)`, `t_end(n)` = `(2n+1)*bar`; `fn step_times(&self, n: u32, steps: u8) -> Vec<f64>`
(1 step: beat 3; 2: beats 2 and 3; 3: beats 2, 2-and, 3 of the turn's first bar); `fn t_strike_off(&self, n) -> f64` (beat 4 of the
first bar); `fn t_slot(&self, n, k: u8) -> f64` = `t_one(n) + k*beat/2` (k < 8); `fn t_tap(&self, n, k: u8, j: u8) -> f64` =
`t_slot(n, k) + j*beat/4`; `fn max_turns(&self) -> u32` = `(bars-1)/2`; `fn ko_turns(&self) -> Vec<u32>` (n with `49 <= t_one(n) <= 53`);
`fn ko_mean(&self) -> f64` (10.5 when empty); consts `LV2_AT = 12.0`, `LV3_AT = 24.0`, `KO_WINDOW = (49.0, 53.0)`, `VIDEO = 61.0`.

- [ ] Tests in `time.rs`: `ko_turns_match_design_table` (bars 24..=44 against design section 9: 24 [10], 25 [], 26 27 [11], 28 29 [12],
  30 to 32 [13], 33 34 [14], 35 36 [15], 37 [15, 16], 38 39 [16], 40 41 [17], 42 [17, 18], 43 [18], 44 [18, 19]);
  `turn_times_at_30_bars` (`t_one(12)` 48.8 and `t_one(13)` 52.9 to 0.05 s); `steps_on_beats_two_and_three`; `strike_on_beat_four`.
- [ ] Implement; `cargo test --release -p bf-stagedive` and `-p bf-core` (the maths scan) green; commit "Stage Dive: engine crate
  and turn clock".

### Task 2: the stage and the start squares (`src/stage.rs`, `src/lineup.rs`)

**Produces:** `pub struct Sq { pub c: i8, pub r: i8 }` and `pub struct Dir { pub dc: i8, pub dr: i8 }` (Copy, Ord, Serialize) with
consts `N S E W NE SE SW NW`, `STRAIGHT = [N, E, S, W]`, `DIAGONAL = [NE, SE, SW, NW]`, `ALL8` clockwise from N; `Sq + Dir`;
`Dir::of(from: Sq, to: Sq) -> Option<Dir>` (sign vector), `cw()`, `ccw()` (45 degrees), `back()`; `pub enum Past { On, Wall, Out }`;
`pub struct Stage { pub n: u8 }` with `on(s)`, `past(s)` (`c < 0 || c >= n || r >= n` is Out, else `r < 0` is Wall, else On),
`is_edge(s)` (on, and `r == n-1 || c == 0 || c == n-1`; the back row is not an edge), `edge_dist(s) -> u8` (`min(n-1-r, c, n-1-c)`),
`half_of(s) -> Option<u8>` (`2c < n-1`: 0, `2c > n-1`: 1, else the middle column of an odd stage: None), `mirror(s)`;
`pub fn size_for(heads: usize) -> u8` (2: 5, 3..=4: 6, 5..=8: 7); `pub const STAGE_RANGE: (u8, u8) = (5, 8)`.
In `lineup.rs`: `pub enum Kind { Duel, Squads, Pairs, FreeForAll }` (`word()`/`from_word()`: "duel", "squads", "pairs",
"free_for_all"); `pub enum Formation { Line, Wall, Arrow, Ring }`; `pub fn formation(n: u8, counts: &[u8], f: Formation) -> Vec<Sq>`;
`pub fn dice(n: u8, counts: &[u8], rng: &mut Generator) -> Vec<Sq>`; `pub fn place_extra(n: u8, squares: &[Sq], counts: &[u8], side:
u8, preset: Option<Formation>) -> Vec<Sq>` (the squares after Balance gives `side` one more fighter, inserted after that side's last).

Rules (design 5.3): Line puts side 0 in column 1 on rows `floor((i + 0.5) * (n-1) / k + 0.5)` for its k fighters; Wall uses the same
rows in column `(n-1)/2 - 1` (odd n) or `n/2 - 2` (even n), so one middle column (odd) or two (even) stay empty; Arrow puts the tip
in column 2 on row `(n-1)/2` and the rest in column 1 on rows tip-1, tip+1, tip-2 (on a stage too narrow for it, Arrow is Line);
side 1 is the mirror. Ring (Free For All, counts all 1) puts fighter i on the ring one square in from the edges at index
`round(i * L / k)` of its `L = 4(n-3)` squares, clockwise from `(1, (n-1)/2)`. Dice: side 0's fighters each on a random free square
of its half that is not an edge square (`rng.choice_index` over the sorted free list, fighter by fighter), side 1 mirrored, an
uneven extra drawn the same way; a Free For All's dice: any square not on an edge and not next to one already placed (next-to
allowed only when nothing else is left). `place_extra`: with a preset, the preset for the new counts on the stage for the new head
count; by hand, every square kept and the extra on the first free non-edge square of its half, scanning rows then columns from its
own edge.

- [ ] Tests: `size_by_head_count`; `past_and_edges` (n 6: (-1,2) Out, (6,2) Out, (2,6) Out, (2,-1) Wall, (-1,-1) Out; (0,3), (5,3),
  (3,5) edges, (3,0) not; `edge_dist`); `halves_and_mirror` (middle column None on 5 and 7); `formations_in_own_half` (every
  formation, n 5..=8, 1 to 4 a side where they fit: distinct, side 0 in half 0, side 1 the mirror, none on an edge square);
  `wall_leaves_the_middle_empty` (n 7: column 3 empty; n 6: columns 2 and 3 empty); `ring_for_free_for_all` (3 to 6 on their stage:
  distinct, on the second ring); `dice_same_seed_same_squares`; `dice_never_on_an_edge` (300 seeds; Free For All never next to
  each other); `extra_fighter_takes_a_square_of_its_half` (preset and by hand, 3 v 3 becoming 4 v 3).
- [ ] Implement, test, commit.

### Task 3: the 49 kits (`src/kit.rs`, `src/table.rs`, `data/tuning.json`, `tools/stage_dive/make_table.py`)

**Produces:** `pub enum Size { Light, Medium, Heavy }` with `fn sent(self, base: u8) -> u8` (Light +1, Heavy -1 but never under 1,
base 0 stays 0); `pub enum Shape { Shove, Stomp, Pierce, Lob, Fan, Chain, Hook, Throw, Swap, Spin, Crack, Wall, Slick, Sticky }`;
`pub const LINE: u8 = 99` (reach to the edge); `pub enum RowRule { None, Echo, Cobra, Diagonals, Endpin, Tiptoe, Rest, WalkOn, RollIn,
TwoCracks, FarCrack, UnderFirst }`; `pub struct Power { pub shape: Shape, pub sends: u8, pub reach: u8, pub taps: u8, pub rested: u8,
pub wall_len: u8, pub wet: u8, pub rule: RowRule }`; `pub enum Level { Lv2, Lv3, Low }`; `pub enum Form { TwoPushes, ThreePushes,
ManyPushes, BigRing, Line, Wave, EveryEnemy, Swarm, Drop, Giant, BigFan, Chain, Sticky, Guard, Freeze, Wall, Trick }`;
`pub enum Own { None, FreezeAllEnemies, ThroughWalls, WeakenHit, GuardSide, CopyLast, DecoySkin, LightsOut, FogBank, WeakenMoved,
Leap, Bounce, MakeLight, Unstoppable, TwoDrops, ThreeDrops, Rewind }`; `pub struct Special { pub level: Level, pub name: &'static str,
pub form: Form, pub own: Own }`; `pub enum Family { Brass, LowBrass, Woodwinds, Saxes, Strings, Plucked, Percussion, KeysAndElectronic }`;
`pub struct Kit { pub fighter: &'static str, pub shown: &'static str, pub family: Family, pub size: Size, pub attack: &'static str,
pub power: Power, pub specials: [Special; 3] }`; `pub static KITS: [Kit; 49]`; `pub fn kit(name: &str) -> Option<&'static Kit>`
(roster keys: the CSV names upper-cased, French Horn is `HORN`); `pub fn tuned(k: &Kit) -> Power` (the table's power with
`data/tuning.json`'s `sends`/`reach`/`taps` for that fighter, `include_str!`; `{}` until Task 10).

Table words: Reach "next to it" and "round it" are 1, "2 squares" 2, "line" `LINE`; Sends "1 + 1 + 1" is 1 with taps 3, "1 + 1" 1
with taps 2, "1, or 3 after a rest" 1 with rested 3, "1 each" 1, "–" 0; `rested` = `sends` elsewhere, `taps` 1. Row rules: Mellophone
Echo, Flute Cobra, Bass Guitar Diagonals, Bass Clarinet Endpin, Bassoon Tiptoe, Viola Rest, Contrabass WalkOn, Bass Drum RollIn,
Timpani TwoCracks, Marimba FarCrack, Sousaphone UnderFirst; `wall_len` Bass Sax 2, Harp 3, Piano 3; `wet` Ukulele 4. Own rules from
the "Its own rule" column: Cornet STOP-TIME FreezeAllEnemies, Bass Trumpet SHIELD CHARGE ThroughWalls, Trombone SAD TROMBONE
WeakenHit, Tuba BRASS WALL / Harp ANGEL WINGS / Organ CATHEDRAL GuardSide, Euphonium IDENTITY CRISIS CopyLast, Ophicleide SHED SKIN
DecoySkin, Bass Clarinet LIGHTS OUT LightsOut, Contrabass Clarinet FOG BANK FogBank, Oboe ILL WIND WeakenMoved, Tenor Sax STAGE DIVE
Leap, Bass Sax FLIPPERS Bounce, Soprillo YOUR OWN SIZE MakeLight, Soprillo 33 CENTIMETRES Unstoppable, Drums DOUBLE KICK TwoDrops,
Bass Drum 1812 OVERTURE ThreeDrops, Turntables REWIND Rewind.

- [ ] Write `studio/tools/stage_dive/make_table.py` (reads the two CSVs, writes `src/table.rs`, the rules above as keyword rules and a
  short hand list); run it; read the 49 + 147 rows back against the CSVs by eye.
- [ ] Tests: `table_matches_csv` (reads `docs/studio/stage-dive/*.csv`: every fighter, size, shape, sends, reach, taps, special name,
  slot and form equal; `own` set exactly on the 18 rows with a rule); `shape_counts` (Shove 14, Fan 4, Pierce 4, Lob 4, Stomp 3,
  Crack 3, Hook 3, Chain 3, Wall 3, Sticky 2, Swap 2, Spin 2, Throw 1, Slick 1); `form_counts` (2 pushes 23, Wave 15, Big fan 14,
  3 pushes 12, Big ring 10, Drop 10, Guard 9, Sticky 9, Giant 8, Line 7, Freeze 6, Every enemy 6, Swarm 5, Trick 5, Many pushes 4,
  Chain 3, Wall 1); `size_counts` (13, 19, 17); `trick_kinds` (the 5 tricks: CopyLast, LightsOut, MakeLight, Unstoppable, Rewind);
  `fighter_without_row_refused` (`kit("TARGET DUMMY")` and `kit("VOICE")` are `None`); `size_changes_sends` (Light 2 to 3, Heavy 1
  to 1, Heavy 3 to 2, Medium 2 to 2).
- [ ] Commit.

### Task 4: the world and the slide (`src/world.rs`)

**Produces:** `pub enum Guard { None, Brace, Decoy, Bounce }`; `pub struct FighterState { pub side: u8, pub kit: &'static Kit, pub power:
Power, pub sq: Sq, pub out: bool, pub size: Size, pub guard: Guard, pub rooted: bool, pub weakened: bool, pub moved_last: bool,
pub outs: u8, pub pushes: u16 }`; `pub struct WallRun { pub sqs: Vec<Sq>, pub until: f64 }`; `pub struct Crack { pub sq: Sq,
pub falls_turn: u32 }`; `pub struct StickyOn { pub on: usize, pub by: usize, pub dir: Dir, pub sends: u8 }`; `pub struct World {
pub stage: Stage, pub fighters: Vec<FighterState>, pub holes: BTreeSet<Sq>, pub walls: Vec<WallRun>, pub cracks: Vec<Crack>,
pub wet: BTreeSet<Sq>, pub stickies: Vec<StickyOn>, pub turn: u32, pub wall_until: f64 }` (Clone; `turn` is the turn being played
and `wall_until` when a wall raised now comes down, both set by the match at each turn's start) with `at(s) -> Option<usize>`, `wall_at(s)`, `free(s)` (on the stage,
no fighter, hole or wall), `teetering(f)`, `alive(side) -> usize`; `pub struct Push { pub who: usize, pub by: usize, pub dir: Dir,
pub squares: u8, pub through_walls: bool, pub unstoppable: bool }`; `pub enum MoveEnd { Stopped, Wall, Out { over: Sq, hole: bool },
Held, Decoyed, Bounced }`; `pub struct Moved { pub who: usize, pub path: Vec<Sq>, pub end: MoveEnd }`; `pub fn slide(world: &mut World,
pushes: &[Push]) -> Vec<Moved>` (`path` starts on the square it left).

Rules (design 5.5): the pushes of one push slide together, farthest from the pusher first; each moves square by square: past the
front or a side edge, or onto a hole, it is out (`over` = its last square on the stage); into the LED wall it stops on row 0 and the
wall flashes (`Wall`); it stops short of a wall square (unless `through_walls`) and short of any fighter (nobody shoves a row along);
each wet square it enters adds 1 to what is left, 3 at most a push; a Brace-guarded fighter is not moved (`Held`); Decoy takes the
push and the fighter slips 1 square aside (the first free of `dir.cw().cw()` and `dir.ccw().ccw()`), the guard used up; Bounce sends
the same squares back at `by`, the guard used up; `unstoppable` passes walls and guards. A crack holds until it gives way.

- [ ] Tests: `slides_its_squares`; `stops_short_never_stacks` (a row of three: pushing the back one stops it short, nobody else moves);
  `same_push_slides_together`; `wall_back_row_stops`; `off_front_and_sides_is_out`; `hole_is_out`; `wet_adds_up_to_three`;
  `brace_holds`; `decoy_slips_aside`; `bounce_returns_to_pusher`; `unstoppable_goes_through_walls_and_guards`; `walls_stop_unless_through`.
- [ ] Implement, test, commit.

### Task 5: walking and the pushing shapes (`src/walk.rs`, `src/power.rs`)

**Produces:** `pub fn walks(world: &World, f: usize) -> Vec<Vec<Sq>>` (every end square within 2 king steps, 3 for Tiptoe, 0 when
rooted, through free squares only, one path per end square, breadth first in `ALL8` order, the empty path first); `pub struct Aim {
pub dir: Option<Dir>, pub sq: Option<Sq>, pub target: Option<usize>, pub corner: Option<(u8, Dir)>, pub cw: bool }`;
`pub enum What { Moved(Moved), Swapped { a: usize, b: usize }, Thrown(Moved), WallUp(Vec<Sq>), Cracked(Vec<Sq>), Wet(Vec<Sq>), Stuck
{ on: usize, dir: Dir }, Guarded(Vec<usize>), Rooted(Vec<usize>), Weakened(Vec<usize>), MadeLight(Vec<usize>), Marked(Vec<Sq>),
Leapt(Moved), Rewound(Vec<Moved>), Nobody }`; `pub struct Event { pub slot: u8, pub tap: u8, pub what: What }`;
`pub fn aims(world: &World, f: usize, p: &Power) -> Vec<Aim>`; `pub fn act(world: &mut World, f: usize, p: &Power, aim: &Aim, extra: u8)
-> Vec<Event>` (`extra` adds squares to every push it makes: LOW and Giant use it); `Aim::nobody()` (a push at nobody: `What::Nobody`).

A line's reach is the squares `1..=reach` from the mover along a direction, ended by a wall square or the stage's end (holes do not
end it). Shove: the first fighter in one of the four straight lines goes `size.sent(sends)` along it; `taps` repeat it a sixteenth
apart, each tap hitting whoever is first by then. Row rules: Rest (Viola) sends `rested` when its side's last turn was not its own;
Endpin (Bass Clarinet) is braced after it shoves, until its side's next turn; WalkOn (Contrabass) moves the whole touching row in front
1, farthest first, and steps into the freed square; RollIn (Bass Drum) rolls to the square before its target, then shoves; Echo
(Mellophone): aimed at the LED wall with its column empty, the echo comes back down the next column over (left or right: two aims)
and the first fighter in it goes `sends` toward the crowd; Cobra (Flute): extra aims whose line turns 90 degrees once, the target
pushed along the last leg; Diagonals (Bass Guitar): its four lines are the diagonals. Pierce: everyone in the line up to its reach
goes `sends`, farthest first. Stomp: everyone within its reach (Chebyshev; the Sub-contrabass 2) goes `sends` outward from it
(`Dir::of`), friends too. Lob: aims every square within its reach; the eight round it go `sends` outward from it (one on the square
stays). Fan: the line ahead and the two diagonals beside it, the first in each goes `sends` along its line. Chain: from the first
fighter in the line, along the touching row behind it; only the last of the row goes `sends`. Hook: the first fighter in the line comes
`sends` toward the hooker, stopping short of anyone. Throw (Cello): a neighbour (8 round) lands on the square just past the Cello on
the other side, then slides on `sent - 1`; past the front or a side edge, or onto a hole, it is out; offered only where that square
is free, past the edge or a hole.

- [ ] Tests: `walks_king_steps_onto_free_squares`; `bassoon_tiptoes_three`; `rooted_cannot_walk`; `trumpet_three_taps_retarget`;
  `viola_shoves_three_after_rest`; `endpin_braces`; `contrabass_walks_on`; `bass_drum_rolls_in`;
  `mellophone_echo_hits_next_column_from_behind`; `flute_cobra_turns_one_corner`; `bass_guitar_diagonals_only`;
  `pierce_moves_everyone_in_line_until_a_wall`; `stomp_outward_friends_too`; `lob_moves_the_eight_round_it`; `fan_three_lines`;
  `chain_last_one_flies`; `hook_pulls_toward_and_saves_a_teammate`; `throw_over_its_head`.
- [ ] Implement, test, commit.

### Task 6: the board shapes (`src/power.rs`)

Swap: aims every fighter within its reach (Chebyshev, either side); trades places, then bumps the other `size.sent(1)` on, away from
the swapper (the swap itself ignores size). Spin: two aims (clockwise, anticlockwise); every fighter on the eight squares round it
moves one notch at once, whatever its size: past the front or a side edge, or onto a hole, out; past the back edge, onto a wall square
or into a braced fighter, it stays. Crack: UnderFirst (Sousaphone) cracks the square under the first fighter in a straight line within
its reach, TwoCracks (Timpani) that square and the next along the line, FarCrack (Marimba) aims every fighter's square within its reach;
a crack made on `world.turn` has `falls_turn = world.turn + 1`. Wall: aims every straight run of `wall_len` free squares (across or
down) all within its reach; it stands until `world.wall_until`; whoever stands next to it (8 round, not the builder) is shoved `size.sent(1)` away from its
nearest wall square. Slick: aims the four lines; the first `wet` squares of the line turn wet, then the first fighter in it within reach
goes `size.sent(sends)` along it (over the new wet squares). Sticky: aims the four lines; the first fighter in it within reach gets a
`StickyOn` of `sends` along the line. Every power with nothing in reach still offers `Aim::nobody()`.

- [ ] Tests: `swap_trades_and_bumps_one_on`; `spin_turns_a_notch_and_off_the_edge_is_out`; `crack_marks_for_next_turn`;
  `timpani_two_squares`; `marimba_far_square`; `wall_goes_up_and_shoves_neighbours`; `slick_wets_then_pushes_further`;
  `sticky_is_recorded`; `push_at_nobody`.
- [ ] Implement, test, commit.

### Task 7: the specials (`src/special.rs`)

**Produces:** `pub struct SpecialCtx<'a> { pub enemy_last: Option<(&'static Special, Power)>, pub before_enemy_turn: Option<&'a World>,
pub ffa: bool }`; `pub fn special_aims(world: &World, f: usize, sp: &Special, ctx: &SpecialCtx) -> Vec<Aim>` (empty: not offered);
`pub fn act_special(world: &mut World, f: usize, sp: &Special, aim: &Aim, ctx: &SpecialCtx) -> Vec<Event>`.

Rules (design 5.8 and Appendix B; LOW adds 1 to every square count a form sends; an own rule's own numbers are final): TwoPushes /
ThreePushes: its own move with the same aim at slots 0, 2 (and 4), each re-resolved (for Swap, Wall, Crack and Spin, the own move again
with its shove; a repeat whose aim is no longer legal is skipped); ManyPushes: four pushes of 1, taps 1, at slots 0 to 3. BigRing: aims
every square within 4; everyone within 2 of it but the mover goes 1 outward (one on the square stays). Line: aims its row and its column;
everyone else on it goes 1 away from the mover along it, through walls, farthest first. Wave: aims the four lines; everyone strictly in
front slides 1 along it, farthest first, friends too. EveryEnemy: every enemy goes 1 straight away from the mover; Swarm: the three
nearest enemies (Chebyshev, ties by index). Drop: aims every square within 4 (`Marked` at slot 0 of the turn's first bar); on the one
the fighter there goes 3 away from the mover and the eight round it 1 outward; TwoDrops / ThreeDrops add drops on slots 2 (and 4) on
the squares of the enemies nearest an open edge not yet marked; Leap: the Tenor Sax lands on its marked square itself. Giant: one
fighter its own power could reach goes `sends + 2` straight away from the mover; ThroughWalls ignores walls for its reach and slide.
BigFan: aims the four lines; the five lines of the half circle facing it (perpendicular, diagonal, ahead, diagonal, perpendicular),
the first in each within `max(reach, 3)` goes 1 along its line. Chain: the Chain shape with the last one sent 3. Sticky: a `StickyOn`
of 3. Guard: the mover braced, then its own move; GuardSide braces its whole side; DecoySkin uses `Guard::Decoy`, Bounce
`Guard::Bounce`. Freeze: its own move, everyone it moves rooted; FreezeAllEnemies roots every enemy as well. Wall (FogBank): every free
square of one column across the stage stays wall for 2 turns, the column `(n-1)/2` on an odd stage, `n/2 - 1` (side 0) or `n/2`
(side 1) on an even one, shoving its neighbours as any wall going up. Tricks: CopyLast fires the other side's last special (form and
own rule, from the copier's square), or TwoPushes when there is none; LightsOut aims every enemy along the four lines, a push of 3
from anywhere; MakeLight: its own move, everyone it moves Light for the rest of the fight; Unstoppable: the first fighter in a line
within its reach, walls ignored, goes 2, `unstoppable`; Rewind: its side's fighters back on their squares from before the other side's
last turn, one that dove in that turn climbing back on (a taken square: the nearest free square), offered only when that turn moved or
put out one of them. WeakenHit and WeakenMoved weaken everyone they move. In a Free For All every enemy is every other fighter, the
whole side is the fighter itself and the other side's last turn is the turn just before.

- [ ] Tests (fixed small worlds, asserting the defining effect: slots, who moves, how far, what is set): `two_pushes_on_one_and_two`,
  `three_pushes`, `many_pushes_four_of_one`, `big_ring_outward_within_two`, `line_both_ways_through_walls`,
  `wave_moves_everyone_in_front`, `every_enemy_goes_one`, `swarm_three_nearest`, `drop_three_and_one_round`, `giant_plus_two`,
  `big_fan_five_lines`, `chain_last_flies_three`, `sticky_three`, `guard_braces_and_still_pushes`, `freeze_roots`,
  `fog_bank_across_the_stage`, `low_sends_one_further`, and one per own rule: `stop_time_roots_every_enemy`,
  `shield_charge_through_walls`, `sad_trombone_weakens`, `whole_side_guards` (Tuba, Harp, Organ), `identity_crisis_copies_or_pushes_twice`,
  `shed_skin_decoy`, `lights_out_anywhere`, `ill_wind_weakens_the_moved`, `stage_dive_leaps_onto_the_mark`, `flippers_bounce_back`,
  `your_own_size_makes_light`, `thirty_three_centimetres_unstoppable`, `double_kick_two_drops`, `overture_three_drops`,
  `rewind_puts_the_side_back`; then `tricks_not_offered_with_nothing_to_work_on` and `free_for_all_readings`.
- [ ] Implement, test, commit.

### Task 8: the team brain (`src/brain.rs`)

**Produces:** `pub enum Play { Move(Aim), Special { level: Level, aim: Aim }, Nobody }`; `pub struct Choice { pub mover: usize,
pub walk: Vec<Sq>, pub play: Play, pub value: f64 }`; `pub struct BrainCtx<'a> { pub turn: u32, pub available: Vec<(usize, Level)>,
pub special: SpecialCtx<'a>, pub caution: f64, pub ffa: bool, pub duel_round_point: bool }`; `pub fn decide(world: &World, side: u8,
ctx: &BrainCtx, rng: &mut Generator) -> Choice`.

Options: every live fighter of the side (Free For All: the one), every walk of it, then on a copy with the walk done every aim of its
power (`Move`), every aim of each available special it holds (`Special`) and a push at nobody. Each is acted on a copy (with any crack
that gives way at this turn's one) and valued:

```
1000 if it wins the match (a duel: the round)
+ 150 x enemies out - 220 x own out
+ 45 x enemies teetering - 55 x caution x own teetering
+ 12 x sum over enemies of max(0, 2 - edge_dist) - 14 x caution x the same over own fighters
+ 35 x enemies on a crack that gives way next turn - 60 x caution x own on one
+ 20 x enemies teetering within 3 squares (Chebyshev) of a live own fighter
+ 25 for a special
+ Free For All: 3 x the put-out count so far of each fighter it puts out or leaves teetering (go for the leader)
+ rng.uniform(-6, 6), one draw per option, in enumeration order
```

FR2: an option that moves or puts out a teammate is dropped unless it puts out more enemies than teammates, or puts out nobody and
raises the enemies' summed `max(0, 2 - edge_dist)` by more than the moved teammates'. Pick the highest; ties go to the earlier option
(movers by index, walks in `walks` order, own aims, then specials LV2, LV3, LOW, then nobody).

- [ ] Tests: `takes_the_push_off`; `saves_a_teammate_on_an_edge` (walks it in or hooks it back when no out is on); `walks_off_a_crack`;
  `avoids_pushing_a_friend_off_for_nothing`; `takes_friendly_fire_when_enemy_loses_more`; `uses_special_when_worth_more`;
  `free_for_all_goes_for_the_leader`; `boxed_in_mover_pushes_at_nobody`; `same_rng_same_choice`.
- [ ] Implement, test, commit.

### Task 9: the match (`src/play.rs`, `src/record.rs`)

**Produces:** `pub struct Setup { pub kind: Kind, pub sides: Vec<Vec<&'static Kit>>, pub stage: u8, pub squares: Vec<Sq>,
pub clock: Clock, pub seed: u64, pub caution: f64 }`; `Setup::new(kind: Kind, names: &[Vec<String>], stage: Option<u8>, squares:
Option<Vec<Sq>>, formation: Formation, clock: Clock, seed: u64) -> Result<Setup, DiveError>` (`stage` None: `size_for`; `squares`
None: the formation); `fn with_seed(&self, seed: u64) -> Setup`; `pub struct DiveError(pub String)` (plain words: "TARGET DUMMY has no Stage Dive row yet", "a squad side has 2
to 4 fighters"); `pub fn run(setup: &Setup, record: bool) -> Match`; the record (serde `Serialize`):

```rust
pub struct Match { pub kind: Kind, pub stage: u8, pub seed: u64, pub clock: Clock, pub fighters: Vec<FighterInfo>, pub order: Vec<u8>,
    pub turns: Vec<Turn>, pub unlocks: Vec<Unlock>, pub rounds: Vec<u8>, pub winner: Option<u8>, pub ko_turn: Option<u32>,
    pub t_ko: Option<f64> }
pub struct FighterInfo { pub side: u8, pub name: String, pub size: Size, pub start: Sq }
pub struct Turn { pub n: u32, pub round: u8, pub side: u8, pub mover: Option<usize>, pub t_start: f64, pub t_one: f64, pub t_end: f64,
    pub play: TurnPlay, pub pops: Vec<TimedEvent>, pub steps: Vec<(f64, Sq)>, pub events: Vec<TimedEvent>, pub falls: Vec<(f64, Sq)>,
    pub outs: Vec<Out>, pub on_stage: Vec<u8>, pub teetering: Vec<usize>, pub floor: Floor }
pub enum TurnPlay { Move, Special { level: Level, name: String, form: Form }, Nobody, RoundCard { round: u8, score: [u8; 2] }, Over }
pub struct TimedEvent { pub t: f64, pub t_strike: f64, pub what: What }
pub struct Out { pub t: f64, pub who: usize, pub by: Option<usize>, pub over: Sq, pub hole: bool, pub friendly: bool }
pub struct Floor { pub holes: Vec<Sq>, pub walls: Vec<Sq>, pub cracks: Vec<Sq>, pub wet: Vec<Sq> }
pub struct Unlock { pub t: f64, pub holder: usize, pub side: u8, pub level: Level }
```

Rules: `rng = Generator::new(seed)`; the first draw is the coin (`opener` 0 when below 0.5; Free For All: `rng.permutation(k)` is the
turn order), then the brains' draws turn by turn. Two sides alternate from the opener; a Free For All goes round its order skipping
the fallen. At `t_start(n)`: the side's guards end and its stickies pop (a push of their `sends`, the target's size then, along their
`dir`; nothing when that fighter is already out; recorded in `pops`). The brain decides; steps at `step_times`; walls with `until <= t_one(n)` come down; the play acts at
`t_one(n)` (slots and taps at `t_slot`/`t_tap`; `t_strike` is beat 4 when the event puts someone out, else its own time); cracks with
`falls_turn == n` give way at `t_one(n)` after the play (whoever stands there drops). Rooted and weakened apply to their fighter's next
side turn and clear at its end; `moved_last` marks the side's mover. Specials (design 5.8): holders are the side (squads share one
set, held by the side's first fighter) or the fighter (pairs, Free For All); LV2 from `t_start >= 12`, LV3 from 24, back on the
holder side's own turn `j + 2` after firing on own turn `j`; LOW lights when the side is first down a fighter (squads, pairs), for the
loser of the last round (duel, lit until it fires), for the last two (Free For All); LOW fires once a match per holder. Outs end a
side or a fighter; the K.O.: squads and pairs when a side has nobody left, a Free For All when one is left, a duel at a fighter's second
round. Duel: after a round's last dive the next turn is the round card (no mover; the stage cleared of holes, walls, cracks, wet,
stickies, guards and roots, both back on their start squares at its end), then the round's loser opens. `t_ko` is the K.O. dive's
landing (a sticky's pop counts at its time); stop without a winner after `max_turns`. With `record = false`, `steps`, paths and
`floor` stay empty (the search does not draw).

- [ ] Tests: `same_seed_same_match` (serde JSON equal); `coin_toss_both_ways` (seeds 1..=400: each side opens 40 to 60 percent);
  `free_for_all_order_drawn` (4 fighters: each first in 15 to 35 percent of 400 seeds); `ffa_order_skips_outs`; `duel_best_of_three`;
  `round_card_is_one_turn` (no mover, clean stage, start squares, the loser opens); `times_on_the_grid` (every step, strike, landing,
  pop and fall on the sixteenth grid, steps on beats 2 and 3, landings on the one or a later eighth); `ko_ends_match`;
  `walls_last_two_turns`; `crack_falls_next_turn`; `sticky_pops_at_owners_next_turn`; `low_lights_and_fires_once` (squads, duel,
  Free For All); `recharge_two_own_turns`; `unlock_times`; `setup_refuses_a_fighter_without_row`; `fuzz_matches_keep_invariants`
  (500 seeds per kind: never two fighters on one square, nobody on a hole or wall, the fallen never return but by REWIND, every walk
  legal); `speed` (release: at least 100 matches a second on one core, squads 3 v 3 on 7x7 at 30 bars).
- [ ] Implement, test, commit.

### Task 10: tuning (`examples/tune.rs`, `data/tuning.json`)

**Produces:** `cargo run --release -p bf-stagedive --example tune -- [--bars 30] [--seeds 20] [--write]`: plays every ordered pair of
the 49 as a duel and as squads of 3 (Line, Auto stage, seeds from `1 << 40`), prints per fighter its win share in each and the K.O.
turn histogram; `--write` repeats for 6 rounds: a fighter under 0.42 or over 0.58 (both kinds averaged) moves one step (its reach
+-1 when its reach is a number from 2 to 5, else its sends +-1; never under 1; taps and sizes never change) and writes
`data/tuning.json` (sorted keys). Then it reports, at bars 24, 30, 36 and 44 for duels, squads of 2, 3 and 4, pairs (same-family
partners) and Free For Alls of 4 and 6: the share of matches whose K.O. lands in the window and the fit share (window, FT3, FT5 and
LC4 as Task 12 defines them, written again inside the example). Aim: every fighter 40 to 60 percent and a fit share of at least 2
percent at every setting; where one falls short, set `Setup::caution` from `clock.ko_mean()` (a short table, 1.0 by default; more
caution makes longer fights) until it holds.

- [ ] Run it, write `data/tuning.json` and the caution table; record the report in the commit message (share range, fit shares).
- [ ] Commit "Stage Dive: tuned powers". Push.

## Stage 2: the join, the story, search and balance

**The join (first step of Task 11).** Fetch. If PR #124 has merged, merge `origin/claude/project-thread-h102zt`; otherwise, once
Bar Fight's Tasks 1, 2 and 11 are on `origin/claude/project-thread-i606ot`, merge that branch and add a line to PR #126 saying it
carries Bar Fight's commits until PR #124 merges; otherwise stop and wait (the lead asks the Bar Fight thread). Expect conflicts only in
the workspace members and `ENGINE_CRATES`: keep both. Before touching a shared part, read what Bar Fight built; where its merged
names differ from the ones below (taken from Bar Fight's plan), use the merged names and say so in the commit. Later stages need
Bar Fight's Tasks 12 (story), 17 to 19 (picture, music, render) and 20 to 23 (app): merge again before each stage.

### Task 11: the fight file runs Stage Dive (`bf-core/src/fightfile/`, `bf-stagedive/src/play.rs`)

**Produces:** `Game::StageDive` (word "stage_dive"); `pub struct DiveSettings { pub kind: String, pub sides: Vec<Vec<String>>,
pub stage: u8, pub shape: String, pub start: String, pub squares: Vec<[u8; 2]> }` (plain values: bf-core cannot see the engine) with
`DiveSettings::default()` (squads of 3, stage 0 = Auto, "square", "line", no squares); `FightFile.dive`; the `[stage_dive]` table read
and written only for `Game::StageDive`; `validate` (kind word; sides by kind: duel 1 + 1, squads 2..=4 of one instrument a side
differing by at most one, pairs 2 + 2 of two instruments, free for all 3..=6 sides of 1; stage 0 or 5..=8; shape "square"; start one
of line, wall, arrow, ring, dice, hand; squares empty or one per fighter, distinct, on the stage); `search_key` appends
`|game=stage_dive|kind=..|sides=..|stage=..|start=..|squares=..`; `fighters` holds the pair (the sides' first fighters; a Free For
All's first two). In bf-stagedive: `Setup::from_fight_file(ff: &FightFile, seed: u64) -> Result<Setup, DiveError>` (plain words: "not
a Stage Dive file", a fighter without a row).

- [ ] Tests (`fightfile/tests.rs`): `stage_dive_round_trips`; `boxing_and_bar_text_unchanged` (every fight under `studio/fights/` writes
  back as it was); `bad_dive_settings_refused` (field names `stage_dive.kind`, `stage_dive.sides`, `stage_dive.stage`,
  `stage_dive.squares`); `search_key_differs_by_game_and_match`; `dive_table_needs_dive_game`; and in bf-stagedive
  `from_fight_file_builds_the_setup`.
- [ ] Implement; `cargo test --release -p bf-core -p bf-stagedive`; commit "Stage Dive: game switch in the fight file".

### Task 12: Stage Dive's story and verdict (`bf-story/src/dive.rs`)

**Produces:** `pub struct DiveSheet { pub t_ko: (f64, f64), pub lead_rule: bool }` (`DiveSheet::new()` = (49.0, 53.0), true);
`pub fn dive_story(m: &Match) -> Story`; `pub fn judge_dive(m: &Match, sheet: &DiveSheet) -> Candidate`; `pub fn fight_dive(setup:
&bf_stagedive::Setup, sheet: &DiveSheet) -> Result<Candidate, String>`; `pub struct Shares { pub per_side: Vec<f64>, pub no_ko: f64,
pub fair: bool }`; `pub fn dive_shares(setup: &Setup, seeds: Range<u64>, workers: usize, cancel: &AtomicBool) -> Result<Shares, Halt>`
(a share counts matches with a K.O.; fair: two sides each 0.40..=0.60, a Free For All each within 0.07 of `1/k`).

Story: `winner` the winning side; `t_ko` the K.O. dive; `lead` `(t, on_stage[0] - on_stage[1])` after each out (empty for a Free For
All; a duel by round score); `lead_changes`/`lc_t`: the lead is the side with more on the stage, a tie keeps the last leader, a change
is a new leader; `winner_hp` the winners left on the stage; `firsts`/`caps` each special's first use `(t, side, name)`; `lows` the LOWs
fired; `turns`: one Bar Fight `TurnMark` per turn (damage = squares its push moved fighters in all, pops = enemies it put out,
own_pops = teammates it put out, special, ko, lost = a round card, side, ball = the mover's place in its side). Verdict: fits when the
K.O. lands in `t_ko`; every fighter was the mover at least once before it went out (FT3; a duel over the match); each side fired LV2
and LV3 (FT5: a duel each fighter over the match, pairs each side by either fighter, a Free For All each once by anyone); with
`lead_rule` on two sides (not duels): close (a lead change, or the winners end with one left) or a stomp (the winners keep everyone)
(LC4). Score, rounded to 2 places: `2*min(4, lead changes) + 3 if a lead change after 40 s + 1.5*(specials fired - 4) + 2*min(2, LOWs
fired) + 1 per double dive - 2*|t_ko - 51|`; no close-finish term. Misses in plain words: "K.O. at 47.3 s (needs 49 to 53 s)", "no K.O.",
"a FLUTE never pushed", "EUPHONIUMS never fired LV3", "neither close nor a stomp (winners kept 2 of 3, no lead change)".

- [ ] Tests: `story_of_a_scripted_match`; `fits_needs_all_four`; `stomp_kept_and_ranked_like_close`; `in_between_thrown_out`;
  `ffa_has_no_lead_rule`; `duel_counts_each_fighter_over_the_match`; `sticky_ko_counts_at_its_pop`; `shares_fair_band`.
- [ ] Implement, test (`cargo test --release -p bf-story`, every existing test unchanged), commit.

### Task 13: the command line runs Stage Dive (`bf-cli`, sample files)

`sim`, `story`, `search`, `balance` and `hash` check `ff.game`. Stage Dive: `sim` prints one line per turn ("t13 A FLUTE walks 2,
shoves B2 EUPHONIUM off the front") and `--out x.json` writes the `Match`; `story` prints the story, verdict and a text turn strip;
`search` uses `search_by(&|s| fight_dive(..))`; `balance` prints `dive_shares` (400 seeds) and, for squads under 40 percent, applies
BL2 once (that side one more, or the other side one fewer when it is at four; stage by the new head count; squares by `place_extra`)
and prints the second test with Fair or Can't make; `hash --seeds` hashes the JSON. Samples under `studio/fights/dive/`:
`flutes_vs_euphoniums.toml` (squads 3 v 3, Line, a theme at 118 bpm), `trumpet_vs_tuba_duel.toml`, `pairs.toml`, `free_for_all.toml`.

- [ ] Tests in `bf-cli/tests/e2e.rs`: `stage_dive_sim_story_search` (sim writes JSON with 1 to 19 turns; search `--max 3000` finds at least
  one fit for the squads sample; story of that seed says it fits); `stage_dive_balance_adds_one` (a lopsided squad gets one more).
- [ ] Implement, test, commit; push.

## Stage 3: the picture (`bf-picture/src/dive/`, `bf-content`)

Frames are 360 by 640, a pure function of the frame number (`Send + Sync`), drawn with `bf_picture` primitives as Bar Fight's
`page/` is. The look ports the sketch kit `kit14.js` (path in the header): its geometry (`useGeo`, `tc`, `sqRect`), the stage
(`stage7`, `wall7`, `cab7`, `monitor7`, `lights7`, `rim7`), the crowd (`crowd7`, `hands7`, `surf7`), fighters (`drawBall7`), floor
marks (`floor9`, `wall9`), powers (`powers7`, `fxOf`, `powers9`) and screen (`hud7`, `card7`, `winCard7`). `bf-picture` depends on
`bf-stagedive`.

### Task 14: the stage and the camera (`dive/{mod.rs,stage.rs,camera.rs}`)

**Produces:** `pub struct DiveArt { pub names: Vec<String>, pub colors: Vec<[u8; 3]>, pub rings: Vec<[u8; 3]>, pub sprites:
Vec<BallSprites>, pub request: Option<RequestArt>, pub fps: u32 }` (per fighter, `rings` per side; `BallSprites` and `RequestArt` as
Bar Fight's); `pub struct DivePicture` with `fn new(m: Arc<Match>, art: DiveArt) -> DivePicture`, `nf()`, `frame(f) -> Rgb8`,
`frame_logged(f) -> (Rgb8, DrawLog)`, `cover_frame() -> Rgb8`; `pub struct CamKey { pub t: f64, pub cx: f64, pub cy: f64, pub z: f64 }`;
`pub fn cam_plan(m: &Match) -> Vec<CamKey>`; `pub fn cam_at(keys: &[CamKey], t: f64) -> (f64, f64, f64)`; `pub fn picture_time(m: &Match,
t: f64) -> f64` (the hit stop).

Geometry: a square `CW = min(44, 300/n)` wide and `CW*38/44` tall, the floor centred at x 180 with its middle at the kit's 6x6 middle
(y 336), the LED wall from y 112 to just above the floor, a speaker stack each side, the crowd from the front edge down; a fighter is a
ball of radius `0.42*CW` lifted `0.45` of it above its square's centre. Static layers are drawn once at twice the size. Camera (design
6.1), z 1 = the whole stage: from each wind-up (2 beats before `t_start`) lean part of the way toward the mover to 1.13, settle back
after the push; punch in +0.06 on the one and hold the picture a sixteenth; a fighter stopping on an edge square: 1.4 on it for two
beats, eased back before the next turn; a dive: 1.35 on the catching hands, back as the next side winds up; wide specials (BigRing,
Line, Wave, EveryEnemy, Swarm, BigFan, FogBank) pull back to fit, multi-push ones hop push to push; the K.O.: 2.0 on the winners on the
stage over the rest of its bar, held through victory; over the last bar glide back to the line-up view. Moves start on the beat grid,
eased, nothing moves with the beat, zoom 1.0 to 1.4 but the K.O. close-up.

- [ ] Tests: `zoom_in_range`; `moves_start_on_beats`; `loop_view_matches`; `no_bounce_between_moves`; `hit_stop_is_a_sixteenth`.
- [ ] Implement, test (`cargo test --release -p bf-picture dive::`), commit.

### Task 15: fighters, powers and specials on the stage (`dive/{fighters.rs,crowd.rs,powers.rs,specials.rs,floor.rs}`)

Draws: fighters (sprite and its side's ring colour, each its own ring in a Free For All; hops on steps, slides square by square,
throws, swaps, spins, rolls); the wind-up only (the ring fills: no target ring, no ghost, no thinking lines, no name: IA4); each
fighter's own power look, all 49 (KA2, after `powers7`/`fxOf`: Trumpet three quick blasts, Bass Trumpet a hammer that comes back,
Mellophone the echo off the LED wall, Flute the cobra round its corner, Ukulele a wave that wets, and so on); the floor: cracks spreading
and shaking before they give way, holes, walls (pad bumpers, strings, keys, fog) for their two turns, wet squares, sticky charges,
braces, rooted ice, the specials' marks that stay (XV2, picture only), a skid mark where someone went over (PO2); a dive over the edge
caught by the crowd's hands (VD2) and carried to its own side's speaker stack (VC3; a Free For All the nearer), where it watches; the
crowd jumping when a special fires (XV3, picture only); the requester's sign held up in the crowd; friendly fire flashing the
teammate's ring and the push red (CO2); the special's side banner (N4 look) and its name across the LED wall (XV1); the LED wall
flashing where someone is pushed into it (JB1); each special form's own picture.

- [ ] Tests: `every_fighter_draws` (each kit as a squad of 2 against TUBAS: frames at the wind-up, a step, the push, a dive and after;
  no panic, deterministic); `hole_stays`; `fallen_watch_from_their_stack`; `no_words_over_the_stage` (no logged words inside the
  floor's rectangle).
- [ ] Implement, test, commit.

### Task 16: the screen (`dive/{hud.rs,cards.rs}`)

Draws (design 6.2), every word logged in `DrawLog` and inside `SAFE`: the top bar (a token per fighter, the mover's edged white, one
teetering red and shaking; LV2/LV3/LOW pills under each side, or each fighter in pairs and Free For All; one row in a Free For All; round
dots by each name in a duel); a fallen fighter's token shatters and leaves an empty socket; eight beat dots (the fifth red, the current
filled; hidden on the line-up, the round card and after the K.O.); the line-up card on bar 1 (both sides, VS, a coin landing on beat 4
that shows who starts, the red STAGE DIVE stamp, the pinned request comment as boxing's card draws it; a Free For All shows every
fighter in its drawn turn order instead of the coin); each fighter flying from the card in an arc to its square, landing on turn 1's
start; the round card over a dimmed stage (ROUND 2 or 3 and the score); the K.O.: the LED wall gold (255, 214, 96) flashing K.O. as the
last fighter lands, held until the winners' close-up, then naming them; the losing half of the top bar cracking off and falling (a Free
For All: the whole row but the winner's token); the team photo plate under the close-up (each winner, the pushes it landed, the
fighters it put out, a star on the most; CALLED IT / NOT TODAY and the end ask with a request); over the last bar the card comes back so
the last frame meets frame 0. No whole-screen flashes.

- [ ] Tests: `words_inside_safe_area` (logged boxes every 0.25 s of a real match); `cover_frame_is_the_line_up`; `ffa_card_shows_the_order`;
  `ko_wall_is_gold`; `team_photo_has_every_winner`; `last_frame_meets_first` (mean absolute difference under 6).
- [ ] Implement, test, commit.

### Task 17: building the picture from a fight file (`bf-content/src/dive_picture.rs`, `bf-cli frame`)

**Produces:** `pub fn build_dive_picture(m: Arc<Match>, ff: &FightFile) -> Result<DivePicture, ContentError>` (colours, sprites and
request texts per fighter as Bar Fight's `build_bar_picture` makes them); `bf-content` depends on `bf-stagedive`;
`ballfight frame <dive file> --seed N --t T --out f.png`.

- [ ] Tests: `bf-content/tests/dive_kits.rs` `every_ported_fighter_has_a_row` (every `registry::PORTED` name); `dive_picture.rs`
  `builds_for_every_fighter` (frame 900), `frames_repeat` (byte-equal).
- [ ] Implement, test, commit. Render 8 stills of a found fit (line-up, wind-up, walk, push, dive and catch, special, K.O., team photo),
  look at them, fix what reads badly.

## Stage 4: the music (`bf-sound`, Composer 2, `bf-content`)

### Task 18: the Stage Dive score

**Produces:** Bar Fight's turn score widened, its own fields filled empty so Bar Fight's music stays byte-identical: `BarTurn` gains
`voice: u8` (the mover's instrument in the line-up), `steps: Vec<f64>`, `dives: Vec<DiveNote>` with `pub struct DiveNote { pub
t_strike: f64, pub t_land: f64, pub voice: u8 }`; `BarScore` gains `voices: Vec<String>` (every instrument in the line-up, up to 6),
`round_stings: Vec<(f64, u8)>` and `stage_dive: bool`; `pub fn build_dive_soundtrack(m: &Match, ff: &FightFile) -> Result<Soundtrack,
ContentError>`; `ballfight sound <dive file> --out a.wav`. More than two instruments: `MusicCtx` keeps the pair as its two fighters and
the other fighters' voices join `theme_voices` (so `note` finds them by `pp` name with one cache and one gain each); Composer 2 writes a
turn of any instrument through a `Brief` whose seat 0 holds that instrument's idiom sheet.

Rules (design 7): bar 1: each fighter one note (the opener's side first), VS on beat 3, the coin on beat 4; ordinary turns keep the
band's groove; a special's first bar is stop time (hi-hat only), the band crashing back on the one; only the mover plays, on its own
instrument, its tune putting a short note on each step, walking up or down to the note that lands with the push; a push: one plain kick
and snare on the one, and on each further push of a special; a dive: the band rests one beat and a glass ring sounds (`synth::chime`),
and the falling fighter plays one note from the strike, bent down an octave into the landing; a special: a fanfare by the whole side
together (a Free For All: the fighter alone) with the band on each push; a low sting when a LOW lights; the last three turns before the
K.O. window: the coolest riffs and special techniques, not more notes, drums unchanged; the round card: the round winner's sting, three
notes on beats 3 and 4; the K.O.: tape stop at `t_ko` (music only); two bars of victory by the whole winning side, then the opening
groove to the end. No crowd sounds and no stage sounds. Levels and master as boxing.

- [ ] Tests: `steps_walk_to_the_one`, `dive_note_bends_down_an_octave`, `band_rests_a_beat_on_a_dive`, `round_sting_three_notes`,
  `only_the_mover_plays` (pairs: the mover's own instrument), `free_for_all_six_voices`, `bar_fight_music_unchanged` (Bar Fight's
  sample score byte-equal before and after); in bf-content `dive_soundtrack_levels` (-14 LUFS +-0.5; each fighter 3 dB +-1.5 over the
  band by `heard::over_band`; the loop join smooth).
- [ ] Implement, test, commit. Render the audio of the Task 17 fit and read its levels report.

## Stage 5: the render (`bf-export`, `bf-cli`)

### Task 19: the Stage Dive render job (`bf-export/src/dive_job.rs`)

**Produces:** `pub fn run_dive_job(ff: &FightFile, m: Arc<Match>, opts: &JobOpts, on: &(dyn Fn(JobEvent) + Sync), cancel: &AtomicBool)
-> Result<PathBuf, ExportError>` beside `run_bar_job`, sharing its helpers and output (frames, `cover.png` = the line-up card,
`caption.txt`, `audio.wav`, the encoder); checks: safe zone (notes only), loudness, levels, loop picture and audio, and two notes-only
checks `pushes_on_grid` and `ko_in_window`. `ballfight render` and `check` dispatch on the game.

- [ ] Tests: `dive_job_makes_a_clip` (frames 0..60 at 30 fps with the system ffmpeg; skips like boxing's when ffmpeg is missing); e2e
  `stage_dive_whole_render` (`#[ignore]`, the whole 61 s).
- [ ] Implement, test, commit. Render the whole fit video in the cloud, look at stills and levels; the lead posts it to Aedan as progress.

## Stage 6: the app (`bf-app`)

### Task 20: the draft carries Stage Dive (`model/draft.rs`, `engine/convert.rs`, `state/`)

**Produces:** `Draft` gains `#[serde(default)] pub dive: DiveDraft` with `pub struct DiveDraft { pub kind: Kind, pub counts: [u8; 2],
pub players: u8, pub places: Vec<Place>, pub fill: Fill, pub stage: Option<u8>, pub start: Start }`, `pub struct Place { pub name:
Option<String>, pub locked: bool }`, `pub enum Fill { Hand, Fairest, SameFamily }`, `pub enum Start { Line, Wall, Arrow, Ring,
Dice(Vec<[u8; 2]>), Hand(Vec<[u8; 2]>) }` (defaults: squads 3 v 3, players 4, Hand, Auto, Line); `convert::build` writes `[stage_dive]`
(sides from the kind, the pair, the places and the counts; squares from the start) and `draft_of` reads it; `FightKey` gains the
settings; a change of game, kind or places re-describes like a fighter change; Stage Dive's tempo never uses 25 bars (Bar Fight's bars
rule widened to both games).

- [ ] Tests: `draft_round_trip_stage_dive`; `old_drafts_load_as_before` (an `autopilot.toml` and a `queue.json` from `tests/compat/`);
  `boxing_and_bar_files_unchanged`; `stage_dive_avoids_25_bars`; `kind_change_redescribes`.
- [ ] Implement, `cargo test --release -p bf-app --lib`, commit.

### Task 21: the engine side of the desk (`engine/{balance,search,finder,frames,takes,jobs,content,fill}.rs`)

Every handler branches on the game. Balance: `dive_shares` on 400 seeds; Fair 40 to 60 percent (a Free For All within 7 points);
squads under 40 percent get BL2 once (as Task 13), the stage and squares following; an unfair duel or pair is "Can't make as Stage
Dive" (the request waits for boxing or Bar Fight); an unfair Free For All can't be made until its places change. Search: `search_by`
with `fight_dive`, the game and match in the search key so caches never mix. Finder (autopilot), card frames and previews
(`build_dive_picture` at the card times), takes (`DivePicture` as a `FrameSource`, `build_dive_soundtrack`), jobs (`run_dive_job`),
describe (Stage Dive captions). Fills: `pub fn fill_fairest(..) -> Vec<String>` (each open, unlocked place in order: every offered
fighter, 60 test fights each, the one nearest an even share kept) and `pub fn fill_same_family(..)` (each requested fighter's partner
from its own family, the fairest; a Free For All's others one from each other family, the fairest); fighters without a row are never
offered.

- [ ] Tests: `dive_search_finds_fits` (real engine, small `--max`); `bl2_adds_one_to_the_weaker_squad`; `bl2_removes_one_when_at_four`;
  `duel_unfair_cant_make`; `fill_fairest_keeps_locked_places`; `fill_same_family`; `auto_fill_skips_fighters_without_rows`;
  `dive_take_plays`.
- [ ] Implement, test, commit.

### Task 22: the desk: the Mode row and the match sheet (`model/desk.rs`, `screens/{recipe,more,desk,match_sheet}.rs`, `widgets/stage_map.rs`)

The Mode row becomes three-way (Boxing · Bar Fight · Stage Dive); `rows(Game::StageDive)` = Mode, Request, Fighters, Match, Balance,
Music, Caption (Match in place of Show). The Match row sums the match up ("Squads 3 v 3 · 7 × 7 · Arrow, moved") and opens the setup
sheet over the desk, in the Ball Studio look: Kind (1 v 1 · Squads · Pairs · Free for all); How many (a stepper per squad side, 2 to 4,
or Players 3 to 6); Who (each empty place says Add and opens the fighter picker, fighters without a row greyed; Auto: fairest and Auto:
same family; a lock on each place); Stage (Auto, − and +, 5 × 5 to 8 × 8) and Shape (Square ▾); Start (Line, Wall, Arrow and the dice; a
Free For All Ring and the dice); the big stage map (the LED wall at the top, the crowd below; drag a fighter square to square inside its
half, anywhere in a Free For All; the row then adds "moved"); the fairness line ("Fair · Flutes 48%", tested again after each change);
Done (closes the sheet; Find fights runs again). Flipping the Mode row runs Balance and Find fights again for the game chosen.

- [ ] Tests: `rows_per_game`; `match_summary_words`; `sheet_drag_keeps_halves`; `stage_minus_plus_range`; `done_reruns_find`. The desk's
  UI snapshots change; they are re-made and checked on the PC in Task 24.
- [ ] Implement, test, commit.

### Task 23: cards, tags, the timeline, autopilot, Episodes, captions and requests

- Tags (`tags_for(Game::StageDive)`): Comeback (the winners were behind at some point; a duel: lost round 1), Photo finish (the
  winners end with one; a duel 2-1), Back and forth (a count of lead changes, 3 to start; an `#[ignore]` report test prints each tag's
  share over 300 found fits for boxing and Stage Dive, and the count is set so its share is nearest boxing's), Last-second swing (the
  last lead change 3 s or less before the K.O.), Double dive (one push puts two off), Friendly fire (a push puts a teammate off), Stomp
  (the winners keep everyone; a duel 2-0), Hanging on (a fighter left teetering after an enemy turn puts someone out on its side's
  next turn); a Free For All earns only Double dive and Hanging on.
- Highlights: every dive, every special, the K.O. turn. The turn strip (Bar Fight's widget): ▼ per dive, ★ per special, the K.O. turn
  gold, a gap for a round card. Result words: "FLUTES win 3 v 0 · K.O. turn 13", "TRUMPET wins 2-1", "TUBA wins the Free For All".
- Autopilot: the game switch column gains Stage Dive; a Stage Dive row has a match chip (starts on the pair's fairest kind, every kind
  tested; its menu shows each kind's health with the unfair ones greyed, and Fill: Same family (default) or Fairest); its videos use the
  chip's kind, stage Auto, the dice rolled from the video's seed and the places auto-filled; it never moves a pair to Stage Dive by itself.
- Episodes: the Mode column says "Stage Dive · Squads 3 v 3", with a filter; a rematch is the same pair, game and kind; a request
  counts as done once its pair is made in any game (unchanged).
- Captions: "Flute vs Euphonium STAGE DIVE", pairs "Flute + Clarinet vs Tuba + Trumpet STAGE DIVE", a Free For All every fighter
  joined by vs; "comment the next stage dive"; "#stagedive"; `tests/ui/wording.rs` NAMES gets "STAGE DIVE" and "Stage Dive".
- Requests: `pub fn split_match(text: &str) -> Option<Asked>` with `pub enum Asked { Pair(String, String), Teams([String; 2], [String; 2]),
  Many(Vec<String>) }` ("and", "&", "+", "," and "vs" read as today's splitter reads "vs"); the queue keeps today's pair key; the extra
  names fill the places when the desk is set to Stage Dive (pairs or Free For All). Boxing and Bar Fight read requests as today.
- The lead (not the implementer) checks the `fight-request-sheet-update` skill against comments naming three or more fighters or two
  teams, and proposes any change to Aedan as an edit to his skill.

- [ ] Tests: `dive_tags`; `ffa_only_two_tags`; `dive_highlights`; `turn_strip_dives`; `autopilot_chip_persists`;
  `episodes_filter_by_game_and_match`; `rematch_same_game_and_kind`; `dive_captions`; `split_match_reads_teams_and_many`.
- [ ] Implement, test, commit.

## Stage 7: finish

### Task 24: one real video, the PC checks, HANDOFF, merge

- [ ] HANDOFF: a "Stage Dive (Dec 17)" section (what it is, where the code lives, the CLI, tuning, tests); the design doc's link stays.
- [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the changed crates' tests in the cloud.
- [ ] The PC (Remote Control, `F:\!Ai Stuff\InstrumentBattleMachine`, main folder): `cargo test --release --locked -p bf-app --test ui`
  with `UPDATE_SNAPSHOTS=true` for the changed snapshots, look at them, commit them; `-p bf-app` lib and compat; if the PC cannot be
  reached, list the snapshots for the next install.
- [ ] A whole-branch review (fresh reviewer), fixes, then merge PR #126 into `claude/project-thread-h102zt`. No install.
