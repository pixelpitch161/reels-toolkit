# The desk: build design for your round 2 picks

Dec 13, 2026. The approved copy is the Claude Doc https://claude.ai/artifact/U5g4zDpQ5SLPwaD13TPaEk; this file is its markdown export for the plan, with the pictures named instead of shown (they are in the doc and in `/mnt/project-files/ballfight-studio/ui-review-2/design/`).

Your 18 picks become one build: the desk (UR1) replaces the five steps, Requests and To post open as drawers on it (UR2.1, UR2.7), and every small and medium pick is built into the desk rather than into today's screens. One change from the round 2 page, as you asked: a video has a single Uploaded tick, never one per platform.

## The desk at a glance

One screen holds the whole video. The recipe on the left folds your choices into one line each, in the order you make them; the fight keeps the middle; the fights the search finds fill the right as cards. The picture below is the desk while you pick a fight for Flute vs Tuba (real engine frames, lead curves and story tags).

[Picture: The desk while picking a fight for Flute vs Tuba: recipe on the left, the video in the middle, fight cards on the right, the story along the bottom]

| Region | Where | What it holds |
| --- | --- | --- |
| Toolbar | Top | Desk, Episodes and Settings; the drawer buttons Requests (R), To post (P) and Queue (Q) with their counts; what runs in the background |
| Recipe | Left, 330 px | Request, Fighters, Show, Balance, Music and Caption, one line each until opened; Add to queue (Ctrl+Enter) at the foot |
| Stage | Middle | The video at full height (338 × 600 at 1440 × 900); Theatre (F) plays it large |
| Right panel | Right | The fights as cards; the roster while you change a fighter; a section's full controls when you press its More |
| Timeline | Bottom | Play, Highlights (H), Theatre, Loop, Safe zone and the fight's story; it grows to show the music lanes while Music is open |
| Drawers | Over the right panel | Requests, To post and Queue; Esc closes them |
| Status bar | Foot | What the app did last, and what the background checks are doing |

## Making one video

A video takes about six clicks and keys and no typing: you pick a request, glance at the fight cards, pick one and queue it, then post from the To post drawer while the next one balances.

| Step | What you do | What the app does | Picks |
| --- | --- | --- | --- |
| 1 Request | Open Requests (R) and pick a card: click it, press Enter, or drag it onto the desk | Fills both corners and the request fields: who asked, the comment shown in the opening, their pick and how many asked. Starts balancing at once | UF1, UF24, UR2.1 |
| 2 Match-up | Check the corners (type a name to change one); pick an arena from pictures of this pair in each venue; pick a mood; set the intro switches | Draws the pair in every venue when Show opens. A rematch shows how the last one ended and keeps its arena and theme with REMATCH on. If the pair can't be made fair, or no fight fits, one line says so with two ways out: make it anyway, or also accept fights with a single lead change | US4, US15, US21, US23 |
| 3 Balance | Nothing, usually; open it only when the line says Uneven | Balances as soon as both corners are filled, then searches. Arena, mood, intro, caption and request changes never restart either | US3 |
| 4 Seed | Skim the cards, star a few (S), press H to watch only the moments that matter, press Enter on the one you want | Shows each fit as a card with three frames, its story tags and a ribbon sized to this pair; tag chips filter the cards | UM4, US12, US6, UM5 |
| 5 Music | Usually nothing; pick a theme or Re-roll; More opens fine tuning | Runs the levels check by itself and shows the music lanes on the timeline; click a lane to hear it alone | (UR1) |
| 6 Render | Read the three captions, press Ctrl+Enter | Queues the video and renders it in the background; the checks fix what they find and say so. Offers the next request (N) | US1, US2, US17 |
| 7 Post | Open To post (P): copy each caption, upload, tick Uploaded once, copy the replies | Copy opens the video's folder with the file selected. The tick marks the video uploaded in Episodes and the request done | UR2.7, UM8, US2, US11 |

The round 2 page draws the desk at every one of these steps (UR1.1 to UR1.7). The pictures in this doc show what changed since: the drawers and the single tick.

## Requests and their health

The Requests drawer lists the request sheet's open rows, most asked first, each with a health line, so you can see what is worth making before you start it.

**Where the requests come from.** The spreadsheet update gets one more step: it writes the Requests tab to a small file, requests.json, and pushes it to a branch of its own, ballfight-requests, in your repository. The app fetches that branch through the copy of your repository it already updates from, when it opens, every 30 minutes and on Refresh, and keeps the last copy for when it is offline. No new sign-in, and nothing else in the repository changes.

