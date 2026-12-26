# Bar Fight look, spike 2: Bar Fight's own parts at Boxing's quality

Throwaway direction stills, 2026-12-18. Sample: `studio/fights/bar/trumpet_vs_tuba.toml` (seed 1176, TUBA wins, K.O.
turn 13 at 52.87 s). Every still uses Bar Fight's own follow cam at its time (straight down, no tilt), Bar Fight's page,
HUD layout and cards. Nothing comes from Boxing's place: no ring, ropes, crowd, LED boards or Boxing HUD layout.
Drawn at 360 x 640, scaled x3 (nearest) to 1080 x 1920. Code: `bar_look_spike2.rs.txt`, a `bf-cli` example. It was
deleted from the worktree afterwards, together with five temporary `pub` edits.

| Still | Time | Camera (cx, cy, z) | What |
| --- | --- | --- | --- |
| a | 23.50 s (frame 705) | (361, 320, 0.50) | turn 6 aims, whole page, TRUMPET's shot leaving A2 |
| b | 24.433 s (frame 733) | (448, 320, 0.66) | turn 6's first hit on TUBA B0, -65 |
| c | **53.733 s** (frame 1612) | (265, 307, 0.87) | the K.O. shatter on A1, the gold -101 |
| d | 0.80 s (frame 24) | (360, 320, 0.50) | the line-up card, the 4th ball on its note |
| e | 57.00 s (frame 1710) | (615, 178, 1.80) | the winner team photo over the K.O. close-up |

**Why 53.733 s for c.** The follow cam never closes in on the popped ball. It holds at z 0.78 until 53.45 s, then
glides to the shooter B0 at z 1.8. The popped A1 leaves the left edge at 53.93 s. So 53.73 s is the closest frame
(z 0.87) that still shows the whole shatter, with A1 at x 90 px.

Moods:
- **A, desk lamp:** warm cream page on a lacquered wood desk, a broad warm key, gentle falloff, faint side lights.
- **B, stage light:** a dark room and a tight warm spot that follows the camera's middle (70 %). Short side lights
  wash the page's left edge in TRUMPET yellow and its right edge in TUBA purple. Stronger vignette (0.58 against
  0.40), glows x 1.4.

## 1. What each part of the picture uses from Boxing

| Part | Boxing file and function | How |
| --- | --- | --- |
| Glass balls with the real models | `ring/ball.rs` `PictureCtx::draw_ball` (temporarily `pub`); `ring/state.rs` `PictureCtx::fighter`; `camera.rs` `Cam::new` | A Boxing ball state and one Boxing camera for each ball: pitch 58, with `cx`, `cy` set to the ball's page spot and `f` to give the wanted radius. So the glass, rim, highlight and instrument shade as in Boxing on a straight-down page. Balls under 16 px are drawn at 2x and averaged down. |
| K.O. shatter | `ring/shards.rs` `PictureCtx::draw_shards` (temporarily `pub`); `scene::to_world` | Shards at shard time `t_hs + (picture time - t_ko)`, through a straight-down `Cam` centred on the popped ball. They come from a Boxing fight of the same pair whose loser matches (seed search, seed 82). |
| White K.O. glow, ball glows, shot and hit glows | `raster.rs` `Glow`, `apply_glows` | Filed each frame; the shooter glows (`rp * 2.2`, `col * 0.8 + 50`), as in Boxing. |
| Light (key, ambient, side lights) | `ring/canvas.rs` formulas; `ring/state.rs` `lights_base`, `scene::SPOT`, `spot_cos` | Rebuilt per pixel in the example's `Env::light`: ambient, then key x lambert x pool x `(1 - 0.85 shadow)`, then side points `n.l / (1 + (d/r)^2)`, then emitters (shots, hits, the K.O. flash) that light the page. |
| Post | `post.rs` `bloom(225, 0.22)`, `grade(0.18, 1.18)`, `vignette(v, 0.55, 0.5, 0.47)`, `top_scrim(0.45, 100, 90)` | In `ring/frame.rs` order: glows, clip, bloom, grade, vignette x scrim. The HUD goes on after the post, as Boxing's does. |
| Dither | `config::BAYER` | `floor(v / 5 + bayer) * 5` on the page, the desk and the card sheet. |
| Text | `ui::label` with `font::OUTLINE`; `font::text_mask`; `ring/hud.rs` `big_text`; `bold/hits.rs` `draw_number` | Every HUD and card word is outlined. `big_text` for the K.O. number, VS and WINS!; `draw_number` for damage, with the `friendly` flag passed. |
| Panels, bars, pills, pips | `ui/hud.rs`, `ui::panel` colours | Copied into the example because they are private: the dark ink panel (fill, edge, lit line, drop shadow); Boxing's HP bar (well, lit top row, shaded bottom row, drain trail, low colour); the ability pill's lit look (body, lit and shade rows, halo). |
| Shapes | `bold/px.rs` `poly`, `polyline`, `arc`, `disc`, `ink_star` | Marks, rests, the star. |
| Upscale | `ring::upscale3` | x3 nearest. |

