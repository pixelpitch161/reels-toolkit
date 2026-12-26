# Composer 2: design (2026-12-02)

Status: approved by Aedan on 2026-12-02 21:36Z. Nothing is built yet.

"Composer 2" is this document's name for the new composition system. In the app it is still called **Composed**.

## Why

Aedan (Voice Engine 2 thread, 2026-11-26 07:46Z): "I will do a separate design for a better composition system
taking advantage of the new capabilities of the instruments." This is that design. He opened it on 2026-12-02 16:38Z:
"Brainstorm a new advanced composition system".

What Composed does in 1.10.0, read from the code:

1. **The fight writes the rhythm.** Each fighter's own `sound.rs` turns its moves into one note each, on the nearest
   sixteenth: its jumps, swings and hits, and for some fighters a steady figure of their own (the tuba's oom and
   pah). The composer (`bf-content/src/composer.rs`) only decides which pitch is waiting at each eighth note. There
   are no rests, no phrases and no long notes. A fighter plays only when it moves.
2. **The new techniques go unused.** Voice Engine 2 gave every instrument slurs, mutes, growls, falls, shakes,
   harmonics, rolls and more. Composed lines are played as plain notes. Only 14 fighters ask for a technique, and
   only inside their own special moves.
3. **The song is one loop.** The same 4 or 8 chords repeat from FIGHT! to the K.O. Nothing in the fighters' parts
   changes over the 61 seconds.

Aedan, when shown those three points (16:48Z): "The three points you made sum it up well. I imagine the fight and the
composer working together, not one dictating the other. More techniques should be used (not necessarily all of them
all of the time, only where it fits). Having the music evolve throughout the fight would be a great addition as well".

The whole fight is recorded before any music is made. So a composer can read all of it first and write real parts
that already know where every hit lands. That is the idea this design is built on.

## What Aedan decided

All in the thread "Brainstorm an advanced composition system", 2026-12-02. Clips and pick codes are on two pages:
the first round (W0 to W3, in the thread) and the idea sheet, https://claude.ai/artifact/77qXQWTYZPvV3u9tJjeUoW
(source in the project files, `ballfight-studio/composition/`).

1. **Fighters play written parts; hits lean on them** (16:56Z, on W1 to W3): "I like all of them, especially w3".
   W3 is the base: both fighters play composed parts all the time and a hit shows as a push on the music. W1 (only
   hits make notes) is what the app does today.
2. **His picks from the idea sheet** (21:03Z): "E4 E6 H1 H2 H3 H4 H7 T2".
   - E4: the playing opens up over the fight (clean and muted early, growls, flutter and falls late).
   - E6: a middle section with its own chords.
   - H1: a hit pushes the note that starts with it.
   - H2: the rhythm bends to meet the hits.
   - H3: a strong hit re-strikes a held backing note.
   - H4: heavy hits get their own sound.
   - H7: the drummer kicks the heavy hits.
3. **Technique grows from light to heavy** (21:02Z): "As for the last one, T2, I think going from T1 to T3 over the
   course of the fight is a good way to encapsulate the music evolving."
4. **No sudden loud or vanishing notes** (21:02Z): "I also want to make sure that the super loud notes and the super
   quiet notes are all slightly compressed so the instruments' levels are too drastically dynamic (a random really
   loud sound is unpleasant to the viewer)".
5. **It replaces Composed** (21:04Z, decision card "Replace Composed"). Classic stays untouched. There is no third
   arrangement.
6. **Intensity never comes from higher notes** (21:06Z): "The main thing I'd be cautious of is the notes getting too
   high. Higher notes don't always mean more intense, a lot of the time it's just annoying. I'd rather the evolution
   and intensity be represented by the melody and techniques getting more dense/complicated".
7. **Rules plus style guides** (21:08Z, decision card): one writing engine, plus a style guide for each family of
   themes, built one family at a time with a listening page for each.
8. **A new note-playing system is allowed** (21:13Z): "in case you are trying to fit the design into how note playing
   already works, I'd be okay with you creating an entirely new system if it means more capability".

9. **A bass fighter takes turns like any fighter** (21:34Z, decision card). A fighter in the bass role plays the bass
   line while the other fighter has the tune. On its own turns it plays the tune, and the band's own bass fills in
   under it.

Ideas he saw and left out, so they are **not** in this design: the build in loudness and range (E1), trading that
tightens to both-at-once and a final exchange (E2), a planned development of each fighter's tune (E3), the key lift
(E5), the band stopping for a new special move (E7), the victim's note bending or cutting out (H5), a run that lands
on the K.O. (H6).

## Goals

- Every Composed fight gets two written parts, one per fighter, from FIGHT! to the K.O.: real phrases with rests and
  long notes, written together so they fit each other, and written knowing the fight.
- The fight still shows in the music: hits push notes, rhythms meet hits, strong hits re-strike held notes, heavy
  hits have their own sound and the drummer marks them.
- The music changes over the fight in three ways: the tune gets busier and more intricate, the playing technique
  grows from light to heavy, and the band moves to a second set of chords for a middle section.
- Every instrument's techniques are used where they fit that instrument and that moment.
- Every fighter's notes sit at an even level. Nothing jumps out and nothing disappears.
- A tune in a tango phrases like a tango, and a tune in hot jazz like hot jazz.
- The Music screen works as it does today: the same seed gives the same music, Re-roll music gives a new take.

## Non-goals

- Classic. It keeps its code and its sound, byte for byte.
- The instruments' voices (Voice Engine 2 is done) and the band instruments' sounds.
- New themes, new fighters, anything on screen during the fight.
- Any of the ideas listed as left out above.
- A way to hand-edit a written part in the app.

## Anti-goals (a failure even if it "works")

- Notes that climb to show intensity, or a fighter that spends long in its top range.
- A note or a special-move sound that is suddenly much louder than the notes around it.
- Techniques sprayed over everything. A growl on every note is as flat as no growls.
- Fixed songbook lines. Every fight gets a new tune from its seed.
- Music that ignores the fight (a hit with no trace in the music), or a fight that dictates everything (today).
- The same note twice in a row as a habit, or tunes that leap around without shape (his notes on the 2026-11-25
  sound review).
- A check that stops a render. A check that fails fixes itself or is removed (standing rule).

## Constraints

- Windows only. The app is not installed by this work.
- `classic_golden` and every Classic test stay byte-identical. Nothing in Classic's path may read the new code.
- The fight file's format does not change. Old Composed fight files open and render with the new music.
- Deterministic: the same fight file, recording and app version give the same samples on every run.
- Speed: the target is that a Composed soundtrack build takes at most 25% longer than 1.10.0's for the same fight,
  measured on the same machine with `ballfight sound` (the rule Voice Engine 2 used). Notes are cached by how they
  are played, so written notes use a small set of strengths and shapes to keep repeats. The pilot measures it and
  its listening page reports the number. If it is over, the builder narrows the set further before anything else.