**What a card shows.** The pair in its fighters' colours, New or Rematch, how many asked and when they last did, and the health line. The selected card opens to show each person's handle, platform and full comment; their pick when a comment names a winner; and, for a rematch, how the last one ended. The opening shows the sheet's example comment; clicking another person's comment in the Request section shows theirs instead. Filters: Can make, Not in the app yet, Other ideas and Done, plus a search by fighter or handle.

**The health rule.**

| Health | Means |
| --- | --- |
| Fair | At the best handicap, each side wins 40 to 60% of 3,000 test fights (the band Balance already uses) |
| Uneven | Even at the best handicap, one side wins more than 60% |
| Can't make | No test fight fits the beat sheet; the line says why, such as "41% of fights end with no K.O." |
| Not in the app | One of the two is not a fighter yet |

**How health is checked.** In the background, with the same auto-balance the desk uses, one request at a time on half the cores. It waits while you balance, search, render or play, and each request is checked once per app version. A check takes about 20 s on 4 cloud cores and less on your PC, so the first full pass over 75 requests takes roughly 15 to 25 minutes, then only new requests are checked.

**When a request is done.** It is Made once a video of it renders, and Done once that video is ticked Uploaded. Done requests leave the list (the Done filter still shows them), and the next spreadsheet update drops them from the sheet as it does today.

In round 2's check of the 12 most-asked requests, 6 were Fair, 3 Uneven, 2 Can't make (French Horn vs Trombone and Marimba vs Snare Drum) and 1 not in the app (Marimba vs Vibraphone). The picture below uses those real results; handles and comments are samples.

