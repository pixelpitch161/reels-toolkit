# Stage Dive tuning report (plan Task 10, controller's ruling 27)

The engine's numbers and brain tuned so fights are fair and reach the K.O. window. Measured on 2026-12-17 with
`crates/bf-stagedive/examples/tune.rs` and the committed `data/tuning.json`.

To measure again (from `studio/`): `cargo run --release -p bf-stagedive --example tune -- --seeds 20 --samples 2000`
(about two minutes on 4 cores). It plays every ordered pair of the 49 as a one on one and as squads of 3 at 30 bars
(20 seeds a pair, seeds from `1 << 40`) for targets 2 and 3, then 2,000 matches of each setting at 24, 30, 36 and 44
bars, fighters drawn from all 49, Auto stage, default formations (Line; Ring for a Free For All), for target 1. Fit is
the example's own copy of the beat sheet (design 8.4, as Task 12 defines it): the K.O. lands in 0:49 to 0:53, FT3, FT5
and LC4. `--write` runs the tuner (see "The numbers").

## The four targets

| Target | Result |
| --- | --- |
| 1. Fit share at least 2% in every setting | **Met.** All 28 settings, 2.5% to 19.5%. Lowest: squads of 4 at 36 bars 2.5%, at 24 bars 2.6%, at 30 bars 3.0% |
| 2. Every fighter's own fit share at least 1% | **Met, one on the line.** 1.0% to 20.3%. Lowest: Accordion 1.0%, Tuba 1.9%, Cornet 2.9%, Drums 3.1% |
| 3. Every fighter wins 40 to 60% | **Not met.** 35 of 49 in the band; 14 outside, 0.20 to 0.93 (below) |
| 4. `speed` passes with real-length matches | **Met.** 327 to 403 matches a second over runs, 12.7 turns a match (asserted: at least 100 and 10) |

Before this task (the Powers table's numbers, Task 9's brain) 27 of the 28 settings were under 2% and win shares ran
from 0.03 to 0.93.

### Target 1: fit share (window share) by setting and bars

2,000 matches each. The window turn: 10 at 24 bars, 13 at 30, 15 at 36, 18 or 19 at 44.

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 10.8% (28.7%) | 13.2% (16.1%) | 6.5% (6.7%) | 6.2% (6.3%) |
| Squads of 2 | 11.3% (12.6%) | 15.4% (16.4%) | 5.9% (6.1%) | 13.0% (13.2%) |
| Squads of 3 | 3.7% (7.4%) | 6.6% (10.9%) | 3.7% (6.1%) | 14.8% (23.3%) |
| Squads of 4 | 2.6% (8.0%) | 3.0% (6.5%) | 2.5% (3.9%) | 7.4% (12.4%) |
| Mixed pairs | 10.2% (11.9%) | 17.1% (18.0%) | 5.9% (6.1%) | 13.2% (13.5%) |
| Free for all 4 | 14.7% (14.8%) | 18.4% (18.4%) | 10.8% (10.8%) | 19.5% (19.5%) |
| Free for all 6 | 8.5% (8.9%) | 5.1% (5.8%) | 8.6% (9.2%) | 11.8% (12.7%) |

Matches with no K.O., and the K.O. turn's 10th, 50th and 90th percentiles:

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 48% · 10/10/11 | 38% · 12/12/14 | 23% · 12/13/15 | 21% · 14/15/18 |
| Squads of 2 | 34% · 8/9/11 | 40% · 10/12/14 | 25% · 12/13/16 | 24% · 13/16/19 |
| Squads of 3 | 54% · 6/8/11 | 59% · 11/12/14 | 45% · 12/13/16 | 50% · 15/19/21 |
| Squads of 4 | 73% · 8/10/11 | 57% · 8/11/14 | 46% · 8/12/16 | 50% · 14/17/20 |
| Mixed pairs | 30% · 8/9/11 | 30% · 10/12/14 | 19% · 11/12/15 | 20% · 13/16/19 |
| Free for all 4 | 43% · 8/9/11 | 44% · 11/13/14 | 23% · 11/13/16 | 21% · 13/17/20 |
| Free for all 6 | 66% · 7/9/11 | 80% · 11/13/14 | 54% · 12/15/17 | 60% · 16/19/21 |