Bar Fight parts used as they are:
- `page/paper.rs` `Paper::new` and `view` (temporarily `pub`): the staves, clefs, bar lines and fibre as albedo.
- `BarPicture::camera` and `picture_time`.
- `page/mod.rs` `shot_pos` and `ring_of` (temporarily `pub`): the shots' paths.
- `bf_barfight::page::CoverPiece::contains`, and the turns' bites, writes and marks.
- The HUD, mini-map and card layouts, copied from `page/hud.rs`, `minimap.rs` and `cards.rs`.
- The marks' shapes and seeds, copied from `page/specials.rs` `mark()`.

## 2. What was hard

1. **White paper and Boxing's post.** Paper is about 240 grey. With bloom from 225, any light over about 0.9 burns it
   white. Mood B's first try was 40-78 % clipped. The fix:
   - keep the pool's peak (key plus ambient) at about 0.82;
   - give the side lights a short reach (radius 150, 50 high, 30 outside the page), so they colour the edges and not
     the middle.

   Measured after the fix:

   | Mood | Page median | 90th percentile | Clipped |
   | --- | --- | --- | --- |
   | A | about 185 | 200-215 | 3-9 % |
   | B | 100-165 | about 185 | under 4 % |

2. **Gloss on flat ink, seen straight down.** A flat top mirrors the key over hundreds of units, so every note went
   white. The fix:
   - set an eye point 1400 units over the view;
   - weight the sharp highlight to the bevel (`smoothstep(0.02, 0.22, 1 - n.z)`).
3. **Boxing's ball needs Boxing's world.** `draw_ball` wants a `PictureCtx`, a `BallState` and a camera. I built a
   boxing picture of the same pair and faked one camera for each ball. The shatter needed a whole Boxing fight with
   the right loser.
4. **Small balls.** At whole-page zoom a ball is 11 px, under Boxing's smallest sprite (12 px). Drawing at 2x and
   averaging keeps the glass clean. A thin, side-on model (TRUMPET) still reads only as a line with a bell; TUBA reads
   fine.
5. **The cover's relief.** CoverGrid's 2-unit cells are too coarse for a bevel at z 1.8, so I built a mask at
   2 samples a unit:
   - from `CoverPiece::contains`, then bites (chipped circles with noisy edges) and writes in time order, then rests;
   - blurred narrowly for height (the bevel) and widely for shadow and AO.
6. Hit flashes, as light emitters, blew out the hit ball and needed toning down. The first bite scorch looked like a
   dark flower. The card sheet picked up the staves from the paper's albedo.
7. **I forgot the specials' marks at first.** The ink rings of turns 4 and 10 are on today's frames. Laying the
   stills beside today's frames showed the gap. The marks are now printed into the paper before lighting.

## 3. What the real build needs from `bf_picture::boxlook` for a straight-down game

Read against `island-design/build/boxing-look-kit/interface.md`. The kit covers most of this. A straight-down page
needs these additions:

1. **Camera.**
   - Add an orthographic straight-down view: `KitOptions { pitch: 90.0, fov: 0.0 }` meaning ortho, or a
     `View::ortho(cx, cy, px_per_unit)`. Then `View::to_screen` equals Bar Fight's `camera::to_screen` exactly:
     `((x - cx) z + 180, (y - cy) z + 320)`, with optical centre row 320 and not 288.
   - Bar Fight's `z` is pixels per page unit. Kit zoom 1 is a 21.5 px ball radius; Bar Fight's is 22 px. The mapping
     must be exact, or the HUD, mini-map and numbers drift.
   - At pitch 90 a look-at matrix with y up degenerates. The kit must build the basis itself (screen down = floor
     +y).
   - `to_plane` has no horizon.
   - `depth` is the camera height minus `h`.
   - `PostNow::lens` should be `None`: a flat page needs no depth of field, and it halves the frame cost.
