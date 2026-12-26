# The new Main Event, "The entrance": implementation plan

**Goal:** `picture.venue = "main_event"` draws ME5 from card to loop, in six moods, for every pair of fighters.

**Architecture:** a new module `bf-picture/src/ring/entrance/` owns the hall. `Entrance` holds every still layer, painted once in
`Picture::new` from the fighters' card patterns, and is shared by all threads; per frame it draws only what moves. `frame.rs` asks it
at a few fixed points; every other arena takes the path it takes today.

**Spec:** `docs/studio/2026-12-23-main-event-entrance-design.md`. **Reference code:** the lab's
`/mnt/project-files/ballfight-studio/boxing-look/round2/work/out/ME5/` (judged by eye, not to the pixel).

**Execution:** native, in one session (the tasks share one set of tools and one look), then one fresh review of the branch.

## Global constraints

- Deterministic: `bf_core::dmath` only (no `.powi`, no std maths), every value a function of time and seed; no clock, no hash maps in drawing order.
- Moves on the 1/30 s look clock at 60 fps where the lab counts frames (`t * 30`).
- Text inside x 14-346, y 96-500 (x < 300 below y 290). Damage numbers at y >= 165 in the Main Event.
- Original arena and the other eleven venues byte-identical.
- No BALLFIGHT/BF, no white flash, no result before the K.O., no zoom on the beat.
- Frame time at most about 1.3x today's 89 ms (one thread, `bf bench fights/hf/fight.toml --only frame --every 60`).
- No files under projects/, reelkit/, series/.

## Files (all under `studio/crates/bf-picture/src/ring/entrance/`)

| File | Holds |
| --- | --- |
| `px.rs` | `Art` (rgba bytes), ordered dither `bayer8`, `tone(v, ramp, d, x, y)`, `glow`, `bulb`, `star`, `dots`, `poly`, `outline`, smoke noise |
| `letters.rs` | the tall 12-pixel letters, `slab` letters, 5 x 7 text on `Art` |
| `cloth.rs` | `Cloth` (a card pattern as 0..1), banners, flags, pennants, plain-pattern trim with the sewn instrument |
| `mood.rs` | `Look` table: one row per mood |
| `gates.rs`, `styles.rs` | the entrance of each mood (Light, Forge, Ice, Deco, Curtain, Gala) and its big mouth on the card |
| `people.rs`, `people.png` | the crowd: a baked atlas (material, tone, edge direction per pixel) in six outfits, coloured by team, light and mood |
| `hall.rs` | bowl, ground, ring cloth, canvas print, posts, boards, lights, banners, smoke, lamps: `back`, `air` |
| `show.rs` | fountains, falling paper, weather, the standing letters, the move's cloth, the great cloth |
| `signs.rs` | the health signs: returns `ui::Hud` |
| `walk.rs` | the card halves, the walk in, the way back |
| `mod.rs` | `Entrance::new`, `power`, the hooks `frame.rs` calls |

`people.png` is baked by `tools/entrance_people.py` from the lab's `people.py` (both copied to `tools/entrance_people/`).

## Tasks

### 1. Tools, cloth and letters
- [ ] `px.rs`, `letters.rs`, `cloth.rs` with unit tests: `tone` returns only ramp colours and is constant for a constant that sits on a step;
  `tall_w("HORN")` equals the drawn width; every character of every roster name (as `names::drawn`) has a tall letter;
  `Cloth::new` gives values in 0..1 and a spread of at least 0.3 between its 10th and 90th percentile for a striped panel.
- [ ] Commit.

### 2. The people atlas
- [ ] `tools/entrance_people/bake.py` writes `people.png`: rows of figures for outfits modern, street, future, formal, hats30, winter; views front, back,
  side; the radii the hall uses; poses idle, arms, one, clap, point, phone, wave, sign.