- Tests run in the cloud and on GitHub, not on the PC. Only what changed is tested.
- `projects/`, `reelkit/` and `series/` are never edited. The retired GUITAR and SAX never appear.
- Claude cannot hear. Every stage ends with a listening page, and what a page cannot settle by measurement is
  Aedan's to judge.

## Approaches considered

**How the tunes get their style** (Aedan's choice, 21:08Z):

- *One rule set for every theme.* The sketch composer grown up. Smallest job, every theme works at once, but a
  tango and a swing tune would phrase alike. Not chosen.
- *Rules plus style guides.* **Chosen.** One engine, steered by a guide per family of themes. A guide holds habits,
  not tunes. Bigger, but each theme sounds like itself, and each family gets a listening gate.
- *Learn phrasing from existing tunes.* Dropped before the choice: the result cannot be judged without ears, and
  the licences get messy.

**How the notes get played** (Claude's choice, after Aedan's 21:13Z message):

- *Grow today's composer.* Keep hit-triggered notes in each fighter's `sound.rs` and add fill notes between hits.
  Smallest change, but written phrases, slurs and held notes would have to be threaded through 41 hand-ported
  files that each place notes their own way. W3 fights that structure at every step. Not chosen.
- *One score, one player.* **Chosen.** The composer writes a complete score for both fighters. A single new player
  plays it. A fighter's own code keeps only its special-move sounds. Slurs, held notes, re-strikes and level
  control all become simple because one piece of code sees the whole part.

**Where the score lives** (Claude's choice): written again from the music seed at every render, as today's lines
are, and not saved in the fight file. The same seed gives the same music, the fight file's format stays as it is,
and a better composer improves a fight the next time it is rendered. Saving the score in the file was the
alternative. It would freeze each fight's music, but it needs a new file format and the score goes stale whenever
the fight changes.

## How a fight becomes music

Five steps, in order. Each is a separate piece with its own tests.

```text
recording + fight file
   |
1. read the fight      -> fight map   (hits, heavy hits, special moves, who is ahead, the K.O.)
2. plan the song       -> song plan   (who has the tune in which bars, the middle section, the ramp)
3. write the parts     -> two parts   (notes with a start, a length and a pitch; both written together)
4. decide the playing  -> the score   (every note gets its strength, technique, slur, mute, bend)
5. play it             -> audio       (one player for both fighters; the band arranges around the plan)
```

### 1. Reading the fight

The fight map is built once per render from the recording. It holds, on the song's sixteenth-note grid:

- **Every landed hit**: who hit, how much damage, and whether it came from a special move.
- **Light moments**: each fighter's visible moves that are not landed hits (a swing, a jump, a shot, the tuba's oom
  and pah). Which events count is listed per fighter kind. Today's `sound.rs` files already know them. A light
  moment counts for a quarter of an ordinary hit when the writer matches a rhythm to a bar (H2). It gets no push
  and no re-strike. So a visible move tends to have a note on it, and a landed hit always wins over it.
- **Heavy hits.** A hit is heavy when it is clearly above that fighter's usual, and rare enough to stay special:
  between about 3 and 10 per fighter in a fight, never two in one bar. The K.O. hit is always heavy. A fighter whose
  hits are all alike gets its special-move hits as its heavy ones.
- **Strong hits**: the ones above that fighter's usual but not heavy. They drive H1 and H3.
- **Special moves**: who, which, when, and how long that move's own sound lasts.
- **The K.O.**, and the bar and sixteenth it lands on.
- **Who is ahead** and each fighter's health over time, for the tone shaping in step 5 and for the band's cues.
- **Status effects that change notes**: OUT OF TUNE (the recording's `DET`) and a move that overrides the other
  fighter's line (the sousaphone's, `line_override`).

The existing story signal (`music/signal.rs`: who leads, lead changes, the final exchange) stays for the band.

### 2. The song plan

- **The ramp.** One number from 0 at FIGHT! to 1 at the K.O., the same for both fighters. It drives how busy the
  tune is and how much technique is used. It does not drive pitch or loudness.
- **Who has the tune.** The two fighters take turns, one phrase each, for the whole fight. A phrase is two bars
  unless the style guide says otherwise. The fighter who lands the first hit takes the first phrase. The other
  fighter plays a backing part under it (see step 3). This is what every "Idea off" clip on the idea sheet did.
  A fighter given the melody role in the fight file takes the first phrase instead. The bass role (the Music
  screen's "Who plays bass") decides what a fighter's backing part is, not whether it gets the tune (decision 9).
- **The middle section** (E6). Near the middle of the fight the band and both fighters move to a second set of
  chords, then come home. It lasts 8 bars (4 when the fight is under 24 bars) and replaces the home chords of the
  bars it covers, so the loop is where it would have been when the band comes home. It starts on the loop boundary
  nearest the midpoint between FIGHT! and the K.O. When no boundary falls between 40% and 70% of the way, it starts
  on the nearest half-loop point instead, and it always ends at least 4 bars before the K.O. Its chords come from
  the style guide as a recipe in scale steps, filled in for the fight's key, and its last chord leads back to the
  home chords. In the idea sheet's D minor fight the recipe gave Gm Gm Dm Dm Bb7 Bb7 A7 A7.
  A fight with a pinned fighter, or with a fighter that is not converted yet, has no middle section: that fighter's
  line was written for the home chords.
- **The ends stay as they are.** The intro bars, the K.O. moment, the victory solo and the build-back keep today's
  structure. The written parts run from FIGHT! to the K.O. hit and stop there.

### 3. Writing the parts

Both parts are written together, one phrase at a time, so the backing part always knows the tune it sits under.

**The tune.**

- *Rhythm.* The style guide holds rhythm patterns at three levels of busyness. For each bar the writer takes the
  patterns the ramp allows, picks the one that meets the most of that bar's hits (heavier hits count more), then
  moves any note that sits a sixteenth away from a hit onto it (H2). On the idea sheet this took the share of the
  trumpet's hits that land on the start of a note from 67% to 78% in the bars where it had the tune.
- *Busier, not higher* (decisions 3 and 6). Early phrases have few notes, simple rhythms and long endings. As the
  ramp rises the patterns gain notes, off-beat accents, quick runs and ornaments (grace notes, turns, trills where
  the instrument has them). Each fighter stays in the comfortable middle of its range for the whole fight. The top
  of the range is kept for that fighter's own special moves, as the app's piercing-instrument ceiling already does.
- *Pitch.* Each fighter keeps its personality (`personality.rs`: its favourite shapes, leaps and ornament). The
  writer lays those shapes on the chosen rhythm. Strong beats take chord notes. Phrases end on a chord note
  followed by a rest. Leaps are limited, awkward intervals are avoided, and no note is played twice in a row.
- *Breathing.* A wind player's phrase has rests long enough to breathe. A bowed or keyboard part may run longer.
- *Swing.* The parts swing exactly as the theme's band does (each theme's groove already has its own swing). A note
  that meets a hit on a swung off-beat therefore sounds a little after the hit, at most about 75 ms in the most
  swung themes. Heavy-hit sounds and re-strikes are the exception: they land exactly on the hit.

**The backing part** depends on what the instrument is:

- A sustaining instrument (winds, bowed strings, organ, accordion) holds long notes that fit the chord and move
  smoothly from one to the next.
- A fighter in the bass role plays a bass line in the style of the theme. On its own turns it plays the tune like
  any other fighter, in the middle of its own range.
- A chord instrument (piano, guitars, harp, ukulele, marimba) plays a chord pattern from the style guide.
- An unpitched fighter (drums, snare drum, bass drum) plays a groove that fits around the band's drums, and a
  rhythmic solo phrase when it has the tune.

As the ramp rises the backing part gets busier too: from one held note a bar to a moving line and short answers in
the tune's rests.

**The two together.** Notes that sound together never sit a semitone apart for longer than a sixteenth. Where the
two ranges allow, the backing part stays under the tune.

**Around special moves.** While a fighter's own special-move sound plays, its written part rests, so the two do not
pile up. The other fighter carries on.

### 4. Deciding how each note is played

Every instrument gets an **idiom sheet** (see below). The performer reads it and gives each written note its
strength, slur, accent, technique, mute, bend and vibrato, from four things: where the ramp is, where the note sits
in its phrase, whether a hit lands on it, and what the instrument can do.

- **Technique grows with the ramp** (E4, decision 3). At the start, light: slurs between joined notes, a swell on
  long notes, soft starts on backing notes, and the instrument's quiet colours (a brass mute, a soft mallet,
  plucked strings). In the middle: a shake, scoop or growing vibrato on the top note of a phrase, falls off phrase
  ends. By the K.O., heavy: growls and flutter-tongue on long notes, scoops into phrases, tremolo, rolls.