2. **Ball sprites drawn as Boxing's at any pitch.** `Ball` should take its position and radius from the scene's view,
   but shade the glass, rim, highlight and instrument through Boxing's own pitch-58 portrait camera. That is what
   this spike did by hand. Seen from a pitch-90 camera, the highlight lands in the middle and the instrument is seen
   from above. Also:
   - `KitOptions::sprite_min` (8 px) with a 2x supersampled path under about 16 px.
   - A per-ball pose (`yaw`/`roll` are there) so a game can stand a thin instrument up.
3. **Shadows.**
   - A floating ball needs a soft spot shadow whose penumbra grows with height. The spike projects from the key,
     radius `R (kz - z)/(kz - h)`, edge from 0.45 to 1.3 of it. The kit's 0.7 px blur is right only for balls on the
     floor.
   - The contact shadow should fade with height (`1 - h/hb`) and not be a fixed ambient x 0.5.
   - The page's drop shadow on the desk needs a wide soft caster: about 26 units of softness.
   - Per-caster softness would cover all three.
4. **The cover as raised solids.** Prisms through `Solid` would give hard flat-shaded walls, thousands of faces, and
   rebuilds at every bite. The cover is a heightfield. The kit should offer a heightfield surface, either a
   `Surface { height: Option<&HeightMap> }` or a hook `surface_height(key, x, y)`, and from it:
   - the per-pixel normal (the bevel);
   - self-shadow from the spot (a shifted, blurred height, or a short march);
   - AO at the foot;
   - a gloss term, a per-pixel `spec` and `exponent`.

   Today `Hooks::surface_light` gets no rig and no normal, so the game cannot re-light a bevel itself.
5. **Text and panels.** Re-exported today: `label`, `panel`, `OUTLINE`, `big_text`, `draw_number`. Bar Fight's HUD
   also needs these drawing helpers, which are no layouts:
   - Boxing's HP-bar look (well, lit and shaded rows, drain trail, low colour);
   - the lit ability pill, for the LV2/LV3/LOW pills and the active special;
   - a lit pip, for the beat dots;
   - an additive glow on the finished frame, for the HUD's glows after the post;
   - the see-through variant of `panel`.
6. **Shatter anywhere.** The kit's `Shatter::new(seed, at, floor, ground, walls)` is exactly what Bar Fight needs: no
   Boxing recording, any ball, every pop.
7. **The rig.** `Rig` expresses both moods: a spot high over the page with the pool's cone, two short side points,
   ambient. Add one helper: the spot's aim following the camera's middle by a share (mood B).

## 4. Every Bar Fight part in this look

