# Contrabass Clarinet, form 2: THE TUGBOAT

Date: 2026-12-23. Boxing. One of the second ten reworks (Aedan, 2026-12-23 18:18Z: same process as the first ten: own
brainstorm with subagents, build it all the way, merge only on Aedan's okay). Form 1 (FOGHORN, FOG BANK, MOTORBOAT, SHIP'S
HORN) stays byte for byte as it is; every new fight gets form 2.

## The idea

The lowest horn in the roster belongs to the smallest boat: **a stubborn little tugboat**. Its ball sits on the deck, its
funnel is the folded silver contrabass clarinet, a big black tyre on its bow is all it fights with. From the first second a
striped tow rope runs from its stern over the far corner post **into a small bank of fog**, and something in there has lights.
Every shove that lands hauls it one step closer. The whole fight asks one question: **what is on the other end of that rope?**

- Twice the wrong thing comes (a sea mine, a kraken), the last time the right one: a ship so big that its bridge was all we saw.
- A tug in a fog sounds "one long, two short": every special opens with that call and with the HEAVE: bow down, stern foaming,
  rope straight as a bar, one jerk a beat, and at each jerk the fog bulges.
- Every big hit is visibly started by the tug: its tyre shoves the mine, its horn makes the kraken let go, its rope brings the
  ship and its tyre shakes the anchor loose.
- Nobody speaks, and nothing is written in the ring.

Five designers (showrunner, sailor, pixel artist, brawler, reed player) worked alone in round 1: all five came back with the
tugboat. Round 2 was votes, kill lists and objections. Dropped: OVERBOARD, MOTORBOAT (tubing), PARALLEL PARKING, SUEZ, ship in
a bottle; the ship's outline in the fog from the start (it gives the ending away: lights only); a wide bank with a sky; a red
funnel ("any boat has one").

**Tune:** "What shall we do with the drunken sailor", a hauling song (traditional), D dorian. A landed shove moves the verse on
one line, a miss repeats it. "Up she rises" belongs to the ship.

**Facts used:** whistle signals: one short = I turn to starboard, two = to port, three = my engines go astern, five = I doubt
what you are doing (COLREGS rule 34); a towing vessel in fog: one long, two short, the towed one: one long, three short (rule
35). From ahead a ship shows green on our left, red on our right, white above; from astern one white light.

## The moves (x = beats from the move's start)

**TUG LIFE**, the standard, one bar. 0: one, two or three short toots, and as many puffs hang over the funnel: one = it will bend to
its right, two = to its left, three = astern. 1: full ahead on a curve, V wake. 2: BOMP: the tyre squashes on the enemy and
pushes it for a beat. 3: the rope is out: TWANG, the tug stops dead, the enemy does not, and flies into the ropes. 3½: the rope pulls the
tug back toward the fog; the lights take their step (0 to 6). *Three toots* (the enemy is between the tug and the post): it
backs up, the slack rope lies round the enemy's feet, full ahead, the loop snaps straight and flips it. A miss: the tug runs out its
rope at nothing and is yanked back. A hard hit while it sails turns it once round (the shove is lost; not two bars running).

**OH BUOY** (LV2, for FOG BANK), 9 beats. 0–2 HEAVE; down the rope slides a jolly red and white buoy with a bell. 3–4: the tug's tyre
bumps it: the cap flies off, *click*, eight steel horns, a lamp with four quarters. A hot potato: every touch lights a quarter (and bends a
horn): tug, enemy, tug, enemy. The fourth: BOOM, a column of water. A beat before, the tug toots three times and backs away. One time
in five the enemy hits it back so hard that it counts twice, and the tug gets it. The second one comes with two quarters lit (7 beats),
later ones with three: it drops straight on the enemy (6 beats).

**SHIP AHOY** (LV3, for MOTORBOAT), 12 beats. 0–2 HEAVE, the fog thickens. 2: something heaves back, the tug is dragged up the ring;
the side lights go out, two big yellow ones come on. 3: they BLINK. 4, 5: an arm slaps down left of the enemy, one right of it, and they stay
down. 6: the third one has it. 7, 8: slammed left, slammed right. 9: held up to two bored eyes over the fog. 10: the tug's horn, far too
big for it: the kraken's eyes go wide, it flings the enemy across the ring into the ropes and is gone. Coming again it skips the slaps (9 beats).