Of the matches whose K.O. lands in the window, how many pass FT3 / FT5 / LC4:

| Setting | 24 bars | 30 bars | 36 bars | 44 bars |
| --- | --- | --- | --- | --- |
| One on one | 575: 575/217/575 | 321: 321/265/321 | 133: 133/129/133 | 126: 126/125/126 |
| Squads of 2 | 252: 251/227/252 | 329: 327/310/328 | 122: 121/118/122 | 264: 264/260/263 |
| Squads of 3 | 148: 143/119/96 | 219: 206/203/156 | 122: 113/117/87 | 466: 457/463/304 |
| Squads of 4 | 159: 130/122/86 | 129: 107/114/85 | 77: 69/75/57 | 248: 230/243/165 |
| Mixed pairs | 238: 235/208/237 | 360: 359/344/358 | 122: 121/121/120 | 270: 270/265/270 |
| Free for all 4 | 296: 295/295/296 | 368: 367/368/368 | 216: 215/216/216 | 390: 390/390/390 |
| Free for all 6 | 179: 169/179/179 | 115: 101/115/115 | 185: 173/185/185 | 253: 236/253/253 |

At 30 bars over every pair (20 seeds a pair) the K.O. turn falls: one on one none 37.0%, turn 12 33.9%, 13 18.0%,
14 9.1%, turns 8 to 11 2.1%; squads of 3 none 60.1%, turn 12 16.6%, 13 9.9%, 14 8.3%, turns 7 to 11 5.2%. The
fights are long now (13.1 and 13.4 turns played on average), and the share that never reaches a K.O. is high: the
search throws those seeds away, so it costs search time, not fights.

### Targets 2 and 3: every fighter at 30 bars

Win share over the matches with a K.O. (one on one, squads of 3, the two averaged), the share of its matches with no
K.O. and with a K.O. far too early (more than 4 turns before the window), and its own fit share. `<` marks a miss.

