# GLOCKENSPIEL: design (Dec 22, 2026)

Aedan asked for ten new fighters at once, each designed by its own thread with subagents and built up to (not including) the merge.
Four designers wrote a kit each, criticised each other's and voted; two critics (the viewer on a phone; the engine) judged the
merged kit; two picture designers drew it in mock-ups and a sound designer measured a steel-bar voice. This is what came out. Boxing only.

**One idea: one small, pretty tap on steel, and something far too big happens to you.** The ball holds a mallet: a striped
stick (blue and white, a barber's pole) with a round brass head. It is always there and does the deed in all four moves: it strikes the bars
and the enemy, it strikes the bells, it is the lance, it taps the tower. (First the ball itself was the mallet's head; in the first whole video the
hits then had no tool one could see, so the head became its own.) Bavarian blue (0, 160, 200), dark (0, 78, 106), white steel, gold.

Facts used: Glocken = bells, Spiel = play. A glockenspiel's bars differ only in length. Papageno's magic bells in Mozart's Magic
Flute (1791, a keyed glockenspiel) make the villain's men dance off the stage. Munich's town-hall Glockenspiel (1908): 43 bells, 32
figures, two jousting knights of which the red and white one loses on the second pass every day, a golden rooster crows three
times. A bell lyre is an upright glockenspiel; "Hau den Lukas", the strongman tower, is an Oktoberfest classic.

## The moves (beats; 15 frames at 120 bpm)

### Standard: RICOCHET. The hit lands on the downbeat
- Beat 2, CUE: steel bars tip up, a dotted aim line runs through them to a dashed ghost ball where the hit will land, the ball draws back.
- Beats 3 and 4, TING, TING: dead straight, mirror-true legs from bar to bar, a chord note higher each time. The mallet's head swings round and strikes
  the bar, which bends round its two pins, rings (cyan) for a bar, then goes grey and sinks. After LV2 one bounce more, after LV3 two (half-beat legs).
- Beat 1: HIT. The mallet's head strikes from its own reach (`REACH` 1.52 between the centres; the balls touch at 1.26), so both balls and the head between
  them can be seen; freeze, knock; it springs back and lands for the next cue.
- An enemy that touches ringing steel plays it (a sting) and the note dies.
- Variations: FALSE DODGE (it sails past, the word DODGE pops up, TING behind the enemy, hit in the back, the word snaps); RALLY when they are close
  (bar, enemy, bar, enemy on half beats); EVERY BAR (all ringing bars tip up again, half beats, the last hit is the hardest). They take turns: after three
  phrases without EVERY BAR it wants one, and two of a kind in a row cost extra in the plan.
- The enemy steps out of the way: one bar still lying tips up for ONE MORE TING (`gr_again`) and sends it back. With no bar there it is a miss.
- A real dodge takes time: the aim is only shown to the enemy when `SEEN` (0.36 s) is left to see it. An enemy nothing can touch (a dive, a swan, a shadow) is not struck.
- Bars keep `APART` (0.95) from each other; one nearer than `LYING` (0.6) after a turn sinks. At most four lie at once, for 8.5 beats.
- Dice: where the spots for the bars lie moves by up to half a step each phrase, and each hit is up to 15% (`SWING`) harder or softer, so two seeds never give the same fight.
- An enemy that leans on it, with no way past them, gets the mallet there and then (a small hit that shoves them off), and it comes back at them off one more bar.
- Six beats (`GRIT`) without a hit, and it digs in: the next phrase starts whatever hits it, and only 15% (`FIRM`) of a knock reaches it until that phrase is over.

### LV2: MAGIC BELLS
0: first bell, a red shoe slaps down beside the enemy. 0.5: second bell, second shoe. 1: the big bell, CLAMP. 2, 3, 4, 5: the enemy has to dance to a rope,
a stamp a beat, the shoes hotter each time, burning prints behind it; the fighter dances along as its partner and conducts with its stick.
6: it teeters on the rope. 7: it falls, a rope slam. 8: the empty shoes walk back and KICK it (leg back, whip, stop on contact, skid).
The three bells hang on a gallows of steel over the fighter, and rise clear of the ball.

### LV3: JOUST
0 to 2: a white horse in blue and white lozenges takes the fighter, a black one in red and white takes the enemy; a striped rail lies across the ring.
2 to 4: first pass, a fair one (both 20). 4 to 5: they turn; hush. 5 to 7: second pass; at 6.5 the lance meets the enemy and BENDS for half a beat; 7: it SHATTERS and the
enemy goes backwards off its horse. 8: corner slam. A tin sign falls on chains and pulls tight while the beaten horse is still there: LOSES DAILY SINCE 1908. The riderless horse trots on and winds down like clockwork.

### LOW: RING THE BELL
0 to 1: a see-saw of steel scoops the enemy up and clips shut; behind it a glockenspiel on end grows, eight bars, a gold bell on top. 1 to 2: the fighter climbs its own
stick, wobbles, topples. 2: SMASH, it is the hammer. 2 to 4: the enemy flies up past the bars, a scale, slower and slower: seven notes. 4 to 5: it hangs one note short of
the bell. Silence. 5: one polite tap on the lowest bar. The bars shiver upwards one by one. 5.5: the bell shakes loose and drops on its head: DING, the
missing eighth. 6: all the way down: CRATER, the bell over it. 6 to 7: the tower falls apart, a falling scale. 7: the bell bursts into jagged bronze. The crater and cracks stay; the
fallen bars lie ringing, ready to bounce off.

## Events (ring frame x, z; times in seconds)
Ricochet (`gr_`):
- `gr_plan`: phrase no, kind (0 front, 1 false dodge, 2 rally, 3 every bar), t cue, t hit (the last), aim x, z (where the hit should land), n, then per TING: bar no, bounce x, z (the ball's
  centre), normal x, z (from the ball into the bar), length, t. A bar number used before means a lying bar tips up again.
- `gr_swivel`: bar no, normal x, z. `gr_fly`: from x, z, to x, z, t leave, t arrive, what it flies to (0 bar, 1 enemy, 2 back to rest).
- `gr_ting`: bar no, x, z, which TING of the phrase (0..), how many in all, the way out x, z.
- `gr_dodge`: enemy x, z (the false DODGE pops up). `gr_hit`: contact x, z, way x, z, last (1) or a rally's tap (0), kind, how many hits so far. `gr_miss`: x, z.
- `gr_again`: bar no, bounce x, z, normal x, z, length, t of its ting, t of the hit (one more bar sends it back). `gr_drop`: bar no (not needed: falls flat). `gr_sink`: bar no (lay long enough, or makes room).
- `gr_touch`: bar no, x, z (the enemy played it; it is dead now). `gr_lay`: bar no, x, z (bounce spot), normal x, z, length (a bar that falls ringing from the tower). `gr_break`: why (0 knocked, 1 a special).
Magic Bells (`gm_`):
- `gm_start`: t0, beat, fighter x, z, enemy x, z, frame x, z. `gm_clamp`: t0, then enemy spot at beats 1..6 (six x, z; the last is on the rope), rope normal x, z, fall spot x, z, partner spots at beats 1..6
  (six x, z), kick from x, z. `gm_step`: which (0..3), x, z, foot (0 left, 1 right), hurt. `gm_edge`: x, z. `gm_fall`: x, z, hurt. `gm_kick`: x, z, way x, z, hurt. `gm_break`, `gm_end`.
Joust (`gj_`):
- `gj_start`: t0, beat, way s (+1: the fighter rides to the screen's right in pass one, to the left in pass two), fighter x, z, enemy x, z. `gj_cross`: x, z, enemy hurt, fighter hurt. `gj_bend`. `gj_shatter`: x, z, hurt. `gj_slam`: x, z. `gj_break`, `gj_end`.
Ring the Bell (`gh_`):
- `gh_start`: t0, beat, side s (+1: the tower stands on the screen's right), fighter x, z, enemy x, z, tower foot x, z, plate x, z. `gh_smash`: hurt. `gh_hang`. `gh_tap`. `gh_ding`: hurt. `gh_crater`: x, z, hurt. `gh_burst`: x, z, hurt. `gh_break`, `gh_end`.
Hit kinds: `ricochet`, `tap` (a rally's), `bar` (ringing steel touched), `stamp`, `ropefall`, `kick`, `lance`, `strike`, `ding`, `bellfall`, `burst`.

## Rules between the moves
- One special at a time, four beats of breath between two (`BREATH`), half a beat after a phrase's last hit; one that is due while the enemy cannot be taken hold of waits up to eight beats (also while a Euphonium changes places), and the ricochet plays on meanwhile.
- A Bassoon hops on every beat: a special catches it as it leaves the floor.
- The ricochet rests during a special and for two beats after a JOUST (the horses ride off first). Bars it had not struck yet fall flat and dead when a special breaks a phrase off.
- After RING THE BELL four bars from the tower lie ringing: the next phrase is EVERY BAR.

## Roster
`GLOCKENSPIEL`: weapon kind `ricochet` "RICOCHET"; unlock1 `magic_bells` "MAGIC BELLS" every 8 bars; unlock2 `joust` "JOUST" every 8 bars; low `ring_the_bell` "RING THE BELL"; pp `GLOCKENSPIEL`; idiom `mallets`; colour 0, 160, 200.
Like the Bass Trumpet and the Voice it was born reworked: all numbers are in its brain file.

## Voice "Gk1"
Uniform steel bars (1 : 2.756 : 5.404 : 8.933, lowered for thickness), no tubes, a shallow wooden case, long ring, brass and hard-plastic mallets. All techniques through `Play`.
Home F5 to A6 (ear fatigue), long notes choked when the chord leaves them.

## Sound, as built
`glockenspiel/sound.rs` (its part) and `sound/specials.rs` (the scenes). Notes on its own bus, everything heavy on `fx` (low thump, body, knock, a breath of noise 10 ms behind the note), the
band's own big drum on the slams where the theme has one. Hits, bells and slams start on their events (within a frame); the rest on the pictures' beats.
- RICOCHET: each `gr_ting` the next chord tone up, louder each time, let ring until a chord comes that does not hold it; the last hit the mallet's
  hard head, the root, low, in brass, and the bar's body, on `fx` too (`steel`: its own bus is levelled); weight 1, from behind 1.25 with the fifth, off every bar 1.5 with the whole chord; a rally's tap or a hit
  that came too early only the bar's note an octave down and a small knock. The two coming
  notes hardly there under a cloth as the bars tip up. FALSE DODGE one short wrong note, `gr_touch` a dead clack, `gr_lay` a knock.
- MAGIC BELLS: three bells, the clamp, a polka on the bars with a stamp, a low bell and a hotter hiss on each beat, the rope's creak, the fall's choked chord; the shoes' heels (7.05, 7.12, 7.28), the
  stamp (7.42), leather creaking back (7.38 to 7.6), a held breath, the whip (7.84), the smack on `gm_kick`; four pictures later a slide whistle and the skid; in seconds after the kick: down 0.5, hop 0.62,
  heels clicked 0.8, landed 0.98, away 1.16 and 1.23.
- JOUST: tower bell and a clockwork fanfare, the keys winding, hooves in pairs of eighths under a rising line, clash, the clock ticking alone, the second ride higher and closer, the lance's creak under a
  swelling roll, a hole of 40 ms, the shatter's chord that hangs, the enemy's horse bolting (7.44 to 7.78, over the ropes 8.03), the sign's chains (7.45 to 7.94), the slam with a clank of enamel; the own
  horse: a tick and a clockwork note at 8.1, 8.45, 8.85, 9.3, 9.75, a hoof's tap in each step, a clack at 10, ticks at 10.14 and 10.34, a ratchet down from 10.5 to 11; the sign hauled up at 12.
- RING THE BELL: the bars' ratchet, the hops, the hammer, seven notes slower and slower, every bus down 34 dB (`hush`) from 4; the tap at 5 and a note a bar on `tower_run::CLIMB`, louder and louder, only a
  clack at the eighth (5.725) as the bell slips; a hole; DING at 6, the biggest note it has, the band 12 dB down under it until the crater at 7; the scale down, the knocks (7.42, 7.6, 7.75, 7.87), the burst
  at 8, four slabs lying down (8.85 to 9.58).
- Win: a flourish on "WINS!", then the rooster on `rooster::crows`: a pipe with a bellows an octave over a short roll of its bars; the solo makes 6 dB of room. Loss: a motif that slows down and never lands.
- VS card: the tune its mallets play there (`panel::TUNE`), as a soft music box from its name's slam to the doors.

## Model
From eight photos (`studio/reference/models/glockenspiel/NOTES.md`): a dark wooden case, one octave of steel bars in two rows (a real one has about thirty: at ball size they turn to grey noise), brass corners. The instrument sits in the glass ball; the mallet, the bars on the floor
and everything in the specials are drawn as flat pixel art in Engine 1's style.