- **Only where it fits.** Each sheet says which notes a technique may go on. A showy technique never sits on two
  notes in a row unless a figure calls for it, and the share of notes that carry one is capped (none at the start,
  about a third at the end).
- **A hit pushes its note** (H1). A note that starts on a hit is played harder, in proportion to the damage.
- **A strong hit re-strikes a held note** (H3). While a fighter holds a backing note, its own strong hit strikes
  that note again.
- **A heavy hit has its own sound** (H4). Each sheet names it: a growl with a fall on a trumpet, a snap pizzicato
  on a string, a rimshot on a drum. If the fighter is between notes when the hit lands, it plays that sound on a
  short extra note near its last one. The K.O. hit gets the winner's heavy-hit sound as the last note of its part.
- **Strengths come in steps.** Strength, push and the shapes of bends and swells are taken from a small fixed set,
  so that equal notes are built once and reused (see Speed under Constraints).

### 5. Playing it: one player for every fighter

This is the new note-playing system (decision 8).

- The score is a list of played notes per fighter, each a Voice Engine 2 `Play` with a start time. The player
  renders them in order through the fighter's instrument, with its amp, width and home room as today.
- Because the player sees the whole part, a slur knows the note before it, a one-voice instrument ends its last
  note as the next begins, and a held note can be re-struck cleanly.
