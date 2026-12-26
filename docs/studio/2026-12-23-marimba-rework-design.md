# The Marimba's second form: design

Date: December 23, 2026. One of the second ten Boxing reworks the owner asked for on that day, made like the first ten: no pick rounds, a
brainstorm among subagents (four of them: a marimbist, a fight designer, a video director, a pixel artist), built up to (not through) the
merge. Two rounds; the lead's rulings are marked (L). The Marimba's first form (ricochet mallets, TREMOLO, DEAD STROKE, FIVE OCTAVES) is
frozen and keeps replaying.

## Who it is

**NO PEEKING.** It is at a piñata party. It is blindfolded, it has been spun round until it is dizzy, it holds one enormous mallet, and it is
completely certain that **you are the piñata**. A viewer should say: "It hits whoever it finds, and candy comes out."

- Every whack that lands makes a **paper cone** pop out of the enemy, like a lump in a cartoon. Five cones and the enemy is the famous
  star; the next whack **bursts** it: fourteen sweets.
- A piñata game goes by **turns**, so the list of names on the HUD is the joke: NO PEEKING, YOUR TURN, GRANDMA'S TURN, EVERYBODY'S TURN.
  **Whoever holds the turquoise mallet has the turn**; nothing else is turquoise. The last name is not on the list: when the Marimba wins, it
  is **the Dad's turn**.
- The world is the Marimba's own: the instrument is the national instrument of Guatemala and at home at every party in Chiapas and Oaxaca; its
  only tool is what it always was, a yarn mallet, now as big as itself. What the party sings while somebody swings is a real song that lasts
  exactly one turn.
- **It never speaks**, and nobody at the party does: the owner's rule for every fighter ("I don't want the fighters to 'speak' during their
  attacks or moves"). No bubble, no written line, no sung or shouted word.
- It is certain. After every whack it feels about on the floor for its sweets. Under a corner post there are none. It never finds out.

## Approaches weighed

| | For | Against |
|---|---|---|
| **The piñata party** (built) | the clearest question in the world (will it hit?), every enemy ends up looking different, sweets stay on the floor, four turns for four moves | full pictures: few things at a time |
| The bars as a stair or a bridge | the instrument itself | an instrument's parts as a machine: five fighters do that already |
| The skeleton at the day of the dead | the marimba's most famous film picture | the Sarrusophone is a skeleton |

## The party

- **The Marimba**: the jacaranda ball it always was, a red bandana with cream dots over its eyes (knot and two tails behind), the **mallet**:
  a stick wound with pink, cream and yellow paper, birch near the head, a matte turquoise wool head. The head grows after every burst.
- **The little star**: a real piñata, 48 pixels, hangs over the top corner post from the first frame. Everybody sees it but the Marimba. It is
  pulled up while a move's name is on the screen, so that it covers no letter.
- **The Dad**: orange party shirt, paper hat, camera with a red light. He films from outside the two upper ropes and always steps too close.
  Six states: 0 party, 1 plaster and black eye, 2 neck collar, 3 arm in a sling and a saucepan on his head, 4 crutch, the camera tied to his
  hat, 5 mummy. When he is hit he drops out of sight, **the camera stays up**, and two beats later he rises in the next state.
- **Grandma**: tiny, pink cardigan, handbag, slippers. She never hurries.
- **Forty children** in paper hats, on both sides' colours.
- **Sweets** lie where they fell, twelve at most. An enemy that steps on one slides.

## 1. Standard attack: NO PEEKING (one bar)

It starts on beat 1 or 3 of a bar. `b` counts beats from its start; a landing blow is always on a beat.

| b | what happens |
|---|---|
| 0 | **Spin.** One and a half turns, the head on a circle of 1.8 units, drifting toward the last noise. Whoever is within reach is **clipped** once: 12, shoved along the turn |
| 1 | **Stagger**, dizzy, to where it thinks the enemy is; two pokes (b 1⅓ and 1⅔), one to each side. A poke that touches: **found** |
| 2 | **Wind-up**: the mallet goes back over its head, a shadow lies on the floor and follows its guess (a quarter unit off if it has found the enemy, up to two units if not) and **locks** at 2.5 |
| 3 | **WHACK.** The head falls in a tenth of a second, 1.6 to 2.5 units away. 34, a cone, two sweets, the enemy flies (8.5 units a second, a rope slam 12). Five cones: **BURST**, 95 and fourteen sweets |
| 3.5 | It feels about on the floor for its sweets |

