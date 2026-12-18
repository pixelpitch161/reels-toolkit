# Spike: Bar Fight drawn in Boxing's look (throwaway): what was done and what the real build needs

Stills (1080 x 1920, drawn at 360 x 640 and scaled x3 like Boxing frames), all from the sample
`studio/fights/bar/trumpet_vs_tuba.toml` (seed 1176; TUBA wins, K.O. on turn 13 at 52.87 s):

- `/tmp/look/bar_look_a.png`: (a) the whole field at turn 6's aim (23.5 s; TRUMPET A2's shot just leaving), page cam
  at the whole page (z 0.5).
- `/tmp/look/bar_look_b.png`: (b) turn 6's first hit landing on TUBA B0 (24.43 s, -65), view (520, 220, z 1.0).
- `/tmp/look/bar_look_c.png`: (c) the K.O. (53.4 s): TUBA's OOMPAH pops TRUMPET A1 and it shatters, view
  (185, 280, z 1.8) on the popped ball.
- `/tmp/look/bar_look_sheet.jpg`: a, b, c side by side.
- Other orientation (diamond): `/tmp/look/bar_look_a_diamond.png`, `/tmp/look/bar_look_b_diamond.png`, and both
  small in `/tmp/look/bar_look_alt_diamond.png`.
- The spike's code, for reference only (never merged): `/tmp/look/bar_look_spike.rs.txt`. The worktree
  `/home/claude/wt-picture` is reverted and clean.

**Orientation kept: straight** (the staves run across the screen). It reads better than the diamond. Straight, the
page fills the frame's width in the whole view (balls 11 px), and the staves, clefs and bar lines read as music. As a
diamond, a 720 x 640 page spans 962 units corner to corner: the whole view shrinks to z 0.37 (balls 8 px), the
staves run diagonally and read as hatching, and two thirds of the frame is arena floor. The diamond only looks like
the ring when zoomed in, and the camera spends most of its time wide.

## 1. How it was done (Boxing's own pieces)

The spike was one example binary in the worktree's `bf-cli` (it needs bf-sim, bf-barfight, bf-content and
bf-picture). It used temporary visibility edits: `pub(super) fn` changed to `pub fn` in `bf-picture/src/ring/*.rs`,
plus `ring::bayer` and `page::shot_pos`, and nothing else. Each frame takes 0.1 to 0.2 s at 360 x 640.

**Where Boxing's state came from.** Boxing's renderer is a `PictureCtx` built from a boxing `Recording`. To get one,
the sample's fight file was turned into a boxing file: the `game` line and `[bar_fight]` were removed, and
`picture.venue = "main_event"` and `venue_mood = "purple"` were added. Seeds were then simulated until one (seed 82)
had the same loser as the Bar Fight (TRUMPET), so the shatter shows the right fighter. The result is
`bf_content::build_picture`, which gives the venue, the two models and looks wearing their designs (`designs = [1,
1]`), the sprite cache, the colours, the lights and the shards. The Bar Fight match comes from
`bf_barfight::run(&Setup::from_fight_file(..), true)`, and the follow cam and `picture_time` come from
`build_bar_picture`.

**World mapping.**
- Scale: `S = R_BALL / BALL_R = 0.6 / 22 = 0.02727` world units per page unit, so a Bar Fight ball is exactly
  Boxing's ball. The page is 19.64 x 17.45 world units, centred on the origin, on the plane y = 0.
- Straight orientation: `X = (x - 360) S`, `Z = (y - 320) S`. The page's top is far from the camera and side A is on
  the left.
- Diamond orientation: with `u = (x - 360) S` and `v = (y - 320) S`, `X = (u + v)/√2` and `Z = (v - u)/√2`. Side A
  is on the left and side B on the right, as the ring's corners are.

**The venue.** Boxing's venue is too small for the page. Its LED boards stand at r 5.55 and the stands begin at 6.2,
but the page's corners reach r 13.1. The venue was therefore drawn scaled by `KV = 2.45` about the ring's middle and
lowered so that its floor (`FLOOR_Y = -1.15`) is the page's plane (a lift of 2.8175):

