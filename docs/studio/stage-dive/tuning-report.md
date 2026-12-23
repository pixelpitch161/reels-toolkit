# Stage Dive tuning report (plan Task 10, controller's rulings 27 to 31)

The engine's numbers and brain tuned so fights are fair and reach the K.O. window. This is the second pass (Task 10
fix 1), after the controller's rulings 28 to 31: one warm-up turn for everyone, the Bass Clarinet's endpin plants only
standing still, a hook's pull carries on past the hooker, and a spin also shoves 1 outward. Measured again on
2026-12-17 after fix 2 (the brain's threat check reads the tuned push, see "What changed") with
`crates/bf-stagedive/examples/tune.rs` and the committed `data/tuning.json`, which fix 2 left as it was.

To measure again (from `studio/`): `cargo run --release -p bf-stagedive --example tune -- --seeds 20 --samples 2000`
(about a minute on 4 cores). It plays every ordered pair of the 49 as a one on one and as squads of 3 at 30 bars
(20 seeds a pair, seeds from `1 << 40`) for targets 2 and 3, then 2,000 matches of each setting at 24, 30, 36 and 44
bars, fighters drawn from all 49, Auto stage, default formations (Line; Ring for a Free For All), for target 1. Fit is
the example's own copy of the beat sheet (design 8.4, as Task 12 defines it): the K.O. lands in 0:49 to 0:53, FT3, FT5
and LC4. `--write` runs the tuner (see "The numbers"); `--caution X` and `--warm-up N` play every match with that
set-up constant.

## The four targets

| Target | Result |
| --- | --- |
| 1. Fit share at least 1% in every setting (ruling 28) | **Met, on the line.** All 28 settings, 1.0% to 7.0%. Lowest: mixed pairs at 36 bars 1.0% (20 of 2,000), mixed pairs at 44 bars 1.2%, Free For All 4 at 44 bars 1.3% |
| 2. Every fighter's own fit share at least 1% | **Not met for one.** Ukulele 0.7%; the rest 1.0% (English Horn, Accordion) to 9.7% |
| 3. Every fighter wins 40 to 60% | **Not met.** 29 of 49 in the band; 20 outside, 0.15 to 0.75 (below) |
| 4. `speed` passes with real-length matches | **Met.** 320 to 482 matches a second over runs, 12.1 turns a match (asserted: at least 100 and 10) |

The test's squads are now drawn round the whole roster (300 matches, squads of 3 on 7x7 at 30 bars), so no one
pairing sets its pace.

### Target 1: fit share (window share) by setting and bars

2,000 matches each. The window turn: 10 at 24 bars, 13 at 30, 15 at 36, 18 or 19 at 44.

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 2.5% (3.8%) | 2.8% (3.5%) | 3.7% (3.9%) | 2.4% (2.5%) |
| Squads of 2 | 3.4% (4.0%) | 1.7% (1.8%) | 1.5% (1.6%) | 1.5% (1.5%) |
| Squads of 3 | 2.5% (5.9%) | 2.8% (4.5%) | 1.3% (2.4%) | 1.9% (2.9%) |
| Squads of 4 | 2.1% (6.0%) | 2.4% (5.1%) | 1.7% (2.9%) | 2.6% (4.4%) |
| Mixed pairs | 4.3% (4.8%) | 1.8% (1.8%) | 1.0% (1.0%) | 1.2% (1.2%) |
| Free for all 4 | 5.1% (5.1%) | 2.8% (2.8%) | 1.4% (1.4%) | 1.3% (1.3%) |
| Free for all 6 | 6.8% (7.3%) | 7.0% (7.3%) | 4.2% (4.3%) | 4.5% (4.8%) |

Matches with no K.O., and the K.O. turn's 10th, 50th and 90th percentiles:

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 37% · 6/7/10 | 30% · 6/8/12 | 24% · 6/9/14 | 23% · 6/9/16 |
| Squads of 2 | 34% · 4/6/10 | 30% · 4/7/11 | 28% · 4/7/13 | 25% · 4/7/14 |
| Squads of 3 | 60% · 6/8/11 | 50% · 6/9/13 | 43% · 6/10/15 | 40% · 6/11/18 |
| Squads of 4 | 78% · 7/9/11 | 63% · 8/11/13 | 53% · 8/12/16 | 46% · 8/12/18 |
| Mixed pairs | 29% · 4/6/10 | 23% · 4/7/11 | 21% · 4/7/12 | 20% · 4/7/14 |
| Free for all 4 | 24% · 5/7/10 | 16% · 5/7/11 | 14% · 5/7/12 | 12% · 5/7/13 |
| Free for all 6 | 69% · 7/10/11 | 48% · 8/11/13 | 39% · 8/12/16 | 29% · 9/13/18 |

Of the matches whose K.O. lands in the window, how many pass FT3 / FT5 / LC4:

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 76: 76/51/76 | 69: 69/56/69 | 77: 77/74/77 | 50: 50/48/50 |
| Squads of 2 | 81: 81/68/81 | 35: 35/34/35 | 31: 31/31/30 | 30: 30/30/30 |
| Squads of 3 | 119: 114/92/73 | 90: 90/81/64 | 47: 47/46/27 | 58: 58/57/38 |
| Squads of 4 | 121: 103/96/66 | 102: 87/91/63 | 57: 53/55/36 | 88: 81/83/62 |
| Mixed pairs | 95: 95/87/95 | 36: 36/36/36 | 20: 20/20/20 | 25: 25/25/25 |
| Free for all 4 | 103: 103/103/103 | 55: 55/55/55 | 28: 28/28/28 | 26: 26/26/26 |
| Free for all 6 | 147: 137/146/147 | 146: 139/146/146 | 87: 85/87/87 | 95: 91/95/95 |

With one warm-up turn the K.O. comes early: at 30 bars over every pair the median K.O. turn is 7 to 8 (window 13).
The four-fighter settings on 6x6 (squads of 2, mixed pairs, Free For All 4) are the fastest (median turn 7 at every
bar count) and sit nearest the 1% line at 36 and 44 bars, where the window is turn 15 or 18 to 19. A fit there is
roughly one seed in 70 to 100, which is what Find fights must search through. Fix 2 left mixed pairs at 36 bars
exactly on the line (20 of 2,000, 1.0%; it was 22), so no hand step was made.

### Caution (IB3), measured with one warm-up turn

Measured in fix 1, before fix 2 (the threat check then read the table's push for the tuned-down shovers); not
measured again. The same numbers, 2,000 matches a setting, lowest fit share and where:

| Caution | Lowest setting | Settings under 1% |
| --- | --- | --- |
| 0.15 | 1.1% (mixed pairs at 44 bars) | 0 |
| 0.3 | 0.8% (mixed pairs at 36 bars) | 1 |
| 0.5 | 0.8% (mixed pairs at 36 bars) | 1 |
| 1.0 | 1.1% (mixed pairs at 36 bars) | 0 |

Caution barely moves the pace: the same setting, mixed pairs at 36 bars, is lowest at every value and wanders between
0.5% and 1.4% with the sample (on the numbers before the last hand steps, 1.5, 2 and 3 measured 1.0%, 1.1% and
1.4% there). So no per-bar table: **caution is
1.0 at every bar count** (`play::CAUTION`), the highest measured that keeps target 1. A teetering teammate then costs
83 (55 for teetering, 28 for its nearness to the edge), plus 40 when an enemy could put it off next turn, against the
brain's tie-break draw of at most 6 either way.

### Targets 2 and 3: every fighter at 30 bars

Win share over the matches with a K.O. (one on one, squads of 3, the two averaged), the share of its matches with no
K.O. and with a K.O. far too early (more than 4 turns before the window), and its own fit share. `<` marks a miss.

```
fighter                    sends reach taps | duel  squad  avg  | no KO  early | fit
TRUMPET                        2     6    2 | 0.50  0.44  0.47  |    8%    60% | 2.2%
CORNET                         3     6    1 | 0.00  0.29  0.15  |   33%    26% | 3.3% <
FLUGELHORN                     2     6    1 | 0.52  0.54  0.53  |   12%    56% | 1.5%
BASS TRUMPET                   1     1    1 | 0.44  0.64  0.54  |   43%    22% | 3.5%
MELLOPHONE                     1     3    1 | 0.70  0.70  0.70  |   33%    27% | 4.1% <
HORN                           1     3    1 | 0.37  0.64  0.51  |   53%    16% | 6.1%
TROMBONE                       1     3    1 | 0.41  0.66  0.53  |   46%    19% | 3.7%
TUBA                           1     1    1 | 0.40  0.66  0.53  |   79%    10% | 1.3%
EUPHONIUM                      2     1    1 | 0.65  0.59  0.62  |   46%    29% | 2.6% <
BARITONE HORN                  1     2    1 | 0.52  0.36  0.44  |   40%    17% | 7.4%
SOUSAPHONE                     0     6    1 | 0.16  0.41  0.29  |   17%    36% | 4.3% <
OPHICLEIDE                     2     6    1 | 0.45  0.52  0.48  |   46%    31% | 2.4%
FLUTE                          2     6    1 | 0.51  0.39  0.45  |   13%    51% | 2.6%
PICCOLO                        3  line    1 | 0.51  0.49  0.50  |    6%    57% | 3.3%
CLARINET                       1     2    1 | 0.57  0.46  0.52  |    7%    74% | 1.8%
BASS CLARINET                  1     1    1 | 0.66  0.56  0.61  |   38%    29% | 3.0% <
CONTRABASS CLARINET            2     2    1 | 0.68  0.32  0.50  |   67%    12% | 2.1%
OBOE                           2     6    1 | 0.44  0.34  0.39  |   17%    47% | 2.2% <
ENGLISH HORN                   1     2    1 | 0.57  0.36  0.47  |    7%    73% | 1.0%
BASSOON                        2     1    1 | 0.66  0.21  0.43  |   47%    23% | 5.8%
CONTRABASSOON                  2     1    1 | 0.51  0.44  0.47  |   60%    18% | 3.5%
BAGPIPES                       2     1    1 | 0.42  0.46  0.44  |   51%    23% | 2.5%
SOPRANO SAX                    3     6    1 | 0.51  0.47  0.49  |   10%    63% | 1.7%
ALTO SAX                       2     1    1 | 0.47  0.60  0.54  |   37%    27% | 2.0%
TENOR SAX                      2     5    1 | 0.67  0.66  0.66  |   44%    32% | 2.3% <
BARI SAX                       1     1    1 | 0.41  0.51  0.46  |   72%     8% | 2.0%
BASS SAX                       1     1    1 | 0.66  0.83  0.75  |   73%    13% | 2.2% <
SOPRILLO SAX                   0     1    1 | 0.60  0.13  0.36  |    9%    55% | 1.5% <
SUB-CONTRABASS SAX             1     1    1 | 0.68  0.61  0.64  |   57%     8% | 7.5% <
VIOLIN                         2     6    1 | 0.43  0.49  0.46  |   12%    47% | 3.7%
VIOLA                          1     6    1 | 0.38  0.61  0.50  |    5%    59% | 2.4%
CELLO                          1     1    1 | 0.72  0.63  0.68  |   45%    28% | 2.1% <
CONTRABASS                     1     1    1 | 0.37  0.47  0.42  |   61%    13% | 3.2%
OCTOBASS                       1     1    1 | 0.64  0.34  0.49  |   71%     7% | 2.2%
HARP                           1     1    1 | 0.63  0.66  0.65  |   75%    15% | 1.5% <
UKULELE                        1     1    1 | 0.45  0.48  0.47  |    0%    84% | 0.7% <
ACOUSTIC                       1     3    1 | 0.43  0.59  0.51  |   46%    22% | 3.2%
ELECTRIC                       1     1    1 | 0.56  0.59  0.58  |   39%    29% | 2.8%
BASS GUITAR                    1     6    2 | 0.52  0.46  0.49  |   42%    30% | 2.8%
DRUMS                          1     1    1 | 0.63  0.79  0.71  |   74%    12% | 1.3% <
SNARE DRUM                     1     2    2 | 0.70  0.29  0.49  |   38%    20% | 9.7%
BASS DRUM                      1     1    1 | 0.37  0.89  0.63  |   61%    15% | 2.4% <
TIMPANI                        0     6    1 | 0.18  0.60  0.39  |   10%    43% | 4.6% <
MARIMBA                        0     6    1 | 0.26  0.53  0.39  |   14%    25% | 6.4% <
PIANO                          1     1    1 | 0.66  0.69  0.67  |   61%    16% | 2.5% <
ORGAN                          1     1    1 | 0.63  0.66  0.65  |   79%     9% | 1.5% <
ACCORDION                      2     1    1 | 0.32  0.46  0.39  |   47%    30% | 1.0% <
SYNTH                          1     3    1 | 0.43  0.57  0.50  |   47%    22% | 3.2%
TURNTABLES                     0     1    1 | 0.85  0.59  0.72  |   37%    38% | 1.8% <
win share 0.15..0.75 (20 outside 40-60%); own fit share 0.7%..9.7% (1 under 1%)
```

At 30 bars over every pair the K.O. turn falls: one on one none 28.6%, turn 6 22.3%, 7 10.6%, 8 8.1%, 9 8.8%,
10 3.9%, 11 5.8%, 12 4.2%, 13 4.5%, 14 2.9% (10.1 turns played on average); squads of 3 none 50.3%, turns 6 to 9
27.3%, 10 to 12 15.2%, 13 3.5%, 14 2.8% (11.7 turns played).

### What still misses, and why

The rule calls worked: the **Bass Clarinet** went from 0.93 to 0.61 (one on one 0.98 to 0.66), and two hooks are in
the band: **Ophicleide** 0.48 (was 0.23), **Contrabassoon** 0.47 (was 0.29); the **Accordion** rose from 0.20 to 0.39,
just under it. The spins moved apart: **Turntables** 0.72 (was 0.23), **Soprillo Sax** 0.36 (was 0.22).

Fix 2 (the threat check reads the tuned push) mostly moved the heavy shovers whose sends were tuned down: **Bari Sax**
0.59 to 0.46 (squads 0.69 to 0.51), **Bass Guitar** 0.41 to 0.49, **Bass Drum** 0.65 to 0.63; **Mellophone** went up,
0.67 to 0.70. The count outside stays 20: the Bari Sax was in the band before and after, and the **Accordion** sits
just under it (0.40 shown before, marked outside then too; 0.39 now).

Twenty fighters are outside 40 to 60%:

- **Too strong at their floor** (sends 1, reach 1, taps 1; sizes fixed): Bass Sax 0.75, Drums 0.71, Cello 0.68,
  Piano 0.67, Harp 0.65, Organ 0.65, Sub-contrabass Sax 0.64, Bass Drum 0.63, Bass Clarinet 0.61. Heavies (sent one
  square less) that stall (57 to 79% of their matches have no K.O.) and win most of those that end, above all in squads
  of 3 (up to 0.89). With caution at 1.0 each side guards its fighters more, which favours the hard-to-move ones. No
  number is left to lower them; the Walls (Bass Sax, Harp, Piano) also have a wall length, which is not a tuning lever.
- **The Turntables 0.72** (one on one 0.85): its spin now shoves everyone it turns 1 outward (ruling 31), which from
  the middle of a 5x5 duel stage often puts an enemy on an edge or off; the spin uses none of the numbers (its shove is
  1, its reach is the eight squares round it), so nothing can tune it. The **Soprillo Sax 0.36** has the same spin
  but is light (pushed one square further), and loses its squads (0.13).
- **Too weak at their ceiling**: Cornet 0.15 (a light Sticky at sends 3, reach 6: one on one 0.00, it is put off
  before its sticky pops), Sousaphone 0.29, Timpani 0.39, Marimba 0.39 (Cracks: they send nothing, reach 6 is
  already more than the stages need). Oboe 0.39: the pace step took its sends from 3 to 2 (its K.O.s came far too
  early); at 3 it won 0.53 but sped up the fights.
- **Between two steps**: Tenor Sax 0.66 at sends 2 (0.28 at sends 1, whatever the reach), Mellophone 0.70 at reach 3
  (0.23 at reach 2, sends already 1), Euphonium 0.62 at sends 2 (0.39 at sends 1). The tuner keeps the nearer of the two.
- **Accordion 0.39** (a Hook at sends 2, reach 1): on the band's lower edge; at sends 3 it won 0.72.
- **Target 2, the Ukulele 0.7%**: a light Slick at sends 1 and reach 1 (its floor) whose wet squares add squares to
  every push; 84% of its matches end far too early and none stall, so it has no step left to slow it.

The brain cannot favour one fighter (one brain per side, IT1: no handicap). The strong heavies need a lever under 1
or the sizes, the spins a number of their own, the Cracks and the Cornet a rule; all are outside the tuner's levers.

## What changed

### Rulings 28 to 31 (`play.rs`, `brain.rs`, `world.rs`, `power.rs`, `special.rs`)

- **One warm-up turn (ruling 28).** `play::WARM_UP = 1`, the same for every set-up: a fighter is cold until it has
  been its side's mover once (FT3's rule). The clock and head-count table (`warm_up_for`) is gone: it held fighters
  back longer in longer videos, a clock game (IP1). A cold fighter is still moved first (+100), and putting a cold
  enemy out still costs 250 on top of the out's 150 and wins nothing.
- **Caution 1.0** (see above).
- **The endpin plants only standing still (ruling 29).** `FighterState::walked` says whether the fighter walked on its
  last turn as mover; the match sets it before the mover acts, and the brain sets it on each walk's copy of the stage,
  so the brain sees that walking gives up the brace. The Bass Clarinet's own move and SLAP TONGUE brace it only when
  it did not walk. The brain's next-turn danger (`threatened`) counts a braced fighter as safe.
- **A hook's pull carries on (ruling 30).** A Hook pulls the first fighter in its line `sends` squares (by size)
  toward the hooker as a push with `past_puller`: the hooker's square does not stop it, so squares left carry it on
  past the hooker's far side, sliding as any push (fighters and walls stop it short, past the front or a side edge or
  into a hole is out, the LED wall stops it on the back row). Ending on the hooker's square, or stopped while on it, it
  stops just short of the hooker. Hook specials go through the same act. A short pull still saves a teammate.
