# BALLFIGHT Studio: handoff brief (updated Dec 23)

## Status (Dec 23, version 1.32.0 and the seven fighters of Dec 22): the packaged Studio, 57 fighters, 62 themes, the music system, the bold effects, the sound upgrade (Voice Engine 2), the fight rework

**Rust is now the source of truth for BALLFIGHT. The Python kit in `projects/ballfight/` is a frozen archive: it is
kept so old episodes replay, and no new work goes there.** Its README is not edited by this build (nothing under
`projects/` is). If the owner asks, a session may add this one line to the top of `projects/ballfight/README.md`, and
nothing else:

> This kit is a frozen archive: BALLFIGHT is now made with BALLFIGHT Studio (`studio/`), and no new work goes here.

**What the owner has.** BALLFIGHT Studio, a Windows program installed in a plain folder with a desktop and a Start
menu shortcut (no installer, no admin prompt). It opens on the desk (since the Dec 14 redesign, below "The desk"; before
it, five step screens: Match-up, Balance, Seeds, Music, Render), with a live preview with sound, the fight cards of
the search, the request list, the render queue, To post, Episodes (every fight and video) and Settings. Everything it shows and saves is made by the real engine. It comes with its own ffmpeg and a one-page
guide (`guide\index.html` in the program folder, written with the app's own pictures). It updates itself: the
Update button in the toolbar, then "Build version X", then "Restart now", and "Go back" to the version before.
Removal is a button in Settings; it keeps settings, the queue, logs and every video.

**What it can make.** Any of the 3,540 pairings (60 fighters, each against each of the other 59, either side), on any
theme the pair is offered: pick the two fighters, balance, pick a seed from the shortlist with its picture and
sound, choose the music, and render a checked 61 s video with its cover and caption into `Videos\BALLFIGHT`. That
is Boxing: Bar Fight plays the fighters it has moves for (its section below, "Who it offers").

**The roster** (counted from the registry: `bf_content::registry::PORTED` holds 60 names,
`bf_content::themes::PORTED_THEMES` 62).

- **The 20 kit fighters are exact** against the Python kit: ACOUSTIC, ALTO SAX, BASS CLARINET, BASS DRUM, BASSOON,
  CELLO, CLARINET, CONTRABASS, ELECTRIC, EUPHONIUM, FLUTE, HORN, OBOE, ORGAN, PIANO, SOUSAPHONE, TENOR SAX, TROMBONE,
  TRUMPET, TUBA.
- **The 10 older fighters were ported "close enough for the eye test"**, as the owner decided on Nov 14: ACCORDION,
  BAGPIPES, BARI SAX, DRUMS, HARP, SYNTH, TURNTABLES, UKULELE, VIOLA, VIOLIN. They fight, look and sound like
  themselves, but are not checked bit for bit against their old episodes. Each starts on its own home theme.
- **The 29 Studio fighters** were designed in the Studio itself (Nov 16 to Dec 22), each with its own move set and VS
  card: CORNET, CONTRABASS CLARINET, MARIMBA, PICCOLO, SOPRANO SAX, MELLOPHONE, TIMPANI, CONTRABASSOON, FLUGELHORN,
  SNARE DRUM, OCTOBASS, BASS GUITAR, OPHICLEIDE, BARITONE HORN, BASS SAX (these three arrived in version 1.10.0,
  Dec 2), ENGLISH HORN (Dec 3, `docs/superpowers/specs/2026-12-03-english-horn-fighter-design.md`), SUB-CONTRABASS SAX (Dec 9,
  see "The Sub-contrabass Sax" under the fight rework), SOPRILLO SAX (Dec 9, see "The Soprillo Sax" there), BASS
  TRUMPET (Dec 13, see "The Bass Trumpet" there), VOICE (Dec 18, see "The Voice" there), BASS RECORDER
  (Dec 22, see "The Bass Recorder" there), CONTRA-ALTO CLARINET (Dec 22, see "The Contra-alto Clarinet" there),
  CIMBASSO (Dec 22, see "The Cimbasso" there), BASS FLUTE (Dec 22, see "The Bass Flute" there), BASS TROMBONE (Dec 22, see
  "The Bass Trombone" there), ALTO CLARINET (Dec 22, see "The Alto Clarinet" there), SARRUSOPHONE (Dec 22, see "The
  Sarrusophone" there), GLOCKENSPIEL (Dec 22, see "The Glockenspiel" there), BASS OBOE (Dec 22, see "The Bass Oboe"
  there), VIBRAPHONE (Dec 22, see "The Vibraphone" there). HORN is shown as FRENCH HORN and VOICE as MIC
  (`bf_core::roster::shown_name`; their roster keys stay HORN and VOICE).
- **The 14 kit themes are exact**: baroque storm, big top, bossa noir, brass trailer, dark disco, dark drumline, dark
  tango, heist, horror trap, hot jazz, mambo, prog duel, second line, stadium rock.
- **The 12 older themes were ported the same way, by eye and ear**: Balkan fire, brass house, dark breakbeat, drift
  phonk, gothic horror, industrial, noir jazz, orchestral drill, sea shanty, ska-punk, spaghetti western, villain
  march.
- **36 more themes were made in the Studio** (Nov 16 to 18), sorted into the theme picker's categories.
- A pair is offered only the themes whose music has every hit its fighters play. When a pairing is uneven,
  Auto-balance sets the handicap so the fight is fair. GUITAR and SAX stay retired: their roster entries are kept so
  old episodes replay, and they are never offered.

**The music system** (milestone 5, `docs/studio/2026-11-15-ballfight-studio-plan-m5-music.md`). Each fight has an
arrangement, switched on the Music screen:

- **Composed**, the default for every new pairing: the theme's layered arrangement follows the fight's story (fills
  at lead changes, a breakdown at a desperation move, everything in for the final exchange, the tape stop at the
  K.O., the victory section, the build back into frame 0), and each fighter's part and victory solo are written by
  Composer 2 (`bf-content/src/composer2/`, below: "Which fighters the composer writes") from the fight, the
  fighter's idiom sheet, the theme family's style guide and the music seed. The Music screen re-rolls the music
  seed and can keep one fighter's line as it is; the other's part then keeps clear of that line. The first composer
  (`compose`, its styles and its harmony pass, the `melodies` survey) was removed on Dec 3, 2026 once every fighter
  had a sheet: `composer.rs` keeps only the Auto pick of the melody style, which is now a lean of the writer, and a
  fighter's `personality.rs` is read for its signature motifs alone.
  Since the sound upgrade's stage 2 (Nov 25, 2026) every theme's Composed band plays its own patterns: a `GROOVE`
  beside the theme's `TABLE` (`bf-sound/src/music/groove.rs` explains the step strings), with its swing, its bus
  levels and the buses that get a phone's overtones. **A new theme needs a groove**: `bf-harness/tests/bands.rs`
  fails a theme that plays the shared patterns or whose band loses more than 5 dB on a phone. Measure and tune it with
  `cargo run --release -p bf-harness --example bands -- <theme>` (it renders, it is not a test run).
  The Composed master keeps each fighter `polish::OVER_BAND` dB over its band by ear: 3 dB since Nov 26, 2026 (it was
  5, which Aedan heard as a band "way too quiet"; 1 dB suited some fights and not others, so the default is halfway).
  The Music screen's **Band** slider moves it for one fight: `music.band_level`, -6 to +6 dB in half dB (0, the usual
  mix, is not written), each fighter standing `OVER_BAND - band_level` over the band; `ballfight sound --band-level`
  does the same. A louder band lowers the render band check's floor by as much, so its fix never undoes the slider.
  Each fighter has its own tuning beside it (Dec 3, 2026, Aedan: "the opponent is pretty quiet by comparison" in the
  tuba fights): `[music.tuning]`, a row a fighter, `level` (the Music screen's **Volume**, -6 to +6 dB added to that
  fighter's target), `showy` and `busy` (-1, 0 or +1: "How showy" shifts the performer's technique ramp by a third,
  "How busy" shifts the writer's busyness, both only for a fighter the composer writes), and since Dec 4, 2026
  `hits` (the **Backing hits** slider, -6 to +6 dB around the backing level) and `limit` (the **Backing hit limit**
  menu: at most one added note in 8, 4, 2 or 1 sixteenths; 2 is the usual). The usual tuning is not
  written. **Backing hits** (Dec 4, 2026, Aedan: "I also want their main attacks to make some sort of playing, even
  if its a little quiter"; design `docs/studio/2026-12-04-backing-hits-design.md`): in the bars a written fighter
  backs, `Writer::backing_hits` gives its ordinary hits and light moments a note each (one a limit span, a hit over a
  light moment): a short chord-note answer high in the backing range where the other's tune starts no note within a
  sixteenth, else a re-strike of the held note; a bass line only re-strikes or moves a note onto the moment, a drum
  plays a ghost stroke. Each added note carries `Note::tap` (its moment's exact time) and plays plain at
  `BACKING + hits` dB, below the -5 dB floor only when the slider asks. On its own turn a landed hit gets its note
  past the bar's `ROOM` limit. The Music screen's switch under Band writes `music.backing_hits = false` when off. The balance is measured as a phone plays it (250 Hz high-pass), which left a low fighter 2 to 3 dB over
  its opponent on full-range speakers; since Dec 3, 2026 (Aedan: "Meet in the middle") half of what a fighter has
  under 250 Hz comes off its target (`polish::MEET`, `heard::low_lift`), so a tuba stands about 1 dB over on big
  speakers and about 1.5 dB under on a phone. The Volume slider evens a fight further.
  Before FIGHT! the master holds the same place (`polish::intro`, since Dec 3, 2026: Aedan heard the fighters as
  "pretty much inaudible" in the intro): where the fighters stand lower over the band on the title card than in
  the fight, half the difference goes onto them and half comes off the band's music, 4 dB each at the most.
  **Which fighters the composer writes** (Composer 2, `bf-content/src/composer2/`): a fighter with an idiom sheet
  (`composer2/idiom/{brass,flutes,reeds,bowed,plucked,keys,struck,electronic}.rs`: the pilot's TRUMPET, CLARINET
  and TUBA, since stage 2 every brass, flute and reed fighter, since stage 3 the five bowed strings, since stage 4
  the plucked strings and the keyboards, which play chords under the other fighter's tune: `Backing::Chords`, a
  written note of `Kind::Chord` with its other notes in `Note::with`, strummed or rolled by the performer; since
  stage 5 every fighter but the TARGET DUMMY: the marimba and timpani, the drums (`Backing::Groove(&Kit)`: a
  written groove under the other fighter's tune and under the drum's own phrases of strokes, `Note::strength` how
  hard each is struck, `WrittenPart::own_levels` so the player leaves the voice's own balance alone), the SYNTH
  (`Backing::Arp`) and the TURNTABLES; a part whose written notes are more than its voice's plain note gives them
  through `Sound::written_note`, as the synth's waveforms and the decks' stabs). A sheet names the tune range, the techniques by level of the ramp, the heavy-hit sound and
  the fighter kind's own events (`Reads`: its ordinary hits, its light moments, its special moves and how long each
  one's sound lasts, `sounds` for a move sound that starts on an event of its own, `beats` for one whose length is
  the music's). Its `sound.rs` skips its
  ordinary notes and its solo under `ctx.writes(name)` and keeps its effects and special-move sounds.
  **Style guides** (`composer2/guide.rs`): one `Guide` per theme family (`ALL`, `guide_of(theme)`; a theme without
  a family is a march) holds the tune's rhythm cells and closes at three levels, the bass line, the chord rhythm,
  the drum groove (`Beat::{Low, Back, Tick}`, played on each drum's own pieces through `Kit::down`, `back`, `tick`
  and `leans`), the middle section's chords and the techniques the style leaves out (`left_out`; a heavy hit keeps
  its own). A new family needs a guide in `ALL` and a line in `tests/composer2_guides.rs`. The player levels a
  note by up to 18 dB (`player::REACH`); `written_report` lists any note out of its reach.
  `bf-harness/tests/composer2_winds.rs`, `composer2_strings.rs`, `composer2_chords.rs` and `composer2_struck.rs`
  simulate one fight per converted fighter, `composer2_guides.rs` one fight per theme family, and hold
  it to the pilot's rules (`tests/written/mod.rs`); a new fighter needs a sheet, the split and a line in its
  family's suite. To find a sound someone heard in a fight, `written_report <toml> <bfrec> --notes` lists every note
  that is not a plain one with its time and how it is played, and `--master` prints how the master set each
  fighter against the band (its stand before the trim, the trim, what its lows gave back). A fighter's own fixed
  sounds (a title chord, a stinger, a move's tune) follow the fight's key under Composed through
  `fighters/shared/keyed.rs`. A note too short to speak at its strength (a
  grace note on a slow reed) is blown harder by the player (`player::sounded`).
  After changing `OVER_BAND`, or how a fighter sounds (its voice, its sheet, its own sounds), write the level table
  again (`ballfight levels fights/dev/bold_<fighter>.toml ...`, one per fighter, `--write
  crates/bf-content/src/levels_table.rs`; about 5 minutes for all). `bf-export/tests/levels.rs` fails when a row of
  its five fighters is more than 3 dB out of date: the rows of 1.26.0 were from before the fighters played written
  parts, up to 15 dB out, and the trim could not make up for it (the MARIMBA was up to 9 dB too quiet).
  Under Composed a fighter has a bus of its own (`MusicCtx::bus_of`: its name, or `<name> fighter` where the band
  has a bus of that name, so the DRUMS play beside the band's kit, not on its track), and no sound stops dead
  (`Mix::soft_ends`: what still sounds at its last sample goes out over 8 ms; the kit cuts its voices at a set length).
  Stage 3 (S1) gives fighters a voice toward the real instrument, under Composed only (Classic keeps the ported
  tone bit for bit): the saxes first (`bari_tone_real`, the alto's and soprano's `tone_real`, `tenor_tone_real`).
  A voice that plays through `ctx.note` opts in with `Voice::reworked` and `Voice::note_real`; parts with their own
  tone functions (alto, bari, tenor) choose the real tone under `ctx.composed_on()`. Repeats of one note take turns
  among three variants (`voice::real::Repeats`). The shared pieces are in `bf-sound/src/voice/real.rs` (`levels`,
  `reshape`, `buzz`, `wobble`). From the low instruments on, a voice is reworked from the outside instead: its own
  note through an overtone `Correction` (a peak or dip at each of the first seven harmonics, `real::correct`), a
  slower start and a quicker stop (`real::Rework`, `Voice::rework`). `references -- correct "<FIGHTER>"` writes
  the table, refining it until the corrected notes match the real ones. A peak can only lift an overtone that is
  there, so overtones a voice barely has (15 dB or more under the real balance) are first added (`real::Fill`,
  `real::fill`: the note's own fundamental as an analytic signal, raised to each harmonic, so the added partials
  follow its vibrato and bends); the reworked note keeps the voice's own loudness. A note still over 5 dB off whose
  own fundamental is weak (the electric's pickup notch at 63) has the overtones it lacks against its strongest added
  too, at the real balance beside its fundamental, so a `Fill` level can be over the fundamental. A plucked or
  struck voice sets `Rework::keep_shape` (`real::follow`: its own loudness moment by moment), because the narrow
  peaks rebuild its low harmonics over tens of milliseconds and would soften its snap into a swell. Parts that make
  their own notes (piccolo, oboe, clarinet, bass clarinet, bassoon, marimba, the bagpipes' chanter, the accordion's
  reeds) keep their Classic function and add a `played` (or `ch`, `bsn`, `chord`) that reworks it under Composed
  through `real::RealNotes`. A fighter measured against a relative FluidR3
  lacks is aimed at it shaded (`references.rs` `tilt`: cornet 0.5 and flugelhorn 1 dB per harmonic mellower than the
  trumpet, mellophone 0.5 brighter than the horn), so a family keeps its voices apart; the euphonium is aimed 1.5 dB
  per harmonic brighter than FluidR3's tuba, which is nearly pure at the euphonium's pitches and left it muffled. A
  `Fill` lays overtones in only up to the eighth, so a filled voice's brightness stopped dead there (the final
  spectrogram review, Nov 26: the brass and clarinets 19 to 31 dB darker above the eighth than the real ones, with
  only breath noise left). `Rework::tail` (`real::tail`, tables from `references -- tail "<FIGHTER>"`) carries the
  trumpet, cornet, flugelhorn, horn, the three clarinets and the chanter on above it: the real 9th to 12th (beside
  the 5th to 8th together), then falling on to the 24th, adding only what a note's own harmonics lack.
  `references -- compare` prints it ("above the eighth") and `real_voices.rs` holds those voices to at most 12 dB
  darker there than the real ones. Drums (timpani, bass drum, the kit, the
  snare drum) and the synth get only the repeats' differences: a drum's overtones are not a note's harmonics, and
  the synth has no real instrument (the snare's strokes take turns through its own `played`). The turntables are
  left as they are: every scratch already follows the floor's own curve and noise. FluidR3 is silent for the tuba above 72 and
  the contrabass above 57; those notes keep the table's last row. The real instruments' fingerprints are
  `bf-harness/tests/reference/fluidr3.json`, made on the owner's PC (FluidR3 through fluidsynth, tools in
  `F:\bf-refs`, `references -- render`); `references -- profile` prints a voice's overtone table from them and
  `references -- compare "<FIGHTER>"` measures a reworked voice note by note. `tests/real_voices.rs` is S1's test:
  every note nearer its own real instrument than its rivals, and at most 6 dB from it.
- **Classic**: each theme's ported bed with the fighters' kit lines and solos. The series' own match-ups (a kit pair,
  an older episode's pair, and every imported episode) keep Classic, so they sound as they always did. Classic is
  one click away for any other fight.

**Proof that it matches the kit** (`docs/studio/m3-measurements.md`). Every kit pairing passed its pair gate (17
pairs plus milestone 1's FLUTE vs TROMBONE). Rendered from the kit's own fights, 17 of the 18 kit episodes pass all
15 checks; the 18th is TROMBONE vs HORN (see the limits below).

**How fast it is** (this PC, `docs/studio/m6-measurements.md`): the seed search runs about 6,000 to 7,000 fights a
second; a whole 61 s video takes about 82 seconds with "Best quality" (most of it is the video encoder) and less
with "Faster" (Settings).

## The desk (Dec 14): the app's one screen

The owner's UI round 2 picks (UR1 desk, UR2.1 request inbox, UR2.7 post kit, US1 US2 US3 US4 US6 US11 US12 US15 US21
US23 UM4 UM5 UM8 UF1 UF24, one Uploaded tick per video): design `docs/studio/2026-12-13-desk-design.md`, plan
`docs/superpowers/plans/2026-12-13-desk-redesign.md` (PR #85). The five step screens, Matchups and the Library are
gone; older sections that say "the Match-up/Balance/Seeds/Music/Render screen" now mean that row of the recipe and
its More panel.

- **Layout** (`screens/desk.rs`): the toolbar (Desk, Episodes, Settings; Update, which opens Settings and is filled in when a version is ready; the drawer
  buttons Requests R, To post P, Queue Q with their counts), the recipe on the left (`screens/recipe.rs`: Request,
  Fighters, Show, Balance, Music, Caption, one row open at a time, "Add to queue" Ctrl+Enter at its foot), the stage
  (`screens/stage.rs`, Theatre on F), the right panel (`screens/cards.rs` fight cards with three frames each, the
  roster while a corner is chosen, or `screens/more.rs` for the open row), the timeline (`screens/timeline.rs`:
  Highlights, each fighter's lanes heard alone, Who leads) and the status bar (the app's note, the request health
  line). Drawers slide over from the right: `requests.rs`, `post.rs`, `queue_drawer.rs`. Episodes is
  `screens/episodes.rs`. Keys: `screens::desk::keys` (R P Q, N next request, H highlights, S star, F, Esc,
  Ctrl+Enter); letters never act while a text field has the keyboard.
- **Work that starts by itself**: the balance starts once the owner picked the pair (a fighter or a request), then the
  search (US3, settles in `state/fight.rs`). The pair the app opens with waits (`ViewModel::waiting`) until Find
  fights, Auto-balance or any other change to the fight. An old handicap (a series one, or one found under other
  settings) is measured, and balanced before the search when it is not Fair (`AppState::measured`); one set by hand or
  by an opened fight file is kept. The rest starts by itself too: card frames for cards on screen
  (`engine/frames.rs`); the arena previews when Show opens; the
  request health lane (`engine/health.rs`, `state/health.rs`: auto-balance on half the cores, only while the app is
  idle, once per pair and app version, kept in `config\health.toml`; Fair is 40 to 60%).
- **Requests**: `config\requests.json` (format 1, `model/requests.rs`), fetched from the branch `ballfight-requests`
  through the update copy (`update/git.rs`, same git rules as updates; a copy that is missing altogether is made again
  first, since 1.27.0). The `fight-request-sheet-update` skill
  writes and pushes it after a spreadsheet update; until it has, the drawer says the list is not on GitHub yet. The
  sample engine shows `fixtures::requests::SAMPLE` (invented handles; never put real commenters' handles in
  fixtures, tests or pictures).
- **To post**: one Uploaded tick per video (it leaves the list, shows as uploaded in Episodes, marks its request
  done); Copy title / Copy description (YouTube), Copy caption (Instagram, TikTok), Show file, and replies to the
  people who asked. The app never posts anywhere.
- **Tests**: `tests/ui/desk.rs`, `recipe.rs`, `cards.rs`, `timeline.rs`, `requests.rs`, `post.rs`,
  `queue_drawer.rs`, `episodes.rs`, `shell.rs` (the views), `flows.rs` (a request to the Uploaded tick on the sample
  engine), `real.rs` (`the_real_desk`; `a_whole_video_with_the_real_engine` by name, ignored). Snapshots `desk_*`,
  `requests_*`, `post_*`, `queue_*`, `episodes_*`, `real_desk_1440x900`. `wording::sentence_case_everywhere` knows the
  desk's proper words (moods, request fights, weekdays, YT/IG/TT). The guide's pictures follow the seven steps on
  the desk (`1-request` to `7-post`, then `episodes`, `settings`, `update-ready`, `failed-job`).

## The autopilot (Dec 14)

UR3 beside the desk: design `docs/studio/2026-12-14-autopilot-design.md` (approved as written: no uploads), plan
`docs/superpowers/plans/2026-12-14-autopilot.md`. The toolbar is now Desk, Autopilot, Review (the number of pairs
waiting on the wall), Episodes, Settings.

- **The run** (`model/autopilot.rs` data and house rules, `state/autopilot.rs`): the plan lists the open requests
  (`plan_rows`), the first `usual.count` Fair ones ticked (`first_ticked`); each pair gets an arena not used in the
  last 5 videos, a mood not used in the last 3 videos with one, the best recommended theme not used in
  7 days and the tempo nearest the theme's (`pick_venue`, `pick_mood`, `pick_theme`, `nearest_bars`), unless set by
  hand or fixed in the rules. Start fixes each pair's whole draft (`new_run_draft`) and finds one pair at a time; a
  pair the health check measured with the same feed skips the balance (`checked_start`). Found puts the pair on the
  wall (Find fights, I pick) or picks its best fight (`autopilot_pick`); a pick is queued with `VideoFacts.run`, its
  posting day (Ready to post, `post_days`) and the run's `Hold`. Each pair follows its job from the queue
  (`autopilot_tick`). A desk balance, measurement or search pauses the finding (`PauseFinding`); the health check
  waits while the run finds (`foreground_busy`). The usual run can start itself once a day (idle 10 minutes, or
  1:00 to 6:00 AM). Kept in `config\autopilot.toml` (`store/autopilot.rs`; an unreadable file starts empty with a
  notice and is kept as `autopilot.unread-N.toml` before the first save); on reopening, a pair that was finding
  finds again, and a pick the queue never got is undone (Find fights, I pick: back on the wall; else found again).
  A pick the engine refuses fails its pair with the engine's words (`Event::EnqueueFailed` carries the run,
  fighters and seed; `autopilot_refused`). Rendering the same fight again keeps its posting day (`History::set_video`).
- **The finding lane** (`engine/finder.rs`): one find at a time on half the threads (`health_workers`): the balance,
  then the search in chunks from the shared search cache until 8,192 seeds (every fit is kept; no 60-fit cap since 2026-12-18); `Found.fits` are ranked by
  the desk's own `engine::search::rows`. A pause cuts the running chunk (nothing checked is lost) and lasts across
  finds. `PlanCard` draws the run plan's title cards as the desk does (`content::rematch_card`); `OpenFile` (Play)
  hands the file to explorer.exe.
- **The review wall** (`state/review.rs`, `screens/review.rs`): the first pair on the wall, then the skipped ones;
  three fights at a time in `story::different_order`, looping their highlights (H: whole fights). Wall takes
  (`Command::WallTakes`, ids from the desk's own take counter) are kept apart from the desk's in `engine/takes.rs`
  (`KEEP_WALL` 6) and never silence it. Three players (`preview/wall.rs`, a third of the threads each, their own
  sound outputs, `PlayerCmd::Mute`); when the muted ones fall behind (`too_slow`) they show card frames. Keys
  (`screens::desk` `WALL_KEYS`, Review only): 1 2 3, Left, Right, M (round to the first three after the last), H,
  X, Space; the pointer takes the sound only when it moves onto another fight. `wall_tick` runs with Review open or
  closed: the first pair waiting and the next have their takes asked ahead (nothing reaches the players until Review
  opens, `Wall::behind`), and a new run forgets the wall's takes. `ReviewView::takes` tells the running page when a
  pair is ready to watch. Soundtracks are built one at a time in an ordered line (`SoundLine`): the desk's take
  first, then the wall's in the order asked.
- **Timing** (`state/timing.rs`, `platform.rs`): held videos start through `Queue::next_to_run_at` (a time, or the
  PC idle for `IDLE_AFTER` = 600 s); a time lets go only at night, from it until the next 7:00 AM, else at the same
  time the next night (`model::autopilot::night_lets_go`, `AppState::next_held_start`); a run that starts by itself
  after Tonight's time in the same night holds for that time (`self_start_time`), and the usual run does not start
  by itself while a pair of the last run is on the wall (`Run::makes_way`); desk videos have no hold and go first;
  a PC that cannot say its idle time counts as idle; after a restart only unheld or interrupted videos pause the
  queue. Windows: `GetLastInputInfo` against
  `GetTickCount`, and `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` while the run finds or has
  videos picked, queued or rendering (system sleep only). The app repaints every 15 s while something waits for its
  time (`waiting_for_time`). The Windows bodies were type-checked in the cloud with `cargo check --target
  x86_64-pc-windows-msvc`; their effect is checked on the PC.
- **Tests**: `state/autopilot_tests.rs`, `state/review_tests.rs`, `state::timing`, `engine::finder`,
  `engine::takes` (`wall_*`), `store::autopilot`, `preview::wall`; screens in `tests/ui/autopilot.rs` and
  `tests/ui/review.rs` (snapshots `autopilot_*`, `review_1440x900`; `post_*` show a posting day). The guide's
  `review.png` is a real wall of the guide's own pair; `autopilot.png` and `summary.png` are the fixtures
  (`fixtures::autopilot`).

## Where the program and its data live

The installed program (`bf-pack`, `studio/crates/bf-pack/README.md`):

```
%LOCALAPPDATA%\Programs\BALLFIGHT Studio\
  ballfight-studio.exe   ballfight.ico   update.toml   MANIFEST.txt
  ffmpeg\ffmpeg.exe  ffmpeg\ffprobe.exe  ffmpeg\LICENSE.txt  ffmpeg\ABOUT.txt
  guide\index.html  guide\pictures\*.png
  .next\       (only while an update waits for a restart)
  .previous\   (the version before the last update, for "Go back")
%APPDATA%\Microsoft\Windows\Start Menu\Programs\BALLFIGHT Studio.lnk
<Desktop>\BALLFIGHT Studio.lnk
```

The app's data:

```
%APPDATA%\BALLFIGHT Studio\config\     settings.toml  queue.json
%LOCALAPPDATA%\BALLFIGHT Studio\cache\  shortlists\
%LOCALAPPDATA%\BALLFIGHT Studio\data\   logs\  source\  build\  downloads\
```

`logs\` holds `start.txt` (what the last start found: version, graphics card, ffmpeg, output folder, any error) and
`crash-YYYYMMDD-HHMMSS.txt` fault reports (the newest 20). When something goes wrong, ask the owner for those files.
`source\` is the app's own copy of the repo for updates, `build\` its build folder (several GB), `downloads\` the
ffmpeg archive. Videos go to `Videos\BALLFIGHT\<a>_vs_<b>\` unless Settings says otherwise.

**How the owner starts it:** the owner double-clicks the app. Build sessions use the `ballfight` command line and
the app's options as `studio/README.md` and `studio/crates/bf-app/README.md` describe.

## How a version reaches the owner

Updates follow release tags, not a branch (route A of the packaging plan's decision D1: the app builds the new
version on this PC; no download, no token in the app).

1. Bump `[workspace.package] version` in `studio/Cargo.toml` (and let cargo update `Cargo.lock`).
2. Add the version's frozen saved files (the rule for `tests/compat/<version>/`, below).
3. Run the **quick install check** (below), commit and push. Don't wait for CI (`.github/workflows/studio.yml`):
   it runs in the background, and anything it catches is fixed in the next version. Before tagging, open the last
   GitHub run of the previous tag (Actions, workflow `studio`) and fix what it caught: nobody else looks (lesson of
   1.8.0 and 1.8.1, whose checks were red for two releases). The two jobs run on GitHub's Windows machines for every push and
   pull request (since 2026-11-26, to keep this PC free); a manual run can ask for this PC's runner instead
   (`tools/pc-runner/README.md`).
   The first job (`windows`) builds the command line, tests bf-core, bf-sim, bf-barfight, bf-dive and bf-pack,
   fetches the pinned ffmpeg, runs bf-cli's `render_is_reproducible`, `the_encode_is_pinned` and `the_faster_clip_is_pinned`,
   renders a 3 s clip of the example episode, builds the app, tests it without a window (`-p bf-app --lib --bins
   --test compat`) and makes and checks the package (each step runs even when an earlier one failed, unless it needs
   that step's output); the second (`checks`) runs `cargo fmt --all --check`, `cargo clippy --release --workspace
   --all-targets -- -D warnings` and the tests of bf-story, bf-sound, bf-picture, bf-content, bf-shows and bf-export (all but
   `the_crossovers_soundtracks_and_frames_are_the_kits`, which reads the git-ignored reference cache). bf-cli's
   other tests, bf-app's `tests/guide.rs` and interface tests (which need a DirectX 12 adapter) and bf-harness
   (which needs git-ignored reference files) run only on this PC.
4. Push the tag `studio-v<version>` on that commit (`studio-v<version>-rc.1` for a candidate).
5. The owner clicks Update in the app. The app fetches the newest `studio-v*` tag into `data\source`, runs
   `cargo build --release --locked -p bf-app` there at below-normal priority, checks that the new exe names the
   tag's version and commit, and offers "Restart now".

### Quick install check (the default for every install)

The owner, Nov 16, 2026: speed over exhaustive checks. The full release suite (3,679 tests in 170 groups) took about
77 minutes on this PC: about 42 minutes to compile the test programs and about 32 minutes to run them. Installs don't
run it. GitHub's Windows checks run most of the tests before a merge, and an install does not repeat them (the owner,
Dec 26, 2026). From `studio/`, in the main folder:

1. `cargo build --release -p bf-app -p bf-pack` (the two exes the install uses).
2. `cargo test --profile quick -p bf-app --test ui --test guide` (every screen and flow, which GitHub cannot draw).
3. Another test only when GitHub's checks failed on it, did not run or did not cover the merged code. When it needs the
   command line's tests too, name both in one command: `cargo test --profile quick -p bf-app -p bf-cli --test ui
   --test guide --test e2e`.

Run these in the foreground and stay with them: a session left idle is paused, and its tests stop with it (1.34.0 lost
eleven hours that way).

**Tests build with `--profile quick`, the app with `--release`.** Quick is the release code without the last pass that
optimises across crates (`lto`), which starts over for each test program: bf-app's five took 14 minutes to build with
it and 1 without (4 cores in the cloud). The results are the same bytes; the tests run about 20 % slower. The app keeps
the pass (without it fights simulate at less than half the speed), so never install, ship or time a quick build.
Different `-p` choices turn on different features of the shared libraries, and then every crate compiles again: name
the crates you need in one command instead of one command each.

Then install with `studio\target\release\ballfight-pack.exe install --exe studio\target\release\ballfight-studio.exe
--from <repo root>`.

**Run that command outside the Claude desktop app's own programs**: in the Terminal panel of the Code tab, or in a
PowerShell window of the owner's. The desktop app is a packaged (MSIX) app, and Windows keeps every new folder that it
or a program it starts (its Bash and PowerShell tools, and the installer they run) makes under `%LOCALAPPDATA%` or
`%APPDATA%` to that app alone (`%LOCALAPPDATA%\Packages\Claude_...\LocalCache`). Every install up to 1.26.0 ran there,
so the Studio the owner started never had `data\source`, and it could fetch neither the request list nor an update
(Dec 16, 2026: "The requests do not appear in the app"). The installer now says so when it runs in such a place, and
the app makes a missing copy by itself. Look at the result from outside too: a check from Bash sees the private copies
and proves nothing about what the owner's app sees.

The install command never downloads ffmpeg: it wants the pinned archive in the owner's real `data\downloads`, and stops
with "run fetch-ffmpeg first to fill the cache" when it is not there (1.27.0's first try: that archive, too, had only
been in the private place; the real folder has it now). After a change of the ffmpeg pin, run `fetch-ffmpeg` from outside
as well. The app's own updates download it by themselves.

On this PC, five `bf-app` update/search tests can time out when many tests run at once; rerun
them alone before calling them failures. The fighter tests for bagpipes, bari_sax, synth, turntables and viola fail
here only because their git-ignored cache files are missing.

The GUITAR and SAX guard test (`bf-app/tests/retired.rs`) was removed on the owner's word (Nov 16, 2026: "The
checks for Guitar and Sax are unnecessary and you can remove those altogether"). The two stay retired; only the
test is gone.

A tag's version must equal the workspace version. A version tagged twice is not offered again (it is not newer). A
pre-release is offered only to an app that is itself a pre-release of that version or older.

**The rule for `tests/compat/<version>/`.** Every release adds a folder for its own version, made once with the
app's own code and then frozen; no folder is ever rewritten. From `studio/`:
`BF_BLESS=1 cargo test --profile quick -p bf-app --test compat make_this_versions_files` (it refuses a folder that already
holds files), then add the new folder's SHA-256s to `FROZEN` in `crates/bf-app/tests/compat.rs`, as
`tests/compat/0.1.0/README.md` describes.

## What a build session needs on this PC

- Git, signed in to GitHub (the credential manager is already set up), and rustup. The toolchain is pinned in
  `studio/rust-toolchain.toml` (1.99.1); rustup fetches it by itself.
- Work in `studio/`. The gates before any commit: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, and the tests of what changed (below). GitHub CI runs fmt, clippy and the tests the release steps above
  list. An install runs only the quick install check above.
- **Feature and fighter work tests only what is needed** (the owner, Nov 16, 2026: "For adding features, make the
  tests only test what is necessary."). While building, and before merging, run only the tests of the crates and
  fighters you changed (`cargo test -p <crate>`, `--test fighter_<name>`), plus `cargo check --workspace
  --all-targets` so nothing else breaks to compile, and the count snapshots in `bf-app/tests/ui` when a count
  changes. Don't run the whole suite; GitHub CI does that.
- **Tests run on this PC, never in a cloud container** (the owner, Nov 23, 2026). A thread that works on this PC
  (Remote Control) runs its tests here as above. A thread in a cloud container builds and tests nothing there: it
  pushes, and names the tests it needs in its last commit's message, one line each, `PC-Tests: -p bf-sim --test
  violin_quick` (what follows `cargo test --profile quick --locked` in `studio/`), at most 10 lines; one line can name
  several test files (`-p bf-harness --test a --test b`) or filters (`--lib -- music:: polish`). The `pc-tests`
  workflow runs them on this PC's runner, with the reference cache and DirectX 12, so bf-harness and the interface
  tests run too; the result is on that run's page (Actions, `pc-tests`). The same rules choose the tests: only what
  changed, none for a small change. Every push that touches `studio/` also runs the `studio` checks on this PC.
  Setup, the switch (`BF_PC_RUNNER`) and fixes: `tools/pc-runner/README.md`. The runner keeps its own build folder in
  `F:\bf-runner\target` (30 to 95 GB), which counts toward the 150 GB to keep free on F:.
- The reference Python (`.studio-tools\py313`) only for the exact route below.
- **Nothing under `projects/`, `reelkit/` or `series/` is ever edited.** `git status --short projects reelkit series`
  must be empty before every commit.

### Disk space: build folders (read before making a worktree)

One Rust build folder (`target`) of this repo grows to 30-95 GB, and the owner's F: drive filled twice (Nov 14 and
Nov 16, 2026) from threads each keeping their own. The rules:

- **Default: no worktree.** Build in the main folder, so its one `studio\target` is shared. (One shared
  `CARGO_TARGET_DIR` for several checkouts building at the same time gave stale-crate errors, so sharing is only for
  one checkout.)
- **If a thread needs its own checkout**, make it as a git worktree at `.wt\<name>` (git-excluded) and point its
  builds at `.wt\<name>-target`: `$env:CARGO_TARGET_DIR = "<repo>\.wt\<name>-target"`, and
  `$env:CARGO_PROFILE_DEV_DEBUG = "line-tables-only"` to roughly halve its debug build. Never put clones, worktrees or
  `target-*` folders anywhere else (not next to the repo, not in `studio\`), so the cleanup script finds them.
- **At most three own build folders at once.** Before making one, run the cleanup script's report and check free
  space on F: (keep at least 150 GB free).
- **When the work is merged and pushed, clean up before ending the thread:**
  `powershell -ExecutionPolicy Bypass -File studio\scripts\clean-builds.ps1 -Apply`. It lists every checkout with
  its size; it deletes only checkouts that are clean, pushed and merged into the build branch, and never one a program
  is running from. `-TrimMain` also drops the main folder's debug build when nothing uses it. Without `-Apply` it only
  reports.
- Keep `studio\reference\.cache` (pinned test data, slow to remake); the script never touches `studio\reference`.

## The TARGET DUMMY (developer fighter, Nov 18)

Engine 2 was scrapped on Nov 18 (the owner's call: Engine 1's look and characters stay; only cooler effects were ever
wanted, to be shown visually before they are built). The one thing kept from it is the idea of a **TARGET DUMMY**:
a straw training dummy that never attacks, drifts round the ring and can still be knocked out, for example renders of
another fighter's moves. It is in the roster (`bf-content/data/roster_dev.json`, `fighters::DEV`) so a fight file can
name it, but never offered in the app. Its weapon and abilities are kind `dummy` (`bf_core::roster::DUMMY`), which the
engine lets in and skips. Example: `ballfight render fights/dev/trumpet_vs_target_dummy.toml --out <folder>`. Its
fights never "fit the series" (no lead changes); that is expected, and the render's own checks pass.

## The fight rework: ground rules (Dec 8)

The owner is reworking the fighters one by one (character, fighting style, attacks; fighters that move with intent
and look powerful). Before the first fighter, the ground rules every fight follows were built. Design and the
owner's picks: `2026-12-08-fight-rework-ground-rules-design.md`; plan: `2026-12-08-fight-rework-ground-rules-plan.md`;
what was measured: `fight-rework-measurements.md`.

- **The switch.** A fight follows the ground rules only when its fight file has `rework = 1` or `rework = 2` under
  `[pair_rules]` (`Rules::reworked()`, `FightFile::reworked()`, `Recording::reworked()`). The number is the **edition**
  of the rules: 1 is how they were built on Dec 8, 2 is the review's fixes of Dec 16 (below). A fight started in the
  app gets the newest (`bf_core::fightfile::REWORK`; `bf-app/src/engine/convert.rs`, `rework_rules`); a fight opened
  from its own file keeps what it has, so every older fight replays to the bit.
  `forms = [n, n]` beside it says which form of each fighter fights: 1 is the starter brain, 2 and up are a
  fighter's reworks. `bf_sim::brain::starter::latest_form(name)` is what a new fight gets. **A form is frozen
  once it is merged**: a rework adds a form, it never edits an older one. **An edition is frozen once it is
  installed**: a fix that changes how a fight goes is asked for with `f.rules.edition() >= n`, under the next number
  when the newest one is out already. The picture and the sound are the same in every edition.
- **Saved and rendered fights may change (the owner's rule, Dec 16).** "Saved fights do not have to play the same as
  before", and: "Moving forward, after an update, it's okay for previously rendered fights to not replay the same." So
  from now on a fix does not need an edition or a form of its own only to keep older fights replaying. Our own caution,
  not a rule of his: a fight that he picked and that still waits in the queue had better stay the fight he picked, and
  an edition is how it stays that (the Autopilot finds the fights on its wall again after an update by itself).
- **The brain** is `bf-sim/src/brain/`: `mod.rs` (footwork: a fighter turns and changes pace, weight classes, the
  aim that leads a steering enemy, `lead`), `blocks.rs` (the kit: hunt, keep a distance, circle, cut off, herd to
  the ropes, wind up and charge with a barge), `pacing.rs` (the shape of a fight: exchanges, heavy hits send the
  victim flying, rope slams, follow-ups, the fight heats up, no dead air, a special is set up, every strength has
  a cost), `tells.rs` (an attack is announced before it lands; a dodge reads it), `starter.rs` (form 1 of all 48:
  one table row a fighter), `tests.rs`. Events it adds to a recording: `tell`, `setup`, `dash`, `dodge`, `barge`,
  `rope_slam` (and hits of kind `rope_slam`; `slam` is the older slam ability's).
- **1000 hit points.** The engine keeps its units (100). Everything a person sees in a rework fight is times ten:
  `FightFile::hp_shown()`, `PictureCtx::hp_x` (the HUD, the ball tags, the damage numbers), the Seeds screen and
  the beat sheet's wording (`BeatSheet::hp_x`). The fighters' cards count the same way ("below 250 HP"): a new fight
  is always one of the rework's. A rework rewrites its fighter's card too (a test holds every card to the 250).
- **The picture** of the new events is `bf-picture/src/bold/rework.rs` (bold look only): wind-up rings and aim
  line, dash lane, dodge chips, barge burst, the rope-slam star. A banner of a move that was set up counts in.
- **Tools.** `ballfight pairs` fights everyone against everyone and prints, per fighter, how its fights go
  (`--classic` for today's fights, `--only NAME`, `--dmg 0.45` for fights of a normal length). `ballfight pairs
  --dummy` is the target check: the TARGET DUMMY now has six behaviours, picked by its form (1 still, 2 straight,
  3 strafing, 4 charging, 5 keep-away, 6 dodging: `forms = [1, 4]`), and the tool prints a fighter's hits against
  each. `ballfight specials` listens to every special move and lists the silent ones. `studio/tools/rework/clips.py`
  renders short real-app clips from a list of jobs (pair, seed, forms, seconds) for the fighter pages.
- **How a fighter is reworked** (the owner's standing asks): one fighter at a time, a brainstorm page with many
  attack ideas, every example a real app render, shown against all six dummy behaviours; every special move plays
  noise or notes (check with `ballfight specials --only NAME`); then the build adds that fighter's form 2 (its own
  brain file beside `starter.rs`, its attacks behind the form), raises `latest_form` for it, and the balance is
  checked again (`ballfight pairs --only NAME`). Weak attacks are not tuned through the starter rows.
- Not built: GM10 (slip out of a corner); no pile-ups were measured.

**What edition 2 changed** (the code review of Dec 16; tests in `bf-sim/tests/second_edition.rs` and
`brain/tests.rs`). These were faults of edition 1, which keeps them so that its fights replay:

- The charge a starter makes after dead air worked once a fight. From the second time on the fighter was left
  circling at a walk until the K.O. (`brain/blocks.rs`, `charge`; one fight in ten).
- A special whose time came while another special of the same fighter was still going was announced, used up, and did
  nothing: three in ten of the FLUTE's, HORN's and VIOLIN's, and some of the PICCOLO's, BASS GUITAR's, TENOR SAX's and
  OPHICLEIDE's. It now waits for a later beat (`abilities::in_the_way`). **A new fighter whose specials cannot run at
  the same time adds its row there.**
- A shockwave passed through an enemy that ran in on it, one in eight of them (`abilities/wave.rs`).
- A walking CONTRABASS stamped on an enemy held at the ropes until the K.O., up to 20 s. After a bar it steps back
  (`kinds/walk.rs`, `gives_room`).
- A CONTRABASSOON wedged between its own pipe and the enemy never got its footing back (`brain::in_control`).
- A TUBA went on with its OOMPAH charges in the air over its enemy during SUBSONIC (`brain/tuba.rs`).
- A fighter that cannot move away was pressed out through the ropes by the one that another step drives into it, and
  stayed there: a BASS SAX planted for its TILT by a walking, marching or rolling enemy, whoever an OPHICLEIDE's
  CONSTRICT caught mid-hop or at anchor by the serpent's head (`kinds/bumpers.rs`, `clash_planted`;
  `kinds/serpent.rs`, `clash_bound`; one fight in 700). The fights of before the rework have it too, and keep it.

Wins at even handicaps (`ballfight pairs --dmg 0.45 --seeds 10`), edition 1 and 2: HORN 59 and 69%, VIOLIN 64 and 71%,
CONTRABASS 55 and 63%, DRUMS 67 and 86%, BASSOON 43 and 35%, TIMPANI 38 and 32%; everybody else moved by 5 points or
fewer. The app balances every new pairing by itself.

### The Tuba, the first reworked fighter (Dec 9)

Design and the owner's picks: `2026-12-08-tuba-rework-design.md`. `latest_form("TUBA")` is 2, so a new fight in the
app gets the reworked Tuba; a fight with `forms = [1, n]`, or without `rework`, is the Tuba it always was.

- **The engine** is `bf-sim/src/brain/tuba.rs` (tests in `brain/tuba/tests.rs`): the bouncer and heavyweight, the
  two-beat breath with its 40 degree cone, the gust, the rampage (OOMPAH), the brass pen (BRASS WALL) and the belly
  flop (SUBSONIC). It takes the swallow's beat and step (`schedule.rs`), the three abilities (`abilities/mod.rs`,
  `tuba::fire`) and the footwork (`starter.rs`, `tuba::want`) only when `tuba::on` says so. Its damage numbers are
  its own constants at the top of the file, not the roster's (the roster's are form 1's).
- **The big impact** of a spit (`hit` of kind `cannon`) lands on the rope the enemy is thrown at. With no room for a
  ball between the Tuba and that rope, `spit` writes the `rope` event and the hit at once and sends the enemy off
  that rope past the Tuba; the far rope is then an ordinary bounce. (Before, the heavy-hit knock "away from the
  attacker" flipped a rope-hugging enemy across the ring and the impact landed on the far rope.)
- **The picture** is `bf-content/src/fighters/tuba/form2.rs` (balls and floor) and `form2_ink.rs` (what stands in
  the ring, the crisp marks), bold look only, every hook behind `TubaLook::form2` (read from the recording's
  `rework` and `forms` rules). **The sound** is `TubaSound::form2` in `sound.rs`, behind the same test.
- **Balance (ground rule 9).** `ballfight pairs --only TUBA --dmg 0.45`: it wins 63% of its fights against the other
  45 (the starter Tuba won 51%, the classic one 26%), with the try-out damage numbers times 0.85. Against the six
  rivals of its page (Trumpet, Violin, Piccolo, Bass Drum, Clarinet, Harp) that is 22 of 120: those six are hard
  match-ups for it, and tuning to half against them put it at 81% roster-wide.
- **Tools now fight a fighter in its newest form**: `ballfight pairs` (both corners) and `ballfight lab` (see below).

### The Euphonium, the second reworked fighter (Dec 9)

Design and the owner's picks: `2026-12-09-euphonium-rework-design.md`. `latest_form("EUPHONIUM")` is 2, so a new
fight in the app gets the reworked Euphonium; a fight with `forms = [1, n]`, or without `rework`, is the Euphonium
it always was.

- **The engine** is `bf-sim/src/brain/euphonium.rs` (tests in `brain/euphonium/tests.rs`): the parade march, one
  big shell every two beats whose mark creeps after the enemy and locks half a beat before it lands, point blank,
  the craters, the marching band (MARCHING ORDERS), the switch (IDENTITY CRISIS) and the big one (NOT A TUBA). It
  takes the mortar's turn and a step of its own (`schedule.rs`), the three abilities (`abilities/mod.rs`,
  `euphonium::fire`) and the footwork (`starter.rs`, `euphonium::want`) only when `euphonium::on` says so. Every
  shell is one of the mortar's own, so `mortar` and `shell` events are as in form 1; an `fx_shell` event gives the
  picture each shell's size. Every number is a constant at the top of the file, not the roster's (the roster's are
  form 1's).
- **The picture** is `bf-content/src/fighters/euphonium/form2.rs` (what the files share), `form2_comic.rs` (the
  standard attack in the comic-book look Aedan picked on Dec 11, code EV1: a brass cannonball, a dashed target
  that snaps to a red ring at the lock, a BOOM star over the hit flash, cel-shaded pools that set to a stain, a
  comic flame for the point-blank blast; floor shapes in `canvas_overlay`, the star in `after_post`),
  `form2_moves.rs` (the full parade, the great bell and the victory parade) and `form2_switch.rs` (the brass
  tubing with its three valves, and the high outlined bomb), bold look only, every hook behind
  `EuphoniumLook::form2` (read from the recording's `rework` and `forms` rules). Aedan's Dec 11 picks on top of
  EV1: EC2 (the euphonium fills more of its ball in bright brass, `sprite_k` and `ball_lit`; its bell leans toward
  the next mark through the sprite's roll, `comic_lean`, in 4-degree steps so the sprite cache stays small; the
  ball kicks back and squashes as a shell leaves, `comic_kick` from `bold_state`), EC7 (the specials in the same
  comic look: flat tones and ink edges, every floor mark hard-edged in `canvas_overlay` instead of the soft floor
  light, a BONG star over everything where the great bell lands) and EC8 (after a K.O. win the band falls in
  behind it for a lap of the ring with ticker tape and notes from the bell: `parade_state` moves the winner in
  `Phase::Tail`, back to the engine's glide home by `gl`). **Form 3** (Dec 11, Aedan: the point blank "doesn't
  really fit the kit. Just make it shoot close to itself") is form 2 without point blank (`brain::euphonium::FORM`
  = 3, `FORM_2` kept frozen so form 2 fights replay the same): an enemy in touch gets the shell, landing beside
  the Euphonium. Picture and sound draw forms 2 and 3 alike. `pairs --only EUPHONIUM --dmg 0.45 --seeds 6`: 66% of
  its K.O. fights won (form 2: 60%), 28% with no K.O.
  **The sound** is `EuphoniumSound::form2` in `sound.rs`, behind the same test.
- **Balance (ground rule 9).** `ballfight pairs --only EUPHONIUM --dmg 0.45`: it wins 60% of its K.O. fights
  against the other 45 (31% of its fights end without a K.O.), with the try-out damage numbers times 0.42 (`TUNE`;
  untuned it won 96%). Pairings are lopsided either way: fighters that do not sidestep the locked mark take most
  shells and lose, and fighters that cling to it turn every shot into a point-blank blast and win. Against the six
  rivals of its page (Trumpet, Violin, Piccolo, Bass Drum, Clarinet, Harp) it wins 32 of 120.
- **The Clarinet** wins all of its fights against it at even handicaps: it stays in touch, so about 30 of the
  Euphonium's shots a fight are point-blank blasts and only 5 are shells. Damage alone evens that pairing only by
  making the blast worth more than the shell (shell x0.25, blast x0.9, the rest x0.42: 57% roster-wide, the
  Clarinet 5 of 12, but 45% of fights without a K.O.), which was not done.

### The Flute, the third reworked fighter (Dec 9)

Design and the owner's picks: `2026-12-09-flute-rework-design.md`. `latest_form("FLUTE")` is 2, so a new fight in
the app gets the reworked Flute; a fight with `forms = [1, n]`, or without `rework`, is the Flute it always was.

- **The engine** is `bf-sim/src/brain/flute.rs` (tests in `brain/flute/tests.rs`): the trapper, the strike that
  rears for a beat and locks its lane a third of a beat before it goes, thrown baskets, the bodyguard, the
  blowpipe (FLUTTER TONGUE), the dance (SNAKE DANCE) and the king cobra (PICCOLO). It takes the striker's beat
  (basket drops), its sixteenth grid (in place of the nips) and a step after the striker's own (`schedule.rs`), the
  three abilities (`abilities/mod.rs`, `flute::fire`) and the footwork (`starter.rs`, `flute::want`) only when
  `flute::on` says so. The cobras stay the striker's own baskets, so `basket` and `strike` events are as in form
  1 and the look finds them as before; what is new goes out as the events listed at the top of the file. Every
  number is a constant there, not the roster's (the roster's are form 1's).
- **The picture** is `bf-content/src/fighters/flute/snake.rs` (the charmed cobra: a posed body with coils, sway,
  hood, rear, strike and wobble; the king is the same snake made big in steel and gold), `form2.rs` (which fight
  is a form 2 fight, the snakes in place of the starter's cobras, the floor's shadows) and `form2_ink.rs` (the
  crisp marks: the shadow that goes first and the fang marks, the tumbling basket, the turban bodyguard, the
  snake darts, the dance's ribbons, the emperor's entrance), bold look only, every hook behind `FluteLook::form2`
  (read from the recording's `rework` and `forms` rules). The bodyguard is drawn in the cobras' own steel blue
  with their dark bands and outline (the owner's call; it was emerald on the try-out page). **The sound** is
  `FluteSound::form2` in `sound.rs`, behind the same test. The card's texts are in `cards.rs`.
- **Balance (ground rule 9).** `ballfight pairs --only FLUTE --dmg 0.45 --seeds 6`: it wins 59% of its K.O. fights
  against the other 45 with the try-out damage numbers times 0.45 (`TUNE`; untuned it won 96%). About half of
  those test fights end without a K.O. (51%; 28% at x0.5, where it wins 74%): at this scale it needs most of a
  minute to take 1000 HP, and so do most opponents against a Flute that circles out of reach. Most pairings are
  one-sided either way. Against the six rivals of its page, 20 fights each from the left corner: Bass Drum 12 wins
  of 12 K.O.s, Piccolo 2 of 2, Trumpet 0 of 2, Violin 0 of 1, Clarinet 0 of 19, Harp 0 of 20.
- **The king cobra** needs the Flute under 250 HP, so it shows in about a third of its fights at this balance
  (32% over 270 fights; under one in ten untuned).
- **The Clarinet, the Harp, the Horn, the Trombone, the Bass Clarinet, the Contrabassoon and the Organ** win
  every fight against it that ends: they reach further than a cobra or stay on top of the Flute. Damage alone
  evens those pairings only near the untuned numbers, where it beats nearly everyone else.

### The Sub-contrabass Sax, the first fighter born reworked (Dec 9)

Design and the owner's picks: `2026-12-09-sub-contrabass-sax-design.md`. A new fighter (the 47th), made on the
workbench as a developer fighter and then given its roster place. It has one form: everything it does is its brain
file, in any fight it is in (only its footwork waits for a rework fight).

- **The engine** is `bf-sim/src/brain/subsax.rs` (tests in `brain/subsax/tests.rs`): 26 HERTZ (four wavefronts in a
  cone, started on every fourth beat) and TIMBER (the horn falls along a locked lane on an enemy inside 2.5), the
  giant steps whose footfalls stomp, the ropes that hum after its notes, 13 METRES (the floor shakes everywhere but
  the calm patch round it), WORLD RECORD (it grows) and 164 YEARS (a lane is drawn, turns and is built, under 250
  HP). Its roster kinds (`hertz`, `far`, `record`, `years`) carry only names, so the app, the HUD and the tools know
  it; every number is a constant at the top of the brain file, and `BALANCE` there scales all its hits.
- **The picture** is `bf-content/src/fighters/sub_contrabass_sax/`: `look.rs` orders the drawing, `attacks.rs` and
  `specials.rs` draw the seven picked looks (Black tide, Demolition, Shock rings, Red hot ropes, Subwoofer, Tape
  measure, and the assembly on the blueprint floor), `shared.rs` holds their tools. Its ball is pitch black, so its
  look gives a lighter tone for its name, HP bar and VS-card name (`Look::hud_colour`, a hook any dark fighter can
  use). **The sound** is `sound.rs` (a low note or noise for every move) on its own voice, `voice.rs`: Sx1 on the reed
  engine, the bass sax's cone twice as long, in tune from its 26 Hz A flat up.
- **The app's corner card** cannot fit its 14-letter first word at 21 tall, so `screens/matchup.rs` writes the name
  as "SUB-CONTRA" over "BASS SAX" (`HAND_SPLITS`).
- **Balance.** `ballfight pairs --only "SUB-CONTRABASS SAX" --dmg 0.45 --seeds 3`: 56% against the other 46 with
  every hit at 0.7 of its try-out number (84% at 1.0). The match-ups swing hard: at 0.7 it loses all six fights to
  13 fighters and wins all six against 16. It never beats BASS DRUM, CLARINET, HORN or TROMBONE at any scale tried:
  they fight on top of it, where only TIMBER reaches.

### The Soprillo Sax, the second fighter born reworked (Dec 9)

Design and the owner's picks: `2026-12-09-soprillo-sax-design.md`. A new fighter (the 48th), made on the workbench
as a developer fighter and then given its roster place, the same way as the Sub-contrabass Sax. It has one form:
everything it does is its brain file, in any fight it is in (only its footwork waits for a rework fight).

- **The engine** is `bf-sim/src/brain/soprillo.rs` (tests in `brain/soprillo/tests.rs`): RUN RINGS (it laps the
  enemy, the line it draws is a fence, a closed ring snaps shut), the flyweight footwork with the teleport (once in
  four beats it stands on the far side of the enemy, cut on the way, only where it lands inside the ropes with the
  enemy on its way), the rope that fires it back after a hard knock, YOUR OWN SIZE (the enemy is 0.6 of its size for
  eight beats and hits like it), SMALL WORLD (the ropes close to 1.85 for eight beats, live, and it circles inside
  them a lap a beat) and 33 CENTIMETRES (a speck at 52 units a second, dozens of bounces, a mark a pass, one tally
  hit at the end, under 250 HP). Its roster kinds (`rings`, `shrink`, `world`, `tiny`) carry only names; every
  number is a constant at the top of the brain file.
- **The picture** is `bf-content/src/fighters/soprillo_sax/`: `look.rs` orders the drawing, `attacks.rs` draws RUN
  RINGS as a live wire, the teleport's row of afterimages and the comet off the rope, `specials.rs` the glass jar,
  the lights out with its laps, and the long exposure. A look that shows motion is drawn from where the fighter
  really was and is (the teleport's `fx_blink` carries both ends), never at fixed offsets from a hit. **The sound**
  is `sound.rs` on its own voice, `voice.rs`: So1 on the reed engine, the soprano's cone at half the length, in tune
  from its A flat at 415 Hz to the B flat two octaves up; the level table marks it piercing, so its highs are tamed.
- **Balance.** Almost nobody can hit it, so scaling its hits alone only makes fights that never end (hits at 0.6:
  63% wins, 47% of the test fights without a K.O.). It is frail instead: every hit on it counts double (`FRAIL`,
  through the ball's `guard`), and its own hits are at 0.9 (`BALANCE`). `ballfight pairs --only "SOPRILLO SAX" --dmg
  0.45 --seeds 3`: 59% against the other 47 with 4% unfinished (92% untuned). It never beats BASS CLARINET, DRUMS,
  HARP, HORN, OPHICLEIDE, ORGAN, SOUSAPHONE, TROMBONE or TRUMPET: they reach it wherever it runs, and HORN, HARP and
  TROMBONE end it in 8 to 16 seconds at that test scale.
- **The Classic sound lock** pairs each fighter without a theme fight with the next name of the list, so the
  Sub-contrabass Sax's line became SUB-CONTRABASS SAX v SOPRILLO SAX when the Soprillo arrived.

### The Bass Trumpet, the third fighter born reworked (Dec 10 to 13)

The owner's picks, one move at a time from rough sketches to real clips in four themes: CH13 the hammer throw (the
blade bounces off them and spins back, faster at his ask), VK1 the riders, SL2 one big charge, AV1 splitting the
anvil, all four in ember (CH13E, VK1E, SL2E, AV1E). A new fighter (the 49th), built on the workbench as a developer
fighter and then given its roster place; it has one form, everything it does is its brain file.

- **The engine** is `bf-sim/src/brain/btrumpet.rs` with `btrumpet/ride.rs`, `charge.rs` and `anvil.rs` (tests in
  `btrumpet/tests.rs`): HAMMER THROW (the blade spins round it on a chain, faster on each of the motif's notes; at
  full spin it is thrown straight at the enemy, bounces off them or a rope, and is reeled back in; a spinning blade
  that meets them cuts and spins back the other way), VALKYRIE RIDE (four burning riders cross the ring rope to rope,
  each lane aimed through the enemy and announced as a tell), SHIELD CHARGE (four shields whirl up as it backs away,
  lock in front, and it charges once, its biggest hit) and SPLITTING THE ANVIL (under 250 HP: an anvil drops in
  front of it, one blow of the blade splits it, three cracks of fire run at them and burst; only one burst lands).
  Its roster kinds (`hammer_throw`, `valkyrie_ride`, `shield_charge`, `split_anvil`) carry only names; every number
  is a constant in the brain files. The picture and the sound work everything out from the moves' own events
  (`bt_*`, `bk_*`, `bs_*`, `ba_*`, listed at the top of each file).
- **The picture** is `bf-content/src/fighters/bass_trumpet/`: `lab.rs` draws the chain and the red-hot blade, `ride.rs`
  the riders, `charge.rs` the shields, `anvil.rs` the anvil and the cracks; the lab's other themes were removed when
  ember was picked (the frames stayed byte-identical). **The sound** is `sound.rs` on its own voice, `voice.rs`: Bt1 on
  the brass engine, the trombone's length of tube on four rotary valves with a trumpet's narrower bore and small
  bell, brighter than the trombone (`brass.rs` tests both), in tune across its register 40 to 70.
- **Balance.** Untuned it won 98%: its footwork keeps most enemies outside the spinning blade and the blade cuts any
  that come in, so scaling its hits alone only made fights that never end (x0.5: 72%, half without a K.O.). Its hits
  keep four fifths of the try-out's numbers (`TUNE`) and it is frail, every hit on it counting 1.75 times (`FRAIL`,
  through the ball's `guard`). `ballfight pairs --only "BASS TRUMPET" --dmg 0.45 --seeds 12`: 62% with every fight
  ending in a K.O., at 34 s on average. CONTRABASSOON, HORN, SOPRILLO SAX and TROMBONE beat it every time, HARP and
  VIOLA nearly always.
- **The Classic sound lock** gained BASS TRUMPET v PIANO (the list wraps round to its first name); since the Voice
  arrived it is BASS TRUMPET v VOICE.

### The Voice, the fourth fighter born reworked (Dec 17 to 18)

What a voice fighter would even be came first (round 0, 23 forms): the owner picked VF2 without its speakers, a pale
rose ball with a stage mic standing in it. Then one move at a time from rough sketches to real clips: VM26 karaoke
for the standard attack, SO12 backing singers made BV7 doo-wop, VH6 do re mi made DR4 word steps, VL27 the mic drop
made MIC30 (the earthquake, kept as MIC DROP at his ask, the mic falling from higher, its word MIC DROP!), all four in
karaoke neon (VM26K, BV7K, DR4K, MIC30). A new fighter (the 50th), built on the workbench as a developer fighter and
then given its roster place; it has one form, everything it does is its brain file.

- **The engine** is `bf-sim/src/brain/voice.rs` with `voice/doowop.rs`, `steps.rs` and `quake.rs`: KARAOKE (a line
  of seven lyric words lies on the floor round the enemy; it hops along them one a beat, each word it lands on lights
  and burns whoever stands on it, and the jump onto the big last word comes down as a slam), DOO-WOP (three backing
  singers slide in behind it and fire DOO and WOP at the enemy, then beam SH-BOOM! onto it together), WORD STEPS (it
  sings up the scale and each note raises a word block under the enemy, a step higher each time, until the high DO!
  bursts them and the enemy falls) and MIC DROP (under 250 HP: the mic jumps out of the ball, follows the enemy from
  above and drops on it so hard the picture shakes, and the enemy bounces, hurt on every landing). It is a hopper: it
  never walks, and the karaoke rests while a special runs; the three specials go one at a time. Its roster kinds
  (`karaoke`, `doo_wop`, `word_steps`, `earthquake`) carry only names; every number is a constant in the brain files,
  and the picture and the sound work everything out from the moves' own events (`vk_*`, `vd_*`, `vw_*`, `vq_*`,
  listed at the top of each file).
- **The picture** is `bf-content/src/fighters/voice/`: `lab.rs` draws the lyric plates and their neon, `lab/doowop.rs`
  the singers, `lab/steps.rs` the stair, `lab/quake.rs` the falling mic, the shake and the seismograph; the try-out's
  other themes were removed when neon was picked (the frames and the soundtrack stayed byte-identical). Its VS-card
  panel is rows of leaning stage mics (`shared/panels.rs`).
- **The sound.** The moves sing their words (`sing.rs`, with the karaoke machine's echo); its instrument is its own,
  `singer.rs` on a new family engine, the sung engine of Voice Engine 2 (`bf-sound/src/voice/engine2/sung.rs`, Vo1:
  the folds' buzz shaped by five vowel formants and the singer's ring, with every technique a singer has, Falsetto,
  Belt, Hum and Fry new in `Technique`), built without a listening round and waiting for the owner's ear. Its Composer
  2 sheet is `composer2/idiom/sung.rs` (it sings a lead line over DOO-WOP and rests through WORD STEPS and MIC DROP).
- **Balance.** Untuned it won 95%: its lyric line reaches further than most can get out of. Its hits keep the
  try-out's numbers and it is frail, every hit on it counting 1.75 times (`FRAIL`, through the ball's `guard`).
  `ballfight pairs --only VOICE --dmg 0.45 --seeds 12`: 64%, 3% without a K.O., the K.O. at 33 s on average. ALTO
  SAX, BASS DRUM, CLARINET, CONTRABASS, FLUTE, HORN, PICCOLO, SNARE DRUM and VIOLIN beat it every time.
- **Bar Fight.** Its kit is its four Boxing moves on the page (the 50th kit, Dec 22): the Karaoke line hops up to the
  target word by word and the big word slams there (`Steps`, a small area), and its specials are DOO-WOP (LV2, three
  shots, one a beat), WORD STEPS (LV3, a trap) and MIC DROP (the low special, a crash). Its shots are little lyric
  plates (`Glyph::Lyric`, `bf-picture/src/page/looks.rs`). Its power, 0.998, was tuned alone: a win share of 0.502
  against the other 49 at the default setting.
- **The Classic sound lock** gained BASS TRUMPET v VOICE (the Bass Trumpet's partner moved from the PIANO to it).

### The Bass Recorder, the fifth fighter born reworked (Dec 22)

One of the ten fighters the owner asked for on Dec 22 without pick rounds: each thread held its own brainstorm between
subagents and built right up to the merge. Four designers picked the pun in the instrument's name: "to record" is to learn by
heart, so it tapes whatever its enemy does and plays it back at them, always to the one tune everybody learned on a recorder
(Hot Cross Buns). The design and what the critics changed: `docs/studio/2026-12-22-bass-recorder-design.md`. Boxing only.

- **The engine** is `bf-sim/src/brain/recorder.rs` with `recorder/stuck.rs`, `edit.rs` and `hits.rs`: PLAYBACK (the
  enemy's own last path stands on the floor as a ribbon of tape; a double of the enemy, wound out of it, runs along the path
  and lands on the tune's *do*, a smaller one on *re* from level 2 and a tiny one on *mi* from level 3; in the third bar the double stays
  and slaps its owner eight times), STUCK ON REPEAT (a loop of tape between two reels: the same hit four times on the same
  spot, then the belt snaps and lets all the knocks go at once), BAD EDIT (the enemy is cut in two with shears, the halves
  bonk each other out of step and are taped back crooked, and it skips on the next beats) and GREATEST HITS (under 250 HP:
  wound up in tape round a giant pencil, and the three biggest hits of this very fight land again, each at its own
  strength). The tape is fixed when a take leaves and the double turns after its owner only slowly, so a hard turn gets away from it. The specials go one at a time. Its roster kinds (`playback`,
  `stuck_loop`, `bad_edit`, `greatest_hits`) carry only names; every number is a constant in the brain files, and the picture
  and the sound work everything out from the moves' own events (`br_*`, `bl_*`, `be_*`, `bg_*`, listed at the top of each
  file).
  It tapes through the first bar (FIGHT! stands over the ring then) and the tune starts on the second.
- **The picture** is `bf-content/src/fighters/bass_recorder/`: `tape.rs` the shared things (tape on its edge, the pearwood reels, the
  signs carved from a recorder, the doubles in sepia), one file a move, `end.rs` the endings (a win plays the K.O. back beside the
  loser; a loss runs the tape out). While it records, a red REC blinks by its name (`Look::hud_name`, new, nothing for the others). Its
  VS-card panel is rows of turning reels with tape run between them and red lamps (`shared/panels.rs`).
- **The sound.** The tune is in the fight: *mi re do* on the beats the takes land, a missed *do* cracks into a squeak. Its
  instrument is Rc1 on the flute engine, a duct flute (`voice-engine-2-instruments.md`, "The bass recorder"), Flattement and
  Sputato new in `Technique`, built without a listening round and waiting for the owner's ear. Its Composer 2 sheet is in
  `composer2/idiom/flutes.rs` (a low second part under its own tune, resting through the specials).
- **Balance.** Its takes do 10 (100 shown) and it is frail: every hit on it counts 1.62 times (`FRAIL`). `ballfight pairs --only
  "BASS RECORDER" --dmg 0.45 --seeds 12`: 60%, 4% without a K.O., the K.O. at 37 s on average. ALTO SAX, BASS DRUM, HORN, ORGAN,
  SUB-CONTRABASS SAX and TROMBONE beat it every time, TRUMPET and TURNTABLES nearly always.

### The Contra-alto Clarinet, the sixth fighter born reworked (Dec 22)

Another of the ten the owner asked for without pick rounds ("do not wait for me - go all the way up until merging"):
four subagents made and judged the ideas, a fresh critic took the chosen one apart. Design:
`2026-12-22-contra-alto-clarinet-design.md`. The metal contra-alto really is nicknamed the paperclip, so it is the
overlooked office worker who fights with paperclips. One form; everything it does is its brain file.

- **The engine** is `bf-sim/src/brain/contralto.rs` with `contralto/stamp.rs`, `meeting.rs` and `shredder.rs` (tests in
  `contralto/tests.rs`): SEE ATTACHED (it flicks paperclips on the beat; each bites the enemy or the last clip on it, so
  the enemy drags a chain that swings; with three on, it jumps onto the chain's end and sits on it, the enemy runs on,
  the chain goes tight and the enemy is yanked over its head; an enemy that wrestles it while it sits is thrown the same
  way at arm's length), TAKE A NUMBER (a stamp bigger than a ball follows the enemy: No. 1, No. 3, DENIED, and the
  enemy's next special after a DENIED is refused; the fighter stands beside the stamp, so the block never hides it),
  PULLED INTO A MEETING (a box of clips, a horseshoe magnet at a back rope, the enemy flies to it, and the fighter is
  dragged in after; an enemy the box missed gets its clips anyway, two leap off the floor at it, so the magnet has it
  nearly every time) and NO PAPERCLIPS (under 250 HP: the floor becomes paper running into a shredder; the clips on the
  floor and on the enemy are spat out by the teeth, the enemy goes in, comes out as strips, the fighter jams the machine,
  and it coughs the enemy back striped). Its roster kinds (`paperclips`, `take_a_number`, `magnet`, `shredder`) carry only names; every
  number is a constant in the brain files, and the picture and the sound work everything out from the moves' own events
  (`ca_*`, `cs_*`, `cm_*`, `cp_*`, listed at the top of each file).
- **The picture** is `bf-content/src/fighters/contra_alto_clarinet/`: `draw.rs` the pixel kit (clips, paper, stamp
  letters), `clips.rs` the chain, `stamp.rs`, `meeting.rs`, `shredder.rs` (the paper floor is painted into the canvas
  with the canvas's own light, so it reads in every arena; the shredded ball is the enemy's own pixels cut in strips)
  and `finale.rs` (EMPLOYEE OF THE MONTH with its running gag of notes, the pink slip, its own shards, the VS card's
  note). What the K.O. stops does not vanish with it: each move's `finish` lets its machine, magnet or stamp stand
  through the hit-stop and leave. It brought two opt-in look hooks: `canvas_hidden` (its paint covers the floor whole,
  so an arena's floor marks are not dimmed through it) and `hides_shard` (no splinters over the winner's portrait). Its name is the longest of
  all: two lines on the VS card (`names::card_lines`) and CONTRA-ALTO CL. on the HUD (`names::hud`).
- **The sound** is `sound.rs` on its own voice, Ca1 on the reed engine (`reed.rs` tests it between the bass clarinet and
  the contrabass clarinet). Its chain climbs the odd partials of its closed tube, a clip a partial, and the yank brings
  the chord home.
- **Balance.** Its hits are the design's times 1.7 (`TUNE`) and it is frail, every hit on it counting 1.72 times
  (`FRAIL`, through the ball's `guard`). `ballfight pairs --only "CONTRA-ALTO CLARINET" --dmg 0.45 --seeds 12`: 63%, 1%
  without a K.O., the K.O. at 32 s on average.
- **It holds its spot while the chain is taut** and while the enemy is in the air (`Mode::Taut` and `Mode::Yank` keep
  `at`; `contralto::hauls`), and the SYNTH's cables snap against it. The enemy is placed a chain's length from the
  fighter, so whatever drags the fighter towards the enemy drags the enemy along: the SYNTH's cable once ran both out of
  the ring that way. The test is `it_sits_fast_while_the_chain_is_taut`. Its shredder takes the enemy past the ropes on
  purpose, for 2.4 beats, so `tests/all_pairings.rs` allows its enemy 55 frames out there (`TAKES_OUT`), and
  `tests/second_edition.rs` does not count the time the shredder has it (`shredded`).
- **The Classic sound lock** gained BASS RECORDER v CONTRA-ALTO CLARINET (the Bass Recorder's partner moved from the PIANO to it).
  Its line in `golden/classic-windows.txt` was written on Linux: if `classic_golden` asks for another on the PC, write that.

### The Cimbasso, the seventh fighter born reworked (Dec 22)

One of the ten fighters the owner asked for on Dec 22 with no pick rounds: its world and moves were chosen by its own
brainstorm (five pitchers, two critics), written down in `2026-12-22-cimbasso-fighter-design.md`. The Cimbasso lives in
two places, the opera pit and the film studio, so what it throws is **scenery**: painted house fronts that fall on the
enemy, and whoever stands where the open window lands is safe. It has one form, everything it does is its brain file.

- **The engine** is `bf-sim/src/brain/cimbasso.rs` with `cimbasso/glass.rs`, `doors.rs` and `house.rs` (tests in
  `cimbasso/tests.rs`). HOUSE DOWN: a front comes up with a clack on the second or fourth beat, the Cimbasso drives it
  ahead of itself, blows, and it lands a beat later on the strong beat: wood hits and throws, the window spares (its
  shutters clap instead). An enemy that slips in close, on its own side of the front, gets the oldest gag there is: it
  breathes IN and the house comes down over both of them, the window round the Cimbasso (`Front::back`). Every fourth
  front hangs half way until a second note, about one in five is lined up to spare, a hard knock topples one the wrong
  way (never two running), and every hit builds a taller house: cottage, town house, saloon, tenement, castle, palace.
  MIND THE GLASS (two stagehands carry a pane across, the enemy goes through it into the ropes and back through the
  second), WRONG DOOR (five doors: batted in at one, out at another, three times, then the last door falls on it) and
  FULL HOUSE (under 250 HP: an opera house goes up storey by storey behind the far ropes and comes down over the whole
  ring; the Cimbasso holds the one lit square). The specials go one at a time and a front that only stands folds away
  for them. That counts both fighters in a mirror match: two Cimbassos that ran at each other would each aim at where
  the other just went and leave the ring within a few steps. A run at an enemy never leaves the ropes; one that stands
  against them is met from beside it (`open_side`). Its roster kinds (`falling_set`, `mind_glass`, `wrong_door`, `full_house`) carry only names; every number is
  a constant in the brain files, and the picture and the sound work from its own events (`cs_*`, `cg_*`, `cd_*`,
  `ch_*`, listed at the top of each file).
- **The picture** is `bf-content/src/fighters/cimbasso/`: `flat.rs` draws any painted board in space with thickness,
  a front and a back, holes and planks that drop away; `art.rs` paints the six houses and their rooms, `fronts.rs`,
  `glass.rs`, `doors.rs` and `theatre.rs` are the four moves, `men.rs` the stagehands, `bits.rs` chips and dust. The
  numbers it shares with the engine are copied in `nums.rs` and held to it by `bf-harness`'s `cimbasso_numbers` test.
  What lies past the ropes breaks off there, and the shadows have a lit edge so that they read on dark floors (Neon
  Grid). Camera facts for scenery: a front that falls up the screen keeps its painted face, one that falls toward the
  camera shows its back (so there is a room painted there), and nothing may fall straight sideways, where it is a line.
- **The sound.** `sound.rs` and `noises.rs` (clack, creak, slam, glass, doors, applause); its instrument is `voice.rs`,
  Ci1 on the brass engine with every technique, built without a listening round, for the owner's ear; `braaam.rs` is
  the film-trailer note under the falls. Its Composer 2 sheet is in `composer2/idiom/brass.rs`.
- **The model** (`scripts/models/cimbasso_model.py`, photos and notes in `reference/models/cimbasso/`) was made from
  seven Commons photos.
- **Balance.** Untuned it won 97%. Its hits are about an eighth weaker and it is frail, every hit on it counting 1.7
  times (`FRAIL`). `ballfight pairs --only CIMBASSO --dmg 0.45 --seeds 12`: 58%, 2% without a K.O., the K.O. at 32 s
  on average. Of its houses about 60% hit, 8% spare, 16% miss and 16% are knocked over the wrong way. BASS DRUM,
  DRUMS, TUBA, TURNTABLES and VIOLIN beat it every time.
- **The Classic sound lock** gained CIMBASSO v PIANO (the list wraps round to its first name).

### The Bass Flute, the eighth fighter born reworked (Dec 22)

The owner asked for ten new fighters at once, each brainstormed by its own thread's subagents instead of with them and
built up to the merge. Turn a bass flute over and it is an umbrella: a silver shaft with a J for a handle, carried by a
polite gentleman in a bowler hat. The design, how it was argued and what was cut:
`docs/studio/2026-12-22-bass-flute-design.md`. Boxing only (the owner's rule of Dec 22 for new fighters).

- **The engine** is `bf-sim/src/brain/bflute.rs` with `bflute/cloud.rs`, `flight.rs` and `storm.rs`: HOOK AND POP (a
  loop of one bar: the J catches the enemy on beat 4 and swings it round, and the canopy pops open in its face on the
  1; a landed pop turns three of the eight panels crimson, a blow on the open canopy one, and with all eight the next
  is the BIG POP), JUST YOU (a private raincloud, the lent umbrella, and one drop as big as a ball), UP AND AWAY (the
  J carries the enemy off over the edge of the picture and back in on the other side, where the umbrella turns inside
  out) and ONE DROP (under 250 HP: eight umbrellas as one wall, sweeping the enemy into both ropes and opening round
  it as a flower). Its specials start on a bar's first beat, one at a time, and end just before one, so the pop is
  always on the 1. Its roster kinds (`umbrella`, `private_cloud`, `up_and_away`, `one_drop`) carry only names; every
  number is a constant in the brain files, and the picture and the sound work everything out from the moves' own
  events (`bf_*`, listed at the top of each file). What the J carries is `Ball::held`.
- **The picture** is `bf-content/src/fighters/bass_flute/` (`mod.rs` says which file is what). The shaft of the umbrella
  is the fighter's own model, turned; the canopy is drawn from eight ribs in space (`kit.rs`), so it can open, tilt,
  turn inside out and show its lining. The beats in `cloud.rs`, `flight.rs` and `storm.rs` are the engine's: change both.
  How high anything is, and that they leave the picture, is only the picture's. On near-black floors puddles and cloud
  take a light edge and the whole wet floor a blue sheen (`dark_floor()`): a wet floor only darkens, and Neon Grid is
  dark already.
- **The sound.** Every noise of its moves is one a flute makes: tongue rams, key slams, jet whistles, whistle tones,
  flutter and breath (`sound.rs`); a new optional hook of the `Sound` trait, `give_way`, lets it take the band down for
  the freeze and the hush. Its instrument is Bf1 on the flute engine (`voice-engine-2-instruments.md`, "The bass
  flute"), built without a listening round and waiting for the owner's ear. Its Composer 2 sheet is in
  `composer2/idiom/flutes.rs`.
- **Balance.** It lands one blow a bar where others land four, so its hits are big (`TUNE` 2.42) and it is frail
  (`FRAIL` 2). `ballfight pairs --only "BASS FLUTE" --dmg 0.45 --seeds 12`: 64%, 0% without a K.O., the K.O. at 37 s
  on average. ALTO SAX, BARI SAX, DRUMS and FLUTE beat it every time, CONTRA-ALTO CLARINET nearly.
- **The Classic sound lock** gained CIMBASSO v BASS FLUTE.

### The Bass Trombone, the ninth fighter born reworked (Dec 22)

Another of the ten without pick rounds. Five designers put the same idea first: in Mozart's Don Giovanni the trombones play
only when the statue of the dead Commendatore speaks. So it is THE STONE GUEST, the politest fighter in the ring, arranging
your funeral while you are still fighting. Two rounds of critics (an artist, a fight designer, a director) took the built fighter
apart. Design and what they changed: `2026-12-22-bass-trombone-design.md`. Boxing only; no classic form.

- **The engine** is `bf-sim/src/brain/btrombone.rs` with `btrombone/wreath.rs`, `monument.rs` and `laugh.rs` (tests in
  `btrombone/tests.rs`): TOMBSTONES (the enemy's own grave slides after it and locks, a curved row of stones shoots up from the
  ball to it, a tap on the smallest, and they fall on each other one at a time, the biggest on beat 3; a tapped row cannot be
  stopped; it grows with the hits it lands), CONDOLENCES. (a stone wreath thrown over the enemy like a quoit wobbles like a coin,
  stops dead, claps flat; quicker the second time, two wreaths from the third), MIND THE STEP. (drums carry the enemy up as a
  statue, the ball shoots the bottom ones out from under it, goes through what is left, and the enemy hangs over nothing for a beat)
  and LAST LAUGH! (under 250 HP, once: a row falls against a hooded giant and it holds, the enemy laughs, the second row
  wakes it, and its hand comes down on a slide for an arm; the enemy lies flat under it). It keeps to the bar line: a
  row that would start in mid bar waits when a special is due by the next one, and `holds` keeps the enemy from starting a special
  while it stares at the hand. Its roster kinds (`tombstone`, `wreath`, `monument`, `last_laugh`) carry only names; every number is a
  constant in the brain files, and the picture and the sound work everything out from the moves' own events (`gs_*`, listed at the
  top of each file).
- **The picture** is `bf-content/src/fighters/bass_trombone/`: `stone.rs` is a small kit of real solids (convex blocks with
  bevels, turned in space, lit by the ring's spotlight, veined, inked, with a true shadow), and everything is made of it: `row.rs`,
  `wreath.rs`, `monument.rs`, `laugh.rs` (giant and hand), `skyline.rs` (a headstone outside the far ropes for every row that
  lands) and `finale.rs` (HERE LIES and the loser's name; its own end is MINE.). `portrait.rs` carves the enemy's own model into the
  stones, `words.rs` cuts words into marble plaques. The VS card's panel is a graveyard whose rows fall and get up again, and a
  hooded figure in the corner opens its eyes once (`shared/panels.rs`). It brought opt-in look hooks to `bf-picture` (the late
  banner of LAST LAUGH!, bodies drawn between the balls), all nothing for the others.
- **The sound** is `sound.rs` on its own voice, Bn1 on the brass engine (`voice-engine-2-instruments.md`), built without a listening
  round and waiting for the owner's ear. The row is a line of tongued low notes a semitone apart, one a stone; the wreath lands on a
  three-part Amen; the drums are a chord built up and taken down; the giant's first row stops short of the low B, which a bass
  trombone has only with its second valve, and the second row has it. What sounds while the band is silent (`Out::Alone`) goes on
  the effects' bus after the hush: the mix sets a fighter's level by how far its own bus stands over the band, so three
  seconds of horn over a silent band had turned it down by up to 5 dB for the rest of the fight. A fighter that hushes the band
  has to do the same.
- **The model** (`scripts/models/bass_trombone_model.py`) names its parts and stops when two that are not joined come within 3 px.
- **Balance.** Its hits are the design's times 1.3 (`TUNE`) and it is frail, every hit on it counting 1.75 times (`FRAIL`).
  `ballfight pairs --only "BASS TROMBONE" --dmg 0.45 --seeds 12`: 61%, 2% without a K.O., the K.O. at 39 s on average. BASS DRUM,
  BASS FLUTE, CLARINET and HARP beat it every time.
- **The Classic sound lock** gained BASS TROMBONE v PIANO (the list wraps round to its first name).

### The Alto Clarinet, the tenth fighter born reworked (Dec 22)

One of the ten fighters the owner asked for on Dec 22 with no pick rounds. A player's place in a band is its "chair",
and wind bands of the 1940s debated taking the alto clarinet's away, so it brought its own: it hits the enemy with a
chair, sits it down in it, and the chair throws it out. ALTO is also what stop signs say in Mexico and Central America, so a
red ALTO! octagon stops the music. The design and its brainstorm: `2026-12-22-alto-clarinet-design.md`. Boxing only.

- **The engine** is `bf-sim/src/brain/alto_clarinet.rs` with `alto_clarinet/chairs.rs`, `reaction.rs` and `first.rs`
  (tests in `alto_clarinet/tests.rs`). TAKE A SEAT: the WHACK on a strong beat, the seat under the enemy a beat later, the
  way out a beat after that. Every WHACK that lands gets it a better seat (`Seat`: folding chair, office chair, recliner, sofa).
  MUSICAL CHAIRS (both run round two chairs; one goes, ALTO! stops the band, and the last chair has two endings, by who
  is nearer), CHAIR REACTION (nine chairs round the ring fall like dominoes, the biggest on the enemy) and FIRST CHAIR
  (under 250 HP: a folding chair as big as the ring snaps shut on the enemy, the band stops, the clarinet plays five
  notes alone, and the enemy is thrown at the phone's glass). One special at a time; everything that holds the enemy
  checks every step that nothing else drives it, and a test holds that against every other fighter. Its roster kinds
  (`seats`, `musical_chairs`, `chair_reaction`, `first_chair`) carry only names; every number is a constant in the
  brain files, and the picture and the sound work from its own events (`ac_*`, listed at the top of each file).
- **The picture** is `bf-content/src/fighters/alto_clarinet/`. Its seats are real low-poly models (`seats.rs`) that
  fold, spin, recline, tumble and open: `mesh.rs` is a small painter of its own, in the ring's camera, with a depth
  buffer, hard-banded chrome and an ink line. A frame's seats are drawn once into a sheet and laid on the picture pixel
  by pixel against its depth, so a ball sits **in** a chair and a leg passes in front of it. `lab.rs` says what is
  where at a time `t` (a file for each special in `lab/`), `scenes.rs` has the two endings, SEAT TAKEN and CHAIR
  REMOVED. Its numbers are the engine's, copied: change both. It is a dark fighter, so it brought one opt-in look hook,
  `wins_colour` (its WINS! and its name on the HUD are a lighter green).
- **The sound.** `sound.rs`: a figure climbs a chord note further for every better seat (3, 5, 7, 8), so the promotion
  is a tune; MUSICAL CHAIRS runs round to *Pop Goes the Weasel*; the solo stops on the leading note, and its victory
  plays the note that was missing. The chairs' own noises stay out of 150 to 1500 Hz, which is the clarinet's. Its
  instrument is Acl1 on the reed engine (Ac1 is the accordion's), built without a listening round, for the owner's ear;
  its Composer 2 sheet is in `composer2/idiom/reeds.rs`.
- **The model** (`scripts/models/alto_clarinet_model.py`, photos and notes in `reference/models/alto_clarinet/`) was
  made from nine Commons photos.
- **Balance.** Two hits a bar and frail, every hit on it counting 2.2 times (`FRAIL`). `ballfight pairs --only "ALTO
  CLARINET" --dmg 0.45 --seeds 12`: 51%, 0% without a K.O., the K.O. at 36 s on average. ALTO SAX, CONTRABASSOON, DRUMS,
  HARP, SOPRILLO SAX, TIMPANI and TROMBONE beat it every time.
- **The Classic sound lock** gained BASS TROMBONE v ALTO CLARINET (the Bass Trombone's partner moved from the PIANO to it).

### The Sarrusophone, the eleventh fighter born reworked (Dec 22)

Another of the ten the owner asked for without pick rounds ("do not wait for me - go all the way up until merging"):
five designers worked three rounds, four of them came to the same idea on their own. Design:
`2026-12-22-sarrusophone-design.md`. Hardly anyone has built the instrument since about 1930, so it is EXTINCT: a T. rex
skeleton with the glass ball in its ribs, whose fight runs the dinosaurs' story backwards (bones, rock, dinosaur). One
form; everything it does is its brain file. Boxing only.

- **The engine** is `bf-sim/src/brain/sarrus.rs` with `sarrus/baby.rs`, `amber.rs` and `meteor.rs` (tests in
  `sarrus/tests.rs`): STOMP STOMP CHOMP (left foot, right foot, a bite on three, and the tail bats the enemy into the
  ropes on four; the tail is the score, two to eight bones: a bite that lands adds one, a solid hit knocks one onto the
  floor to be picked up again; a bite that misses near a rope bites the rope and is fired back; a hard hit in the wind-up
  knocks the skull off; an enemy that slips behind it gets the tail at once), BABY TEETH (an egg, a small skeleton with
  the shell for a hat that hangs on the enemy by its teeth, a tug of war, POP; a bigger one each time), STUCK IN AMBER (a
  drop of amber sets round the enemy, the arms are too short to push it, so the tail bats the block into the ropes, and
  again as it comes back) and METEOR SNACK (under 250 HP: it catches the rock in its jaws, ploughs back under the push,
  crunches it, and it beats in its ribs as a heart while the skin grows back; ROAR, and it is alive to the end, biting
  twice as often). The specials go one at a time and it comes alive once a fight; from level 3 the first amber goes before
  the next egg. The amber takes hold of anybody: a hopper or a walker is plucked out of its step (`pluck`), and a TUBA or
  a CELLO in the block can neither swallow nor hold (`quiet`). Its strides and the tail's throws vary with the fight's own
  dice (`SWAY`, `SHORT`, `WILD`), or every seed of a pair ended alike and the app's Auto-balance could not even it. Its
  roster kinds (`trex`, `hatchling`, `amber`, `meteor`) carry only names; every number is a constant in the brain files,
  and the picture and the sound work everything out from the moves' own events (`sx_*`, listed at the top of each file).
  `brain/pacing.rs`' `HELD` knows its grips.
- **The picture** is `bf-content/src/fighters/sarrusophone/`: a jointed skeleton, not sprites. `rig.rs` turns every bone (a
  tapered rod in three flat tones) with the body and draws them far to near on the little pixel canvas of `canvas.rs`;
  `poses.rs` the key poses, `track.rs` which pose it is in at a time and where its feet stand; `props.rs` prints, dust,
  dropped bones, the loose skull, the comic words; `hatch.rs`, `amber.rs` and `meteor.rs` a special each. The words stand
  under the balls, because the HP rings are drawn over everything. It brought two opt-in look hooks: `before_rings` (its
  body passes in front of the HP rings) and `hud_alias` (its bar reads SARRUSOSAURUS once it is alive). A win: it lays one
  more egg, and what hatches from that one is alive. A loss: the skeleton falls apart, bone by bone. Its VS-card panel is
  a trackway of three-toed prints in layered rock (`shared/panels.rs`).
- **The sound** is `sound.rs` on its own voice, Sr1 on the reed engine (`voice-engine-2-instruments.md`; the rattle of the
  blades, the roar of a loud wave down a metal cone), built without a listening round and waiting for the owner's ear.
  Its tail bones are a xylophone's, as in Saint-Saens' Fossils. Its Composer 2 sheet is in `composer2/idiom/reeds.rs`.
- **Balance.** It is braced against a second broken bar in a row (`BRACED`), or quick fighters would never let it bite, and
  it is frail, every hit on it counting 1.4 times (`FRAIL`). `ballfight pairs --only SARRUSOPHONE --dmg 0.45 --seeds 12`:
  62%, none without a K.O., the K.O. at 33 s on average. ALTO SAX, BASS DRUM, BASS RECORDER, CLARINET,
  CONTRA-ALTO CLARINET, FLUTE, ORGAN and TROMBONE beat it nearly every time.
- **The Classic sound lock** gained SARRUSOPHONE v PIANO; since the Glockenspiel it is SARRUSOPHONE v GLOCKENSPIEL.

### The Glockenspiel, the twelfth fighter born reworked (Dec 22)

Another of the ten the owner asked for without pick rounds: four designers wrote a kit each, criticised each other's and
voted, two critics judged the merged one, and a fresh critic and a fresh code reader went over the first whole video. Design:
`2026-12-22-glockenspiel-design.md`. One small, pretty tap on steel, and something far too big happens to you: a ball with a
mallet (a blue and white barber's pole, a round brass head) that does the deed in all four moves. One form; everything it
does is its brain file. Boxing only.

- **The engine** is `bf-sim/src/brain/glockenspiel.rs` with `glockenspiel/bells.rs`, `joust.rs` and `tower.rs` (tests in
  `glockenspiel/tests.rs`): RICOCHET (steel bars tip up on the cue, it flies off one after the other, mirror-true, a ting on
  each beat, and its mallet strikes the enemy on the downbeat; a phrase comes from the front, from behind after a false
  DODGE, as a rally off two bars, or off every bar still lying there; an enemy that touches ringing steel is stung; one that
  stepped aside is caught off one more bar), MAGIC BELLS (as in Mozart's Magic Flute: three bells put red shoes on the enemy
  that dance it to the ropes, off them, and kick it), JOUST (Munich's town-hall clock: two passes on wind-up horses, the lance
  bends and shatters, LOSES DAILY SINCE 1908) and RING THE BELL (under 250 HP: a glockenspiel on end as a strongman tower; the
  enemy flies up seven notes of the scale and hangs one short, a polite tap brings the bell down on it). The bars are laid by a
  search (`plan`) over where the ball can bounce. It is a hopper that flies its own lines (`Ball::air`), so it never clashes.
- **What it must keep.** One special at a time with four beats between (`BREATH`); a special waits while the enemy cannot be
  taken hold of (`taken`, also while a Euphonium changes places); an enemy nothing can touch is not struck (`gone`); bars never
  lie on each other (`APART`, `LYING`); the enemy sees the last leg early enough to step aside, or not at all (`SEEN`).
- **It has dice of its own, and nobody may keep it from playing.** Until its bars' spots and its hits were drawn from the
  fight's seed (`cue`, `SWING`), 11 of its 57 pairs ended nearly alike on every seed and could not be balanced; now none. A
  special that is due but cannot start holds up one beat only (`hoped`; the Bassoon once froze it for 11 s), a hopping Bassoon
  is caught as it leaves the floor (`hops`), an enemy leaning on it is tapped away (`shove`), and after six beats without a hit
  it digs in (`GRIT`, `FIRM`). Tests: `nobody_keeps_it_from_acting`, `no_two_fights_are_alike`.
- **The picture** is `bf-content/src/fighters/glockenspiel/`: `look.rs` hands each move to its own files (list in `mod.rs`).
  Every picture reads the fight's events; `stick.rs` is the mallet, whose blows are planned from them so the head is on the bar
  or on the enemy in the very frame of the sound. A win: a clock house rises and its rooster crows three times. A loss: the bars
  fall flat, a motif slows down and never lands. The VS-card panel is its own (`panel.rs`), the mallets play a tune on it.
- **The sound** is `sound.rs` and `sound/specials.rs` on its own voice, Gk1 on the struck engine
  (`voice-engine-2-instruments.md`), built without a listening round and waiting for the owner's ear. Its Composer 2 sheet is
  `mallets` in `composer2/idiom/struck.rs`.
- **Balance.** `TUNE` 1.2 (all its damage) and `FRAIL` 2.25 (every hit on it counts that many times; in RING THE BELL half).
  `ballfight pairs --only GLOCKENSPIEL --dmg 0.45 --seeds 12`: 60%, 2% without a K.O., the K.O. at 40 s on average. ALTO SAX,
  BASS DRUM, SOPRILLO SAX, TROMBONE, VIOLIN and VOICE beat it every time, CONTRABASS, FLUTE, HORN, PICCOLO and SUB-CONTRABASS
  SAX nearly; the app's own balance step evens every pair of its.
- **The Classic sound lock** gained SARRUSOPHONE v GLOCKENSPIEL.

### The Bass Oboe, the thirteenth fighter born reworked (Dec 22)

Another of the ten the owner asked for without pick rounds: four designers and a critic, three rounds. Design:
`docs/superpowers/specs/2026-12-22-bass-oboe-fighter-design.md`. Its one famous solo is Holst's *Saturn, the Bringer of
Old Age*, so it ages its enemy: the health the enemy has lost is its age, a year for every hundredth, and at a hundred
it falls to ash. One form; everything it does is its brain file. Boxing only.

- **The engine** is `bf-sim/src/brain/boboe.rs` with `boboe/closing.rs`, `works.rs`, `returns.rs` and `grain.rs` (tests
  beside each): CLOSING TIME (the instrument comes apart into the two hands of a clock, body and crook, which close
  round the enemy a beat at a time: TICK, TOCK, and DONG squeezes it out like a pip; the hands are solid and every touch
  is aimed to land on the grid; a hard hit knocks the clock back, KCOT; from age 60 a clap can catch the beard, and the
  enemy comes back on it a beat later, BOINK), THE WORKS (level 2: the canvas opens on two brass gears, the beard goes
  in tooth by tooth, CRUNCH, and the instrument is the lever that turns them), HAPPY RETURNS (level 3: a birthday cake
  with a candle for every ten years; it blows them out, they relight, and the whole cake goes up) and THE LAST GRAIN
  (under 250 HP: old Saturn's hands put the enemy in an hourglass, turn it, and the last grain falls in silence). The
  specials go one at a time, start on a clap or between two loops, and carry the enemy themselves (`seize`, `carry`,
  `release`); while they do, the enemy's own special waits (`holds`). They wait while the SOPRILLO SAX has the ring
  drawn in (`cramped`). Its steps and throws vary with the fight's own dice (`SWAY`, `SHORT`, `SLANT`, `FLING`,
  `BREATH`, `SLIP`, `ROLL`, `BRITTLE`), so that Auto-balance can even a pairing. Its roster kinds carry only names;
  every number is a constant in the brain files, and the picture and the sound work everything out from the moves' own
  events (`bo_*`, `bow_*`, `bor_*`, `bog_*`).
- **The picture** is `bf-content/src/fighters/bass_oboe/`: `look.rs` hands every hook to the parts `age.rs` (beard,
  cracked glass, dust, ash), `closing.rs` (`clock.rs` draws the hands, `dial.rs` the face), `works.rs` (`pit.rs`),
  `returns.rs` (`cake.rs`, `fire.rs`) and `grain.rs` (`hourglass.rs`, `hands.rs`, `dunes.rs`; the dunes stay on the
  floor to the end). It brought two opt-in look hooks: `takes_ko` (the loser is not burst, it falls to ash and the beard
  stays on the heap) and `squeezes_sprite` (the ball squeezed flat between the wheels). Its VS-card panel is a wall of
  clocks closing on twelve (`shared/panels.rs`). Model: `scripts/models/bass_oboe_model.py`, from six real photos
  (`reference/models/bass_oboe`).
- **The sound** is `sound.rs` and `sound/foley.rs` on its own voice, Hb1 on the reed engine
  (`voice-engine-2-instruments.md`), built without a listening round and waiting for the owner's ear.
- **Balance.** Every hit of its own is multiplied by `TUNE`, every hit on it counts 1.85 times (`FRAIL`). `ballfight
  pairs --only "BASS OBOE" --dmg 0.45 --seeds 12`: 62%, 1% without a K.O., the K.O. at 35 s on average. ALTO SAX, BARI
  SAX, CLARINET, CONTRABASS, EUPHONIUM, FLUTE, HORN, ORGAN, PICCOLO, TROMBONE, VIOLIN and VOICE beat it nearly every
  time.
- **The Classic sound lock** gained BASS OBOE v PIANO; since the Vibraphone it is BASS OBOE v VIBRAPHONE.

### The Vibraphone, the fourteenth fighter born reworked (Dec 22)

Another of the ten the owner asked for without pick rounds: six designers drafted fifteen kits, voted twice and refined
the winner in three rounds. Design: `2026-12-22-vibraphone-design.md`. It is the Sandman, the calmest thing in the ring:
two yarn mallets, a striped nightcap on one of them, wool slippers, and one law, whoever wears the cap is asleep. One
form; everything it does is its brain file. Boxing only.

- **The engine** is `bf-sim/src/brain/vibraphone.rs` with `vibraphone/sheep.rs`, `plate.rs` and `dream.rs` (tests in
  `vibraphone/tests.rs`). SLEEPWALK: a road of metal bars rolls out under the enemy, the cap flies on to it, and it hops down
  the bars asleep, a bar an eighth, into the club, which comes round in three ways (`Swing`: flat, golf, nail). The enemy's
  weapon does not sleep, unless it moves the feet: every solid hit pops a z (`Z_HURT`), and the third wakes it and puts the
  Vibraphone to sleep. It learns from that: until a swing hits, the next sleeper has one z more for every time (`DEEPER`), so an
  enemy that never stops hitting (TROMBONE) wakes twice in a row at most. COUNTING SHEEP: the yarn balls at the ropes are sheep, one a beat on to the enemy's head, and the last
  is a wolf that fetches the enemy to the Vibraphone's feet. VIBE CHECK: the floor is a metal plate, the Vibraphone bows its
  edge from the left post, and only the lines of the sand (the real figures of a square plate, `Figure`) are safe; the enemy runs for
  them (`plate::run`), and misreads one in a few. SWEET DREAMS (under 250 HP): five huge bars under a night sky, and the enemy
  on the end of the stick plays *Shave and a Haircut* with its head; no blow before the last can knock it out. Its roster
  kinds (`sleepwalk`, `counting_sheep`, `vibe_check`, `sweet_dreams`) carry only names; every number is a constant in the brain
  files, and the picture and the sound work from the moves' own events (`vb_*`, `vs_*`, `vp_*`, `vd_*`, listed at the top of each file).
- **Whoever it carries.** `hold` runs after every weapon of a step and puts the sleeper (and, in the plate and the dream, the
  Vibraphone) back where the move has it, so a hopper, a walker or a roller sleeps with its weapon (`Pin::whole`); an
  enemy that is let go catches up with a move of its own no faster than `LEASH`. A CELLO that falls asleep, or gets a
  sheep on its head, lets go (`hands_off`), a special waits while a TUBA draws breath or a CELLO reaches (`reaching`), and a
  mere hold ends no special any more (`torn_off`). Its stroll has its own dice (`mood`). `nobody_stays_asleep` and
  `a_hold_breaks_no_special_off` hold all that.
- **The picture** is `bf-content/src/fighters/vibraphone/`: `act.rs` has the trait `Act`, and each move is one (`road.rs`,
  `sheep.rs`, `plate.rs`, `dream.rs`, `finale.rs`, with their parts in the folders of the same names); `draw.rs` and `sprites.txt` are the
  kit, `hands.rs` the mallets, the cap and the slippers. The plate's sand is a real field of grains that the figure pulls in
  (`plate/sand.rs`), and the dream's ripple bends floor, ropes and balls together (`dream/sky.rs`). Its things keep one
  palette in every arena, with a light rim on dark floors. A win: a spiral turns in its glass and on the floor, WHEN YOU WAKE UP
  YOU WILL WATCH THIS AGAIN. A loss: the shimmer of a dream starts and stops dead, and it lies there in bars, tubes and yarn. It
  brought one opt-in look hook, `shards_behind` (a broken ball's pieces are drawn under the other ball). Its VS-card panel
  is a flock in nightcaps over a row of bars (`shared/panels.rs`).
- **The sound** is `sound.rs` and `sound/` on its own voice, Vb1 on the struck engine (`voice-engine-2-instruments.md`: bars tuned
  1 : 4 : 10, the motor's discs, the pedal, a dragged bend, the bow), built without a listening round and waiting for the owner's
  ear. The walk plays a phrase of the bar's own chord and stops one note short, and the SMACK is that note; the numbers of
  each sheep is lower than the last; the bow's strokes are the plate's own modes; the band stops for the tune. The tune is a
  rude insult in Mexico: `COUNTDOWN` in `sound/dream.rs` is a countdown that can replace it (`TUNE_OF` in the brain's `dream.rs` has
  to change with it). The road's notes are written twice, in `road/lane.rs` and `sound/road.rs`: change both. Its Composer 2 sheet is
  in `composer2/idiom/struck.rs`.
- **The model** (`scripts/models/vibraphone_model.py`, photos and notes in `reference/models/vibraphone/`) was made from nine
  Commons photos.
- **Balance.** Its hits are the design's times 2.65 (`TUNE`) and it is frail, every hit on it counting 1.5 times (`FRAIL`).
  `ballfight pairs --only VIBRAPHONE --dmg 0.45 --seeds 12`: 61%, 2% without a K.O., the K.O. at 40 s on average. CLARINET,
  DRUMS, FLUTE, OBOE, PICCOLO, SNARE DRUM, TROMBONE and TRUMPET beat it (nearly) every time: many quick
  hits wake the sleeper. Nearly every second SWEET DREAMS ends the fight on its last note. No two swings, bites and heaves are
  equally hard (`SWAY`): without those dice Auto-balance found no even handicap against OCTOBASS, SNARE DRUM and TUBA.
- **The Classic sound lock** gained BASS OBOE v VIBRAPHONE (the Bass Oboe's partner moved from the PIANO to it). That line in `golden/classic-windows.txt` was written on Linux: if
  `classic_golden` asks for another on the PC, write that.

### The French Horn, the fourth reworked fighter (Dec 9)

Design and the owner's picks: `2026-12-09-horn-rework-design.md` (RA1 the flamethrower, RS1 the backdraft, RR2 the
rocket rip, RF1 FLASHOVER). `latest_form("HORN")` is 2, so a new fight in the app gets the reworked Horn; a fight
with `forms = [1, n]`, or without `rework`, is the Horn it always was (the echo call).

- **The engine** is `bf-sim/src/brain/horn.rs` (the jet, its footwork and the hooks; tests in `brain/horn/tests.rs`)
  and `brain/horn/specials.rs` (the three specials). It takes the echo kind's sixteenth (`horn::tick` answers
  `true`, so no echo is called), a step after the echo kind's (`schedule.rs`), the three abilities
  (`abilities/mod.rs`; it has no other) and the footwork (`starter.rs`) only when `horn::on` says so. The rocket rip
  sends the round-2 afterburner's events (`burner`, `burner_go`, `fx_jet`, `fx_bank`, `burner_off`, `patch`), so it
  is drawn and heard as the try-out was. Every number is a constant there; `TUNE` scales every damage number.
- **The new name.** Its low move is shown as FLASHOVER from form 2 on: `bf_core::roster::shown_move` gives the
  name, `ability` and `setup` events carry it, the HUD (`ring/hud.rs`, through `Recording::move_shown`), the story's
  low move (`Setup::lows`, the export's and the check's lows), the Music screen's markers
  (`roster::same_move`), the app's card and the composer's move list (`idiom/brass.rs`) all read it. The roster
  name stays FINAL FLICK, so form 1 fights replay with the name they had.
- **The picture** is `bf-content/src/fighters/horn/form2.rs` (the jet, the afterburner's flight for the rocket rip,
  their light, floor and glows) and `form2_sp.rs` (the backdraft, the rocket rip's lanes and FLASHOVER), bold look
  only, drawn from the events alone (a form 1 fight has none of them); the effects kit is `vfx.rs`. **The sound**
  is `HornSound::flame` and `HornSound::specials` in `sound.rs`; the old FINAL FLICK fanfare answers FLASHOVER too,
  as in the clips. The card's texts are in `horn/card.rs`.
- **Proof that it is the code the owner watched:** 240 try-out runs (every opponent, five sets of stage directions,
  2 seeds) dumped with every event on the try-out binary (codes `RA1,RS1,RR2,RF1`) and the merged one (no codes):
  728,021 event lines, none differ but the low move's new name. Two fight files' soundtracks are byte for byte the
  same, and their frames too, but for the HUD line that now reads FLASHOVER.
- **Balance (ground rule 9).** `ballfight pairs --only HORN --dmg 0.45 --seeds 6`: it wins 57% of its K.O. fights
  against the other 47 with the try-out damage numbers times 0.64 (`TUNE`; untuned it won 94%), and 34% of those
  fights end without a K.O. The band is steep (0.7 76%, 0.62 44%, 0.6 34%). Against the six rivals of its page, 20
  fights each from the left corner: Trumpet 4 wins of 20 K.O.s, Violin 18 of 19, Piccolo 14 of 14, Bass Drum 0 of
  20, Clarinet 0 of 20, Harp 13 of 20.
- **The Clarinet** beats every version of the flamethrower: it keeps out of the jet's reach (the Horn deals it
  about 18 a fight), and damage alone does not change that. The Bass Drum, Bari Sax, Contrabassoon, Organ and
  Snare Drum also win nearly every fight against it that ends.
- **FLASHOVER** needs the Horn under 250 HP, so at this balance it shows about once in every two fights (0.45 a
  fight over 282 fights).

### The Violin, the fifth reworked fighter (Dec 9)

Design and the owner's picks: `2026-12-09-violin-rework-design.md` (BA1 the ring is the violin, BP1 the slingshot
for PIZZICATO, BT1 the tremolo storm for TREMOLO, BS1 all four strings for SCREECH). `latest_form("VIOLIN")` is 2,
so a new fight in the app gets the reworked Violin; a fight with `forms = [1, n]`, or without `rework`, is the
Violin it always was (the spinning bow).

- **The engine** is `bf-sim/src/brain/violin.rs` (the stroke, its wave, its footwork and the hooks; tests in
  `brain/violin/tests.rs`) and `brain/violin/specials.rs` (the three specials, state in `f.brain.violin_sp`). It
  takes the blade kind's step (`violin::step` answers `true`, so the bow never spins), the three abilities
  (`abilities/mod.rs`; it has no other) and the footwork (`starter.rs`) only when `violin::on` says so. Every
  number is a constant there; `TUNE` scales every damage number. The try-out codes, the five unpicked standard
  attacks, the six unpicked specials and the crushing wave style (3) are gone.
- **The picture** is `bf-content/src/fighters/violin/form2.rs` (the bow on the rope, the shivering ropes, rosin,
  the waves, their light, floor and glows) and `form2_sp.rs` (the slingshot, the tremolo and the lap and clash, and
  the sideways rope twang through `rope_events`; `rope_press` was only the snapped string's and is gone), bold look
  only, drawn from the `vl_` events alone (a form 1 fight has none). It borrows the Horn's effects kit
  (`horn/vfx.rs`). **The sound** is `ViolinSound::form2` in `sound.rs`. The card's texts are in `violin/card.rs`.
- **Proof that it is the code the owner watched:** 235 try-out runs (every opponent, five sets of stage directions,
  2 seeds) dumped with every event on the try-out binary (codes `BA1,BP1,BT1,BS1`) and the merged one (no codes):
  1,016,913 event lines, none differ. Four fight files (no stage, `@1:6`, `@2:6`, `@low:6`, VIOLIN v TRUMPET seed 3)
  give byte-identical soundtracks and 488 identical frames (every 15th).
- **Balance (ground rule 9).** `ballfight pairs --only VIOLIN --dmg 0.45 --seeds 6`: it wins 62% of its K.O. fights
  against the other 47 with the try-out damage numbers times 0.75 (`TUNE`; untuned it won 93%), but 63% of those
  fights end without a K.O. (it lives on the ropes, out of most fighters' reach, and its average K.O. comes at 51 s).
  The band is steep (0.8 77%, 0.72 48%, 0.7 25%). Against the six rivals of its page, 20 fights each from the left
  corner: Trumpet 6 wins of 6 K.O.s, French Horn 14 of 15, Piccolo 3 of 3, Bass Drum 1 of 13, Clarinet 0 of 2, Harp
  1 of 13.
- **SCREECH** needs the Violin under 250 HP; at this balance it shows in about two fights in five (79 of 188).

### The Piccolo, the sixth reworked fighter (Dec 10)

Design and the owner's picks: `2026-12-10-piccolo-rework-design.md` (PA2 the bank shot, PT4 birdsong for TRILL, PO5
the echo canon for OVER THE BAND, and the owner's own shattered floor for GLASS SHATTER, built as PG6 in its third
version). `latest_form("PICCOLO")` is 2, so a new fight in the app gets the reworked Piccolo; a fight with
`forms = [1, n]`, or without `rework`, is the Piccolo it always was (the needles).

- **The engine** is `bf-sim/src/brain/piccolo.rs` (the bank shot, its footwork and the hooks; tests in
  `brain/piccolo/tests.rs`) and `brain/piccolo/specials.rs` (the three specials; their state is `sp` inside
  `f.brain.piccolo`). It takes the needle kind's step (`schedule.rs` asks `piccolo::step`, and the needle grid asks
  `piccolo::on`), the three abilities (`abilities/mod.rs`; it has no other) and the footwork (`starter.rs`) only
  when `piccolo::on` says so. Every number is a constant there; `TUNE` scales every damage number. The try-out
  codes, the five unpicked standard attacks, both takes' unpicked specials and their shot kinds are gone.
- **The picture** is `bf-content/src/fighters/piccolo/form2.rs` (the aim, the shot, its bounces and hits) and
  `form2_sp.rs` (the birds, the canon's rings, the shattered floor), bold look only, drawn from the `pc_`, `pb_`,
  `pec_` and `pgf_` events alone. **The sound** is `sound_form2.rs` and `sound_form2_sp.rs`.
- **Proof that it is the code the owner watched:** 235 try-out runs (every opponent, five sets of stage directions,
  2 seeds) dumped with every event on the try-out binary (codes `PA2,PT4,PO5,PG6`) and the merged one (no codes):
  959,418 event lines, none differ. Four fight files (no stage, `@1:6`, `@2:6`, `@low:6`, PICCOLO v TRUMPET seed 3)
  give byte-identical soundtracks and 488 identical frames (every 15th).
- **Balance (ground rule 9).** `ballfight pairs --only PICCOLO --dmg 0.45 --seeds 6`: it wins 60% of its K.O. fights
  with the try-out damage numbers times 0.53 (`TUNE`; untuned it won 98%), and 51% of its fights end without a K.O.
  The band is steep (0.55 69%, 0.5 37%). Against the six rivals of its page, 20 fights each from the left corner:
  Trumpet 1 win of 1 K.O., French Horn 8 of 19, Violin 0 of 1, Bass Drum 2 of 17, Clarinet 0 of 20 (it stays out of
  reach: the Piccolo deals 35 a fight), Harp no K.O.

### The Alto Sax, the seventh reworked fighter (Dec 11)

Design and the owner's picks: `2026-12-11-alto-sax-rework-design.md` (AL10N AFTERGLOW, the neon box, in its second
take; AN15P CONSTELLATION for OCTAVE KEY; AU13S SATELLITE for ALTISSIMO; AF19R LAST DANCE for ENCORE). Each move came
from a big sketch batch, then variations, then four themed renders. `latest_form("ALTO SAX")` is 2, so a new fight
in the app gets the reworked Alto; a fight with `forms = [1, n]`, or without `rework`, is the Alto it always was
(the spotlight solo).

- **The engine** is `bf-sim/src/brain/alto.rs` (the afterglow, its footwork and the hooks; tests in
  `brain/alto/tests.rs`) and `brain/alto/{sp,sat,cols}.rs` (the three specials; their state is inside
  `f.brain.alto`). It takes the spotlight's step (`schedule.rs` asks `alto::step`, the spotlight grid asks
  `alto::on`), the three abilities (`abilities/mod.rs`; it has no other) and the footwork (`starter.rs`) only when
  `alto::on` says so. `TUNE` scales every damage number.
- **The names.** The three specials show as CONSTELLATION, SATELLITE and LAST DANCE from form 2 on
  (`bf_core::roster::shown_move`, as the Horn's FLASHOVER); the roster keeps form 1's names.
- **The picture** is `bf-content/src/fighters/alto_sax/form2.rs` (the tubes, the box, the seal) and
  `form2_sky.rs`, `form2_sat.rs`, `form2_cols.rs`, bold look only, drawn from the `al_`, `an_`, `au_` and `af_`
  events. **The sound** is `sound_form2.rs`. In a venue the specials' night is a deep blue dome painted on the floor
  (`night` in `form2.rs`), so it reads on dark floors; the original arena is unchanged.
- **Proof that it is the code the owner watched:** 235 try-out runs (every opponent, five sets of stage directions,
  2 seeds) dumped with every event on the try-out binary (codes `AL10N,AN15P,AU13S,AF19R`) and the merged one (no
  codes, before `TUNE`): 970,337 event lines, none differ but the three shown names. Four fight files (no stage,
  `@1:6`, `@2:6`, `@low:6`, ALTO SAX v TRUMPET seed 1) give byte-identical soundtracks and 488 frames that differ
  only where the new names are written.
- **Balance (ground rule 9).** `ballfight pairs --only "ALTO SAX" --dmg 0.45 --seeds 6`: it wins 63% of its K.O.
  fights at `TUNE` 0.56 (12 seeds 62%; untuned 96%), and 71% of its fights end without a K.O. The band is steep
  (0.6 77%, 0.55 58%). The Clarinet, Soprillo, Trombone, Violin, Bari Sax and Bass Drum beat it nearly every time.

### The Contrabassoon, the plumber (reworked, Dec 23)

Design: `2026-12-23-contrabassoon-rework-design.md` (THE PLUMBER, the worst in the world: every job makes it worse; one
of the ten reworks of Dec 23, made without pick rounds). `latest_form("CONTRABASSOON")` is 2, so a new fight in the app
gets the plumber; a fight with `forms = [1, n]`, or without `rework`, is the Contrabassoon it always was (U-BEND).

- **The engine** is `bf-sim/src/brain/cfagott.rs` (its feet, its hold on the enemy, the throw that skips over leaks, the
  hooks) and `brain/cfagott/{jobs,leaks,bowl,bend,flush}.rs` (LEFTY LOOSEY's eight jobs, dealt from a deck; the leaks;
  the three specials). `TUNE` scales every damage number, `FRAIL` every hit on it. A phrase is eight beats, and a leak
  shoots only on its own drip.
- **The names.** The specials show as FISHBOWL, THERE'S YOUR PROBLEM and ROYAL FLUSH from form 2 on
  (`bf_core::roster::shown_move`); the roster keeps form 1's.
- **The picture** is `bf-content/src/fighters/contrabassoon/form2/`: `act.rs` is what every move implements (balls,
  floor, things in depth order, things in front), `wrench.rs` the wrench, `works.rs` the jobs and the leaks, `bowl.rs`,
  `bend.rs`, `flush.rs` the specials, `chain.rs` DO NOT PULL, `finale.rs` both ends. Water is always opaque: ink, body,
  foam. Its wall on the VS card is `contrabassoon_plumber` in `shared/panels.rs`.
- **The sound** is `sound/form2.rs` (The Blue Danube, asked by the wrench and answered by the leaks; The Trout; the
  waltz; where the band stops) and `sound/plumbing.rs` (clang, creak, cork, jet, glug, quack, and an enemy under
  water). The finale's times come from `finale::won` and `finale::lost`, for the picture and the sound alike.
- **A special that is due must not hold up the standard attack**: the CELLO grabbed it on every first beat, so the
  special never came and no job either, 18 fights in 24 ended without a K.O. Now the job comes a beat later, and the
  special may start on a bar's third beat (`missed`).
- **It never speaks** (the owner's rule for every fighter, Dec 23: nobody "speaks" during its attacks or moves, so no
  words under the balls either). What it thinks shows: `cf_done` is a glint, a *ting* and a proud plumber (`kit::gleam`),
  `cf_oops` a startled hop (`kit::strokes`), the bill is in pictures, and the only writing is the sign DO NOT PULL.
- **A job whose beat was a knock is owed**: `beat` is not called at all on a beat the fighter is knocked about on, and the
  BARITONE HORN's crashes fall on the first beat of its phrase every time, so it did nothing for fifteen seconds. Now it
  counts the phrases it was asked in (`Jobs::phrase`), and one it was not asked in on time still gets its job.
- **It never stands beside its fishbowl**: it strolls round the enemy it fills (`stroll` in `bowl.rs`). Before, it could
  stand on one spot for four seconds (`second_edition`, which asks this of both its forms).
- **Whoever it holds is where it holds them** (`cfagott::keep`, at the end of a step, beside the Vibraphone's and the
  Glockenspiel's): a VIOLIN in its TREMOLO, a BARI SAX on its cable and ten more set their own feet even when held,
  slid out of the wrench and out of the bowl, and got the POP all the same.
- **A fight with everything in it:** `fights/dev/contrabassoon_plumber.toml` (v VIOLIN: seven of the eight jobs, all three
  specials, K.O. by the SPLASH).
- **Balance.** `ballfight pairs --only CONTRABASSOON --dmg 0.45 --seeds 12`: it wins 63%, 1% end without a K.O., K.O. at
  39 s, at `TUNE` 2.35 and `FRAIL` 1.3. `ballfight balance` evens it with the Trombone, Alto Sax, Piano, Sousaphone,
  Drums, and the Cello, the Bass Drum and the Baritone Horn of Dec 23, its most one-sided pairs.

### The Tenor Sax, the eighth reworked fighter (Dec 23)

Design: `2026-12-23-tenor-sax-rework-design.md` (THE GOOSE; no pick rounds: five designers drafted, voted and refined
it). The horn that honks takes things off the screen and hits you with them: its own damage numbers, the letters of the
enemy's name, the enemy's health bar. `latest_form("TENOR SAX")` is 2, so a new fight in the app gets the goose; a fight
with `forms = [1, n]`, or without `rework`, is the Tenor it always was (the crowd that throws tomatoes).

- **The engine** is `bf-sim/src/brain/tenor.rs` (FINDERS KEEPERS, its footwork and the hooks) and
  `brain/tenor/{kids,bread,mine,names}.rs` (the three specials, and the table of what every name becomes letter by
  letter; their state is inside `f.brain.tenor`). It takes the crowd's step (`schedule.rs` asks `crowd::plays`), the three
  abilities (`abilities/mod.rs`) and the footwork (`starter.rs`) only when `tenor::on` says so. The enemy's specials wait
  while it pulls at them or is at the ropes (`tenor::holds`).
- **What a number says is what it costs.** `tenor::exact` divides the scale, the handicaps, a guard and a detune out again.
  Every other hit goes through `tenor::dice`, so that seeds differ.
- **The names.** The three specials show as MY KIDS!, DO NOT FEED and MINE NOW from form 2 on
  (`bf_core::roster::shown_move`); the roster keeps form 1's names.
- **Nobody speaks** (the owner, Dec 23): no written or spoken words from the goose, the goslings or the flock; they only
  honk and peep in the sound. BONK! and SPROING! are the noises of the health bar. The sign on the ropes always reads the
  same, and lacks one more bite each time.
- **The events** all start with `tn_`; the design's table says what each carries. Hits: `whack` (sub: the number), `pop`,
  `ram`, `peck`, `crumb`, `bar`, `snap`.
- **The picture** is `bf-content/src/fighters/tenor_sax/form2/`, bold look only, and the VS card's panel is
  `panels::goose` in `fighters/shared/panels.rs`. **The sound** is `sound_form2.rs`: a honk of two syllables that breaks on
  the very frame of the blow, and *Go Tell Aunt Rhody*, a line for every stolen letter, which it never finishes. Theme that
  suits it: `boogie_shuffle`, A flat mixolydian, 126 bpm. Nobody has listened to it yet.
- **New `Look` hooks**, which do nothing unless a look answers them (76 frames of four fights without the goose are
  byte-identical with and without them): `word_gap` (a letter of FIGHT! or K.O. is gone), `foe_hud` and `foe_bar_off` (it draws the enemy's
  name and health bar itself), `ends_number` (a damage number does not fade, it falls), `over_ui` (paints over the
  words and the score board) and `title_worn` (what its ball wears on the VS card). `PictureCtx::number_spot` says where a damage
  number stands, `PictureCtx::count_letter` where a letter of the big words is.
- **Balance (ground rule 9).** `ballfight pairs --only "TENOR SAX" --dmg 0.45 --seeds 12`: it wins 61% of its K.O. fights
  at `TUNE` 1.05, `FRAIL` 1.55 and `DICE` 0.5; 2% of its fights end without a K.O., the K.O. comes at 36 s on average. At
  x0.4 60% (6% without a K.O.), at x0.6 58% (28 s). CLARINET, DRUMS, TROMBONE and the reworked TIMPANI beat it every
  time; it beats 14 every time (among them ACCORDION, CELLO, MELLOPHONE, PIANO, SOUSAPHONE and SYNTH). Auto-balance evens
  the most one-sided pairs (CLARINET 53%, TROMBONE 50%, TIMPANI 47%, PIANO 47%, median K.O. 49 to 51 s).
- **Lessons.** A test that steps `Schedule` itself must look for the K.O. itself: that is in `schedule::run`, and without it
  every fight goes on below zero and the measurement is worthless. To raise both what it deals and what it takes makes
  fewer one-sided pairs than to raise either. A fighter that stops for every knock does nothing for a quarter of a
  fight against CELLO or TURNTABLES: let it go on with what it does while it slides. A special that must not be pulled apart
  sets `walking` beside `carried`: knocks, pipes and the CELLO's arms then leave it alone. The CONTRA-ALTO CLARINET's
  shredder holds everybody beyond the ropes: only a ball that nobody holds has to be inside.
- **To measure it again:** `cargo test --profile quick -p bf-sim --lib brain::tenor::tests::whole_fights -- --ignored --nocapture`
  prints a line per opponent (`TN_ONLY="CELLO,TUBA"`, `TN_SEEDS=6`); `where_its_time_goes` and `what_stops_it` beside it.

### The Cello, reworked: William Tell (Dec 23)

One of the ten Boxing reworks of 2026-12-23 (no pick rounds: a brainstorm among subagents, a critic, merge only on the
owner's okay). Design: `2026-12-23-cello-rework-design.md`. An archer with a cello bow: it aims at the fruit on the enemy's
head all fight long, hits the enemy every time and plays innocent. It never speaks (the owner, Dec 23: no fighter says
anything in its attacks): `Manner` in `form2/shot.rs` has the three things it does with its hat instead.
`latest_form("CELLO")` is 2, so a new fight in the app gets it; a fight with `forms = [1, n]`, or without `rework`, is
the Cello it always was.

- **The engine** is `bf-sim/src/brain/cello.rs` (HOLD STILL: the plant, the locked line, the arrow, the nail in the ropes,
  the run round the ring; and who holds whom) and `brain/cello/{love,bow,last}.rs` (the three specials), tests in
  `brain/cello/tests.rs`. Its events (`ce_`, `cea_`, `ceb_`, `cec_`) are described at the top of the four files; `ce_pose`,
  30 a second, tells the picture what it holds and what the enemy does. **The names** LOVE AT FIRST SHOT, TAKE A BOW and
  LAST TRY, HONEST come from `shown_move`.
- **The picture** is `bf-content/src/fighters/cello/form2.rs` (`Tell`, who is in front of whom) and `form2/`: `act.rs` (what
  every move can answer: a ball's shape, what is in its hands, where the fruit is), `kit.rs` (bow, arrow, sprites from
  `sprites.txt`), one file for each move, `finale.rs` for the end. `look.rs` hands every hook on to it in form 2.
- **The sound** is `cello/sound/` (`desk.rs` puts loudness, silences and rests in one place; the galop and the dawn of
  Rossini's overture are written out from memory in `last.rs`). It is measured, nobody has listened to it by ear yet.
- **Times that are written down twice:** the beats of LAST TRY, HONEST (`BULL`, `CUT`, `DUM`) stand in the engine's, the
  picture's and the sound's `last.rs`, those of TAKE A BOW in three `bow.rs`, the bites of the end in `form2/finale.rs` and
  `sound/ends.rs`. Change them together.
- **New opt-in hooks:** `Look::crowd_bow` (the whole crowd bows, and is lit while it does) and `Look::numbers_low` (the
  numbers of its blows stand beside the ball at the ball's height, since there is a fruit over it). The defaults change
  nothing.
- **A K.O. blow's event can be a hair later than the K.O.** (an event's time is rounded), so it was missing from the picture
  that stands still; `Tell::of` puts such events on the K.O.
- **A fight that ends without a winner so far:** `won` in `bf-picture/src/ring/state.rs` asks `get`, or a look that asks who
  won before the K.O. cannot be drawn.
- **Balance (ground rule 9)** at `dmg_scale` 0.45 against all 60, 24 seeds a corner: it wins 66% at `TUNE` 2.15 and
  `FRAIL` 1.75, 4% end without a K.O., 41 s of fight. The Clarinet, Horn, Oboe, Tuba, Violin and Sub-contrabass Sax beat it
  nearly always, 20 others lose nearly always; a damage handicap evened out every one of the 59 pairs (40 to 57%, with the
  Timpani still in its first form).
- **Dev fights:** `fights/dev/cello_tell.toml` (v ALTO SAX, all four moves, the arrow that goes up, K.O. on the last DUM),
  `cello_tell_low.toml` (the enemy survives LAST TRY, HONEST, then the cherry), `cello_tell_kiss.toml` (LOVE AT FIRST SHOT
  misses, the post kisses).

### The Bass Drum, reworked (Dec 23)

One of the ten reworks the owner asked for without pick rounds. Design: `2026-12-23-bass-drum-rework-design.md`. In a drum kit the bass
drum is the KICK drum, so it kicks, and the enemy is the ball: a great shot that falls over when nobody touches it. `latest_form("BASS
DRUM")` is 2, so a new fight in the app gets it; a fight with `forms = [1, n]`, or without `rework`, is the steamroller it always was.

- **The engine** is `bf-sim/src/brain/bdrum.rs` (KICK DRUM: trap, plant, kick, and the answer: goal, post, wide; the hooks) and
  `brain/bdrum/{foul,head,penalty}.rs` (the three specials; tests in `bdrum/tests.rs`). Whoever it takes along is on a `Leg` and
  `Ball::carried`: `bdrum::hold` puts them there after every step, whatever their own weapon did. In SUDDEN DEATH it stands outside the
  ropes on purpose, and the net of its goal holds the enemy behind them (`GOES_OUT` and `TAKES_OUT` in `tests/all_pairings.rs`;
  `ALL_PAIRINGS_ONLY="BASS DRUM"` runs only one fighter's pairs of that test, with many more seeds in the same time).
- **It never speaks** (Aedan, Dec 23: "I don't want the fighters to speak during their attacks or moves"): no word that somebody says, no sound that is
  a voice. He kept GOOOAL. A look can name a move that is no special on its side's banner: `Look::bold_banners_more` (KICK DRUM, once).
- **The names.** The specials show as FOUL PLAY, DRUM HEAD and SUDDEN DEATH from form 2 on (`bf_core::roster::shown_move`).
- **The picture** is `bf-content/src/fighters/bass_drum/kick/`: `show.rs` reads the events into plain facts, `lay.rs` is a small pixel
  canvas with an outline (`ink`) that everything is drawn on, `body.rs` the legs, boots, gloves and the face on its skin, and a file for
  each place: `goal`, `play`, `foul`, `glass`, `spot`, `ends` (before the bell and after the K.O.), `panel` (the VS card). `ends` holds the
  times of both ends as plain functions, which the sound uses too.
- **The sound** is `sound_form2.rs`, on the voice it had. Every stroke is choked after its time, so the groove "tip-tap, DOOM, KICK" can be
  heard, and has a slap and a knock a phone can play. `give_way` silences the band in SUDDEN DEATH's still beat.
- **Balance.** `ballfight pairs --only "BASS DRUM" --dmg 0.45 --seeds 8`: 60%, none without a K.O., the K.O. at 36 s on average.
  TROMBONE, ALTO SAX and FLUTE beat it nearly every time; Auto-balance makes those fights even.

### The Timpani, reworked (Dec 23)

Design: `2026-12-23-timpani-rework-design.md`. THE FLYING SAUCER: a UFO that came for a cow. One of the ten boxing reworks made
without pick rounds. `latest_form("TIMPANI")` is 2, so a new fight in the app gets the reworked Timpani; a fight with
`forms = [1, n]`, or without `rework`, is the Timpani it always was (the two kettles).

- **The engine** is `bf-sim/src/brain/timpani.rs` (ABDUCTION, the loop of one bar, its hooks; tests in
  `brain/timpani/tests.rs`) and `brain/timpani/{cow,holy,crop,mother}.rs` (the cow and the three specials; their state
  is inside `f.brain.timpani`). `TUNE` scales every damage number, `FRAIL` what it takes. `timpani::holds` keeps the
  enemy's specials waiting while one of its own runs; `timpani::beyond` says when nothing reaches it.
- **The names.** The specials show as HOLY COW, CROP CIRCLE and MOTHERSHIP from form 2 on (`bf_core::roster::shown_move`);
  the roster keeps form 1's.
- **The picture** is `bf-content/src/fighters/timpani/saucer/` (its `mod.rs` says which file draws what), bold look only,
  drawn from the `tk_`, `tkb_`, `tkc_` and `tkd_` events. The engine tells it 30 times a second how high everything is
  (`tk_pose`). Everything is laid on `kit::Sheet`s, whole pixels with one ink outline. The drum is a real solid
  (`craft::Drum`, a ray per pixel), so it tips, swells and shows its hatch. `beats.rs` repeats the engine's beats; its
  test holds the two together.
- **The sound** is `sound_form2.rs`; `Sound::play_with` lends it the enemy's instrument for the moo in HOLY COW.
- **Nobody speaks** in its attacks: no bubbles, no written lines (Aedan, Dec 23: "I don't want the fighters to 'speak' during
  their attacks or moves").
- **Near-black floors** (`PictureCtx::dark_floor`) swallow a shadow: there its shadows are pale pools and its dents have a
  light edge.
- **Balance.** `TUNE` 2.4 and `FRAIL` 2.0: `ballfight pairs --only TIMPANI --dmg 0.45 --seeds 12` gives 61% wins over the 59
  others, 3% without a K.O., K.O. at 39 s. The Cimbasso lands nothing on it in 17 of 24 fights, the Bari Sax in 3. Every
  hit has dice (42% either way), so Auto-balance has something to work with: of its 12 most one-sided pairs 11 end
  within 40 to 60%, the Electric Guitar at 62%.

### The Baritone Horn's rework (Dec 23)

Design: `2026-12-23-baritone-horn-rework-design.md` (THE TOREADOR), one of the ten Boxing reworks the owner asked for on
Dec 23, built without pick rounds: five designers in two rounds chose it. OLÉ! (the enemy gallops through a cape and
crashes into the ropes by itself, on a ladder of twelve passes), POINT TAKEN for INVERSION, LOVE AT FIRST SIGHT for
SUSPENSION, THE ROSE for NOT A EUPHONIUM. `latest_form("BARITONE HORN")` is 2, so a new fight in the app gets the
reworked Baritone; a fight with `forms = [1, n]`, or without `rework`, is the Baritone it always was (the triads).

- **The engine** is `bf-sim/src/brain/baritone.rs` (the pass, its ladder, the leash and the hooks; tests in
  `brain/baritone/tests.rs`) and `brain/baritone/{fence,bull,rose}.rs` (the three specials; their state is inside
  `f.brain.baritone`). It takes the triads' step, the three abilities and the footwork only when `baritone::on` says so.
  `TUNE` scales its damage, `FRAIL` what it takes, and `DAY` is one die a fight (a good day or a bad one, up to a quarter
  both ways): without it a one-sided pair ended the same way on every seed and Auto-balance had nothing to hold on to.
- **Leading both fighters.** It moves the enemy and itself along paths. When another fighter's move leads one of the two
  as well (SYNTH's cable, a Vibraphone's sleepwalker, a second Baritone), the pass breaks off, or its own move lets go:
  `lost`, `reaching`, `stands` and the two leashes in `baritone.rs`. A new fighter that carries the enemy should be tried
  against it for jumps.
- **The names.** Shown from form 2 on by `bf_core::roster::shown_move`, the low move included; the roster keeps form 1's.
- **The picture** is `bf-content/src/fighters/baritone_horn/form2/`, bold look only, drawn from the `bh_`, `bhp_`,
  `bhl_` and `bhr_` events alone (every field is in the design). THE ROSE shows the boards under the canvas; they are
  darker where the arena's own floor is brown (`canvas.rs::bare`), or the Jazz Club would swallow them. Its VS panel is
  `shared/panels.rs::baritone_cape`, and its name is rose (gold for its WINS!), only from form 2 on.
- **The sound** is `sound_form2.rs` and `sound_form2/`: the horn plays the refrain of the Toreador's song (Bizet, 1875,
  so free to use) in the fight's key and stops one note short; the crash is that note. The band steps back while it does.
  The stands clap, gasp and laugh; nobody shouts or writes a word (Dec 23: no fighter speaks during its attacks or moves).
- **Balance (ground rule 9).** `ballfight pairs --only "BARITONE HORN" --dmg 0.45 --seeds 12`: it wins 64% of its fights at
  `TUNE` 2.25 and `FRAIL` 2.4, 2% end without a K.O., the K.O. comes at 36.5 s. The Violin (4%), the Bass Recorder, the
  Clarinet, the Oboe and the Snare Drum (21%) beat it most; Auto-balance evens the Violin, the Trombone, the Piano and
  the Voice to between 50 and 56%.

### The Harp, reworked (Dec 23, one of ten)

Design: `2026-12-23-harp-rework-design.md`. The owner asked for ten reworks without pick rounds; four designers drafted twelve
kits, voted and refined one. **The harp seal**: a grown harp seal balances the harp's glass ball on its nose, and the ball must
never fall. Its one number is the fish in its belly: every hit earns one, every fish makes it rounder, and in ORCA-STRA it pays an
orca with all of them. `latest_form("HARP")` is 2, so a new fight in the app gets the seal; a fight with `forms = [1, n]`, or
without `rework`, is the Harp it always was (the strings on the floor).

- **The engine** is `bf-sim/src/brain/harp.rs` (its state, how it takes and puts down an enemy, when a special may start; tests in
  `brain/harp/tests.rs`) and `brain/harp/{glissando,strings,letter,orca}.rs` (the attack and the three specials). Its place is the
  point on the floor under the seal's nose, also while its ball is up. `TUNE` scales every damage number, `FRAIL` what it takes.
- **The names.** The specials show as HARP SEAL (PLUCK), SEALED (ANGEL WINGS) and ORCA-STRA (47 STRINGS) from form 2 on
  (`bf_core::roster::shown_move`); the roster keeps form 1's names.
- **The picture** is `bf-content/src/fighters/harp/form2.rs` (what goes on the floor, before and behind the balls) and `form2/`
  (`show.rs` turns the events into scenes, `acts.rs` what the seal does on which beat, `seal.rs` the seal and its poses, `letter.rs`
  the envelope, `orca.rs` the ice and the orca, `canvas.rs`), drawn from the `hp_`, `hpb_`, `hpc_` and `hpd_` events (the design's
  section 8 lists their data). A new `Look` hook, `shadeless`: a ball high in the air throws no shadow of its own, the look draws it.
- **It never speaks** (the owner, Dec 23: no fighter "speaks" during its attacks or moves). The bark and the hiccup had a word each and
  the hiccup a small voice; all gone. What is still written are two noises things make, TWANG! (a string) and SPLAT! (the wax).
- **The VS card.** `form2/panel.rs`: the seal holds up the card's big ball from an ice floe. `Look::form` (the same hook as the
  Ukulele's rework has) tells a look its form before the first frame, so form 1 keeps the plain card.
- **The sound** is `sound_form2.rs`, all of it from those events. Every catch (*tink*) is a harp harmonic on the next strong note of
  "Over the Waves" (Rosas, 1888), re-barred to four; the tune runs on from bar to bar, and a hiccup makes it begin again
  (`WAVES`). A fatter seal has more low strings under the same notes, never higher ones. In SEALED and ORCA-STRA the band falls away
  (`give_way`, `silences`): while the letter is gone, when the fin stops, after the gulp. The line under the ice (`DEEP`) is our own,
  in the manner of Saint-Saens' "Aquarium" (1886), not a quotation. Test: `bf-content/tests/harp_part.rs`, on made-up moves.
- **Balance (ground rule 9).** `ballfight pairs --only "HARP" --dmg 0.45 --seeds 12`: 62% wins, 4% of the fights end without a K.O.,
  median K.O. 35 s. The new fighters and reworks beat it (Bass Drum, Oboe, Contra-alto Clarinet, Trombone nearly always), the
  starters lose to it. `ballfight balance` makes the hardest pairs even (Vibraphone, Contra-alto Clarinet, Trombone, Viola, Piano: 49 to
  52%); only the starter Bass Drum stays at 35%. What makes that possible is dice: `WILD` and `TAME` on every hit, `APPETITE` on all
  the hits of a fight, and `BLUBBER`, which takes most of what a single hit has over 6 hit points.
- **Checked.** `ballfight arenas` on Harp v Trumpet (seed 325): 21 frames in 17 arenas, none where the effects do not read; the ice
  rink is the weakest for ORCA-STRA, its floor is ice already. Dev fights: `fights/dev/bold_harp2*.toml`.

### The Acoustic Guitar, reworked (Dec 23): WHERE'S MY PICK?

Design: `2026-12-23-acoustic-rework-design.md`. No pick rounds: five designers and a judge (subagents) wrote and voted; one of the
ten reworks of Dec 23, Boxing only. He has lost his pick, it must be in one of his guitars, and it is on his own head the whole time.
`latest_form("ACOUSTIC")` is 2, so a new fight in the app gets it; `forms = [1, n]`, or no `rework`, is the six-string rake it always was.

- **The moves.** SMASH HIT (every 8 beats: a guitar with a price tag comes down over the enemy, who WEARS it; something falls out,
  he shakes his head, two strums on it, then by the neck into the ropes), JUST TUNING for CAPO (a tuning peg in the enemy's side: SHARP, FLAT, OK,
  he walks off, comes back for one more, PLING), PRESS F for FINGERPICK (the floor is a guitar's neck, a giant hand takes a true F: buzz, then clean), LOST PICK for BIG
  STRUM (the enemy is shaken out of a giant guitar with hundreds of picks; he finds his; one real strum). After LOST PICK he has his
  pick: no more searching, four strums a guitar, another sound. The names are shown from form 2 on (`bf_core::roster::shown_move`).
- **Nobody speaks** (the owner's rule of Dec 23 for every fighter: no speech bubbles, no lines during attacks or moves). The joke is told
  with movement: he looks left and right for the pick, shakes his head at what falls out, the pick gleams above him; the enemy points at it
  with a broken string of the guitar it wears; whoever loses points with a broken neck. What is written is no speech: price tags, the
  tuner's SHARP, FLAT and OK, sound words (BOING, PLING), the LOST posters.
- **The engine** is `bf-sim/src/brain/acoustic.rs` and `brain/acoustic/{smash,tuning,grip,lost}.rs` (tests in `tests.rs`), asked for
  by `acoustic::on` at the usual places (schedule, abilities, starter's footwork, `brain::sneaks` for the enemy's tiptoe). A ball he
  carries, or himself, is where he puts it after every step (`hold`). He may hold the enemy a third of the fight at most (`HELD_WAIT`,
  `HELD_MOST`); it is 23% on average, 34% at worst.
- **The picture** is `bf-content/src/fighters/acoustic/pick/`: `kit.rs` (stamps, sprites from `sprites.txt`, the comic lettering), `man.rs`,
  `guitar.rs` (one guitar in every size and price), a file per move, `end.rs`, `poster.rs` (the VS card), all drawn from the `ag_`,
  `agt_`, `agf_` and `agl_` events. RED IS THE PICK'S ALONE: nothing else he owns may be red.
- **The sound** is `sound/pick.rs` and `sound/wood.rs`: before he has his pick every note of his written part is a bare thumb over the
  neck, after it a pick by the bridge (`written_note`). TOCK means "here is the pick" and is used for nothing else. The times of the
  ending are in `ending.rs`, which picture and sound share.
- **Balance** (`ballfight pairs --only ACOUSTIC --dmg 0.45 --seeds 4`): 52% wins, 2% without a K.O., K.O. after 39 s, with `TUNE` 2.1 and
  `FRAIL` 1.7. The quick hitters beat him nearly every time (Clarinet, Drums, Trombone, Trumpet, Oboe), the big slow ones lose. The
  dev fights are `fights/dev/rework_acoustic.toml` and `rework_acoustic_low.toml`.

### The Trombone, reworked (Dec 23)

Design: `2026-12-23-trombone-rework-design.md`. No pick rounds: five subagents drafted ten kits, voted twice, and came back as critics of the
first whole fights. `latest_form("TROMBONE")` is 2, so a new fight in the app gets the reworked Trombone; a fight with `forms = [1, n]`, or without
`rework`, is the Trombone it always was (the thrusting slide). The BASS TROMBONE is another fighter and untouched.

- **What it is:** THE ARTIST. It paints its masterpiece on the ring floor, and its enemy is the brush. Beret, a giant paintbrush whose handle is
  the slide; every stroke stays on the floor, and at the end all of them come back in a gold frame: STILL LIFE WITH TUBA, SOLD (or UNSOLD).
- **It never speaks**, nor does its enemy: no speech plates, no written sounds, no ? or ! (the owner's rule for every fighter, Dec 23). Its opinions are
  `Standard::tilt`, `nod` and a lifted beret (`hat`), at the end `finale::manners`; an enemy in trouble sweats (`standard::sweat`).
- **The engine** is `bf-sim/src/brain/trombone.rs` (the gesture, the paint, the footwork, when a special may go; tests in `trombone/tests.rs`) and
  `trombone/{face,hole,train}.rs` (the three specials). Its events are `tb_`, `tba_` (SAD TROMBONE), `tbb_` (LOOK DOWN) and `tbc_` (JUST PAINT),
  each described at the head of its file. Whoever it carries is put where it belongs after every step of the engine (`hold`), clamped to a ring that may
  be shrinking (SOPRILLO SAX). While its train is still to come the enemy's own specials wait (`holds`, asked in
  `abilities/mod.rs`), and JUST PAINT waits up to seven beats after the enemy's last special (`their_turn`).
- **The train never kills on the way:** its first hit is a `soft_blow`, which leaves the enemy alive until the far ropes; the slam there may be the K.O.
  So the train is always seen whole.
- **The names.** POWER SLIDE and PEDAL TONE show as LOOK DOWN and JUST PAINT from form 2 on (`bf_core::roster::shown_move`); SAD TROMBONE kept its name.
- **The picture** is `bf-content/src/fighters/trombone/artist.rs` and `artist/`: `paint.rs` (strokes: wet, dry, washed), `gear.rs` (brush and beret),
  `standard.rs`, `face.rs`, `hole.rs`, `train.rs`, `masterpiece.rs` (which strokes still lie there), `finale.rs` (the frame), `card.rs` (its half of
  the VS card and the moustache on the other's ball). `when.rs` holds the ending's times for picture and sound both.
- **The engine's timings are written twice**, because `bf-content` does not see `bf-sim`: `brain/trombone/{hole,train}.rs` and the picture's
  `artist/{hole,train}.rs`, `artist_sound.rs` (`mod beats`) and `composer2/idiom/brass.rs`. Change them together.
- **The sound** is `artist_sound.rs` with `artist_sound/foley.rs` (splats, the easel, the train). Its horn cannot reach the top of an upward slide
  that ends above F3 (it sticks a third low), so rising slides end round D3 (`UP`; a test holds them to it). The band falls silent where the
  picture stands still (the look at the splat, JUST PAINT's flat beat), and what sounds there goes on the fx bus.
- **New hooks for every fighter:** `Look::title_own_panel`, `title_sticker` (something drawn on the *other* fighter's ball on the VS card) and `formed`
  (the look learns its form before there is a fight); `FightFile::form(k)`; `composer2`'s `solo_waits` (a fighter's solo that begins later).
- **Balance.** `ballfight pairs --only TROMBONE --dmg 0.45 --seeds 12`: it wins 60% at `TUNE` 1.85, `FRAIL` 1.42, 2% without a K.O., the K.O. at 37.5 s.
  BARI SAX, CLARINET, DRUMS, OBOE and PICCOLO beat it every time; BARITONE HORN, CELLO, GLOCKENSPIEL, HARP, PIANO, SOUSAPHONE and some more never do.
  Auto-balance evens such pairs out.
- **One line outside it:** `bf-picture/src/ring/state.rs`, which stopped every fight with a SARRUSOPHONE from being drawn since the Bass Oboe's merge (found by
  the Acoustic Guitar's rework, the same line on its branch).
### The Ukulele, reworked (Dec 23, one of ten)

Design: `2026-12-23-ukulele-surf-design.md`. Reworked without pick rounds, twice: the first version (a flea and its dog, from what the
word *ukulele* means) was turned down by the owner, who had liked the old theme, riding waves. Five designers, three rounds, one kit:
**it surfs everything**, water, a palm tree's ripple, lava and the enemy on it, and last the boxing ring itself.
`latest_form("UKULELE")` is 2; a fight with `forms = [1, n]`, or without `rework`, is the old Ukulele.

- **The water** is `bf-core/src/surfing.rs`, shared by the engine and the picture, so both know where a wave is, how high it stands at a
  place, and where on it the rider is: `Kind` (NOSE, AXE, FALLS: 44, 62 and 84 px), `Wave::{tall, crest, cut, over, rider}`. A wave is a
  cross-section (`STAGES`: shoulder, wall, tube, foam) swept along its crest. `calm`: a swell that never breaks (the win).
- **The engine** is `bf-sim/src/brain/ukulele.rs` (a wave a bar, always there on beat 2; the wipeout after a heavy hit, at most once in
  three waves) and `brain/ukulele/{palm,lava,tube}.rs`; tests in `brain/ukulele/tests.rs`. An enemy that has hold of it does not stop
  the sea: the wave comes without its rider, with 0.6 of its force, and washes the hands off (`uk_empty`). HANG TEN never kills: it
  leaves the enemy one point, and the little ripple comes back for that.
- **The names.** The specials show as FACEPALM (CHUNK), FLOOR IS LAVA (SPEED STRUM) and HANG TEN (UKE-NADO) from form 2 on
  (`bf_core::roster::shown_move`).
- **The picture** is `bf-content/src/fighters/ukulele/form2/`: `story.rs` reads the events once, `water.rs` draws the waves, `rider.rs`
  the board, the bare feet and the wipeout, `palm.rs`, `lava.rs`, `tube.rs` (HANG TEN: the sea all round, the barrel, the deck), `crab.rs`
  the hermit crab on the apron and its side story, `finale.rs` the ends, `panel.rs` the VS card's barrel.
- **New hooks**, all off by default: `Look::crowd_wave` (the stands do the wave), `Look::tip` (the picture rolls and pitches, the ring with
  it), `Look::behind_ring` and `Look::away` (something else all round the ring, and how much of the arena's air is gone with it),
  `Sound::own_solo` (and the Trombone's `Look::title_own_panel`, for the card's barrel).
- **It never speaks**, and nothing is written but the move names. Hawaii is a real place with a real culture: no gods, tiki, hula or
  leis in it, and none should come in.
- **The sound** is `sound_form2.rs` and `sound_form2/{moves,strings,noises}.rs`. The bigger the wave, the lower the note and the longer the
  silence before it lands; a cymbal is always water. FLOOR IS LAVA makes the enemy's own instrument play the riff. HANG TEN plays the
  first and the last line of "Aloha 'Oe" (Queen Lili'uokalani, 1878, public domain; the bare melody, after tabs, not checked against the
  1884 print), first plucked, then as a surf band; its last note is where the enemy falls out of the sky.
- **Balance (ground rule 9).** `ballfight pairs --only UKULELE --dmg 0.45 --seeds 12`: 67% wins, 3% of the fights end without a K.O., median
  K.O. 36 s, no shut-outs. Clarinet, Alto Clarinet, Bari Sax and Organ beat it nearly always, 19 fighters never do. `ballfight balance`
  makes 54 of the 59 pairs even (the hardest and the newest forms with the real plan, the rest with a quick one of 400 fights). Four are
  even in wins but knock out early: Bass Trumpet 43 s, Contra-alto Clarinet 45 s, Voice 46 s, Tenor Sax 48 s; the Vibraphone stays at 35%.
  What makes that possible is dice for a whole fight: `SEA` on how hard it hits, `NIGHT` on how much hits on it count.
- **Checked.** `ballfight arenas` on Ukulele v Trumpet: 12 moments in 17 looks, none where the effects do not read. Dev fights:
  `fights/dev/bold_ukulele2.toml` (won, all four moves, a wipeout, the ripple's K.O.) and `bold_ukulele2_loss.toml`.

### The Trumpet, reworked (Dec 23, one of the second ten)

Design: `2026-12-23-trumpet-rework-design.md`. Five designers, two rounds, one kit: **THE ROYAL TREATMENT**. A herald honours its enemy, and every
honour flattens it. `latest_form("TRUMPET")` is 2; a fight with `forms = [1, n]`, or without `rework`, is the old Trumpet (three pistons, HIGH C),
the same byte for byte. The BASS TRUMPET and the CORNET are other fighters and untouched.

- **What it is:** the yellow ball with a white ostrich feather, a long straight trumpet with a banner, and three valves that end in white gloves.
  Its habit: it bows before it has looked whether it hit. Its thing: carpets, always heavy ROLLS, never waving cloth (that is the Baritone Horn's).
- **The engine** is `bf-sim/src/brain/trumpet.rs` (RED CARPET: thump, kick, bowl, ta, ta, TAAA; every second time it uses an old carpet that still
  lies there: pulls it away, or rolls the enemy up in it) and `brain/trumpet/{knight,guard,crown}.rs`; tests in `trumpet/tests.rs`. Events: `tp_`,
  `tpa_`, `tpb_`, `tpc_`, each described at the head of its file. `tp_pose` comes 30 times a second and says what both are doing and how high
  they are: the picture and the sound work from that. One die is rolled for a whole phrase (`TUNE`, `FRAIL` at the head of the file).
- **The names.** The specials show as KNIGHTY KNIGHT (FANFARE), GUARD OF HONOR (DOUBLE TONGUE) and IF THE CROWN FITS (HIGH C) from form 2 on
  (`bf_core::roster::shown_move`).
- **The picture** is `bf-content/src/fighters/trumpet/herald.rs` (who stands in front of whom; the look's hooks) and `herald/`: `act.rs` is what a
  move has to say of itself (`Act`: how the balls are drawn, what the gloves do, what lies on the floor, which solids stand in the ring), one file per
  move (`rugs.rs`, `knight.rs`, `guard.rs`, `crown.rs`), `solid.rs` the solids, `gear.rs` the flat things, `stamp.rs` (strokes with ink round them,
  laid in by depth), `weave.rs` the carpets on the floor, `worn.rs` what the enemy has been honoured with, `finale.rs` the ends, `card.rs` the VS card.
- **The ends.** Won: a carpet over the loser, a tiny bald king who takes his crown back and disappears in it, and a crown on two feet that walks off the
  ring and then round it. Lost: its trumpet plays two cracked notes, the winner's own instrument plays the third, and two gloves crown the winner; if
  the winner makes a picture of the loser's end itself (`takes_ko`), only the crown comes. `trumpet/when.rs` has the times of both for
  picture and sound.
- **The sound** is `herald_sound.rs` and `herald_sound/`. One tune for the whole fight, a bite at a time: the prelude of Charpentier's *Te Deum* (1690s,
  public domain), written from memory and checked against nothing. It goes on only when a TAAA lands; mi, re, DO are kept for the crown.
- **It never speaks**, and nothing is written but the move names.
- **Balance (ground rule 9).** `ballfight pairs --only TRUMPET --dmg 0.45 --seeds 12`: 58% wins, 3% of the fights end without a K.O., median
  K.O. 38 s, no shut-outs. Clarinet, Oboe and Piccolo always beat it, Bass Flute, Drums, Ukulele and the new Flugelhorn nearly always; 14 fighters never do. The Viola
  is the one pair that seldom ends at even settings (83% without a K.O.). `ballfight balance` made all eleven one-sided pairs even that were
  tried: Clarinet, Drums, Oboe, Piccolo, Ukulele, Flugelhorn, Viola, Piano, Voice, Soprillo Sax, Tuba.
- **Checked.** `ballfight arenas` on Trumpet v Horn: 33 moments in 17 arenas, none where the effects do not read. Dev fights: `fights/dev/bold_trumpet2.toml` (won v the HORN, all four moves; the last blow on the crown is
  the K.O.) and `bold_trumpet2_loss.toml` (lost v the OBOE).

### The Accordion, reworked (Dec 23, one of the second ten)

Design: `2026-12-23-accordion-rework-design.md`. Five designers, two rounds, all five with the same idea first: **it hugs you into an accordion, and
then it plays you**. `latest_form("ACCORDION")` is 2; a fight with `forms = [1, n]`, or without `rework`, is the old Accordion (BELLOWS BITE), the same
byte for byte.

- **What it is:** the magenta ball it always was, and its two halves are two big flat hands on pleated arms, a board of piano keys and a board of
  buttons. Whoever it hugs is pleated: his colours, his instrument across the pleats, his rim as the two ends. The first clap folds him, the second makes
  him spring, the third does not let go and plays a tune on him in his own voice.
- **The engine** is `bf-sim/src/brain/accordion.rs` (the squeeze: six ways to clap, `Kind`; what becomes of him, `Fold`; the budget of holds, `HELD_MOST`)
  and `brain/accordion/{play,dolls,stairs,big}.rs`; tests in `accordion/tests.rs`. Events: `acc_`, `accb_`, `accc_`, `accd_`, described at the head of each
  file. `acc_pose` and `acc_foe` come 30 times a second and say where its hands are and how he looks: the picture works from those. `TUNE` scales every
  damage number, `FRAIL` every hit on it; one die a fight, one a clap.
- **Who may take whom.** `accordion::busy` is true while a special of its own is under way, and the fighters that pick somebody up ask it (Harp, Alto
  Clarinet, Bass Oboe, Bass Flute, Contra-alto Clarinet, Glockenspiel, the Tuba's gulp). **A new fighter that carries its enemy off must ask it too**: the test
  `nobody_takes_it_out_of_the_big_squeeze` fights every opponent in its newest form and fails if somebody does not.
- **Who draws him.** A folded enemy's own ball gets a `scale` of 0.049 in `state`, too small to be drawn. A look that sets its own ball's scale outright (the
  Bagpipes' swelling bag, the Contrabass Clarinet's tugboat) must leave it alone under 0.05, or the ball lies over the folds: all 59 opponents were
  looked at, folded. The tug's rope stays tied to the packet.
- **The names.** The specials show as PAPER DOLLS (POLKA), DOWNSTAIRS (SQUEEZEBOX) and THE BIG SQUEEZE (FULL BELLOWS) from form 2 on
  (`bf_core::roster::shown_move`).
- **The picture** is `bf-content/src/fighters/accordion/form2.rs` (who is in front of whom; the look's hooks) and `form2/`: `body.rs` its arms and boards,
  `foe.rs` its enemy folded (one routine, `px::folded`, along any curve: packet, walk, arch, tune, wheel on the stairs), `fold.rs` a finished picture as a
  bellows (the whole video, half a VS card), `hug.rs`, `dolls.rs`, `stairs.rs`, `big.rs` the moves, `end.rs` both ends. `accordion/when.rs` has every
  time that picture and sound share; the beats of the moves are in the engine too: **change them together**.
- **New hooks**, off by default: `Look::over_title` (something over the finished VS card), `Look::card_yaw` (the way its instrument is turned there).
- **The ends.** Won: it comes up to the glass and hugs the video: a bar each of hugging, stroking a crease flat, rocking, clapping the video shut and
  pulling it out as a row of paper dolls of itself, patting us on the back (`when::Bar`). Lost: one groan, two pats, and its limp arms round the winner, who
  slips up out of them; after a late K.O. (from about 47 s on, where Auto-balance puts it) no pats, the arms at once. If the winner makes a picture of the
  loser's end itself (`takes_ko`), that one is shown.
- **The sound** is `form2_sound.rs` and `form2_sound/`: *Korobeiniki* (Russian folk song, 1861, public domain), a line a clap, the fourth line on the enemy
  in his own voice; a tune stops one note short and the rope is the last note.
- **It never speaks**, and nothing is written but the move names.
- **Balance (ground rule 9).** `ballfight pairs --only ACCORDION --dmg 0.45 --seeds 12`: **64% wins, 4% without a K.O., median K.O. 36.5 s**, with the new
  Trumpet, Flugelhorn, Drums, Contrabass Clarinet and Electric Guitar in. At even settings it never beats the Bass Oboe, Clarinet, Oboe, Snare Drum and
  Ukulele, and always beats 17 others; no fight with the Viola and only half of those with the Cornet end in a K.O. Auto-balance evens 17 of the 18 pairs
  tried (Bass Oboe, Clarinet, Contrabass Clarinet, Cornet, Drums, Electric Guitar, Flugelhorn, Flute, Harp, Oboe, Organ, Piano, Snare Drum, Trumpet, Tuba,
  Ukulele, Viola): 43 to 59% wins, K.O. at 50 s. Not the Bass Flute, which stays at 36%. It holds its enemy for 32% of a fight in the middle, 43% in one of
  ten.
- **Checked.** `ballfight arenas` in all 17 arenas, `specials --only ACCORDION`, the lib tests of the four crates, all of bf-sim's and bf-content's other tests, clippy.
  Red in the cloud (Linux), all in code this rework does not touch: the comparisons with Python that differ in the last bit (rake, sprite, title, organ,
  `libm_kinds`, `dmath_bits`), and the known `replay::hashes_are_stable`, drill's `the_footfalls_...` and `golden_frames`. Form 1's hashes and frames were compared with the build branch's program: the
  same. Not run: bf-app's tests. Nobody has listened to it by ear.
- **Seen, not fixed:** a shot of the reworked PICCOLO that is in the air at the K.O. stays where it is as a white glow until the video is over.
- **Dev fights:** `fights/dev/accordion_hug.toml` (won, v the Bassoon) and `accordion_hug_lost.toml` (v the Bari Sax, Colosseum).

### The try-out workbench (for the next fighters' pages)

A fighter's ideas are built as real fights before the owner picks. What is shared and stays:

- The pair rule `lab = ["EA1", "@low:12"]` (`Rules::lab`, hidden in the app's rule list). Pick codes are read by
  the fighter's own try-out code with `brain::lab::has(fight, "EA1")`; stage directions are the workbench's own
  (`brain::lab::stage`, called on every beat): `@low:N`, `@1:N` and `@2:N` fire a special move on beat N for any
  fighter in form 2 or later but the dummy.
- A try-out fights in the form **after** the fighter's newest merged one (`forms = [2, 1]` for a fighter still on
  its starter), so no merged form changes. `ballfight lab LEFT RIGHT --lab CODES` does that by itself and prints
  what happened; `ballfight events FIGHT.toml --show kinds` prints a fight's events with their video times;
  `clips.py` takes `"lab"` in a job.
- When the picks are in: the picked try-outs become the fighter's own brain file and look files, and its try-out
  code, codes and unpicked looks are deleted (the Tuba's, the Euphonium's, the Flute's, the French Horn's and the
  Violin's were, Dec 9; the Piccolo's, Dec 10; the Alto Sax's, Dec 11; the Bass Trumpet's, Dec 13; the Voice's,
  Dec 18).

### The Flugelhorn, reworked (Dec 23, second batch of ten): THE MOTH

Design: `2026-12-23-flugelhorn-rework-design.md` (five designers, two rounds, no pick rounds; four of the five came to the
moth on their own: *Fluegel* is a wing). It has nothing against its enemy: it wants the lamp, and its enemy is wearing it.
`latest_form("FLUGELHORN")` is 2, so a new fight in the app gets the moth; a fight with `forms = [1, n]`, or without
`rework`, is the Flugelhorn it always was (WINGBEAT), byte for byte.

- **The engine** is `bf-sim/src/brain/flugel.rs` (LAMP: the ladder amber, yellow, white, dark; its holds, the hooks) and
  `brain/flugel/{thread,glow,moon}.rs` (LOOSE THREAD, GLOW UP, BIG LAMP). A bar is an attack: CLICK on the first beat, the
  head on the glass on the fourth. The ladder only climbs when an attack lands. `TUNE` scales every damage number, `FRAIL`
  every hit on it; one roll of the dice a whole attack, one a fight.
- **Kept from its lamp.** An enemy that takes it along in every bar (the UKULELE's waves) was never hit: the moth lost 88%
  and stood idle for eleven seconds. Now a lamp that was broken off is owed (`State::kept`): as soon as it is free it goes
  at once, one beat from click to hit.
- **The names.** The specials show as LOOSE THREAD, GLOW UP and BIG LAMP from form 2 on (`bf_core::roster::shown_move`);
  the roster keeps form 1's.
- **The picture** is `bf-content/src/fighters/flugelhorn/form2/`: `act.rs` is what every move implements, `moth.rs` and
  `body.rs` the moth (a plush toy: never a skull, never a bug's belly), `lamp.rs` the shade its enemy wears and the light on
  the floor, `bar.rs` the standard attack, `thread.rs`, `glow.rs`, `moon.rs` the specials, `finale.rs` both ends, `card.rs` the
  VS card; its panel is `flugelhorn_moth` in `shared/panels.rs`. The shade sits on top of whatever the enemy wears, and never
  covers its rim or its number.
- **The light on the floor** dims the rest of the ring only a little (`Lamp::paint`): a dark ring cannot be seen on a black floor,
  and the every-arena check says so. On black floors the pool is amber, because white light on black is only grey.
- **The sound** is `sound_form2.rs`: *Pop Goes the Weasel* (in print by 1853), a line a bar; the horn leaves out the note of the hit
  and the enemy's glass plays it; the POP is the pop. `ending.rs` has the times of both endings, for the picture and the sound alike.
- **It never speaks**, and nothing is written but the banners. The light in the winner's eyes is the viewer's phone.
- **Fights with everything in them:** `fights/dev/flugelhorn_moth.toml` (v VIOLIN: the whole ladder, a loose contact, the post, all
  three specials, K.O. by the falling moon) and `flugelhorn_moth_lost.toml` (v EUPHONIUM: the drinking glass).
- **Balance.** `ballfight pairs --only FLUGELHORN --dmg 0.45 --seeds 12`: it wins 60%, 4% end without a K.O., K.O. at 39 s, at `TUNE`
  2.36 and `FRAIL` 1.6. CLARINET, CONTRABASS, DRUMS, OBOE, ORGAN, SNARE DRUM and TUBA beat it every time; Auto-balance evens the DRUMS (56%) and the VIOLA
  (55%), and brings the reworked UKULELE to 60%. The TURNTABLES (form 1) stay at 75%: they lose to nearly every reworked fighter.

### The Electric Guitar, reworked (Dec 23, second batch of ten): THE ONE WHO NEVER LOOKS BACK

Design: `2026-12-23-electric-rework-design.md` (five designers, three rounds, no pick rounds). It sticks a lightning bolt on its
enemy like a fuse, turns its back, strolls away and never looks at the explosion. One law runs through every move: **if it looks,
it goes wrong**. `latest_form("ELECTRIC")` is 2, so a new fight in the app gets it; a fight with `forms = [1, n]`, or without
`rework`, is the Electric it always was (the riff of bolts), byte for byte. The lightning, the fuzz pedal, the tapping and the
smashed guitar are form 1's, grown up, and so are the four names.

- **The moves.** WAIT FOR IT (standard: catch, plant, turn round, 4 beats, then 2, then 1, thunder always on the 1; the third
  bolt is a dud, and it goes back to look), DISTORTION (a stomp box falls over the enemy and it comes out as a cube that must
  be rolled over its edges), TAPPING (two bolts are its legs; it walks over the enemy and sits down on it), GUITAR SMASH (low:
  the lamps out, the glasses off, the ring broken in two from post to post, the six strings pull it together again, and only then
  the thunder it owed).
- **The clock** is `bf-core/src/thunder.rs`: when what happens in a move and at both ends, in beats, for the engine, the picture
  and the sound alike. Change a time there and all three follow.
- **The engine** is `bf-sim/src/brain/electric.rs` (the bolts, `hold`, `el_pose` 30 times a second) and
  `brain/electric/{square,stilts,split}.rs`; tests in `electric/tests.rs`. Events `el_*`, each described at the head of its file.
  `TUNE` scales every damage number, `FRAIL` every hit on it. The small hits never kill: when the enemy has less left than a
  long thunder takes, the next bolt is the long one.
- **The picture** is `bf-content/src/fighters/electric/form2/`: `story.rs` reads the events, `scene.rs` is one moment, `man.rs` the
  glasses, the neck and the cable, `wait.rs`, `square.rs`, `stilts.rs`, `split.rs` one move each, `finale.rs` both ends, `panel.rs` the VS
  card, `art.rs` the folded lightning, the bursts and the cracks, `ink.rs` the pen, `sprites.txt` the pixel pictures as letters.
- **The ring opens in the picture only.** `Look::ring_split` moves everything drawn along the way toward the camera by its side
  of the line from post to post, so the fight itself does not know. `Look::shadow_off` takes away a ball's own shadow (it
  stands on legs, hangs over the gap). Both answer "no" for every other fighter.
- **The sound** is `electric/sound/form2.rs` and `things.rs` (what is no note: the box, the switch, the glasses). A thunder is only as
  loud as what is before it, so the whole band is silent for half a beat before every one. The cube's own notes are fuzzed and
  clipped as long as it is square. The clap of GUITAR SMASH is laid in `last_bar`, or a `give_way` of the enemy's would swallow it.
- **It never speaks**, and nothing is written but the move names.
- **Fights with everything in them:** `fights/dev/bold_electric2.toml` (v CORNET, won) and `bold_electric2_loss.toml` (v OBOE: the glasses
  land on the winner).
- **Balance.** `ballfight pairs --only ELECTRIC --dmg 0.45 --seeds 8`: it wins 63%, 4% end without a K.O., K.O. at 38 s,
  5.0 hits in 10 s, no shut-outs, at `TUNE` 4.0 and `FRAIL` 1.32 (the reworked TRUMPET, FLUGELHORN, DRUMS and CONTRABASS CLARINET are in). BASS FLUTE, CLARINET, OBOE and VIOLA beat it
  every time (and 94% of the fights with the VIOLA end without a K.O. at even settings, 44% with the OBOE); 14 fighters never do.
  `ballfight balance` evens VIOLA (46%), CLARINET (45%) and the old TRUMPET (58%); OBOE ends at 40% and BASS FLUTE at 61%, a hair outside.
- **Arenas.** `ballfight arenas` on four fights: no moment fails in any of the 17. A nearly black floor has no light to take away, so
  there the box's landing place is lit instead of shaded, its dents have a lit lip and the light of GUITAR SMASH hangs in the air (`HAZE`).

### The Contrabass Clarinet, the tugboat (reworked, Dec 23, second batch of ten)

Design: `2026-12-23-contrabass-clarinet-rework-design.md` (THE TUGBOAT; no pick rounds: five designers, two rounds, and
all five came back with the tug on their own). A small stubborn boat tows something out of a fog behind the far post, and
every shove that lands hauls it a step nearer. `latest_form("CONTRABASS CLARINET")` is 2, so a new fight in the app gets
the tug; a fight with `forms = [1, n]`, or without `rework`, is the foghorn it always was, byte for byte.

- **The engine** is `bf-sim/src/brain/cbclar.rs` (its feet, its rudder, what it holds, the hooks) and
  `brain/cbclar/{shove,mine,kraken,liner}.rs` (TUG LIFE, one bar; OH BUOY; SHIP AHOY; BIGGER BOAT). `TUNE` scales every
  damage number, `FRAIL` every hit on it. Beats are counted from the fight's first (`zero`); the specials start on the
  first beat of a bar.
- **The names.** The specials show as OH BUOY, SHIP AHOY and BIGGER BOAT from form 2 on (`bf_core::roster::shown_move`);
  the roster keeps form 1's.
- **The events** start with `kc_`, `kcm_` (the mine), `kcf_` (the kraken) and `kcs_` (the ship); the design's table says
  what each carries. Hits: `bomp`, `rope_trip`, `mine_touch`, `mine`, `kraken_slap`, `kraken_slam`, `tink`, `stem`,
  `anchor`, `bow_wave`.
- **The picture** is `bf-content/src/fighters/contrabass_clarinet/form2/`: `show.rs` reads the whole fight into what is
  seen when, `mod.rs` places the tug, the enemy and the shake, `scene.rs` draws in depth order; `tug.rs` (a low-poly
  solid at any heading), `rope.rs`, `fog.rs`, `water.rs`, `mine.rs`, `kraken.rs`, `ship.rs` and `panel.rs` (the VS card)
  are the parts, `sheets.rs` draws each on a sheet (`cargo test … sheets -- --ignored`).
- **The lights keep the secret.** The fog shows lights only, one more a step; steel is seen in BIGGER BOAT, or after a
  win if BIGGER BOAT never came. After a loss the rope drags the tug away stern first and one white light is left.
- **The sound** is `sound_form2.rs` and `sound_noises.rs`: *Drunken Sailor* in the fight's key, a line for every shove
  that lands, the same line again after a miss; *up she rises* is the ship's. Theme that suits it: `sea_shanty`, dorian.
  Nobody has listened to it yet.
- **It never speaks**, and nothing is written in the ring: toots, puffs and lights say it.
- **A shove that was broken off before its touch is owed** on the next free beat (`Shove::touched_nobody`): the UKULELE's
  wave picks the tug up on the first beat after its toot in every bar, and it landed nothing in half of those fights.
- **Fights with everything in them:** `fights/dev/contrabass_clarinet_tug.toml` (v VIOLIN: the four moves, a win at
  46.6 s); with `--seed 108` the same fight is lost.
- **Balance.** `ballfight pairs --only "CONTRABASS CLARINET" --dmg 0.45 --seeds 12`: it wins 58%, 5% end without a K.O.
  (VIOLA, SOPRANO SAX and OBOE, which do that with everybody), K.O. at 35 s, at `TUNE` 2.15 and `FRAIL` 1.75. The CLARINET,
  the SUB-CONTRABASS SAX and the UKULELE beat it every time at even corners. `ballfight balance` evens the UKULELE (48%),
  CLARINET (51%), CELLO (43%), VIBRAPHONE (52%), BARI SAX (54%), VIOLA (53%) and SOPRANO SAX (54%).

### The Drums, reworked (Dec 23, second batch of ten): THE WIND-UP DRUMMER

Design: `2026-12-23-drums-rework-design.md` (four designers, two rounds and a vote, no pick rounds). The toy monkey with two cymbals and a key in
its back; you are what is between the cymbals, and hitting it only winds it up. `latest_form("DRUMS")` is 2, so a new fight in the app gets
the toy; a fight with `forms = [1, n]`, or without `rework`, is the Drums it always was (the drumhead's rings).

- **The engine** is `bf-sim/src/brain/drumkit.rs` (CLAP TRAP, the key and its four gears, the topple, the hoop, the slow claps; the hooks) and
  `brain/drumkit/{empty,hat,applause}.rs` (HEAD EMPTY, HAT TRICK, ROUND OF APPLAUSE; tests in `tests.rs`). A gear changes on a bar's first beat only.
  What a clap makes of the enemy depends on how far off it stood (`Out`: hat, coin, pancake, soap). Whoever is thrown is on a `Leg` and `Ball::carried`.
- **The names.** The specials show as HEAD EMPTY, HAT TRICK and ROUND OF APPLAUSE from form 2 on (`bf_core::roster::shown_move`); CLAP TRAP
  has a banner once.
- **The picture** is `bf-content/src/fighters/drums/windup/`: `show.rs` reads the events into plain facts (all of them are known from the first frame,
  so ask for the time before you use one), `monkey.rs` draws the toy as a `Pose` says, `act.rs` says which pose, `foe.rs` what the claps make of the enemy,
  `empty`, `hat`, `applause` the specials, `ends` what comes before the bell and after the K.O., `panel` the VS card. All of it is drawn on
  `fighters/shared/lay.rs`, the Bass Drum's small pixel canvas, which moved there.
- **The giant** in ROUND OF APPLAUSE stands behind the ropes, so it is drawn under them, but the grade darkens that part of the picture: what is still to be
  seen of it after the ropes (`before_all`) is laid on again after the grade.
- **The times of both ends** are in `drums/when.rs`, for the picture and the sound alike. It does not fly to pieces when it loses (`shatters`), and draws the end of an enemy it
  beat itself (`takes_ko`): that one is its ride cymbal.
- **The sound** is `sound/windup.rs`, `sound/windup/` and `sound/toybox.rs` (the toy kit, the key's ratchet, the spring, the clapping crowd).
- **It never speaks**, nothing is written but the banners, and no sound is a voice.
- **Fights with everything in them:** `fights/dev/drums_windup.toml` (won, K.O. by the giant's cymbals) and `drums_windup_lost.toml`.
- **Balance.** `ballfight pairs --only DRUMS --dmg 0.45 --seeds 6`: it wins 61%, 5% end without a K.O., the K.O. at 36 s on average, at `TUNE` 3.05 and `FRAIL` 1.4. ALTO CLARINET, BARI SAX, BASS FLUTE,
  CLARINET, CONTRA-ALTO CLARINET, FLUTE, OBOE and TRUMPET beat it (nearly) every time. Auto-balance evens the CLARINET (51%, handicaps 2.7 and 0.38), the OBOE (47%) and the
  VIOLA (45%); the TURNTABLES (form 1) stay at 61%.

### The Bass Clarinet, reworked (Dec 23, second batch of ten): THE PRIMA BALLERINA

Design: `2026-12-23-bass-clarinet-rework-design.md` (five designers, two rounds, no pick rounds; all five picked it). The most
famous bass clarinet solo there is answers the celesta in the *Dance of the Sugar Plum Fairy*, and the instrument stands on one
thin peg like a dancer on the tip of a shoe: so it is a ballerina who takes itself very seriously, and its shoe is as big as its
enemy. `latest_form("BASS CLARINET")` is 2; a fight with `forms = [1, n]`, or without `rework`, is the Bass Clarinet it always
was, byte for byte.

- **The engine** is `bf-sim/src/brain/bclar.rs` (POINTE: the hop, the plié, one of three figures, the way back off the ropes)
  and `brain/bclar/{catch,nut,timber}.rs` (CATCH ME, TOUGH NUT, TIMBER). Two beats from the peg (`bc_tok`) to the shoe
  (`bc_hit`); then the shoe stays where it is, and the enemy comes back off the ropes and runs into it by itself (`bc_tock`), up
  to three times. `returns` looks for a way back that ends at the shoe on a half beat; about two kicks in three have one.
- **The layers.** Every hit that throws its enemy gives the tutu a layer (four at most), and a hard hit on it tears one off. More
  layers let it whirl round more often before the blow, every turn an early kick on the way (`bc_early`), and from three on the
  rim shoves (`bc_frill`). A hard hit during the plié flips the whole tutu over its head, and it starts again.
- **Kept from starting.** A strong beat that somebody spoils is made good on the next weak one, in one beat (`gate`). A due
  special is waited for two beats and no longer.
- **It may not hide its enemy.** The tutu is wide and stands in front of whatever is behind it: `covers` keeps it beside or
  behind its enemy in the picture, in the standard attack and before the kick of TOUGH NUT.
- **The names.** The specials show as CATCH ME, TOUGH NUT and TIMBER from form 2 on (`bf_core::roster::shown_move`); the
  roster keeps form 1's. `fight.rs::waits` does not ask form 1's `snip::ready` for it.
- **The picture** is `bf-content/src/fighters/bass_clarinet/form2/`: `act.rs` is what every move implements, `body.rs` the
  ballerina, `lay.rs` the drawing board, `toe.rs` the standard attack, `catch.rs` and `sheet.rs` (the enemy with arms, legs and
  a face of effort), `nut.rs` and `soldier.rs`, `timber.rs` and `fir.rs`, `before.rs` the countdown, `finale.rs` and `drapes.rs`
  both ends, `panel.rs` the VS card.
- **The sound** is `sound_form2.rs` and `sound_form2/`: the question is the tune of the Sugar Plum Fairy (1892, no longer
  protected), a bar an attack; the answer is our own run, 5 4 3 2, and home on the blow. The note its shoe cut off is played by the
  enemy, in the enemy's own voice, when its face comes back to the shoe (TOCK). `desk.rs` holds the levels: measured in real
  fights the shoe stands 8 dB over everything else, the last CRACK and the TOCK 10 dB; the silences are silent.
- **The two ends** (`finale.rs`, whose times the sound reads too): the winner is buried in roses, bursts out of the heap and wears
  it as its skirt; the loser dies twice, and out of the wreck its leg goes up for an encore as long as there is time
  (`Lost::encores`). A wreck lies on the floor (`FLOOR`): whoever comes along walks over it.
- **It never speaks**, and nothing is written but the banners.
- **Fights with everything in them:** `fights/dev/bass_clarinet_ballerina.toml` (v PICCOLO: three layers, both versions of
  CATCH ME, all three specials, K.O. by the falling tree) and
  `bass_clarinet_ballerina_lost.toml` (v FLUTE: all three specials and the longest death in ballet).
- **Balance.** `ballfight pairs --only "BASS CLARINET" --dmg 0.45 --seeds 12`: it wins 61%, 2% end without a K.O.,
  K.O. at 35 s, at `TUNE` 1.75 and `FRAIL` 1.7. CLARINET and SUB-CONTRABASS SAX beat it every time, and it beats eleven others
  every time (ACOUSTIC, BAGPIPES, BASS SAX, CONTRABASSOON, ENGLISH HORN, MARIMBA, MELLOPHONE, PIANO, TIMPANI, TROMBONE,
  TURNTABLES). The app's
  Auto-balance evens the four most one-sided pairs that were tried (CLARINET 50%, SUB-CONTRABASS SAX 49%, TROMBONE 46%, TIMPANI 48%).
- **Folded by the ACCORDION** it has no body of its own (`folded` in `form2.rs`: a ball under 0.05 is the Accordion's to draw), and it unfolds
  before it kicks, leaps or plants its tree (`accordion::unfold`): its leg needs the room.

### The Marimba, reworked (Dec 23, second batch of ten): NO PEEKING

Design: `2026-12-23-marimba-rework-design.md` (a marimbist, a fight designer, a video director and a pixel artist, two rounds, no pick
rounds). It is at a piñata party, blindfolded and dizzy, with a mallet as big as itself, and sure that the enemy is the piñata. Every whack
pops a paper cone out of the enemy until it is the famous star, and the next one bursts it. **Whoever holds the turquoise mallet has the
turn.** `latest_form("MARIMBA")` is 2, so a new fight in the app gets it; a fight with `forms = [1, n]`, or without `rework`, is the
Marimba it always was (the mallets off the ropes), byte for byte.

- **The moves.** NO PEEKING (standard, one bar: spin, stagger and two pokes, wind-up, WHACK on the beat; what else it may hit is a corner post,
  the Dad who films, a rope or the floor), and the specials show as YOUR TURN, GRANDMA'S TURN and EVERYBODY'S TURN from form 2 on
  (`bf_core::roster::shown_move`). The fourth turn is the Dad's: it is how a won fight ends.
- **The engine** is `bf-sim/src/brain/marimba.rs` (the state, `hold`, `take` and `release`, `mb_pose` 30 times a second) and
  `brain/marimba/{bar,your_turn,grandma,everybody}.rs`; tests in `marimba/tests.rs`. Events `mb_*`, `mba_*`, `mbb_*`, `mbc_*`, every number of them in
  the design's last table. `TUNE` scales every damage number, `FRAIL` every hit on it.
- **Things to know.** A swing goes on while something only carries the Marimba along (`swept`: a wave, a rug), and ends when it is held or stunned. The
  first whack of a fight and the one after a miss are aimed at the enemy, not at a guess; the second miss in a row comes round with the back of
  the mallet. A tell (`tells::publish`) is only given for a whack at a guess, or the enemy's DODGE would stand over a hit.
- **The picture** is `bf-content/src/fighters/marimba/party.rs` and `party/`: `act.rs` says what a turn may draw (`Act`), `standard`, `your_turn`, `grandma`,
  `everybody` and `finale` are the turns, `gear` the bandana and the mallet, `cones`, `sweets`, `dad`, `hung` (the little star), `wrecker` (the big one), `heap`, `kids`
  the things of the party, `card` the VS card, `sprites.rs` and `sheet.rs` the pixel pictures. The little star hangs where the move names come in, so it is
  pulled up while one is there, and EVERYBODY'S TURN is only named once the Marimba has hit it (`bold_banner_wait`).
- **Folded by the second form's ACCORDION** (`Scene::folded`) it has no bandana and no eyes to be seen, but as long as it has a turn its mallet sticks out of
  the folds: without it the whacks came out of nowhere.
- **The times of both ends** are in `marimba/when.rs`, for the picture and the sound alike.
- **The sound** is `party_sound.rs` and `party_sound/`: the standard attack plays the Mexican hat dance and leaves out its last note, which is the enemy.
  The band holds its breath before every blow, and is silent for a beat before Grandma's.
- **It never speaks**, nothing is written but the move names, and no sound is a voice.
- **Fights with everything in them:** `fights/dev/bold_marimba2.toml` (v BASSOON: every special lands, won with the enemy on its last point) and
  `bold_marimba2_loss.toml` (v ORGAN).
- **Balance.** `TUNE` 2.15 and `FRAIL` 1.45: 64% wins over all 59 opponents at hits x0.45 (16 fights each), 3% without a K.O., the K.O. at 38 s. At
  x0.45 it never beats the CLARINET, the CONTRA-ALTO CLARINET, the TIMPANI and the UKULELE, and about 19 opponents never beat it. Auto-balance evens the
  one-sided pairs tried: CLARINET [1.31, 0.44], CONTRA-ALTO CLARINET [0.73, 0.45], PIANO [0.55, 0.78], BASS SAX [0.61, 1.75],
  TIMPANI [1.27, 0.57], UKULELE [1.96, 0.48] (22% without a K.O.).
- **Arenas.** `ballfight arenas` on the fight v BASSOON, 27 frames: no moment fails in any of the 17.

### The Piano, reworked (Dec 23, second batch of ten): THE NOTE IT DOES NOT DARE TO PLAY

Design: `2026-12-23-piano-rework-design.md` (five designers, fifteen kits, two votes, no pick rounds). A crazy little grand piano wants to play *Für Elise* to its
end, but the last key, the A, is red and wired to a bundle of dynamite. `latest_form("PIANO")` is 2; a fight with `forms = [1, n]`, or without `rework`, is the
old Piano (PIANO ROLL), the same byte for byte.

- **What it is:** the piano itself round its ball: the lid is its hair, two candle flames are its eyes, its grin is keys on a lip of red felt, its pedals are its feet, its wax is its health. Its
  teeth lie as two rows of giant keys along the back ropes; the red key stands behind the top corner. Blue is its own, red is the key's alone.
- **It moves through the whole ring** (the owner, December 24, about the first version, which only ran up and down its two rows: "It's a little boring having the piano only stick to staying on its keys"). For every tune a row comes
  off its rope and rolls out as a road (`road.rs`: `Round`, `Over`, `Snake`, `Orbit`, `Eight`; event `pn_road` with every key's place, `pn_rolled` when it goes back); it dances along it, over the enemy's head too (`pn_head`); it leaps across the ring and stamps in the
  open (`pn_leap`, `pn_stamp`, any of sixteen directions); it struts round its enemy between tunes (`roam`); it walks on the chopsticks as on stilts and hops off (`pnc_off`). In the air its ball is `air`: nothing clashes with it.
- **The engine** is `bf-sim/src/brain/piano.rs` (what it remembers, how it holds somebody: `take`, `Leg`, `Pin`; when a special's turn is: `due`, `turn_of`) and `brain/piano/`: `tune.rs`
  WRONG NOTE (its rounds, four stages, six ways not to dare), `road.rs` the road it dances on, `hammer.rs`, `lid.rs` the keylid, `sticks.rs` CHOPSTICKS, `job.rs` INSIDE JOB, `right.rs` RIGHT NOTE; tests in `tests.rs`. Events: `pn_`,
  `pnc_`, `pnj_`, `pnr_`, described at the head of each file. `pn_pose` comes 30 times a second. Everything is counted in the band's beats from the fight's first (`now`). `TUNE` scales
  every damage number, `FRAIL` every hit on it; one die a tune, one a big blow.
- **Who may take whom.** It takes nobody who is in the middle of a big move (`moving`), and `piano::special(f, o)` is true while a special of its own is under way: the fighters that pick somebody up
  ask it. **A new fighter that carries its enemy off must ask it too**: the test `nobody_takes_it_out_of_a_special` fights every opponent in its newest form. In RIGHT NOTE it takes its enemy out of the ring, onto the red
  key, for three and a half beats (`TAKES_OUT` in `tests/all_pairings.rs`).
- **The song does not feed its fight** any more: with form 2 the same seed is the same fight in every theme. (`MUSIC_FEEDS_FIGHT` stays true for form 1.)
- **The names.** The specials show as CHOPSTICKS (SUSTAIN), INSIDE JOB (GLISSANDO) and RIGHT NOTE (88 KEYS) from form 2 on (`bf_core::roster::shown_move`).
- **The picture** is `bf-content/src/fighters/piano/form2/`: `read.rs` what the events say, `face.rs` which pose (a list of cues), `body.rs` how that is drawn, `rows.rs` the keys and the red key, `road.rs` the road, the piece of keyboard it stamps out of the floor and the red lane of a blow,
  `hammers.rs`, `sticks.rs`, `grand.rs` the big piano, `boom.rs` the explosion and the keys that rain down, `cat.rs`, `finale.rs` the four endings, `panel.rs` the VS card, `mod.rs` who is in front of whom. All of it is drawn on
  `board.rs`, a small pixel canvas. `piano/{keys,holes,ending}.rs` have the times that picture and sound share; the engine has them too: **change them together**.
- **The red key** is a piece of keyboard (half a white key and a black one either side), so that it reads as a key. While the Piano does not dare, and while somebody sits on the key, the light goes down everywhere but there
  (`Data::hush`, `after_grade`); the banner of RIGHT NOTE has the key in its middle (`bold_banner_parted`, `over_ui`).
- **The six ways not to dare** come in any order after the first (it has not seen the key), none twice before all have been (`State::holes`).
- **When the bomb is the K.O.** the explosion runs on through the fight's freeze and is caught up with afterwards (`clock` in `mod.rs`): with the fight's own clock its picture came a third of a second after its bang.
- **In the Main Event** the great cloth with the question hangs where the red key is, so `Look::needs_the_back` has it rolled up seven beats before the ending's A, if the question has hung for three seconds by then, at the latest at `t_reassemble`. The bomb's one white frame
  is left out there (`PictureCtx::no_white_flash`). The Main Event Remaster does the same with its question, and its ribbon has the red key in its middle too (test
  `the_pianos_red_key_is_seen_in_the_remaster`).
- **New hooks**, off by default: `Look::bold_banner_parted` (a side banner's words either side of something in the picture), `Look::title_worn_frames` and `title_worn_frame` (what it wears on the VS card can move), `Look::title_panel_stays` (its panel does not drift along the crack, because its keys lie on it).
- **The four endings** (`ending::Kind`): won before it ever dared: a cat walks down the keys and plays the A (`Cat`); won after it: the red key comes down on its lid with a burning fuse, right where the video begins again (`Falls`); lost
  before: its beaten ball rolls down the row, and now it dares (`Dares`); lost after: the red key comes down on the winner's head (`Hits`). All count back from one A, two beats after the big words are gone. A K.O. in the middle
  of a move ends the move (`Data::of`, `BREAKS`).
- **The sound** is `sound/form2.rs`, `sound/form2/ends.rs` and `sound/noises.rs`: *Für Elise*, *Chopsticks* and *The Entertainer* (all public domain), in the fight's key. The A of the tune is the band's home note, and nobody plays it before
  the Piano does: the bars it plays in get its chords instead of the theme's (`chords`), the composer's own line rests, and where it does not dare everybody is silent (`Mix::ride`, new in `bf-sound/src/mix.rs`).
- **It never speaks**, and nothing is written but the move names.
- **Balance (ground rule 9).** `ballfight pairs --only PIANO --dmg 0.45 --seeds 8`: 58% wins over all 59 opponents, 4% of the fights end without a K.O., median K.O. 40 s, no shut-outs (`TUNE` 3.3, `FRAIL` 1.3). Snare Drum and Sub-contrabass Sax
  always beat it, 15 fighters never do. Oboe and Viola are the pairs that seldom end at even settings (94% without a K.O.). Auto-balance evens eight of the nine one-sided pairs tried (3,000 fights each): Snare Drum [0.75, 0.57], Sub-contrabass Sax [0.91, 0.69], Clarinet [0.97, 0.55], Contrabass [0.75, 0.55], Oboe [1.19, 1.06], Viola [0.95, 1.17], Glockenspiel [0.47, 0.71] and Sousaphone [0.73, 1.73] (6% without a K.O.); the Bass Drum stays at 61% [0.5, 0.75], 7% without a K.O.
- **Checked.** `ballfight arenas`, 14 moments of the road, the leap, the stamp, the stilts, a step on the head, INSIDE JOB and RIGHT NOTE: none that fails to read in any of the 17 arenas or in any mood of the Main Event. `ballfight check` on the dev fight: its `levels` line fails, because the band is
  silent on purpose where it does not dare; the loop is even since its hands tremble into it (`last_bar`).
- **Dev fights:** `fights/dev/bold_piano2.toml` (v the ELECTRIC GUITAR's second form: every move, won by the bomb with 64 of its 1000 health left) and `bold_piano2_lost.toml` (v the HARP: RIGHT NOTE goes off early and it loses all the same).

### The Ophicleide, reworked (Dec 23, second batch of ten): THE MOST FAMOUS SNAKE IN THE WORLD

Design: `2026-12-23-ophicleide-rework-design.md` (five designers, three rounds, no pick rounds). "Ophicleide" is Greek for snake with keys and form 1
was a serpent already, so it stays a snake and plays every famous part a snake ever had. The glass ball hangs on the end of its tail: it is its rattle.
`latest_form("OPHICLEIDE")` is 2, so a new fight in the app gets it; a fight with `forms = [1, n]`, or without `rework`, is the KEYED SERPENT it always
was, byte for byte.

- **The moves.** WHIPLASH (standard, one bar: it slides to your flank, rattles, bites, a hump runs down its keys, and it cracks you like a whip; close
  up it winds round you and you leave as a spinning top; a miss ends flat in the ropes, which fire it back; from 8 keys on it can crack twice, into the
  near ropes and then to the other side), FORBIDDEN FRUIT (LV2: the apple tree; you bite, the cloud comes for the snake,
  and it points at you), SNAKE (LV3: the ring is the computer game of 5 x 5 squares, and you are the last one),
  BAD HAIR DAY (low: it was one of Medusa's hairs all along). Every crack that lands adds one of its keys, 4 to 11: it is longer and reaches further.
  Once a fight each: it grows out of its skin, and it plays dead.
- **The engine** is `bf-sim/src/brain/ophi.rs` (its feet, who holds whom, the hooks) and `brain/ophi/{whip,fruit,board,hair,once}.rs`; tests in
  `ophi/tests.rs` and `bf-sim/tests/ophicleide_fights.rs`. The enemy is taken in one place (`take`) and put down in one (`put_down`); one that cannot be
  taken is bitten all the same. Events `op_*`, `opa_*`, `opb_*`, `opc_*`: the table is in the design's section 8. The body is in nobody's way except on
  the board of SNAKE, where it is a wall.
- **The names.** The specials show as FORBIDDEN FRUIT, SNAKE and BAD HAIR DAY from form 2 on (`bf_core::roster::shown_move`), in the places of SHED SKIN,
  CONSTRICT and THE SERPENT; the roster keeps form 1's.
- **The picture** is `bf-content/src/fighters/ophicleide/form2/`: `show.rs` reads the events, `actor.rs` works the snake out once for the whole fight
  (`spine.rs` how it lies, `head.rs` its five views and its face, `body.rs` the tube and the keys), `fruit.rs`, `board.rs` + `game.rs`, `medusa.rs` + `gorgon.rs` the
  specials, `props.rs` what they are played with, `ends.rs` both ends, `poster.rs` its half of the VS card, `canvas.rs` the pen. It is worked out in the pixels of
  the usual, still ring and moved with the ring afterwards.
- **Behind the ring.** Medusa stands between the arena and the ring, with hooks that were there already: `Look::behind_ring` draws her, `Look::away` says how much
  of the arena's light goes meanwhile (both are the Ukulele's), and `Look::shadeless` takes the ball's own shadow away while it hangs in the air (the Harp's).
- **An enemy close behind its own ball** is bitten from the side (`CLOSE` in `actor.rs`), or the ball would hide the snake's head.
- **An enemy in front of the tree** stands on the snake's face: `clear` in `fruit.rs` keeps the head above it. Folded up by the ACCORDION (its ball's `scale` under 0.6)
  the snake is not drawn, but on its tree and on its board.
- **SNAKE's board** is a bright green because of the every-arena check: a dark one cannot be seen on a black canvas.
- **The times of both ends** are in `ophicleide/ending.rs`, for the picture and the sound alike.
- **The sound** is `sound_form2.rs` and `sound_form2/{horn,moves,noises,quiet}.rs`: the *Dies irae* (Berlioz wrote it for this very horn) through the whole fight,
  Grieg's *Mountain King* a note a square, Haydn's surprise for the bolt. `quiet.rs` is where the band is out: "nothing" in the design means nothing.
- **It never speaks**, and nothing is written but the banners.
- **Fights with everything in them:** `fights/dev/ophicleide_snake.toml` (v FLUTE: every move, two doubles, K.O. by BAD HAIR DAY) and `ophicleide_snake_lost.toml` (v VIOLIN:
  misses, the statue, and it plays dead once too often).
- **Balance.** `ballfight pairs --only OPHICLEIDE --dmg 0.45 --seeds 12`: it wins 59%, 3% end without a K.O., K.O. at 36 s, at `TUNE` 2.3 and `FRAIL` 2.2.
  CLARINET, EUPHONIUM, FLUTE and CONTRABASS beat it (nearly) every time; nine never do. Auto-balance evens the ten hardest pairs: CLARINET 52% (0.65 and
  0.38), FLUTE 49%, VIOLIN 52%, CONTRABASS 46%, VIOLA 51%, PIANO 54%, TENOR SAX 52%, MELLOPHONE 54%, TURNTABLES 52% (0.83 and 1.52); the EUPHONIUM stays at
  34% the first time (0.56 and 0.47) and is even when it is balanced again from there (55%, 0.59 and 0.45).
- **The TURNTABLES** (form 1) only hurt who slides into the ropes when the floor jerks, and this snake is heavy: it won 99% whatever the handicap. So a jerk
  of the floor moves it in full and half as much again (`SLIDES`, instead of `POISE`).
- **Arenas.** `ballfight arenas` on two fights: no moment fails in any of the 17.

## The arenas (Dec 9)

Twelve arenas besides the original: Main Event, Concert Hall, Rock Festival, Neon Grid, Jazz Club, Fiesta Plaza, Barn
Dance, Friday Night Lights, Colosseum, Warehouse Cage, Cathedral, Ice Rink; Main Event Remaster since Dec 24 (design
`2026-12-09-arenas-design.md`, idea pages linked there). The fight file's `picture.venue` names the arena
(`bf_core::fightfile::VENUES`; absent = `original`, today's arena, so every older fight draws as it did) and
`picture.venue_mood` the mood of an arena that has some (`venue_moods(venue)`: purple, red_hot, ice_blue, black_gold and
classic_boxing in both, winter_gala only in the Main Event, emerald only in the remaster). Only the picture reads them: they are not in the search key. New fights start in the Main Event,
purple; the Match-up screen's "Arena" row (with "Mood" while an arena with moods is chosen) changes it. Code:
`bf-picture/src/ring/venue.rs` (each arena's colours, lights, shapes, floor and canvas; `Kind`, `Mood`),
`venue_draw.rs` (lights, stands, crowd, barrier, ropes, glows, air, front layer); hooks in
`ring/{mod,arena,canvas,state,frame}.rs` run only when the file names an arena. The Main Event has a hall and a show of
its own since Dec 23, the remaster since Dec 24 (next two sections).

## The Main Event: "The entrance" (Dec 23)

Aedan's pick ME5 of six refinements of the old Main Event (design `2026-12-23-main-event-entrance-design.md`, plan
`...-plan.md`; idea page https://claude.ai/artifact/FtnMZv18JJogi1ARi9L2Rf). Half the hall belongs to each fighter: an
entrance with a ramp, banners, ring sides and a crowd in the fighter's colours and **the cloth of its own card pattern**.
Six moods, each with its own sign frames, canvas print, clothes, fountains and lamps. Old fights in the Main Event get
the new look too. The original arena and the other eleven venues are untouched, byte for byte.

- **Code:** `bf-picture/src/ring/entrance/`. `mood.rs` (every colour and choice of a mood), `cloth.rs` (cloth cut from the
  card's panels), `hall.rs` (the still hall, the crowd, the boards of those who asked), `gates.rs` (entrances and sign frames),
  `people.rs` + `people/` (the crowd's pictures, baked by `studio/tools/entrance_people/bake.py`), `signs.rs` (the health
  signs and the specials' cloths), `front.rs` (what stands before the signs), `show.rs` (fountains, weather, confetti,
  the great cloths), `words.rs` (count, FIGHT!, K.O.), `walk.rs` (the card, the walk in, the way back), `under.rs`
  (comment, WHO WINS?, CALLED IT). `Entrance` in `mod.rs` holds it all; `PictureCtx::entrance` is `None` elsewhere.
- **The card** is the Main Event's own (no shatter): it folds up into the two entrances and the balls roll down the ramps
  into the ring. `title/` still lays it out (names, balls, plates, opening) and the looks' `title_*` hooks all work in it;
  `ball_picture` draws a ball with all it wears and with its stickers. `ring::main_event_cover` is the desk's preview.
- **Health** is on two signs over the entrances (y 96 to 164), drawn on the finished picture so no dimming reaches them.
  They hang at the back of the hall: what a fighter or an effect puts there passes **before** them. `front.rs` notes
  which pixels the looks' hooks have painted (it compares the picture before and after them, and knows a dimmed, tinted or
  grey hall from a thing), and lays these back over the signs. A look whose `canvas_overlay` paints the *hall* (the Bass
  Flute's umbrellas over the crowd) says so with `Look::paints_hall`. Damage numbers keep below the signs (`NUMBER_ROOM`).
- **The halves' light** follows the health on screen only (`Now::power`), never the result; no half is under .5.
- **The round board behind the ring** ends at the inner edges of the two ramps, with a post at each end (`hall.rs`, `GAP`): the
  ramps come to the ring through its round. It once ran over the top of both (Aedan, Dec 24).
- **The card's cut** runs along another line than the classic divider: a look that works on the card itself (`Look::over_title`,
  the Accordion's folded half) asks `PictureCtx::card_divider` for it. `PictureCtx::is_main_event` is there for the rare
  thing that must differ here (the Trumpet's shaft of light, which has a hall above it to go up into).
- **Never in it:** the app's name, white flashes, a hint at the result.
- **What hangs before the signs the whole fight long hides the health.** Such a thing goes behind them
  (`Look::before_signs`, the Contrabass Clarinet's fog bank) or between them (x 164 to 196, the Contrabassoon's chain).
- **It loops:** on the way back everything on the card runs on the first moments' clock (`t - dur`), or it jumps at the seam.
- Tests: `cargo test --profile quick -p bf-picture --lib entrance` and `-p bf-content --lib main_event` (the loop, the same bytes
  on every thread, the names' room on the signs, the desk's preview).
- **At the next install on Windows** the stored UI pictures that show a Main Event card or the Mood row change (six moods
  now, `matchup` and `shell` above all): look at them and make them anew.

## The Main Event Remaster (Dec 24)

Aedan's second pick, ME1 of the same page: the old Main Event drawn anew in its own layout, as an arena beside "The
entrance" (`picture.venue = "remaster"`, shown as Main Event Remaster; design `2026-12-24-main-event-remaster-design.md`, plan
`...-plan.md`). The same camera, diamond ring, round bowl and round boards; a crowd of the fighters' two sides seen from
the front above and from behind below; the health on a scoreboard under the ring. Six moods: canvas print, lamps, ropes'
hem, clothes, what the crowd holds and what falls at the K.O. are a mood's own, not only its colours.

- **Code:** `bf-picture/src/ring/remaster/`. `mood.rs` (every choice of a mood), `hall.rs` (the still hall and the `Kit`
  of colours and cloths the rest is made from), `boards.rs`, `crowd.rs`, `air.rs` (lamps, fountains, what falls),
  `score.rs` (the scoreboard), `letters.rs` (the enamel letters and the lamp letters), `panel.rs` (comment, WHO WINS?,
  plates, CALLED IT), `words.rs` (the specials' ribbons, count, FIGHT!, K.O., winner, question), `card.rs`. `Remaster` in
  `mod.rs` holds it all. `ring/still.rs` is what it shares with The entrance (still camera, shake, stirs, laughs), and
  `PictureCtx::own_hall`, `own_banners` say that an arena draws those things itself.
- **The card** is its own too: names slam in with the title hits, the VS lands last, and the card bursts like glass while the
  balls leap from it into their corners; at the end its halves slide together again. `title/burst.rs` has the times
  (`Burst`); `card.rs` draws. A ball stands before the names, what it wears or rides behind them.
- **The scoreboard** (y 442 to 501) is drawn on the finished picture, so no dimming reaches it, and lies clear of the apps'
  buttons. The looks' HUD hooks work in it through `ui::hud::HudPlan` (`block`: the names are lamp letters,
  `NameFace::Block`). `ring::score_holds` says whether a name and a special have room; a new fighter's must.
- **Moods in the app:** use `draft::mood_in(venue, mood)`: the mood that arena is drawn in, `None` for one without moods. A
  mood of the other arena falls back to Purple. `draft::VENUES_SHOWN` puts it beside the Main Event in the lists;
  `VENUES` keeps it last. The autopilot's Mood rule counts the last three videos of both arenas.
- **Light that falls over the ring and the fighters is smooth, never dithered** (`air.rs`, `beam`; the same for The entrance's
  beams in its `hall.rs`). It is weaker than one step of the dither, so in steps it was a screen of dots over everybody
  (Aedan, Dec 24). What is painted on a thing (the canvas, the cloth, the crowd's pools of light) may be dithered.
- **Never in it:** the app's name, white flashes, a hint at the result.
- Tests: `cargo test --profile quick -p bf-picture --lib remaster`, `-p bf-picture --lib burst` and `-p bf-content --lib picture`.
- **At the next install on Windows** the stored UI pictures with the arena list, the Mood row or the autopilot's rules change:
  look at them and make them anew.

## Every arena: the rule for every addition (Dec 10)

**Every new fighter, attack, special, effect and arena must work in every arena: the original, the twelve venues,
the Main Event's moods and any arena added later** (the owner's rule, Dec 10, after GLASS SHATTER's glass floor
was lost in the new arenas). It is Boxing's rule: Bar Fight and Stage Dive are outside it, each with one look of its own
(Stage Dive's is the festival). Before a branch with any of those merges:

1. Run the every-arena check from `studio/`: `ballfight arenas <fight file> --fighter K` (K = 0 or 1, the fighter
   with the new work; `--at 9.6,10.1 --only-at` for chosen moments) or `ballfight arenas <any fight file> --roster
   --only <NAME>` (the fighter against the TRUMPET, its latest form, every ability staged). It draws each moment
   in every arena with and without the fighter's own effects (`Picture::mute_effects`) and fails an arena where
   the effects lose more than half their pixels or half their strength (how far the pixels move, colour
   included) against the original, and marks one under 70% as weaker. The sheets (`<out>/*_FAIL.png` and
   `*_WEAK.png`, or every moment with `--all-sheets`) show each arena side by side: look at them too.
2. Fix what fails, then run `cargo test --profile quick -p bf-cli --test every_arena` (known moments held in every
   arena). A new arena must pass `ballfight arenas <file> --roster` for the whole roster.

How to write effects that pass (code: `bf-picture/src/ring/{canvas,floor_fx,frame}.rs`, `bf-content/src/arena_check.rs`):

- **Never assume the violet canvas.** Each arena has its own floor (`Venue::canvas`), from near-black (Neon Grid,
  Rock Festival) to near-white (Ice Rink, Colosseum, Classic Boxing). A piece of floor that an effect draws (a
  slab, a hole's wall) takes `PictureCtx::venue_floor`; a colour painted onto the canvas by scaling its light
  (`light *= colour / CANVAS_RIM`) takes `PictureCtx::floor_paint` in a venue (PIANO's roll does both). An effect
  that changes the floor itself changes the albedo (`Look::canvas_albedo`, venue only: PICCOLO's glass floor).
- **A dark thing needs a light edge on a dark floor.** Black water, a matte black mallet: the Neon Grid's, the Rock
  Festival's and the Main Event's black-and-gold floor swallow them. `PictureCtx::dark_floor` says how dark the
  arena's floor is (0 in the original arena and on every mid-toned or bright floor, 1 on those three); give the
  effect a light edge, or some light of its own, by that much (ENGLISH HORN's water, MARIMBA's DEAD STROKE).
- **Canvas light reads on any floor.** In a venue the canvas pass reflects the looks' added canvas light (decals,
  rings, glows) at least as brightly as the original canvas did, in their own colour (`canvas::fx_gain`), so
  a decal made on the violet canvas still shows on a dark floor, and what the looks darken (a dimmed ring, a
  scorch, house lights down) darkens at least as much, down to black; `floor_fx` then dims a bright floor a little round
  strong effect light, so it does not wash out. Both run only in a venue: the original arena's frames stay
  byte-identical (check with `ballfight frame` against the last release binary).
- **The crowd and its hooks belong to every arena.** `venue_draw.rs` draws its own crowd: anything the original
  crowd does for a look (`crowd_laugh`, flashbulbs on `flash_t`, signs) must be done there too.
- The Main Event's boards and every other drawn name use `names::drawn` (FRENCH HORN, not HORN).

## The music keeps playing (Dec 25)

The owner, Dec 25, 2026: "too many of the attacks cut out the rest of the music. [...] They can cut out music sometimes, or
some of the instruments of the music, but right now it's too much". It holds for every mode, fighter and rework:

- **Boxing.** A fighter's part never turns the band's buses down itself with `Mix::bus_mut`: it asks with
  **`Mix::gives_way`**, for as much and as often as its attack wants. The score holds the band's buses while the parts play
  and `bf-sound/src/music/quiet.rs` grants the whole fight's wishes together: as a rule the band plays on a little softer;
  now and then only its drums and bass play for up to two bars; at most twice a fight everything stops, for a beat and a
  half. After the K.O. a part gets all it asks. (`bus_mut` is still right for a fighter's own bus.)
- **Stage Dive.** `DiveScore::walks`: only an LV3 or a LOW ever takes the band away; at most three full stops a match, eight
  bars apart, and drums and bass alone under some of the others.
- **Bar Fight.** `BarScore::choose_events`: the band stops for a whole aim bar once a side at the most. `BarTurn::breath`: it
  plays through the eighth before an ordinary shot and an LV2, held under the blow in the finished sound (`Hush::breath` in
  `polish/blows.rs`: the master measures it once more after everything else). An attack's `.band(..)` room
  (`composer2/strikes/rows/`) is granted in full about once in five turns, else 6 dB (`music/late.rs`, `granted`).

## The fighters' records, in all three modes (Dec 25)

Aedan, Dec 25, 2026: "Also, Stage Dive needs the fighter records" and "Bar fight also needs the records". The wins and
losses that boxing's intro card shows since Dec 9 are now on the other two modes' cards too.

- **Counting** is the app's (`model/history.rs`): one count a fighter for all three modes together, over the fights
  ticked as uploaded and the videos made and still to post, never the fight being made. In a Stage Dive everybody on the
  winner's side wins and all others lose (`FightRecord::won`); for that the history keeps every side (`DiveMatch.sides`),
  and a row from before learns them from the fight file in its video's folder when the Library has been read
  (`History::learn_sides`).
- **The fight file's** `records` in `picture.opening` is one `[wins, losses]` a fighter: the pair's two, or in a Stage Dive
  everybody's, side after side as `stage_dive.sides`. Any other number is refused (`FightFile::check_records`).
  `convert::apply_intro` writes them for each video; an opened Stage Dive's are left out and worked out again.
- **Stage Dive** (`bf-picture/src/dive/cards.rs`, `record`): a small LED screen on the foot of each ball of the line-up
  card, or under each name in a Free For All; it goes just before the balls lift off, and comes back in the last bar.
- **Bar Fight** (`bf-picture/src/page/bill.rs`, `Record`): a paper slip under each side's name; the balls make room.
- Both show NEW for a fighter without a fight, and nothing at all when "Records" is off (Settings, "Intro card", for all
  modes; boxing's desk has it for one video too) or the file has none. The desk's preview of a Stage Dive is now its own line-up card
  (`content::title_card`), no longer boxing's VS card.

## Bar Fight (Dec 17)

Bar Fight is the Studio's second game, beside boxing: design `docs/studio/2026-12-17-bar-fight-design.md` (approved by
Aedan on Dec 17, 2026; its sections 5 to 9 are the rules, its Appendices A and B, also
`docs/studio/bar-fight/attacks.csv` and `specials.csv`, the 60 attacks and 180 specials), plan
`docs/studio/2026-12-17-bar-fight-plan.md`. Two teams of one instrument, 1 to 4 balls a side (3 by default), float on
a page of music two phone screens wide and trade two-bar turns: the shooter aims through the first bar and its shot
lands on the one of the second, its later hits on that bar's eighths. Each side has 1000 HP split over its balls; every
fighter shoots its own attack and fires its own three specials (LV2 from 0:08, LV3 from 0:24, twice a match each; the
low special once its side is under 250); the notes printed on the page are cover, and nobody moves. The last ball to pop
loses: the search keeps the matches whose K.O. lands between 0:48.5 and 0:53.5 of the 61 s video. A follow cam glides with every shot, and Composer 2
writes the music turn by turn (only the shooter's side plays; the band keeps the groove).

**The switches show the games in `OFFERED`** (`bf-app/src/model/draft.rs`). A game that is in the code before it is ready
is left out there and nowhere else: a file of it still opens, and the command line still makes one. All three games are
offered since Dec 24, 2026, when Aedan asked to merge Bar Fight (#124) and Stage Dive (#126) and to install both.

**Bar Fight is outside the every-arena rule** (the section above): it has one look, the counter of a soda bar, and no arenas
(its own arenas, when they come, get a rule of their own). It must not change any boxing arena drawing, nor anything
else of boxing: boxing's fights, files, frames, sound and searches stay byte for byte as they were.

- **Who it offers.** Each game offers only the fighters it has moves for, because new fighters go to Boxing first
  (Aedan, Dec 22, 2026: "For future reference when adding new fighters, it will only be to the Boxing mode first. They
  can be added to the other modes when I ask."). One function says who has moves in which game, each game from its own
  kits: `bf_content::has_moves(game, fighter)` (`bf-content/src/moves.rs`), in Boxing the whole roster, in Bar Fight the
  fighters in `bf_barfight::kit::KITS`, in Stage Dive those in `bf_dive::kit::KITS` (a Stage Dive is asked about
  everyone in it, not only its pair). Nothing else works it out: the app's roster carries the answer
  (`RosterEntry::has_moves`, filled once in `engine/content.rs`) for the desk's fighter list, the autopilot, the request
  list and whatever starts by itself, the engine asks it for every draft and job, and `ballfight` for every fight file
  it is given and every pair it lists. A fighter without moves is left out of a game's lists ("1 fighter is Boxing only
  for now."). A pair that has one is never changed: it stays, says why it cannot be played (`wording::no_moves`), and
  nothing is searched, balanced or rendered for it. A new game answers in the `match` of `has_moves` and with its words
  in the two `no_moves` (`moves.rs` and the app's `wording.rs`); nothing builds until it does.
- **The rules since Dec 23** (the design's sections 5 to 9 but for these; the module notes of `bf-barfight` say each in
  full). Nothing is swallowed: a note in a shot's way is torn and takes half of it, a dome throws half the blow back at
  the shooter, what is left of a blow that popped a ball flies on to the nearest other one, and every special reaches
  somebody. A side's shots in a row on one ball make a chord (the second rings after it by a quarter, the third by half
  and closes it). Ice steals the enemy's next turn, so a side can shoot twice in a row. Shots hit harder from 0:34 and
  again from 0:42. What a crash or a splash is drawn over it also hits, and SUDDEN DEATH's volley never pops the last ball
  but one. Nobody shoots only to open cover any more (records that say so still read). An LV3 is worth at least a tenth
  more than its fighter's LV2 (`tune` keeps to it). A match in which a dome threw the last blow back is won by the side
  that did not shoot. The first bar is the fight bill's alone: turn 1 aims from bar 2's one, when the bill has gone
  (`time.rs`, `LEAD_IN`; Aedan, Dec 25, 2026: "In bar fight, the first attack shouldn't start before the intro card goes
  away"). A bar count at which only one side could land the K.O. is played one bar longer or shorter (`fit_bars`).
  `cargo run --release -p bf-barfight --example tune -- --table` prints how the rules play (empty turns, wasted
  specials, who wins) beside their aims: judge a change of the rules by it.
- **Giving a fighter its moves here,** only when Aedan asks for it. The Voice's commit, `8ac7c0e4d`, is the example.
  1. Its rows: its attack at the end of `docs/studio/bar-fight/attacks.csv`, and its LV2, LV3 and LOW, in that order, at
     the end of `specials.csv`: its four Boxing moves in the tables' own words for flights, landings and forms, with
     when they hit in `beats` (`0:0.5 2:0.5`: the eighth of the hit bar, and what share of the attack's number lands on
     it; an LV2's and LV3's shares add up to the form's worth) and what it does otherwise than its form in `how`. Its name
     there is its roster key in any capitals (only HORN goes by another, "French Horn"). The design's text and its
     Appendices A and B get the same rows and the new counts.
  2. The counts of kits: in `studio/tools/bar_fight/make_table.py` (60 in the table's heading, 60 and 180 in `main`),
     `bf-barfight/src/kit.rs` (`KITS`, `powered`, the test `form_counts`), the tests of `bf-barfight/examples/tune.rs`
     (420 is 7 times the kits) and `LOOKS` in `bf-picture/src/page/looks.rs`.
  3. The table: `python3 studio/tools/bar_fight/make_table.py` writes `bf-barfight/src/table.rs`. It takes the
     tricks and what passes cover from the rows' words, so read the new kit there; what the words get wrong goes in the
     script's `HAND`.
  4. Its four numbers, from `studio/`: `cargo run --release -p bf-barfight --example tune -- --only <FIGHTER> --write`
     (about a minute) writes its line in `bf-barfight/data/power.json`: the fighter's power, then what its LV2, LV3 and
     low special are times the table's. The win share it prints last is to be about a half, unless its power stands at an
     end of its range (0.8 to 1.25: what is left then is its character). Every other power stays as it is, so no other Bar Fight match changes; `--write` without `--only` tunes
     every fighter again, which changes them all.
  5. Its shots' look: a row in `LOOKS`, with a `Glyph` that says its attack (a new one if none does) and as many shots
     as the attack has hits. What a trap leaves on a ball and what a crash drops, where its words name a thing, are in
     `trap_glyph` and `crash_glyph` beside it. And its show, which draws its four attacks in place of all that: a file in
     `bf-shows/src/fighters/` and its row in `fighters.rs`, `Show::STUB` until it is drawn (guide:
     `docs/studio/bar-fight/shows.md`).
  6. A match of its own in `EXTRA` of `bf-picture/src/page/tests.rs`, from a seed in which it fires all three specials
     and a K.O. comes (`ballfight story <file> --seed N` names both). Choose it after the power, which is part of the
     match. `PAIRED` stays as it is, so the matches that other tests name keep their places.
  7. The tests, in release: `-p bf-barfight`, `-p bf-picture --lib page::`, and `-p bf-content` with `--test bar_kits`
     and `--test bar_picture`. Then look at its shot, its three specials and its cards
     (`ballfight frame <file> --t SECONDS --out <file.png>`), and say in its own section of this file what it got, as
     "The Voice" does. The app and `ballfight` offer it by themselves.
- **The fight file.** `game = "bar_fight"` (`bf_core::fightfile::Game`; a file without it is boxing) and a
  `[bar_fight]` table: `balls` (1 to 4), `cover` and `mix` (0 to 1; the desk's Balls a side and its Page row's Cover
  and Mix sliders; `BarSettings::DEFAULT` is 3, 0.5 and 0.5). Both are format 2 and written only for a Bar Fight, so
  every boxing file reads and writes as before; a boxing file with a `[bar_fight]` table is refused. A Bar Fight's
  search key adds its game and settings (`fightfile/key.rs`). The sample is `studio/fights/bar/trumpet_vs_tuba.toml`.
- **Where the code lives.**
  - `bf-core`: the two keys (`fightfile/`) and `turns.rs`, the two-bar clock any turn game can share (`Clock`, the
    K.O. window `KO_WINDOW` and `fit_bars` for a game that wants no more than one K.O. turn; Bar Fight, which wants two,
    one of each side, has its own of both in `bf_barfight::time`; the desk shows the bars it plays, `model/draft.rs`
    `played_bars`).
  - `bf-barfight`, the engine (like `bf-sim` it depends only on `bf-core`, and `bf-core/tests/no_std_maths.rs` scans
    it): `Setup::from_fight_file` (`setup.rs`; `BarError` says in plain words why a file cannot be a Bar Fight),
    `run` (`play.rs`: the match of a seed), `Match` (`record.rs`: the turn log the story, the picture and the music
    read), the team brain (`brain.rs`), the shots (`shot.rs`), the 17 special forms (`special.rs`), the seven
    flights (`flight.rs`), the page and its cover (`page.rs`), `world.rs`, the kits (`kit.rs`) and the clock's own
    numbers (`time.rs`).
  - `bf-story`: `bar.rs` (`bar_story`, `bar::judge` against `BarSheet`, `fight_bar`, `bar_balance_target`,
    `TurnMark`). The search, the statistics and the balance take a game's fight as a closure (`search_by`,
    `stats_by`, `auto_balance_by` with the game's `BalanceTarget`); boxing's `search`, `stats` and `auto_balance`
    wrap them and answer as before.
  - `bf-picture`: `page/`, a `BarPicture` from a `Match` and its `BarArt`; the head of `page/mod.rs` says which file draws
    what. `preview.rs` is the desk's empty page; `strike/` is what the fighters' shows are drawn with.
  - `bf-sound`: `music/bar.rs` (`BarScore`, `score_bar`) and `Bed::play_bar_fight` (`traits.rs`), which the layered
    beds of `music/layers.rs` play: the groove, a kick and snare on each hit, stop time under a side's biggest special, a
    beat's rest and glass on a pop, the low sting, the tape stop.
  - Composer 2 (`bf-content/src/composer2/`): `turns.rs` (`write_turns`: each turn's tune for the shooter's side, a
    special's fanfare by the whole side, the opening bar's turn order and VS, the two victory bars;
    `opening_times`), over `plan.rs`'s `SongPlan::of_turns`.
  - `bf-content`: `bar_soundtrack.rs` (`bar_match`, `build_bar_soundtrack`: always the theme's Composed band, then
    boxing's master), `bar_picture.rs` (`build_bar_picture_with`, and `FighterBall`, the one drawing of a fighter's ball,
    which the page's balls and the app's corner-card portraits share), `starter.rs` (`draft_captions_in`: "Trumpet
    vs Tuba BAR FIGHT", "comment the next bar fight", #barfight), `moves.rs` (who has moves in which game, above).
  - `bf-shows`, over all of those: how each fighter's four attacks are drawn, a file each in `fighters/`, and the
    picture everything draws a Bar Fight with (`build_bar_picture`); its bench `show`. A crate of its own so that a
    change to a show is built and seen in seconds.
  - `bf-export`: `bar_job.rs` (`run_bar_job`: boxing's stages, folder, fixes and files around a Bar Fight's
    soundtrack and page, the soundtrack made beside the check frames as boxing's is) and `checks/bar.rs`
    (`hits_on_grid`, `ko_in_window`, and `pre_render`: the shared checks, then those two); `BandPlan::of_bar` in
    `checks/mod.rs`. What both games' jobs share is in `job.rs` (`in_new_folder`, `sound_beside`, `Making`).
  - `bf-cli`: every command reads the file's `game` (below; the helpers `bar_setup`, `bar_match` and `boxing_only`
    are in `main.rs`).
  - `bf-app`: "The app in this mode", below.
- **The app in this mode** (Dec 24). Everything boxing has, for the second game; one desk, one autopilot, one list of videos.
  - **The recipe** (`screens/recipe.rs`): Mode, the first row, turns the pair to the other game; Fighters has Balls a side;
    Page stands in Show's place (Cover, Note heads, the page before the first turn, damage numbers, frame rate).
    `Draft.game` and `Draft.bar` are saved only when not boxing's defaults; `engine/convert.rs` writes the fight file. A
    pair the game has no moves for is said once, in the fights panel, with "Make it Boxing"
    (`ViewModel::pair_has_no_moves`).
  - **Nothing is lost** (`state/kept.rs`): each game of a pair keeps its balance, fights, stars, pick, captions and stopped
    search, and so does each of the last four pages; "Undo" in the fights panel brings the last page that had fights back. A
    new search setting goes on `Kept`'s one struct (`Found`), or it is lost on a Mode flip.
  - **Where a page comes from** (`ViewModel::start_bar`): a rematch has the first video's balls and page, a new pair those in
    Settings ("Bar Fight"). The desk and the autopilot ask the same function, so a video made at night is the one the desk
    would make (`a_nights_bar_fight_is_the_desks`).
  - **Health is of a page.** A check counts only for the balls, cover and note heads it was made with (`HealthRow::is_of`);
    for any other page the desk says "Not measured for this page yet".
  - **The autopilot** (`MakeAs`): "Make them as: As asked, Boxing, Bar Fight" sets every row, a row's own switch that one;
    it starts on Boxing (Aedan's pick) until he saves another with "Save as my usual run", and the run that starts by itself
    uses the saved one. A Bar Fight's row in the run plan has "3 a side" and "Cover 50%" where boxing has arena and mood.
  - **Fights** are told by their turns (`model/story.rs`, `widgets/turn_strip.rs`): the strip stands on the cards, the
    review wall and the Story lane, and a block says its turn in words. `TurnMark.pops` are balls that are out;
    `TurnMark.glasses` are glasses that broke with the ball still in (one or two a side), which the words, the highlights
    and a card's pictures count apart. Tags name what is rare among the pair's own fits.
  - **Numbers are read, never typed:** the K.O. window of either game from `model/shortlist.rs` `ko_window`, move names from
    the kits through `wording::move_name`, a pair's names through `wording::pair`. A retuned fighter needs nothing here.
  - The engine's side: `Fought` (`engine/balance.rs`: balance, measuring, health, the finder) and `Seeded`
    (`engine/search.rs`: the search and the finder); `takes.rs`, `frames.rs`, `jobs.rs` and `content.rs` make its preview,
    card frames, render and line-up card.
  - **Speed.** `bf_story`'s search hands out blocks of up to 32 seeds and wakes one worker a block; what it finds does not
    depend on the workers (`a_bar_fights_search_is_one_match_after_another`). It has **not been measured on Aedan's PC**. To
    do, once: `ballfight search studio/fights/bar/trumpet_vs_tuba.toml --stop 5000 --workers 1`, then with 4, 12 and 23, and
    `ballfight balance` of the same file; write the five numbers here. Aim: with 23 at least 8 times one worker's speed.
- **The look** (Dec 23; plan `docs/studio/2026-12-23-bar-fight-better-plan.md`, which replaced the desk of Dec 18). The page
  lies on the counter of a soda bar at closing time, seen from straight above: bottles behind it, neon along its edge, one
  warm lamp that stands over whoever is on (`place.rs`, `lamp.rs`, `mood.rs`: one mood, every number of it in `MOOD`). It
  is a sheet torn out of a book, each half washed in its side's colour, so every match looks another (`lit.rs`).
  Every ball is a glass of its side's drink on a square mat, the real instrument in it; the drink is its HP, a gauge at the
  mat's foot says the same at a glance, and what it loses stains the page (`glass.rs`, `mat.rs`, `spill.rs`, `pose.rs`).
  Nobody speaks, no hands, nothing alcoholic.
  - **Each fighter has a show** (guide `docs/studio/bar-fight/shows.md`): its four attacks drawn in full by its own file in
    `bf-shows/src/fighters/`, with the verbs of `page/strike/`. A show gets the turn as it was played and can change nothing
    about it. An attack left at `Act::OLD` is drawn by its form (`shots.rs`, `specials.rs`). The benches: `show NAME` for a
    show, `film NAME NAME` for moments of a whole match as its video has them (`--at 44:48:0.25`, `--strip`, `--told`).
  - **The ten of December 2026** (kits 51 to 60, BASS RECORDER to VIBRAPHONE; Aedan, Dec 25, 2026: "Add the remaining
    fighters to Bar Fight and Stage Dive"; "Both should do the team-brainstorming method"). Five designers pitched and
    judged in two rounds, then every attack was drawn, shown to critics who did not know the idea, and drawn again
    where they could not read it, twice. What such a critic cannot name in one look is not finished: that found a letter by
    accident, a lump that looked like dung, and seven jokes nobody understood. What they needed from the engine is in it for
    everyone: the verbs `instrument` (a side's instrument out of its glass, a solid thing) and `no_mat` (a ball's mat is not
    drawn: the show has taken it), and a mirrored EVERY BALL whose second round comes back the other way. Their
    matches in the page's sample are each against the next of the ten.
  - **An ordinary attack ends in three ways,** so a fighter that shoots it eight times in a video is not seen doing one
    thing eight times. Which one comes is `Match::nth` (`bf-barfight/src/read.rs`) by threes, for the show, its wind-up
    (`cues/winds.rs`, the table `AGAIN`) and its notes (`bf-content/src/composer2/strikes/`) alike. What each of the 240
    attacks shows is said in a line in `docs/studio/bar-fight/attacks.csv` (`note`) and `specials.csv` (`what_it_does`):
    read them before a new attack is drawn, no two fighters have the same one.
  - **The screen** (`cards.rs` has every time): the video opens on the fight bill, which the music plays and tears away in
    its first bar, and ends on the next fight's empty one, so it loops (`bill.rs`). Over the page: the board with both
    sides' HP and the turns (`rail.rs`), the slip with a special's name and NEXT (`slip.rs`), the ring (`ring.rs`), the
    numbers and K.O.! (`hud.rs`), the winner's photo (`photo.rs`). A word is at least 14 pixels high, inside the phone's
    safe zone, and over no ball that matters: a slip that would hide a blow is torn off before it.
  - **The camera** (`camera.rs`): the aim, then the hit, each one picture found by one function (`solve`): what must be
    whole in the free part of the screen (20 to 340 across, 176 to 500 down, clear of the phone's buttons), and how close
    it may come (`AIM`, `HIT`, `Z_MIN` 0.75 to `Z_KO` 1.6). No blow lands out of that part, whatever its beat. It films a
    turn by what it strikes; an attack that plays on somewhere else (at the shooter's, on the page's edge) has a row in
    `camera/acts.rs`.
  - **It draws through the Boxing look kit**, `bf_picture::boxlook`: `page/world.rs` hands `Kit::draw` the balls and the
    page's own stages as the kit's `Hooks`. The kit is every new mode's: do not change `boxlook/` for Bar Fight. Boxing never
    calls it, so nothing here can change a Boxing frame.
  - **The frame budget:** in release and on one thread, a Bar Fight frame costs at most 2.0 times Boxing's mean frame on
    average and 3.0 times at its slowest, on the sample and on the same fight at cover 1.0 with 4 a side. Check it
    after a change to what the page draws, with nothing else running: `cargo test --release -p bf-content --test
    bar_frame_cost -- --ignored --nocapture` (seconds once it is built; it prints the numbers). On Dec 24 the sample
    cost 1.41 times Boxing's mean on average and 2.58 at its slowest, cover 1.0 with 4 a side 1.36 and 2.61.
  - **The stills:** `BF_STILLS_OUT=<folder> cargo test --profile quick -p bf-content --test bar_look_stills -- --ignored` draws the
    sample at five moments. Any other frame: `film` above, or `ballfight frame <fight file> --t <seconds> --up --out <file>`.
  - **No flash:** a frame's mean brightness moves at most 8 of 255 levels to the next (the last pop may have 18). The quick tests draw the closest
    moments; after a change to the K.O.'s light, a lights-out or the camera, run the whole sweeps by hand: `cargo test
    --profile quick -p bf-picture --lib -- --ignored no_ko_of_the_sample_flashes a_whole_lights_out_never_flashes`. Those
    draw without the fighters' shows; what flashes in a show is found by its bench's `--check`.
  - **Its tests** in bf-picture: `src/page/look_tests.rs` says how it looks, `src/page/tests.rs` what is drawn, when and
    where, `src/page/screen_tests.rs` that the words can be read, `src/page/camera/tests.rs` what the camera must show, and
    several modules of `page/` have their own (the light, the bites, the glass). None holds the bytes of a
    frame: they compare parts of a picture, so a change to the look that keeps its rules passes.
- **The command line.** `sim`, `story`, `search`, `balance`, `frame`, `sound`, `check`, `render` and `hash` take a
  Bar Fight file and fight the match of its seed (`--seed N`, else the file's); `--rec`, which reads a boxing
  recording, is refused for one, and so are `frame --mute` and `sound --played`. `sim` saves the match as JSON and
  prints a line a turn, `story` draws the turns as a text turn strip, `balance --write` writes a Bar Fight's
  handicap only when the answer is in the band, and `hash` prints `left right seed winner t_ko n_turns hash`.
  `levels`, `bench`, `moves`, `events` and `arenas` work on boxing fights only and refuse a Bar Fight in one line. A
  file of a fighter its game has no moves for is refused in one line too, by all of them (`check_moves`).
  `frame` takes `--t SECONDS` as well as `--frame N` (the frame showing then, in either game): `ballfight frame
  fights/bar/trumpet_vs_tuba.toml --t 49.5 --out ko.png`.
- **Tuning** (where the numbers live). Every one of them is part of every match: changing one changes the match a
  Bar Fight file and seed make.
  - The kits: `docs/studio/bar-fight/attacks.csv` and `specials.csv`, written into `bf-barfight/src/table.rs` by
    `python3 studio/tools/bar_fight/make_table.py` (never edit `table.rs` by hand). What a hit deals is in
    `kit::base_damage`, `shot.rs` and `special.rs` (shares of a plain hit's 130). Each fighter's power is in
    `bf-barfight/data/power.json`, and the team sizes' factors are `TEAM` (`play.rs`, with `scale`: the kits'
    numbers are for a K.O. on turn 13 at 3 a side); `cargo run --release -p bf-barfight --example tune` measures
    them, and its `--write` tunes every fighter's four numbers again. `-- --only <FIGHTER>` plays that fighter's pairs
    alone, and with `--write` tunes its four numbers alone: no match without it changes.
  - The balance spread: `bf_barfight::play::SPREAD` (0.15: each hit is times a draw between 0.85 and 1.15, so a
    pair answers its handicap smoothly). The desk's Balance aims at `bf_story::bar_balance_target`: side A wins 40
    to 60 % of the decided matches, and the mean K.O. time, a match with no K.O. counting at 61 s, comes within a
    bar of the mean of the K.O. turns' ones.
  - The clock and the K.O. window: `bf_barfight::time` (`KO_WINDOW` 48.5 to 53.5 s, `fit_bars`, `LV2_AT` 8 s, `LV3_AT`
    24 s, `LOUDER_AT` 34 and 42 s, `LOW_UNDER` 250, `HP_SIDE` 1000, the opening bar's timing, the victory bars) over the
    two-bar clock of `bf_core::turns`. How loud each step is, and how often a special can be fired: `LOUD` and `CHARGES`
    (`play.rs`). The team brain's weights are the constants at the top of `brain.rs`.
  - The story tags: `bf-app/src/model/story.rs`. Photo finish is 12 shown HP or less in a Bar Fight
    (`BAR_PHOTO_FINISH`; boxing keeps 10) and Stomp 275 or more (`STOMP`), each set to mark about as many fits as
    boxing's Photo finish does (9.9 and 9.8 % of 1,261 fits over 12 balanced pairs, boxing's 9.0 %); the design's
    Stomp at 500 marked 0.2 % (ruling R49). The lead counts with `bf_story::bar::LEAD_HYST` (50 shown HP).
  - The camera's zooms and speeds are the constants at the top of `bf-picture/src/page/camera.rs`; the screen's times are in
    `page/cards.rs`.
- **Tests.** The main files: bf-core `src/turns.rs` (`ko_turns_match_design_table`) and `src/fightfile/tests.rs`
  (`boxing_text_unchanged`); bf-barfight `src/play/tests.rs`, `src/brain/tests.rs`, `src/special/tests.rs`, the tests
  beside each module and `examples/tune.rs`'s own (`play::tests::speed` is ignored: run it by name); bf-story
  `src/bar/tests.rs` and `tests/balance.rs`, `search.rs` and `stats.rs` (the closure forms answer as boxing's did);
  bf-picture `src/page/tests.rs`; bf-sound the Bar Fight band's tests in `music/layers.rs`; bf-content
  `tests/bar_kits.rs` (every kit is a fighter's, each once; that a fighter has no kit is no fault),
  `tests/bar_picture.rs` and the tests in `moves.rs`, `bar_soundtrack.rs`, `composer2/turns.rs` and `starter.rs`;
  bf-export `tests/bar_job.rs` and `src/checks/bar.rs`; bf-cli the `bar_fight_*` tests of `tests/e2e.rs`
  (`bar_fight_whole_render`, a whole video, is ignored); bf-app the Bar Fight tests of the lib (in `engine::{balance,
  search, takes, frames}`, `model::{story, draft}`, the `state` tests and `widgets::turn_strip`), `tests/compat.rs`
  (saved drafts, queues, runs and history without the new keys load as boxing) and `tests/ui/` (`recipe.rs`'s Mode and
  Page rows among them).
  **Where they run:** CI runs them all (the release steps above) except bf-cli's `bar_fight_*` tests and bf-app's
  `tests/ui/` and `tests/guide.rs`, which run on this PC through `PC-Tests:` lines; bf-export's Bar Fight clips print a
  notice and pass where no ffmpeg is found. The interface snapshots are made on this PC only
  (`UPDATE_SNAPSHOTS=true cargo test --profile quick --locked -p bf-app --test ui`): the Mode row, the autopilot plan's switch
  and Episodes' Mode column change the desk, small-window, autopilot-plan and Episodes snapshots, made again there
  (ruling R7). This build also ran each changed crate's tests in its cloud container, where these fail on Linux only and
  pass on Windows: 7 bf-core maths tests, 8 bf-picture tests (one ulp from the Python references), bf-content's
  `the_chord_balance_is_pythons`, 4 bf-export tests and 17 bf-app lib tests (Windows paths and the environment);
  `starters::the_crossovers_soundtracks_and_frames_are_the_kits` needs this PC's reference cache.

## Stage Dive (Dec 17 to 26)

Stage Dive is the Studio's third game: a full health fight on a festival stage of any shape. Everybody has 1000 health.
One at a time a fighter walks up to three squares and plays a move of its own on the big beat; at zero health the last
hit sends it into the crowd, and the last side standing wins. The search keeps the fights whose last knock-out lands
between 0:49 and 0:53 of the 61 s video.

Design: `docs/studio/2026-12-23-stage-dive-full-health-design.md` (approved by Aedan on Dec 23, 2026). Every fighter's
ability and three specials, all 240 of them, stand in `docs/studio/stage-dive/moves.csv`: they are the second set, which
Aedan asked for after the first videos ("I want to make sure each attack is unique and interesting ... Review every
fighter and give them all unique attacks") and approved as a page. What he wants kept: walking before attacking, moves in
time with the music, the visuals. The first version of the game (pushing each other off the edge) and its crate are gone;
its design (`2026-12-17-stage-dive-design.md`) still holds for the desk's flow, the festival and the cards.

**Stage Dive is outside the every-arena rule**, like Bar Fight: it has one look, the festival, and no arenas. In its place
every move has to work on every stage shape. It must not change a byte of Boxing or of Bar Fight, in files, matches,
frames, sound or searches.

- **The rules in short.** A turn is one bar at every tempo; turn n hits on video beat 4(n + 1) and starts three beats
  before (`bf-dive/src/clock.rs`). One on one, teams of 2 to 4 a side, or a Free For All of 3 to 6. Thirteen ready
  stages (the plain square goes by the number of fighters) and stages of the user's own: `#` floor, `=` bridge, `.` gap.
  LV2 opens at 0:12, LV3 at 0:24, each back after three own turns; LOW comes once, at 300 health or less. After an LV2 or
  LV3 the side's next turn is a normal hit. Eight percent luck in a hit.
- **What makes a move here.** Every fighter has a small world of its own (a king, a plumber, a tugboat, a moth) and four
  tricks nobody else has. A special is never its ability again, only bigger, and no move is another fighter's. Much of
  what they do stays on the stage and acts in everybody's turns: a marcher, a cobra in its basket, fog, a brick on a head.
- **Everything is on a note.** A move may say when its hits land; the record writes them down at the nearest thirty-second
  note or note of a triplet (`in_time` in `bf-dive/src/tape.rs`), and the check `hits_on_beat` refuses a video that has a
  step or a hit elsewhere. Give a run of quick hits even steps (0.25, 0.125, a third), in the rules and in the drawing.
- **The three dials.** Even is each fighter's own strength over all stages, measured once (`bf-dive/data/tuning.json`,
  written by `cargo run --release -p bf-dive --example tune`, about an hour; `-- rough` in ten minutes after many
  changes; it moves every fight). Pace and Home are found for each match-up on its stage with a few hundred test fights in
  half a second (`bf-dive/src/dial.rs`): Pace makes a normal fight end when the video needs it, Home lets a stage help a
  side up to 60 wins of 100 and no more. The fight file keeps both.
- **The fight file.** `game = "stage_dive"` and a `[stage_dive]` table (`DiveSettings`,
  `bf-core/src/fightfile/dive.rs`): `kind` (`duel`, `teams`, `free_for_all`), `sides` (a list of roster names a side),
  `stage` (`plain`, a ready stage's key, or `own` with `name` and `map`), `start` (`line`, `wall`, `arrow`, `apart`,
  `dice` or `hand`), `squares` (one `[column, row]` a fighter), `pace` and `home`. Format 2, written only for a Stage
  Dive, refused in another game's file; `fighters` holds the first fighter of the first two sides. Samples:
  `studio/fights/dive/`. After a change of the moves, the tuning or the record run `cargo run --release -p bf-dive
  --example matches`: it picks their seeds and the six recorded fights of `bf-dive/tests/matches/` again.
- **Where the code lives.**
  - `bf-dive`, the engine (depends only on bf-core; under `no_std_maths` like the others). `fighters/<name>.rs` holds all
    of a fighter: its kit (names, texts, reach), what its four moves do, and what of it stays on the stage; `fighters/mod.rs`
    lists the 60 (`KITS`, `MOVES`). `moves.rs` is what a move is (its aim, its walk, what goes along), `lasting.rs` what
    stays and the questions it is asked (`Lasts`), `state.rs` a fight in progress, `blows.rs` hits, `shoves.rs` everything
    that moves somebody, `turns.rs` the start, the walk and the end of a turn, `brain.rs` (a fighter tries every move from
    every square it can walk to and takes the best), `tape.rs` luck, time and the log, `play.rs` (`run(&Setup) -> Match`,
    and `staged` to order what is played), `record.rs` (`Match`, the log that everything downstream reads), `judge.rs`
    (what Find fights asks), `memory.rs` (everybody's last walk and every hit so far, for the moves that bring them
    back), `stage.rs`, `lineup.rs`, `lights.rs`, `clock.rs`.
  - `bf-dive-art`, the drawings: `fighters/<name>.rs` draws the four moves of the rules' file of the same name;
    `shapes/` holds what more than one of them needs (little animals, pieces of the floor, things made of blocks, helpers
    that walk by the beat). It lies over bf-content, so that a changed drawing is seen quickly: `build_dive_picture` is
    here, and the app, the command line and the render job call this one.
  - `bf-story` `stage_dive.rs`: facts, timeline marks, tags, the story score.
  - `bf-picture` `boxlook/`: the drawing kit that gives another game's own place Boxing's quality (camera, lit surfaces
    and solids, glass balls, light, effects, post chain, text). Its module docs are its manual.
  - `bf-picture` `dive/`, the picture of a fight, drawn with that kit (below).
  - `bf-content`: `dive_soundtrack.rs` (the match's sound), `composer2/dive.rs` (the tune: only the mover plays, and a low
    note for what hits by itself), `dive_picture.rs`, `starter.rs` (`draft_dive_captions`).
  - `bf-export`: `dive_job.rs` (`run_dive_job`) and `checks/dive.rs` (steps and hits on the beat, the K.O. in its
    window, the same ending, loudness, levels).
  - `bf-cli`: `cmd/dive.rs`. `sim`, `story`, `search`, `balance`, `frame`, `sound`, `check`, `render` and `hash` take a
    Stage Dive; `levels`, `bench`, `moves`, `events` and `arenas` are Boxing only.
  - `bf-app`: `engine/dive/` (finder, takes, frames, balance, render job) and `engine/fill.rs` (Auto's opponents and
    partners); the setup sheet behind the recipe's Match row with the stage menu and the stage builder
    (`screens/match_sheet.rs`, `state/match_sheet.rs`, `widgets/stage_map.rs`); the user's own stages in
    `config/stages.toml` (`model/stages.rs`); requests with teams (`split_match`, `model/requests.rs`); the autopilot's
    kind and fill (`MatchChip`, `model/autopilot.rs`).
- **From the rules to a drawing.** The rules tell what happens in words of the fighter's own: `fight.tell(me,
  say("bowl").at(square).whom(foes))` for the move being played, `fight.does(it, say("bite").on(foe))` for something that
  stays. The record keeps them (`What::Does`, `Comes`, `Goes`), `dive/moves/script.rs` sorts them by move and by thing
  (`Played`, `Stay`), and the drawing asks for them by name (`it.all("bite")`, each with its beat). A drawing is an `Art`
  (`dive/moves/mod.rs`): one function draws a move, one what stays, and two say what becomes of the balls (`Body`). They
  draw with `Fx` (`dive/fx.rs`) and with `dive/tricks/` (a health bar as a thing, a fighter as a card, what is in the glass,
  the LED wall, a piece of the stage cut out and moved, the whole picture bent). Everything is a pure function of the beat.
- **The picture's files** (`bf-picture/src/dive/`; each module's docs say more): `director.rs` reads the match and writes
  the cue sheet (`cue.rs`, `Cues`), and only the numbers and the script read the log beside it; `mod.rs` (`DivePicture`),
  `geo.rs` (a square is 100 units, a ball's radius 42, y toward the camera), `scene.rs`, `places.rs` (who is where when),
  `camera.rs` (the whole video's camera plan, the hit stop, the shakes); the place: `festival.rs`, `sheet.rs`, `led.rs`,
  `show.rs`, `floor.rs`, `pits.rs` (fog and lamps in the gaps nobody can get to: Aedan did not want a crowd there),
  `crowd.rs`, `people.rs`; the fighters: `fighters.rs`, `life.rs`, `moments.rs`, `numbers.rs`, `victory.rs`; the screen:
  `hud.rs`, `banner.rs`, `cards.rs`, `neon.rs`, `runs.rs`, `pen.rs`.
- **A moment of silence.** The hits of MIC DROP and THE LAST GRAIN fall out of one still beat (`Hush` in bf-sound's
  `music/dive.rs`, `hush` in `dive_soundtrack.rs`). It is one of the at most three stops of a match; no other move may ask
  for one without a good reason (Aedan: too many attacks cut out the music).
- **Two things at once.** A move that plays on after its own turn (three pieces of glass that roll home) may keep the stage for
  a moment (`fight.holds(beats)`): whoever comes next takes its steps after that. Who has to climb out of somewhere first (`Takes::Climb`) does that before anything else can have its
  walk or its turn; who gets back onto the stage in the middle of its own walk takes its steps after that (`turns.rs`); and
  whatever an instrument plays that has to wait for a way waits for the next note (`Tape::write`).
- **How loud everybody is.** The master puts each instrument in its place over the band, as in boxing. In a Stage Dive many hit
  on the same beats, so it holds the peaks where they stand before the loudness is set, and then puts everybody back in their
  places once more (`polish::Plan::hold_peaks`; boxing doesn't, and its sound stays as it is). Without that, busy fights at
  fast tempos came out half a dB too quiet and their drums 2 to 3 dB under their place.
- **Rules of the show, from Aedan:** no fighter speaks during a move (no bubbles, written lines or voices; the special's
  name on the LED wall stays), no words popping up over the stage, no crowd sounds, only the mover's own ring shows its
  aim, the camera does not bounce to the beat, the end shows the winner on the stage and nothing else. A creature or a
  thing has to be known at one glance: look at it enlarged, and beside Boxing's when Boxing has the same one.
- **A fighter without moves.** New fighters come to Boxing first, and to Bar Fight and Stage Dive only when Aedan asks
  (Aedan, 2026-12-22). `bf_content::has_moves` (`bf-content/src/moves.rs`) is the one question everything asks: the
  desk's list, the setup sheet's places and auto fills, requests, the autopilot, an opened file and every `ballfight`
  command. The Mic (roster key VOICE) and the ten fighters of Dec 22 got theirs on
  Dec 26, 2026, when he asked for them: today every fighter of the roster has Stage Dive moves.
- **To give a fighter its moves:**
  1. Its four rows in `docs/studio/stage-dive/moves.csv`; its file in `bf-dive/src/fighters/` (kit, moves, what stays, its
     own tests: copy the build of a fighter with moves of the same kind) and its two lines in `fighters/mod.rs`; then the
     counts in the tests (60 and 240; bf-content's `tests/dive_kits.rs` compares the table with the kits).
  2. `a_long_look` in `play/random.rs` with `DIVE_KEYS=<ROSTER KEY> DIVE_FIGHTS=3000` (it is ignored: ask for it): it says
     which fights break a rule of the game, and how. Most faults of a new move are found by it and by nothing else.
  3. Its file in `bf-dive-art/src/fighters/`, a line in `fighters/mod.rs` there, and its scenes in `looks/<name>.txt`: each of
     the four moves once with a `*`, and the odd cases (from the other side, in the back row, two enemies, a gap beside it).
     Then `any_fight_can_be_drawn` in `tests/look/any.rs` with `DIVE_LOOK_ANY=1000..3000`: it goes through fights by the dice
     and names every moment that can't be drawn. What a move meets in a fight (its own thing taken away by an enemy, nobody
     left to hit) is in no scene. And `any_fight_is_on_the_beat` in bf-export's `checks/dive.rs` with
     `DIVE_BEAT_ANY=1000..9000`: every step and hit of those fights is on a note, in the picture and in the music.
  4. Its Even number: the tune example, which moves every fighter's; then the matches example.
- **To look at the picture**, from `studio/`: `DIVE_LOOK_OUT=<folder> cargo test --profile quick -p bf-dive-art --test look --
  --ignored moves` draws the scenes of `looks/*.txt` as contact sheets (`DIVE_LOOK=flute,marching` keeps some), `clips` films
  them with their sound, `stills` draws moments of the sample fights, `strip` the camera's way, `timings` a frame against
  Boxing's. The head of `tests/look/main.rs` lists every variable, that of `stage.rs` how a scene is written.
- **Tests, and what is pinned.** Rules: bf-dive's own, every fighter's in its file; `play/random.rs` checks the rules over
  fights by the dice, and `tests/matches/` holds six recorded fights. Picture: `dive::` in bf-picture, which measure rules
  on fights the real engine plays, not hashes: a change of the engine can move their numbers; bf-dive-art's `look` tests
  go through every scene of `looks/` and a few fights by the dice. Sound: bf-content `src/dive_soundtrack/tests.rs`. Render: bf-export
  `tests/dive_job.rs`. Command line: the `stage_dive_*` tests of bf-cli `tests/e2e.rs` (`stage_dive_whole_render` is
  ignored). Desk: `engine::dive`, `engine::fill`, and `state`'s `match_sheet`, `dive_balance` and `dive_request` tests. CI
  runs them except bf-cli's and bf-app's `tests/ui/`, which run on the PC through `PC-Tests:` lines.
- **Known, and left:**
  - A match-up can be so one-sided on a stage that no dials help. Balance says so and offers the stage where it goes best.
  - A match-up's fights are much alike from seed to seed: there are only eight percent of luck.
  - Once in some two hundred fights somebody goes out by its own move's fault while that move is still going on; what is
    left of the move is played without it.
  - Speaker towers (Aedan: "with potential for things like the Speakers Towers in the future") are not built; what stands
    on a square already blocks walking and lines, so they have their place.

## The colour designs (Dec 9)

Forty-eight fighters have a colour design the owner picked one instrument at a time: Tuba T3 Indigo lacquer, Violin
V30 Baroque, Clarinet C11 Neon, Piano P21 Racing belt, Drums D31 Record, Accordion A14 Keyboard fade, Trumpet TR15
Ember, Organ O33 Equaliser, Euphonium E18 Mortar, Marimba M34 Stage curtain, Flute F6 Three joints, Sousaphone S37
Swirl, French Horn H18 Ember, Timpani TI11 Tempered steel, Piccolo PC9 Gold trim, Trombone TB15 Rose brass, Harp HP17 Dusk, Cello CE13 Classic burst, Electric Guitar EG12 Racing stripes, Bagpipes BP2 Brighter tartan, Ukulele UK18 Palm sunset, Synth SY7 Reverse keys, Turntables TT18 Hypno spiral, Contrabass CB11 Royal gold, Viola VA9 Peacock and gold, Bari Sax BR16 Black to coral, Alto Sax AS10 Silver and violet, Tenor Sax TS13 Lantern, Bassoon BN1 Green rings, Bass Clarinet BC17 Night sky, Oboe OB7 Rosewood and olive, Bass Trumpet BT16 Valkyrie wing, Contrabassoon CF5 Red lacquer, English Horn EH5 Black and mauve, Baritone Horn BH19 Racing stripe, Ophicleide OP6 Silver and olive, Bass Guitar BG11 Pale burst, Snare Drum SN6 Blackout hardware, Mellophone ML7 Gold trim, Flugelhorn FH17 Camo, Cornet CO9 Wine and rose, Soprano Sax SP8 Black, green and gold. Contrabass Clarinet CK8 Deep sea. Soprillo Sax SQ1 Yellow body. Octobass OC8 Amber burst. Sub-contrabass Sax SU2 Brass bell. Acoustic AC9 Cherry burst. Bass Drum BD1 Slate ring. A design is the fighter's model with the paint on it (faces cut into cells), packed
in `crates/bf-content/data/designs/<NAME>.<n>.bfpm` and listed in `bf_content::designs`. The fight file's
`picture.designs = [left, right]` names the design each corner wears (0 or absent: the plain model), so every
older fight draws as it did; the app writes each fighter's newest design into the fights it makes, and the
Match-up portraits show it. FLUTE (a drawn pixel-art flute), TRUMPET and SOUSAPHONE (own sprites) take the design
in their look's `wear`. The paint kit, the review pages' generator and the packer are in `scripts/designs/`
(README there). The real Match-up screen's snapshot (`real_matchup_1440x900`, FLUTE v TROMBONE) shows the Flute's
design now, so it needs updating at the next run of the app's screen tests on the PC.

## The bold effects (attack upgrades, Nov 24)

The owner picked upgraded attack visuals from a review page of all 42 fighters: twelve shared upgrades (hits in
three sizes, weapons that stop on contact, wind-up warnings, a speed-up look, a low-HP spotlight, shields that show
the block, livelier ropes, a level-up pop, status marks, less floor mess), a new look for all four moves of every
fighter, and the special-move names on **side banners** (each fighter's own ribbon from its own side, so two names
can show at once; the 4 s gap between names counts per fighter).

- **Opt-in, look-only.** A fight file asks for them with `picture.effects = "bold"` (a format 2 key; the default
  `classic` is every frame exactly as before, which is what the series' videos and the reference pictures use). The
  app sets `bold` for every fight it builds (`bf-app/src/engine/convert.rs`), except an imported series episode.
  Nothing of the fight, its timing or its sound changes.
- **Where:** the toolkit and the ring's own upgrades in `bf-picture/src/bold/`; each fighter's moves in
  `bf-content/src/fighters/<slug>/bold.rs`, behind `if p.bold` in its look.
- **How to build or change a fighter's bold moves:** `docs/studio/bold-effects.md`. A new fighter needs a `bold.rs`
  too (without one its moves are drawn classic inside a bold fight, which works but looks plainer).
- **Hit effects (Dec 5):** inside the bold effects every hit shows its damage (fast hits add up, CRIT!, a big red
  K.O. blow), each ball wears a thin HP ring, the hit ball flashes white, heavy hits set off camera flashes in the
  crowd and crack the HP bar, the hit side of the HUD jolts and the loser's bar breaks up at the K.O.
  (`bf-picture/src/bold/hits.rs`, design `docs/studio/2026-12-05-hit-impact-design.md`). `picture.hit_fx = false`
  turns them off for one fight; there is no app control.
- **Hit effects, round 3 (Dec 9):** the sizes of hits are now measured per fight (`hits::Scale`: a fight's
  biggest few blows are heavy, at most one every 2.5 s), and the numbers, CRIT!, the pops, the crowd flashes, the
  shake and the bar crack all share that one scale, in old and new fights alike. The finishing hit is found by the
  order of the events (`hits::fight_events`), never by comparing rounded times. Numbers are white with an edge in
  the hitter's colour and gold only when heavy; a combo's `N HITS` steps up at 5 and 10 hits; rope slams, dodges
  and blocks are named (a fighter shows one DODGE and one BLOCK at most every 1.5 s); the HP ring is bolder and
  keeps the lost piece for half a second; the K.O. number counts the finishing combo, the loser's ring bursts and
  the winner's turns gold; a heavy blow shakes all four ropes and the K.O. sets off a storm of camera flashes.
  Design `docs/studio/2026-12-09-hit-impact-round3-design.md`.
- **Looking at moves without rendering:** `ballfight moves <fight file> --out <new folder> [--zoom] [--kinds ...]`
  draws contact sheets of the frames round each kind of event. `fights/dev/bold_<slug>.toml` (against the target
  dummy) and `bold_<slug>_low.toml` (against a real fighter with the odds against it, for the low-HP move) exist
  for every fighter.

## Voice Engine 2 (realistic instruments, from Nov 26)

Voice Engine 2 is the Studio's own instrument synthesizer. Since stage 1b each instrument family has its **own built
engine**, modelled from how the instrument physically works and judged by ear, with real recordings as the reference
for facts (the owner's rule, 2026-11-26): the piano is the struck-string engine (`strings.rs` with `board.rs`, the
owner's pick P16), the organ the pipe engine (`pipes.rs`, O8); since stage 2 the acoustic, electric, bass guitar,
ukulele and harp play the plucked-string engine (`plucked.rs`, the picks A6, E2, B3, U6, H3), with a wooden body
(`body.rs`) for the acoustic, the ukulele and the harp and an amp and cabinet (`amp.rs`, through the voice's
`Space.amp`, playing on the fighter's whole bus in the Composed polish) for the electric and the bass; since stage 3
the violin, viola, cello, contrabass and octobass play the bowed-string engine (`bowed.rs`, the picks Vn3, Va3, Vc1,
Cb1, Oc2: a string held by a bow's friction, its twist, the player's ear, the body; plucks as the string's modes); since
stage 4 the saxophones, clarinets, oboe, bassoons, bagpipes and accordion play the reed engine (`reed.rs`, the picks
Ss2, As2, Ts2, Bs2, Cl1, Bc1, Cc1, Ob1, Bn1, Cf2, Bp1, Ac1: a reed valve on a bore of tuned resonances, the register
vent, the player's tuning and ear; the accordion's free reeds; the bagpipe's grace notes and held drones);
since stage 5 the trumpet, cornet, flugelhorn, horn, mellophone, trombone, euphonium, tuba and sousaphone play the brass
engine (`brass.rs`, the picks Tp1, Co1, Fh1, Hn1, Me1, Tb1, Eu1, Tu1, Su1: the lips a mass on a spring against the
horn's resonances, the blare of the bore, the player's ear made offline into `brass_tune.rs`, mutes and the hand) and
the flute and piccolo the flute engine (`flute.rs`, Fl1, Pc1: an air jet driving the tube; since Dec 22 the bass
recorder too, Rc1, its chiff and its windway four more numbers); the VOICE (Dec 18) has a
family engine of its own, the sung engine (`sung.rs`, Vo1: the folds' buzz through five vowel formants and the
singer's ring, built without a listening round); since stage 6a the
marimba plays the struck-body engine (`struck.rs`: a bar's modes struck by a mallet on a nonlinear spring, its
tube; since stage 6e the pick Mc of the marimba round 2: the real bar's longer ring and overtones, the wood's knock,
every stroke its own, and the part's notes into its tone stage at 0.35 of their level, unsqueezed); since stage 6f the
three newest fighters join their families' engines, built here without a listening round and waiting for the owner's
pick by ear: the ophicleide (Op1, a keyed brass cone: keys over big side holes, a note through an open key a little
brighter, key clicks) and the baritone horn (Bh1, between the trombone and the euphonium) on the brass engine, the bass
sax (Bx1, under the bari) on the reed engine. The snare drum, the bass drum, the DRUMS kit and the timpani keep the
sound they have today: Aedan
heard every built drum (rounds 1 to 3, the ports of Bd3, Sn8 and Dk8) as worse than today's (2026-12-01). Since
stage 6d they play every technique on that same sound (`synth_drums.rs`: today's strokes at any sample rate, each
technique built from their parts, a hi-hat and a ride in the kit's own style); a voice names them with
`Voice::techniques`, not `Voice::engine2`, so their fights and every plain note stay today's, byte for byte, and only a
note the composition system asks some other way (`MusicCtx::note_played`, Composed) plays them. Every
instrument plays all its techniques (pedals, harmonics, stops, swell box, picks, slaps, palm mutes, bends...), and
the engines run one note at a time at any sample rate (a plugin could use them later). Stage 1's **recipe** engine (overtones measured from recordings) is kept but played by no fighter. It all
plays only under the Composed arrangement; Classic is untouched, byte for byte. The families follow one stage at a
time, each with its own engine and voice lab, stopping at a listening page for the owner's review
(`docs/studio/2026-11-26-voice-engine-2-design.md`, "Revision: built engines").

- **Where:** the engines in `bf-sound/src/voice/engine2/` (`strings.rs`, `board.rs`, `pipes.rs`, `plucked.rs`, `bowed.rs`,
  `reed.rs`, `brass.rs` with `brass_tune.rs`, `flute.rs`, `struck.rs`, `synth_drums.rs`, `body.rs`, `amp.rs`,
  `eq.rs`; `play.rs` for how a note is played; `space.rs` for width and an instrument's own room; the kept recipe
  engine's format, player and parts); each fighter's instrument in `bf-content/src/fighters/<slug>/voice.rs`
  (`ENGINE2`, built with `Instrument::built`; `RECIPE` the kept recipe voice; the four drums' `TECHNIQUES` instead);
  parts ask for notes with `MusicCtx::note_played`. The built voices' yardstick is `bf-harness/tests/engine2_built.rs` (the listening riffs against the real instruments' octave
  bands and the owner's picks as built); each technique has its own unit test beside its engine. The recordings
  tool is `cargo run --release -p bf-harness --example recipes -- <fetch|study|measure|check|reference|sets>`, the
  measuring `bf-harness/src/e2measure.rs`.
- **The licence rule:** a shipped recipe is measured only from CC0 or "free for any use" recordings. CC BY and
  CC BY-SA sets may be studied (general facts about the instrument), never shipped from; non-commercial and
  all-rights-reserved sets are not used at all. Every set is listed in `docs/studio/voice-engine-2-sources.md`.
  Recordings are never committed (they live in the git-ignored `studio/reference/.cache/`).
- **Adding a family** (a later stage): `recipes fetch` and `recipes study` its sets (PC-only sets by Remote
  Control) and write its sheet in `docs/studio/voice-engine-2-instruments.md` (working parts, every technique, the
  spread across the sources, the published acoustics); sketch its engine from its parts in a voice lab and let the
  owner pick by ear (rounds of named variants); port the pick into `engine2/` (one sample or one short block at a
  time, the sample rate passed in, never a fixed 48 kHz) with a test per technique; give the fighter its `ENGINE2`
  (`Instrument::built`) and add it to `engine2_built.rs`; then `ballfight levels <fights> --write
  crates/bf-content/src/levels_table.rs` for its row, and the speed check (at most 25% slower than before on its
  fights).
- **Playing:** `docs/studio/voice-engine-2-playing.md` lists what a note can ask for (accent, swell, pedals, mute,
  technique, stops, swell box, chord size...) and each instrument's techniques, for the owner's composition system.
- **The band (stage 7):** each theme's real band instruments (basses, pianos, strings, brass, guitars, accordions,
  and a theme's clarinet, sax or flute) play the fighters' Voice Engine 2 voices under Composed, through
  `bf-content/src/themes/band.rs` (`band::play`: the same notes at the same times and strengths; sections as three
  players; a measured level per layer so each bus keeps today's loudness). Drums and percussion, synth-genre themes,
  tonewheel and combo organs and instruments with no fighter keep today's sound. A theme's groove names its band's
  light room (`Groove::room`: club, dance hall, concert hall, stadium, street, rock room, church; one `band_room` bus)
  and its rigs (`Groove::rigs`: a rock band's guitar and bass through the fighters' amps). The survey of every theme
  is in `docs/studio/voice-engine-2-instruments.md`, "The band (stage 7)". A new theme plays a real instrument the
  same way: list the voice in `Theme::voices`, wrap the layer's sound in `band::play` with a `band::Part`, and measure
  its level against the synth it replaces.
- **The review (stage 8, Dec 2):** every built voice and the drums' techniques were measured for clicks, clipping,
  aliasing, tuning, copies and dead techniques. Six faults were fixed (plucked repeats that were exact copies, the
  pulled plucks' and the plain bagpipe note's start clicks, an unsettled reed fingering 76 cents sharp, the flutes'
  soft tongue doing nothing); every approved riff stays within 0.12 dB. Four deeper faults are left for model work
  (the oboe's top notes silent, the octobass's lowest notes and the viola's soft open C out of tune, one loud
  contrabassoon note flat), and the taste list waits on the owner's ear: `voice-engine-2-instruments.md`, "Stage 8:
  the review", and the page "Every Voice, Reviewed".

## How to add a fighter

The default is the **quick route** the 10 older fighters used (the owner's Nov 14 decision, ruling M4-R16): a
faithful-looking, faithful-sounding port, judged by eye and ear. The seed finder handicaps pairs to be fair, so a
new fighter's fights need not match anything bit for bit. A theme is added the same way (its folder in
`bf-content/src/themes/`, its bed, its arrangement table, its card, `PORTED_THEMES`).

1. **Kinds.** Any new weapon or ability is a new module (`bf-core/src/roster/kinds|abilities/` and
   `bf-sim/src/kinds|abilities/`); existing ones are not changed, so no existing fight changes.
2. **Its folder** in `studio/crates/bf-content/src/fighters/<slug>/`, shaped like a merged one (`organ`, `contrabass`,
   `bagpipes`, `bari_sax`, `turntables`): its look, voice and part, card, title pattern, and its musical personality
   (`personality.rs`, 2 to 4 signature motifs). Its colour is a new, unique one in the table of
   `docs/ballfight/RULES.md`.
3. **Offer it:** add the name to `PORTED` in `bf-content/src/registry.rs`, and give it a starter pairing and a home
   theme in `bf-content/src/starter.rs`, as the older fighters have. That puts it in Boxing, and **a new fighter goes to
   Boxing first** (Aedan, Dec 22, 2026): it needs nothing for Bar Fight. That game has no moves for it, so it does not
   offer it anywhere, says "Boxing only for now" where somebody looks for it, and none of its tests asks for a kit. Add
   nothing there until Aedan asks for the fighter in that mode; the steps are then in the Bar Fight section, "Giving a
   fighter its moves here". Stage Dive works the same way ("To give a fighter its moves" in its section): only when
   Aedan asks, and `bf-content/tests/dive_kits.rs` passes without them.
4. **Proof, small:** a short test file like `studio/crates/bf-sim/tests/violin_quick.rs` (its fights against 3 or 4
   different fighters run to the end and a K.O. happens in a normal share of seeds), run with
   `cargo test -p bf-sim --test <slug>_quick`; `cargo test -p bf-content` (the registry and personality tests take
   the new name); and `cargo test --profile quick -p bf-sim --test all_pairings` (about 10 to 20 seconds): every
   pairing, from both corners, fights 3 seeds to the end with no panic, no NaN and nobody leaving the ring. It
   reads the rosters, so a new fighter is in it as soon as its roster entry is; after a new weapon kind, run it
   once with `ALL_PAIRINGS_SEEDS=40` too (about 2.5 minutes). It caught TUBA v VIOLIN and BASS GUITAR's runaway
   dash in 1.8.1. Then from `studio/`, with a fight file for the new pairing:
   `ballfight search <fight file> --stop 10`, then `ballfight render <fight file> --out <folder> --seed N` with one
   of its fits. Look at a few frames (the card, mid-fight with an ability, the K.O.; `ballfight frame <fight file>
   --frame N --out <file.png>`) next to the old episode's look; the render's own checks pass, or the report says
   which one fails and why that is acceptable.
5. **Every arena:** `ballfight arenas <fight file> --roster --only <NAME>` passes (section "Every arena", above),
   for a new fighter and for every new attack or effect of an old one.
6. `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`
   and the tests above (not the whole suite: CI runs that), on this PC (from the cloud: `PC-Tests:` lines, above),
   then the release steps above.

**The exact route (optional)**, used by the 20 kit fighters in milestone 3, only when a fighter must match a Python
reference bit for bit: export its references from the frozen kit (`python -m tools.studio_export fighter_<slug>`,
then `cache fighters/<slug>`, with the Python and environment of `studio/README.md`; an export reads the kit and
never writes to it), then pass the gates of
`docs/studio/2026-11-11-ballfight-studio-plan-m3-kit-roster.md` Task 6 step 5: `cargo test -p bf-sim --test
fighter_<slug>` (and with `-- --include-ignored`), `cargo test --profile quick -p bf-sim --test fighter_<slug> stats`,
`cargo test -p bf-content --test look_<slug> --test voice_<slug> --test sound_<slug>` (and with
`--include-ignored`), and milestone 1's `replay`, `golden_frames` and `stems` unchanged.

## What is left

1. **Milestone 6 is finished:** the user guide and version 1.0.0 shipped, and every version since has its
   `studio-v*` tag. New fighters and themes follow the steps in this file.
2. **Milestone 3's last two tasks** (62 and 63): the long measurement runs and the tidy list. The measurements file
   says which sections are still empty and why.

## Known limits

- **The render fixes what a check would fail instead of stopping** (Aedan, Nov 18, 2026: "All tests that would
  make the render fail should be fixed rather than just stopping the render"). `bf-export/src/fix.rs` holds the
  fixes and its table: when the safe-zone check fails the count-in is kept inside the safe zone and the checks run again
  (this cures FIGHT! at 138 BPM; anything still sticking out is only noted: the safe zone never stops a render, Aedan,
  Nov 22, 2026), a fighter covered by the music is turned up there, and where 12 dB is not enough the music is turned
  down there too (band), the loudness is evened out (levels), the loop point's sound and picture are joined, and a
  finished file that fails its own checks (or an ffmpeg that stops) is made once more with the flashes held one under
  the rule. Focus and flashes have no check and no fix since 1.31.0: there is no lens blur since 1.30.0, and a guard on
  every frame given to ffmpeg keeps the flash rule. Each fix leaves a passing video exactly as it was and adds a
  sentence to its check's summary. **No check stops a render** (Aedan, Dec 2, 2026, after the band check stopped a TUBA
  vs SOUSAPHONE render): a check that still fails after its fix (and the finished file's one re-make) is only noted
  and the video is made anyway, under either arrangement (`checks::never_stop`, in `job.rs`); the app's Music view
  notes it the same way, so a take is never kept off the queue by a check. Only a fault that leaves no video (a
  frame that cannot be drawn, ffmpeg stopping) still stops it. The band check never measures a fighter against its
  own bus (`BandPlan::bed`): under Classic the hot jazz, klezmer and oompah polka bands have a part on the bus `tuba`,
  which is also the TUBA fighter's, so the TUBA was measured against itself and no lift could pass (under Composed a
  fighter's bus is its own). Under Composed the band
  check reads the fighters over the band by ear (`checks::band::band_heard`), and after any sound fix the
  loudness is brought back to -14 LUFS. `ballfight check` still reports the checks before any fix (for
  diagnosis); the Music view of the app shows them after the sound fixes, as the render does.
- **TROMBONE vs HORN on brass trailer** fails the levels check before the fix (the brass trailer ending is too quiet
  after a late K.O.); the render evens it out.
- **The band check ignores an early K.O.** It looks at 32 to 44 s, so a fight with a K.O. at 31 s would fail it. The
  seed finder only offers K.O.s between 49 and 53 s, so this does not affect real videos.
- **Four kit crossovers have no fit at an even handicap** (CELLO vs FLUTE, BASS DRUM vs HORN, EUPHONIUM vs CLARINET,
  ELECTRIC vs BASSOON; the kit finds none either). Use Auto-balance.
- **Some older fighters need a big handicap** against some kit fighters (VIOLIN against TROMBONE, for example).
  Auto-balance handles it.
- **A very late K.O. can leave the winner no solo.**
- **A fight the Studio runs itself is its own fight**: it matches the kit's fight for at least the first 25 seconds,
  then tiny rounding differences take over (by design).
- **The preview's speed tests can fail when the PC is busy**; they pass on a quiet PC.
- **The folder dialog may open behind the app** (it has no parent window; `studio/crates/bf-app/README.md`).
- **The exe's own icon in Explorer** is Windows' generic one; the shortcuts and the window have the app's icon.
- **A Bar Fight's sides stand about 6 dB over the band after mastering**, not `polish::OVER_BAND`'s 3 (the sample:
  TRUMPET 5.9, TUBA 6.6 dB): the band check and its fix measure boxing's five fixed sections of the fight (`sections`
  in `bf-export/src/checks/band.rs`), while a Bar Fight side plays only on its own turns. Accepted for now (ruling
  R55); the follow-up is band sections per turn.
- **`ballfight check` measures a Bar Fight's raw soundtrack**, before the render's sound fixes, as it does boxing's:
  a synthwave Bar Fight can fail `loop_audio` there (the sample on synthwave: about 8.6 dB at the loop) while its
  render, which joins the loop, passes.
- **A Bar Fight's or a Stage Dive's line-up card on the Match-up row follows the seed the pair was described with** (the draft's, or
  seed 1 while none is chosen: `title_card` in `bf-app/src/engine/content.rs`) and is not drawn again for another
  seed, so its turn order can differ from the chosen fight's; the video's own card is right.
- **Older than Bar Fight, on the build branch:** boxing's "Also accept 1 lead change" adds no fights (boxing's
  shortlist keeps only the fits of its beat sheet, which asks for 2, and the filter only chooses among them; in a Bar
  Fight it searches again); and bf-cli's `e2e::hash_is_the_replay` fails, because `studio/replay/hashes.txt` is older
  than later bf-sim changes.

## Background from before the port (history)

The sections below were written before the Studio existed, when the plan was a front end on top of the Python kit.
They are kept for the series rules and the reading list; where they speak of the Python kit as the engine, the
Studio has replaced it.

## 1. Read these (in order, ~600 lines total)

1. `docs/studio/PLAN.md`: the product spec (what the app does, technical shape, Windows notes, build steps).
2. `projects/ballfight/README.md`: the episode kit: the commands (`python -m ballfight new|tune|search|preview|sheet|
   audio|check|render|verify|post <episode>`), the config format, where fighters and moods live, porting steps, timings.
3. `docs/ballfight/RULES.md`: the series rules every video must follow (title card, HUD, captions, colours table,
   crossover rules, retired fighters, no episode number, no approval waits).
4. `docs/PLAYBOOK.md`: the video rules behind them (61.0 s, 1080x1920, 30 fps, safe zone, loop point, loudness, flashes).
5. One finished kit episode end to end: `projects/ballfight/examples/flute_vs_trombone/` (a ~60-line config) and its
   episode folder, to see a config to mp4 run.

Don't read the other ~55 idea files, logs or old episode folders unless a task needs one (they're history).

## 2. What exists today

- **Engine:** `projects/ballfight/fight.py` (honest, deterministic 2D sim), `fighters.py` (the roster: numbers per
  fighter), `projects/ballfight/kit/` (picture, sound, HUD, title card, tune, search, check, encode), `reelkit/` (the
  shared renderer, effects, UI, checks).
- **In the kit (usable in the app now), 20 fighters:** ACOUSTIC, ALTO SAX, BASS CLARINET, BASS DRUM, BASSOON, CELLO,
  CLARINET, CONTRABASS, ELECTRIC, EUPHONIUM, FLUTE, HORN, OBOE, ORGAN, PIANO, SOUSAPHONE, TENOR SAX, TROMBONE, TRUMPET,
  TUBA. **14 moods:** baroque_storm, big_top, bossa_noir, brass_trailer, dark_disco,
  dark_drumline, dark_tango, heist, horror_trap, hot_jazz, mambo, prog_duel, second_line, stadium_rock.
- **Not in the kit (old episode folders only), but in the Studio since milestone 4:** fighters ACCORDION, BAGPIPES,
  BARI SAX, DRUMS, HARP, SYNTH, TURNTABLES, UKULELE, VIOLA, VIOLIN; their moods (drift phonk, Balkan fire, noir jazz,
  sea shanty, dark breakbeat, villain march, spaghetti western, gothic horror, brass house, ska-punk, industrial,
  orchestral drill). They live only in the Studio; the kit is not changed for them. Progress:
  `docs/log/ballfight_studio.md`. **GUITAR and SAX are retired**: keep their roster entries
  (old episodes replay), never offer them in the app.
- **Checks that must keep passing:** `tools/ballfight_replay_hash.py` (every finished episode replays identically), the
  kit's `check` (safe zone, focus, levels / consistent loudness, band, flash, loop) and `verify`.

## 3. Non-negotiables for the software

- **Honest fights:** the app runs the real simulation; the user picks a seed from the search, never edits a fight.
  Balance only through the per-fighter damage handicap (the crossover rules).
- **Determinism:** `PYTHONHASHSEED=0` before Python starts (the launcher sets it); same config + seed = same video.
- **Don't change finished episodes:** engine / kit / title changes are additive and opt-in; the replay guard stays
  green; every earlier title card and HUD draws exactly as before.
- **Video spec:** 61.0 s, 1080x1920, 30 fps, h264 + aac; loop point at the file boundary; the safe zone; consistent
  loudness from frame 0 (`reelkit.levels`); no full-screen flashes (`reelkit.flashcheck`); no episode number on screen;
  colours from the table in `docs/ballfight/RULES.md` (one unique colour per instrument).
- **Windows:** the kit's process pools use `fork` (`kit/preview.py`, `kit/search.py`, `kit/tuning.py`, `kit/encode.py`);
  Windows needs `spawn` (module-level workers, `if __name__ == "__main__"` guards), with identical results. Paths via
  `pathlib`; ffmpeg on PATH or bundled. This dev container has 2 cores; the user's PC will be faster.

## 4. Ask the user (things only they can decide)

- PC specs: Windows version, CPU cores, RAM, free disk (a render keeps ~1.2 GB of raw frames), GPU (not needed).
- Where outputs go (default `Videos\BALLFIGHT\<a>_vs_<b>\`) and what each export includes (mp4, caption.txt, config).
- How much control they want in v1: fighter pick, sides, mood, tempo, handicap slider / auto-balance, seed browser,
  schematic preview, history (PLAN.md's list), and anything later (arenas, 3 or 4 fighter brawls, tournaments, the
  "all instruments vs the band director" boss fight from `docs/ideas/requests.md`).
- Whether the app stays in this repo (recommended: it imports the kit directly) and how they'll get updates (git pull).
- Whether new fighters / moods will still come from building sessions (yes so far: the ideas chat drafts, a session builds,
  the app picks them up after an update).

## 5. Useful references

- Viewer requests and feedback: `docs/ideas/requests.md` (e.g. the TUBA is the most criticised fighter).
- Fighter redesign history: `docs/ballfight/redesign-2026-10-24.md`.
- Each episode's design: `docs/ideas/NN-*.md` (linked from the board, `docs/IDEAS.md`).