- It is drawn through `cam_v`, which is the world camera with its position and target mapped by
  `p_v = (p_w - [0, 2.8175, 0]) / KV` and its near plane divided by KV. That gives the same picture as a venue made
  2.45 times larger.
- Afterwards the depth buffer is multiplied by KV, so the venue, page, cover and balls share one depth in world units.
- The pieces used, with `cam_v`: `PictureCtx::floor` (the arena floor) and `PictureCtx::arena` (stands, crowd in the
  fighters' colours, LED boards with the names), then `venue_glows`, `venue_air` and `venue_front`.
- The venue's lights (`lights_base`) were moved the same way to light the page: points ×KV with their radii ×KV, and
  the spot at `SPOT × KV` (its cone reaches about r 13 at the floor, which covers the page).

**The camera.**
- `Cam::new(target = the page point (cx, cy) at y 0.3, dist = 27.5 / z, yaw 0, pitch 58, fov 36, sy 288)`. These are
  Boxing's `camera_keys` values (pitch 57.7 to 58.4, fov 36, sy 288, dist 26.7 to 27.6).
- z is the page cam's zoom. z 1 is Boxing's own framing: the ball is 22 px, and Boxing's is about 21.5 px. z 0.5
  (dist 55) fits the page's width. The K.O.'s z 1.8 (dist 15.3) shows the ball at 40 px.
- Still (a) uses the follow cam as it is. For (b) and (c) the view was set by hand (see finding 2).

**The balls.**
- They are drawn with `PictureCtx::draw_ball`, using a `BallState` cloned from `fighter(k, t_fight + 6)` with these
  changes: `p = scene::to_ring(X, Z)`, `lift = HB - R_BALL` where `HB = 0.98` (the ball's middle floats 0.98 above
  the floor, 0.38 clear of it), scale 1, no sink or squash, and glow 0.55 on the shooter.
- `draw_ball` writes without a depth test. The spike saved the picture before each ball and put back every pixel
  where the old surface was nearer.
- The HP number is the code from Boxing's `draw_ui` (an ink box and `ui::label`), under the ball's middle. When the
  ball is under 15 px it goes below the ball instead.

**The floor (the page).** A per-pixel ray cast to y = 0 inside the page:

- Lighting: Boxing's canvas formula. That is ambient × 0.75, plus the spot's cone (cos 27° to 19°) × lambert ×
  `(1 - 0.85 shadow)` × 0.86, plus the two corner point lights in the fighters' colours
  (`y / d / (1 + (d / r)²) × 0.8`).
- Material: a dark violet albedo `[38, 32, 54]` in 40-unit planks, a specular highlight of the spot (power 60), and
  the balls mirrored faintly (0.14) for polish.
- Staves: an emission field built once from Bar Fight's own `paper.rs` geometry: `STAFF_TOPS`, `LINE_GAP`, bar lines
  every 180, and the `CLEF` stroke smoothed as `paper.rs` smooths it. It is sampled at 2 per unit, with a core and a
  halo (3 box blurs). The lines are lavender `[176, 160, 255]` and the halo `[120, 96, 255]`, and the page's edge is
  a glowing line.
- The result is dithered in steps of 5 with `bayer`, as Boxing's canvas is.

**The cover.**
- `CoverGrid::from_pieces(&m.cover)` is replayed with every bite (`bite`) and write (`write`) up to the picture time,
  then sampled as a 360 x 320 cell mask.
- The mask is extruded to `COVER_H = 0.45` world (16.5 page units) as a heightfield. Each pixel's ray tests the top
  plane (solid there means the top face). Otherwise it steps down to the floor in 0.8-unit steps, and the first solid
  cell is a wall, whose normal comes from the gradient of a blurred mask.
- Shading is `lighting::shade` with the world lights (rim 0.35, step 5). Walls darken toward the floor (0.55 to 1).
  The albedo is ivory `[178, 170, 156]`.
- Bites char the cover within `r + 8` of each bite, and a fresh bite glows in the shooter's colour for 0.9 s.
- A screen-space pass draws an ink outline (0.75 ink) where cover meets floor, as on Boxing's balls, and a bevel
  highlight where a top meets a wall.

**The shadows.**
- Each ball casts the spot's shadow: its middle is projected from the spot onto the floor as a soft disc from 0.7 r
  to 1.2 r, which takes away 85% of the spot's light, as on Boxing's canvas. Each ball also has a soft contact shadow
  under it (ambient × 0.5 within 1.9 R), because it floats.
- The cover casts the spot's shadow by marching 4 steps toward the spot through its height, and darkens the floor
  round its foot (ambient occlusion: a blurred cover mask × 0.6).

**The shot.**
- The head comes from `page::shot_pos`, and the way is the trace's path up to the head. It is drawn in world space at
  the balls' height and projected.
- The trail is additive capsules over its last 180 units: a halo in the shooter's colour (radius 1.9 r) and a
  white-hot core (0.6 r), thickening toward the head. A white disc marks the head.
- `raster::Glow` sprites go along the trail and at the head. The trail fades over 0.5 s after the head stops.
- Boxing's bloom (225, 0.22) turns it into the glowing beam.

**Hits.**
- Each hit has a flash glow (0.9 world units, fading over 0.2 s), a white core, and 9 spark streaks in the shooter's
  colour.
- The damage number is `bold::hits::draw_number` in the hitter's colour, above the hit ball.

**The K.O.**
- Boxing's shatter: `PictureCtx::draw_shards` drawn through the camera moved by the difference between Boxing's K.O.
  point and the Bar Fight ball, at Boxing time `t_hs + (pt - t_ko)`.
- Boxing's white K.O. glow, and "K.O.!" in `ring::hud::big_text` in Boxing's K.O. gold `[255, 214, 96]`.

**After the drawing, in Boxing's order:**
1. The lens: `lens::coc_map` and `lens::dof` focused on the camera's target, with the sharp zone widened when zoomed
   out.
2. The glows: the corner lights, the shooter, the hits, and the venue's (`raster::apply_glows`).
3. The spot's beam (the frame's beam code, with the venue camera).
4. `venue_air`.
5. Clip, then `post::bloom(225, 0.22)`, then `post::grade(0.18, 1.18)`, then the venue's tint.
6. `post::vignette(0.45, 0.55, 0.5, 0.47)` × `post::top_scrim(0.45, 100, 90)`, then `venue_front`.

