# Bar Fight in Boxing's look: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans
> to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bar Fight is redrawn with Boxing's own renderer: the venue and crowd, Boxing's glass balls with the instrument
models, Boxing's lighting, effects, post and HUD style. The game stays the same: shots across a page of music, with
note cover that bites.

**Why (the owner, 2026-12-18 14:25Z, verbatim):** "The visuals for both modes are nowhere near the standard I was
expecting. They should both use the same art style, visual quality, and instrument models as the Boxing mode." This
replaces design section 5.2's "One look: paper and ink". Everything else in the design stands.

**Architecture:** the Stage Dive thread extracts one shared module in `bf-picture` from Boxing's ring renderer. It
covers the camera, the venue (stands, crowd, LED boards) at any scale, a floor pass with a per-game painter and
shadow casters, glass balls at world points with a depth test, the shatter at any point and time, and the post
chain. Boxing's frames stay byte-identical. Bar Fight's `page/` scene keeps its timeline (`cam_plan`,
`picture_time`, `shot_pos`, turns, cover replay) and draws through that module. Bar Fight's own parts are built on
top: the page floor painter, the cover heightfield, shots, specials, the HUD, the cards and the mini-map.

**Tech stack:** Rust 1.99.1, `bf-picture` (no new dependencies), `bf_core::dmath` for every transcendental.