- **A spin also shoves 1 (ruling 31).** After the ring turns a notch, every fighter on the ring still in and not
  braced slides 1 (LOW 2; by size) outward from the spinner, all in one slide (farthest first, ties by index), so a
  decoy or bounce answers it. A spin repeated by a special does both each time.

### Fix 2: the threat check reads the tuned push (`brain.rs`)

The brain's next-turn danger (`threatened`) counted an enemy's push as the larger of `sends` and `rested`. The tuning
changes `sends` only, and every fighter but the Viola has `rested` equal to the table's sends, so for the shovers
tuned down (Bari Sax and Octobass 3 to 1; Bass Trumpet, Mellophone, Cello, Electric, Bass Guitar and Bass Drum 2 to 1)
the danger term counted the table's larger push. It now reads `rested` only under the Viola's rule and only when the
Viola was not its side's last mover, as the shove itself does; every other enemy pushes `sends`. A test of the tuning
file was added too (every key a roster fighter, only `sends`, `reach` and `taps`, each at least 1). No number changed.

### Unchanged from the first pass

- **Start squares** (`lineup.rs`): Line, Wall and Arrow use the rows from the back row to row `n-3`; the Ring runs one
  in from the side edges over the same rows, never two side by side.
- **FT5**: a side's first LV2 and first LV3 are worth 55 more than later specials (25).
- **Danger terms**: each own fighter an enemy could put off next turn costs 40 times caution; a sticky that would put
  its fighter off where it stands is worth 60 to its owner and costs its side 60 times caution.