[Picture: The Requests drawer open on the desk, with each request's health line and Flute vs Tuba selected]

## Posting with one Uploaded tick

Each video has one Uploaded tick, the same one Episodes shows; there is no tick per platform anywhere in the app.

- **To post** (P) lists every rendered video that is not ticked yet, newest first, so a video made yesterday is still one key away.
- **The post panel** shows the cover, then one row per platform (YouTube, Instagram, TikTok) with its caption, Copy caption and Show file. Copy caption copies the text and opens the video's folder with the file selected, ready to drag into the upload page.
- **Uploaded** is one tick for the video. Ticking it takes the video off To post, marks it uploaded in Episodes, marks its request done, and counts in the roster's chip counts as today.
- **Tell the people who asked** gives a ready reply for each requester ("@handle your Flute vs Tuba rematch is up!") with Copy reply. You post the replies yourself; the app never posts.
- **Next request** offers the most-asked request that is not made yet, already balanced in the background when its health was checked. N starts it.

The picture below has the panel open on Flute vs Tuba; the second video and the handles are samples.

[Picture: To post open on Flute vs Tuba: three captions to copy and one Uploaded tick for the video]

## Episodes

Episodes is one list of every fight made, replacing the Matchups and Library tabs, with the same single Uploaded tick as the post panel.

- **Columns:** cover (when the video is on disk), pair, winner and HP left, seed, arena and theme, when it was made, how many asked, Uploaded. The 27 episodes from before the app stay in it.
- **Filters:** All, Not uploaded, Asked for, This week, and a search by fighter, seed or handle. Not uploaded is what is left of US11 now that there is one tick.
- **Actions:** double-click or Enter reopens a fight on the desk; right-click gives Rematch, Post, Show file and Delete. Delete works as today: the Matchups row, and the video folder as the Library's Delete does.
- **Side panel:** the selected fight's story (winner, K.O., lead changes, tags), its show (arena, mood, theme, REMATCH), who asked, and its folder.

The picture below shows Flute vs Tuba from the real fight; the other rows are samples.

[Picture: Episodes: every fight in one list with a single Uploaded column and a Not uploaded filter]

## What changes from today

The step bar, its keys 1 to 5 and the bout bar go; every control on today's screens stays, either in a recipe section or behind that section's More.

| Today | On the desk |
| --- | --- |
| Match-up: fighters, Swap, roster chips | Fighters section; the roster fills the right panel while you change a fighter |
| Match-up: theme and tempo | Music section, the one place the theme is set |
| Match-up: arena and mood | Show section, as pictures of this pair |
| Match-up: request fields | Request section |
| Balance screen | Balance section; More opens the handicap fields, Measure, the series handicap and the full numbers |
| Seeds screen | Fight cards in the right panel; More opens the filters (winner, K.O. window, lead changes, ability, fights outside the beat sheet) |
| Music screen | Music section; More opens fine tuning (arrangement, chord loop, parts, each fighter's tuning, pins) |
| Render screen | Caption section and Add to queue; More opens the output folder, file name and encoding; the queue is a drawer |
| Settings: rematch text, intro card, damage numbers, frame rate | Show section for each video; Settings keeps them as the defaults |
| Matchups and Library tabs | Episodes |

Fights, pictures, sound and the files a render writes do not change. The words fixed by US1: Render's header and the guide stop saying a failed check stops a video; Balance's series-handicap line no longer sits on the numbers box; check details wrap instead of ending in "…".

## Calls I made

These are my choices where the picks left room; say if any should go the other way.

1. **Requests travel by a branch of your repository** that the spreadsheet update pushes to (above). I'll offer an update to the spreadsheet update skill for you to save from a card.
2. **Health is checked in the app**, not in the cloud, so it always matches the version you have installed.
3. **Fair means 40 to 60%.** The round 2 page said 45 to 55, but its own counts used 40 to 60, the band Balance already uses; I corrected the page's wording.
4. **US11 becomes the Not uploaded filter**, since the per-platform ticks are gone.
5. **Keys:** R Requests, P To post, Q Queue, N next request, H highlights, F Theatre, S star, Enter use the fight or start the request, Ctrl+Enter add to queue, Esc close a drawer. Typing a name changes a fighter only while Fighters is open, so the letter keys keep working everywhere else.
6. **Card frames** are the middle of the fight, the last lead change and the K.O.
7. **Highlights** play each first special (0.3 s before to 1.2 s after), each lead change (1 s before to 0.8 s after) and the last 3 s before the K.O., joining gaps under 0.4 s. Seed 890 gives 17 s in 6 moments.
8. **Story tags:** Comeback (the winner was 120 HP or more behind), Photo finish (won with 10 HP or less), Back and forth (4 lead changes or more), Last-second swing (the last lead change in the final 3 s).
9. **Ribbons** fill at the biggest lead among the pair's first 20 fits, fixed from then on, on a square-root scale; the timeline's Who leads lane uses the same scale.
10. **One pull request**, merged into the build branch once it all works, and not installed until you ask.

## How it gets built

The engine and the fight files stay as they are; the work is in the app's interface, its state and four new kinds of background work.

**Engine and data**

- New engine commands: card frames (three small frames of a fit, drawn only for cards on screen); arena previews (one calm frame of the pair in each venue and Main Event mood, when Show opens); a health lane (the auto-balance on half the cores, which stops whenever you balance, search, render or play, and picks the pair up again later); and a requests fetch (a git fetch of the ballfight-requests branch into the app's update copy, then reading requests.json, under the same git rules as updates: only the app's own copy, https or ssh, no prompts).
- Two new files in the app's config folder: requests.json (the last good copy) and health.toml (one row per pair: app version, handicap, win split, fit rate, no-K.O. share, lead changes, when checked).
- requests.json has one entry per sheet row: the fight, its kind, people asking, each person's platform, handle and full comment, last asked, the example comment, notes and an optional pick. The app maps names to fighters by shown name or roster name in any case (French Horn is HORN); a name it doesn't know makes the row Not in the app.
- Matchup history rows gain optional fields: arena, mood, theme, tempo, the request (who, how many, the comment, its sheet row), the video folder, winner HP, K.O. time and lead changes. Old rows keep what they have, and Library folders are matched to them by pair and seed.
- Story tags, highlight moments and the ribbon scale are worked out in the app from what the search already sends: the lead curve, the first specials and the K.O.
- Balance and search start when both corners are filled. Arena, mood, intro switches, captions and request fields never start new work. A request's health check keeps its handicap, so starting that request goes straight to the search.
- The preview player plays the highlight moments in order, and loops them while Highlights is on.

**Interface**

- A new shell (toolbar, recipe, stage, right panel, timeline, status bar, drawers) replaces the step shell. Today's screens become the recipe sections and the More panels, reusing their widgets: chips, ribbons, sliders, fields and the timeline.
- Episodes is built from the Matchups and Library screens. Copy uses the clipboard; Show file opens Explorer with the file selected.

**Tests and the guide**

- The step screens' tests become desk tests: every control reachable, the keys, the drawers, the smallest window (1280 × 800). Widget tests stay; the screenshots tests compare against are refreshed.
- New tests for the engine work (frames, previews, the health lane giving way, the requests fetch from a test repository) and the state (what starts work, tags, highlights, old history rows).
- The one-page guide is rewritten for the desk, with new pictures from the app.
- Checks run on the PC or in the cloud, whichever is faster, and only for what changed.

**Order**

1. Engine and data: early start, story tags, ribbon scale, highlights, card frames, arena previews, the health lane, the requests fetch, history fields.
2. The desk: shell, recipe sections, right panel, timeline.
3. The drawers, the post panel and Episodes.
4. Tests, the guide and the wording; then the merge into the build branch.

## Not in this build

A tick per platform, several pairs balancing at once (UF2), autopilot (UR3), posting from the app (UF25), the story sketch (UM15) and story hooks (UF26) are left out; any of them can be added to the desk later.