- Under Composed a fighter's own `sound.rs` no longer makes notes from hits. It keeps its special-move sounds, its
  effects (whooshes, the stun's boing), the title blast, the fall-apart, the stinger and the reassemble. The victory
  solo is written by the new composer with the same performer, at the heavy end of the ramp.
- Classic calls none of this. Its fighters keep their hit-to-note code exactly as it is.
- **What carries over from today's fight-state shaping.** A fighter's tone still thins and roughens as its health
  drops (today's `colour`, applied to each written note at its time). OUT OF TUNE still detunes the notes that
  sound while it lasts, and a move that overrides the other fighter's line still does, with the override's notes
  written into that part. What does not carry over: the leader playing up to 3.5 dB louder and the trailer up to
  4 dB softer (it breaks the level window below), notes dropping out when a fighter is hurt, and the leader's
  doubled third.
- SYNTH and TURNTABLES have no Voice Engine 2 instrument. The player plays their parts through their existing
  voices as plain notes, with whatever techniques those voices already offer.

**While the work is in stages**, a fighter whose family has not been converted plays as it does in 1.10.0, and the
other fighter's part is written around the notes it will actually play. The same holds for a **pinned** fighter,
which keeps the fight file's own line and solo. So every fight renders correctly at every stage. The pin stays for
good, so the hit-to-note path under Composed stays for pinned fighters after the last stage. Only the old composer
(`composer.rs`) is removed.

### The band

The band keeps today's patterns, levels and cues. Three things change:

- It follows the song plan's chords, so it plays the middle section.
- Today, when a true low instrument has the bass role, the band's own bass is silent from FIGHT! to the K.O.
  (`hand_bass` in `music/layers.rs`). Now it is silent only in the phrases where that fighter is playing the bass
  line. In the phrases where the fighter has the tune, the band's bass plays.
- On every heavy hit of either fighter, its drummer adds a kick and a choked crash on the hit (H7). A theme with no
  drum kit uses what its style guide names instead (timpani and cymbal in an orchestral theme, for example). This
  happens in every Composed fight, pinned fighters included. The K.O. hit is the exception: the band's own K.O. hit
  is its kick, as today.
- Its level and the fighters' level over it are set the way the sound upgrade set them. The new parts are measured
  the same way.

## Style guides

A style guide belongs to a family of themes. The app already groups its 62 themes into seven families for the band's
patterns (`themes/family.rs`): Latin, Jazz, Rock, Orchestral, Electronic, Folk, and Marching (which takes the rest).
Composer 2 uses the same seven. A theme may override any entry of its family's guide.

A guide holds:

- rhythm patterns for the tune at three levels of busyness (the swing is the theme's own, as the band has it);
- how long a phrase is, how phrases end, and how long the rests are;
- which ornaments and which techniques belong in this style, and which do not;
- backing patterns: a bass line, a chord pattern, a drum groove;
- the middle section's chord recipe;
- what the band uses to kick a heavy hit.

There is also a **general guide** with sensible entries for everything. Until stage 6 a family without its own
guide used it; since stage 6 every family has its own, and the general guide is the plain one a guide is compared
against.

The Melody style menu stays. Each of today's six styles becomes a lean in the writer (which shapes it favours), and
Auto keeps picking one that suits the theme.

## Idiom sheets

One per instrument, grouped by the Voice Engine 2 families (piano and organ, plucked, bowed, reeds, brass and
flutes, bars and drums). A sheet holds:

- the range the tune stays in, and the top range kept for special moves;
- the fastest notes the instrument can play cleanly, and whether it needs to breathe;
- its light, middle and heavy techniques, and which notes each may go on;
- its heavy-hit sound and how it re-strikes a held note;
- what kind of backing part it plays;
- how long each of its special-move sounds lasts.

Every technique the instrument has in `docs/studio/voice-engine-2-playing.md` must appear on its sheet, either at a
level with a place it fits or marked "special moves only" with the reason (the standing rule that every instrument
exposes all its techniques).

## Levels

Decision 4, in three layers:

1. **Techniques are level-matched.** Each instrument's techniques and mutes are measured once against its plain
   note, the way plain notes are already matched, and corrected. A growl or a muted note is then as loud as a plain
   note of the same strength. (In the sketch, growled notes were about 15 dB above soft backing notes.)
2. **Strength has a narrow range.** Within one fighter's part the quietest and the loudest written notes are at
   most about 8 dB apart as heard. Backing notes sit a few dB under tune notes, inside that window. A hit's push or
   a heavy hit lifts a note by at most 3 dB over that fighter's usual tune level.
3. **A safety net.** A slow, gentle leveller on each fighter's bus holds anything that still gets through. What a
   special move puts on its fighter's own bus is measured in the same check and trimmed if it stands more than 3 dB
   over that fighter's tune level. What a move puts on the shared effect and band buses (a slam's thud, a boom) keeps
   the level the sound upgrade gave it.

A render that finds a note outside the window corrects it and carries on.

## The app

- The Music screen keeps every control it has: Theme, Chord loop, Theme options, Who plays bass, Arrangement
  (Classic or Composed), Music seed and Re-roll music, the pin for each fighter, Melody style and the Band slider.
  Only the wording changes where it describes how Composed writes its parts. No new switches.
- The fight file is unchanged. `music_seed`, `melody_style`, `band_level` and `pinned` mean what they do today.
  In `roles`, bass sets a fighter's backing part to the bass line, melody gives it the first phrase, and answer has
  no further effect.
- Added after the pilot review (Dec 3, 2026): each fighter has a tuning the owner sets once the music is written,
  kept in the fight file under `[music.tuning]`: Volume (-6 to +6 dB), How showy and How busy (a step either way).
  A change writes the same fight again with the same seeds.
- An old Composed fight rendered again gets the new music. Videos already published are not affected.
- The guide describes the new Composed when the last stage lands. (`ABOUT.txt` is only the note beside the
  app's ffmpeg and says nothing of the music, so it stays as it is.)

## Stages

Each stage is its own pull request into the build branch and ends with a listening page: real fights rendered with
`ballfight sound`, today against new, at the same loudness, with the measured numbers beside each clip. Each stage's
plan is written when it starts.

| Stage | What | Listening page |
| --- | --- | --- |
| 1. Pilot | The fight map, the song plan, the writer, the performer, the player, the levels, the band's middle section and kicks, the general guide and the Jazz guide. Idiom sheets for TRUMPET, CLARINET and TUBA (a tune instrument from each wind family and a bass-role fighter). | Three fights, today against new. **The build waits here for Aedan's review.** |
| 2. Winds | Idiom sheets for the rest of the brass, the flutes and the reeds. | One fight per instrument group |
| 3. Bowed strings | Idiom sheets for violin, viola, cello, contrabass, octobass. | as above |
| 4. Plucked and keys | Idiom sheets and chord backing for piano, organ, accordion, the guitars, bass guitar, ukulele, harp. | as above |
| 5. Bars, drums and the rest | Marimba, timpani, the three drum fighters (rhythm parts), SYNTH, TURNTABLES. | as above |
| 6. Style guides | Latin, then Rock and Electronic, then Orchestral, Folk and Marching. | One fight per theme family, the general guide against the family's own |
| 7. Finish | Remove the old composer once nothing uses it, update the guide and `ABOUT.txt`, a last pass over the measured numbers of every fighter. | A summary page |

After the pilot is approved, stages 2 to 7 run on without waiting, each posting its page. Aedan's notes on any page
are fixed in the stage that is running.

## Tests

In the cloud, only what changed:

- `classic_golden` and the kit-parity tests, unchanged, in every stage.
- The fight map: fixed recordings give fixed maps (hits, heavy hits, special moves, the K.O.).
- The writer, on a set of review fights and seeds: the same input gives the same parts; no repeated notes; every
  note inside its fighter's tune range; no semitone clash longer than a sixteenth between the two parts; rests where
  a wind needs them; the share of hits that land on a note start is above a floor set in the pilot; the last quarter
  of the fight has more notes per bar than the first.
- The performer: the share of notes with a technique rises across the fight and stays under its caps; every
  technique on a converted instrument's idiom sheet is reached by at least one review fight or is marked "special
  moves only"; every heavy hit has its sound; every note that starts on a strong hit is pushed.
- The levels: per-note levels of every review fight sit inside the 8 dB window, with nothing more than 3 dB over
  the tune level.
- The player: a part plays the same twice; slurs, re-strikes and one-voice endings behave as the playing guide says.
- The band: the middle section's chords are the recipe's and it is absent from a fight with a pinned fighter; a
  kick lands on every heavy hit before the K.O.; with a low instrument in the bass role, the band's bass sounds in
  exactly the phrases where that fighter has the tune.
- The Composed suites that exist today (`composed_build`, the band and theme suites, the fighter suites that cover
  a converted fighter) are updated to the new music in the stage that changes them. Speed is measured in the pilot.

## Calls made while writing this (Claude's, for Aedan to check)

- The tune is handed over every phrase for the whole fight, two bars at a time unless a style guide says otherwise.
  This follows from leaving out E2.
- Loudness, range and key stay steady across the fight. The K.O. stays the band's moment, as today.
- "Busier" means more notes, off-beat accents, quick runs and ornaments. The backing part gets busier too.
- The quiet colours (mutes, soft mallets, plucked strings) belong to the light end of the technique ramp, as the E4
  clip had them.
- A fighter's written part rests while its own special-move sound plays.
- The level window: about 8 dB between a fighter's quietest and loudest notes, and nothing more than 3 dB over its
  usual tune level, special-move sounds included.
- The score is rewritten from the music seed at each render and not saved in the fight file. No file format change.
- The Music screen gets no new controls. Melody style stays and leans the writer.
- The seven theme families the app already has are the families for the style guides.
- The pilot is TRUMPET, CLARINET and TUBA with the Jazz guide. The build waits for Aedan after the pilot only.
- A fighter not yet converted, and a pinned fighter, play as in 1.10.0 with the other part written around them.
- Speed: the target is at most 25% longer than 1.10.0's build, measured and reported in the pilot.
- Light moments (jumps, swings, the tuba's oom and pah) pull the rhythm at a quarter of a hit's weight.
- The parts swing with the theme's band, so a note on a swung off-beat hit sounds up to about 75 ms after it.
  Heavy-hit sounds and re-strikes land exactly on the hit.
- A fight with a pinned or not-yet-converted fighter has no middle section. It still has the drummer's kicks.
- A fighter's tone still thins and roughens as its health drops, OUT OF TUNE still detunes, and a move that
  overrides the other fighter's line still does. The leader no longer plays louder and the trailer softer, hurt
  fighters no longer drop notes, and the leader's doubled third goes.
- The K.O. hit gets the winner's heavy-hit sound. The band's own K.O. hit stands in for the kick.
- The 3 dB trim on special-move sounds covers the fighter's own bus, not the shared effect and band buses.
- The pin stays for good, with today's hit-to-note path behind it.

## Calls made in stage 2, the winds (Claude's, for Aedan to check)

- A fighter's signature sounds stay beside its written part, with their pitches where they have one: the horn's
  echoes repeat the written call note, the baritone horn's landed chord, the piccolo's bounce ticks, the bass sax's
  climbing bumper bells, the oboe's sour twin in the enemy's voice, the bagpipes' drones, the bassoon's MOUNTAIN KING
  theme. Its ordinary hit notes (a swing's honk, a stomp's dot, a beam's A, a sting's 8th) are the written part's.
- SOUSAPHONE, OPHICLEIDE, BASS SAX, CONTRABASSOON and CONTRABASS CLARINET play a bass line while the other fighter
  has the tune, as the tuba does. TROMBONE, BARI SAX, BASS CLARINET and BASSOON hold long notes.
- The piccolo's tune sits in its low and middle octaves (D5 to F6); its top octave stays for its own moves.
- The bagpipes' tune has all nine notes of the chanter, in the fight's key, and only the ways a piper has: slurs, a
  finger slide, a finger vibrato, bends and scoops. Everything the tongue, lip or breath does on other reeds is
  set aside with the reason on its sheet.
- The double reeds (oboe, bassoon, contrabassoon) get no subtone, slap tongue or smear; the oboe no growl.
- A special move's sound that starts on an event of its own (the tenor's dive, the bassoon's MOUNTAIN KING, the bass
  clarinet's LIGHTS OUT) makes its room from that event (`Reads::sounds`).
- A note too short to speak at its written strength is blown harder, so a grace note is heard on a flute's low
  notes and on the low saxophones.
- Each fighter was checked on one simulated fight against the rules of the pilot. Nothing here was heard: the
  listening page's clips are measured only.

## Fixed after Aedan's listen of the winds (2026-12-03)

Aedan heard four things on the stage 2 page. Two came from the new composer, two were older sounds that the cleaner
written parts left bare.

- **A fast repeated ding (Bass Clarinet v Euphonium).** The ring's clash sound played on every clash event, and two
  balls that stay pressed together clash on every step: 564 times in that fight. Under Composed a touch now sounds
  once (`SAME_TOUCH`, 0.1 s between clash events of one touch). Classic keeps the kit's behaviour.
- **Chord stabs a bit loud (Oboe v Bassoon).** The heist band's plucked chords sat at the level of its other chord
  layers, and their short, sharp notes stood over the fighters. They are 4.5 dB lower in the band's mix. The band's
  level is set as a whole, so that is about 2 dB lower against the fighters, with the other layers 2 dB up.
- **The contrabassoon out of tune.** Its pitch measured within 10 cents of every written note. The notes were
  wrong: over a chord with a lowered note the key lacks (D flat 7 in F minor has C flat) the tune kept the scale
  step over it (C natural), a semitone above the band's chord. The writer's scale over a chord is now spelled
  by letter: each chord note the key lacks takes the place of the key's note of the same letter (C flat for C, D flat
  for D, C sharp for C), so a chord built on a note outside the key (D flat in C minor) is covered too.
- **The bagpipes' swell in the wrong key (Piccolo v Bagpipes).** The drones and all the pipes' own tunes (WAR CRY,
  HIGHLAND FLING, the title blast, the stinger, the bag giving out) were fixed on A, whatever the fight's key. Under
  Composed they move to the fight's key, each note on the scale's nearest note. Classic keeps them on A.

## Calls made in stage 3, the bowed strings (Claude's, for Aedan to check)

- A bow has no breath, so a string part rests only where its phrases do. Its quiet colours at the start of a fight
  are the mute on the bridge, the bow over the fingerboard and a plucked phrase, on every other phrase. Its showy
  ways from the middle on are the tremolo, the bow by the bridge, the wood of the bow (struck and drawn), the
  snapped string, the left hand's pluck inside a run, and the finger's slides. Bounced and hammered strokes are plain
  playing: how a short note and the first note of a phrase are bowed.
- The player's own vibrato is narrower at the start of a fight and widens to its usual by the end.
- CONTRABASS and OCTOBASS play the bass line while the other fighter has the tune. The contrabass plucks it, as a
  band's bass walks, and bows its tune. The octobass bows everything, one long bow a note, as it plays today.
- Heavy-hit sounds: the violin a tremolo scooped in, the viola a snapped string, the cello a tremolo falling away,
  the contrabass a slap, the octobass a heavy bow that slides in and off. A hammered stroke at full strength and a
  bare snap on the two basses came out more than 12 dB over the note, past what the player evens out, so they are
  not used there.
- What stays beside the written part: the violin's pizzicato darts, PIZZICATO, TREMOLO and SCREECH; the viola's
  counted plucks, VIOLA JOKE and MELODY AT LAST; the cello's embrace chord, its shake, PRELUDE and SWAN SONG; the
  contrabass's slaps, stomps and THE ELEPHANT; the octobass's levers, pedal and BELOW HEARING. A move whose sound is
  a tune of its own length in beats (The Swan, the elephant's waltz, the viola's two bars of melody) makes its room
  in beats (`Reads::beats`), so the room is right at any tempo.
- Harmonics, the choice of string and the shortest clipped stroke are set aside with the reason on each sheet.
- A bowed string plays no grace note shorter than four turns of the string at its pitch (the low notes of the two
  basses): a bow needs that long to start the string, and the note measured 8 to 18 dB under the part.
- The viola's own sounds were written in C minor for its episode and stayed there in any key (its title chord, the
  count-in, MELODY AT LAST, the stinger and the other endings): the same fault as the bagpipes' drones. Under
  Composed each note now takes the same step of the fight's scale (`fighters/shared/keyed.rs`, for any fighter).
  The other four strings already follow the chords. A sweep of every other fighter for the same fault follows.
- The master could turn a fighter down by 9 dB at the most to bring it to its place over the band. A written
  octobass stood 14 dB over the band, so it was left 5 dB over its place: 10 dB over the violin on full-range
  speakers, and the violin was pushed down whenever the octobass played. Turning down now reaches 18 dB
  (`polish::TRIM_DOWN`); turning up stays at 9. Of the eight winds fights of stage 2 one was at the old limit: the
  cornet against the flugelhorn was left 1.3 dB over its place.
- Each of the five was checked on one simulated fight against the rules of the pilot. Nothing here was heard.

## The winds' own sounds follow the key (2026-12-03)

After the bagpipes and the viola, every wind fighter's own sounds were read for notes fixed in its first episode's
key. Under Composed they now follow the fight's key; Classic keeps every note.

- FLUTE (written in E minor): its title run, FLUTTER TONGUE, PICCOLO's top note and shriek, the broken run when it
  falls apart, the stinger, the run home.
- CLARINET (D minor): its title blast, RHAPSODY, CLARION, the falling note, the stinger, the run home. They move
  upward, since they start on its lowest note.
- TROMBONE (E minor): PEDAL TONE and its stomp, POWER SLIDE, the falling wail, the stinger, the run home. SAD
  TROMBONE keeps its semitone steps and ends on the fight's key note.
- OBOE: its tuning A stays an A in every key that has one, and takes the scale's note beside it in the others (an A
  held against A flat is in no key). Its stinger's D and its reed crow the same way; its D minor run home takes the
  fight's steps.
- TRUMPET's high C and its shake, and the HORN's falling wail, stay where they are in every key that has the note,
  else take the note beside it.
- A fight file's own title hits are left as written.
- Left alone: the clatter of pieces when a fighter falls apart (struck metal with no clear note), the clarinet's
  SQUEAK, and every sound that already read the chord or the key.
- The plucked strings, keys, bars, SYNTH and TURNTABLES have the same kind of fixed notes; each is fixed as its
  stage converts it.

## Fixed after Aedan's listen of the strings (2026-12-03)

Aedan listened to the stage 3 page and named two things.

- **"In Cello vs Contrabass, there's a weird 'plink' sound every so often which is distracting."** The contrabass
  put a ghost slap on every landed stomp (about 30 in that fight). In 1.10.0 the slap sat on the footfall's plucked
  note; the written part took that note away and left a bare click with nothing under it. Under a written part the
  slap is not played: the written note takes the hit. Every written fighter's clip was then searched for the same
  kind of sound (a bright onset with silence either side): none, beside the bass clarinet's SLAP TONGUE, which is
  meant to pop.
- **"In the intro, the instruments are pretty much inaudible."** The master balanced the fighters against the band
  from FIGHT! to the K.O. only. Before FIGHT! the band opens louder than it plays under the fight and a fighter has
  only its title hit: as the ear weighs it the cello and the contrabass stood 3 to 5 dB under the band there (the
  same in 1.10.0) and 4 to 5 dB over it in the fight. The master now measures the fighters' place over the band
  before FIGHT! as well, and where it is lower than in the fight, half the difference goes onto the fighters and
  half comes off the band's music (not its effects), 4 dB each at the most, easing back over the half second before
  FIGHT! (`polish::intro`, `polish::INTRO`). Every Composed fight; Classic is not touched.

## Calls made in stage 4, the plucked strings and the keys (Claude's, for Aedan to check)

- **Chords.** Under the other fighter's tune ACOUSTIC, ELECTRIC and UKULELE strum the bar's chord, HARP rolls it,
  and PIANO, ORGAN and ACCORDION play it under the hands (`Backing::Chords`). BASS GUITAR plays the bass line, as
  the tuba does. The writer voices a chord of three or four notes under a top note that moves as little as it can
  from the chord before; a chord note that would grind against a tune note a semitone away (in any octave) is left
  out of that chord. The rhythm is the style guide's (`Guide::comp`): two chords a bar early in a fight, four in
  the middle, eight late.
- **A chord is as loud as one backing note.** Each of its notes sits under the backing level by what makes the
  whole chord as loud as one note there (`db::CHORD`). The notes that sound with a tune note (a chord rolled under
  it, the octave under it) share 4 dB under that note, so a heavy hit's note with its chord is 1.5 dB over the note
  alone.
- **A strum is down on the beats and up between them**, 8 to 13 ms a string; a harp's roll is 28 ms a string; a
  quick chord is rolled quicker so it is whole within the first third of its room.
- **Ways of playing made of more notes** are the performer's: a chord rolled under a tune note (the writer leaves
  the chord notes that fit under each tune note), the octave under a note, tremolo picking. A harmonic is written
  to sound the written note (the string an octave under, touched in its middle). A bend on a plucked string is
  pushed up to the note from under it.