**Spec:** `docs/studio/2026-12-17-bar-fight-design.md` (sections 6 and 9; section 5.2's look is replaced as above),
and the look spike `docs/studio/bar-fight/look-spike.md`. The spike drew the sample in this look with Boxing's code;
its section 1 has the numbers and section 4 the approach for every part. The spike's stills were sent to the owner
with a decision card.

## Global constraints

- Determinism: same fight file and seed give the same frames, bit for bit. Transcendentals go only through
  `bf_core::dmath`. Results never depend on `HashMap` order.
- Boxing unchanged: every Boxing frame, frame hash, golden and snapshot stays byte-identical. Boxing's renderer
  changes only through the shared module, which Stage Dive owns.
- Same look as Boxing:
  - The venue comes from the fight file's `picture.venue` and `venue_mood` (Main Event when none), lit and graded
    as Boxing's.
  - Balls are Boxing's glass balls with the fighter's model and design, at Boxing's on-screen size (22 px at zoom 1).
  - Effects glow and bloom as Boxing's.
  - Words use Boxing's fonts and styles.
- Every arena (the owner's standing rule, 2026-12-10): Bar Fight must render and read in every venue and mood that
  exists, and in any added later. The floor's tones come from the venue's palette.
- World mapping, from the spike:
  - straight orientation (the staves run across the screen);
  - `S = 0.6 / 22` world units per page unit;
  - `X = (x - 360) S`, `Z = (y - 320) S`;
  - the floor is the plane `y = 0`;
  - balls float with their middle 0.98 above the floor.
- Camera from the spike: `Cam(target = page point at y 0.3, dist = 27.5 / z, yaw 0, pitch 58, fov 36, sy 288)`.
  The design's camera rules all stand:
  - moves start on the beat grid;
  - no zoom with the beat;
  - zoom between the whole page and 1.4, with the K.O. close-up at 1.8;
  - the hit stop holds the picture for a sixteenth note on each turn's first hit.
- Video as today:
  - 61 s, drawn at 360x640 and scaled x3, at 30 or 60 fps, looping;
  - the safe zone (`bf_picture::config::SAFE`);
  - render checks never stop a render;
  - Boxing's flash guard must pass with no whole-screen flashes.
- Speed: a Bar Fight frame costs at most 1.5 times a Boxing frame at the same size (measure in release).
- Gates per task:
  - `cargo fmt --check`;
  - `cargo clippy -p <changed crates> --all-targets -- -D warnings`;
  - the changed crates' tests in release in the cloud;
  - UI tests (non-snapshot) in the cloud with lavapipe; snapshots on the PC.
- Never edit `projects/`, `reelkit/` or `series/`. Commit by path. The scratch examples `shots8_audio.rs` and
  `pw1_audio.rs` are not for the repo.

## Review focus

1. **Every venue and mood:** the floor, cover and balls read in each. Test `every_venue_draws_a_bar_fight`: one
   frame per venue and mood, with no panic, the page lit (mean floor luma within a band), and balls visible.
2. **The camera at its ends:** the whole page at 0.5, a landing at 1.0 to 1.2, and the K.O. at 1.8 never put a ball,
   number or HUD row outside the safe zone. Test `views_keep_the_action_safe` over the sample's frames.
3. **Cover at 0 and 1** (2 pieces, and 17 pieces with big notes): the heightfield reads as notes and nothing hides a
   ball from the camera. Test `cover_never_hides_a_framed_ball`.
4. **Team size 1 and 4:** the HUD's segmented bars and the line-up card hold 1 to 4 balls a side. Tests
   `hud_segments_per_ball`, `lineup_holds_one_to_four`.
5. **Boxing byte-identity:** Boxing's frame hashes and goldens are untouched. The existing tests stay, plus
   `boxing_frames_unchanged` in the integration task.

---

### Task L1: the 3D follow cam

**Files:** modify `studio/crates/bf-picture/src/page/camera.rs`, `page/mod.rs`; tests in `page/tests.rs`.

**Interfaces:**
- Consumes: today's `cam_plan(m) -> Vec<CamKey>`, `cam_at`, `picture_time`; `crate::camera::Cam`.
- Produces: `page::camera::world(view: (f64, f64, f64)) -> Cam` (the spike's mapping), `page::camera::to_world(x, y)
  -> V3` and `page::camera::project(cam: &Cam, p: V3) -> Option<(f64, f64, f64)>` (screen x, y and depth). Every
  later task places things with these.

- [ ] Write failing tests:
  - `landings_push_in`: every turn's first landing is framed at zoom 1.0 to 1.2;
  - `aims_show_shooter_and_target`: both are inside the frame at the aim's key, in 3D projection;
  - `ko_closes_up_at_1_8`;
  - `whole_page_fits`: at 0.5, all four page corners are inside the frame.
  - The existing camera tests (beat-grid starts, no bounce, the hit stop) stay.
- [ ] Retune `cam_plan`'s zooms for 3D: aim at the whole page or the shooter-and-target view; punch in on the hit at
  1.0 to 1.2; stay on the hit (CR1); specials filmed by shape (CS4); K.O. at 1.8 on the winner (CK3). Add
  `world`, `to_world` and `project`. The 2D `to_screen` stays only where a test still needs it.
- [ ] Gates, then commit: "Bar Fight: the follow cam in 3D".

### Task L2: the page floor and its marks

**Files:** create `page/floor.rs`; modify `page/paper.rs` (keep its geometry and drop its printing); tests in
`page/tests.rs`.

**Interfaces:**
- Consumes: the shared module's floor pass and its painter hook (named in the dispatch), `paper.rs`'s staff geometry
  (`STAFF_TOPS`, `LINE_GAP`, bar lines, `CLEF`), and the venue palette.
- Produces: `page::floor::Painter` (albedo and emission per floor point: dark polished planks, glowing staves, bar
  lines, clefs, and the page edge as a light line, in the venue palette's tones). Marks are floor decals that fade as
  Boxing's `fx::marks` do: a scorch ring for a big ring, cracks for a crash, frost for a freeze. The rest symbol (PO2)
  stays where a ball popped, as a glowing floor glyph.

- [ ] Failing tests:
  - `staves_glow_in_every_venue`;
  - `marks_stay_to_the_end`;
  - `rest_marks_a_pop`;
  - the floor painter is a pure function of the point and time.
- [ ] Implement, then render stills of (a) and (b) from the spike's times in two venues, and look at them.
- [ ] Gates, then commit: "Bar Fight: the page as a lit stage floor".

### Task L3: the cover as solid notes

**Files:** create `page/cover.rs`; modify `page/shots.rs` (the holes now come from here); tests.

**Interfaces:**
- Consumes: `bf_barfight::cover::CoverGrid` replayed to the picture time (bites and writes), the module's depth
  buffer and `lighting::shade`.
- Produces: `page::cover::draw(..)`, which draws the cover as a heightfield prop.
  - Height: `COVER_H = 0.45` world units.
  - Shape: note heads and big notes keep their shapes, with stems and flags crisp.
  - Material: they must read as music notes, never as stones. Glossy black lacquer with a bright rim and specular
    highlights, or ivory with an ink outline, whichever reads better in every venue (show both in the stills).
  - Bites: a bite is a hole with a charred rim and a brief ember in the shooter's colour. A write grows out of the
    floor over a beat.
  - Shadows: the cover casts the spot's shadow on the floor.
  - Shading is tabled per cell, not computed per pixel per frame.

- [ ] Failing tests:
  - `bites_cut_holes_that_stay`;
  - `writes_grow_in_a_beat`;
  - `cover_never_hides_a_framed_ball`;
  - `cover_reads_as_notes` (the head's top face is the darkest or the brightest thing in its cell, with a
    highlight).
- [ ] Implement. Make stills at cover 0, 0.5 and 1, with the big-notes mix at 0 and 1. Look at them.
- [ ] Gates, then commit: "Bar Fight: the cover as solid notes".

### Task L4: the balls

**Files:** modify `page/balls.rs`, `page/mod.rs` (`BarArt` carries what the module's glass ball needs, in place of
`BallSprites`), and `studio/crates/bf-content/src/bar_picture.rs`; tests.

**Interfaces:**
- Consumes: the module's glass ball at a world point (depth-tested; returns its screen centre and radius, and casts
  its shadow); the fighter's look and design as Boxing's `build_picture` makes them.
- Produces: balls drawn at `to_world(ball.x, ball.y)` lifted 0.98, with:
  - the spot shadow and a contact shadow;
  - the HP number on the ball, in Boxing's style;
  - the shooter's glow;
  - the aim ring as a glowing floor ring round the target in the shooter's colour;
  - the shield as a glass dome;
  - the frozen state as an ice tint on the glass.

- [ ] Failing tests:
  - `balls_are_boxing_size_at_zoom_1` (radius 11 px);
  - `every_ball_shows_its_hp`;
  - `shield_and_frozen_show`;
  - `balls_wear_their_designs` (designs from `picture.designs`, as today).
- [ ] Implement, then gates, then commit: "Bar Fight: Boxing's glass balls".

### Task L5: shots, hits and numbers

**Files:** modify `page/shots.rs`, `page/looks.rs`, `page/hud.rs` (numbers); tests.

**Interfaces:**
- Consumes: `shot_pos`, the traces, `ShotLook`; the module's glow sprites, bloom and camera shake;
  `bold::hits::draw_number`.
- Produces:
  - Shots fly as world-space trails at ball height along their paths, with a halo in the shooter's colour, a
    white-hot core and the fighter's glyph as a glowing sprite at the head, all bloomed.
  - A hit gives a flash glow, sparks and a small shake on big hits.
  - Damage numbers rise above the hit ball through `draw_number` in the hitter's colour, sized by the Damage numbers
    slider. Friendly fire is red (CO2).
  - The hit stop holds as today.

- [ ] Failing tests:
  - `shots_glow_along_their_path`;
  - `hits_spark_on_the_beat` (the flash on the hit's frame);
  - `friendly_numbers_are_red`;
  - `numbers_stay_safe`.
- [ ] Implement, then make stills of three different fighters' shots, then gates, then commit: "Bar Fight: shots
  that glow".

### Task L6: specials

**Files:** modify `page/specials.rs`; tests.

**Interfaces:**
- Consumes: `Form`, `Landing`, the special turns; the module's floor wave, glows, shake and N4 side banners
  (`bold_banners`, or the module's name for it).
- Produces, per form:
  - BigRing: a floor shockwave.
  - Shield: a glass dome.
  - EveryBall and Swarm: several trails at once.
  - Crash: a slam with a shake and floor cracks (a mark).
  - Chain: hops between balls.
  - Beams, fans and waves: glowing sweeps.
  - Every special's name appears on an N4 side banner from its side, and its HUD row glows.

- [ ] Failing tests:
  - `every_form_draws` (one frame per form in the kits);
  - `special_names_on_banners`;
  - `no_whole_screen_flash` (the flash guard passes over the sample's specials).
- [ ] Implement, then make stills of five forms, then gates, then commit: "Bar Fight: specials in Boxing's effects".

### Task L7: pops and the K.O.

**Files:** modify `page/balls.rs`, `page/hud.rs`, `page/mod.rs`; tests.

**Interfaces:**
- Consumes: the module's shatter at any point and time, the K.O. glow and Boxing's K.O. caption style.
- Produces:
  - A pop: the shatter at the popped ball, its look's shards, a flash glow, a small shake, and the ball's HUD segment
    emptying with a crack.
  - The K.O.: the shatter, the white K.O. glow, the big gold K.O. number (KO1), the bars breaking, and the push in to
    1.8 on the winner.

- [ ] Failing tests:
  - `pops_shatter_at_the_ball`;
  - `ko_number_is_gold_and_safe`;
  - `bars_break_on_the_ko`.
- [ ] Implement, then gates, then commit: "Bar Fight: pops and the K.O. with Boxing's shatter".

### Task L8: the HUD and the mini-map

**Files:** modify `studio/crates/bf-picture/src/ui/hud.rs` (a segmented-bar option; Boxing's call stays
byte-identical), `page/hud.rs` and `page/minimap.rs`; tests.

**Interfaces:**
- Consumes: Boxing's `ui::fight_hud`, its ability rows and `ui::panel`; `bf_barfight::kit` for the names.
- Produces Boxing's bottom HUD for Bar Fight. It carries TB2 and TU1:
  - each side's bar split into one segment per ball, sized by its starting HP share;
  - each side's total;
  - the shooter's segment edged red;
  - the LV2 / LV3 / LOW rows from the kit, with the unlock sweep and the use glow;
  - the beat dots as eight pips under the VS, the fifth red.
- The mini-map becomes a Boxing UI panel (dark page, glowing staves, coloured ball dots, the camera box). It is shown
  only while zoomed in past the whole page, and the R48 and R53 rules keep their meaning at the 3D zooms.
- The top bar goes.

- [ ] Failing tests:
  - `hud_segments_per_ball` (1 to 4 a side);
  - `shooter_segment_edged_red`;
  - `beat_pips_count_the_turn`;
  - `boxing_hud_unchanged` (the byte hash of a Boxing frame's HUD);
  - `map_only_when_zoomed_in`.
- [ ] Implement, then gates, then commit: "Bar Fight: Boxing's HUD with a bar per ball".

### Task L9: the line-up and winner cards

**Files:** modify `page/cards.rs`; use `title::{TitleCard, panels}`; tests.

**Interfaces:**
- Consumes: Boxing's VS title card and fighter panels (`title::panels::draw_big_ball`, `Landing`).
- Produces:
  - The line-up card (VS2): both teams on Boxing's VS card, with each panel holding its 1 to 4 balls. It shows the
    turn order 1, 2, 3 and on, the BAR FIGHT stamp and VS. Each ball lights as its opening note sounds, and the
    balls drop to their places on the field. It stays the cover frame.
  - The winner card (WN2): a team photo in Boxing's style, with each ball's damage, a star on the top scorer and the
    "X WINS!" caption. Main Event's confetti and flashbulbs are added where the venue has them. Then the glide back
    to the line-up so the loop meets.

- [ ] Failing tests:
  - `lineup_holds_one_to_four`;
  - `lineup_is_the_cover`;
  - `winner_card_names_top_scorer`;
  - `loop_meets` (the last frame and the first frame match outside the card).
- [ ] Implement, then gates, then commit: "Bar Fight: Boxing's VS and winner cards".

### Task L10: wiring, the desk, every venue, speed, the video

**Files:** `studio/crates/bf-content/src/bar_picture.rs`, `page/preview.rs`, `bf-export` (checks still pass),
`bf-app` (the desk shows the Arena row for Bar Fight again; the page preview and the Match-up line-up card use the
new look); tests.

**Interfaces:** `build_bar_picture` and `empty_page` keep their signatures. The fight file's `picture.venue` and
`venue_mood` now apply to Bar Fight.

- [ ] Failing tests:
  - `every_venue_draws_a_bar_fight`;
  - `views_keep_the_action_safe`;
  - `boxing_frames_unchanged`;
  - `bar_frame_cost` (at most 1.5 times a Boxing frame in release, as an ignored bench);
  - the app's `bar_preview_uses_the_venue`.
- [ ] Render the whole 61 s sample. Every render check must pass. Look at a contact sheet and send it to the owner.
- [ ] Gates. The commit's PC-Tests lines are bf-picture, bf-content, bf-export, bf-app lib and UI. Commit and push.