**A miss** leaves the head stuck in the canvas: the next bar begins with two tugs instead of a spin, and it takes a quarter more damage meanwhile.
The next whack is aimed better; and if that one misses too and the enemy is near, it does not stick: it comes round with the back of the mallet
half a beat later. A hit on it of 15 or more while it spins makes it spin on, wider and harder (20). Only a grab, a stun or a really hard blow
ends the bar; when something only carries it along (a wave, a rug), it swings all the same.

What else can happen, in this order: **found by the spin** (whack on 2, backhand on 3) · **too close** (four pats, then straight from above: 24, the
enemy squashed) · **backswing** (the enemy stands behind it: hit by the wind-up, 20, and then it whacks the empty floor) · **the wrong
customer** (its pokes touch a corner post or the Dad: it is certain, and whacks that. The post goes BOING, grows a cone, and a twang runs down
both ropes: 15; the Dad gets his next bandage) · **the rope** (the head sinks into the ropes and comes back round the other way: 26) · **a sweet
underfoot** (it slides across the ring, mallet first: 30) · **four mallets** (the bar after a burst: C, E, G, C, 14 each).

## 2. LV2: YOUR TURN (twelve beats; the second time in a fight six)

For once the bandana comes off: two round eyes. It throws the bandana, which wraps round the enemy's head.

| b | seen |
|---|---|
| 0 | the bandana comes off, two eyes; thrown on ½ |
| 1.5 | it wraps the enemy: 15. The enemy is spun round |
| 2.5 | the mallet flies over and lands in the enemy's hand |
| 3, 4, 5 | the Marimba, all innocence, stamps da-DUM, da-DUM, da-DUM; the blind enemy staggers off to the nearest post |
| 6 | the enemy whacks the **post** |
| 6.5 | and the stick springs back into its face: 28, a cone |
| 7, 8, 9 | da-DUM three times again; the enemy comes for the noise, winds up, swings on 9; the Marimba leans aside |
| 9.5 | nothing. The mallet goes on round, out of sight |
| 10 | **BONK**, from behind, on the back of its own head: 35, a cone |
| 10.5 | bandana and mallet fly home, the mallet by way of the Dad |

Second time (six beats): the wrap on 1.5, stamps on 3, the swing on 4, BONK on 5. **Miss**: the bandana wraps a corner post; the Marimba politely gives
the post the mallet; the post bends, lets go, and the mallet flies at the enemy: 40.

## 3. LV3: GRANDMA'S TURN (eleven beats)

| b | seen |
|---|---|
| 0 | a beam swings in overhead; the shadow of a loop follows the enemy and locks on ½ |
| 1 | caught: it is pulled up and swings there like the real thing |
| 2 | the Marimba's biggest swing of the fight. Somebody pulls the rope: **up it goes, a miss**, and the mallet finds the Dad. The band stops |
| 3, 4 | two slippers under the lowest rope: Grandma shuffles in |
| 5 | she stops and holds out her handbag, without looking. The Marimba takes it |
| 6 | the other hand. It gives her the mallet |
| 7 | she turns round, mallet on her shoulder. The enemy swings left |
| 8 | the enemy swings right. **She waits.** Only the camera's light blinks |
| 9 | **BONK**, with no wind-up at all: 90 and 8 for every cone; all cones fly off; twice round the beam (15 more as it comes by) |
| 10 | the rope snaps: into the far corner, 25. She gives back the mallet, bends down, takes **one** sweet, and shuffles out while they fight on |

**Miss** (the loop comes up empty): she looks at the empty loop for a whole beat, then at her slipper. It flies slowly, round corners, and never
misses: 60.

## 4. Low: EVERYBODY'S TURN (fourteen beats, once)

| b | seen |
|---|---|
| 0 | the bandana goes up: a headband. It sees. For the first time it sees the little star, and leaps at it |
| 1.5 | it hits it with all its might. *Tik.* **One sweet falls out** |
| 2 | a shadow covers the ring: the enormous one comes down |
| 4 | the star is its wrecking ball: a whack on 3½, and the enemy is bowled over: 40 |
| 6 | and back from the other side: 40. It is cracked all over |
| 7.5 | its shadow has followed the enemy and locks |
| 8 | **CRACK**: a mountain of sweets, 8 times 8, and the enemy is under it |
| 9.5 | silence. One last sweet. Every head in the stands turns |
| 10 to 13 | **the children**, over all four ropes: 10 times 10. The ring is swept bare |
| 13 | the enemy lies flat, with shoe prints |