- [ ] `people.rs`: `People::load(outfit)`, `Person { x, y, r, seed, view, team, light }`, `crowd(img, &[Seat], t, beat, energy, mods)`. Test: every
  variant of every outfit decodes, stays inside its cell and has at least one team-coloured material in half of the variants.
- [ ] Commit.

### 3. The hall, Purple, in the frame
- [ ] `mood.rs` (all six rows), `gates.rs` (Light), `hall.rs`, `mod.rs`; `PictureCtx::entrance: Option<Box<Entrance>>` set for `Kind::Main`.
- [ ] `frame.rs`: camera keys (pitch 50, dist 27.5, sy 312, still), floor and arena replaced by `Entrance::back`, skirt off, canvas albedo from the print
  (then `canvas_albedo`, `floor_paint`, `venue_floor` as today), posts from the still layers with `post_shift`, `air` before bloom, no vignette and scrim.
- [ ] Crowd hooks: laugh, bow, wave, duck, final stretch, requester signs (`sign_from`, seats for up to three handles).
- [ ] Look at frames of nine fights next to the lab's; test: `Entrance::new` twice gives the same bytes; two threads draw the same frame.
- [ ] Commit.

### 4. Health signs, special cloths, power of the halves
- [ ] `signs.rs`: `draw(...) -> ui::Hud` with the same meaning of `bars` and `top`; records, `hud_name`, `foe_hud`, `foe_bar_off`, `hud_alias`, `hud_colour`.
- [ ] Banners: the move's cloth honours `bold_banner`, `bold_banner_over`, `bold_banner_wait`, `bold_banners_more`.
- [ ] Damage numbers kept at y >= 165; the signs drawn after every dimming.
- [ ] Test: for all 60 names and every move name the text fits its sign and the safe area.
- [ ] Commit.

### 5. Card, walk in, count, K.O., winner, question, loop
- [ ] `walk.rs`, `show.rs`; `TitleCard` keeps timing (`door_offset`, `hides_fighters`, `cover_frame`) and hands its draw to the entrance when there is one;
  `title_closeup`, `glass`, `title_worn`, `title_sticker`, `title_pattern_frames`, `title_deco`, `title_name_colour`, REMATCH and the series tag still show.
- [ ] `count_letter`, `word_gap`, `wins_colour` keep working on the standing letters and the great cloth.
- [ ] Test: last frame and frame 0 differ by no more than any two neighbouring card frames; `cover_frame` has both names, both balls and VS.
- [ ] Commit.

### 6. Under the ring
- [ ] Pinned comment, WHO WINS?, answers, credits, CALLED IT / NOT TODAY in x 13-302, y 434-500; the comment flies to the sign.
- [ ] Commit.

### 7. The other five moods and `winter_gala`
- [ ] `styles.rs`; `VENUE_MOODS` gets `"winter_gala"` last; `Mood::WinterGala`; `MOOD_NAMES` gets `"Winter gala"`; Autopilot and previews follow.
- [ ] Test: every word of `VENUE_MOODS` has its own `Mood`, name and look.
- [ ] Commit.

### 8. Checks, videos, merge
- [ ] Sheets of the 60 fighters on both sides; `ballfight arenas --roster` in six moods; `every_arena`; byte check of the other venues; bench; 30 and 60 fps;
  clippy with the Windows lints; `no_std_maths`; whole-branch review by a fresh reader.
- [ ] Videos for Aedan, HANDOFF, merge PR #157 into the build branch, memory.

## Review focus

1. A name with an unusual letter or a very long one (CONTRA-ALTO CLARINET, SUB-CONTRABASS ...): it must fit card, sign, boards and cloth.
2. Two pale, two dark or two same-coloured fighters: the halves must still be told apart.
3. A look that covers or moves the signs, canvas or balls (`foe_hud`, `floor_paint`, `behind_ring`, `tip`, `takes_ko`).
4. A tempo at the edge (75 and 198 BPM): the walk in must end before the 3, the count stay readable.
5. A fight without the bold effects or without an opening, and 60 fps: nothing may be missing or drawn twice.
