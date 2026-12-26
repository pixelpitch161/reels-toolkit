# Backing hits: design (2026-12-04)

Status: approved by Aedan on 2026-12-04 02:18Z, with one addition: "Add a slider (or dropdown might be easier to use)
to change the note limit, by default one added per eight note, but can be changed up or down. Approve otherwise".

## Why

Composer 2 (installed in 1.12.0) gives the fighters the tune in turns, two bars each. The fighter without the tune
plays a quiet backing part. While it backs, its ordinary attacks make no note of their own. Only strong hits strike
its held note again, and heavy hits play their own sound.

Aedan, 2026-12-03 22:53Z to 22:57Z: "Brainstorm an option for the fighters to not take turns playing, instead
playing with even their basic attacks", then "It's fine for them to take turns with main phrases, but I also want
their main attacks to make some sort of playing, even if its a little quiter", "This is more so of an addition than
it is a change", and "The current composer system is really good, but it's just missing that one thing, which I
think could be implemented without necessarily changing the rest of the composition".

Measured across the 31 review fights of Composer 2 stage 7 (SYNTH left out, at about 8 hits a bar): a fighter's hits
start a note 81% of the time on its own turn (1,370 of 1,691) and 28% of the time while it backs (493 of 1,742).

## What Aedan picked

From the idea sheet https://claude.ai/artifact/LM9d7hrVLbYKBYnNHAHNWP (clips from a throwaway build, source in the
project files under `ballfight-studio/composition/backing-hits/`). His words, 2026-12-04 02:14Z: "P4, A2, L1, O1,
S2. Include a Volume slider for each fighters backing hits as well".

- **P4, answers plus re-strike.** When the backing fighter attacks, it answers with a short note where the tune
  leaves room. Everywhere else, the attack strikes its held backing note again.
- **A2, every move counts.** Landed hits and the fighter's light moments both play: swings, jumps and shots that
  don't land. The light moments are the ones its idiom sheet already names (`Reads::lights`).
- **L1, -4 dB.** These notes are as loud as the backing notes, measured against the fighter's usual tune note. This
  is inside the level window, so it keeps his rule against very quiet notes.
- **O1, every hit on its own turn.** On a fighter's own turn, every ordinary landed hit gets a note. Today a tune bar
  holds at most 5, 8 or 11 notes by busyness, and a hit past that limit gets none.
- **S2, a switch, on by default.** The Music screen gets a switch to turn backing hits off for a fight.
- **A volume slider per fighter.** Each fighter gets its own slider for its backing hits.
- **A note limit the owner can change** (02:18Z, with his approval). By default one added note per eighth note, and
  it can be set lower or higher. See 5.

Ideas he saw and left out: P1 re-strike only, P2 stabs, P3 answers only, A1 landed hits only, L2 to L4 (quieter, or
growing over the fight), O0, S1 always on, S3 switch off by default.

## Goals

- A backing fighter's attacks and moves are heard in the music, quietly, without changing anything else the composer
  writes.
- The tune keeps right of way: an answer never starts on the same moment as a tune note.
- The owner can turn the feature off for a fight, and set each fighter's backing-hit level.

## Non-goals

- The turns, the tune, the backing parts, the middle section, the ramp, the band and every level other than these
  notes stay exactly as they are.
- Classic. It keeps its code and sound byte for byte.
- New techniques. These notes are plain.

## Anti-goals

- A rattle: a fast hitter (the PIANO lands 137 hits while backing in one review fight) playing every sixteenth.
- An answer that grinds against the tune or the chord.
- A note that jumps out. Nothing here goes over the backing level unless the owner moves the slider.

## How it works

### 1. Which moments play

For each written fighter, in the bars where it backs (`plan.tune(bar) != Some(k)`):

- its **ordinary landed hits** (grade Plain). Strong and heavy hits keep what they do today: the re-strike, their
  own sound, the drummer's kick;
- its **light moments** (A2), the events its sheet's `Reads::lights` lists.

Left out, as today: anything inside the fighter's own special move (that move's sound is its voice there), the
K.O., and a moment that already starts one of its own notes.

**The note limit.** Each fighter adds at most one note per eighth note by default. The owner can change it per
fighter (see 5). Inside one span of the limit, a landed hit wins over a light moment, and the harder hit wins over
the softer one. Re-strikes and answers count toward the same limit.

### 2. What each moment plays (P4)

Done in the writer after both parts are written and before the special moves take their room (the place the spike
used, `writer.rs` after `write()`):

- **An answer**, when the other fighter's tune starts no note within a sixteenth of the moment. It is a short note, a
  sixteenth or an eighth long (up to the next moment), on a chord note in the upper half of the fighter's backing
  range. Each answer steps from the last one, so they make a small line. It must pass the same check every backing
  note passes today: it never sits a semitone from the tune for longer than a sixteenth (`Writer::clear`). If the
  moment lands inside a held backing note, that note stops at the answer and comes back after it at the same pitch,
  when at least three sixteenths of it are left.