- **Quiet colours and the ramp.** Early: the thumb's pluck, the palm on the strings (a muted pluck is a short one
  with no vibrato), the hand over the neck; the piano's soft pedal and a hand on its strings; the organ's string
  and soft stops; one accordion reed. How a string is plucked brightens with the fight (flesh, nails, a pick), an
  organ's registration grows from flutes to the chorus, an accordion's register from two reeds to the musette to
  the master. Showy: slides, bends, harmonics, dead notes, the pluck by the bridge, tremolo picking, rolled chords,
  octaves, the electric's pinch harmonics and taps, the bass guitar's slap, pop and taps, the string plucked inside
  the piano, the organ's reed stops and octave coupler, the accordion's bellows shake.
- **The piano's pedals**: a tune's long notes ring under the sustain pedal, a phrase's last note under a half
  pedal, and its chords are held by the middle pedal so nothing else rings along.
- **Heavy-hit sounds**: the acoustic guitar and ukulele a picked strum, the electric a chord slammed and dived, the
  bass guitar a slap, the harp a rolled chord with the octave under it, the piano an octave with a rolled chord,
  the organ full organ with the octave coupler, the accordion a bellows shake on the master register.
- **What stays beside the written part**: every special-move sound and effect. The piano's key thump, the organ's
  pipe thump, the acoustic's slap and sweep, the electric's zap and buzz, the ukulele's whoosh, the harp's snap
  (on the written note) stay; their notes went to the written part.