It takes 40% of the damage meanwhile. **Miss**: the mountain lies beside the enemy, and the children run over it all the same (6 times 10). **Afterwards**
it fights with open eyes: a clean whack every two beats, 30, no error.

## The ends

- **It wins: THE DAD'S TURN.** It poses for the camera, the children round it. For the first time the Dad lowers the camera. Grandma holds out
  the mallet to him. He gives the camera to a child. BONK: a cone pops out of the Marimba. The last picture is the child's photo, with a white
  border. (No banner.)
- **It loses**: its ball breaks and sweets pour out. IT was the piñata. The children dive, Grandma takes one, the Dad films, and the bandana sails
  down over the winner's eyes.
- **VS card**: mallet high, facing the wrong way, the little star right behind its back. On the slam it whacks its own panel.

## Music

**The tune is always missing its last note, and the enemy is that note.** NO PEEKING is one line of the Mexican hat dance (the Jarabe Tapatío's
running strain, traditional) a bar: three notes a beat for the spin, the stagger and the wind-up, and the tenth is the WHACK. YOUR TURN is its
da-DUM strain, and the enemy supplies the claps. GRANDMA'S TURN has four slow chords (A minor, G, F, E) and one beat of nothing at all.
EVERYBODY'S TURN begins like the song that is sung at every piñata, stops before its last note, and the children bring La Cucaracha. All in the
fight's key. As it goes on there are more hands (thirds, then bass and chords), never higher notes. A cone buzzes like the gourds of a
charleo marimba. What a sweet's note is worth: at most four a beat.

## Who knows what: the events

All of them are the Marimba's own (`e.who() == Some(k)`). Numbers from `e.i(3)`/`e.f(3)` on. Places are ring units, heights units above the floor,
angles radians in the ring frame, times seconds on the video's clock.

`mb_pose`, 30 a second:

| # | what |
|---|---|
| 3 | what it is doing: 0 idles, 1 NO PEEKING, 2 YOUR TURN, 3 GRANDMA'S TURN, 4 EVERYBODY'S TURN |
| 4, 5, 6 | the mallet's head: x, y, height of its middle |
| 7 | who has the mallet: 0 the Marimba, 1 the enemy, 2 Grandma, 3 it flies, 4 the Marimba, and the head is stuck in the canvas, 5 a corner post |
| 8 | the head's size: 0, 1, 2 (radius 0.45, 0.50, 0.55) |
| 9 | where it looks (angle) |
| 10 | its eyes: 0 the bandana is over them, 1 the bandana is off (away with the enemy), 2 it is a headband |
| 11, 12 | how high the Marimba is, how high the enemy |
| 13 | what is done to the enemy: 0 nothing, 1 it flies, 2 it is spun, blindfolded, 3 it staggers about, blindfolded, 4 it winds up or swings the mallet itself, 5 it hangs, 6 it goes round the beam, 7 it is under the mountain, 8 it lies flat, 9 it is squashed from above, 10 it slides on a sweet |
| 14 | cones on the enemy (0 to 5) |
| 15, 16, 17 | the Dad: x, y, his state (0 to 5) |
| 18 | 1 while he is out of sight |