**The HUD.**
- `ui::fight_hud` with `Fighter { hp: side total, hp_max: 1000 }` and `AbilityRow`s from `bf_barfight::kit` (LV2 /
  LV3 / LOW names; unlocked from `Match::unlocks`; lit during that special's turn).
- Each bar was then drawn over as one segment per ball, sized by its `hp0` share, each filled by its own ball's HP
  from the bar's outer end, with light dividers.

## 2. What was hard

1. **The scale.** At Boxing's ball size the page is 2.7 times the ring and does not fit inside the venue, which is
   hard-coded in `scene.rs` (`BARRIER_R`, `STAND_R0`, `ROW_W`, ...) and its draw lists. The divided-camera trick
   works, but everything in the venue grows 2.45 times against the balls. In the whole view the crowd looks like
   Boxing's. In close views the LED letters are huge and only the far stands show.
2. **Zoom against ball size.** The follow cam sits at z 0.5 to 0.85 nearly all the time. It reaches 1.0 only in two
   specials, and 1.8 after the K.O. on the K.O.'s shooter, a second after the pop. In 3D that shows the balls at
   11 to 19 px against Boxing's 21.5, so the instruments get small. For (b) the zoom was set to 1.0 by hand, and for
   (c) to 1.8 on the popped ball.
3. **Everything in the ring renderer is keyed to a boxing recording.** `PictureCtx` needs a `Recording`, `Show`,
   looks and events. `draw_ball` needs a `BallState`. The shatter is tied to `p_ko`, `t_ko` and `t_hs`. The lights
   and crowd run on the show's clock. A fake boxing fight had to be simulated just to get a context, and the shatter
   had to be moved with a camera shift.
4. **Depth.** The ring is drawn in painter's order plus per-pixel passes. `draw_ball` has no depth test, and the
   scaled venue writes depths in its own units, so they had to be unified by hand.
5. **The cover with its bites as solids.** A polygon outline of a bitten piece is messy. The heightfield ray-march of
   the engine's own cell grid was simple and exact, and the bites came for free. Calling `shade` per pixel allocates;
   it is fine for a still but should be tabled in the real build.
6. **The HUD.** `fight_hud` is one 100-HP bar per fighter. The split bars here were drawn over it. Boxing's ability
   rows read the roster's boxing abilities; Bar Fight's names come from its own kit.

## 3. What the shared module must expose for Bar Fight

- **Camera:** `Cam` and `Key`/`interp_keys` (already public), plus a documented follow-cam adapter: page view
  `(cx, cy, z)` to `Cam(target = page point, dist = 27.5 / z, pitch 58, fov 36, sy 288)`.
- **Venue without a recording:** floor, stands, crowd, LED boards (with the names), venue lights, glows, air, front,
  palette, beam and tint, driven by time, beat, the two colours and names. It must take a scale (or radii) so a
  bigger field fits, and optional crowd-reaction events (hit, pop, K.O., win) instead of reading boxing events.
- **A floor pass with a per-game floor painter:** the module casts the rays, lights (spot cone, corner lights, the
  shadow term, ambient occlusion) and dithers. The game's painter gives albedo and emission per floor point (Bar
  Fight: planks, staves, clefs, marks, page edge). It also takes a list of shadow casters (spheres at a height) and
  optional heightfield casters.