- **Sounds stuck in one key**, fixed as each was converted: the piano's falling-apart cluster, the accordion's tear,
  the acoustic guitar's rebuild run and BIG STRUM's low string (the chord's root now), the bass guitar's slide, the
  ukulele's default title strum and rebuild run. Open strings snapping when a guitar or ukulele falls apart are
  left: an open string is the pitch it is.
- **The written part's place on the bus** was set for ORGAN, ACCORDION, ACOUSTIC and OCTOBASS
  (`Sound::written_gain`): their special-move sounds stood 3 to 5 dB lower against the written part than against
  their notes in 1.10.0. The UKULELE's did too, but its bus already needs most of what the master can turn a
  fighter up by, so its written part stays at the usual place.
- An ORGAN whose fight file gives it the bass role plays a bass line, not chords, as any bass-role fighter does.
- Each of the eight was checked on one simulated fight against the rules of the pilot (`composer2_chords`).
  Nothing here was heard.


## Fixed after Aedan's listen of the plucked strings and keys (2026-12-03)

Aedan's words: "I'd like the Organ to only play with the Church Organ sound and any techniques related to it. It's
other techniques don't sound like an organ. Same goes for Piano, don't have it play the notes plucked inside the
piano. There is a long stretch of stadium rock where the drums don't play. It also has a similar issue where the
intro for the band is way louder than the fighters."

- **The organ is the church organ, all fight.** A plain note is already the grand chorus he picked (O8), so the
  written part changes no stops: no string, flute or reed stops, no registration that grows over the fight, no
  crescendo pedal, no tremulant. What it keeps belongs to that organ: the swell box closing on long chords under
  the other's tune and on every other bar's long tune note, the octave coupler, the octave under a note, the short
  stopped note. A heavy hit is the chorus with the coupler and the octave under. This replaces what the stage 4
  calls above say about the organ's stops.
- **Nothing is played inside the piano.** The plucked string, the harmonic with a finger on the string and the
  hand-muted note are off the piano's sheet. Its quiet colours are the soft pedal, the short note and the pedals;
  its showy ones the octave and the rolled chord.
- **Stadium rock's unplugged band was a strum and a kick.** The theme fades between a plugged-in band and an
  unplugged one as the lead changes. Under Composed the layered band wrote its kit, bass and guitar to the plugged
  buses only, so while ACOUSTIC led (10 s at a time in the test fight) the drums and bass faded out with them. The
  layered band now has the unplugged set's hand percussion (cajon, tambourine, shaker) and upright bass, playing
  whenever the kit and the bass guitar do. Classic is untouched.
- **Its intro stood over the fighters for the same reason.** The theme matches the two sets' loudness over the
  fight; with the unplugged set nearly empty, the match turned it up some 9 dB, and the intro's upright bass with
  it. With the set whole, and its three layers' levels set so each sits where the plugged one does, the intro's
  band is at or under the fighters.

Checked by measurement and by the tests; nothing here was heard.

## Calls made in stage 5, the struck and the electronic fighters (Claude's, for Aedan to check)

- **An instrument sounds like itself.** After Aedan's note on the organ and the piano, every sheet of this stage
  sets aside the ways of playing that turn the instrument into something else, each with its reason in the sheet
  (`aside`): a marimba bowed or struck with the shaft, a snare with its snares off or under a felt mallet, a bass
  drum under a kick beater or a rimshot, a timpani's harmonic. What is left is what a player of that instrument
  does all night.
- **A drum has no tune, so it gets a groove and phrases of strokes** (`Backing::Groove`, `Kit`). Under the other
  fighter's tune DRUMS, SNARE DRUM and BASS DRUM play a written groove that grows with the fight: three levels
  each, the kit from kick and cross-stick to kick, snare, hats and a ghost note. On its own turn a drum plays the
  style's rhythm bent onto its hits, as a tune is: the beats on the kit's beat pieces (kick on one and three, snare
  on two and four), the notes between on the toms, down the toms in a phrase's last bar. The bass drum is tuned to
  the bar's chord root, where it plays today.
- **A drum's strokes keep the loudness its voice gives them** (`WrittenPart::own_levels`). The player levels every
  other fighter's notes to one loudness; a ghost note levelled up is no ghost, and the kit's cymbal levels are
  Aedan's. A stroke is as hard as it is written, a hit of the fighter's strikes it harder, and the written levels
  only add the backing drop and the hits' pushes.
- **A heavy hit on a drum**: the kit's is a rimshot on the snare whatever piece the note fell on, the snare drum's a
  rimshot, the bass drum's its BOOM (a full stroke), the timpani's a wooden mallet, the marimba's an octave with a
  roll.
- **Flams and drags start early.** Their grace strokes come before the beat, so the main stroke lands on it.
- **Mallets change with the fight**: soft yarn to hard yarn on the marimba, soft felt to hard felt on the timpani,
  brushes on the snare's early phrases and the cross-stick under its early grooves.
- **MARIMBA** backs with chords and rolls its long notes; **TIMPANI** takes the bass line under the other fighter
  and bends a phrase's ends with the pedal.
- **SYNTH** backs with an arpeggio of the bar's chord (`Backing::Arp`): six notes a bar early, eighths in the
  middle, sixteenths late, never a note that grinds against the tune. Its written notes carry the waveform of its
  cables' level, as its arp's notes always did (a sine, then a square, then a saw: `Sound::written_note`). Its hits
  are read from the plugs: the volts land on nearly every sixteenth and tell the tune nothing. SAWTOOTH stays the
  synth's own for the four beats its arms lash (the sweep and a supersaw stab on every cut, as in 1.10.0, where the
  pulses stop for it too): the written part rests there. Measured first with the cuts handed to the written part,
  SAWTOOTH stood 9 dB lower over the synth's ordinary playing than in 1.10.0.
