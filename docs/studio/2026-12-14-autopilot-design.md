# Autopilot on the desk: build design

Dec 14, 2026. The copy sent for approval is the Claude Doc https://claude.ai/artifact/9C6FRiaN762cfaS2UxckYr; this file is its markdown export for the plan, with the pictures named instead of shown (they are in the doc and in `/mnt/project-files/ballfight-studio/ui-review-2/design-ap/AP_1.jpg` to `AP_6.jpg`, drawn by `a2.js` with `shoot_a.js` in the folder above it).

The autopilot (UR3) makes a batch of videos while you are away. You tick the pairs (the top fair requests come ticked), say how far it may go and when, then pick each fight with 1, 2 or 3 on a review wall. It renders overnight and leaves a morning summary. It sits beside the desk, which stays for hand work, and reuses the desk's balance, search, story tags, highlights, request health, queue and To post. One question is yours: whether the app should upload to YouTube itself. I recommend leaving that out of this build.

## A run, step by step

A batch takes three screens and a few keys, with no typing, and the desk keeps working throughout. The toolbar gains two views: Desk, Autopilot, Review (with the number of pairs waiting), Episodes, Settings and Update. The drawers stay as they are.

### 1. Plan the run

In Autopilot you tick the pairs, choose how far it may go and when, and press Start. The top requests that the health check calls Fair come ticked, as many as your usual run holds (3 at first). Uneven pairs come unticked with the reason, and you can tick them to make them anyway. Can't-make pairs and instruments the app lacks are listed with why they are skipped. You can add any pair by typing two fighters.