- **Solid props:** a heightfield prop (a cell mask, a height, and albedo, char and ember per cell) drawn with depth,
  shading, ink outline and bevel. Or, at least, depth-tested `Frame::poly` prisms that use Boxing's `shade`.
- **Glass ball:** `draw_ball(world point, fighter, glow, scale, squash)` with a depth test, returning its screen
  centre and radius, plus the HP number drawing and the ball's shadow descriptor. The look hooks (tint, glass,
  sprite) stay.
- **Effects:**
  - Glow sprites.
  - Additive world-space trails and beams (capsules).
  - The hit flash and sparks.
  - `bold::hits::draw_number`, which supports friendly fire.
  - The shatter at any point and time (`shards::shards` and `draw_shards` with the origin and clock as arguments).
  - Camera shake.
  - The fighters' own projectiles and impacts, if the looks can draw them without a `BallState` from a run.
- **Post:** dof focused on a world point, bloom, grade, tint, vignette and scrim (all public already); `apply_glows`.
- **UI:**
  - `fight_hud` with a segmented-bar option (segments by share, each with its own fill and empty, cracked when popped)
    and `hp_max` 1000.
  - Ability rows from any list.
  - The N4 side banners (`bold_banners`) and the caption styles for K.O. and wins, as functions of plain inputs.
- **Title:** `TitleCard` and panels taking N balls a side.

## 4. Every part of Bar Fight's picture, rebuilt in this look