- **TURNTABLES** plays stabs: a written note is the decks' short organ stab however long it is written, three of
  them as a chord under the other fighter's tune. The scratches stay as they are, and the record under the needle
  is pressed in the fight's key under Composed (it was F minor in every fight).
- **What stays beside the written part**: every special-move sound and effect. The marimba's FIVE OCTAVES, TREMOLO
  roll, DEAD STROKE and the landing's knock; the timpani's interval hit, PEDAL SLIDE, squeeze and FULL SET; the
  kit's DRUM ROLL, CRASH CYMBAL and DOUBLE KICK; the snare's RIMSHOT and BUZZ ROLL, and under FLAM every written
  stroke has its grace tap; the bass drum's BOOMs, DRUM ROLL, HEARTBEAT and the cannons; the synth's clicks, wave
  and three moves; the decks' scratches and three moves. DRUMS keeps its own victory solo.
- **Every fighter but the TARGET DUMMY now has a sheet.**

## Calls made in stage 6, the style guides (Claude's, for Aedan to check)

- **Every family has its own guide** (`composer2/guide.rs`, `ALL`): Latin, Rock, Electronic, Orchestral, Folk and
  Marching join Jazz, and the general guide stays as the plain one the tests and the listening page compare
  against. A theme takes the guide of its family (`themes/family.rs`); a theme without a family is a march, as it
  is for the band.
- **What each guide leans on.** Latin: the three-three-two pattern and tunes that push into the next beat, a bass
  that leaves the beat for the fifth ahead of it, chords on a montuno's off-beats, a middle section round the
  circle of fifths. Rock: square riffs on the beats and the eighths, a bass on the root that ends up driving
  eighths, chords held and then chugged, a middle section through the flat seventh, no turns. Electronic: short
  loops on the sixteenths, a bass that repeats its root and jumps the octave, chords as stabs on the off-beats, no
  grace notes or turns. Orchestral: four-bar phrases, long notes and dotted rhythms that grow into runs, a bass
  that holds and then walks, chords held and then a dotted figure. Folk: dance tunes in eighths with grace notes
  and turns, a bass on root and fifth, chords on the off-beats. Marching: tunes on the beats with dotted figures
  and repeated notes, an oom-pah bass, chords on the after-beats, a middle section a fourth up (the trio).
