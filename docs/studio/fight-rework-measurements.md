# Fight rework ground rules: measurements (2026-12-08)

What the ground rules (`rework = 1`, every fighter on its starter brain, form 1) do to the fights, measured with
`ballfight pairs` on the build that was merged. Design: `2026-12-08-fight-rework-ground-rules-design.md`.

Every pairing of the 46 fighters (1,035), from both corners, 3 seeds a corner (6,210 fights), even handicaps, every
hit scaled by 0.45 (`--dmg 0.45`, a stand-in for the handicaps the auto-balance finds, so a fight lasts about as
long as a balanced one). Commands:

    ballfight pairs --seeds 3 --dmg 0.45            (rework fights)
    ballfight pairs --seeds 3 --dmg 0.45 --classic  (today's fights)
    ballfight pairs --dummy --seeds 3               (the target check)

## The headline

| all fighters | today | rework |
|---|---|---|
| hits landed per 10 s (each fighter) | 14.0 | 17.3 |
| longest wait between a fighter's own hits (median) | 4.1 s | 3.1 s |
| share of the fight spent far apart (over 3.5) | 25% | 6% |
| pairings where one side lands nothing in some fight | 12 | 10 |
| rope slams dealt per fighter per fight | 0 | 2.9 (about 6 a fight) |
| both jammed in one corner | 0.1% | 0.1% |
| K.O. time, median (after FIGHT!) | 44.7 s | 42.8 s |
| fights with no K.O. before the bell | 68% | 42% |

Corner pile-ups (GM10, slip out, was not picked): none found. Both fighters are jammed in one corner 0.1% of the
time, the same as today, so nothing needs deciding there.

## What the starter brains do not fix (left for each fighter's own rework)

The owner's call during the build (2026-12-08): weak attacks are not tuned through the starter brains; they are
fixed when that fighter's attacks are reworked.

- Attacks aimed ahead of a ball that flies straight land less often against an enemy that steers. Hit rate against
  today's: TENOR SAX 57%, ENGLISH HORN 60%, EUPHONIUM 64%, BARITONE HORN 80%, BASS DRUM 85%. Good early reworks.
- Pairings where one side mostly lands nothing: TIMPANI on BASSOON and CELLO on BASS DRUM (the same today), and
  TROMBONE on CLARINET (0.9 hits per 10 s today, mostly none now).
- Rope slams are uneven: fighters whose hits are many and small rarely send anyone flying (DRUMS 0.2, CLARINET 0.2
  a fight) because a slam needs one heavy hit (6% of the victim's hit points). Each rework gives its fighter a
  heavy hit of its own.
- Win rates at even handicaps are as lopsided as today (the auto-balance handles that per fight); the table is
  there to compare a fighter before and after its rework, not to balance the roster.

## Rework fights, per fighter

```
each fighter against the rest, rework fights, 3 seeds a corner, hits x0.45
name                  wins  no KO   KO s hits/10s  shut   wait   far  toward  slams  corner
ACCORDION               0%    74%   43.5     10.1    0%    2.0    6%     35%    5.9    0.0%
BARITONE HORN           0%    56%   44.1      5.2    0%    8.0    4%     19%    3.0    0.0%
CELLO                   0%    57%   44.0     16.9    3%    3.5    3%     26%    0.3    0.1%
CONTRABASS CLARINET     0%    81%   46.8      9.3    0%    2.0    9%     24%    8.2    0.0%
CORNET                  0%    75%   41.0     18.4    0%    1.6    1%      9%    0.3    0.1%
ENGLISH HORN            0%    70%   42.7      5.4    0%    9.0    9%     16%    2.9    0.1%
MELLOPHONE              0%    63%   46.4     11.8    0%    1.9    5%     13%    0.5    0.1%
PIANO                   0%    49%   42.8     19.9    0%    2.9    2%     11%    0.0    0.1%
PICCOLO                 0%    71%   45.0     24.4    0%    1.3    7%     11%    0.0    0.1%
SOPRANO SAX             0%    76%   46.1     16.4    0%    2.4    4%     10%    0.7    0.1%
SYNTH                   0%    48%   44.1    106.2    0%    1.5    1%     10%    0.1    0.1%
TURNTABLES              0%    69%   45.8      8.3    0%    3.6    8%     24%    8.5    0.1%
VIOLA                   0%    90%   49.1      7.1    0%    2.6    4%     22%    7.3    0.0%
MARIMBA                 1%    53%   44.1     17.1    0%    5.3    3%     20%    0.0    0.1%
TENOR SAX               3%    57%   44.0      4.5    0%   11.0    4%     17%    0.8    0.2%
FLUTE                  12%    55%   45.6     28.7    0%    3.0    6%     14%    0.3    0.1%
BASS GUITAR            14%    43%   46.5     20.5    0%    2.0    4%     34%    3.1    0.0%
SOUSAPHONE             16%    49%   44.4      3.8    0%    8.6    4%     39%    4.4    0.3%
EUPHONIUM              19%    50%   43.5      8.9    1%   11.0    6%     13%    0.5    0.1%
TIMPANI                24%    84%   48.0     11.1    2%    2.8   15%     21%    6.4    0.1%
ALTO SAX               28%    47%   45.2     15.3    0%    4.0    3%     11%    0.5    0.1%
FLUGELHORN             30%    49%   47.2     11.3    0%    2.0    8%     34%    7.8    0.0%
ACOUSTIC               34%    31%   46.8     19.7    0%    2.5    5%     34%    0.3    0.0%
BASS CLARINET          37%    52%   47.3      7.3    0%    3.3    9%     26%    5.8    0.2%
ELECTRIC               42%    19%   46.5     26.7    0%    2.0    3%     32%    0.3    0.1%
BASSOON                49%    32%   40.5     13.1    0%    4.0    1%     26%    0.3    0.2%
OCTOBASS               49%    26%   45.2     21.1    0%    2.1    5%     33%    1.7    0.0%
TUBA                   53%    45%   45.2      6.6    1%    7.5    5%     21%    4.3    0.7%
OPHICLEIDE             56%    41%   45.0     15.4    0%    2.9    5%     26%    2.0    0.0%
VIOLIN                 57%    34%   49.8     21.1    0%    2.4    5%     15%    0.3    0.0%
OBOE                   57%    74%   50.0     32.4    0%    4.4    3%     25%    3.1    0.0%
UKULELE                59%    24%   46.0      8.1    0%    3.4    9%     28%    6.0    0.1%
BASS SAX               62%    45%   45.3     20.2    0%    4.0   18%     27%    5.8    0.2%
BASS DRUM              63%    15%   44.3      8.1    0%    4.0    3%     35%    5.6    1.4%
BAGPIPES               68%    16%   39.1      8.2    0%    3.8    6%     39%    5.3    0.0%
CONTRABASS             70%    10%   35.5     15.8    0%    3.4    1%     68%    3.1    0.1%
CONTRABASSOON          71%    17%   38.7     11.5    0%    4.0    9%     28%    3.8    0.1%
DRUMS                  72%    17%   42.2     22.9    0%    2.0    6%     39%    0.2    0.1%
TRUMPET                76%    13%   45.0     27.6    0%    1.5    6%     28%    6.3    0.0%
SNARE DRUM             81%     4%   34.3     40.5    0%    1.5    2%     40%    1.5    0.1%
HARP                   83%    23%   41.6     24.6    0%    3.7    4%     30%    3.0    0.1%
CLARINET               86%    11%   38.0     15.5    0%    2.5    1%     17%    0.2    0.2%
BARI SAX               90%     7%   31.2      3.1    0%    7.4    4%     32%    2.7    0.2%
ORGAN                  91%    24%   47.2     10.0    0%    2.0   12%     21%    4.5    0.1%
TROMBONE               93%     1%   30.8     18.3    1%    1.5   16%     25%    4.6    0.0%
HORN                  100%     0%   20.6     29.1    0%    1.5    6%     25%    3.0    0.1%
ALL                    50%    42%   42.8     17.3    0%    3.1    6%     25%    2.9    0.1%
shut-outs: 10 pairings
  TIMPANI landed nothing on BASSOON in 6 of 6
  CELLO landed nothing on BASS DRUM in 4 of 6
  TROMBONE landed nothing on CLARINET in 4 of 6
  CELLO landed nothing on TIMPANI in 3 of 6
  CONTRABASSOON landed nothing on TIMPANI in 1 of 6
  EUPHONIUM landed nothing on BASSOON in 1 of 6
  EUPHONIUM landed nothing on UKULELE in 1 of 6
  HARP landed nothing on TIMPANI in 1 of 6
  TUBA landed nothing on FLUGELHORN in 1 of 6
  TUBA landed nothing on TIMPANI in 1 of 6
```

## Today's fights, per fighter

```
each fighter against the rest, today's fights, 3 seeds a corner, hits x0.45
name                  wins  no KO   KO s hits/10s  shut   wait   far  toward  slams  corner
ACCORDION               0%    85%   46.4      5.3    0%    7.0   31%     28%    0.0    0.0%
ACOUSTIC                0%    79%   46.4      6.5    0%    7.0   26%     27%    0.0    0.1%
BARITONE HORN           0%    79%   46.3      6.6    0%    4.9   26%     26%    0.0    0.1%
CELLO                   0%    80%   42.6     11.6    3%    7.5   15%     25%    0.0    0.1%
CONTRABASS CLARINET     0%    89%   49.8      7.9    0%    4.3   31%     27%    0.0    0.0%
CORNET                  0%    84%   44.1     18.8    0%    1.6    7%     21%    0.0    0.2%
ENGLISH HORN            0%    81%   47.5      8.9    0%    3.6   34%     27%    0.0    0.1%
FLUGELHORN              0%    82%   47.6      6.7    0%    5.2   29%     27%    0.0    0.1%
MARIMBA                 0%    81%   48.2     13.2    0%    5.6   31%     28%    0.0    0.0%
MELLOPHONE              0%    84%   45.5     12.0    0%    2.1   37%     28%    0.0    0.0%
PIANO                   0%    77%   44.6     18.1    0%    2.9   25%     25%    0.0    0.1%
PICCOLO                 0%    81%   47.4     24.6    0%    1.1   37%     28%    0.0    0.0%
SOPRANO SAX             0%    86%   46.0     17.3    0%    2.3   32%     28%    0.0    0.1%
TURNTABLES              0%    87%   46.1      8.9    0%    2.3   27%     26%    0.0    0.1%
VIOLA                   0%   100%   53.0      6.1    0%    4.3   32%     28%    0.0    0.0%
SYNTH                   1%    61%   45.5    101.7    0%    2.3    5%     20%    0.0    0.1%
FLUTE                   2%    80%   48.0     17.2    0%    4.0   37%     27%    0.0    0.1%
BASS CLARINET           7%    83%   42.3      6.0    0%    4.4   21%     20%    0.0    0.1%
BASS GUITAR             7%    84%   49.0     19.1    0%    1.9   32%     27%    0.0    0.1%
SOUSAPHONE              7%    68%   45.8      4.4    0%    8.1   17%     37%    0.0    0.5%
TENOR SAX              10%    78%   42.9      8.2    1%    4.5   21%     28%    0.0    0.2%
TIMPANI                13%    91%   41.0      8.9    2%    4.0   20%     20%    0.0    0.1%
UKULELE                19%    78%   46.0      4.5    0%    8.0   19%     25%    0.0    0.1%
VIOLIN                 20%    78%   48.0     11.2    0%    4.6   33%     28%    0.0    0.0%
ELECTRIC               22%    80%   45.0     14.5    0%    4.0   25%     27%    0.0    0.1%
TUBA                   28%    79%   44.5      4.5    0%   14.0   20%     24%    0.0    0.9%
TRUMPET                30%    78%   46.5     12.5    0%    5.0   32%     28%    0.0    0.0%
OCTOBASS               30%    77%   47.0     10.6    0%    5.0   31%     28%    0.0    0.1%
DRUMS                  41%    83%   48.2      9.0    0%    6.0   33%     28%    0.0    0.1%
SNARE DRUM             49%    73%   44.0     13.7    0%    5.7   27%     28%    0.0    0.1%
OPHICLEIDE             52%    81%   48.0      9.1    0%    5.7   26%     29%    0.0    0.1%
BASSOON                53%    30%   43.7     15.0    0%    3.5    2%     43%    0.0    0.5%
ALTO SAX               67%    43%   48.8     17.7    0%    3.8   29%     26%    0.0    0.1%
CONTRABASS             67%    13%   32.8     17.2    0%    2.3    2%     66%    0.0    0.3%
EUPHONIUM              70%    41%   48.0     13.7    0%    5.0   24%     26%    0.0    0.1%
BAGPIPES               71%    44%   43.4      6.5    0%    4.9   15%     29%    0.0    0.0%
BASS SAX               72%    50%   48.3     22.1    0%    2.8   26%     27%    0.0    0.2%
CLARINET               75%    17%   45.0     12.8    0%    3.5    3%     13%    0.0    0.2%
BASS DRUM              75%    24%   48.3      8.4    0%    4.0   14%     38%    0.0    1.0%
CONTRABASSOON          76%    42%   46.4      9.4    6%    4.4   33%     27%    0.0    0.1%
ORGAN                  80%    84%   49.1      8.1    0%    4.0   33%     29%    0.0    0.0%
HARP                   81%    54%   47.4     21.9    0%    4.7   24%     25%    0.0    0.1%
TROMBONE               89%    29%   42.5     12.7    0%    3.5   40%     29%    0.0    0.1%
OBOE                   93%    95%   53.2     34.2    0%    4.1   27%     27%    0.0    0.1%
BARI SAX               93%     6%   33.0      3.1    1%    7.5   17%     41%    0.0    0.2%
HORN                   99%    58%   35.0     12.1    0%    4.5   34%     28%    0.0    0.0%
ALL                    50%    68%   44.7     14.0    0%    4.1   25%     28%    0.0    0.1%
shut-outs: 12 pairings
  CONTRABASSOON landed nothing on CONTRABASS in 6 of 6
  CONTRABASSOON landed nothing on SOUSAPHONE in 6 of 6
  TIMPANI landed nothing on BASSOON in 6 of 6
  CELLO landed nothing on BASS DRUM in 5 of 6
  BARI SAX landed nothing on TIMPANI in 3 of 6
  CELLO landed nothing on TIMPANI in 3 of 6
  CONTRABASSOON landed nothing on TIMPANI in 2 of 6
  BAGPIPES landed nothing on TIMPANI in 1 of 6
  CONTRABASSOON landed nothing on BASSOON in 1 of 6
  TENOR SAX landed nothing on BASS CLARINET in 1 of 6
  TENOR SAX landed nothing on CELLO in 1 of 6
  TUBA landed nothing on ORGAN in 1 of 6
```

## The target check: hits landed per 10 s against each thing the dummy does

TARGET DUMMY, 30 s a fight, 3 seeds. `still` stands where it starts, `straight` flies as every ball does today,
`strafing` side-steps in bursts, `charging` winds up and runs at the fighter, `keep-away` holds a distance of 3,
`dodging` steps out of every attack that is announced. A reworked attack should hold up in every column.

```
target dummy, 30 s each, rework fights, 3 seeds: hits landed per 10 s
fighter                  still  straight  strafing  charging keep-away   dodging
TUBA                       1.0       7.5       2.6       1.0       4.8       1.3
BARI SAX                   3.3       5.2       4.0       3.9       3.5       2.9
SOUSAPHONE                 5.4       4.7       3.0       5.9       1.3       5.4
UKULELE                    3.9       6.3       5.0       9.7       4.6       3.8
BARITONE HORN              7.0       7.7       3.7       2.3       5.0       6.2
BASS CLARINET              6.9       6.7       7.7       7.1       7.2       6.8
TENOR SAX                 13.3       7.2       3.6       0.3       6.3      13.2
VIOLA                      7.4       7.7       7.1       7.4       7.3       7.4
CONTRABASSOON              4.4      11.7      14.0      12.7      12.2       4.2
ORGAN                      9.5       8.1       9.6      10.8       8.5       9.2
ENGLISH HORN              12.9      10.8       5.0       7.0       7.9      13.1
BASS DRUM                 13.5      12.4       7.5      13.6       7.1       8.3
OPHICLEIDE                 2.7      16.8      13.5      13.3      12.1       4.3
BAGPIPES                  12.6       9.5      11.4       9.8       8.8      11.5
ACCORDION                 11.7       9.0      10.8       9.1      10.2      11.9
TURNTABLES                10.5      11.1       9.8      10.3      11.3      10.5
TIMPANI                    8.0      12.4      12.0      11.2      12.2       8.0
FLUGELHORN                10.7      12.0      11.5      12.2      10.1      10.4
EUPHONIUM                 18.2      14.1       3.3       6.2      13.0      18.3
HARP                       8.0      17.3      24.3      12.2      12.7       2.1
CONTRABASS CLARINET       12.3      12.8      12.3      11.8      12.2      12.0
MELLOPHONE                13.0      13.0      12.1      13.0      12.7      13.0
BASS SAX                   2.0      24.1      18.8      19.9      21.1       2.0
MARIMBA                   21.7       7.2       9.8      11.4      15.2      21.8
ACOUSTIC                  18.6      17.6      16.7      18.5      10.8      16.9
SOPRANO SAX               17.0      17.1      15.3      16.3      16.8      16.8
ALTO SAX                  21.3      17.3      10.8      14.6      18.3      22.0
CLARINET                  23.2      13.8      13.9      19.1      17.6      21.2
BASSOON                   24.7      17.5      14.6      17.5      14.9      24.7
TROMBONE                  19.1      18.9      21.0      18.8      20.7      19.3
CORNET                    20.6      19.9      19.2      20.6      19.9      20.7
VIOLIN                    21.7      19.9      19.1      18.5      22.1      22.2
OCTOBASS                  21.4      18.5      21.0      22.0      22.2      22.9
CONTRABASS                23.8      23.3      19.2      24.7      15.9      23.8
BASS GUITAR               23.7      21.8      18.0      21.9      20.5      24.1
ELECTRIC                  22.0      21.4      23.3      22.0      18.0      22.6
CELLO                     22.1      18.9      23.0      20.2      23.8      22.2
PIANO                     32.8      21.3      22.6      24.8      18.6      33.0
DRUMS                     30.5      22.7      27.4      24.8      25.2      28.7
PICCOLO                   27.3      26.3      25.4      24.8      27.4      27.3
HORN                      28.3      31.8      27.9      28.7      28.4      27.0
TRUMPET                   31.0      27.7      29.8      27.6      28.2      30.3
FLUTE                     42.3      38.1      31.9      28.6      31.3      41.8
OBOE                      45.0      31.2      41.3      41.7      41.8      44.9
SNARE DRUM                48.8      51.4      49.0      45.7      51.4      47.9
SYNTH                    111.1     114.9     102.2     116.2      94.7     112.2
```

## Every special move, listened to

The owner's standing ask: every special move plays noise or notes (some lost theirs in the composer update).
`ballfight specials --fights 1` fights the fighters two by two as the app starts a fight (written parts, rework
rules) and measures each move's own sound: what the fight's mix loses when the fighter's own part is silent, while
the move runs. Levels are in dB against the fighter's whole bus; `everyday` is the fighter's own sounds away from
its moves (hit effects and the like).

All 138 moves were used and none is silent. One is faint (BASS SAX FLIPPERS). Nine are no louder than their
fighter's everyday sounds, so the move may add nothing of its own: ACCORDION POLKA, ACOUSTIC CAPO, SYNTH LFO,
BASS CLARINET SLAP TONGUE and LIGHTS OUT, BARI SAX CABLE SNAP, CELLO VIBRATO, BARITONE HORN INVERSION, ENGLISH HORN
RIVER OF TUONELA. A few more are quiet (under -12 dB): PIANO SUSTAIN, CONTRABASS DOUBLE TIME, MARIMBA DEAD STROKE,
CONTRABASS CLARINET FOG BANK and MOTORBOAT. Each fighter's rework checks its own moves again by ear.

```
fighter              special move                 heard level dB  everyday  its sound verdict
PIANO                SUSTAIN                          3    -14.7     -18.5  later     ok
PIANO                GLISSANDO                        3      3.4     -18.5  0.50 s    ok
PIANO                88 KEYS                          2      3.4     -18.5  1.60 s    ok
DRUMS                DRUM ROLL                        8     -0.3     -11.7  1.80 s    ok
DRUMS                CRASH CYMBAL                     5     -7.9     -11.7  later     ok
DRUMS                DOUBLE KICK                      1     -6.9     -11.7  later     ok
VIOLIN               PIZZICATO                        4      3.0     -11.0  0.60 s    ok
VIOLIN               TREMOLO                          2     -9.7     -11.0  0.30 s    ok
VIOLIN               SCREECH                          1     -0.2     -11.0  1.90 s    ok
BAGPIPES             WAR CRY                          4      5.9      -0.7  1.30 s    ok
BAGPIPES             HIGHLAND FLING                   3      5.8      -0.7  1.00 s    ok
BAGPIPES             BAG BURST                        1      5.7      -0.7  1.80 s    ok
ACCORDION            POLKA                            9     -3.8      -4.7  later     cannot tell
ACCORDION            SQUEEZEBOX                       5      3.1      -4.7  0.50 s    ok
ACCORDION            FULL BELLOWS                     1      2.7      -4.7  later     ok
TUBA                 OOMPAH                           6      0.7      -4.0  0.60 s    ok
TUBA                 BRASS WALL                       3     -3.7      -4.0  1.50 s    ok
TUBA                 SUBSONIC                         2      3.6      -4.0  2.60 s    ok
FLUTE                FLUTTER TONGUE                   5     -6.1     -13.9  0.50 s    ok
FLUTE                SNAKE DANCE                      3     -9.0     -13.9  0.45 s    ok
FLUTE                PICCOLO                          1      0.1     -13.9  1.70 s    ok
TROMBONE             SAD TROMBONE                     4      2.7     -16.7  1.50 s    ok
TROMBONE             POWER SLIDE                      2      2.6     -16.7  0.50 s    ok
TROMBONE             PEDAL TONE                       1      5.3     -16.7  1.00 s    ok
HORN                 STOPPED HORN                     2     -2.8     -10.2  0.65 s    ok
HORN                 HORN RIP                         2      2.2     -10.2  0.90 s    ok
HORN                 FINAL FLICK                      1      3.2     -10.2  0.45 s    ok
ORGAN                CATHEDRAL                        3     -0.8      -5.1  1.00 s    ok
ORGAN                PULL ALL STOPS                   2      2.6      -5.1  1.00 s    ok
ORGAN                TOCCATA                          1      9.1      -5.1  1.60 s    ok
HARP                 PLUCK                            6      4.0     -22.2  0.60 s    ok
HARP                 ANGEL WINGS                      4     -5.0     -22.2  0.50 s    ok
HARP                 47 STRINGS                       1      3.0     -22.2  1.60 s    ok
UKULELE              CHUNK                            3      5.8     -10.7  0.30 s    ok
UKULELE              SPEED STRUM                      1      2.7     -10.7  0.30 s    ok
UKULELE              UKE-NADO                         1      4.3     -10.7  1.00 s    ok
ACOUSTIC             CAPO                             3     -5.8      -8.3  later     cannot tell
ACOUSTIC             FINGERPICK                       2      0.5      -8.3  later     ok
ACOUSTIC             BIG STRUM                        1      3.1      -8.3  later     ok
TRUMPET              FANFARE                          3      2.0     -11.6  0.95 s    ok
TRUMPET              DOUBLE TONGUE                    2     -3.7     -11.6  0.45 s    ok
TRUMPET              HIGH C                           1      4.0     -11.6  2.00 s    ok
TURNTABLES           SCRATCH                          4     -4.4      -2.8  0.40 s    ok
TURNTABLES           REWIND                           2      2.1      -2.8  0.80 s    ok
TURNTABLES           BASS DROP                        1      9.0      -2.8  later     ok
SYNTH                LFO                              3      0.1      -2.5  later     cannot tell
SYNTH                SAWTOOTH                         3      2.5      -2.5  later     ok
SYNTH                WHITE NOISE                      1      1.6      -2.5  0.80 s    ok
CLARINET             SQUEAK                           8      1.5      -9.9  0.35 s    ok
CLARINET             CLARION                          5      1.1      -9.9  0.30 s    ok
CLARINET             RHAPSODY                         1      3.2      -9.9  2.00 s    ok
OBOE                 DOUBLE REED                      2     -1.2     -13.0  0.30 s    ok
OBOE                 ENDLESS NOTE                     1      1.1     -13.0  later     ok
OBOE                 ILL WIND                         1      3.0     -13.0  0.90 s    ok
BASS CLARINET        SLAP TONGUE                      9     -5.2      -7.4  later     cannot tell
BASS CLARINET        MULTIPHONICS                     4      0.9      -7.4  0.70 s    ok
BASS CLARINET        LIGHTS OUT                       1     -5.6      -7.4  later     cannot tell
EUPHONIUM            MARCHING ORDERS                  6     -0.6      -4.4  0.90 s    ok
EUPHONIUM            IDENTITY CRISIS                  1      1.7      -4.4  0.80 s    ok
EUPHONIUM            NOT A TUBA                       3      2.1      -4.4  later     ok
BASSOON              STACCATO                         3     -0.1      -6.8  0.45 s    ok
BASSOON              BOCAL HOOK                       1     -0.8      -6.8  0.30 s    ok
BASSOON              MOUNTAIN KING                    2      0.7      -6.8  later     ok
BARI SAX             GROWL                            5      3.8      -4.1  0.60 s    ok
BARI SAX             SKANK                            4      3.6      -4.1  0.30 s    ok
BARI SAX             CABLE SNAP                       1     -2.4      -4.1  later     cannot tell
VIOLA                DOUBLE STOP                      5     -1.6      -5.9  later     ok
VIOLA                MELODY AT LAST                   2     11.7      -5.9  later     ok
VIOLA                VIOLA JOKE                       1     13.7      -5.9  1.20 s    ok
ELECTRIC             DISTORTION                       4     -4.8     -17.4  0.60 s    ok
ELECTRIC             TAPPING                          3     -1.8     -17.4  later     ok
ELECTRIC             GUITAR SMASH                     1      9.5     -17.4  later     ok
CELLO                VIBRATO                          3     -2.2      -2.8  later     cannot tell
CELLO                PRELUDE                          1      2.9      -2.8  later     ok
CELLO                SWAN SONG                        1      5.1      -2.8  later     ok
CONTRABASS           SLAP BASS                        8      4.6     -18.8  0.35 s    ok
CONTRABASS           DOUBLE TIME                      5    -13.9     -18.8  later     ok
CONTRABASS           THE ELEPHANT                     1      5.5     -18.8  later     ok
ALTO SAX             OCTAVE KEY                       5      0.5      -9.8  0.45 s    ok
ALTO SAX             ALTISSIMO                        2      2.3      -9.8  0.45 s    ok
ALTO SAX             ENCORE                           1     -0.4      -9.8  later     ok
TENOR SAX            WALK THE BAR                     4     -0.9      -8.2  later     ok
TENOR SAX            SUBTONE                          1     -2.4      -8.2  later     ok
TENOR SAX            STAGE DIVE                       2      0.7      -8.2  later     ok
SOUSAPHONE           HORN FLASH                       2      3.7      -6.7  0.80 s    ok
SOUSAPHONE           DOUBLE TIME                      2      3.2      -6.7  later     ok
SOUSAPHONE           COMPANY FRONT                    1      3.5      -6.7  later     ok
BASS DRUM            HEARTBEAT                        3      1.6      -1.4  0.60 s    ok
BASS DRUM            DRUM ROLL                        2      0.5      -1.4  2.00 s    ok
BASS DRUM            1812 OVERTURE                    1      3.1      -1.4  3.00 s    ok
CORNET               WA-WA                            3     -6.9     -20.1  0.90 s    ok
CORNET               DERBY HAT                        2     -1.8     -20.1  0.50 s    ok
CORNET               STOP-TIME                        1     -4.5     -20.1  later     ok
CONTRABASS CLARINET  FOG BANK                         3    -12.5      -6.4  0.30 s    ok
CONTRABASS CLARINET  MOTORBOAT                        2    -12.7      -6.4  0.45 s    ok
CONTRABASS CLARINET  SHIP'S HORN                      1     -0.2      -6.4  later     ok
MARIMBA              TREMOLO                          4      1.2     -14.1  1.00 s    ok
MARIMBA              DEAD STROKE                      3    -14.6     -14.1  0.30 s    ok
MARIMBA              FIVE OCTAVES                     1      6.4     -14.1  0.50 s    ok
PICCOLO              TRILL                            5     -8.6     -20.3  0.45 s    ok
PICCOLO              OVER THE BAND                    3      3.1     -20.3  1.80 s    ok
PICCOLO              GLASS SHATTER                    1      1.7     -20.3  0.60 s    ok
SOPRANO SAX          KICK THE HIVE                    2     -2.6     -21.4  0.45 s    ok
SOPRANO SAX          BUZZ OFF                         2     -8.8     -21.4  0.90 s    ok
SOPRANO SAX          QUEEN                            1     -1.3     -21.4  1.20 s    ok
MELLOPHONE           HORNS UP                         3     -9.9     -49.0  later     ok
MELLOPHONE           PRESS BOX                        1     -4.6     -49.0  1.00 s    ok
MELLOPHONE           STADIUM ECHO                     1     -2.3     -49.0  later     ok
TIMPANI              PEDAL SLIDE                     10      2.7     -21.0  1.20 s    ok
TIMPANI              CROSS-STICKING                   5      0.4     -21.0  later     ok
TIMPANI              FULL SET                         1      2.1     -21.0  later     ok
CONTRABASSOON        WATER KEY                        1     -0.3     -14.7  0.50 s    ok
CONTRABASSOON        HOT PIPES                        1      3.5     -14.7  0.70 s    ok
CONTRABASSOON        FIVE AND A HALF METRES           1      4.4     -14.7  1.00 s    ok
FLUGELHORN           FLANKING CALL                    4     -3.9     -20.5  0.50 s    ok
FLUGELHORN           FEATHER SHOWER                   3    -10.8     -20.5  0.90 s    ok
FLUGELHORN           TAKE WING                        1      1.7     -20.5  later     ok
SNARE DRUM           FLAM                             4     -8.8     -13.5  later     ok
SNARE DRUM           RIMSHOT                          2      2.7     -13.5  later     ok
SNARE DRUM           BUZZ ROLL                        1      3.9     -13.5  1.00 s    ok
OCTOBASS             FOOT PEDAL                       6     -4.5      -2.8  0.30 s    ok
OCTOBASS             SEVEN LEVERS                     4      1.9      -2.8  0.30 s    ok
OCTOBASS             BELOW HEARING                    1      5.0      -2.8  later     ok
BASS GUITAR          FRET SLIDE                       3     -6.5     -33.9  later     ok
BASS GUITAR          HEADSTOCK SWING                  1     -4.2     -33.9  later     ok
BASS GUITAR          SLINGSHOT                        1     -1.0     -33.9  later     ok
OPHICLEIDE           SHED SKIN                        7     -5.5     -16.2  0.40 s    ok
OPHICLEIDE           CONSTRICT                        4     -0.1     -16.2  later     ok
OPHICLEIDE           THE SERPENT                      1      0.0     -16.2  later     ok
BARITONE HORN        INVERSION                        4     -8.0     -10.9  later     cannot tell
BARITONE HORN        SUSPENSION                       1     -4.8     -10.9  later     ok
BARITONE HORN        NOT A EUPHONIUM                  1     -1.4     -10.9  later     ok
BASS SAX             FLIPPERS                         3    -15.1     -12.7  0.30 s    faint
BASS SAX             MULTIBALL                        2     -8.7     -12.7  0.30 s    ok
BASS SAX             TILT                             1      3.0     -12.7  later     ok
ENGLISH HORN         RIVER OF TUONELA                 4     -6.2      -8.6  later     cannot tell
ENGLISH HORN         STILL WATER                      2      1.6      -8.6  later     ok
ENGLISH HORN         NEITHER ENGLISH NOR A HORN       1     -3.4      -8.6  later     ok

1 special moves make little or no sound:
BASS SAX FLIPPERS (faint)

9 could not be told from the fighter's everyday sounds (as loud as the move):
ACCORDION POLKA
ACOUSTIC CAPO
SYNTH LFO
BASS CLARINET SLAP TONGUE
BASS CLARINET LIGHTS OUT
BARI SAX CABLE SNAP
CELLO VIBRATO
BARITONE HORN INVERSION
ENGLISH HORN RIVER OF TUONELA

0 were never used:
```