```
fighter                    sends reach taps | duel  squad  avg  | no KO  early | fit
TRUMPET                        1     3    3 | 0.71  0.31  0.51  |   24%     1% | 20.3%
CORNET                         3     2    1 | 0.45  0.66  0.55  |   58%     5% | 2.9%
FLUGELHORN                     2     6    1 | 0.49  0.49  0.49  |   18%     1% | 18.5%
BASS TRUMPET                   1     1    1 | 0.45  0.54  0.50  |   49%     1% | 9.1%
MELLOPHONE                     1     3    1 | 0.64  0.52  0.58  |   45%     0% | 11.0%
HORN                           1     3    1 | 0.41  0.58  0.50  |   60%     0% | 8.3%
TROMBONE                       1     3    1 | 0.47  0.58  0.53  |   50%     0% | 10.2%
TUBA                           1     1    1 | 0.51  0.70  0.61  |   88%     0% | 1.9% <
EUPHONIUM                      2     1    1 | 0.48  0.61  0.55  |   52%     0% | 10.9%
BARITONE HORN                  1     2    1 | 0.50  0.49  0.49  |   42%     0% | 12.7%
SOUSAPHONE                     0     6    1 | 0.27  0.43  0.35  |   41%     0% | 13.9% <
OPHICLEIDE                     1     6    1 | 0.11  0.35  0.23  |   61%     0% | 12.3% <
FLUTE                          2     6    1 | 0.49  0.48  0.48  |   24%     1% | 14.3%
PICCOLO                        3  line    1 | 0.41  0.41  0.41  |   20%     1% | 17.6%
CLARINET                       1     2    1 | 0.54  0.49  0.52  |   20%     0% | 13.7%
BASS CLARINET                  1     1    1 | 0.98  0.88  0.93  |   51%     0% | 18.8% <
CONTRABASS CLARINET            1     3    1 | 0.70  0.55  0.63  |   62%     0% | 5.7% <
OBOE                           3     6    1 | 0.41  0.43  0.42  |   19%     2% | 17.5%
ENGLISH HORN                   1     2    1 | 0.55  0.53  0.54  |   18%     1% | 9.4%
BASSOON                        2     1    1 | 0.72  0.38  0.55  |   52%     0% | 11.8%
CONTRABASSOON                  1     6    1 | 0.29  0.28  0.29  |   77%     0% | 3.3% <
BAGPIPES                       2     1    1 | 0.41  0.53  0.47  |   56%     0% | 11.1%
SOPRANO SAX                    3     6    1 | 0.38  0.54  0.46  |   18%     1% | 12.3%
ALTO SAX                       1     1    1 | 0.50  0.49  0.50  |   43%     0% | 8.5%
TENOR SAX                      2     1    1 | 0.49  0.60  0.54  |   51%     0% | 10.7%
BARI SAX                       1     1    1 | 0.41  0.51  0.46  |   73%     0% | 5.9%
BASS SAX                       1     1    1 | 0.45  0.83  0.64  |   74%     0% | 5.9% <
SOPRILLO SAX                   0     1    1 | 0.39  0.05  0.22  |   28%     1% | 10.0% <
SUB-CONTRABASS SAX             1     1    1 | 0.63  0.55  0.59  |   63%     0% | 8.3%
VIOLIN                         2     6    1 | 0.39  0.49  0.44  |   22%     1% | 20.1%
VIOLA                          1     6    1 | 0.36  0.49  0.42  |   17%     1% | 20.3%
CELLO                          1     1    1 | 0.69  0.68  0.68  |   53%     0% | 5.9% <
CONTRABASS                     1     1    1 | 0.45  0.41  0.43  |   61%     0% | 6.6%
OCTOBASS                       2     1    1 | 0.62  0.52  0.57  |   68%     0% | 7.7%
HARP                           1     1    1 | 0.66  0.70  0.68  |   83%     0% | 3.6% <
UKULELE                        1     2    1 | 0.44  0.48  0.46  |    6%     1% | 17.1%
ACOUSTIC                       1     3    1 | 0.54  0.54  0.54  |   51%     0% | 11.7%
ELECTRIC                       1     1    1 | 0.49  0.38  0.43  |   49%     0% | 9.7%
BASS GUITAR                    2     6    2 | 0.48  0.59  0.53  |   39%     0% | 14.2%
DRUMS                          1     1    1 | 0.62  0.85  0.73  |   82%     0% | 3.1% <
SNARE DRUM                     1     2    2 | 0.79  0.28  0.53  |   44%     0% | 19.4%
BASS DRUM                      1     1    1 | 0.39  0.78  0.58  |   66%     0% | 7.7%
TIMPANI                        0     3    1 | 0.46  0.61  0.53  |   30%     1% | 15.3%
MARIMBA                        0     2    1 | 0.59  0.53  0.56  |   35%     0% | 15.6%
PIANO                          1     1    1 | 0.65  0.68  0.66  |   69%     0% | 6.3% <
ORGAN                          1     2    1 | 0.38  0.64  0.51  |   82%     0% | 5.0%
ACCORDION                      1     4    1 | 0.04  0.36  0.20  |   82%     0% | 1.0% <
SYNTH                          1     3    1 | 0.54  0.52  0.53  |   51%     0% | 11.5%
TURNTABLES                     0     1    1 | 0.24  0.22  0.23  |   50%     0% | 5.6% <
win share 0.20..0.93 (14 outside 40-60%); own fit share 1.0%..20.3% (0 under 1%)
```

### What still misses, and why

Fourteen fighters are outside 40 to 60%. None has a step left that the ruling allows.