[Picture: Autopilot: the run's pairs on the left, how far it may go and when on the right]

### 2. Read the run plan

Below the list, each ticked pair shows the show the house rules give it: arena, mood, theme and intro, with its title card. Every cell is a menu. A change applies to this run only, unless you save it to the rules.

[Picture: The run plan: each pair's arena, mood, theme and intro from the house rules]

### 3. While it runs

For each pair the app balances, searches, picks the three most different stories and makes them ready to watch, about a minute a pair. It reuses the health check's handicap when the check was for the same fight. It runs on half the cores while you use the desk and pauses while the desk balances or searches.

[Picture: While it runs: each pair's balance, search, stories and ready-to-watch steps]

### 4. Pick on the review wall

Review shows one pair at a time: three fights side by side, each looping its highlights, with sound following the pointer. Press 1, 2 or 3 to pick. The pick joins the queue with the plan's show and the app's captions, and the next pair comes up.

[Picture: The review wall: three fights of Flute vs Tuba side by side, picked with 1, 2 or 3]

### 5. Renders and the morning summary

Picked fights render at the run's time: now, when the PC is idle, or tonight. The render checks fix what they find, as they do today. When the last render ends, Autopilot shows a summary: each video with its story, what the checks fixed, Play and Show file; anything that needs you, such as a pair that could not be made fairly, with Make it anyway; the requests answered; and the next run.

[Picture: The morning summary: three videos, one thing for you, requests answered]

### 6. Post

The videos wait in To post as they do today: Copy buttons, Show file, replies to the people who asked, and one Uploaded tick per video. With Ready to post, each video also gets a posting day, one a day at 6 PM to start, shown in the list.

[Picture: To post with a posting day under each video and one Uploaded tick]

## How far it may go

The trust dial has three settings. Find fights, I pick is selected until you choose another and save it as your usual run.

| Setting | What the app does | What is left for you |
| --- | --- | --- |
| Find fights, I pick | Balances, searches and lines up three stories per pair; renders your picks at the run's time | Pick 1, 2 or 3 on the wall, then upload |
| Render the best | Also picks the best story itself (the one the desk's cards list first) and renders it | Watch the videos in the summary, then upload |
| Ready to post | Also gives each video a posting day, one a day | Upload on the day and tick Uploaded |

With the last two, nothing waits on the wall: a pair that cannot be made goes to the summary with its reason.

## When it runs

Finding fights always starts when you press Start, since it is light: about a minute a pair, so the wall is ready within minutes. When decides when the renders run, which is the long part.

- **Now**: picks render as soon as they are made, one at a time, as Add to queue does today.
- **When the PC is idle**: renders start after 10 minutes with no mouse or keys anywhere on the PC. When you come back, the video that is rendering finishes and the next one waits until the PC is idle again.
- **Tonight at a time** (2:00 AM to start): renders start at that time.

The app must stay open for a run. From Start until the last render ends, it keeps the PC from going to sleep, though the screen can still turn off. Videos you queue from the desk still render at once, even while run videos wait for their time.

## House rules

The house rules fill in each pair's show so a run needs no show choices from you. They sit at the top of the run plan behind Edit rules, and each rule can be swapped for a fixed value.

| Part of the show | Rule to start with | Can instead be |
| --- | --- | --- |
| Arena | One not used in your last 5 videos (Main Event when every arena was) | One arena, always |
| Main Event mood | One not used in your last 3 Main Event videos | One mood, always |
| Theme | The pair's best recommended theme that was not used in the last 7 days | One theme, always |
| Tempo | The theme's recommended tempo for the pair | Not a rule: follows the theme |
| Intro | Settings' intro card, with REMATCH on rematches when that switch is on | Set in Settings, as today |
| Captions | Written by the app, as on the desk | Not a rule |
| Posting day (Ready to post) | One a day at 6 PM from today, skipping days that already have a video | Another time, or every other day |

Settings' show choices, such as number size and frame rate, apply as they stand when the run starts.

## The review wall

The wall shows the three most different fights the search found: the best-ranked first, then the best ones whose story tags or winner differ from it. Each shows its winner, HP left, story tags, lead changes, K.O. time and lead curve, and loops its highlights. All three play at once, muted except the one under the pointer. If the PC cannot draw three smoothly, the two muted ones show their three card frames instead.

| Key | What it does |
| --- | --- |
| 1, 2, 3 | Pick that fight |
| Left, Right | Move the sound to the next fight |
| M | Three more fights of the pair |
| H | Highlights or the whole fight |
| X | Skip this pair for now; it stays in the run |
| Space | Pause all three |

The desk's R, P and Q still open the drawers. The next pair is made ready while you watch the current one, so it plays at once. An uneven pair you ticked says so on the wall, with the share it was made at.

## Calls I made

- **Views, not drawers.** Autopilot and Review are toolbar views, because the wall needs the whole window and the run plan is a wide table.
- **When times the renders only.** Finding is quick, and you pick before the long part, so finding starts at Start.
- **No separate music review.** The theme comes from the house rules, and the render checks already fix levels and list what they fixed in the summary.
- **Make it anyway** works as it does on the desk: the best handicap the balance found, plus Also accept 1 lead change for a pair with no fit.
- **The run is saved.** Closing the app keeps the run, the plan and your picks; the wall's fights are made again on reopening, about 15 s a pair.
- **The desk comes first.** The run pauses the request health check while it finds fights, and both give way while the desk balances or searches.
- **Your usual run.** Save as my usual run keeps the dial, When and how many requests to tick. It can also start itself (when the PC is idle, or every night), which is off until you switch it on.
- **Posting days are advice.** Nothing reminds you or posts; the day shows in To post and the summary.
- **Requests stay linked.** A pick keeps its request, so the Uploaded tick marks the request done, as on the desk.

## Uploading from the app: your call

The round 2 drawing had the autopilot upload to YouTube and send TikTok a draft (UF25). Only YouTube is practical now, and even that needs a one-time setup from you. My recommendation is to build the autopilot without uploads and add YouTube upload as its own build afterwards, so this build needs no accounts and nothing goes public by mistake while it is new.

| Platform | What uploading from the app takes | What you would still do |
| --- | --- | --- |
| YouTube | A free Google Cloud project with the YouTube API switched on and a desktop sign-in, made once by you (about 10 minutes, steps provided). Uploads from such projects are no longer held private, and the limit is 100 uploads a day ([YouTube API](https://developers.google.com/youtube/v3/docs/videos/insert)) | Nothing: it can upload public or scheduled for the posting day |
| TikTok | A TikTok developer app approved for uploads; the video lands in your TikTok inbox as a draft ([TikTok](https://developers.tiktok.com/docs/en/content-posting-api-get-started-upload-content)) | Open the draft in TikTok and post it |
| Instagram | A professional account and Meta's app review | Copy and upload, as today |

## How it gets built

The autopilot reuses the desk's parts as they are: balance and search, story tags and highlights, card frames, takes and the player, request health, the queue and its checks, To post and Episodes. Six parts are new:

1. The run and the house rules: what a run holds, how each pair's show is filled in, kept between sessions.
2. A finding lane in the engine: balance (or the health check's handicap) and search for one pair at a time, on its own threads, giving way to the desk.
3. Three fights at once: takes for the wall that do not replace each other, and three players with the sound moving between them.
4. Timing: the PC's idle time and keeping it awake, and queued videos that wait for their time.
5. The Autopilot view (plan, running, summary), the Review wall, the toolbar and posting days in To post.
6. Words, the guide page and its pictures, tests and the HANDOFF notes.

As with the desk, it gets its own branch, with helpers on separate parts in parallel once parts 1 and 2 are in. A fresh review of the whole branch follows, then fixes and a merge into the build branch. Nothing is installed until you ask. I expect about a working day; the desk took about 15 hours.

## Not in this build

- Uploading from the app, unless you choose YouTube upload.
- The six-fight wall (UM16) and stars on the wall.
- Story hooks in captions (UF26), and seasons and brackets (UF27).
- Choosing a run's requests by anything other than how many people asked and their health.
- Reminders on posting days.
