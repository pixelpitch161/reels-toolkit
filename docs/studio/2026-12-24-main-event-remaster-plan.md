# The Main Event Remaster: build plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans, task by task.

**Goal:** the arena `remaster` with six moods, as in `2026-12-24-main-event-remaster-design.md` (the spec).

**Architecture:** a module `bf-picture/src/ring/remaster/` that uses The entrance's tools (`px`, `people`, `cloth`, `letters::small`).
`PictureCtx` gets `remaster: Option<Box<Remaster>>` beside `entrance`; hooks that both need ask `own_hall()`. `is_main_event()` stays
The entrance's alone. What does not move is painted once when the picture is built.

**Tech:** Rust, `bf_core::dmath`, hard pixels in the 360 x 640 picture.

## Global constraints

- All other arenas, The entrance included, stay the same to the byte. No std maths, no `.powi(`, rustfmt and clippy `-D warnings`.
- Words inside (20, 96, 340, 500); right of x 300 none from y 290 down. No BALLFIGHT or BF, no white flashes, no early winner,
  no zoom on the beat, no speaking.
- A frame costs at most 1.3 times The entrance's.

## Review focus

- The longest and the shortest names on the card, the boards, the scoreboard and the ribbon.
- No opening data at all (no request, no records, no teams), or only some of it.
- A K.O. very late or very early, fast and slow tempos: ribbons, count and card never overlap or freeze.
- Fighters that take over the health bars, the names, the card or the letters of FIGHT! and K.O.
- A mood word of the other mood arena: Purple, never an error.

## Tasks

- [ ] **1. Words of the fight file and the app.** `VENUES` + `remaster`, `VENUE_MOODS` + `emerald`, `moods_of(venue) -> [&str; 6]` in bf-core; `Kind::Remaster`,
  `Mood::Emerald` in `ring/venue.rs`; the app's names, rows, autopilot. Tests: both arenas offer their own six; the other's sixth is drawn as Purple;
  a file with `remaster` and `emerald` reads and writes back.
- [ ] **2. Letters** (`remaster/letters.rs`): `mask(s, h, sx, lean, gap) -> Img<u8>`, `width`, `fit(s, w, h, sx, lean) -> (h, sx)`, `slab(&Slab) -> Img<u8>`, `faces(c)`, `vivid(c)`.
  Tests: every character a name or a special can have has a glyph; a word fits the width it was fitted to; letters never touch.
- [ ] **3. Moods** (`remaster/mood.rs`): `Look` and the six, `Look::of(Mood) -> &'static Look`.
- [ ] **4. The still hall** (`remaster/hall.rs`): bowl, floor, lamps, buckets, apron with its hem, canvas print, posts.
- [ ] **5. People** (`remaster/seats.rs`), new outfit `summer` in the crowd atlas (baker + `OUTFITS`), what they hold, the requesters' signs.
- [ ] **6. Boards** (`remaster/boards.rs`): `strip(&Now) -> Rgb8` of 14 rows; six kinds of lamps. Test: both names whole for every fighter of the roster.
- [ ] **7. Scoreboard** (`remaster/score.rs`) + `HudPlan`, `NameFace::Block`. Test: every name and special of the roster has room.
- [ ] **8. Words** (`remaster/words.rs`): move ribbons, count, K.O., winner, question, CALLED IT; `count_letter`, `ko_letter`.
- [ ] **9. Light and air** (`remaster/air.rs`): pools, camera flashes, post sparks, motes, falls, the last stretch.
- [ ] **10. Card** (`remaster/card.rs`): the shut card, slams on the beats, shards, balls that jump out, the comment on wires, the closing halves.
  Tests: the card covers the whole frame while it is shut; the last frame flows into the first.
- [ ] **11. Hooks** in ring/, bold/, title/, bf-content's picture and arena check.
- [ ] **12. Checks**: arena check and sheets for the roster, every-arena test, safe area, loop, 60 fps, frame time, HANDOFF, fresh review, six videos, merge.