| event | numbers |
|---|---|
| `mb_bar` | which bar of the fight, its kind (0 spin, 1 tugs, 2 four mallets, 3 open eyes), `t0`, when the whack comes, which way it spins (±1), where the mallet points at the start |
| `mb_clip` | x, y, the way (±1), 1 if it was the wide spin |
| `mb_wide` | (it was hit in its spin and spins on) x, y |
| `mb_poke` | which (0, 1), x, y of the tip, what it touched (0 nothing, 1 the enemy, 2 a post, 3 the Dad) |
| `mb_wind` | x, y where it will land for now, when it lands, what it is (see `mb_whack`), 1 if it has found somebody |
| `mb_lock` | x, y, when it lands |
| `mb_pat` | which (0 to 3), x, y |
| `mb_whack` | x, y, what it hit: 0 the floor, 1 the enemy, 2 the enemy, a burst, 3 a corner post, 4 the Dad, 5 a rope, 6 the enemy, from above, 7 the enemy, with the backswing, 8 the enemy, backhand, 9 the enemy, one of the four mallets, 10 the enemy, with open eyes, 11 the enemy, off the rope, 12 the enemy, sliding on a sweet; then the way x, y |
| `mb_cone` | how many there are now, x, y, on whom (0 the enemy, 1 a post), which corner |
| `mb_burst` | x, y, how many bursts so far, the head's size from now on |
| `mb_sweet` | its number, from x, y, to x, y, which sweet (0 to 9), when it lies there |
| `mb_eaten` | its number, how it went (0 somebody slid on it, 1 too many, 2 the children, 3 Grandma) |
| `mb_slide` | who (0 the Marimba, 1 the enemy), x, y, the way x, y, until when |
| `mb_boing` | which corner (0 top, 1 right, 2 near, 3 left), x, y, 1 if the twang hit |
| `mb_slam` | x, y |
| `mb_feel` | x, y |
| `mb_tug` | which (0, 1), x, y |
| `mb_dad` | his next state, x, y, by what (0 the mallet, 1 the mallet flying home, 2 Grandma's turn, 3 the children), when he rises again |
| `mb_off` | (something broke the bar off) |
| `mba_start` | 0 the long one, 1 the short one |
| `mba_throw` | from x, y, when it arrives, to x, y |
| `mba_wrap` | x, y, 1 the enemy, 0 a post, which corner |
| `mba_give` | from x, y, to x, y, when it arrives |
| `mba_tap` | which stamp (0 to 5), x, y |
| `mba_wind` | when the enemy's swing lands, where x, y |
| `mba_post` | x, y, which corner |
| `mba_face` | x, y |
| `mba_lean` | the way x, y |
| `mba_swing` | when it began, when it lands from behind, from which angle, which way round |
| `mba_bonk` | x, y |
| `mba_bend` | (miss) which corner, when it lets go |
| `mba_spring` | x, y, when it hits |
| `mba_home` | from x, y, when it is there, 1 if by way of the Dad, when at the Dad's |
| `mba_end` | |
| `mbb_start` | |
| `mbb_lock` | x, y, when it is pulled |
| `mbb_caught` / `mbb_empty` | x, y where it hangs from now on (the beam is right above it), its height there, x, y where the loop closed |
| `mbb_whiff` | x, y |
| `mbb_in` | from x, y, to x, y, when she is there |
| `mbb_bag`, `mbb_take`, `mbb_shoulder`, `mbb_waits` | x, y of Grandma |
| `mbb_bonk` | x, y, how many cones |
| `mbb_round` | which (0, 1), when it is round |
| `mbb_snap` | from x, y, to x, y, when it lands |
| `mbb_crash` | x, y |
| `mbb_back` | (she gives the mallet back) x, y |
| `mbb_one` | (she takes one sweet) its number, x, y |
| `mbb_out` | from x, y, to x, y, when she is gone |
| `mbb_look`, `mbb_shoe` | (miss) x, y: she looks at the empty loop; she takes off a slipper |
| `mbb_throw` | x, y |
| `mbb_fly` | 30 a second: the slipper's x, y, height |
| `mbb_slap` | x, y |
| `mbb_end` | (the Marimba fights on; she may still be on her way out) |
| `mbc_start` | |
| `mbc_tik` | x, y of the little star on the floor plan |
| `mbc_down` | when the big one is down |
| `mbc_star` | 30 a second: its x, y, height, 0 whole, 1 cracked, 2 broken |
| `mbc_send` | which (0, 1), from x, y, to x, y, when it is there |
| `mbc_bowl` | which, x, y, 1 if it hit |
| `mbc_lock` | x, y, when it breaks |
| `mbc_crack` | x, y, 1 if the enemy is under it |
| `mbc_drop` | which of the eight, x, y |
| `mbc_hush` | x, y |
| `mbc_kids` | x, y where they are going, when the first are there, when the ring is bare |
| `mbc_tramp` | which, x, y |
| `mbc_bare` | x, y |
| `mbc_end` | |

Kinds of hits: `whack`, `burst`, `clip`, `backswing`, `backhand`, `pat`, `four`, `twang`, `off_rope`, `slider`, `rope_slam`; `wrap`, `own_face`, `own_head`, `post_spring`;
`grandma`, `round`, `corner`, `slipper`; `star`, `sweets`, `stampede`.
