# Stage Dive's picture at Boxing's quality: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task.

**Goal:** redraw Stage Dive's whole picture through the Boxing look kit (`bf_picture::boxlook`), so its festival stage, fighters, attacks, dives, HUD and cards have Boxing's art style and visual quality in its own arena and view.

**Architecture:** the match, the timing and the picture's plans (who moves when, what strikes where, which card shows when) stay. The drawing changes: every frame is one `Kit::draw` of a lit 3D world (surfaces, solids, glass balls, people, effects), then the screen (HUD, words, cards) on the finished bytes. Flat things on the stage are painted on a **sheet**, the stage's own texture in floor units, which the kit lights and shows in perspective; things in the air are drawn at world points over the world, with glows and lights.

**Tech stack:** Rust, `bf-picture` (`dive/`, `boxlook/`), `bf-content` (`dive_picture.rs`).

**Spec:** `docs/studio/2026-12-17-stage-dive-design.md` section 6 (the picks, still binding), and what Aedan asked on 2026-12-18:
- "The visuals for both modes are nowhere near the standard I was expecting. They should both use the same art style, visual quality, and instrument models as the Boxing mode."
- "Do not put it in the boxing ring. I just mean the same art style adapted to the new arena and view."
- "Do not just copy the hud and such from boxing. Again, it's just the same visual quality/art style, not literally a one for one copy."
- 2026-12-19, the camera: "45 degrees, lower" (the stills `1_lineup_p45` and `2_push_p45`).

The kit's interface: `.superpowers/sdd/boxing-look-kit/interface.md`. How each part maps to it: `stage-dive-mapping.md` there; where that file and this plan differ, this plan wins.

## Global constraints

- **Own arena, own view, own HUD.** No ring, ropes, stands, Boxing HP bars, HP in balls, damage numbers or VS card. No word pop-ups over the stage (design 6.2). Every pick in design 6.1 and 6.2 stays: the line-up card with the coin flip, flying off the card, the top bar with tokens and level pills, beat dots, LED wall takeovers and side banner, dives caught by the crowd's hands, the fallen carried to their own side, the gold K.O. wall, the winners' close-up with the team photo plate. No crowd sounds, no confetti, no slow motion.
- **No lens blur** (`PostNow::lens: None`): Aedan had it taken out of Boxing on 2026-12-17 ("Drop the blur").
- **Boxing is untouched:** nothing in `ring/`, `ui/` or `bold/` changes. Kit changes go in `boxlook/` only, on branch `vis-kit`, with no game code in them.
- **Determinism:** a frame is a pure function of its number: `bf_core::dmath` only for transcendental maths and `hypot`, no `HashMap`/`HashSet` iteration, stable sorts on `total_cmp`, nothing read from time, threads or the environment while drawing.
- **The video loops:** the last frame leads into frame 0 (Ruling 43: marks, holes and the fallen fade over the last bar).
- **Safe zone:** every word and panel stays inside `SAFE`, logged in the `DrawLog` as today; the top bar stays in rows 96 to 152.
- **Speed:** a frame costs no more than 1.3 times Boxing's own frame on the same PC (about 150 ms on one container core).
- **Style:** the repo's: doc comments in plain words that say what a thing is.
- Work by path (`git add -- <paths>`), never `git add -A`. Never edit `projects/`, `reelkit/` or `series/`.

## The look to reach (art direction)

Look at the Boxing stills in `/tmp/boxref/` (`sheet.png` and `t*.png`) before drawing anything, and put your stills next to them before you call a task done. What makes them good, and what each means here:

