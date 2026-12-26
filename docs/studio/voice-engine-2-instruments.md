# Voice Engine 2: the instrument sheets

One sheet per instrument, written before its family is built (design, "Understanding each instrument"). Each sheet
says how the real instrument works, how its tone changes with strength and pitch, how a note starts, lives and stops,
its noises, how it is played, and how far the recordings of it agree. Every claim names its source: a recording set
(see `voice-engine-2-sources.md`) or a published text (listed at the end of each sheet as [1], [2] ...). Where the
literature and the measurements disagree, the measurements win and the sheet says so.

**How the tables were measured.** `cargo run --release -p bf-harness --example recipes -- study <INST>` measures every
recording of every studied set the same way the yardstick does (`bf-harness/src/e2measure.rs`), and prints the medians
by register (low: under C3 = MIDI 48; middle: C3 to B4; high: C5 and up), set and strength:

- *loudness*: the note's level over its first 0.3 s against the same key's loudest recording in that set, dB;
- *brightness*: the tone's centre of gravity (spectral centroid) as a multiple of the note's pitch, early (0.05 to
  0.5 s) and late (0.8 to 1.2 s); 1.0 is a pure tone, higher is brighter;
- *fall*: how fast the fundamental dies while held, from 0.3 to 2.5 s, dB per second;
- *start*: how long the note takes to reach 90% of its loudest (about 1 dB under it), ms;
- *noise*: the part of the sound that lies between the overtones (the hammer's knock, the wind's breath, a
  recording's room noise), early (0 to 0.1 s) and in the held tone (0.3 to 1 s), %.

The PC-only sets were measured on the owner's PC: the Iowa piano recordings keep the room before each note, so each
was first cut 10 ms before its note begins (the tool's `lead_in`); Lars Palo's 4' and 2' ranks are filed by key and
sound one and two octaves over it, so their pitches were moved up (the tool now does both).

---

## Piano (fighter PIANO)

**Plays (since stage 1b):** the struck-string engine, Aedan's pick P16, built from the working parts below and checked
against the four real pianos (`bf-sound/src/voice/engine2/strings.rs` and `board.rs`; "The built engine" below).
**Studied:** VCSL Steinway B, Iowa Steinway B (PC), Salamander Yamaha C5, Headroom Yamaha C3. **Kept, played by no
fighter:** stage 1's recipe voice from the VCSL Steinway B (CC0), strengths vl2, vl3, vl4 (`engine2/piano.rs`, recipe
`bf-content/data/voices/PIANO.ve2`, `RECIPE` in the fighter's voice).

### Working parts

- **Key, hammer and felt.** The key throws a felt-covered hammer at the strings; it flies free for the last few
  millimetres and bounces off [3][4]. The felt is a *hardening spring*: the harder it is squeezed, the stiffer it gets
  (force rising roughly as the compression to a power between 2 and 4) [3]. So a harder blow is not only louder: the
  hammer stays on the string for less time and excites more high overtones, and the tone gets brighter [3][4]. Contact
  lasts a few milliseconds in the bass and under a millisecond at the top [4].
- **Strings.** One string per key in the low bass, two in the upper bass, three from the tenor up [1][2]. The unison
  strings are tuned a hair apart and pass energy to each other through the bridge, so a note first dies quickly (the
  *prompt sound*, the strings moving together) and then slowly (the *aftersound*, the strings out of step) - the
  two-stage decay [1][2]. The same coupling makes single overtones beat, swelling and fading by tens of dB while the
  sum of the note dies smoothly (measured: see "Where the literature and the measurements disagree").
- **Stiffness.** The steel's stiffness makes every overtone a little sharp of a true harmonic, more so the higher the
  overtone: overtone *n* sits at *n* × pitch × sqrt(1 + *B* n²) [1][9]. Measured from the VCSL Steinway B (the recipe
  stores *B* per note): about 2.4e-4 at C1, lowest at C3 (1.2e-4), 3.3e-4 at C4, 1.3e-3 at C5 and 2-3e-3 at C6,
  which is the shape the literature gives (smallest in the tenor, rising steeply in the treble) [9].
- **Soundboard and case.** The bridge passes the strings' motion to the soundboard, which does most of the radiating
  and lends the low notes their body [9].
- **Dampers.** Felt pads that rest on the strings and lift while the key is down. When the key comes up the damper
  lands and the note dies in a fraction of a second. On a grand the top 18 or so keys (from about G6) have no dampers:
  their strings are short and die by themselves [7][8].
- **Pedals.** The *sustain* pedal lifts every damper: the note rings on past the key, and the other strings, all
  free, ring along softly with the note's overtones (sympathetic resonance) [8][9]. The *soft* pedal (una corda)
  shifts the action so the hammers strike one string fewer, with a less worn part of the felt: softer and darker [9].

### How the tone changes with strength and pitch

Measured:

| register | set | strength | loudness dB | bright early | bright late | fall dB/s | start ms | noise early % | noise held % |
|---|---|---|---|---|---|---|---|---|---|
| low | headroom | 0.20 | -17.4 | 3.61 | 3.29 | -3.2 | 30 | 3.2 | 0.1 |
| low | headroom | 0.40 | -9.9 | 4.04 | 3.69 | -3.1 | 40 | 5.0 | 0.2 |
| low | headroom | 0.60 | -7.1 | 4.59 | 3.99 | -3.0 | 30 | 6.7 | 0.5 |
| low | headroom | 0.80 | -3.0 | 5.13 | 4.33 | -2.8 | 30 | 7.9 | 1.0 |
| low | headroom | 1.00 | 0.0 | 5.54 | 4.74 | -2.7 | 30 | 10.5 | 1.7 |
| low | salamander | 0.25 | -9.7 | 2.81 | 2.67 | -1.7 | 28 | 3.7 | 0.1 |
| low | salamander | 0.50 | -6.1 | 3.03 | 2.77 | -2.6 | 38 | 3.9 | 0.1 |
| low | salamander | 0.75 | -3.9 | 3.21 | 2.98 | -2.5 | 30 | 4.8 | 0.1 |
| low | salamander | 1.00 | 0.0 | 3.77 | 3.21 | -2.3 | 38 | 4.8 | 0.3 |
| low | iowa-piano | 0.30 pp | -26.3 | 4.74 | 5.01 | -3.1 | 220 | 47.4 | 0.1 |
| low | iowa-piano | 0.60 mf | -9.7 | 6.89 | 7.45 | -3.0 | 25 | 7.3 | 0.1 |
| low | iowa-piano | 0.90 ff | 0.0 | 9.50 | 9.86 | -3.2 | 20 | 8.6 | 0.9 |
| low | vcsl | 0.45 (vl2) | -0.6 | 3.29 | 3.50 | -2.8 | 32 | 2.9 | 0.1 |
| low | vcsl | 0.70 (vl3) | -0.4 | 5.64 | 5.50 | -3.7 | 20 | 3.1 | 0.2 |
| low | vcsl | 0.95 (vl4) | 0.0 | 6.48 | 5.79 | -3.5 | 18 | 4.5 | 0.8 |
| middle | headroom | 0.20 | -17.5 | 1.63 | 1.42 | -12.6 | 18 | 3.0 | 0.1 |
| middle | headroom | 0.40 | -11.2 | 1.93 | 1.82 | -13.0 | 15 | 3.7 | 0.0 |
| middle | headroom | 0.60 | -7.5 | 2.04 | 2.01 | -13.2 | 15 | 4.2 | 0.1 |
| middle | headroom | 0.80 | -3.7 | 2.09 | 2.12 | -13.2 | 10 | 3.9 | 0.1 |
| middle | headroom | 1.00 | 0.0 | 2.11 | 2.13 | -13.3 | 28 | 4.9 | 0.1 |
| middle | salamander | 0.25 | -12.5 | 1.52 | 1.60 | -10.4 | 15 | 4.6 | 0.1 |
| middle | salamander | 0.50 | -7.7 | 1.78 | 1.65 | -10.8 | 15 | 4.5 | 0.1 |
| middle | salamander | 0.75 | -4.8 | 1.87 | 2.22 | -11.1 | 15 | 4.4 | 0.1 |
| middle | salamander | 1.00 | 0.0 | 1.94 | 2.26 | -11.3 | 20 | 5.5 | 0.0 |
| middle | iowa-piano | 0.30 pp | -25.0 | 1.43 | 1.70 | -9.4 | 70 | 52.3 | 0.2 |
| middle | iowa-piano | 0.60 mf | -10.7 | 2.30 | 2.29 | -9.4 | 20 | 7.0 | 0.1 |
| middle | iowa-piano | 0.90 ff | 0.0 | 2.48 | 2.87 | -11.9 | 20 | 6.3 | 0.1 |
| middle | vcsl | 0.45 (vl2) | -1.0 | 1.25 | 1.21 | -9.5 | 15 | 5.1 | 0.3 |
| middle | vcsl | 0.70 (vl3) | -0.4 | 1.76 | 1.63 | -11.1 | 15 | 4.7 | 0.1 |
| middle | vcsl | 0.95 (vl4) | 0.0 | 1.84 | 1.85 | -10.6 | 15 | 4.6 | 0.1 |
| high | headroom | 0.20 | -18.3 | 0.95 | 0.31 | -12.7 | 5 | 21.8 | 5.1 |
| high | headroom | 0.40 | -12.4 | 1.01 | 0.77 | -15.1 | 5 | 23.3 | 3.4 |
| high | headroom | 0.60 | -8.1 | 1.01 | 0.90 | -15.8 | 5 | 22.0 | 3.5 |
| high | headroom | 0.80 | -5.0 | 1.02 | 0.96 | -16.8 | 5 | 21.4 | 3.3 |
| high | headroom | 1.00 | 0.0 | 1.03 | 0.98 | -15.9 | 5 | 19.0 | 3.2 |
| high | salamander | 0.25 | -15.8 | 0.97 | 0.81 | -15.2 | 10 | 17.2 | 6.7 |
| high | salamander | 0.50 | -11.1 | 0.99 | 0.84 | -15.0 | 10 | 15.0 | 2.8 |
| high | salamander | 0.75 | -6.9 | 1.01 | 1.00 | -15.8 | 10 | 18.1 | 3.5 |
| high | salamander | 1.00 | 0.0 | 1.03 | 1.00 | -14.7 | 10 | 12.8 | 2.8 |
| high | iowa-piano | 0.30 pp | -29.2 | 0.90 | 0.90 | -9.4 | 65 | 100.0 | 11.2 |
| high | iowa-piano | 0.60 mf | -13.3 | 1.00 | 1.00 | -12.3 | 15 | 15.5 | 0.9 |
| high | iowa-piano | 0.90 ff | 0.0 | 1.00 | 1.00 | -14.4 | 10 | 13.6 | 0.8 |
| high | vcsl | 0.45 (vl2) | -0.3 | 0.97 | 0.25 | -18.1 | 10 | 22.8 | 2.8 |
| high | vcsl | 0.70 (vl3) | -0.7 | 1.00 | 0.95 | -17.8 | 5 | 18.3 | 2.2 |
| high | vcsl | 0.95 (vl4) | -0.2 | 1.00 | 0.93 | -19.1 | 5 | 22.5 | 3.0 |

(Notes per cell: VCSL 14/12/16 by register, Salamander 10/7/13, Headroom 9/8/13, Iowa 44, 42 and 44 recordings in
all for pp, mf and ff. A late brightness under 1.0 in the high register means the note has died into the recording's
noise floor by 1 s. Iowa's pp start and noise are the room: its soft notes, the high ones most, are only 15 to 45 dB
over the room's noise.)

What every piano agrees on:

- **Harder is brighter and louder, in every register** (every set, every row) [3][4]. From the softest to the hardest
  recording a piano gets 10 to 29 dB louder (Iowa's pianissimo 25-29 dB, Headroom 17-18 dB, Salamander 10-16 dB:
  how soft each player's softest was) and its early tone's centre rises by 20 to 100% in the low and middle
  registers. At the top the tone is nearly a pure fundamental at any
  strength (bright early about 1.0).
- **Low notes are darker in proportion but far richer**: a bass note's tone centre sits 3 to 6 overtones up, a middle
  note's under 2.
- **Higher dies faster** (every set): about 2-4 dB/s held in the bass, 9-13 dB/s in the middle, 9-19 dB/s at the
  top (Iowa's Steinway the slowest at the top) [2][5].
- **The attack is quick and quicker at the top**: at 90% of its loudest in 20-40 ms in the bass, 10-25 ms in the
  middle and 5-15 ms at the top (Iowa's pp aside, which starts in its room's noise).
- **The hammer's knock is a bigger share of the top notes**: the noise is 3-9% of an early bass or middle note and
  13-23% of a top note [4] (Iowa's softer notes again aside).

### Start, life and stop

- Start: the hammer's knock and the strings' first, brightest moment; the high overtones die first (the late tone is
  darker than the early one in the low register of every set).
- Life: the two-stage decay with beating overtones [1][2]; the recipe carries each overtone's own level over time,
  so the beating of the real strings is kept as measured.
- Stop: with the damper down, the note dies with a time constant measured from VCSL's `Rel` recordings (below);
  undamped top keys and pedalled notes ring on.

### Noises

The hammer's knock against the string and the key hitting the keybed (touch noise) [4]; at the top this knock is a
large part of the sound (table). The damper's soft thud at key-up (in the `Rel` recordings; not modelled). VCSL's
soft layers carry a raised steady hiss from being evened out in level: the recipe drops the steady part (Task 2's
`dehiss`), which none of the other pianos have (noise held 0.0-0.3% in the middle register for Headroom and
Salamander).

### How it is played

Struck notes of any length; chords; the sustain pedal for legato and washes; accents strike harder. No vibrato, no
slides (a piano cannot bend). A repeated key re-strikes a string that is still ringing.

Every technique, as the built engine plays it (asked for as in `voice-engine-2-playing.md`): strength and accent;
staccato to legato by the key's length; the sustain pedal, a half pedal and the pedal coming up at a set moment; the
soft pedal (one string fewer, softer felt); the middle pedal (this note held, the others quiet); a hand damping the
strings; a choked stop; harmonics (the string touched at 1/2 to 1/6 as it is struck); a string plucked inside the
piano. Trills, runs, repeated notes, glissandos and clusters are made of single notes by the composition system.

### The built engine (stage 1b, P16)

Each key's strings are modelled from their parts and run one sample at a time, at any sample rate:

- **Strings.** Each string is a set of stiff-string modes (overtone *n* at *n* × pitch × sqrt(1 + *B* n²)), one to
  three strings a key as on a grand, tuned a hair apart (0.6 cents, wider at the top) so they beat and pass energy
  through the bridge (the two-stage decay comes out of that coupling, not out of a table). The tension glides a hair
  flat as a loud note settles.
- **Hammer.** A felt hammer as a hardening spring (force rising as the squeeze to a power), with its stiffness set
  per key so its contact time matches the register's; a faster hammer squeezes harder, leaves sooner and is brighter.
  Struck at about an eighth of the string.
- **Board.** The strings' push on the bridge goes out straight and through 1400 small resonances of the board (the
  middle of the sketch's two microphones), then the board's average response (a little less low end and upper
  middle, a little more top).
- **Dampers** land over 20 ms when the key comes up; the top keys from F6 have none. Under the sustain pedal the
  strings within two octaves ring along softly (about 26 dB under), driven by the bridge.
- **Room.** The fighter's own small room (2.4 s, fading 60 dB in 1.3 s) and width are added at the bus.

Checked by `bf-harness/tests/engine2_built.rs`: the listening riff's octave bands lie inside the four real pianos'
(within 1.5 dB), the high notes keep their energy over 4 kHz as low as P16's (the "very synthesized" P12 had 17 dB
more there), and repeats differ. Each technique has its own check in `strings.rs`.

### The consensus carried into the recipe

- **The strength steps.** VCSL evened its three strengths out to one loudness (its loudness column reads 0 to -1 dB),
  so the shipped piano's loudness steps are taken from what the other pianos agree on, matched by brightness: each
  VCSL strength's early brightness against its hardest is matched to the strength of each other piano that is as
  bright, and that piano's loudness there is read off (`recipes measure`, `piano_gains`). vl2 is darker than
  Headroom's and Salamander's softest (0.68 of vl4's brightness in the middle register against their 0.77 and 0.78),
  so it takes their softest loudness there; Iowa's pianissimo is darker still (0.58), so vl2 falls between Iowa's pp
  and mf. The median over the four sets and the low and middle registers:

  | VCSL strength | played at | brightness against vl4 (low / middle) | loudness under vl4 |
  |---|---|---|---|
  | vl2 | 0.45 | 0.51 / 0.68 | -17.4 dB |
  | vl3 | 0.70 | 0.87 / 0.96 | -5.3 dB |
  | vl4 | 0.95 | 1 / 1 | 0 dB |

- **The brightness step** is VCSL's own (its recordings were evened in level, not in tone).
- **The damper's time constant by register**, from VCSL's `Rel` recordings (the broadband fall from 3 to 20 dB under
  the peak; the recipe stores it per note, the same for the three strengths), in seconds (the note falls 8.7 dB in
  each):

  | register | keys | time constant, median (range) |
  |---|---|---|
  | low | A#0 to A#2 | 0.097 s (0.059-0.133) |
  | middle | C3 to A#4 | 0.080 s (0.056-0.146) |
  | high, damped | C5 to F#6 | 0.13 s (0.064-0.275) |
  | top, undamped | from G6 | no damper (the recipe's 0.162 s is unused) |

  None of the other studied sets has key-up recordings that the study reads (Salamander's `rel` files were not
  studied), so the damper cannot be checked against them; it is checked against its own recording in
  the yardstick test (the engine's stop time against VCSL's).

### Where the literature and the measurements disagree

- **Single overtones.** The literature describes a smooth two-stage decay [1][2]; measured, a single overtone of a
  real note beats by up to 33 dB within 2.5 s while the whole note dies smoothly. The yardstick therefore compares
  single overtones only in a note's first 0.3 s and the overtones' median after that (the recipe voice's yardstick,
retired with it in stage 1b; the built engine's beating comes from its unison strings).
- **The soft layer's darkness.** VCSL's softest strength is darker than any other piano's softest; it is kept as
  recorded (treated as pianissimo), since the other pianos' softest recordings are not the softest a piano can play.

### Sources

1. G. Weinreich, "Coupled piano strings" (J. Acoust. Soc. Am. 62, 1977), and his lecture
   https://www.speech.kth.se/music/5_lectures/weinreic/
2. J. O. Smith, "Coupled strings", *Physical Audio Signal Processing*, https://ccrma.stanford.edu/~jos/CoupledStrings/
3. D. Russell, "The piano hammer as a nonlinear spring" and "Piano dynamics",
   https://www.acs.psu.edu/drussell/piano/nonlinearhammer.html and https://www.acs.psu.edu/drussell/piano/Dynamics.html
4. A. Askenfelt (ed.), *Five lectures on the acoustics of the piano* (KTH), https://www.speech.kth.se/music/5_lectures/askenflt/
5. K. Wogram, "Decay of the piano tone", in [4]: https://www.speech.kth.se/music/5_lectures/wogram/decay.html
6. (reserved)
7. Mark Goodwin Pianos, "Why the top of a piano has no dampers", https://www.markgoodwinpianos.co.uk/yamaha/top-register-no-dampers
8. Roland support, piano modelling notes on damper and string resonance, https://support.roland.com
9. N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments* (2nd ed., Springer 1998), chapter 12.

---

## Organ (fighter ORGAN)

**Plays (since stage 1b):** the pipe engine, Aedan's pick O8: a grand chorus built pipe by pipe from the working parts
below (`bf-sound/src/voice/engine2/pipes.rs`; "The built engine" below). **Studied:** VSCO 2 CE, VCSL Renaissance
organ (Full), Lars Palo's Bureå and Piteå organs' principals, one rank at a time (PC). **Kept, played by no fighter:**
stage 1's recipe voice from the VSCO 2 CE pipe organ (CC0), main chorus, quiet and loud (`engine2/organ.rs`, recipe
`bf-content/data/voices/ORGAN.ve2`, `RECIPE` in the fighter's voice).

### Working parts

- **Wind.** A blower fills a reservoir that holds the wind at a steady low pressure; the wind runs through ducts to
  the windchests under the pipes [10][13]. When many pipes speak at once the pressure dips a little, so a big chord
  sags slightly in pitch and level, and the wind's small unsteadiness gives every note a faint, slow waver [13].
- **Pallet and pipe.** Pressing a key opens a valve (pallet) that lets wind into the pipes of the drawn stops [10].
  A *flue* pipe (the principals of the main chorus) speaks like a whistle: a sheet of air from the pipe's mouth
  strikes the upper lip and is driven back and forth by the air column, which sets the pitch [10][11].
- **Stops and the chorus.** Each stop is a rank of pipes, one per key, at its own octave: 16' an octave under the
  written note, 8' at it, 4' an octave over, 2 2/3', 2' and mixtures higher still [10]. The main chorus is the
  principals at several octaves sounding together, and the ranks are never exactly in tune with each other, which
  gives the chorus its shimmer [10].
- **How loud.** A pipe sounds the same however hard the key is pressed: the organist makes it louder by drawing more
  stops (and with the swell box, not modelled) [10]. So the organ's "strength" is the setting: quiet (fewer stops) to
  loud (the full chorus with the 16'), and a crescendo is stops coming in.

### How the tone changes with setting and pitch

Measured:

| register | set | setting | loudness dB | bright early | bright late | fall dB/s | start ms | noise early % | noise held % |
|---|---|---|---|---|---|---|---|---|---|
| low | vcsl (Renaissance, Full) | 1.00 | 0.0 | 4.54 | 4.51 | -0.3 | 130 | 9.5 | 0.1 |
| low | vsco | 0.50 quiet | -14.8 | 3.52 | 2.99 | 0.5 | 540 | 22.6 | 0.4 |
| low | vsco | 1.00 loud | 0.0 | 7.26 | 6.73 | 1.2 | 490 | 20.1 | 3.0 |
| middle | vcsl (Renaissance, Full) | 1.00 | 0.0 | 5.16 | 5.21 | -0.0 | 45 | 2.8 | 0.4 |
| middle | vsco | 0.50 quiet | -5.1 | 1.19 | 1.18 | 1.0 | 380 | 5.9 | 0.3 |
| middle | vsco | 1.00 loud | 0.0 | 3.95 | 3.61 | 0.8 | 895 | 5.4 | 0.8 |
| high | vcsl (Renaissance, Full) | 1.00 | 0.0 | 7.03 | 6.75 | 3.0 | 75 | 9.9 | 4.4 |
| high | vsco | 0.50 quiet | 0.0 | 1.00 | 1.01 | 0.3 | 295 | 9.1 | 0.3 |
| high | vsco | 1.00 loud | -3.3 | 1.70 | 1.71 | -0.1 | 605 | 12.3 | 1.6 |
| low | palo-burea | principal | 0.0 | 2.02 | 1.50 | -0.9 | 445 | 19.0 | 0.1 |
| low | palo-pitea | principal | 0.0 | 1.71 | 1.51 | -3.1 | 320 | 5.1 | 0.0 |
| middle | palo-burea | principal | -4.7 | 1.72 | 1.66 | -0.0 | 170 | 3.3 | 0.0 |
| middle | palo-pitea | principal | 0.0 | 1.08 | 1.09 | 0.6 | 150 | 2.5 | 0.0 |
| high | palo-burea | principal | -3.8 | 1.23 | 1.21 | 0.3 | 155 | 2.3 | 0.1 |
| high | palo-pitea | principal | 0.0 | 1.05 | 1.03 | -0.0 | 125 | 3.4 | 0.1 |

(Notes per cell: VCSL 12/12/3, VSCO 13/11/8; Bureå 239 and Piteå 146 recordings in all, its 8', 4' and 2'
principals and Bureå's pedal 8' one rank at a time, so their loudness compares ranks, not settings. Brightness is
against the written note's pitch; VSCO's loud chorus has a 16' an octave under it.)

What the organs agree on:

- **A held note does not die** (fall within ±1 dB/s in the middle and high registers of every set; Piteå's low
  principal's -3 dB/s and the VCSL top's 3 dB/s rise are a few notes only) [10].
- **The tone does not change while held** (early and late brightness within 10% in every row) [10].
- **The loud setting is much brighter than the quiet one** (VSCO 1.7-3.3 times), and the full chorus of the
  Renaissance organ is bright at every pitch: more stops, more high ranks [10]. One principal rank on its own is
  mellow (Palo's 1.05-2.0 times the pitch), close to VSCO's quiet setting.

### Start, life and stop

- Start: a flue pipe takes some tens of milliseconds to speak, longer for big low pipes; its overtones come in at
  different times, and many pipes make a short breathy *chiff* as they start [11][12]. How quickly the wind reaches
  the pipe also shapes the start [11].
- Life: steady, with the wind's waver and the chorus's shimmer.
- Stop: when the pallet closes the pipes stop within a few hundredths of a second; what is heard after is the
  church's echo [10]. The engine stops a note with a time constant of 0.03 s (top) to 0.12 s (bottom)
  (`OrganParts.release`).

### Noises

The wind's breath in the held tone (VSCO 0.3-3%, Renaissance 0.1-4.4%), the chiff at the start [12], and the action's
clatter (not modelled). The recipe keeps the organ's wind noise (no `dehiss`): it is part of its sound.

### How it is played

Held notes and chords, legato from key to key, no accents by touch (an accent is a wider chord or a new stop). A
crescendo brings stops in: the fighter's CATHEDRAL, PULL ALL STOPS and title blast swell from part way through the
stops to the full set (Aedan's "main chorus, building up").

Every technique, as the built engine plays it (asked for as in `voice-engine-2-playing.md`): any registration of its
fourteen manual and four pedal stops (nine ready sets, from a soft stopped flute to the full organ with its reeds);
sub and octave couplers; a crescendo bringing the stops in; the swell box (a volume pedal, darker shut); the
tremulant; an accent that speaks quicker; the shortest stop. The wind sags a hair under a big chord.

### The built engine (stage 1b, O8)

Each note sounds every pipe its stops draw, added up from their overtones, in short blocks at any sample rate:

- **Pipes.** Each kind has its own overtones: principals, stopped flutes (odd overtones), chimney flutes, strings
  (bright and thin), and the reeds (trumpet, trombone, oboe). The mixture and cymbal break back an octave above
  about 2.7 kHz, as real mixtures do. Every pipe is a hair out of tune with the next (about 1.3 cents, reeds 1.6), the
  celeste 6 cents sharp so it beats; a unison's pipes start near each other's phase, so they add.
- **Speech.** A flue pipe speaks in tens of milliseconds, flicking up through its octave first, with a puff of chiff;
  a reed starts a hair sharp. The wind's breath is band-passed per pipe. A flue pipe stops in 12 ms plus four of its
  own periods, a reed in 12 ms.
- **Wind.** It wavers slowly (0.35 cents, 0.2 dB, 1.5 a second) and sags under chords of three or more.
- **Polish.** A gentle tone lift per note (a little warmth at 110 and 250 Hz, presence at 2.8 kHz, air at 9 kHz).
- **Room.** The fighter's own room (3.3 s, fading 60 dB in 1.8 s, kept light as Aedan asked) and width are added at
  the bus.

Checked by `bf-harness/tests/engine2_built.rs`: the listening riff keeps O8's octave balance (within 2 dB a band),
and repeats differ. Each technique has its own check in `pipes.rs`.

### Where the literature and the measurements disagree

- **The start.** The literature gives a pipe's speech as tens of milliseconds [11][12]. The recordings take longer
  to reach 90% of their full level, and the longer the bigger the room and the farther the microphones: VCSL's small
  Renaissance organ 45-130 ms, Palo's two church organs 125-445 ms, VSCO's 0.3-0.9 s. What builds up after the pipe
  has spoken is the room. The engine takes the quick end of the spread: it lifts the VSCO recipe to full level within
  0.06 s (0.12 s two octaves under C4, `OrganParts.speak`) and adds a light room of its own, so the fights' short
  stabs are not late and weak; this also follows Aedan's "the organ probably shouldn't have so much of its own
  echo".
- **The yardstick** compares the organ's held tone (power over 0.3, 1 and 2.5 s) rather than single moments: the
  chorus's ranks beat against each other by 20 dB and more at any moment, as the shimmer the literature describes
  [10].

### Sources

10. N. H. Fletcher and T. D. Rossing, *The Physics of Musical Instruments* (2nd ed., Springer 1998), chapters 16 (flue
    organ pipes) and 17 (the pipe organ).
11. M. Castellengo, "Acoustical analysis of initial transients in flute-like instruments" (Acta Acustica 85, 1999),
    and her 2004 ISMA paper on the pressure rise time in organ pipes,
    http://www.lam.jussieu.fr/Membres/Castellengo/publications/
12. Organ pipe chiff analysis, University of Bremen (2007), https://www.ant.uni-bremen.de
13. US patent 5,508,472, wind supply effects (pitch and level of organ tones with the wind), https://image-ppubs.uspto.gov

---

## The plucked strings (fighters ACOUSTIC, ELECTRIC, BASS GUITAR, UKULELE, HARP)

One engine for the family (`bf-sound/src/voice/engine2/plucked.rs`), built from how a plucked string works and tuned
by ear in two listening rounds (sketch `pl.py`, `/mnt/project-files/ballfight-studio/voice-engine-2/pluck1/` and
`pluck2/`). Aedan's picks (2026-11-27): A6, E2, B3, U6, H3. Round 1 found A1 and U1 "too dull"; round 2 brightened
them (newer strings, the body heard a little closer, a light polish).

### Working parts

- **The string.** A stiff string's overtones (overtone *n* at *n* × pitch × sqrt(1 + *B* n²)), each ringing two ways:
  across the top, where the bridge moves most readily, so the body drains it sooner; and along it, a hair sharp
  (0.2 to 0.6 per thousand), a quieter share (a quarter to a half of 0.35), ringing longer. The two ways together give
  a plucked note's quick first fall and slower ring.
- **The pluck.** The string pulled aside at a point and let go: the point sets which overtones ring (one at the middle
  leaves out every second), the width of the finger, nail or pick sets how far up they reach, and a harder pluck
  leaves the finger sooner. A pick's quick release also lifts the top and clicks. A fretted note is stopped shorter,
  so the pluck point and the finger are a larger part of what sounds (higher up the neck: rounder); a harp's strings
  shorten with pitch.
- **Losses.** The air and the string's own damping (the high overtones far sooner: steel new and bright, nylon and
  gut softer), and the body's drain where the body is most open. When a note is let go, the fretting finger lifts
  over 15 to 50 ms and damps the string (a harp's barely: harpists let notes ring).
- **The body** (`body.rs`) for the acoustic, the ukulele and the harp: a few strong low resonances (the air in the
  box, the top's first ways of bending), many small ones above, and the force going straight out; then the average
  response fitted to a target over thirds of an octave, keeping each body's own peaks and dips.
- **The pickups and the amp** (`amp.rs`) for the electric and the bass: the pickups hear the string where they sit
  (by the bridge: thin and bright), their coil adds a soft resonant top, and the amp's gain stages round off the peaks
  (each a valve's slightly lopsided clip), then a tone stack, the power stage and the speaker cabinet. The amp plays
  on the fighter's whole part, so a chord's notes beat into each other and distort as one.

### The picks

| Code | Fighter | The string | Played | Through |
|---|---|---|---|---|
| A6 | ACOUSTIC | new steel strings (rings 8 s at the low E) | fingers at 0.16 of the string | a dreadnought's box, heard close; a polish: a little less boom and box, more presence and air |
| E2 | ELECTRIC | steel, long sustain (12 s) | a pick at 0.12, bridge pickup | a high-gain amp: tight lows, a scooped middle, a 4x12 cabinet |
| B3 | BASS GUITAR | roundwound bass strings (16 s) | a pick at 0.14, one pickup at 0.21 | a bass amp pushed for a little grit |
| U6 | UKULELE | new fluorocarbon (4 s at middle C) | fingers at 0.22, re-entrant G C E A | a soprano's small box, heard close; a light polish |
| H3 | HARP | gut (9 s at E3, shorter up high) | fingers at a third of each string | a concert pedal harp's long soundboard and deep box, a soft top |

### How it is played

Every technique, as the engine plays it (asked for as in `voice-engine-2-playing.md`): strength and accent; let ring
or staccato; fingers, pick, nails or thumb; the pluck point (by the bridge to over the neck); which string; slap and
pop (the bass); tapping; hammer-ons and pull-offs; slides; bends, scoops and falls; vibrato; harmonics; pinch
harmonics (the electric); palm mute (a harp's etouffe); dead notes; the shortest note. Strums, rolled chords, tremolo
picking, trills, glissandos and bisbigliando are the composition system's, made of single notes.

### The built engine (stage 2)

- Notes run in blocks of 32 samples at any sample rate: each overtone a turning phasor, its pitch and loss set once a
  block (a bend, a slide, a vibrato, the release land smoothly), dropped once it is 140 dB down.
- The body is the middle of the sketch's two microphones' bodies, fitted (the fighter's width spreads it again); its
  level is the same at any sample rate.
- The amp's drive is set from the part's own loudness against the level the listening riffs drove it at, so it
  distorts the same however loud the part is mixed, and comes out as loud as it went in.
- Each fighter's room is the sketch's: the guitars', the bass's and the ukulele's small (2.4 s), the harp's light
  (3.3 s); the electric and the bass sit in the middle (their amps are one speaker).

Checked against the sketch: single notes within 0.6 dB in every octave (correlation 0.99 or more), the amp exactly,
each fighter's riff of the listening rounds within 2 dB in every octave (`bf-harness/tests/engine2_built.rs`). Each
technique has its own check in `plucked.rs`, the bodies in `body.rs`, the amps in `amp.rs`.

### Licences

Nothing recorded ships. The harp and bass recordings looked at while sketching (VSCO 2 CE harp, Karoryfer
growlybass, both CC0) were yardsticks only.

---

## The bowed strings (fighters VIOLIN, VIOLA, CELLO, CONTRABASS, OCTOBASS)

One engine for the family (`bf-sound/src/voice/engine2/bowed.rs`), built from how a bowed string works and tuned by
ear in one listening round and five rounds of fixes (sketch `bw.rs` with `bowed.py`,
`/mnt/project-files/ballfight-studio/voice-engine-2/bow1/`). Aedan's picks (2026-11-27): Vn3, Va3, Vc1, Cb1, Oc2;
the sketch approved at 06:49Z after fix 5. The fixes, all carried into the engine:

1. The free ring: a note rings on after the bow leaves, until the finger lifts (a stopped string) or it dies away (an
   open one).
2. (A wobbling bowing point sounded "broken": undone.)
3. The "synth layer following the notes": the twist's own resonances sat on whole overtones of every note, so the
   same overtones dropped out of every note. Each instrument's twist speed now puts them between the overtones (the
   pattern under 2 dB, as a real violin's 1.2 dB).
4. The squeaks in short and accented notes, three causes measured from the sound: a martelé's weight left on the
   string at rest pinned it like a fret (a jump of 200 cents), now let off with the speed; twist speeds that bowed
   the upper notes 40 cents flat for the ear to scoop up, now within 5 cents; and accents that took 80 ms to settle,
   now speed and weight together, a strong accent quicker (25 to 35 ms).
5. The squeak left in the violin's spiccato run and the viola's first accents: an open string is bowed 15% heavier
   (no finger damps it, so it slipped twice a period), the octobass excepted (it creaks); the viola's accents lighter
   and shorter.

### Working parts

- **The string.** Two delay lines meeting at the bow, one to the bridge and one to the stopping finger or the nut;
  each end a reflection that loses a little (a gain and a gentle low-pass, set so the string rings its time at the
  fundamental and at 4 kHz). A finger stops a string with more loss than the nut does.
- **The bow.** It holds the string by friction: while the string moves with the bow it sticks; once the force that
  would take passes what the rosin can hold, it slips, the friction falling as it slips faster (hyperbolic friction),
  until it can stick again. That stick and slip, once a period, is the Helmholtz motion: a corner running round the
  string, a sawtooth push on the bridge. The bow's speed, its weight and where it sits (0.07 to 0.12 of the string
  from the bridge) set the tone: nearer the bridge and heavier is brighter and grittier, further out sweeter.
- **The twist.** The bow turns the string's surface, so it twists; those waves run 6 to 9 times quicker and die fast,
  and they soak up the ripples that would make the bow slip twice a period.
- **The player.** The ear hears the time between slips and moves the finger a hair to bring the note to pitch; the
  rosin makes the force jitter; the vibrato rocks the finger, coming in after the start; the bow's speed and weight
  wander a little.
- **The body** (`body.rs`): each instrument's air and wood resonances and its bridge hill, the strong ones measured
  from free recordings, fitted over thirds of an octave; the plucks lose energy to it where it moves most readily.

### The picks

| Code | Fighter | The string | Bowed | Through |
|---|---|---|---|---|
| Vn3 | VIOLIN | rings 3 s (open), 0.5 s free after the bow | further from the bridge (0.12), a lighter bow, a wide slow vibrato (24 cents, 5 Hz) | a warm violin body: sweeter and darker |
| Va3 | VIOLA | rings 3 s, 0.6 s free | as the violin, a wide vibrato (22 cents) | a large viola, its body resonating lower: darker and fuller, the low C filled in |
| Vc1 | CELLO | rings 4 s, 0.8 s free | the usual spot (0.09), vibrato 16 cents at 5.2 Hz | a concert cello |
| Cb1 | CONTRABASS | steel, rings 6 s, 1.2 s free | the usual spot (0.10) | an orchestral bass: a full, even bowed tone and a ringing pluck |
| Oc2 | OCTOBASS | rings 8 s, 1.5 s free | nearer the bridge (0.07), a firmer bow | the octobass's body with more low-middle: more grind, which carries on small speakers |

### How it is played

Every technique, as the engine plays it (asked for as in `voice-engine-2-playing.md`): strength (bow speed and
weight together); accents; détaché (a plain bowed note); legato slurs and ties (one bow, no new start); portamento;
martelé; spiccato; tremolo; col legno battuto and tratto; sul ponticello to sul tasto (the bowing point); natural
harmonics; con sordino; pizzicato, the snap (Bartók) pizzicato and the left-hand pizzicato; vibrato, its depth, rate
and wait, or none; swells (crescendo, diminuendo) and the bow's expression over a note; choked and clipped notes; which string; the basses'
slap. A plain contrabass or octobass note under half a second is plucked, longer ones bowed, as the walking line was
written. Double stops are two notes at once (two `Play`s). Trills, runs, glissandos made of notes, sautillé and ricochet
runs are the composition system's, made of single notes.

### The built engine (stage 3)

- The string runs at a rate of its own (192 kHz for the violin and the viola, 96 kHz for the cello, the heard rate for
  the basses; as near as a whole multiple of the sample rate goes) and is brought down by a windowed-sinc decimator;
  at 44.1 kHz and 48 kHz alike every note is in tune within 5 cents.
- Plucked and struck notes (pizzicato, snap, left-hand, slap, col legno battuto) are the same string as its own modes,
  pulled aside or struck and let go.
- Each repeat of a note is bowed a hair differently (three takes in turn), as a player never bows a note twice alike.
- Once the bow has left the string for good, the bow and the twist are no longer worked out (they no longer touch the
  sound), which keeps a fight's string parts within the speed budget; the same note comes out to the last bit.
- Each fighter's room is the sketch's (3.3 s, 14 LU under for the violin, viola and cello; 2.4 s, 15 LU under for the
  contrabass; 3.3 s for the octobass); the violin, viola and cello are spread a little (0.25), the basses sit in the
  middle.

Checked against the sketch: each fighter's riff of the listening round within 2 dB in every octave
(`bf-harness/tests/engine2_built.rs`, `tests/reference/bowed_riffs.txt`). Each technique has its own check in
`bowed.rs`: in tune at two sample rates, one slip a period, the ear off still near the note, accents settling on
pitch, a martelé never above its note, no overtone pattern following the notes, harder louder and no darker, spiccato,
tremolo at 14 strokes a second without a thump, harmonics, plucks, the snap and the wood, the mute, every bowing
point heard, the free ring, joins without a click, repeats, odd asks finite, and every note ending quietly.

### Licences

Nothing recorded ships. The VSCO 2 CE string recordings (CC0) the bodies were fitted to while sketching were
yardsticks only; the bodies are their own resonances, not the recordings.

## The reeds (fighters SOPRANO SAX, ALTO SAX, TENOR SAX, BARI SAX, CLARINET, BASS CLARINET, CONTRABASS CLARINET, OBOE, BASSOON, CONTRABASSOON, BAGPIPES, ACCORDION)

One engine for the family (`bf-sound/src/voice/engine2/reed.rs`), built from how a reed works and tuned by ear in one
listening round (sketch `rd.rs` with `reeds.py`, `round1.py` and `rriffs.py`,
`/mnt/project-files/ballfight-studio/voice-engine-2/reed1/`). Aedan's picks (2026-11-27): Ss2, As2, Ts2, Bs2, Cl1,
Bc1, Cc1, Ob1, Bn1, Cf2, Bp1, Ac1. The port plays the sketch's numbers: the sketch's own lines through the port's line
kernel come out the same (correlation 1.000000 for every pick but the contrabass clarinet's 0.999993; the difference
is the maths library's last places).

### Working parts

- **The reed.** A valve the breath pushes shut: the pressure between the mouth and the mouthpiece bends the reed (a
  mass on a spring, damped by the lip), and the air squeezed through the gap is the flow (Bernoulli: the square root of
  the pressure across it, times the gap), solved exactly each sample. The reed beats shut against the lay when it
  swings far enough. A double reed (the oboe, the bassoons, the chanter) is the same valve, stiffer and narrower.
- **The bore.** A set of tuned resonances fed by the flow. A cone (the saxophones, the oboe, the bassoons, the chanter)
  has every multiple of its lowest, thinned by a comb where the cone's missing tip would be; a cylinder (the clarinets,
  the drones) only the odd ones. The resonances fall away above the open end's cutoff (the tone holes and the bell);
  the bore's own impedance carries what lies above them; the mouthpiece (or the bocal) adds one broad resonance of its
  own, let go when the note itself reaches it.
- **The register vent.** A small hole that spoils the resonances that are not multiples of the register's, so the tube
  plays an octave (a cone) or a twelfth (a cylinder) up. On a slur across registers each resonance hands its swing to
  the nearest new one, so the note carries on instead of starting again.
- **The player.** Each note is tuned before it is played (a trial run at its breath, the fingering moved until it is
  in tune; one that will not speak is tried with more or less breath, a firmer or looser lip, another throat, up to
  nine ways); the ear then holds the note on pitch in about 35 ms, letting go in bends, scoops, smears and growls. A
  tongued note starts as the tongue leaves the reed (the breath held behind it, the reed swinging a little wider for a
  few cycles); an accent is more breath and more loudness at the bell. Breath noise rides in the flow, a little air is
  heard directly, the pads knock as fingers come down.
- **The bell and the mouthpiece's colour**: a few formants and a gentle top, the player's own (the jazz saxophones'
  edge near 2.7 kHz).
- **The free reed** (the accordion): a brass tongue swinging through a slot with no bore to rule it, so its pitch is
  its own. The bellows' pressure sets how far it swings; the air is chopped into puffs each time the tongue clears the
  slot (a plate of fixed thickness, so how long it stays open changes with the swing); the reed block's cavity colours
  it. Each key sounds a bank of reeds.
- **The bagpipe**: a conical chanter on a double reed, tongued by nobody (the bag keeps the air going, so notes are
  parted by grace notes, never by the tongue), over two tenor drones and a bass drone, each a cylinder on a single
  reed, all on A.

### The picks

| Code | Fighter | The reed and bore | Played | Sounds |
|---|---|---|---|---|
| Ss2 | SOPRANO SAX | cone, a bright open jazz mouthpiece (its resonance at 1.3 kHz) | vibrato 18 cents at 5.8 Hz | bright and singing, an edge at 2.7 kHz |
| As2 | ALTO SAX | cone, the jazz mouthpiece at 850 Hz | vibrato 16 cents at 5.4 Hz | the jazz alto: open and bright, more breath |
| Ts2 | TENOR SAX | cone, the jazz mouthpiece at 650 Hz | vibrato 18 cents at 5 Hz | warm with an edge |
| Bs2 | BARI SAX | cone, the jazz mouthpiece at 450 Hz | vibrato 15 cents at 4.8 Hz | dark and buzzy, the edge on top |
| Cl1 | CLARINET | cylinder, the French Boehm clarinet | no vibrato | dark low notes (odd overtones), a clear top |
| Acl1 | ALTO CLARINET | cylinder in E flat, half as long again as the clarinet's, a curved metal neck, an upturned metal bell, a wider and softer reed (2026-12-22, built without a round: Aedan judges it by ear) | vibrato 7 cents at 4.8 Hz | veiled and warm, a little breath, between the clarinet and the bass clarinet |
| Bc1 | BASS CLARINET | cylinder, the standard bass clarinet | no vibrato | deep and woody |
| Ca1 | CONTRA-ALTO CLARINET | cylinder, the folded metal "paperclip" (Leblanc's), a fifth under the bass clarinet: a reed a little softer than the bass clarinet's, a metal bell with a small ring at 1.8 kHz (2026-12-22, built without a round: Aedan judges it by ear) | no vibrato | deep and hollow, leaner and brighter than Cc1 |
| Cc1 | CONTRABASS CLARINET | cylinder, a softer reed (0.55) and a lower bell (550 Hz) | no vibrato | deep and round |
| Ob1 | OBOE | narrow cone, the French oboe | vibrato 16 cents at 5.4 Hz | nasal and bright, strong overtones from 1 to 2 kHz |
| Hb1 | BASS OBOE | narrow cone twice the oboe's length, a crook, a closed bulb bell: tone holes cutting off at 730 Hz, a reed that takes much air at a gentle push (2026-12-22, built without a round: Aedan judges it by ear) | vibrato 17 cents at 4.7 Hz, coming in after 0.34 s | dark and round over a hollow bottom, two bands near 850 and 1930 Hz |
| Bn1 | BASSOON | wide cone with its bocal, the German (Heckel) bassoon | vibrato 15 cents at 5 Hz | warm and round, reedy |
| Cf2 | CONTRABASSOON | the same, rougher: a looser reed, a lower bell (420 Hz), a strong bocal and a formant at 1.2 kHz | vibrato 12 cents at 4.6 Hz | rough and buzzy, easiest to hear on small speakers |
| Bp1 | BAGPIPES | the Highland chanter, loud and bright, its drones on A2 and A3 | no vibrato; the high-G grace before a plain note | the Highland pipe, at A440 |
| Ac1 | ACCORDION | three free reeds to a key, 14 cents flat, true and 14 sharp (the musette) | no vibrato | the musette's wide beating shimmer |
| Bx1 | BASS SAX | cone an octave under the tenor, a big open mouthpiece at 330 Hz, heavier reed, big slow pads, the jazz edge lower (2.3 kHz) and softer (stage 6f, built without a round: Aedan picks it or B by ear) | vibrato 14 cents at 4.3 Hz | dark, buzzy and woody, under the bari |
| Sr1 | SARRUSOPHONE | wide brass cone, 4.7 m with its crook, a saxophone's big holes, a wide double reed whose blades are heard knocking (built without a round, for Aedan to judge by ear) | the jaw's vibrato, 15 cents at 5 Hz | rough, open and brassy, a rattle stroke by stroke at the bottom, a roar when pushed, rounder up high |

### How it is played

Every technique, as the engine plays it (asked for as in `voice-engine-2-playing.md`): strength (breath); accents; the
tongued start, the "k" tongue (double and triple tonguing are its notes in a row), the soft "d" tongue, the breath start
and key clicks (the pads slapped shut, no breath); slurs and ties (one breath, no new start); smears and glides; tongue
stops (choked and clipped notes); swells; vibrato, its depth, rate and wait, or none; bends, falls and doits; scoops;
growl, flutter tongue and the hummed note (sung); the saxophones' subtone; slap tongue; air tone; a forced register (the
n-th resonance); the saxophone's shake; the bagpipe's grace notes and drones; the accordion's registers (one, two,
musette, low, octave, master, and the bass side's bass and chord buttons), its bellows shake, a bend and a wobble of the
bellows. Trills, runs, repeated tonguing and multiphonics in a row are the composition system's, made of single notes.

### The built engine (stage 4)

- The reed and its bore run at twice the sample rate (96 kHz at 48 kHz) and are brought down by a windowed-sinc
  decimator (cut at 20 kHz, or under a lower rate's half); at 44.1 and 48 kHz alike every note is in tune.
- The sketch plays a whole line through one bore. The app plays a note at a time: each note is the sketch's line of
  that one note; a slurred one has the note it comes from as a short lead-in (the bore and the breath carried into the
  slur, the join faded over 12 ms), a tied one hands over to the next. A plain chanter note has its high-G grace in
  front (the sketch's piper's own); the drones are a held note of their own (`register = Bass` on the BAGPIPES), struck
  in once and held under the whole part.
- The tuning trial of each note is kept once worked out (the same pitch, breath and instrument tune the same), the
  bore's resonances turn their filters on from the lowest, a step at a time, and a line's noise (the breath, the air,
  the player's unsteadiness) is drawn ahead on a thread of its own while the line plays, the resonances' working
  numbers are kept in the bore between retunes and the decimator works four outputs at a time: the notes come out the
  same to rounding, and the same sample for sample as drawing the noise in line.
- A note asked to sound longer than it rings (a kit's note held open past its release) stops once it has rung out and
  fallen 60 dB under its loudest (the first 10 ms that quiet, faded over those 10 ms) instead of playing the breath's
  noise floor to the end.
- Each repeat of a note is a different take (the breath noise and the player's wander), three in turn.
- Each fighter's room is the sketch's light room (2.6 s, 14 LU under); the winds sit in the middle (no spread), the
  room giving the width.

The BASS SAX (Bx1, stage 6f) came after the round: built on the engine from how the bass saxophone works, next to the
bari it sits under (on the same notes its octaves over 1 kHz 4 to 6 dB darker), every technique the saxophones have,
its pads' clicks and knocks louder and slower, its harmonics (`Harmonic(2)`, `Harmonic(3)`) its altissimo.

The ALTO CLARINET (Acl1, 2026-12-22) came after the round too: the clarinet's own engine a fifth lower, so its registers
change a fifth lower (at the written break, sounding C sharp 4), with a softer reed (its cane rings at 2.1 kHz, the
clarinet's higher), a lower tone-hole lattice (1150 Hz, the clarinet's 1500) and a gentle rise round 220 Hz for the
wooden body. Darker and breathier than the clarinet, without the bass clarinet's boom, and quicker to speak than it.

The CONTRA-ALTO CLARINET (Ca1, 2026-12-22) came after the round too: built from how the instrument works, between the
bass clarinet and the contrabass clarinet it sits between in the choir. The tube is a cylinder closed by the reed, so
only its odd harmonics sound (its second is at least 6 dB under its first), and its lowest notes, under 60 Hz, are heard
by their third and fifth and by the slap of the tongue at their start, which is why its fighter's own sounds are slapped.
`reed.rs` holds it in tune from G flat 1 to E4 at both sample rates and between its two sisters in brightness.

The SARRUSOPHONE (Sr1, December 2026) is built the same way, for the 51st fighter, from how the Conn E flat contrabass
works: Gautrot's brass answer to the bassoons (Paris, 1856), made to be heard outdoors. A double reed drives it, so the
puff of each period is narrow and rich; but the cone is wide and of metal, about 4.7 m with its crook (a missing tip of
some 28 cm brings it to the 5 m of its lowest D flat 1), and its holes are a saxophone's. So its resonances are lower
and broader than a bassoon's (more is lost to the air), its cutoff higher (640 Hz against the contrabassoon's 420) and
its crook too wide to pull the note onto one overtone as the bassoons' bocals do. It fingers as one tube up to E2, the
octave key to E3, then the twelfth. The engine gained four things for it, each off for every other reed (their notes
are the same sample for sample):

- **The lip that gives** (`open`): the reed's opening grows with the breath (0.75 to 1.25 of its middle).
- **The blades' knock** (`clap`): the two blades meet each time the reed shuts, a short ring near 1.4 kHz as hard as
  they were closing and never twice alike. At the bottom, 35 to 60 times a second, each is heard on its own: the
  rattle.
- **The steepening** (`steep`): a crest travels faster than a trough, so on its way down the metal cone a loud wave
  leans over and its top octaves fill in, growing with the square of the breath: the roar.
- **The long tube's voice** (`tall`): its low notes sound nearly as loud as its high ones.

Beside its neighbours (each preset's plain held note as the engine gives it, before a fight's levels): at 0.7 over the
lowest octave its 2.4 to 4.8 kHz are about 11 dB over the bass sax's and 21 over the contrabassoon's; between its
softest and its loudest note they rise 12 to 13 dB, where the bass sax's and the contrabassoon's hardly move; its
lowest notes are at 90% of their level in under 20 ms (the contrabassoon's 300, the bass sax's 400), the pulse settling
into its place over the next quarter of a second, a hollow start as a half-holed bassoon's; nearly all of its energy is
over 150 Hz, so a phone plays it. In tune within 5 cents from D flat 1 to B flat 3 at every strength. Every technique of
the saxophones, the slap tongue and the subtone too (it is also played with a single-reed mouthpiece). Its room is 2.7
s, 14.5 LU under, from 125 Hz up. Left for Aedan's ear: how loud the rattle is (`clap`), how far the roar goes
(`steep`), and whether it should sit nearer the bassoons (a narrower cone) or the bass sax.
The BASS OBOE (Hb1, 2026-12-22) came after the round too: built from how the instrument works, an octave under the oboe
and between the English horn and the bassoon in darkness (over B2 to F5 the middle of its sound lies near 620 Hz; the
English horn's near 720 to 740, the bassoon's near 480). The tongue leaves its wide reed gently, so a note comes in
softly (within 3 dB of its held level after about 70 ms on the lowest, 35 to 60 on the others). Its bore's resonances
are broad and weaken upwards, so the register is even within about 3 dB, 4.5 at the hardest breath. Its crook's
resonance is small on purpose: a tall one (its first build had 3.5) takes a hard-blown or accented note up an octave or
a twelfth. Its vibrato is the lip's, which bends the note its full 17 cents; the oboe's, the English horn's and the
bassoons' is the breath's, heard at about a third of theirs. `reed.rs` holds it in tune from B2 to F5 at both sample
rates, unbroken by a hard accent, even, and between its two sisters in brightness.

Checked against the sketch: the sketch's own lines through the port's line kernel (correlation 1.000000, the contrabass
clarinet 0.99999; relative error under 5e-4, the contrabass clarinet 4e-3), and each fighter's riff of the listening
round, played a note at a time, within 2 dB in every octave but where the sketch's whole lines carry the bore from note
to note: the bassoon's octaves under 250 Hz 7 to 9 dB under the sketch's, the contrabassoon's 7 to 14 (its middle 2 to
3, its top 6 to 7), the tenor's 62 to 125 Hz 3.7 (`bf-harness/tests/engine2_built.rs`,
`tests/reference/reed_riffs.txt`). The engine's own checks in `reed.rs`: in tune at two sample rates, a harder breath
louder (the alto's, tenor's, bari's and bass oboe's reeds, already beating, and the bagpipe's bag no quieter) and no
darker, every technique and stop finite, heard and its own, joins without a click or a gap, repeats, odd asks finite,
every note ending quietly, the bagpipe's grace and drones, the accordion's banks, and the line kernel.

### Licences

Nothing recorded ships. The sketch was built from how the instruments work; recordings were yardsticks only.

## The brass and flutes (fighters TRUMPET, CORNET, FLUGELHORN, HORN, MELLOPHONE, TROMBONE, EUPHONIUM, TUBA, SOUSAPHONE, FLUTE, PICCOLO)

Two engines for the family, built from how the instruments work and tuned by ear in one listening round with five
fixes (sketch `br.rs` with `winds.py`, `/mnt/project-files/ballfight-studio/voice-engine-2/brass1/`): the brass
engine (`bf-sound/src/voice/engine2/brass.rs`, the players' ears made offline in `brass_tune.rs`) and the flute engine
(`flute.rs`). Aedan's picks (2026-11-27 18:44Z): Tp1, Co1, Fh1, Hn1, Me1, Tb1, Eu1, Tu1, Su1, Fl1, Pc1, version 1 of
each. The round's fixes, all carried into the engines: the standard fingerings (fewest valves, no crowded high natural
notes); slurred notes tuned as they are played, from the note they slur from, the lips set afresh where they land
between natural notes; the flute's ear reading pitch from the spectrum; the stop easing the horn's ringing onto the
note; the euphonium leaning on a quick settle. Tu1 and Su1 were heard before the round's last change (short low notes
tuned over the part heard): they play as heard.

### Working parts

- **The lips** (brass). A mass on a spring, striking inward: the breath pushes them shut, the flow through the gap
  between them pulls them apart, and they buzz at the horn's resonance they lock onto. Their tension picks the natural
  note; tongued starts kick them open, a back-tongued ("k") start is softer, a soft ("d") start slower, a breath start
  has no tongue.
- **The horn** (brass). Its input as a set of resonances, one per natural note, strongest round the mouthpiece's
  ring and gone above the bell's cutoff, with the tube's own resistance over them; the valves or the slide scale every
  resonance down together. The flow is worked out against them every sample, at 4 times the sample rate (twice for
  the tuba and the sousaphone), brought down with a windowed-sinc decimator.
- **The blare** (brass). The wave going out steepens over the bore's cylindrical length, more the louder it is: the
  brassy edge of a loud note. Then the wall's loss, the bell's two high-passes and its soft top.
- **The player** (brass). Each note's lip tension and the horn's trim come from trial runs of the note (the ear): the
  tension that sounds the right natural note cleanly with the least lipping and a quick start, then the horn trimmed
  until it is in tune; another fingering where the usual gives no clean note. The trial runs for every plain note of
  every pick over its fighter's register and an octave round it, at every strength in the round's steps of 0.05 (0
  to 1.2), are made once offline into `brass_tune.rs`, so a fight never runs them; a note the table lacks (off its
  semitones, at another sample rate, forced onto a natural note or fingering) is tried at run time and kept. A
  slurred note is tried as played, from its lead-in. A note over the player's reliable top, or one no lip tension
  sounds cleanly, is taken down the octave.
- **After the horn** (brass). A pulse limiter (each pulse held to 2.2 times the typical wave peak around it), the
  mutes and the horn player's hand as filters with the round's levels against the open horn, a soft limiter.
- **The flute.** An air jet crossing the embouchure hole: delayed by its travel, split by the edge through a soft
  curve, driving the tube's resonances; breath noise in the loop; a slow embouchure control holding the jet steady.
  Its ear is three trial passes a note, made offline into `brass_tune.rs` too at every strength step (a strength
  between two steps takes the trim between theirs, within a quarter of a cent of the ear's own); a swell, a harmonic,
  a whistle tone or another rate is tried as asked and kept. The same passes give the embouchure each note settles
  on, and the player sets it before the note: the tongue lets the air go at once (the jet up to speed in 12 ms) and
  the embouchure waits for the note to sound (80 ms at most) before it pushes, so a note from rest starts on its
  breath and the tone grows out of it in 20 to 75 ms over the fighters' registers (the sketch's control, starting
  relaxed, wound the jet's gain up while the tube was still quiet: every start overdriven, a bright clean blip).
- **The keys** (the ophicleide, Op1). Its note is set by big side holes under keys, not valves: the whole tube (every
  key shut) sounds the harmonics of C2, and each key opened raises the note a semitone from there (a hole part-way up
  the tube), so the player opens as few keys as will do, as a valve player presses as few valves; the bell key shut
  gives the B under each. A note that comes out through an open key is a little brighter over 900 Hz than one through
  the whole tube and the bell (+1.8 to +3.4 dB, each hole its own size and place: uneven from key to key; the bell key
  shut -1 dB). A key click is the pads slapped shut with no breath: the puff they push (about 2 mL in 1.5 ms) rings
  the tube at the note fingered, 18 to 36 dB under the note played. A half-opened key is its half valve.
- **Which mutes** (stage 6f). A mute the instrument does not take plays the open horn: the ophicleide takes none, the
  baritone horn every one but the stopping mute and the hand (its bell is upright, out of the hand's reach), the
  cimbasso the same (its bell is out in front of the player).
- **Speed.** The breath's random draws are made ahead on a second thread in the generator's own order (the tongue's
  puffs after the last tongued start not worked at all), the resonances are set again only when the tuning moves, the
  bell's filters run in one pass and the decimator and the pulse limiter's windows work four outputs at once: the
  same samples, about twice as fast.

### The picks

| Code | Fighter | The instrument | Heard as |
|---|---|---|---|
| Tp1 | TRUMPET | orchestra C trumpet | clear and ringing, little vibrato |
| Co1 | CORNET | brass band cornet | mellow and sweet, a gentle vibrato |
| Fh1 | FLUGELHORN | flugelhorn | soft, dark and velvety |
| Hn1 | HORN | double horn, the hand in the bell | warm and noble |
| Me1 | MELLOPHONE | marching mellophone | bright and loud, like a big trumpet |
| Tb1 | TROMBONE | orchestra tenor trombone with the F valve | full, then a brassy roar |
| Eu1 | EUPHONIUM | euphonium | warm, rich and singing |
| Tu1 | TUBA | orchestra tuba in C | deep, solid and round |
| Su1 | SOUSAPHONE | brass sousaphone | big, punchy and buzzy |
| Fl1 | FLUTE | silver flute | clear and sweet, a little breath |
| Pc1 | PICCOLO | silver piccolo | bright and sparkling |
| Bf1 | BASS FLUTE | silver bass flute in C, its head bent back beside the body (Dec 22) | dark, soft and husky, the breath as loud as the tone |
| Op1 | OPHICLEIDE | bass ophicleide in C: a keyed bugle, a wide cone on a deep cup, big holes under keys (stage 6f) | veiled, a little rough and vocal, uneven from key to key |
| Bh1 | BARITONE HORN | British three-valve baritone in B flat: narrower, mostly cylindrical bore, a smaller bell (stage 6f) | brighter and lighter than the euphonium, short of the trombone |
| Ci1 | CIMBASSO | modern cimbasso in F, a contrabass trombone on five valves: a long wide cylinder, a trombone's bell facing the listener, a tuba-size mouthpiece (built without a round) | dark but focused, brassy early, a metal edge on the loud low notes; between the tuba and the trombone |
| Bn1 | BASS TROMBONE | B flat bass trombone, two valves beside the slide: the tenor's length of tube, a 14.3 mm bore, the biggest bell and mouthpiece (2026-12-22, built without a listening round) | darker, broader and slower to speak than the trombone; a rattling blare when pushed |

### How it is played

Every technique, as the engines play it (asked for as in `voice-engine-2-playing.md`): strength (the breath);
accents and sforzandos; tongued, back-tongued (double and triple tonguing are the notes in a row), soft-tongued and
breath starts; slurs and lip slurs, smears and the trombone's glide; scoops, falls, doits and bends; crescendos,
diminuendos and a breath swell over the note; vibrato, its depth, rate and wait, or none; the tongue stop and the
shortest note; on the brass the lip shake, flutter tongue, growl, half valve, a natural note asked for, the fingering
(valves or slide, the double horn's other side), the straight, cup, harmon (stem in and out), plunger (its wah over
the note), practice and stopping mutes, the hand-stopped horn; on the flutes the breathy start, flutter tongue,
harmonics, whistle tone, jet whistle, key clicks, singing while playing and air alone. Trills, runs, rips up the
natural notes and repeated tonguing are the composition system's, made of single notes.

### The built engines (stage 5)

- One note at a time, at any sample rate: a note is the sketch's line of that one note; a slurred note plays the note
  it slurs from for 0.2 s as its lead-in, and a back-tongued note its tongued note, then comes in over 12 ms as the
  note before goes out.
- The kits' own notes go through the engines under Composed: the euphonium's, the sousaphone's and the piccolo's own
  notes, the tuba's long notes (held by the engine, no sustain under them) and its pedal under the oom, the flute's
  shriek and its flutter tonguing, the horn's STOPPED HORN, the cornet's plunger wahs.
- Each fighter's room is the sketch's light room (2.6 s, 14 LU under), the dry in the middle.
- OPHICLEIDE and BARITONE HORN (Op1, Bh1, stage 6f) came after the round, built on the engine from how they work
  next to the euphonium, the trombone and the tuba: the ophicleide's first resonance true to its cone's harmonic
  series (r1 1.0; at the tuba's 0.9 its keyed fundamental notes jumped to the second), the baritone's horn between the
  euphonium's and the trombone's (on the same notes its 6th to 12th harmonics stand over the euphonium's, under the
  trombone's). Their ears made offline into `brass_tune.rs` as the others' (Op1 23-72, Bh1 28-74; the baritone's
  reliable top 72); their mutes' levels, full scale and level out measured against Eu1's (no round). Their kits' own
  notes go through the engine under Composed: the ophicleide's barks, tongued notes, bends, flutter and key claps,
  the baritone's articulated chords, rip, growl, run and fall.
- CIMBASSO (Ci1, 2026-12-22) was built the same way, next to the trombone, the bass trumpet and the tuba (`Cb1` is the
  contrabass's): the trombone's horn on the open F, 2.6 m of it cylindrical, so the blare comes early; the lips of a
  tuba's mouthpiece. Its five valves together reach down to F1 (`valves` 12), so the lowest notes are level with those
  over them, and the open horn's pedal F1, about 6 dB louder, is there when asked for (`Harmonic(1)`): the note under
  its BRAAAM (`fighters/cimbasso/braaam.rs`: three players, the low note on the pedal, through a horn driven past its
  soft limiter). On the same notes the mean of its spectrum lies between the trombone's and the tuba's at every
  strength (at F2 and strength 0.7: 1050 Hz, the trombone 1460, the tuba 580). Its ear 17-77, its reliable top 67; its
  mutes sit as far under the open horn as the trombone's.
- BASS TROMBONE (Bn1, 2026-12-22) is built the same way next to the trombone: the same tube, a wider bore (its
  impedance and the bell's cutoff lower), a deeper, bigger cup (its ring at 360 Hz against 420), heavier and wider lips,
  and a longer cylinder with more breath behind it, for the blare. Measured on nine notes both trombones have, F 2 to D 4,
  soft, middling, loud and flat out: its energy centres on 382, 391, 462 and 540 Hz (Tb1 490, 506, 578, 678; Bt1 508,
  520, 614, 752; Eu1 482 to 565; Tu1 254 to 266); its fundamental stands 4 dB higher in the note than Tb1's; it takes 18
  to 22 ms to reach its level (Tb1 13 to 16). From soft to flat out the part over 1.5 kHz grows as Tb1's does, 12 dB
  against 11, from a darker start. With both
  valves every note is there from the pedals up, in tune within 3 cents from G 1 to F 4; its reliable top is 70. Its ear
  is in `brass_tune.rs` (Bn1 22-77); its mutes stand as far under the open horn as Tb1's.

Checked against the sketch: the engines play the round's riffs as one line to the sketch's numbers (correlation
1.000000, every pick); note by note, as a fight plays them, every pick's riff within 4 cents and 1 dB of the round's
on nearly every note (`bf-harness/tests/engine2_built.rs`, `tests/reference/wind_riffs.txt`, each riff's octave
bands within 2 dB). Each engine has its own checks in `brass.rs` and `flute.rs`: in tune across the range and at
44.1 kHz, notes the table lacks tried and in tune, louder brighter, every technique finite and changing the note,
mutes quieter and shaped, the hand darker, joins without a click, repeats, untried notes and the top of every range.

### Licences

Nothing recorded ships. Literature numbers (input impedances, lip and jet models) set the parts; no recording was
fitted.

## The marimba (fighter MARIMBA)

One engine for the struck bodies (`bf-sound/src/voice/engine2/struck.rs`), built from how a struck bar works and tuned
by ear in the bars and drums round (sketch `bd.rs` with `bars.py`, `round1.py` and `briffs.py`,
`/mnt/project-files/ballfight-studio/voice-engine-2/bars1/`; round 2's `bd2.rs` plays the same with its fixes off).
Aedan's pick (2026-11-27, kept in round 2): Ma1; then, after he heard it in the app as "kind of synthy and
compressed" (2026-12-02), the marimba round 2 (`voice-engine-2/marimba2/`, findings in `marimba2-notes/findings.md`)
and his pick there, Mc (2026-12-02 04:42Z), in the app since stage 6e. The drums of that round (the bass drum, the
snare drum, the kit, the timpani) are not in the app: Aedan kept today's drums (2026-12-01), and stage 6d built
every technique on their own sound (`bf-sound/src/voice/engine2/synth_drums.rs`; what each takes is in
`voice-engine-2-playing.md`, "The strikers' ways").

### Working parts

- **The body.** A set of its own ways of vibrating (modes), each a damped resonator stepped exactly (zero-order hold)
  sample by sample: its pitch, how long it rings, how much it moves where it is struck and how well it sends sound
  out. A tuned bar has four bending ways (1 : 4 : 10 : about 18 of its note, the bar's arch tuning the first three)
  and two twisting ways.
- **The mallet.** A mass on a soft nonlinear spring (Hunt and Crossley): it hits at a speed, presses in while the
  body moves under it, and leaves (worked out eight times a sample while it touches). How soft it is and how hard it
  is played set how long it touches, so which modes it reaches: louder is brighter. Where it lands sets which modes
  ring: a bar's middle leaves out its second way, its node the first.
- **The marimba's tube.** A quarter-wave tube under each bar, tuned to it, driven by the bar and taking its energy:
  the bloom just after the stroke, and the low bars' long ring.
- **The knock (Mc).** The strike's wood: the bar's dense high modes and the mallet's contact, as noise in a band about
  six times the note (1.5 to 5 kHz) with a soft top, following the contact's force and a few ms past it; strongest
  on the low bars (as a real marimba's strike measures), none from about E4 up.

### The pick

| Code | Fighter | The body | Struck with | Room |
|---|---|---|---|---|
| Mc | MARIMBA | concert rosewood bars with their tubes, a bar at 262 Hz ringing 4.4 s, longer down the keyboard (to 7 s), the tube draining the fundamental less; a high bar's overtones rolled off above C5, a low bar's third lifted below C4, the higher modes dying faster; the knock (x1.5) | medium yarn, graduated as marimbists choose them (softer on the low bars, harder up high); each stroke its own spot, strength (8%) and hand | light (2.6 s), low bars a little left, high ones right (as Ma1: not round 2's spread) |

Ma1 (the bars and drums round) was the same bar ringing 1.3 s at 262 Hz (to 5 s), its tube draining it at 0.75, no
knock and no roll-off, its repeats three draws in turn. Round 2 measured what made it "synthy and compressed": the
part's tone stage (made for notes peaking about 1) took 5 to 8 dB off every strike of the peakier built bar, and the
bar rang about four times shorter than a real one, with its high bars' overtone 40 dB too strong and no knock on the
low bars. Mc unsqueezes the strike (the part's notes go into its tone stage at 0.35 of their level and are scaled
back up after, `marimba/sound.rs` `HEAD`), rings as a real bar does, knocks, and plays every stroke its own way.

### How it is played

Every technique, as the engine plays it (asked for as in `voice-engine-2-playing.md`): strength and accents (the
mallet's speed); where it is struck (the bar's middle to its end); the mallet (yarns, rubber, timpani mallets,
sticks, brushes, kick beaters, a lambswool or hard felt bass drum mallet, the hand); rolls (two mallets alternating, a
hair uneven, swelling as asked); dead strokes (the mallet pressed into the bar); muffled, choked and clipped notes;
the shaft click (the mallet's rattan shaft on the bar's edge) and the bowed bar (a bass bow on the bar's end: a pure
held tone). Four-mallet chords are notes at once (`together`); glissandos across the bars are the composition
system's, made of single notes.

The fighter's own part under Composed: every marimba stroke is the built bar, ringing as long as it rings; TREMOLO is
the bar's own roll on the line's note and on its fifth; DEAD STROKE's pin a dead stroke; a long solo note is struck and
rolled.

### The built engine (stage 6a, Mc since stage 6e)

- One note at a time, at any sample rate: the bar's modes are stepped at the sample rate asked.
- Mono out: the sketch's left and right over two; its placing of each bar left or right by pitch is the voice's own
  lean (tilt 0.3, width 0.2).
- Since Mc (stage 6e) a bar is the same bar every time (its tuning a few cents off, drawn from its note), and every
  stroke is its own: the note cache gives a struck bar's repeats their own numbers (`Parts::turns`, not three in
  turn), and each stroke's strength, spot, hand and knock are drawn from its number, its note and its strength. No
  stroke is an exact copy of another (Ma1's one in five was).
- Not in the round (stage 6e rulings): the bowed bar is pressed at least as hard as a bar ringing 1 s needs (at the
  long-ringing bar's own threshold it took about 2 s to speak); the low bars' lift stops growing under 60 Hz (below
  the marimba's lowest bar).
- Speed and memory (stage 6e): Mc's notes ring three times as long and are all rendered (no three takes in turn), so
  the knock is let go once it has fallen 800 dB under its strongest with no stroke to come (`KNOCK_GONE`: it adds
  nothing a sample can hold from there; the noise behind it cost most of a ringing sample), a freely ringing bar's
  modes are stepped and heard in one pass, the loop's fixed numbers are worked out once, and a note asked shorter
  than it rings (TARGET DUMMY's knock keeps 0.3 s) is worked out only as far as the cut and its longest end fade can
  reach. The note cache does not keep a struck bar's strokes (each is asked for once), so a fight no longer holds
  every stroke in memory. The round 1 riff renders in about 0.7 s instead of 1.5 s and comes out the same to the
  bit, as do the marimba's fights.

Checked against the round: the dark tango Marimba v Cello fight renders byte for byte as the round's scratch build
with Mc's switches (mix and every stem), and the round 1 riff (`tests/reference/struck_riffs.txt`, code Ma1) sample
for sample; `engine2_built.rs` holds the riff to those octave bands within 2 dB. Its own checks in `struck.rs`: in
tune, the bar's middle and node, Mc's ring, roll-off, lifted third and knock, every stroke its own on the same bar,
accents, a four-mallet chord, 44.1 kHz, rolls holding and swelling, dead strokes, chokes and clips stopping the note,
the bowed bar's fundamental, every technique and mallet heard, odd asks finite (any repeat number), a note no longer
than its length says and a note cut short the whole note cut, repeats.

### Licences

Nothing recorded ships. The bars are built from the literature's numbers (Rossing; Fletcher and Rossing; Bork;
Chaigne and Doutaut).

## The bass flute (fighter BASS FLUTE)

The flute engine an octave down, built for the BASS FLUTE (2026-12-22) from how the instrument works, without a
listening round (for Aedan to judge by ear, as the stage 6f winds were). No recording set: nothing in it was measured
from a player.

### Working parts

- **The tube** is about 1.46 m long, twice the concert flute's, and wider, bent back in a U at the head so that the
  hands reach the keys. It sounds C3 upward, and its big holes leak the high resonances early (they give out over
  1.3 kHz, the concert flute's over 2.2 kHz), so few overtones are left: dark and velvety.
- **The jet** has twice as far to swing in a cycle and a wide mouth hole to cross: it is slow to speak (45 ms to come
  up, the concert flute's 25), and a hard start overblows easily.
- **The lowest notes hardly leave the tube.** The holes and the mouth hole are small against a wave of 2.6 m, so the
  bottom fifth is heard by its second and third harmonics, with the fundamental under them.
- **The breath** is as loud as the tone near the player and pulses with it (each cycle cuts the jet): the husk.
- **The keys** are large pads on a wide tube: they thump and ring it, louder against its soft tone than on any other
  flute.

### How it is played

Every technique of the flutes (`voice-engine-2-playing.md`, "The brass and flutes' techniques"), and the one that is
at its best on a low flute, the **tongue ram** (`Slap`): the tongue shut into the mouth hole stops the tube, which
answers with a dark thump a seventh under the fingered note, odd harmonics only. Flutter tonguing is slow and deep
(22 a second), the whistle tones sit on the high harmonics, the jet whistle rushes through a big tube, and the player
can sing along with the note.

### The built engine (Bf1)

`FluteParts::BF1` in `engine2/flute.rs`; its ear's table in `brass_tune.rs` runs from C3 to G6 at every strength
step, made by the same trial passes as the other two flutes'. In the flute engine the ram, the husk, the pad's tick
and the jet whistle's rush are new fields that Fl1 and Pc1 leave at what they were. Checked: in tune
within 3 cents over its register at both rates, brighter when blown harder, its notes starting on the breath and
joining without a click, the ram's odd harmonics, the voice beside a sung note.

Left for a listening round: how loud the breath should be beside the tone, the depth of the flutter, and whether the
rams want more of the room.
## The vibraphone (fighter VIBRAPHONE)

The 60th fighter's instrument, a three-octave concert vibraphone (F3 to F6), built on December 22, 2026 from how it
works, without a listening round (for Aedan to judge by ear, as the voice was). It is the struck-body engine's second
bar instrument (`bf-sound/src/voice/engine2/struck.rs`, `BarParts::VB1`): the marimba's bar, mallet, tube and bow with
other numbers, and what only a vibraphone has (`VibesParts`): the motor, the pedal, the dragged bend, the harmonic.
The marimba has none of these and is the same to the bit as before.

### Working parts

- **The bar.** Aluminium, its underside arched so that its first three ways of bending stand at 1 : 4 : 10 of the
  note. Metal loses very little inside itself, so a bar hung at its still points rings for many seconds. Two papers
  give numbers: a suspended aluminium bar at 168.7 Hz lost 0.0426% a cycle [2] (about 15 s to 60 dB down, worked out
  from it), and a vibraphone's C4 and E4 fell as far in about 6 and 8 s (worked out from the decay rates in [1]). [1]
  also puts the second way at 4 times the note, more than 10 dB under it on a single stroke.
- **The mallet.** Cord or yarn wound on a rubber core: a soft, round start with no wood in it, so no knock.
- **The tube.** A quarter-wave tube closed at the bottom under every bar, tuned to the note. It takes the bar's energy
  and gives it to the air.
- **The motor.** A disc on a shaft through the mouth of every tube; one motor turns them all. As the discs shut the
  tubes and open them the note comes and goes in waves. It is a wave of loudness and colour, not of pitch: only the
  fundamental goes through the tube, so the overtones ring on straight over it.
- **The pedal.** A long felt bar presses on the ends of all the bars; the pedal lifts it off. Up, a note stops as it
  is let go, down, everything rings.
- **The hands.** Four mallets, two in each hand. A mallet head laid on a ringing bar stops it; one pressed into the
  bar as it strikes is a dead stroke; a hard one pressed at the bar's still point and dragged towards its middle makes
  the bar sink up to a half step (it can only sink: an upward bend is a bent bar let back up). A bass bow drawn across
  the bar's end makes it sing. A finger on the bar's middle leaves only the way that stands still there: the harmonic,
  two octaves up.

### How it is played

Every technique, as the engine plays it (asked for as in `voice-engine-2-playing.md`, "The vibraphone's techniques"):
strength and accents, soft, medium and hard mallets, where the bar is struck, the motor at any speed and depth or
standing still, the pedal down, up, half way and lifted at a moment, dead strokes, a mallet or a hand stopping the
bar, the bend, the scoop, rolls, flams, drags, the bow, the harmonic, the shaft's click. Chords are notes at once, all
on one motor.

The fighter's own part under Composed (`composer2/idiom/struck.rs`): cool at first, the motor slow (3.6 waves a
second), the long notes and the chords under the other's tune ringing, soft mallets every other phrase; then rolled
chords, a phrase's last note sinking a half step and the motor at its own speed; by the K.O. hard mallets, octaves,
dead strokes for the short notes and a quicker motor (6). A heavy hit is four hard mallets at once. Its moves play the
bars by themselves (`fighters/vibraphone/bars.rs`).

### The built engine (Vb1)

- **The ring** (to 60 dB under its start, the motor off, the pedal down): 12.2 s at F3, 9.4 at C4, 6.7 at A4, 6.0 at
  C5, 3.8 at C6, 3.2 at F6. The second way rings about a quarter as long (3.1 to 0.8 s), the third a tenth. Every bar
  is within 1.3 cents. A note is worked out for at most 12 s.
- **The tone** at a medium stroke, 30 ms in: the second way 9 dB under the note at F3, 12 at C4, 17 at C5, 34 at C6;
  the third 28 dB under at F3 and 37 at C4, none to speak of from A4 up. Soft mallets take 5 (F3) to 23 dB (C6) off
  the second way, hard ones add 1 to 8. The start takes 12 ms at F3 and 2 to 3 ms on the top bars.
- **The level** over the first 0.3 s stays within 1.4 dB from F3 to F6.
- **The motor** by itself: 4.6 waves a second, 3.5 dB deep at the bottom to 4.6 at the top. Asked for 25 cents, the
  discs shut the tubes at every wave: 7.6 to 9.8 dB. The overtones move under 0.1 dB, and the pitch is pulled by at
  most 1.5 cents. Every stroke starts just before the tubes are full open, so that the strike itself is full; a
  chord's notes wave together.
- **The pedal's felt** takes the note 40 dB down in 0.18 s at F3, 0.12 at C5, 0.09 at F6; a mallet laid on the bar
  takes 0.12 to 0.06 s. A half pedal lies between the felt and the free bar.
- **The bend** follows the asked curve down to exactly a half step and stops there, however far it is asked. The
  dragging mallet takes the overtones away within a tenth to a quarter of a second, and the note fades faster under it
  (at C4 some 5 dB lower than the free bar 0.6 s after the drag begins, 10 dB after 1.5 s).
- **The bow** is heard (20 dB under its full tone) after 0.18 to 0.37 s and within 6 dB of it after 0.3 to 0.48 s. It
  sings nearly the note alone, a few cents flat on the lowest bars (6 at F3, 3 at C4), as a pressed bow does, and
  rings on when the bow leaves the bar.
- **A roll** keeps within about 2 dB either way: a mallet that lands on the ringing bar hushes it a little first.
  (Without that, each stroke met the ringing bar at a chance point of its swing, and a roll came and went by 15 dB.)
- Left aside, as on the marimba: `slur_from`, `tie`, `sostenuto`, `soft`, `expression`.

Its checks in `struck.rs`: in tune, the ring against the marimba's, the levels across the range, the motor's rate and
depth, its overtone and its pitch, one motor under every bar, the pedal down, up, lifted and half way, every way of
stopping the bar, the bend's reach and its darkening, the bow's start, swell and ring, the harmonic, even rolls,
mallets and spots, no click and nothing folded over at any stop, bend, wave or cut (over 15 kHz the sound stays more
than 85 dB under its peak from 0.2 s on). `engine2_built.rs` checks the fighter's own.

Left for a listening round: how deep and how fast the motor turns by itself, how long the bars ring, and how hard the
medium mallets are.

### Sources

1. "Discussions of sound characteristics of vibraphone by different playing techniques" (National Pingtung University
   of Science and Technology, ICSV),
   <https://val.npust.edu.tw/wp-content/uploads/2021/11/259-ICSV-Discussions-of-Sound-Characteristics-of-Vibraphone-by-Different-Playing-Techniques.pdf>.
2. A study of a bar and its resonator tube (Acústica 2022, Elche, ID-187): the damping of a suspended aluminium bar
   and of its tube, <https://www.sea-acustica.es/archivo/congresos/Elche22/ID-187.pdf>.

No measurement of a motor's depth in dB was found: how deep it waves is a choice inside what the tube can give.

### Licences

Nothing recorded ships.

## The glockenspiel (fighter GLOCKENSPIEL)

Built for the 58th fighter (2026-12-22) on the marimba's engine (`bf-sound/src/voice/engine2/struck.rs`) from how a steel
bar works, without a listening round (for Aedan to judge by ear). The marimba plays the same to the bit as before.

### Working parts

- **The bar.** Steel, 30 x 9 mm, F5 26 cm long, C8 10.5 cm. It is not carved underneath as a marimba's is, so its bending
  ways stay where a plain bar has them, 1 : 2.756 : 5.404 : 8.933 of its note, a little lower on the short bars, which are
  thick for their length. None of them is an octave or a fifth: that is the "ting". Its two twisting ways lie at about 4.4
  and 8.8 times the note.
- **Its ring.** Steel hardly loses sound inside: F5 rings 6.5 s, C6 5, C7 2.9, C8 1.8 (to -60 dB; our choice, no published
  times were found). The higher ways die in 0.18, 0.07 and 0.03 of that: a ting, then a pure tone.
- **The ball.** Hard and light, on a thin shaft: hard plastic (18 g, touching for 0.17 ms), brass (22 g, 0.06 ms), rubber
  (24 g, 0.4 ms). A softer ball stays longer on the bar and leaves the high ways out.
- **The case.** No tubes: the bars lie on felt over a shallow wooden case, whose two lowest ways (430 and 817 Hz) give
  each stroke a soft knock 11 to 14 dB under the note, so it is not thin.

### The built engine (Gk1)

`StruckParts::GK1`: the marimba's `BarParts` with a `steel: Some(Steel { .. })` (the ratios, the thick short bars, the
case, the hand's damp), no tube and no wood knock. Each stroke has its own spot near the bar's middle, where the second way
hardly moves, so its sparkle differs from stroke to stroke (13 dB over six strokes), and its own strength and hand, as Mc's.
The room is light (2.2 s, 13 LU under, nothing under 500 Hz), and its notes go into the part's tone stage at 0.35 of their
level, as the marimba's do, so no strike is squeezed. Only on steel: `Muted` is a cloth on the bars, `pedals.lift` a pedal's
felt, `vibrato` a hand waved over the bar.

What it keeps to: a phone's speaker makes steel sharp from 2.5 kHz up, so its tune lives on F5 to A6 (`idiom/struck.rs`) and
higher notes are single sparks.

Its checks: `struck.rs` (in tune, a ting and then a pure ring, a harder ball brighter, cloth, hand, pedal and dead stroke
stopping it, the vibrato of loudness, every technique and mallet finite and heard), `engine2_built.rs` (its riff in
`tests/reference/struck_riffs.txt` within 2 dB of the balance it was built with, in tune across its register, every
technique changing the note, not shrill).

Left for a listening round: how bright the plain ball is, how long the bars ring under a full band, how much case.

### Sources

- Fletcher and Rossing, *The Physics of Musical Instruments* (1998), chapters 2 and 19: a plain bar's ways, mallets.
- HyperPhysics, "Glockenspiel", https://hyperphysics.gsu.edu/hbase/Music/glock.html
- Vienna Symphonic Library, "Glockenspiel", https://vsl.co.at/en/Glockenspiel/Mallets (mallets, damping, vibrato)
- The ratios of the short bars: our own thick-beam sums.

## The voice (fighter VOICE)

A singer, built for the 50th fighter (2026-12-18) from how a voice works, without a listening round (for Aedan to
judge by ear, as the stage 6f winds were). No recording set: the sources below are the textbook acoustics of the
voice, not measurements.

### Working parts

- **The folds** (two small bands in the larynx, about 1.75 to 2.5 cm long in men and 1.25 to 1.75 cm in women)
  part and snap shut once a period as the breath pushes through them. The puffs of air are the source: a buzz
  whose overtones fall away steadily, faster the more gently the folds close (a soft or breathy voice is dark,
  louder or pressed singing brighter), and whose first overtone is the stronger the longer the folds stay open in
  each period (breathy and falsetto voices). The breath through the folds rides on the buzz, strongest as they open.
  No two periods are quite alike (a few tenths of a percent in pitch, a few percent in strength).
- **The tract** (throat and mouth, a tube about 17 cm long in men, shorter in women) resonates at its formants,
  roughly a tube closed at the folds and open at the lips: the first two place the vowel, the higher ones colour the
  voice. Trained singers gather the third to fifth into one peak near 3 kHz (the singer's formant), which carries
  over an orchestra; on notes over the first formant, sopranos open the mouth to bring it up to the pitch (formant
  tuning), and belters tune it to the second overtone.
- **The registers**: chest voice (the whole folds vibrating), head voice and falsetto (only their thin edges, lighter
  and airier), whistle; vocal fry (slack folds clapping slowly and unevenly).

### How it is played

The onsets (balanced, a glottal attack, an aspirated "h", a consonant), the vowel, the register, a breathy voice, a
whisper, a hum, a rasp (the false folds joining in), a rolled R, a vibrato (about 5 to 7 Hz in trained singers), a
gospel shake, scoops, falls, slides, a glottal stop, overtone singing (the tongue pinching a narrow resonance onto
one overtone). Every one is in the sung engine; `voice-engine-2-playing.md` ("The voice's techniques") says how to
ask for each.

### The built engine (Vo1)

`engine2/sung.rs`. The buzz is built from its overtones (none over 11 kHz), each weighed by the folds (falling as the
overtone's number to the 0.75th power, rolled off over a corner that rises with strength, the first one louder as
the folds stay open) and by the tract's response at its frequency: the vowel's five formants and four wide higher
resonances, each a two-pole resonance with unit gain at 0 Hz, so the cascade's balance between the formants is the
tube's own. The level is held steady across pitches and vowels (slowly, so a vibrato's swell stays), a little louder
up the voice. The breath, a whisper, the consonants' bursts and the fry's claps run through the same five formants
as filters. Vo1 is a pop singer between a tenor and a mezzo: a little air (0.1), a moderate ring (0.55), the
vibrato 30 cents at 5.6 Hz after 0.28 s on notes of half a second or more, the head voice from B flat 4, a 0.1 s
release.

Left for a listening round: the voice's tract length (a lower or higher singer), its ring and its air, the
vibrato, and whether the backing's "oo" pads want a choir of two or three.

### Sources

- Sundberg, *The Science of the Singing Voice* (1987): the source-filter model, the singer's formant, formant tuning.
- Fant, *Acoustic Theory of Speech Production* (1960): the tract as a tube, its formants as a cascade.
- Titze, *Principles of Voice Production* (1994): the folds, the registers, vibrato.
- Klatt, "Software for a cascade/parallel formant synthesizer", JASA 67 (1980): the cascade's resonances.

## The bass recorder (fighter BASS RECORDER)

Built for the 51st fighter (2026-12-22) from how a recorder works, without a listening round (for Aedan to judge by
ear, as the stage 6f winds were). No recording set: the sources below are the acoustics of duct flutes.

### Working parts

- **The windway**, a narrow slot in the beak, makes the breath into a flat jet and aims it at **the edge** (the
  labium) across the window. Player and lips are out of it: the slot's height, the window's length and the edge's place
  are the maker's. So there is no turning the jet to correct a note: blowing harder is sharper before it is louder,
  softer is flat, and the dynamics are small. Players shade holes with the fingers instead.
- **The jet** swings in and out of the tube, driven by the sound already in it; it crosses the window in a fixed
  fraction of a period, which sets which of the tube's notes sounds. Too fast for the low one and it jumps up: the
  squeak every beginner knows.
- **The bore** is a wooden tube, wide in the head and tapering to the foot, with seven finger holes and, on the bass, a
  key for the lowest (its reach is too long for a finger). Wood and a wide bore damp the upper notes: hardly any
  overtones, the odd ones a little over the even.
- **The start** is half the sound: the "t" lets a puff of held air go, and the edge hisses and chirps on the tube's
  upper notes for some hundredths of a second before the low one speaks (the chiff), longest at the bottom.

### How it is played

Tongued ("t", "d", "t-k", the hard sputato), slurred, a breathy start; the finger vibrato (flattement), a breath vibrato;
shaded slides, bends and falls; overblown notes and squeaks; flutter tongue, singing while playing, air alone, key claps;
the thinnest whistle at no breath at all. Every one is in the engine; `voice-engine-2-playing.md` says how to ask.

### The built engine (Rc1)

`engine2/flute.rs`, the flutes' jet and tube with four numbers a flute blown across its hole keeps at nothing: `chiff` and
`chiff_for` (how much the start hisses and jumps at the upper notes, 16 ms), `push` (the held breath the tongue lets go, a
half swing of the note itself: without it F3 took over 120 ms to speak, with it 40 to 60), `lean` (how far the pitch
goes with the breath while a note starts). The bore is soft (`q1` 26, the overtones damped from 900 Hz), the windway's air
rides on the tone (`noise` 0.12). Its ear is made offline into `recorder_tune.rs` (48 to 89 at 25 strengths; remake it if
Rc1's numbers change): in tune within 1 cent from F3 to F5. The second overtone lies about 22 dB under the note, the third 10
to 20.

Left for a listening round: how much chiff and air, and whether the lowest notes want more body.

### Sources

- Fletcher and Rossing, *The Physics of Musical Instruments* (1998), chapter 16: jets, edges and flutes.
- Castellengo, "Acoustical analysis of initial transients in flute-like instruments", Acta Acustica 85 (1999).
- Verge, Fabre, Hirschberg and Wijnands, "Sound production in recorderlike instruments", JASA 101 (1997).

## The band (stage 7)

Each theme's real band instruments play the fighters' Voice Engine 2 voices under Composed: the same notes, at the
same times and strengths, as today's per-theme synth recipes played (`bf-content/src/themes/band.rs`, `band::play`).
Classic never changes (a band note reaches a Voice Engine 2 instrument only when `MusicCtx::engine2_of` gives one,
which is never under Classic, so a Studio theme's Classic cut, which plays the same layers, keeps today's sound).

- **What stays.** The drums and percussion of every theme keep today's sound (Aedan, 2026-12-01: every built drum was
  worse than today's). Synth-genre themes keep their synths (their Composed renders are byte-identical). A tonewheel,
  combo or steam organ (boogie shuffle, ska punk, surf rock, big top's calliope) is not the church ORGAN and stays.
  An instrument with no fighter (Rhodes, harpsichord, oud, koto, cimbalom, mandolin, banjo, bouzouki, balalaika,
  guitarrón, vibraphone, choirs) stays, as does what is deliberately synthetic (trailer braams, the ska punk's
  ring-rope bass, synth pads).
- **How a part plays.** One velocity (0.8) for every band note, scaled to the note's strength (the note cache keeps
  a note per velocity; the mambo's and hot jazz band's voices always worked this way); an accent on a pattern's
  loudest strokes; the technique the part already implied: palm-muted power chords for a rock chug, slap for a slap
  bass, spiccato for short strings, pizzicato, tremolo, the accordion's musette or two-reed register, a choked ska
  upstroke. A power chord plays its root, fifth and octave (and the open chord's twelfth) as today's did.
- **Sections.** A string, brass or reed section is three players (`band::STRINGS`, `BRASS`, `REEDS`; `PAIR` for two
  trumpets or fiddles): the part played once, and each other player the same take a few cents off (read faster or
  slower), 9 to 27 ms late and a little softer, so they beat and spread like players, never a copy at one pitch.
- **Rigs.** A rock band's electric guitar and bass guitar buses play through the fighters' amps (`Groove::rigs`:
  `band::AMP` is the electric's high-gain amp, `band::BASS_AMP` the bass guitar's), as a fighter's bus does in the
  Composed polish. Clean guitars (surf, rockabilly, highlife, the western, the ska upstroke) have no amp.
- **Rooms.** Each theme whose band changed has a light room of its own (`Groove::room`, a `polish::BandRoom`): one
  room over the sum of its pitched band buses (never the drums', never a fighter's), mixed once as its own bus
  `band_room`, built on the voices' home room (`space::home_wet`: the shared room's sound at the room's length,
  high-passed). Seven rooms, one per kind of place (`band.rs`): club 0.8 s 17 LU under, nothing under 250 Hz; dance
  hall 1.2 s 16 LU 250 Hz; concert hall 1.9 s 15 LU 220 Hz; stadium 2.2 s 17 LU 300 Hz; street 0.6 s 18 LU 300 Hz;
  rock room 0.7 s 18 LU 300 Hz; church 2.4 s 15 LU 250 Hz. The shared Composed room (`polish/room.rs`) stays on top as
  before. A theme whose band did not change has no room of its own (so its render stays as it was).
- **Levels.** Each moved layer has a level (`Part::level`) measured so its bus keeps today's loudness over the fight
  (from FIGHT! to the K.O., K-weighted), so the band's balance, and with it M1's fighters over the band, stays as
  today's.

**The survey** (every theme; "stays" says why; the room is the theme's own, none where nothing changed):

| Family | Theme | Layer | Today | Now | Room |
| --- | --- | --- | --- | --- | --- |
| Latin | bossa_noir | bass | upright synth | CONTRABASS | club |
|  |  | nylon, arp | plucked-string synth | ACOUSTIC, fingers |  |
|  |  | rhodes | electric-piano synth | stays: no electric-piano fighter |  |
|  |  | drums, shaker | synth kit | drums and percussion keep today's sound |  |
|  | cumbia | bass | upright synth | CONTRABASS | street |
|  |  | chords | plucked-string synth | ACOUSTIC |  |
|  |  | accordion | musette reed synth | ACCORDION, musette register |  |
|  |  | drums, guacharaca | synth percussion | drums and percussion keep today's sound |  |
|  | dark_tango | marcato | plucked guitar synth | ACOUSTIC, fingers | dance hall |
|  |  | bass, bandoneon, held | bandoneon reed synth | ACCORDION, two reeds (today's two beating reeds) |  |
|  |  | golpe, chicharra | synth percussion | drums and percussion keep today's sound |  |
|  | mambo | bass, piano, montuno | CONTRABASS and PIANO voices | already Voice Engine 2 (stage 1, 3) | dance hall |
|  |  | horns | the old alto sax voice (a sax pad) | ALTO SAX, a reed section |  |
|  |  | timbales, congas | synth percussion | drums and percussion keep today's sound |  |
|  | mariachi | bass | guitarrón pluck synth | stays: no guitarrón fighter | street |
|  |  | vihuela | plucked synth | ACOUSTIC, nails |  |
|  |  | violins | string synth | VIOLIN, a section |  |
|  |  | chords (trumpets) | brass synth | TRUMPET, a pair |  |
|  |  | drums | synth percussion | drums and percussion keep today's sound |  |
|  | salsa_dura | bass | upright synth | CONTRABASS | dance hall |
|  |  | montuno | piano synth | PIANO |  |
|  |  | chords (bones) | brass synth | TROMBONE, a section |  |
|  |  | drums, congas | synth percussion | drums and percussion keep today's sound |  |
|  | samba_bateria | bass | upright synth | CONTRABASS | street |
|  |  | chords (cavaco) | plucked synth | UKULELE, picked (the cavaquinho is its ancestor) |  |
|  |  | drums, tamborim, agogô | synth percussion | drums and percussion keep today's sound |  |
| Jazz | acid_jazz | bass | slap-bass synth | BASS GUITAR, slap, through its amp | club |
|  |  | wah | power-chord guitar synth | ELECTRIC, palm-muted power chords, through its amp |  |
|  |  | horns | horn pad synth | HORN, a section |  |
|  |  | chords | Rhodes synth | stays: no electric-piano fighter |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | bebop_chase | bass | upright synth | CONTRABASS | club |
|  |  | chords | piano synth | PIANO |  |
|  |  | head | brass synth | TRUMPET, a pair |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | big_band_swing | bass | upright synth | CONTRABASS | dance hall |
|  |  | saxes | reed pad synth | ALTO SAX, a reed section |  |
|  |  | chords (brass) | brass synth | TROMBONE, a section |  |
|  |  | shouts | brass synth | TRUMPET, a section |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | boogie_shuffle | bass | pick-bass synth | BASS GUITAR, picked, through its amp | club |
|  |  | boogie | piano synth | PIANO |  |
|  |  | chords | power-chord guitar synth | ELECTRIC, power chords, through its amp |  |
|  |  | organ | tonewheel organ synth | stays: a tonewheel organ, not the church ORGAN |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | heist | bass | upright synth | CONTRABASS | club |
|  |  | pizz | pizzicato chord synth | VIOLIN, pizzicato, a section |  |
|  |  | tension | tremolo string synth | VIOLIN, tremolo, a section |  |
|  |  | vibes | vibraphone synth | stays: percussion |  |
|  |  | drums, brushes, ticks | synth kit | drums and percussion keep today's sound |  |
|  | hot_jazz | tuba | TUBA voice | already Voice Engine 2 (stage 5) | club |
|  |  | guitar | plucked synth | ACOUSTIC, picked |  |
|  |  | drums, press, woodblock | synth kit | drums and percussion keep today's sound |  |
|  | noir_jazz | bass | upright synth | CONTRABASS | club |
|  |  | comp | PIANO voice | already Voice Engine 2 (stage 1) |  |
|  |  | pad | detuned-saw pad | stays: a synth pad |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | second_line | sousa | TUBA voice | already Voice Engine 2 (stage 5) | street |
|  |  | kit, perc | synth kit | drums and percussion keep today's sound |  |
| Rock | drumline_metal | bass | pick-bass synth | BASS GUITAR, picked, through its amp | stadium |
|  |  | chug | power-chord guitar synth | ELECTRIC, palm-muted power chords, through its amp |  |
|  |  | chords (brass) | horn pad synth | HORN, a section |  |
|  |  | drums, quads | marching percussion synth | drums and percussion keep today's sound |  |
|  | funk_rock | bass | slap-bass synth | BASS GUITAR, slap, through its amp | rock room |
|  |  | wah | power-chord guitar synth | ELECTRIC, palm-muted, through its amp |  |
|  |  | chords (horns) | brass synth | TRUMPET, a section |  |
|  |  | drums, tamb | synth kit | drums and percussion keep today's sound |  |
|  | glam_stomp | bass | pick-bass synth | BASS GUITAR, through its amp | stadium |
|  |  | chords | power-chord guitar synth (open) | ELECTRIC, open power chords, through its amp |  |
|  |  | piano | piano synth | PIANO |  |
|  |  | drums, toms | stomps and claps | drums and percussion keep today's sound |  |
|  | pep_band_punk | bass | pick-bass synth | BASS GUITAR, through its amp | stadium |
|  |  | guitar | power-chord guitar synth (open) | ELECTRIC, open power chords, through its amp |  |
|  |  | chords (horns) | brass synth | TRUMPET, a section |  |
|  |  | drums, cheer | synth kit | drums and percussion keep today's sound |  |
|  | prog_duel | bass | pick-bass synth | BASS GUITAR, picked (no amp: the arpeggio shares its bus) | rock room |
|  |  | arp | the bass synth played high | stays: above the bass guitar's register |  |
|  |  | kit, toms | synth kit | drums and percussion keep today's sound |  |
|  | rockabilly | bass | upright synth | CONTRABASS | club |
|  |  | chords (rhythm) | plucked synth | ACOUSTIC, picked |  |
|  |  | twang | baritone-guitar synth | ELECTRIC, clean |  |
|  |  | sax | reed synth | TENOR SAX |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | ska_punk | skank | choked guitar upstroke synth | ELECTRIC, choked, clean | rock room |
|  |  | bass | a wrestling-ring rope as a bass string | stays: deliberately not an instrument |  |
|  |  | organ | tonewheel organ synth | stays: a tonewheel organ |  |
|  |  | kit | synth kit | drums and percussion keep today's sound |  |
|  | stadium_rock | gtr | power-chord guitar synth | ELECTRIC, power chords (palm-muted when short), through its amp | stadium |
|  |  | bass | pick-bass synth | BASS GUITAR, through its amp |  |
|  |  | strum | ACOUSTIC voice | already Voice Engine 2 (stage 2) |  |
|  |  | kick, kit | synth kit | drums and percussion keep today's sound |  |
|  | surf_rock | bass | pick-bass synth | BASS GUITAR, through its amp | rock room |
|  |  | rhythm | power-chord guitar synth | ELECTRIC, power chords, clean |  |
|  |  | twang | twang guitar synth | ELECTRIC, clean |  |
|  |  | chords (organ) | combo organ synth | stays: a combo organ, not the church ORGAN |  |
|  |  | drums, toms | synth kit | drums and percussion keep today's sound |  |
|  | thrash_attack | bass | pick-bass synth | BASS GUITAR, through its amp | rock room |
|  |  | chug | power-chord guitar synth | ELECTRIC, palm-muted, through its amp |  |
|  |  | chords | power-chord guitar synth (open) | ELECTRIC, open power chords, through its amp |  |
|  |  | drums, double | synth kit | drums and percussion keep today's sound |  |
| Orchestral | baroque_storm | continuo | string section synth | CELLO, a section | concert hall |
|  |  | chops | string section synth | VIOLIN, spiccato, a section |  |
|  |  | held | string section synth | VIOLA, a section |  |
|  |  | harpsi | harpsichord synth | stays: no harpsichord fighter |  |
|  |  | drums, timpani | synth percussion | drums and percussion keep today's sound |  |
|  | brass_trailer | low | spiccato low-string synth | stays: a cello there loses too much on a phone (M6) | concert hall |
|  |  | pad | dark cello pad synth | CELLO, a section |  |
|  |  | tremolo | tremolo string synth | VIOLIN, tremolo, a section |  |
|  |  | braam | trailer braam | stays: deliberately synthetic |  |
|  |  | taiko, ticks, boom | synth percussion | drums and percussion keep today's sound |  |
|  | desert_raid | bass | low-string synth | CONTRABASS, bowed, a section | concert hall |
|  |  | strings | string ostinato synth | VIOLA, spiccato, a section |  |
|  |  | chords (oud) | plucked synth | stays: no oud fighter |  |
|  |  | reed | snake-charmer reed synth | stays: no zurna or pungi fighter |  |
|  |  | drums | frame drums | drums and percussion keep today's sound |  |
|  | gothic_horror | cellos | low-string synth | CELLO, spiccato, a section | church |
|  |  | choir, drone, bell | choir and drone synths | stays: no voice fighter |  |
|  |  | heart, clock, roll, pound | synth percussion | drums and percussion keep today's sound |  |
|  | heroic_fanfare | bass | low-string synth | CONTRABASS, bowed, a section | concert hall |
|  |  | strings | string synth | VIOLIN, spiccato, a section |  |
|  |  | horns | horn pad synth | HORN, a section |  |
|  |  | chords (brass) | brass synth | TRUMPET, a section |  |
|  |  | drums, timpani | synth percussion | drums and percussion keep today's sound |  |
|  | kaiju_stomp | chords | piano synth | PIANO | concert hall |
|  |  | horns | horn pad synth | HORN, a section |  |
|  |  | bass | braam | stays: deliberately synthetic |  |
|  |  | drums, timpani | synth percussion | drums and percussion keep today's sound |  |
|  | orchestral_drill | cellos, ostinato | CELLO voice | already Voice Engine 2 (stage 3) | concert hall |
|  |  | basses | bowed-saw synth | CONTRABASS, bowed, a section |  |
|  |  | sub | 808 | stays: synth |  |
|  |  | kit | drill kit | drums and percussion keep today's sound |  |
|  | samurai_duel | bass | low-string synth | CONTRABASS, bowed, a section | concert hall |
|  |  | strings | tremolo string synth | VIOLIN, tremolo, a section |  |
|  |  | chords (koto) | plucked synth | stays: no koto fighter |  |
|  |  | flute | bamboo flute synth | stays: a shakuhachi, not the FLUTE |  |
|  |  | drums | taiko | drums and percussion keep today's sound |  |
|  | skeleton_gallop | bass | low reed synth | BASS CLARINET (the card's bass clarinet) | concert hall |
|  |  | chords (pizz) | pizzicato synth | VIOLIN, pizzicato, a section |  |
|  |  | xylophone | marimba synth | stays: percussion |  |
|  |  | drums | synth percussion | drums and percussion keep today's sound |  |
|  | spaghetti_western | bass, arp | baritone twang synth | ELECTRIC, clean | concert hall |
|  |  | strings | tremolo string synth | VIOLIN, tremolo, a section |  |
|  |  | choir, bell | choir and bell synths | stays: no voice or bell fighter |  |
|  |  | hooves | synth percussion | drums and percussion keep today's sound |  |
|  | starfighter | strings | string synth | VIOLIN, spiccato, a section | concert hall |
|  |  | horns | horn pad synth | HORN, a section |  |
|  |  | bass, chords | reese and supersaw | stays: synths |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
| Electronic | amapiano | chords | piano synth | PIANO (a real piano in amapiano) | club |
|  |  | flute | breathy flute synth | FLUTE |  |
|  |  | bass (log drum), pad | synths | synth genre: keeps its synths |  |
|  |  | drums | synth kit | drums and percussion keep today's sound |  |
|  | brass_house | stabs | house stab (detuned saws: "synth, not brass") | synth genre: keeps its synths | none |
|  |  | pad, kit | synths | synth genre: keeps its synths |  |
|  | chiptune | every layer | synths | synth genre: keeps its synths | none |
|  | dark_breakbeat | every layer | synths | synth genre: keeps its synths | none |
|  | dark_disco | every layer | synths | synth genre: keeps its synths | none |
|  | drift_phonk | every layer | synths | synth genre: keeps its synths | none |
|  | dubstep | every layer | synths | synth genre: keeps its synths | none |
|  | hardstyle | every layer | synths | synth genre: keeps its synths | none |
|  | horror_trap | every layer | synths | synth genre: keeps its synths | none |
|  | industrial | every layer | synths | synth genre: keeps its synths | none |
|  | jersey_club | every layer | synths | synth genre: keeps its synths | none |
|  | liquid_dnb | every layer | synths | synth genre: keeps its synths | none |
|  | synthwave | every layer | synths | synth genre: keeps its synths | none |
| Folk | balkan_fire | bass | upright synth | CONTRABASS | dance hall |
|  |  | stabs, pad | musette reed synth | ACCORDION, musette register |  |
|  |  | cimbalom | cimbalom synth | stays: no cimbalom fighter |  |
|  |  | sticks, roll | synth percussion | drums and percussion keep today's sound |  |
|  | bhangra | bass, chords | synth bass and stabs | synth genre: keeps its synths (its bass is a synth) | none |
|  |  | tumbi | banjo-like pluck | stays: no tumbi fighter |  |
|  |  | drums, chimta | dhol synth | drums and percussion keep today's sound |  |
|  | bluegrass | bass | upright synth | CONTRABASS | dance hall |
|  |  | fiddle | string synth | VIOLIN, one fiddler |  |
|  |  | chords (mandolin), banjo | plucked synths | stays: no mandolin or banjo fighter |  |
|  |  | drums | synth percussion | drums and percussion keep today's sound |  |
|  | celtic_reel | bass | upright synth | CONTRABASS | dance hall |
|  |  | chords (bouzouki), dulcimer | plucked synths | stays: no bouzouki or dulcimer fighter |  |
|  |  | drone | reed drone synth | stays: a pub session's drone, not the BAGPIPES' or ACCORDION's |  |
|  |  | drums, stomp | bodhrán | drums and percussion keep today's sound |  |
|  | cossack_dance | bass | low brass synth | TUBA | dance hall |
|  |  | chords (bayan) | reed synth | ACCORDION (a bayan is a button accordion) |  |
|  |  | violin | string synth | VIOLIN |  |
|  |  | balalaika | plucked synth | stays: no balalaika fighter |  |
|  |  | drums | synth percussion | drums and percussion keep today's sound |  |
|  | flamenco | bass | low guitar pluck synth | ACOUSTIC, thumb | club |
|  |  | chords | plucked guitar synth | ACOUSTIC, nails |  |
|  |  | violin | string synth | VIOLIN |  |
|  |  | drums, palmas | cajón and claps | drums and percussion keep today's sound |  |
|  | highlife | bass | upright synth | CONTRABASS | dance hall |
|  |  | chords, lead | plucked synths | ELECTRIC, clean (the card's two clean guitars) |  |
|  |  | horns | horn pad synth | TROMBONE, a section (the warm horn bed) |  |
|  |  | drums, bells | synth percussion | drums and percussion keep today's sound |  |
|  | klezmer | bass | low brass synth | TUBA | dance hall |
|  |  | chords | musette reed synth | ACCORDION, musette register |  |
|  |  | fiddle | string synth | VIOLIN |  |
|  |  | clarinet | reed synth | CLARINET |  |
|  |  | drums | frame drum | drums and percussion keep today's sound |  |
|  | oompah_polka | bass | low brass synth | TUBA | dance hall |
|  |  | chords | musette reed synth | ACCORDION, musette register |  |
|  |  | clarinet | reed synth | CLARINET |  |
|  |  | trumpet | brass synth | TRUMPET, a pair |  |
|  |  | drums | synth percussion | drums and percussion keep today's sound |  |
|  | sea_shanty | bass, hum, hey | sung voices (choir synths) | stays: no voice fighter | none |
|  |  | deck, drum | stomps and frame drum | drums and percussion keep today's sound |  |
| Marching | big_top | bass, pah, organ | calliope (a steam organ) | stays: a calliope, not the church ORGAN | none |
|  |  | glock | glockenspiel synth | stays: percussion |  |
|  |  | drums, tambourine, roll, oom | synth percussion | drums and percussion keep today's sound |  |
|  | dark_drumline | all | marching percussion, marimba, timpani | drums and percussion keep today's sound | none |
|  | villain_march | brass | low brass synth | TROMBONE, a section | concert hall |
|  |  | pad | horn pad synth | HORN, a section |  |
|  |  | musicbox | music-box synth | stays: no music-box fighter |  |
|  |  | kit, timp | synth percussion | drums and percussion keep today's sound |  |

## Stage 8: the review

Every built voice (the 39 fighters' picks) and the four drums' techniques were measured the same way, against clear
technical faults only: a click (a step at a note's first sample, a jump in its first 2 ms, a burst above 12 kHz at
its start), clipping (flat peaks, true peak), aliasing (energy above 0.45 of the sample rate, narrow peaks that stay
put from note to note), tuning (each note's pitch against its name), a note's ending cut, exact copies (repeats),
techniques that change nothing, and level steps from note to note. Each voice played its round riff (dry and through
its room), two octaves at three strengths at their natural length, its whole register at two strengths, every one of
the 117 asks beside its plain note, and four repeats of one note. Taste stays the owner's: what is left for taste is
listed, not changed.

Fixed (each the smallest change, with a test that fails without it):

- **A plucked string's repeats** (`bowed.rs`): the contrabass's and octobass's finger pizzicato, and every bowed
  string's pulled plucks, came out as exact copies (`engine2_built`'s `repeats_differ_and_the_same_note_is_the_same`
  failed). Each pulled pluck's landing (where along the string, how far it is pulled, the finger's width) now moves a
  little with its repeat number, within 1 dB; the same repeat is the same sound.
- **A pulled pluck's step** (`bowed.rs`, `strings.rs`): pizzicato, left hand, snap and slap started with a step at
  their first sample through the body (0.22 of the peak on the violin, 0.05 on the contrabass), and so did the
  piano's plucked string (0.26). They now come in over 1 ms; the stick's col legno keeps its hit.
- **A plain bagpipe note's click** (`reed.rs`): a plain chanter note, cut from its grace, started with a step (0.30
  to 0.48 of its peak); it now comes in over the join, as a slurred note does.
- **An unsettled fingering** (`reed.rs`): the reed tuner took a fingering it moved four times without settling as
  found, even when it jumped between the tube's resonances (the contrabassoon's soft A flat 2 played 76 cents
  sharp). Heard once more after its last move, one still more than 10 cents off passes to the next voicing.
- **The flutes' soft tongue** (`flute.rs`): SoftTongue played exactly the plain note. It now tongues the brass's
  soft "d": the jet comes up twice as slowly, with no push of held air.

Every round riff is the same to the sample except the bowed strings', which move at most 0.12 dB in any octave band
(0.09 dB in level). Classic is unchanged (six bold fights byte for byte). The touched fighters' Composed bold
fights take between 3.5% less and 2.3% more time than before; the contrabass's and octobass's bold fights moved
more than 0.2 dB (+0.53, −0.26), so their two level rows were written again.

Left for later (deeper model work, rare notes at the edges of a range): the oboe's top notes do not speak (E6 to G6
at middle strength, F sharp 6 and G6 loud, D6 to G6 soft: the tuner's trial speaks, the line does not); the
octobass's B0 and C1 sit 21 to 25 cents flat when loud (the bowed ear listens only to slips within 5% of the
period); the viola's open C played softly is 32 cents sharp; the contrabassoon's A flat 3 played loud is 25 cents
flat.

Left for taste (measured, unchanged): note-to-note steps of the bodies' resonances (the piano B flat 4 to B4 −8.8 dB,
the viola B4 to C5 +9.6, the cello G3 to A flat 3 −8.6, the harp −7.8, the octobass −7.3, the ukulele −6.8, the
acoustic +6.3, the bassoon +6.2, the violin −6); the tenor sax's breath noise from 8 to 20 kHz within 6 to 11 dB of
its strongest band; some drum techniques' noise above 21 kHz (the snare roll −29 dB against the plain stroke's −47;
nothing folds back); the octobass's and sousaphone's lowest riff notes under 20 Hz (−29 and −33 dB of the riff); the
techniques' own clicks (the reeds' key click and slap tongue, the bowed col legno), kept as chosen. The listening page
is "Every Voice, Reviewed" (stage 8).
