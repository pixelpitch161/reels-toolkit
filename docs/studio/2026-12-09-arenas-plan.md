# Arenas implementation plan

> Executed natively in this thread (project rule: once a design is approved, build to merge without stopping).

**Goal:** twelve arenas plus Original, picked per fight, every new fight in Main Event (Purple), Main Event with the
round 2 picks always on and five moods.

**Architecture:** the choice lives in the fight file's `[picture]` table (`venue`, `venue_mood`), read by bf-picture's
`PictureCtx` in place of the lab's `BF_ARENA` switch. The lab modules `ring/venue.rs`, `ring/venue_draw.rs`,
`ring/venue_main.rs` become the real drawing code: the unpicked try-outs go, the picked ones become Main Event's own.
The app's draft carries the choice; the Match-up strip gets an Arena row.

**Spec:** `docs/studio/2026-12-09-arenas-design.md`.

## Global constraints

- Venue words (file): `original`, `main_event`, `concert_hall`, `rock_festival`, `neon_grid`, `jazz_club`, `fiesta_plaza`,
  `barn_dance`, `friday_night_lights`, `colosseum`, `warehouse_cage`, `cathedral`, `ice_rink`. Shown: Original, Main
  Event, Concert Hall, Rock Festival, Neon Grid, Jazz Club, Fiesta Plaza, Barn Dance, Friday Night Lights, Colosseum,
  Warehouse Cage, Cathedral, Ice Rink.
- Mood words: `purple`, `red_hot`, `ice_blue`, `black_gold`, `classic_boxing`. Shown: Purple, Red hot, Ice blue, Black
  and gold, Classic boxing. The mood only means something in Main Event.
- A file with no `venue` is `original` (today's arena, drawn exactly as before); no `venue_mood` is `purple`. Both are
  written only when not the default. Neither is in the search key.
- `no_std_maths`: engine-side code uses `bf_core::dmath`, no `.powi/.powf/.sin` etc.

## Review focus

1. An old file (no `venue`) renders byte-identically to before: the e2e `render_is_reproducible` hash must not move.
2. A file with an unknown venue or mood word is refused with a `picture.venue` / `picture.venue_mood` error, not drawn
   as something else.
3. A series episode opened from its file keeps `original` (the draft takes the file's venue).
4. Swap sides keeps the venue; MR1 corner colours follow the swapped fighters.
5. Ring reacts still shows in every venue (posts shake; boards or barrier react).

---

### Task 1: fight file `venue` and `venue_mood` (bf-core)

**Files:** `crates/bf-core/src/fightfile/{mod.rs,read.rs,write.rs,tests.rs}`

**Produces:** `pub const VENUES: [&str; 13]`, `pub const VENUE_MOODS: [&str; 5]` (order above, default first);
`PictureSeeds { venue: String, venue_mood: String, .. }`.

- [ ] Test `venue_defaults_to_original_and_round_trips`: FORMAT1 parses to `original`/`purple`, writes neither key;
  `venue = "neon_grid"` and `venue_mood = "ice_blue"` read, write and read back; `"sparkly"` fails with
  `picture.venue: must be one of original, main_event, ...`; same for the mood; the search key is equal for two files
  that differ only in venue.
- [ ] Add the keys to `PICTURE_KEYS` (format 2), the reader, the writer (after `effects`/`hit_fx`), `check`.
- [ ] `cargo test --release -p bf-core fightfile` passes; commit.

### Task 2: the picture draws the file's venue (bf-picture)

**Files:** `ring/mod.rs` (venue from `ff.picture`), `ring/venue.rs` (`Kind::from_word`, moods as an enum `Mood`, Main
Event's picks fixed on), `ring/venue_draw.rs`, `ring/venue_main.rs` (keep MB1 MK1 MK2 MM1 MM2 + moods, drop MC1 MC2 MR2
ML1 ML2 ML3 MM3 and the `mods` strings), `ring/canvas.rs`, `frame.rs` hooks unchanged.

- [ ] `Venue::new(kind: Kind, mood: Mood, col: [V3; 2])`; `Kind::from_word(&str) -> Option<Kind>` (None for
  `original`); `Mood::from_word`. MR1 rope/pad colours win over MP3/MP4 ropes.
- [ ] Ring reacts in venues: `venue_board` applies the same buckle as today's boards (shared helper from `arena.rs`);
  posts already shake through `draw_post`.
- [ ] Remove the `BF_ARENA` env switch and the LAB doc comments.
- [ ] Unit test `every_venue_and_mood_draws_a_frame` (bf-picture, one small frame each, finite non-black pixels) and the
  e2e hash unchanged; commit.

### Task 3: the app picks the venue (bf-app)

**Files:** `model/draft.rs` (`venue: String`, `venue_mood: String`, serde defaults `main_event`/`purple`),
`engine/convert.rs` (draft from file takes the file's; `build` writes the draft's), `state/mod.rs` (`Action::SetVenue
(String)`, `Action::SetVenueMood(String)`, ignore unknown words), `screens/matchup.rs` (row "Arena" under "Theme":
venue dropdown, Mood dropdown while Main Event; `STRIP_ROWS` 5), every `Draft {..}` literal.

- [ ] Tests: a new draft builds a file with `main_event`/`purple`; a draft opened from a file without `venue` builds
  `original`; `SetVenue("neon_grid")` then build gives `neon_grid`; `SetVenue("sparkly")` changes nothing; swap keeps it.
- [ ] `cargo test --release -p bf-app --lib` (cloud setup: libasound2-dev, the temporary `hold()` stand-in, never
  committed); commit.

### Task 4: finish

- [ ] fmt, clippy, `no_std_maths`; real clips of Main Event (5 moods) and a few venues from the app path (a fight file
  with `venue` set), glance; handoff note in `docs/studio/HANDOFF.md`; PR #68 retitled and taken out of draft; merge
  into the build branch; tell Aedan the matchup UI snapshots refresh at the next install.