| Part | Today | In this look | Shown |
| --- | --- | --- | --- |
| Page | flat cream, ink staves | lit paper: key pool and falloff, ambient, side-colour edges (B); fibre, staves and clefs from `Paper`; bevelled page edge; soft drop shadow on a lacquered desk (A) or a dark room (B); dithered in steps of 5 | a-e |
| Cover (notes, stems, flags) | flat ink | raised glossy ink 9 units tall: lit tops, bevel highlight, shaded walls, short shadows away from the key, AO at the foot | a-c, e |
| Bites | paper with a grey smudge | a chipped hole (noisy edge) in the ink, a singed paper smudge with a dark torn rim; a fresh bite glows as an ember in the shooter's colour for 0.9 s | a-c, e |
| Writes | new ink | the same raised ink, in time order | none in sample |
| Marks | burn blots, cracks, ink rings | the same shapes and seeds as `specials.rs`, printed into the paper before lighting, so they are lit, shadowed and dithered with it | a-c, e |
| Balls | sprite close-ups | Boxing's glass balls with the real models, floating (centre 38 over the paper), spot shadow plus contact shadow | a-e |
| Rests (popped) | ink zigzag | raised-ink zigzag over its bite | a-c, e |
| Aim ring | ink ring with 4 ticks, closing in | the same timing and radius as `balls.rs`, drawn as light: a cream ring, ticks and a glow on the page | a |
| Shots, every family | ink note on a line | a glowing trail in the side's colour with a white-hot core, a head glow and bloom; the head lights the page. Families differ only by path (`shot_pos`) | a, b |
| Specials per form | sights in `specials.rs` | drawn: TwoShots (two trails), the marks of every form. Not drawn, proposed: Beam (wide trail plus core); Wave (a moving light band, an emitter strip); BigRing (light rings going out plus emitters); Crash (a lit marked spot, a drop, sparks); EveryBall (light drops on each ball); Freeze (shard glass tinted ice); Cover (fog in the air hook, then raised ink); LightsOut (the rig dims, never a flash); Shield (a see-through glass dome); Trap (a pulsing lit glyph); Chain, Swarm and Fan (small trails); Giant (a big trail plus a crack mark) | a, b |
| Banner | light plate, ink words | not shown at a-e. Proposed: Boxing ink panel, lit side-colour edge, `ui::label` | none |
| Numbers | Bar Fight's | `draw_number` at `hud.rs`'s place, size, rise and fade | b, c |
| Friendly fire | flag | `draw_number`'s own friendly look | none in sample |
| Pops (not K.O.) | rest plus ring shards | spike: rest and hit flash only. Proposed: the kit's `Shatter` at every pop, smaller and shorter | none |
| Mini-map | flat page, dots, red box | the same place and fade; the page drawn with the same lit pass at 2/15; lit dots; red camera box; Boxing panel frame | b, c |
| Top bar | light plates | see-through Boxing ink panels at `hud.rs`'s boxes. Side-colour edge, name in its colour, total at scale 2. Boxing HP bars, one per ball, with drain trail and low colour; popped bars crossed. The shooter's bar edged red with a glow. Pills: locked dark, ready lit, active lit with a glow | a-c |
| Beat dots | ink rings | ink panel; lit pips, the current one white-hot with a glow, the fifth red | a, b |
| Line-up card | flat sheet | a lit cream sheet with a 16 px soft shadow on the page, a double rule, the worn red BAR FIGHT stamp. Names in the side colours with OUTLINE; numbers cream turning gold on their note; dotted lines. Boxing glass balls with shadows; the note's ball swells 0.3 with a light ring and glow. VS is `big_text`, 35 px, swelling gold | d |
| Winner photo | light plate | a Boxing ink panel at the same box (x 61-299, y 220-376) with a lit side-colour band, the name and WINS! (`big_text` gold with a glow). A stage-lit photo: Boxing glass balls r 18 with floor shadows; the popped one greyed with a rest; a gold ink-edged star with a glow on the top scorer; damages cream, the top scorer's gold | e |
| K.O. | rest, number | Boxing's shatter on the popped ball. A white K.O. glow and a flash emitter lighting the page (0.7-0.8 s). The gold K.O. number in `big_text` at `KO_TOP` with a warm glow | c |

**HUD changes in pixels.** Every box is at `hud.rs`, `minimap.rs` and `cards.rs`'s place and size. Two things grow
past the boxes:
- Panels carry Boxing's 2 px drop shadow (right and down).
- Outlined words grow 1 px all round.

## 5. The three findings that matter most

1. **Light is most of the gap.** Boxing's quality is per-pixel light over relief (pool, falloff, side colours,
   shadows), then glows, bloom, grade, vignette and dither. Bar Fight's page takes all of it, with one caution: white
   paper sits near the bloom threshold. Exposure must keep paper under about 225, or it burns, as mood B did at first.
2. **The cover must be a heightfield.** Raised glossy ink with bevel, gloss, short shadows and AO, bites as chipped
   scorched holes: that is what turns the page from flat clip-art into a Boxing-grade object. The kit's surfaces and
   solids cannot do it today (see 3.4).
3. **Balls must keep Boxing's portrait, and they are small.** Boxing's pitch-58 shading on a straight-down page reads
   right. At whole-page zoom a ball is 11 px, so a thin instrument (TRUMPET) is hard to read. Also, the K.O. close-up
   frames the shooter, not the shatter, so the shatter is only ever seen at z 0.9 or less.

**Mood.** B reads closest to Boxing: a dark room, one bright focus, side colours on the edges, and glows that pop. A
is cleaner and brighter, but flatter.

**For the owner to decide:**
- A or B, or B for the match with A's brightness on the cards.
- Whether page balls may be drawn above their true size at wide zoom (a 14 px minimum), or stand their instrument
  up.
- Whether the K.O. camera should dwell on the shatter before it glides to the shooter.
- Light trails, or today's ink notes, as shots. A small note head at the trail's head could keep the identity.
- Scorched brown bites, or today's grey smudge.