Too strong, every number already at its floor (sends 1, reach 1 or the table's "next to it", taps 1; sizes fixed):

- **Bass Clarinet 0.93** (one on one 0.98). Its endpin (design: "nothing moves it until its next turn", read as its
  side's next turn) braces it after every push, so in a one on one the enemy never moves it at all, and in squads
  whichever one pushed last cannot be moved. This is the rule, not a number: only a rule call can bring it down (for
  example, a brace that stops only the first push to reach it).
- **Drums 0.73, Cello 0.68, Harp 0.68, Piano 0.66, Bass Sax 0.64, Tuba 0.61**: heavies (sent one square less) whose
  pushes are already sends 1 and reach 1. They stall (53 to 88% of their matches have no K.O.) and win most of those
  that end, above all in squads of 3 (0.68 to 0.85). Tuba is also the lowest own fit after the Accordion (1.9%).
- **Contrabass Clarinet 0.63**: a heavy Pierce at sends 1. Its reach was the whole line (0.69); reach 3 gives 0.63,
  reach 2 drops it to 0.32, so 3 is the nearest the steps allow.

Too weak, with no number that helps:

- **Accordion 0.20, Ophicleide 0.23, Contrabassoon 0.29** (Hooks): the pull stops short of the hooker, so their own
  power never puts anyone off; their outs come from specials. Reach is at 6 (Accordion at 4, see below); sends barely
  count (sends 3 measured 0.24 and 0.30, no better).
- **Soprillo Sax 0.22, Turntables 0.23** (Spin): the spin uses none of the three numbers.
- **Sousaphone 0.35** (a heavy Crack): sends nothing; its reach is at 6, more than the stages need.

The brain cannot help one fighter alone: one brain per side plays every fighter the same way, and IT1 rules out a
handicap. Moving the strong ones down further needs numbers under 1 or the sizes; moving the hooks and spins up needs
their rules. Both are outside ruling 27's levers, so they are the controller's (or Aedan's) call.

## What changed

### Start squares (`lineup.rs`)

The Line, Wall and Arrow keep their shapes but use the rows from the back row (0, by the LED wall, which is not an
edge) to row `n-3`, two rows in from the front edge, so no fighter starts where a push of 2 sends it into the crowd.
One fighter stands on the middle row; more spread evenly over rows 0 to `n-3` (rows 0, 2, 4 for three on 7x7; 0 and 3
for two on 6x6). A line longer than those rows falls back on the old spread over the whole column. The Ring (Free For
All) runs one square in from the side edges and over rows 0 to `n-3`, clockwise from `(1, (n-1)/2 - 1)`, still never
two fighters next to each other. No preset now starts a fighter where a push of 2 puts it off the front (the pace lab found
someone off on turn 1 in 34 to 68% of matches).

### The brain (`brain.rs`, `play.rs`, `world.rs`)

- **The warm-up** (`Setup::warm_up`, `play::warm_up_for`): a fighter is "cold" until it has been its side's mover
  `W` times. A side moves its cold fighters first (+100 to the option), and putting a cold enemy out costs 250 on top
  of the out's 150 (a net -100) and wins nothing. `W = max(1, round(K.O. mean turn / d))` with `d` 3.6 for two fighters,
  4.5 for three or four, 7 for five or six, 11 for seven or eight: at 30 bars a one on one warms up 4 turns; squads of
  2, mixed pairs and Free For Alls of 4 three; squads of 3 and Free For Alls of 6 two; squads of 4 one. `W` is a
  constant of the set-up from the clock and head count; it never changes inside a match.
- **FT5**: a side's first LV2 and first LV3 are worth 55 more than later specials (25), so both levels get fired.
- **Danger terms**: each own fighter an enemy could put off next turn (a cheap check: the enemy walks to a free
  square on a line behind it within its reach, and its push, by size, reaches the crowd) costs 40 times caution; a
  sticky that would put its fighter off where it stands is worth 60 to its owner and costs the fighter's side 60 times
  caution.
- **Caution 0.15** for every bar count (`play::CAUTION`, was 1.0): with the warm-up setting the pace, caution barely
  moves the K.O. turn and only adds fights that never reach a K.O. Measured with an earlier set of numbers, 1,000
  matches a setting: caution 0 and 0.1 left every setting at 2.5% or more; 0.2 put squads of 4 at 36 bars under 2%
  (1.9%), 0.3 one setting (1.8%), 0.6 two. 0.15 keeps a little of the guard (IB3: walking in from an edge, off a crack) at no
  cost in fits. So there is no caution table: one value serves every bar count.
- `FighterState::moves` counts each fighter's turns as mover; `BrainCtx` carries `warm_up` and the side's `fired`
  levels.

What the warm-up is worth (the final numbers, 1,000 matches a setting): with no warm-up 25 of the 28 settings fall
under 2% (most under 1%); with a warm-up of 1 for everyone (only FT3's rule: nobody goes out before its first turn)
6 are under 2% (squads of 2 at 44 bars, mixed pairs at 36 and 44, Free For All 4 at 36 and 44, squads of 3 at 36);
with `W` from the clock and head count, none.

### The numbers (`data/tuning.json`)

41 of the 49 fighters differ from the Powers table (sizes never change, nothing under 1). The tuner moved them in
rounds at 30 bars, 10 seeds a pair: a fighter under 0.42 or over 0.58 moves one step (reach first when the table's
reach is a number from 2 to 5, from 1 to 6, else sends from 1 to 3); a fighter in the band but under 1.5% own fit moves
for pace (up when its matches stall, down when its K.O.s come far too early). Hooks and Cracks move by reach only;
Spins never move. It settled after 3 rounds. Hand steps for five fighters followed, each checked with the example at
20 seeds a pair:

- **Accordion** reach back from the tuner's 6 to the table's 4 (sends stays at the tuner's 1): own fit 0.6% to 1.0%
  (reach 2: 1.1% but 0.15 wins; 3: 0.7%; 5: 0.6%; sends 2 at reach 4: 0.7%). A later `--write` would move it up again,
  since its win share is low.
- **Euphonium** reach 2 to 1: 0.60 to 0.55.
- **Bass Guitar** sends back from the tuner's 3 to the table's 2, and taps 1 to 2: 0.39 to 0.53. Taps are one of ruling 27's levers (the plan's
  first Task 10 text kept them fixed); only a Shove uses them.
- **Mellophone** reach "the whole line" to 3: 0.64 to 0.58; **Contrabass Clarinet** the same, 0.69 to 0.63 (reach 2:
  0.32). The design lets the builder tune how far each fighter reaches; "line" is the table's reach.

| Fighter | Size | Shape | Sends | Reach | Taps |
| --- | --- | --- | --- | --- | --- |
| Trumpet | Light | Shove | 1 | 4 → 3 | 3 |
| Cornet | Light | Sticky | 2 → 3 | 4 → 2 | 1 |
| Flugelhorn | Light | Fan | 1 → 2 | 2 → 6 | 1 |
| Bass Trumpet | Medium | Shove | 2 → 1 | 5 → 1 | 1 |
| Mellophone | Medium | Shove | 2 → 1 | line → 3 | 1 |
| Trombone | Medium | Pierce | 1 | 4 → 3 | 1 |
| Euphonium | Medium | Lob | 1 → 2 | 4 → 1 | 1 |
| Baritone Horn | Medium | Fan | 1 | 3 → 2 | 1 |
| Sousaphone | Heavy | Crack | 0 | 3 → 6 | 1 |
| Ophicleide | Medium | Hook | 2 → 1 | 4 → 6 | 1 |
| Flute | Light | Shove | 2 | 4 → 6 | 1 |
| Piccolo | Light | Shove | 1 → 3 | line | 1 |
| Clarinet | Light | Swap | 1 | 3 → 2 | 1 |
| Contrabass Clarinet | Heavy | Pierce | 1 | line → 3 | 1 |
| Oboe | Light | Chain | 2 → 3 | 3 → 6 | 1 |
| English Horn | Light | Swap | 1 | 4 → 2 | 1 |
| Bassoon | Medium | Shove | 1 → 2 | 1 | 1 |
| Contrabassoon | Heavy | Hook | 2 → 1 | 3 → 6 | 1 |
| Bagpipes | Medium | Stomp | 1 → 2 | 1 | 1 |
| Soprano Sax | Light | Fan | 1 → 3 | 3 → 6 | 1 |
| Alto Sax | Medium | Sticky | 2 → 1 | 3 → 1 | 1 |
| Tenor Sax | Medium | Lob | 1 → 2 | 4 → 1 | 1 |
| Bari Sax | Heavy | Shove | 3 → 1 | 1 | 1 |
| Bass Sax | Heavy | Wall | 1 | 2 → 1 | 1 |
| Sub-contrabass Sax | Heavy | Stomp | 1 | 2 → 1 | 1 |
| Violin | Light | Fan | 1 → 2 | 2 → 6 | 1 |
| Viola | Light | Shove | 1 | 3 → 6 | 1 |
| Cello | Heavy | Throw | 2 → 1 | 1 | 1 |
| Octobass | Heavy | Shove | 3 → 2 | 1 | 1 |
| Harp | Heavy | Wall | 1 | 3 → 1 | 1 |
| Ukulele | Light | Slick | 1 | 4 → 2 | 1 |
| Acoustic | Medium | Pierce | 1 | 2 → 3 | 1 |
| Electric | Medium | Chain | 2 → 1 | 3 → 1 | 1 |
| Bass Guitar | Medium | Shove | 2 | 3 → 6 | 1 → 2 |
| Drums | Heavy | Lob | 1 | 3 → 1 | 1 |
| Snare Drum | Medium | Shove | 1 | 3 → 2 | 2 |
| Bass Drum | Heavy | Shove | 2 → 1 | 3 → 1 | 1 |
| Marimba | Heavy | Crack | 0 | 4 → 2 | 1 |
| Piano | Heavy | Wall | 1 | 2 → 1 | 1 |
| Organ | Heavy | Lob | 1 | 4 → 2 | 1 |
| Accordion | Medium | Hook | 2 → 1 | 4 | 1 |

Unchanged: French Horn, Tuba, Bass Clarinet, Soprillo Sax, Contrabass, Timpani, Synth, Turntables.

### The tuner and the tests

- `examples/tune.rs`: the every-pair test (one on one and squads of 3), the tuner (`--write`, win share and pace), the
  report over 24, 30, 36 and 44 bars and seven settings (targets 1 to 3), on every core with std threads. `--caution`
  and `--warm-up` play every match with that value, to measure them. `kit::set_tuning` lets it play candidate numbers
  in-process (refused once the tuning has been read).
- New tests: `search_and_render_play_the_same_match` (`run(s, false)` equals `run(s, true)` once steps, paths and the
  floor are stripped, 40 seeds of each kind), `warm_up_follows_the_clock_and_head_count`, `presets_two_rows_from_the_front`,
  the brain's `leaves_a_cold_enemy_on_the_stage`, `a_cold_fighter_moves_first`, `a_sides_first_lv2_and_lv3_are_worth_more`,
  `a_sticky_that_would_put_its_fighter_off`, `counts_who_an_enemy_could_put_off_next_turn`, and
  `set_tuning_refused_once_read`. `play.rs` asserts one step time per walk square. `speed` prints its rate and mean turns
  and asserts at least 10 turns a match.
- Changed tests: the formation tests' expected squares (`line_rows_as_written`, `ring_for_free_for_all`,
  `extra_fighter_takes_a_square_of_its_half`'s squares by hand), for the new start squares only. The rule tests in
  `power.rs`, `special.rs`, `walk.rs` and `brain.rs` build fighters with the Powers table's numbers
  (`FighterState::at_table`), since they are written against the table, not the tuning. Longer matches showed two test
  slips: `round_card_is_one_turn` compared float times exactly (now to 1e-9), and `recharge_two_own_turns` expected a
  mixed pair's set back after its holder had gone out (a pair's set comes back only while its holder is in).

## Calls for the controller

1. **The warm-up and IP1.** `W` is a set-up constant from the clock, as ruling 27 allows, but a brain that leaves cold
   fighters alone plays differently early in a match than late. It counts turns moved, not time, and its first step
   (`W` = 1) is the beat sheet's own FT3 rule. It is what carries target 1 (see the measurements above); if it reads
   as a clock game, target 1 fails without it.
2. **Target 3** misses for 14 fighters at the levers' limits; the Bass Clarinet's endpin, the hooks and the spins need
   rule calls.
3. **The hand steps**: taps for the Bass Guitar and a number reach for the Mellophone and Contrabass Clarinet, both
   within ruling 27's "sends, reach, taps" but beyond the plan's first tuner rule.
4. **The Accordion's own fit is 1.0%**, on the line; and squads of 4 at 24 and 36 bars are 2.6% and 2.5% (about 50 of
   2,000 matches), close to the 2% floor.