### The numbers (`data/tuning.json`)

The tuner started from the first pass's numbers and ran 8 rounds at 30 bars, 10 seeds a pair (win share first, then
pace), then hand steps, then 4 more rounds with the pace threshold at 2.5% own fit (from 1.5%: that slowed the
fastest killers and lifted the four-fighter settings at 36 bars off 0.9%), then hand steps again. The tuner's rules
are as before (sizes never change, nothing under 1; reach first for win share when the table's reach is 2 to 5, sends
first for pace), with two changes: a Hook now moves by sends too (its pull counts in full since ruling 30), and it
never steps back to numbers it already played that were out of the band on the other side (it keeps the nearer of
the two), which stopped fighters swinging between two steps.

Hand steps, each checked at 20 seeds a pair: Trumpet taps 3 to 2 (0.61 to 0.41, a Shove; the pace rounds later moved
its sends and reach); Mellophone reach 2 measured 0.23, kept at 3; Euphonium back to sends 2, reach 1 (0.39 at the
table's sends 1); Tenor Sax sends 2 at reach 5 (0.28 at sends 1); Contrabass Clarinet reach 2 (0.33, against 0.75 at 3);
Contrabass taps 2 measured 0.70, kept at 1; Bass Guitar sends 1 (0.62 to 0.40); Accordion sends 2, reach 1 after the
pace rounds overshot to sends 3 (0.72); Viola back to reach 6 (0.38 to 0.49).

42 of the 49 differ from the Powers table:

| Fighter | Size | Shape | Sends | Reach | Taps |
| --- | --- | --- | --- | --- | --- |
| Trumpet | Light | Shove | 1 → 2 | 4 → 6 | 3 → 2 |
| Cornet | Light | Sticky | 2 → 3 | 4 → 6 | 1 |
| Flugelhorn | Light | Fan | 1 → 2 | 2 → 6 | 1 |
| Bass Trumpet | Medium | Shove | 2 → 1 | 5 → 1 | 1 |
| Mellophone | Medium | Shove | 2 → 1 | line → 3 | 1 |
| Trombone | Medium | Pierce | 1 | 4 → 3 | 1 |
| Euphonium | Medium | Lob | 1 → 2 | 4 → 1 | 1 |
| Baritone Horn | Medium | Fan | 1 | 3 → 2 | 1 |
| Sousaphone | Heavy | Crack | 0 | 3 → 6 | 1 |
| Ophicleide | Medium | Hook | 2 | 4 → 6 | 1 |
| Flute | Light | Shove | 2 | 4 → 6 | 1 |
| Piccolo | Light | Shove | 1 → 3 | line | 1 |
| Clarinet | Light | Swap | 1 | 3 → 2 | 1 |
| Contrabass Clarinet | Heavy | Pierce | 1 → 2 | line → 2 | 1 |
| Oboe | Light | Chain | 2 | 3 → 6 | 1 |
| English Horn | Light | Swap | 1 | 4 → 2 | 1 |
| Bassoon | Medium | Shove | 1 → 2 | 1 | 1 |
| Contrabassoon | Heavy | Hook | 2 | 3 → 1 | 1 |
| Bagpipes | Medium | Stomp | 1 → 2 | 1 | 1 |
| Soprano Sax | Light | Fan | 1 → 3 | 3 → 6 | 1 |
| Alto Sax | Medium | Sticky | 2 | 3 → 1 | 1 |
| Tenor Sax | Medium | Lob | 1 → 2 | 4 → 5 | 1 |
| Bari Sax | Heavy | Shove | 3 → 1 | 1 | 1 |
| Bass Sax | Heavy | Wall | 1 | 2 → 1 | 1 |
| Sub-contrabass Sax | Heavy | Stomp | 1 | 2 → 1 | 1 |
| Violin | Light | Fan | 1 → 2 | 2 → 6 | 1 |
| Viola | Light | Shove | 1 | 3 → 6 | 1 |
| Cello | Heavy | Throw | 2 → 1 | 1 | 1 |
| Octobass | Heavy | Shove | 3 → 1 | 1 | 1 |
| Harp | Heavy | Wall | 1 | 3 → 1 | 1 |
| Ukulele | Light | Slick | 1 | 4 → 1 | 1 |
| Acoustic | Medium | Pierce | 1 | 2 → 3 | 1 |
| Electric | Medium | Chain | 2 → 1 | 3 → 1 | 1 |
| Bass Guitar | Medium | Shove | 2 → 1 | 3 → 6 | 1 → 2 |
| Drums | Heavy | Lob | 1 | 3 → 1 | 1 |
| Snare Drum | Medium | Shove | 1 | 3 → 2 | 2 |
| Bass Drum | Heavy | Shove | 2 → 1 | 3 → 1 | 1 |
| Timpani | Heavy | Crack | 0 | 3 → 6 | 1 |
| Marimba | Heavy | Crack | 0 | 4 → 6 | 1 |
| Piano | Heavy | Wall | 1 | 2 → 1 | 1 |
| Organ | Heavy | Lob | 1 | 4 → 1 | 1 |
| Accordion | Medium | Hook | 2 | 4 → 1 | 1 |

Unchanged: Horn, Tuba, Bass Clarinet, Soprillo Sax, Contrabass, Synth, Turntables.

### The tuner and the tests

- `examples/tune.rs`: the every-pair test (one on one and squads of 3), the tuner (`--write`, win share then pace,
  with the memory of numbers tried), the report over 24, 30, 36 and 44 bars and seven settings (targets 1 to 3; a
  setting is marked under 1%), on every core with std threads.
- New tests (each failed first): `warm_up_is_one_turn_everywhere` (replaces the clock table's test),
  `endpin_plants_only_standing_still`, SLAP TONGUE after a walk in `giant_on_bass_clarinet_braces_after`, a braced
  fighter in `counts_who_an_enemy_could_put_off_next_turn`, `bass_clarinet_plants_only_when_it_stood_still` (over 400
  matches, the brace comes exactly on the turns it took no step), `hook_carries_on_past_the_hooker` and
  `spin_also_shoves_one_outward`.
- Changed tests: `spin_turns_a_notch_and_off_the_edge_is_out` and `your_own_size_makes_light` expect the spin's shove;
  `rewind_only_without_walking` puts the enemy out of a walk and a spin's reach (the shove would now win the match
  instead); `setup_refuses_a_fighter_without_row` expects a warm-up of 1; `speed` draws its squads round the roster.

## Calls for the controller

1. **Target 1 holds on its line**: mixed pairs at 36 bars is 1.0% (20 of 2,000) after fix 2, the other four-fighter
   settings at 36 and 44 bars 1.2% to 1.5%; another seed set can dip one to 0.9%. Caution does not move them; the
   pace threshold did.
2. **Target 3** misses for 20 fighters, at the levers' limits: the strong heavies at their floor, the Turntables'
   spin (strong since ruling 31, no number to tune), the Cracks and the Cornet at their ceiling, three between two
   steps, the Accordion just under. **Target 2** misses for the Ukulele (0.7%).
3. **The spin's shove** is 1 (LOW 2) as ruled; if the Turntables should come down, the spin needs a number of its own
   (for example its shove from `sends`, the table's 0 read as "no shove").