**BIGGER BOAT** (low, once, for SHIP'S HORN), 16 beats. 0–1: five toots. 1–3: HEAVE, all the lights that are missing come on. 3–5: the
answer, far lower: one long, three short. 4–8: the fog splits: the lights were only the bridge. The bow comes over the post and down
the ring, the tug full astern in front of it, black smoke. 8: it touches the enemy at a crawl: *tink*, one spark. 9: the tug gives the
rope one tiny pull. 9–12: "up she rises": the enemy flat on the stem all the way down into the near ropes. 13: the tug's tyre
bumps the hull: boop. 13½: a chain rattles, 14: one of the two anchors, which sat there like eyes, comes down on the enemy: CLANG. A
flap shuts over the hole: the ship has winked. 15: the tug: *peep*. Then the ship backs off and stays behind the post, lit, until the end.

**Win:** the ship sounds its horn over the whole ring; the tug answers with a tiny one. If BIGGER BOAT was never seen, the ship comes in now: the
question is always answered. **Loss:** the rope goes tight the other way and drags the tug, stern first, over the post into the fog; the side
lights go out and one white one stays: a ship from behind.

## Engine (`bf-sim/src/brain/cbclar.rs`, `cbclar/{shove,mine,kraken,liner,tests}.rs`)

Places are ring coordinates (half side 3.0; the post is at (-3, -3); `D` is toward the camera, `U` to the right). A hopper to the
engine; the enemy is only taken and put down in one way, as in the Harp's form. Beats are counted from the fight's first; a special starts on
the first beat of a bar. Events, all with who = the tug's side, `t0` in seconds:

| event | fields after who |
|---|---|
| `kc_pose` 30/s | mode, heading (rad), speed (u/s, below 0: astern), steps, foe (what the enemy does), foe height, foe turn (rad), rope slack 0..1 |
| `kc_toot` | n (1, 2, 3, 5), t0. In a shove 1/2/3 as above; 3 also when the tug backs off before the BOOM; 5 opens BIGGER BOAT, 1 is its peep. The call that opens OH BUOY and SHIP AHOY (one long, two short) has no event of its own: `kcm_start`, `kcf_start` |
| `kc_sail` | t0, t1, code n, side (+1/-1: the side of the enemy it comes from, seen from the post) |
| `kc_bomp` | x, y (front of the tyre), way x, y, hit 0/1. A hit without a push after it: the enemy could not be moved, the tug bounces off |
| `kc_twang` | x, y (the tug), way x, y, hit 0/1 (somebody was on the tyre), steps after. At beat 3; at 2.6 after a miss |
| `kc_loop` | t0, t snap, x, y (middle of the loop). Twice: when it is laid (beat 1), and when it lies still (2.45); between the two it is dragged after the enemy |
| `kc_snap` | x, y (the enemy), way x, y, hit 0/1 |
| `kc_step` | steps after, t (when the lights take it) |
| `kc_spin` | t0, t1 |
| `kc_stop` | (the shove breaks off; if its tyre had touched nobody yet, it is owed on the next free beat) |
| `kcm_start` | t0, visit (0, 1, 2), quarters lit |
| `kcm_glide` | from x, y, to x, y, t0, t1, who sent it (0 rope, 1 tug, 2 enemy, 3 ropes). A straight line at even speed; a new one whenever it bends after the enemy (up to 4 a leg, the same t1). From and to may be the same place: a lob |
| `kcm_touch` | x, y (the mine), by (1 tug, 2 enemy, 3 enemy hard), quarters lit after |
| `kcm_boom` | x, y, on (1 tug, 2 enemy, 3 both, 0 nobody), t when they are down again |
| `kcm_end` | |
| `kcf_start` | t0, visit (0, 1) |
| `kcf_slap` | tip x, y, side (-1/+1), hit 0/1, t |
| `kcf_grab` | x, y, got 0/1 |
| `kcf_slam` | x, y, n (0, 1) |
| `kcf_horn` | x, y (the tug) |
| `kcf_fling` | from x, y, to x, y, t0, t1 |
| `kcf_end` | whole 0/1 |
| `kcs_start` | t0 |
| `kcs_bow` | t0 (beat 4), across (the stem's place on `U`), depth on `D` where it stops first, t of that (beat 8), depth where it stops last, side the tug slips to (-1 left, +1 right) |
| `kcs_tink` | x, y |
| `kcs_pull` | t |
| `kcs_push` | n (0..2), x, y |
| `kcs_boop` | x, y (tyre on the hull) |
| `kcs_anchor` | x, y, side (-1/+1), hit 0/1 |
| `kcs_end` | whole 0/1 (0: nobody ran at it, the ship went by) |

`kc_pose` modes: 0 cruises, 1 toots, 2 sails (or runs on past nobody), 3 pushes, 4 the rope has it back, 5 full astern, 6 ahead with the loop,
7 spins, 8 OH BUOY, 9 SHIP AHOY, 10 BIGGER BOAT, 11 its ball is in somebody else's hands. Foe: 0 its own thing, 1 on the tyre, 2 flying off it,
3 flipped by the rope, 4 in an arm of the kraken, 5 flung by it, 6 blown up by the mine, 7 running at the ship, 8 flat on its stem, 9 under the anchor.

## Picture (`bf-content/src/fighters/contrabass_clarinet/form2/`)

Hard pixels on a canvas, as the Harp's. The tug is a small low-poly solid drawn at its heading, 96 px from tyre to stern, at most
28 px of it before a ball. Fog bank 210 px wide, y 14 to 130, dark pocket behind, pale puffs before, no sky. The steps are lights only:
1 a white one; 2 a second white one over it; 3 green left and red right, 16 px apart; 4 30 px; 5 a row of portholes; 6 46 px and two rows. Only BIGGER
BOAT, or the win, shows steel.