| Part | Suggested approach (Boxing pieces first) |
|---|---|
| Floor | The floor painter above: dark polished planks with glowing staves, bar lines and clefs from `paper.rs`'s geometry, and the page's edge as a light line, lit by the module's spot and corner lights. Per arena (the owner's every-arena rule), take the floor tone and glow colour from the venue palette, not the violet here. |
| Cover and bites | Replay `CoverGrid` at picture time and draw it as a heightfield prop (ivory tops, shaded walls, ink outline). A bite is a hole with a charred rim and a brief ember in the shooter's colour; this replaces the grey smudge. A write grows out of the floor over a beat. A hole opened on purpose keeps a faint ring in its side's colour. |
| Marks | Floor decals in the painter, faded the way Boxing's `fx::marks` (MK) fades its marks: a scorch ring for a big ring, cracks for a crash, frost for a freeze. In venues use `floor_paint` and `venue_floor`. |
| Balls | Boxing's glass balls (`draw_ball`: the look's glass, roster-view sprite, rim, ink edge, highlight) floating at about 1.0 with a spot shadow and a contact shadow, plus a slow per-ball bob to sell no gravity. The aim ring becomes a glowing floor ring in the shooter's colour round the target. States use Boxing's looks where they exist: a dome becomes a glass dome, frozen becomes an ice tint on the glass. |
| Shots | World-space trails at ball height along the `Trace` paths (`shot_pos` for the head) with bloom, as in (b). Map each `ShotLook` glyph and trail to that fighter's Boxing projectile or effect (the looks' `items_free` / `over_ring` drawing) where one exists, so a TRUMPET shot looks like TRUMPET's Boxing attack. |
| Specials | Per form, with Boxing's effects: BigRing becomes a floor shockwave (`canvas_wave`, `floor_fx`); Shield becomes a glass dome; EveryBall and Swarm become several trails at once; Crash becomes a slam with shake and floor cracks; Chain becomes hops between balls. The special's name goes on an N4 side banner from its side (`bold_banners`), and its HUD row glows (the AbilityRow glow and sweep). |
| Damage numbers | `bold::hits::draw_number` in the hitter's colour, rising above the hit ball, sized by `number_size`. Big hits use the bold HitSize steps. |
| Friendly fire | `draw_number` with `friendly = true`, the hit ball's rim flashing in the shooter's colour, and a short bold caption. |
| Pops | Boxing's K.O. shatter (`shards::shards` and `draw_shards`) at the popped ball with its look's shards, timed from the pop. Add a flash glow, a small shake, and the ball's HUD segment emptying with a crack (`bold_hits_hud`). |
| Mini-map | Restyle as a Boxing UI panel (`ui::panel`, ink backing): the page as a dark rectangle with glowing staves, balls as coloured dots, and the camera box. With 3D wide shots it may only be needed while zoomed past 1.0. |
| HUD with beat dots | Boxing's bottom HUD (`fight_hud`): names, VS, segmented HP bars (one segment per ball), the LV2 / LV3 / LOW rows from Bar Fight's kit with unlock sweep and use glow. The two-bar turn's beat dots become a row of pips under the VS, or a thin beat strip on the HUD's top edge. Bar Fight's top bar goes (Boxing has none); check the safe zone. |
| Line-up card | Boxing's VS title card (`title::TitleCard`, panels, `title::panels::draw_big_ball`), with each panel holding its three balls. Each ball lights as its opening note sounds. Use the bold card's drop (`Landing`) so the balls fall into their spots on the field. |
| Winner card | Boxing's win: "X WINS!" captions (`cap_wins` style), the gold win frame on the HUD (`Fighter::win`), the spot following the winner (`spot_aim`), the Main Event's flashbulbs and confetti, then the glide back to the whole page for the loop. |
| K.O. | The last pop with the shatter, the hit stop (`picture_time` already holds), the white K.O. glow, the gold "K.O.!" (Boxing's K.O. caption), the push in to z 1.8, and the venue's K.O. reactions (LED text, flashes). This is (c). |

## 5. The three findings that matter most

1. **Scale.** At Boxing's ball size (0.6 world = 22 page units) the page is 19.6 x 17.5 world units and does not fit
   in Boxing's arena. The shared venue must take a scale or radii (the spike used ×2.45 through a divided camera, with
   depths multiplied back). It must not keep `scene.rs`'s constants.
2. **Camera.** With z = 1 as Boxing's camera (dist = 27.5 / z, pitch 58, fov 36, sy 288), the balls reach Boxing's
   size only at z ≥ 1. The page follow cam mostly sits at 0.5 to 0.85 (11 to 19 px balls, small instruments). The
   follow cam needs retuning for 3D: punch in to about 1.0 to 1.2 on landings, and keep the whole page for the aims
   and specials. (b) and (c) here were framed by hand.
3. **No recording.** The module must work without a boxing `Recording`. The spike had to simulate a fake boxing fight
   just to get a `PictureCtx`, and to move the shatter with a camera shift. Bar Fight needs these from plain inputs:
   - a glass ball at a world point, with a depth test;
   - a shatter at any point and time;
   - the venue and lights from time, beat, colours and names;
   - a floor pass with a painter hook and shadow casters;
   - a heightfield prop for the cover;
   - a segmented-bar option in `fight_hud`.
