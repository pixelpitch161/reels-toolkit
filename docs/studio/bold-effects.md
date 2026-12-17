# Bold effects: how a fighter's upgraded moves are built

The owner picked upgraded attack visuals for every fighter (the round 2 review of 2026-11-24): twelve shared
upgrades (S1 to S12), new looks for all four moves of each fighter, and side banners for special-move names
(N4). This page is the guide for building one fighter's four moves. CORNET is the worked example.

## The one rule that matters most

Everything is **opt-in and look-only**.

- A fight file asks for the upgrades with `picture.effects = "bold"`. `PictureCtx::bold` is then `true`.
  Without it every frame must stay bit-for-bit what it was (the series' videos and hundreds of reference
  pictures depend on it). So: never change what a look draws when `p.bold` is false. Every change sits behind
  `if p.bold { ... }`.
- Never touch the fight: nothing in `bf-sim`, no damage, timing, sound or balance. The picture reads the
  finished recording and draws it differently, that is all.
- Engine 1 style: flat pixel shapes, dark outlines, canvas light. No 3D models, no gradients, no blur.
- Never edit `projects/`, `reelkit/` or `series/` at the repository root.

## Where the code goes

For the fighter in `crates/bf-content/src/fighters/<slug>/`:

1. Create `bold.rs` beside `look.rs`. It is a child module of the look, so it can use the look's private
   fields and helpers through `use super::{...}`.
2. In `look.rs` add, near the top:

   ```rust
   /// The same moves with the bold effects.
   #[path = "bold.rs"]
   mod bold;
   ```

3. In each hook of `look.rs` whose drawing changes, hand over first thing:

   ```rust
   fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
       if p.bold {
           return self.bold_canvas(p, ic, c);
       }
       // ... the classic code, untouched
   }
   ```

   and write `pub(super) fn bold_canvas(...)` in an `impl <Slug>Look` block in `bold.rs`. A bold hook usually
   re-does what the classic hook draws, but bolder. When only a small part changes, the bold function may call
   small private helpers of `look.rs` (make none of them behave differently). A hook the look does not have
   yet (often `after_grade`, `bold_status`, `bold_hit_size`) is added to the `impl Look for ...` block and
   does its work only when `p.bold`.
4. Touch only that fighter's folder. If you need a helper the toolkit lacks, write it in your `bold.rs` and
   say so in your report; do not edit `bf-picture` or another fighter's folder.

Read `fighters/cornet/bold.rs` and the `p.bold` lines of `fighters/cornet/look.rs` before you start.

## What the ring already does for every fighter (do not draw these again)

All in `bf-picture/src/bold/shared.rs`, automatic when bold:

| Code | What happens by itself |
| --- | --- |
| S4 | Every `hit` event pops in one of three sizes: star, ring and chips, and a heavy hit shakes the camera and squashes the victim. The size comes from the fight's own scale (`bf_picture::bold::hits::Scale`, since 2026-12-09): the fight's biggest few blows are heavy, at most one every 2.5 s. `Look::bold_hit_size` can call a kind of hit heavy (it then stands for heavy when no bigger blow is within 2.5 s), keep it smaller, or silence it (return `None` for no pop, for example for a tick of a long grind). It can no longer make every hit of a kind heavy. |
| S6 | While a fighter is hasted (the run's `HA` array): afterimages, a circling note and a draining ring. |
| S7 | A low-HP move: the ring dims round its fighter and the move's name shows big on its banner. |
| S8 | Floor marks (`fx.mk`) live at most two beats and only the newest six show. |
| S9 | A shield (the run's `SH` array): a ring that thins as it runs down and a white flare on a `block`. `p.bold_shield_left(k, t)`, `p.bold_last_block(k, t)` give the numbers for a fighter's own shield art. |
| S10 | Ropes bow deeper and a spark runs along them. |
| S11 | A level-up: gold ring and up-arrow on the ball. |
| S12 | Slow (the ball's `st.slow`) is marked by itself. Stun, Pin, Silence and Sour are reported by the look that causes them, through `Look::bold_status` (who, kind, share of time left); the ring draws the marks. |
| N4 | The special-move names on side ribbons. |
| Hits | The hit effects (`bf_picture::bold::hits`, picks D1 D2 D8 D9 I2 B2 A1 K2 of 2026-12-05): every hit's damage pops off the ball that was hit, fast hits by one fighter add up into one number with `N HITS`, a hit of 3 times the hitter's median and 4 HP or more shows CRIT!, and the finishing hit's number slams in big and red while the loser's HP bar breaks up. A thin HP ring round each ball loses a torn piece on each hit, the hit ball flashes white (at most once a tenth of a second), a heavy hit sets off camera flashes in the crowd and cracks the bar, and the hit side of the HUD jolts. All of it reads the `hit` events, so a look needs nothing; a hit `bold_hit_size` silences also gets no flash or jolt (it still shows its number). Round 3 (picks HF1 HF2 HF3 HC2 HN2 HN3 HR1 HA1 HA2 HK1 HK2 HX1 HX2 of 2026-12-09) put all of it on the one scale above, gave the numbers an edge in the hitter's colour, named rope slams, dodges and blocks, made the ring bolder, and added the K.O. combo number, the ring burst, the rope shake and the crowd's K.O. storm. Easier-to-follow fights (picks WW1 WH3 WH4 WC3 WC4 of 2026-12-10): the lost part of the HP ring keeps the fighter's colour, darkened, with a thin pale outer line; each number stands fully on its own side of the ball that was hit and steps outward past the other fighter's numbers (since 2026-12-16 it keeps that side while it shows, goes over to the other side only when it has stood over the hitter's ball for a tenth of a second, and glides over a fifth of a second whenever it has to move, where it used to jump between two frames; it goes above the numbers in its way, or below them where there is no room above, and the K.O. number stands under the word "K.O."); a newer number on the same fighter fades an older plain or combo number in 0.1 s (CRIT! and K.O. keep their time); and until the K.O. the other fighter's effects drawn over the ring pass behind a ball. `picture.number_size` (0.5 to 1.5, Settings' "Damage numbers") scales every number and hit count but the K.O. number. `picture.hit_fx = false` in a fight file turns all of it off for that fight. |
| VS card | The bold VS card (`bf_picture::title::bold`, picks C1 X1 X3 X5 X6 of 2026-12-03): see below. |

### The bold VS card

A bold fight's intro card is the classic card's layout and beat order with more going on: each ball flies in
and bounces as its name slams, the panels drift (no white flashes since 2026-12-03), the crack throws gold sparks, the camera
jolts in on every slam, the balls lunge on beat 4, and where the classic doors would slide the card shatters.
The balls are not part of the glass: they fall into the ring and land on the fighters' spots at the start of
bar 1. At the end of the video the shards fly back together, so the loop still resets on frame 0's slam.

- It needs nothing from a fighter: it uses the classic card's panels, close-up sprites, colours and the fight
  file's `title_lines`, `title_balls` and `middle`. A new fighter's VS-card panel works on both cards.
- `TitleCard::into_bold(seed, landing)` makes a card bold (`ring/mod.rs` does it when `p.bold`, with the
  fight file's `shard_seed` and the fighters' screen spots at bar 1; the app's preview passes no landing).
  A card that was not made bold is the classic port, byte for byte, and keeps its reference frames.
- While the card's balls are in play the ring does not draw its fighters (`TitleCard::hides_fighters`), so
  there is never a double ball.
- `door_offset(t) == 0.0` still means "the card covers the HUD", and `cover_frame()` is the last frame before
  beat 4.
- It is judged by eye, not by reference frames. The unit tests (`title/bold/tests.rs`) pin its timeline, that
  the same fight file gives the same frames, and that unbroken shards are the picture exactly.

### The opening's hooks

A bold fight whose fight file has `picture.opening` (2026-12-09; design
`docs/studio/2026-12-09-intro-card-hooks-design.md`) opens with words that give a viewer a reason to stay. A
fight file without the key is drawn and sounds exactly as before, frame for frame.

- **On the card:** with `"together"` both names slam in on beat 1, one block per fighter (team, wins and
  losses) slides in on beat 2, and VS lands on beat 3 (the sound follows, `bf-sound/src/score.rs`). A
  requester's comment sits in a bubble between the names, wrapped onto up to three lines (120 letters at
  most); VS lands on top of it and it stays (Aedan, 2026-12-09).
- **In the countdown:** with `"question"`, WHO WINS? and the two answers (the teams, or the names when both
  are in one section) stand above the ring, and a credit line changes on each count: who asked, who they
  picked or the second handle, how many more asked.
- **In the fight:** every requester gets a sign in the crowd with their whole handle (31 letters at most), held
  up by one of the three rows over the ring's top ropes, both arms raised: the first over the upper right ropes,
  the second over the upper left, the third behind the top corner, any more on the nearest free seat
  (`PictureCtx::opening_signs`: each board inside the safe area, over the ropes and clear of the others). They are
  drawn with the crowd (`ring/arena.rs`, after the last person), so they take the arena's light, lens and grade;
  the HUD's banners pass over them like any scenery. After the K.O. a plate under the
  winner's name says CALLED IT or NOT TODAY when they picked a winner. The end caption asks for the next
  match-up in the comments.
- The fight file carries all of it: `opening = ["together", "question"]`, `requested_by`, `request_comment`,
  `request_pick`, `request_count`, `teams`, `records` under `[picture]` (`bf-core/src/fightfile`). The picture
  only draws what the file says (`bf-picture/src/bold/opening.rs`, `OpeningFx`); it never looks anything up.
- The app writes it (`bf-app/src/engine/convert.rs`): a fight started in the app has the opening, with what
  the Match-up screen's "Request" row holds. A fight opened from its own file keeps its opening or its lack
  of one, unless a requester is typed for it. When a card is drawn, a seed's take is made or a video starts,
  `dress_card` (`apply_intro`, then REMATCH) lays
  Settings' "Intro card" switches, each fighter's section as its team, and its record over the fights
  ticked as uploaded (this fight not counted) over it. A take already made is made again when the request,
  the switches or the records change, once a step opens or the player is used. A series episode never gets one.
- Lettering is the pixel font plus `@` and `_`; handles and comments are cleaned and cut to what fits
  (`clean`, `fit`), so nothing a viewer typed can leave the safe area or fail a render.

## No whole-picture flashes

A fighter's flash lights the ring, not the screen (WC3, 2026-12-10): a charge, a burst or a blast is a local light
round the ball or the move (`px::disc` in the move's colour fading over about a tenth of a second, a white core,
`fr.glow`), never a fill or a wash over the whole frame. A fight has a hit every tenth of a second at its busiest,
and a screen that goes white hides who hits whom. The crowd's camera flashes and the K.O.'s own effects are the
ring's, not a fighter's, and stay as they are.

## The toolkit for a fighter's own moves (`bf_picture::bold`)

- `bold::thick_line(fr, cam, &world_pts, col, width)`, `bold::outlined_poly(fr, cam, &world_pts, col)`,
  `bold::blob(fr, cam, world_pt, r, col)`: S2, readable weapons in the painter pass (`draw_item`). Dark
  outline, body, light edge.
- `bold::hold_time(p, who, &["how"], t)`: S1. Read a jabbing or swinging weapon's pose at this time instead of
  `t` and it holds where it touched for three frames after its hit.
- `bold::until(p, who, &["kind" or "hit:how"], t, window)`: S3. The next event within `window` seconds, with
  how far the wind-up is (0 to 1). Use it for a pull-back, a glint (`px::glint`) and a floor mark where the
  move will land (`floor::target`, `floor::lane`). `bold::since(...)` is the same looking back.
- `bold::floor` (canvas light, in `canvas` / `canvas_wave` hooks, `ic` and the `CanvasCtx`): `ring`, `disc`,
  `shade`, `lane`, `dashes`, `target`, and S5: `wave(ic, c, Family::X, w, t, tint, k)` for one of the ring's
  own shock waves and `band(ic, c, Family::X, cx, cz, r, fade, t, tint, k)` for a ring you place yourself.
  Families: `Brass` (stacked gold bands), `Strings` (wobbles like a plucked string), `Air` (soft puffs),
  `Quake` (lifted tiles), `Noise` (jagged). Tints are canvas light: `bold::light(colour)`.
- `bold::px` (crisp pixel shapes on the finished picture, in `after_grade` with the `Pic`, at screen
  positions from `bold::at(cam, x, z, y)` or the `DrawnBall`s): `disc`, `ring`, `arc`, `line`, `polyline`,
  `poly`, `star`, `cross`, `arrow`, `glint`, `brackets`, `wash` (drain the colour), `dim_outside`, and the
  outlined `ink_*` versions of each. Colours are 0 to 255.
- Colours and easing: `bold::INK`, `WHITE`, `GOLD`, `pale`, `deep`, `light`, `ease_out`, `ease_in`,
  `bold::px_per_unit`.
- Small things several fighters needed: `bold::thin_line` (a string or wire too fine for `thick_line`),
  `bold::matte_blob` (a blob without the highlight), `bold::events_in(p, who, kinds, t0, t1)` (every event in
  a stretch, for volleys and grinds), `bold::how(e)` / `bold::text(e, i)` (an event's text without a panic on
  a short event), `px::chips` (splinters flying from a point), `px::note` (a little eighth note),
  `px::speed_lines` (streaks behind a ball sent flying), `px::rnd(seed, n)` (the dice: always the same for
  the same numbers).
- The kinds of `since`, `until` and `events_in` may be a plain event kind, `"hit:how"`, or `"ability:kind"` /
  `"ability:NAME"` for one ability.

The files are short and documented; read the signatures there rather than guessing.

## Reading the fight

- Events: `p.rec.events` (time-sorted; `p.ev_t` holds the times). Python indices: `e.f(i)`, `e.i(i)`, `e.s(i)`
  with `e[0]` the time, `e[1]` the kind, `e[2]` the fighter (`e.who()`). A `hit` is
  `[t, 'hit', attacker, victim, damage, x, z, how]`; an `ability` is `[t, 'ability', who, name, kind, first]`.
- What each weapon and ability writes is documented at the top of its file in `bf-sim/src/kinds/` and
  `bf-sim/src/abilities/` (find the fighter's kinds in `bf-content/data/roster.json` or `roster_new.json`).
- Per-frame values: the ball states `c.fs[k]` / `f.fs[k]` and the run's arrays (`p.run.f(key, i, k)`).
- The existing look already finds everything the classic drawing needs. Reuse how it reads the fight.

## Looking at your work

Build the dev binary (seconds after the first time) and draw contact sheets:

```
cd studio
cargo build -p bf-cli 2>&1 | grep -E "^(warning|error)" -A12
./target/debug/ballfight moves fights/dev/bold_<slug>.toml --out <new folder> --fighter 0 --zoom
```

- `fights/dev/bold_<slug>.toml`: the fighter against the target dummy (it never attacks), bold.
- `fights/dev/bold_<slug>_low.toml`: against a real fighter with the odds against it, so its low-HP move
  fires.
- `moves` draws, for the first time each kind of event happens, frames a little before, at and after it.
  `--kinds ability:NAME,hit:how,...` picks kinds (prefix match, as the labels in `moments.json` name them),
  `--nth N` takes the Nth time instead of the first (the first use is often behind the FIGHT! card),
  `--offsets=-0.2,0.04,0.3,0.8` sets the frames, `--at 12.5,13 --only-at` draws given times, `--zoom` shows the
  ring at twice the size (leave it out to see the whole frame with the banners), `--effects classic` draws
  the old look for comparison. `--out` must be a folder that does not exist yet.
- `--list` (no `--out`) draws nothing and prints every kind of event with how often it happens and its first
  times: start there. An event is filed under the fighter in its element 2, which for some is the victim
  (`slow`, `parry`, `muffle`), so list without `--fighter` when one seems missing.
- For a look that needs something the two dev fights lack (a projectile to parry, a shield to hit), copy a dev
  fight file to your scratch folder with another opponent and use that; do not add fight files to the
  repository.
- Under the low-HP spotlight the ring is dimmed after the painter pass, so white drawn in `draw_item` or
  `over_ring` comes out grey there: the brightest marks of a low-HP move belong in `after_grade`.
- The camera looks down on the ring from about 60 degrees, so a flat thing tilted steeply towards it (a
  flipped plate, a lid, a card) is nearly edge-on and vanishes: lay such shapes flat on the floor or stand
  them upright facing the camera.
- Only still frames: do not run tests, `ballfight render`, `check` or `bench` here. Tests run on the owner's
  PC.

Look at the sheets (they are PNGs) and fix what does not read. "Close enough for the eye test" is the bar:
each of the three beats of each move should be clearly visible, bigger and clearer than classic, in the
fighter's colours. Do not polish beyond that.

## Maths

Every `sin`, `cos`, `tan`, `atan2`, `hypot`, `powf`, `powi`, `exp`, `ln` goes through `bf_core::dmath`
(`dmath::cos(a)`, `dmath::hypot(x, y)`, `dmath::TAU`), never the std methods (`a.cos()`, `f64::powi`): the
engine's frames must be the same bits on every PC, and the test `bf-core/tests/no_std_maths.rs` fails on any
direct call in these crates. `sqrt`, `abs`, `min`, `max`, `floor`, `round` are fine as methods.

## Before you report

```
cargo fmt
cargo clippy -p bf-content --all-targets -- -D warnings 2>&1 | grep -E "^(warning|error)" -A12
./target/debug/ballfight moves fights/dev/bold_<slug>.toml --out <new folder> --effects classic --kinds hit --nth 3
```

The last line is a smoke test that classic still draws. Classic frames must not change at all: do not move or
edit classic code beyond adding the `if p.bold` hand-overs, and keep helper changes to visibility only.