- **A re-strike** in every other case, done in the performer next to today's strong-hit re-strike (`with_hits`): the
  held note is struck again at the moment, at the same pitch. A re-strike needs a held note that has sounded for at
  least a sixteenth (today's strong-hit rule asks for an eighth). In the backing's own rests a moment that cannot
  answer stays silent.

**How each kind of fighter does it (my calls):**

| Backing part | Answer | Re-strike |
| --- | --- | --- |
| Held notes (winds, bowed strings, organ, accordion) | one short note | the held note |
| Chords (piano, guitars, harp, ukulele) | one note, or two a third or more apart | the chord's top note |
| Arpeggio | one short note | none (its notes are already short) |
| Bass line | none: no notes above the line | the bass note, or the bass note moves onto the moment when it is a sixteenth away |
| Drum groove | a ghost stroke on the groove's own piece, at the stroke strength the kit uses for ghosts | none |

The organ and piano rules hold: no new stops on the organ and nothing played inside the piano.

### 3. On a fighter's own turn (O1)

In the writer's rhythm step (`Writer::rhythm`), a landed hit that is not met by moving a nearby note gets a note of
its own even when the bar's limit (`ROOM`) is full. Two things stay as they are: the breath at a phrase's end (no
note after the 10th sixteenth of a phrase's last bar), and the slow instruments' rule against two notes a sixteenth
apart. Light moments on its own turn keep today's job (they only move notes), so the tune does not get crowded
(my call). In the spike, the TRUMPET's turn in its review fight went from 60 to 66 of its 76 hits.

### 4. How loud (L1 and the slider)

- An added note (answer, re-strike from an ordinary hit or a light moment, ghost stroke) plays at the backing level,
  **-4 dB** under the fighter's usual tune note, at the backing strength (`STRENGTHS[0]`), with no accent push from
  damage. A strong hit's re-strike keeps today's level.
- The **Backing hits** slider moves that level from -6 dB to +6 dB around -4 dB in half-dB steps, so from -10 dB to
  +2 dB under the tune. The lowest settings go under the window's quiet floor of -5 dB. That is allowed for these
  notes only, because the owner chose it.
- The fighter's Volume slider still moves everything the fighter plays, these notes included.
- The level checks (the quietest and loudest note of a part, the leveller on each fighter's bus) count these notes
  like any backing note. A note under the floor because of the slider is not lifted.

### 5. The app and the fight file

- **The switch (S2).** On the Music screen, under Composed, a switch named "Backing hits", on by default. Fight file:
  `music.backing_hits = false` is written only when it is off. A file without it plays them, so an old Composed fight
  rendered again gets them, as it gets every composer change. Classic ignores it.
- **The slider.** In each fighter's tuning group, under "How busy": a "Backing hits" slider, -6 to +6 dB like Volume,
  shown only for a fighter the composer writes. It is greyed out while the switch is off. Fight file: a new `hits`
  number in the fighter's `[music.tuning]` row, written only when it is not 0. Like the other tunings, a change keeps
  the same seed and asks for a new take.
- **The note limit.** Beside that slider, a "Backing hit limit" dropdown, also only for a fighter the composer
  writes and greyed out while the switch is off. Its choices are "1 per half note", "1 per quarter note", "1 per
  eighth note" (the default) and "Every hit". Fight file: a new `limit` in the fighter's `[music.tuning]` row, the
  span in sixteenths (8, 4, 2 or 1), written only when it is not 2. A change keeps the same seed and asks for a new
  take. The choice is per fighter (my call), so a fast hitter like the PIANO can be held back while its opponent
  keeps every hit.
- The hint line under the tuning group gains one sentence on what the slider does. The guide's Music section gets a
  short paragraph and the switch and slider by name. Its picture of the Music screen is already due for a retake
  at the next install, so this change adds no extra step.

## Calls made during the build

- A wind's or a bowed string's held note sounds for an eighth before an answer or a re-strike cuts into it (a held
  note cut to a sixteenth barely speaks on a slow-starting wind: the TENOR SAX's player check caught it). Other
  fighters keep the sixteenth.
- A slow instrument (one too slow for sixteenth runs at the fight's tempo) keeps its notes two sixteenths apart here
  too.
- A chord's re-strike strikes the whole chord again, at the chord's level.
- A bass line's note a sixteenth off the moment (and off the beat) moves onto it, where that grinds against nothing.

## Speed

The added notes reuse the backing notes' strengths and shapes, so most are already in the note cache. The Composed
build time stays inside Composer 2's limit: at most 25% slower than 1.10.0 for the same fight. The build measures
the three review fights from the idea sheet against today's build.

## Tests

In the cloud, only what changed:

- Writer: answers never start within a sixteenth of a tune note, never grind against the tune, sit on chord notes
  in the upper backing range, and at most one added note falls in each span of the fighter's note limit, for every
  setting of the dropdown. A held note resumes after an answer.
  With the switch off, both parts are exactly today's. O1: every ordinary own-turn hit outside the breath and outside
  special moves starts a note.
- Performer: ordinary hits and light moments re-strike held notes, at -4 dB plus the slider, and none falls inside a
  special move.
- Fight file: `backing_hits` and the `hits` and `limit` tunings are read and written, and both are left out when usual.
- The app's Music screen test covers the switch, the slider and the dropdown.
- `classic_golden` and the kit-parity tests are unchanged. Composer 2's suites (`composer2_winds`,
  `composer2_strings`, `composer2_chords` and the rest) are updated where their counts change.

## Listening page

One page, with the idea sheet's three fights plus one for each backing kind the sheet had no clip of: a bass line
(SOUSAPHONE or TUBA backing), a drum groove (SNARE DRUM) and an arpeggio. Each plays before and after at the same
loudness, with the measured share of backing hits that now sound. The checks from earlier Composer 2 pages apply,
including the bare-click check, so that no added note is left as a lone click.

## Process

Approved 2026-12-04 02:18Z. It is one stage with one pull request into the build branch
`claude/project-thread-h102zt` and runs through to merge without waiting. It is not installed unless he asks.