1. **A dark place lit by a show, not a daylight scene.** Boxing's picture is dark; the ring glows in it. So the festival is at **dusk**: a deep violet sky over a magenta and orange horizon, the field almost dark, and the stage lit by its own lights. The spike's tan daylight boards are too bright and flat.
2. **The two sides' colours light everything.** In Boxing one half of the ring and crowd is washed in one fighter's colour and the other half in the other's. Here the left of the stage, the field and the crowd take side 0's ring colour, the right side 1's, from real lamps; in a Free For All the lamps take the show's own cyan and orange.
3. **Neon edges and glow.** Boxing's ropes and boards glow. Here the stage's rim is a glowing LED strip (the old look's cyan `0x3ae8d8`), the LED wall is a real light source, lamps have halos and visible beams through haze, footlights sparkle along the lip.
4. **Glass balls that pop.** Each fighter is Boxing's glass ball with its instrument and colour design, with a spot shadow, a contact shadow, and its side's ring as a glowing band on the floor round it.
5. **Effects with weight.** Outlined bold shapes with a hot core, additive glow that blooms, coloured light thrown on the boards, the fighters and the crowd, sparks, a small shake. Nothing drawn as a flat unlit shape.
6. **Contrast where it matters.** Squares can be counted at a glance; the edge row reads as danger; the mover, the push and the fighter in danger are what the eye goes to first.

## Units and names (used by every task)

- **Floor units:** a square is 100 x 100 on every stage; the stage is `(n * 100)` square with `(0, 0)` its back-left corner, x to the right, y toward the crowd, `h` up. `Geo { n, cw: 100, ch: 100, x0: 0, y0: 0 }`, so the code written on `geo.tc`, `geo.sq_rect` and `geo.k()` keeps working (`k = 100 / 44`).
- **A ball's radius is 42** (0.84 of a square across): `FloorSpec { size: (n * 100, n * 100), ball_r: 42 }`, so a world unit is 70 floor units. `geo.ball_at(c, r)` is the middle of the square (height is real now); a standing ball's centre is at `h = 42`.
- **The stage is 80 high** over the field (`FIELD_H = -80`).
- **The camera:** `KitOptions { pitch: 45, sprite_max: 64, .. }`, yaw 0. Zoom 1 of the game (`Z1`, worked out per stage size) is the **whole stage**: its front edge spans 340 of the 360 px. A 7 x 7 stage then spans about rows 190 to 410 with balls of 18 px radius (5 x 5: 25 px; 8 x 8: 16 px), the bottom 40 px of the LED wall show under the top bar, and the crowd fills the frame below.
- `Now`: one frame's facts, made once: `t` (video time), `tp` (picture time, `picture_time`), the beat, the camera's `View`, the show's lights (`ShowNow`).

## Files

```
bf-picture/src/dive/
  mod.rs        DiveArt, DivePicture (new, frame, cover_frame), the frame's order, the world's Hooks
  geo.rs        Geo: squares, floor units, the stage's sizes (moved out of stage.rs)
  festival.rs   the place that never changes: surfaces, solids, LED wall frame, truss, lamps, line arrays, subs, sky, field
  sheet.rs      the stage's texture: boards, squares, edge; and the frame's sheet the marks, rings and floor shapes are painted on
  show.rs       ShowNow: the rig, lamps, beams, LED wall colour and spot aim at a time
  camera.rs     the camera plan in floor points and zoom; picture_time
  fighters.rs   poses, the balls, the side rings, wind-ups, hits
  crowd.rs      the people, the catching hands, the carried, the phones, the sign
  floor.rs      floor marks and walls
  fx.rs, powers.rs, shapes.rs, specials.rs     strikes
  hud.rs, banner.rs, cards.rs                  the screen
  pen.rs        flat drawing on the sheet and the screen
  stage.rs, sprites.rs  retired (RequestArt moves to cards.rs)
bf-content/tests/dive_look.rs    the look tool: named stills and contact sheets (ignored test)
```

---

## Task L1: Kit additions (branch `vis-kit`, worktree `/home/claude/wt/polish2`)

Two things a game needs that the kit does not give yet. No game code; Boxing untouched.

**Produces** (in `bf_picture::boxlook`, added to `interface.md` by the lead):

```rust
/// How a ball on a finished picture is drawn (`Kit::ball_on`).
#[derive(Clone, Debug, PartialEq)]
pub struct BallOn { pub glow: f64, pub yaw: Option<f64>, pub roll: f64, pub tint: Option<[f64; 3]>, pub alpha: f64 }
impl Default for BallOn { /* glow 0, yaw None (the art's own centre yaw, no wobble), roll 0, tint None, alpha 1 */ }

impl Kit {
    /// Draws ball `art` at screen point `at`, `r` px in radius, on a finished picture: a HUD token, a card's fighter, a ball flying
    /// off a card. Shaded exactly as `Kit::draw` shades a ball (glass, rim, highlight, instrument, colour design); no shadow, no
    /// depth. Any radius from 2 to `sprite_max`; supersampled under `supersample_below`. Cut by the picture's edge.
    pub fn ball_on(&self, img: &mut Rgb8, art: usize, at: (f64, f64), r: f64, look: &BallOn);
}

/// The camera without the balls, so a game can plan and test its camera before it has any art.
#[derive(Clone, Debug, PartialEq)]
pub struct Eye { /* floor, opts */ }
impl Eye {
    pub fn new(floor: FloorSpec, opts: KitOptions) -> Result<Eye, KitError>;
    pub fn floor(&self) -> &Floor;
    pub fn view(&self, center: (f64, f64), zoom: f64, yaw: f64, shake: (f64, f64)) -> View;      // the same View as Kit::view, bit for bit
    pub fn zoom_to_fit(&self, center: (f64, f64), pts: &[(f64, f64, f64)], fit: (i32, i32, i32, i32)) -> f64;
}
```

- [x] `Kit::view` and `Kit::zoom_to_fit` call `Eye`'s (one implementation); a kit holds an `Eye` (`Kit::eye(&self) -> &Eye`).
- [x] Tests: a ball drawn with `ball_on` on a black picture equals the same ball drawn by `Kit::draw` before the post chain, or the same `paint` with the same inputs, to the byte inside its disc; `alpha` 0 leaves every byte; a ball half off each edge does not panic and matches the uncut one where both exist; `r` 5, 12, 20, 48 for FLUTE, TRUMPET (its capped sprite) and CONTRABASS, written to a PNG; `Eye::view == Kit::view` on a grid of centres and zooms; sharing one kit across 4 threads gives the same bytes.
- [x] From the Task 5 review's minors: `text::glow_add` with `r <= 0` draws nothing (doc and test agree); `mod.rs`'s cost table says the times vary by about a quarter from run to run.
- [x] Gates: the kit's (`plan.md` in the kit folder): G-fmt, G-kit and the Boxing pins; the full G-box is not needed (nothing Boxing calls changes).
- [x] Commit `Boxing look kit: a ball on a finished picture, and the camera on its own`.

## Task L2: The place and the fighters (branch `sd-look`, worktree `/home/claude/wt/spike`)

The first whole frame through the kit: the festival at dusk, the fighters as glass balls standing, walking and being pushed on it, everything else carried over in a simple form so the app keeps building.

**Files:** create `geo.rs`, `festival.rs`, `sheet.rs`, `show.rs`, `bf-content/tests/dive_look.rs`; rewrite `mod.rs`, the drawing part of `fighters.rs`; change `bf-content/src/dive_picture.rs`; retire `stage.rs`, `sprites.rs`.

**Consumes:** the kit; from L1 `Kit::ball_on` and `Eye` (they land on `vis-kit` while you work: merge that branch when its commit is there; until then draw a token as a plain disc).

**Produces:**

```rust
// mod.rs
pub struct DiveArt { pub names: Vec<String>, pub colors: Vec<[u8; 3]>, pub rings: Vec<[u8; 3]>, pub request: Option<RequestArt>, pub fps: u32 }
impl DivePicture {
    /// `balls`: each fighter's ball art, in the match's fighter order (`bf_content::ball_art`).
    pub fn new(m: Arc<Match>, art: DiveArt, balls: Vec<BallArt>) -> Result<DivePicture, KitError>;
    pub fn frame_logged(&self, f: usize) -> (Rgb8, DrawLog);     // unchanged meaning, as are nf, frame, cover_frame
}
pub(super) struct Now { pub t: f64, pub tp: f64, pub beat: f64, pub view: boxlook::View, pub show: ShowNow }

// geo.rs
impl Geo {
    pub const SQ: f64 = 100.0; pub const BALL_R: f64 = 42.0; pub const STAGE_H: f64 = 80.0;
    pub fn eye(&self) -> Eye;                    // the pitch-45 camera on this floor
    pub fn whole(&self) -> (f64, f64, f64);      // the whole-stage view (cx, cy, kit zoom): what the game calls zoom 1
}

// sheet.rs: the stage's texture this frame, in floor units
pub struct Sheet { /* albedo, light, gloss at TEXELS per floor unit */ }
impl Sheet {
    /// The boards with nothing on them (made once), copied for a frame.
    pub fn boards(geo: &Geo) -> Sheet;
    /// A pen that paints the boards' colour in floor units (cracks, skids, paint): lit by the kit.
    pub fn paint(&mut self) -> Pen<'_>;
    /// A pen that adds light on the boards in floor units (rings, shock waves, lit squares): glows, not lit.
    pub fn light(&mut self) -> Pen<'_>;
    /// Gloss for a polygon of floor points (wet, ice): the spot's highlight shows on it.
    pub fn gloss(&mut self, pts: &[(f64, f64)], spec: f64, exponent: f64);
    /// Fills the kit's surface pixels from the sheet (filtered down where a texel is smaller than a pixel).
    pub fn fill(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>);
}

// show.rs
pub struct ShowNow {
    pub rig: Rig,                       // spot, side lamps, wall and lamp points; strikes add theirs with `lit`
    pub wall: V3,                       // the LED wall's own colour now (its light on the stage)
    pub lamps: Vec<Lamp>,               // the lamps on the truss: where, colour, strength, where each beam points
}
impl ShowNow { pub fn lit(&mut self, at: (f64, f64, f64), rgb: V3, k: f64, r: f64); }  // a light thrown by a strike or a special this frame
```

**The place** (sizes in floor units; w is the stage's width `n * 100`):
- [x] **Stage top** (`Surface` h 0, step 5): graphite-plum boards, albedo about (92, 84, 110) (Boxing's canvas is the reference for how bright a lit floor is), board seams along x, small fixings, slight wear; the square grid as clean darker lines 3 wide with every other square 7 % lighter, so squares count at a glance. The edge row reads as danger: a hazard stripe 9 wide along the three open edges in dark amber and graphite, and a faint warm tint on the edge squares. No bright tan.
- [x] **Rim:** a glowing LED strip along the front lip and both sides in `LINE` cyan (`0x3ae8d8`), caught by the bloom, pulsing gently on the beat; under it a dark stage front with panel joints and a row of small warm footlights.
- [x] **LED wall** at the back edge, the full width, about 0.56 w high, slightly behind the edge: a dark frame and cabinet grid; its face an `Item` drawn as LED cells (`fx::led_panel` or cells drawn the same way with a depth per cell). At rest it shows the music's bars over its lower part with a slow gradient behind them; it lights the back squares and the fighters' backs (3 or 4 `rig.point`s in its current colour).
- [x] **Truss and lamps:** two towers just outside the back corners, a beam over the wall, cross-bracing; six lamps with glowing lenses, halos and soft beams through the haze (additive cones that fade along their length, drawn in `Hooks::air`; a beam never washes out a fighter: at most 18 of 255 where it crosses the stage). The lamps on the left wear side 0's ring colour, on the right side 1's; they sweep slowly a whole number of times over the video so it loops (as `SWEEPS` today).
- [x] **Speakers:** a line array (a curved hanging column of dark boxes) on the outside of each tower, and low subs on the field in front of the lip at both front corners, no taller than the stage.
- [x] **Sky and land:** dusk through `fx::sky_wall` (violet, magenta, orange at the horizon; a low sun half set behind the wall's left shoulder), a dark treeline with a few tents and flags; a field of trampled grass so dark that the crowd and stage stand out.
- [x] **Light:** `Kit::rig`'s spot over the stage, aimed 0.5 of the way to the play; ambient a little violet; the two side lamps in the sides' ring colours, strong enough that the left third of the stage is clearly side 0's and the right third side 1's at the whole-stage view. `PostNow::beam` as Boxing's.
- [x] **Air:** a thin haze that thickens toward the wall, motes in the light.

**The fighters:**
- [x] Each `Pose` becomes a `Ball`: `at = (100 (c + 0.5), 100 (r + 0.5), 42 + lift)`, `angle` to `roll` (degrees), `scale`, squash and hit flash (`glow`, a white-hot rim) as today's `fx`; a ball in a hole sinks below the stage (`h` falls, it shrinks as `alpha` did). The fall over an edge: `at` from the edge square toward `Fall::to` with a real arc (up a little, then down to the crowd's hands at `h = -80 + 95`); L3b refines it.
- [x] **The side's ring** is a glowing band on the sheet round each ball, 1.24 to 1.40 of its radius, in its side's ring colour with a dark outline, so it lies on the boards in perspective and the ball stands in it; the mover's is brighter with a white edge and fills round through its wind-up (as `windup` today); friendly fire turns it red. A dark mark under it keeps it readable on any light.
- [x] The mover also gets the follow spot: `rig.spot.aim` leans to it, and its ball's `glow` rises through the wind-up.

**Carried over simply** (their own tasks redo them): the floor marks and every strike are painted flat with the sheet's pens (their floor points are unchanged); walls between squares are `Solid::block`s 35 high; people from `crowd_rows` in rows from 60 past the front edge; the HUD, banners and cards draw on the finished picture as today, with `ball_on` tokens; the camera is the whole-stage view with today's plan's zoom kept between 1 and 1.4 and its centre clamped so the stage stays in frame (L3a replaces it).

**The look tool** (`bf-content/tests/dive_look.rs`, `#[ignore]`, `DIVE_LOOK_OUT=dir`, optional `DIVE_LOOK=name,name`): named moments of the four fights in `studio/fights/dive/`, found by rule from the recorded match (line-up card, first wind-up, first push on the one, a teeter, a dive half way, a catch, each special's takeover at its strike, a cracked floor, the K.O., the winners' plate, the last frame), drawn on all cores and written at 1080 x 1920, plus one contact sheet per fight at a third of that size.

- [x] Tests: the frame is the same on 1 and 4 threads and drawn twice; every fighter on the stage in `matches()` is drawn within 2 px of `View::to_screen` of its pose; at the whole-stage view of n 5 to 8 the stage's front edge spans 336 to 344 px, the wall shows at least 36 px under row 152 and no ball is cut; the ring's colour under each ball reads as its side's (hue within 20 degrees at six points round the ring) on a stage lit by both sides; neighbouring squares differ by at least 5 of 255 in the mean picture of an empty stage; the loop (last frame against frame 0) as today; Bar Fight's and Boxing's pictures untouched (their pins).
- [x] Every test of the old drawing that pinned 2D pixels goes with the drawing it pinned; every rule test (who is where when, what strikes when) stays and passes.
- [x] Stills with the look tool to `/tmp/look/L2/`, compared with `/tmp/boxref/`; timings of a whole-stage frame.
- [x] Commits as you go; the last leaves `cargo clippy` clean and the crates that use the picture building (`bf-content`, `bf-export`, `bf-cli`, `bf-app`).

## Task L3a: The camera (after L2; parallel with L3b to L3d)

**Files:** `camera.rs` (and `geo.rs` for the view's helpers).

**Consumes:** `Geo::eye`, `Geo::whole`, `Places`, `Fighters::pose`. **Produces:** `cam_plan(m, geo) -> Vec<CamKey { t, x, y, z }>` in floor points and game zoom (1 = the whole stage), `cam_at(keys, t)`, `shake_at(t)`, `picture_time` unchanged.

- [x] The plan's story stays (design 6.1): lean to the mover as it walks and winds up, the punch-in and freeze on the one, staying with the push and the dive, the teeter close-up, the push-in on the catch, pulling back for wide specials, the K.O. close-up on the winners at about 2, smooth glides that start on the beat grid, never a bounce to the beat.
- [x] **Home is everyone left, not the empty stage:** between turns the camera rests on the closest view (zoom 1 to 1.35) that shows every live fighter whole with its ring and one square of stage round them where there is one, so the fighters stay big as the stage empties. It changes only between turns.
- [x] `fit`: given a wanted view and what it must show (balls, hands, boxes, each a set of floor points with a pixel margin), the nearest view that shows them all inside the box under the top bar (row 156) and above row 636 (a catch above row 500), found by moving the centre and then easing the zoom out; worked out on `Eye::view(..).to_screen`, never on a flat rectangle.
- [x] The rulings, on the new projection: 40 and 51 (while the LED wall speaks, at least 30 px of it show under row 152, all through a takeover), 44 (at the K.O. every winner whole), 46 and 49 (in a held view no live fighter is cut by the frame: whole or out; a diver whole until past the edge).
- [x] `shake_at`: a small screen shake on a push that lands (3 px, 0.25 s), larger on a dive's launch and a special's strike (5 px, 0.35 s), none otherwise.
- [x] Tests: each ruling over `matches()`, `cracking()` and `every_kit()` at 30 fps by rule (points on screen), not by pixel; the zoom's bounds; glides have no jump (no point of the stage moves over 9 px in a frame at 30 fps but at the K.O.'s cut-in); the loop.

## Task L3b: The crowd and the dives (after L2; parallel)

**Files:** `crowd.rs`, the fall in `fighters.rs`.

- [x] **Our own people**, drawn as `Item`s, seen from behind: heads with hair or caps (at least five shapes), shoulders and shirts, some arms up, some holding a lit phone, a few on shoulders. Head about 0.2 world units in radius, shoulders 0.85 wide, rows 60 floor units apart from 60 past the front edge to the bottom of the widest view, jittered from a seed, denser at the front. Lit by the show: a warm-to-white rim along heads and shoulders from the stage, the left half tinted by side 0's lamp, the right by side 1's (`side_tone`'s idea), dark enough in the body that the stage stays the brightest thing. They sway and hop on the beat a little (every other person), arms up through a special and the K.O.
- [x] **The dive** (design DV2, VD2): over the edge with a hop, a real arc through `h`, a tumble (`roll`), a streak behind it (`fx::trail`) and a shadow that slides from the stage down onto the crowd; the crowd under it opens its arms before it lands; it sinks into the hands and bounces once, with dust or sparkles in the side's colour and the glass ring the sound has, then is passed hand over hand to its own side's front corner (VC3) and stays there, dimmed, bobbing. Off a side it arcs round to the front crowd near that corner (Ruling 42).
- [x] **Hands:** arms with hands from the nearest 8 to 14 people reach to the ball and carry it, drawn under and in front of the ball so it lies in them.
- [x] The fallen sit whole on screen at the whole-stage view, never overlapping each other or the stage; up to 4 a side, up to 5 in a Free For All.
- [x] The requester's sign (`fx::held_sign`) over a front-row head, held up at the times it is today.
- [x] Tests: the catch is where the hands are at the landing frame; no jump in a diver's path (at most 26 px a frame at 30 fps at the whole-stage view); the fallen's rules; people never cover a live fighter on the stage; determinism.

## Task L3c: Pushes, powers, specials and floor marks (after L2; parallel; two implementers one after the other)

**Files:** part 1 `fx.rs`, `powers.rs`, `shapes.rs`, `floor.rs`; part 2 `specials.rs`.

- [x] **`Fx` draws in passes**, each strike's drawing called once per pass with the same time: `Sheet` (what lies on the boards: shock rings, cracks, dust, lit squares, the push's path), `Air` (what is in the air, at ball height or above: slashes, beams, shots, notes, stars, chips), `Glow` (additive light for the bloom). A shape says which it belongs to; circles on the boards are true circles in floor units.
- [x] **Bold shapes in the air** at Boxing's quality: `bold`'s look (dark outline, body, pale core) at `view.to_screen(x, y, h)`, sized by `px_per_unit`, hidden behind nearer balls where they pass behind them (depth-tested at their point).
- [x] **Every strike throws light:** `ShowNow::lit` at its middle in its colour, up at the strike and gone in 0.4 s, so the boards, fighters and front rows flash with it; sparks (`fx::Spray`) at each contact, an impact burst on the pushed ball, chips that fall under gravity and bounce.
- [x] **The push is the star** (the most common moment): before it, the squares the push will travel light up in the mover's ring colour in order (a lit path with a soft edge), the mover winds up; on the one: the hit flash, a burst, a skid of light along the path as the ball slides, a scrape mark left behind; at an edge the edge squares flash red.
- [x] Walls: solid blocks in the fighter's palette with a lit top edge; the LED wall flashes where a fighter hits it (JB1).
- [x] Floor marks (`FloorMarks`): cracks with depth (a pale edge on the lit side), holes with a dark mouth and a lit inner edge, wet and ice with gloss, sticky charges, skids; painted on the sheet, all lit.
- [x] Part 2: each special form's picture in the same passes, bigger light, the lamps and wall turning to its colour for its window, the crowd's arms up; the 49 looks keep their own motif.
- [x] Tests: every kit's own power and every special form draws something in the air, on the sheet and as light (pixel counts against the same frame without it); nothing whites out the picture (no more than 4 % of the pixels over 250 in any strike frame of `every_kit()`); the push's path matches the squares it moves; the walls' and marks' rule tests stay.
- [x] Contact sheets of all 49 powers and of every special form at their strike to `/tmp/look/L3c/`.

## Task L3d: The screen (after L2; parallel)

**Files:** `hud.rs`, `banner.rs`, `cards.rs`.

- [x] **Stage Dive's own layout, redrawn** with `boxlook::text`: the top bar's plates as see-through dark panels with a lit top line and a side-coloured edge glow (the LED wall shows faintly through), tokens as real glass balls (`ball_on`, radius 9 to 10) in glowing side rings, empty sockets with glass shards, level pills as lit pills (`text::pill`), beat dots as lit pips (`text::pip`) with the one in red, TURN n in the outlined font. The mover's token edged white and a little bigger; a token on an edge square red and shaking.
- [x] **The LED wall's words** (a special's name, K.O., the winners) are lit cells on the wall in the world: the placement rules of `wall_words` (inside the part the frame shows under the top bar, whole-pixel cells) stay, but they are drawn with the wall's face, so they glow, bloom and pass behind a fighter; still logged as words. The takeover floods the wall with the special's colour, with moving light in it; the K.O. turns it gold.
- [x] **The side banner** keeps its band and times, as a lit ribbon with the fighter's ball in it.
- [x] **The cards** (line-up with the coin flip, round card, team photo plate, end ask) keep their layouts, as deep panels over the darkened festival with side-coloured light from both sides, the fighters as large glass balls (radius 26 to 44 by head count) with glow and a slow turn, big outlined names, STAGE DIVE as glowing LED lettering, the coin with a real shine. The fly-in hands each ball over to the stage's own ball at `View::to_screen` and `px_per_unit` of its square with no jump.
- [x] Tests: the safe zone; the hand-over (centre within 1 px, radius within 0.5 px); contrast of every pill, token ring and word against what is under it (at least 4.5 to 1, Ruling 59), measured on frames where the LED wall is brightest; today's rule tests of what shows when.

## Task L4: Together (after L3a to L3d are merged)

- [ ] Merge the four branches, the whole test set, then the lead's art pass: full-length contact sheets (a still a second) of the four fights and three more pairings, a fix list by what the eye sees, fixed in one or two batches.
- [ ] Speed: the frame's cost by stage; under 1.3 times Boxing's.
- [x] A real video (squads, seed 39) for Aedan, with its cover.
- [x] `docs/studio/HANDOFF.md`'s Stage Dive section and the picture's module docs say how the picture is made now; the retired files are gone.

## Review focus

- A stage of every size (5 to 8) and every head count (1 to 4 a side, 3 to 6 in a Free For All): nothing is laid out for the 7 x 7 squad only.
- Two sides with nearly the same ring colour, and very dark or very pale fighters: rings, tokens and lamps still tell the sides apart.
- A fight with no special, one with several at once, and a K.O. by friendly fire or into a hole.
- 60 fps: the same picture at the same time as 30 fps.
- The seam from the last frame to the first.

## As built (Dec 22)

Everything above is built, with the changes below. Two boxes of L4 stay open: the whole test set was not run on the
joined tree (its `dive::` tests ran: `fighters_are_drawn_where_the_camera_puts_them` fails), and a frame costs 1.24 to
1.33 of Boxing's on average, with single frames up to 1.74, so the aim of 1.3 is only just reached. The slowest
specials and the winners' show cost more than a quiet frame.

**Added after L3:** every strike drawn again on one engine (`fx.rs`, `air.rs`, `skin.rs`), each wave and each big fan a
picture of its own chosen by the special's name (`waves.rs`, `fans.rs`), life at rest and the winners' show (`life.rs`,
`victory.rs`), and the dive's sound placed where the picture shows the landing.

**Changes of course:**

- L2: a side's ring runs from 1.00 to 1.17 of its ball's radius, not 1.24 to 1.40.
- L3a: a catch is filmed at zoom about 1.1, not 1.35, so that the LED wall, the back row and the hands all fit. The
  K.O.'s cut-in on the winners may move the picture up to 30 px a frame; every other glide keeps to 9.
- L3b: the crowd is Stage Dive's own people (`people.rs`), not the kit's crowd figures. The ball does not shatter at
  the K.O. A dive may land up to about half a second after its beat, because of the limit on how fast it moves on
  screen; the sound waits for it.
- L3c: strikes are drawn by one engine as shapes with a height, not in three passes, and what lies flat goes under the
  rings. The squares ahead of a push do not light up. A push to the edge takes at least 0.045 s a square
  (`SLIDE_LEAST`).
- L3d: the top bar shows only between the opening and closing cards, the winners are named on the LED wall and not on a
  plate, and the takeover of the LED wall has no portraits.
- A fighter without Stage Dive moves is refused in words and not offered on the setup sheet.
- Files the plan does not name: `air`, `skin`, `runs`, `neon`, `people`, `scene`, `push`, `lines`, `rounds`, `sweeps`,
  `waves`, `fans`, `feats`, `life`, `victory` and `led`, all in `bf-picture/src/dive/`.