- **A guide leaves techniques out** (`Guide::left_out`), the performer skips them: no growls, shakes, slaps or pops
  in an orchestral theme, no growls, flutter-tongue, slaps, pinch harmonics or tapped notes in a folk one, no
  breathy tone in rock or a march. **A heavy hit keeps its own way of playing in every style**: that sound is the
  fighter's voice, as its special-move sounds are, so a tenor sax still growls its heavy hits in an orchestral
  theme.
- **Drum grooves come from the style** (`Guide::groove`, `Beat::{Low, Back, Tick}`). A guide names the low stroke,
  the backbeat and the ticking stroke at three levels and each drum plays them on its own pieces (`Kit::down`,
  `back`, `tick`), as hard as the piece takes them (`Kit::leans`: the snare drum plays its low strokes softer, the
  bass drum leaves the ticks out). The general guide has none, there a drum keeps its own grooves.
- **A phrase longer than two bars is a question and an answer.** The orchestral guide's four-bar phrases are
  written as two halves of two bars, each with its own opening and its own close, so a wind breathes in the middle
  and a hit still finds a phrase start every two bars. A victory solo's phrases stay at two bars at the most.
- **A wind playing the bass line leaves the last eighth of the bar out** where the guide's pattern has a pickup
  there: it is where the player breathes.
- **The player reaches 18 dB** (`player::REACH`, was 12). The guides' rhythms put a handful of notes out of reach
  (a violin by the bridge 12.3 dB over, a slapped bass note 13.2 dB over, a guitar's pinch harmonic 12.5 to 17 dB
  under, depending on its pitch), so they came out a decibel or more off their level. A wind is still asked to
  blow harder from 12 dB (`player::BLOW`), as before. `written_report` now lists any note the player could not
  reach, the victory solo's too.
- **The fighters' levels do not move with the guide.** On the six fights of the listening page each fighter's
  level over the band is the same under the plain guide and its family's, and no fight has a bare click the plain
  guide's does not have.

## Calls made in stage 7, the finish (Claude's, for Aedan to check)

- **The first composer is out.** With a sheet for every fighter it wrote for the TARGET DUMMY alone, which never
  played the line. `compose`, its six styles' phrase writers, the harmony pass between two composed lines and the
  `melodies` survey are removed. What stays: the Auto pick of the melody style (a fight keeps the style it had),
  the styles themselves as leans of the writer, and each fighter's signature motifs.
- **A pinned fighter is a line the written part keeps clear of.** "Keep this fighter's line as written" plays the
  fight file's line; the other fighter's written part now avoids notes that grind against it, as the design
  asked. A fight with a pinned fighter has no middle section, since that changes the chords under the pinned line.
- **The guide's Music section** describes the new Composed and names Melody style, Volume, How showy and How busy.
  Its picture of the Music screen is from before those rows: it can only be retaken in the real app on Windows
  (`ballfight-studio.exe --guide-pictures`), so that is a step for the next install.

## Fixed after Aedan's listen of stages 5 and 6 (2026-12-03)

Aedan: "The snare drum plays way too many rolls. The piano's not chord notes are too quiet, and the chords are too
loud. Synths soft notes are too quiet."

- **The snare's rolls.** The snare's voice plays a plain note held longer than 0.3 s as a press roll, and the
  performer gave every stroke with a gap after it that length. A kit can now say how long a single stroke may be
  written (`Kit::stroke_ms`, the snare's 250): a stroke stays a stroke unless the sheet asked for the roll. Measured
  on Snare Drum v Bass Drum: 18 rolled stretches on the snare's track before, none after.
- **The piano's chords.** In the mambo the band has a piano of its own on the bus `piano`, which is the PIANO
  fighter's bus too. The master levels that bus as the fighter, so the band's chords came up to fighter level and
  the fighter's single notes went down with them. While a written fighter that backs with chords fights, the band's
  layers on its bus rest from FIGHT! to the K.O. (`Written::band_rests`, read in `music/layers.rs`): the fighter is
  the band's player of that instrument, as a bass-role fighter is its bass. The piano's own chords are also written
  2 dB further under (`Backing::Chords { under }`). Measured on Trumpet v Piano: single notes over chords 2 dB
  before, 6 dB after; the master's trim on the piano's bus from -9.6 dB to -1.4 dB.
- **The synth's soft notes.** Its backing arpeggio is low on the keys and a sine or a square until its cables
  level up. Levelled alike, such a note is weaker to the ear than a bright one. A part can now lift a written note
  after it is levelled (`Sound::written_lift`), and the synth lifts a note that is duller to the ear
  (`player::brightness`) toward its saw in the middle of its tune, by 4 dB at most. Measured on Synth v Electric:
  the backing under the tune, as the ear weighs it, 7.7 dB in the first third before and 5.0 dB after.

A drum fighter still shared the bus `drums` with 21 of the bands. Nothing was heard wrong there at the time, but the
review of Dec 16, 2026 measured it: the master levelled the kit and the fighter as one, so the DRUMS' own strokes stood
3 to 15 dB lower than in the other themes. Since then a fighter never shares a bus under Composed
(`MusicCtx::bus_of`): where the band has a bus of its name, the fighter's is `<name> fighter`. The band's player
still rests where the paragraph above says so.

## Left to the builder

- The score's types, the names of the pieces, and which crate each lives in.
- The exact thresholds for strong and heavy hits, within "clearly above usual, 3 to 10 a fight".
- The rhythm patterns, phrase shapes and chord recipes in each guide, and the entries of each idiom sheet, tuned on
  the listening pages.
- How each fighter's `sound.rs` is split into "notes from hits" and "everything else", and what becomes of the small
  decorations some fighters hang on a hit note today (a clarinet's twelfth above on a landed cut). They either move
  to the idiom sheet as a hit figure or go.
- Which unlanded attack events count as light moments for each fighter kind.
- The leveller's settings, and how technique levels are measured and stored.
- The floors and caps in the tests, set from the pilot's measurements.
- The order of instruments inside a stage.

## From the sketch

The idea sheet's clips came from a throwaway rule-based composer written in Python outside the app
(`ballfight-studio/composition/tools/` in the project files: `sketch.py`, `full.py`, `sheet.py`, and two throwaway
Rust examples, `phrase.rs` and `fightmap.rs`). It is not product code and nothing of it is committed. It is worth
reading before stage 1: it has a working version of the fight map, the phrase hand-over, the rhythm that bends to
the hits, the re-strike, the heavy-hit figure, the technique ramp and the middle section, each behind its own switch.
Things it got wrong that the real build should not repeat: muted notes came out 12 to 16 dB too quiet until they were
corrected by hand, and growled notes with a full accent stood far above everything else.
