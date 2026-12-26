# BASS DRUM, second form: design (Dec 23, 2026)

Aedan asked for ten reworks at once, each designed by its own thread with subagents and built up to (not including) the merge. Four
designers (a brawler, a drummer, a pixel animator, a showrunner) wrote kits, criticised each other's and drew them; a critic judged the
result as a viewer on a phone and as the engine's keeper. This is what came out. Boxing only. Form 1 (the STEAMROLLER) stays as it is.

**One idea: in a drum kit the bass drum is the KICK drum. So it kicks, and the enemy is the ball.** It is the best and the most annoying
footballer alive: a great shot that falls over when nobody touches it. **Law: the smaller the touch, the bigger the scream; when it is
really hurt, not a sound.** A bass drum on two striped legs with orange boots, white gloves, and a face on its skin. A goal stands on one of the far
ropes all fight, and a score board (its goals, and nil) over the ring. Name, gunmetal colour and model stay.

Facts used: the bass drum of a drum kit is the kick drum (Wikipedia, Bass drum). In Mozart's day one hand had a mallet for the strong beats, the
other a bundle of twigs for the weak ones (Wikipedia, Rute): the beater plays the player, the twigs play the stands. Manolo "el del Bombo" took his
bass drum to ten World Cups (FIFA). Diving and taking the shirt off are a yellow card each, two yellows a red (FA, Law 12).

## The moves (beats)

### Standard: KICK DRUM. "Tip-tap, DOOM, KICK!"
- It traps the enemy: a TAP of the boot from 2.15 away, a SLIDE (bends after them, 1.5 beats at most) from 5.2. They go to a spot in front of the goal, it to its place behind them.
- DOOM: the foot beside the ball, a beat; the enemy stands dazed, but its weapon goes on. Hurt it by 4 or more then, and it kicks AIR, whirls round and sits down. The enemy may
  step aside, too (14%), but never on the first kick, nor after a miss.
- KICK, everything stands still for 0.1 s. A beat later the answer, a throw of the dice made with the trap:
  - GOAL: the net holds them for 1.25 beats and spits them out; the crowd claps the score; it slides on its knees. The goal changes ends.
  - POST: CLANG (0.24 s), they come back over its head: a BICYCLE kick, always in; or, one time in three, BONK, on its head.
  - WIDE: into the ropes beside it. Hands on its head.
- The first kick of a fight is a goal; never two misses running (unless the enemy spoils one). After two goals running a miss is likelier.
- Dice: spot, aim, answer, and 40% (`SWING`) more or less on every hit, so that Auto-balance has something to work with.

### LV2: FOUL PLAY
0: something touches it, ever so lightly, or nothing does. 0.5: it goes down, clutches its shin, rolls over the ring and cries two fountains of tears, a gush on every beat, each higher than the last, into a puddle.
3.75: it lies still, opens one eye. 4: the referee, a mole with thick glasses, comes up out of the canvas beside the ENEMY. 4.75: a card taller than the referee. 6: it topples: SLAP. 6.75: the
drum hops up, perfectly fine. The first card is yellow, the second red, twice as big and heavier. Only the card hurts. While it acts, hits on it are worth less (`GUARD` 0.65): half of what hurts it is only acted.

### LV3: DRUM HEAD
1: it chips them straight up out of the picture. 1.5: a shadow grows on the floor; it strolls over, hands behind its back. 3, 3.5: tok, tok, its boot. 4.25: one step to the side, a look up. 5: BOOM,
with its drum head. 5.75: SPLAT, flat on the inside of your screen, which cracks. 6.75: they slide down it, squeaking. 7.5: they drop off. 8: they land.

### LOW: SUDDEN DEATH (under 250 HP)
0: it falls over, nobody was near. 1: three whistles, and an arrow hops over the spot. 2: grass rolls out and takes the enemy to the spot; the goal is the big one. 4: the drum stands outside the ropes and stares. 4.5, 5.25, 6: with every
stroke the boot is bigger, at last as long as the ring is wide, and gold. 8: DOOM. 9: the boot is at the ball, and for a whole beat there is no sound at all. 10: gone, through the net, over the
stands, a twinkle. 10.5: the word writes itself with a hole in it: GOOO AL. 13: the enemy falls out of the sky into the hole: it is the O. 14.75: the letters fall.
No hit before the O ends a fight (`land_light`).

## Around the fight
- VS card: a striped leg swings in over its half, and the boot kicks the VS as it slams.
- Countdown: 3, the goal lands on the ropes; 2, it falls over with nobody near it, in tears; 1, it lies there, one eye open; FIGHT!, up, perfectly fine.
- It never speaks (Aedan, Dec 23): no word is drawn that somebody says, and no sound is a voice. GOOOAL is the one word that stays, at his wish;
  KICK DRUM is the move's name on its side's banner, once, at the first kick.
- Win: it tears its shirt off (its skin); under it a yellow one with the referee in a big heart. It whirls the skin, falls over, the skin lands on it; and it goes on falling over while there is time.
- Loss: for once it is really hurt: on its back, not a sound. The referee books it for diving. Much later a boot falls off.

## Rules between the moves
- One special at a time, four beats between two (`BREATH`); a special that is due holds up a kick for one beat only (`HOPES`). Specials wait for its first goal (or two kicks). FOUL PLAY lets DRUM HEAD go
  first when it is that one's turn (`TURNS` 24 beats at most).
- Whoever it takes along is on a `Leg` (from, to, when, how high): `Ball::carried`, put there after every step. An enemy whose own weapon moves its feet has a weapon that sleeps meanwhile.
- A hold by the enemy: before the whistle it goes on crying there and the rest waits (9 beats at most); after it the card falls all the same. The standard attack is dropped.
- In SUDDEN DEATH it stands outside the ropes at (0, 3.7), and a hit on it counts a quarter.

## Events
All start with `bd`; the lists with their fields stand at the top of `brain/bdrum.rs`, `foul.rs`, `head.rs`, `penalty.rs`. Hit kinds: `trap`, `kick`, `net`, `post`, `wide`, `bicycle`, `bonk` (the enemy's), `card`, `chip`,
`header`, `splat`, `drop`, `penalty`, `the_o`.

## Sound
`sound_form2.rs`, on the voice it has. Every stroke of the groove stands alone: it rings for its time, then a hand is laid on the skin; only the BOOM and the O ring freely.
- Five drums: the first for the touches, one lower with every goal, the deepest for SUDDEN DEATH.
- A phone cannot play a bass drum: every stroke has a slap of felt (1.1 to 4.2 kHz) and a knock at 210 Hz over it.
- A scene is a skin struck and let go slack at once (its note bends down, wobbling) and drops that rain on the canvas; nothing in it is a voice. The whistle has a pea in it, the net is twigs dragged over the skin, the post a steel tube, a card one dead flat smack.
- The band makes room (`give_way`): down to half under the scenes and the grass, nearly nothing before the card and the BOOM, and nobody at all while the giant boot is at the ball.

## Balance
`TUNE` 2.0 (all its damage), `FRAIL` 2.9 (a hit on it counts that many times). `ballfight pairs --only "BASS DRUM" --dmg 0.45 --seeds 8`: 60%, none without a K.O., the K.O. at 36 s on average.
TROMBONE, ALTO SAX and FLUTE beat it nearly every time, many starters never do. Auto-balance evened nine of the ten most one-sided pairs it was tried on to 44 to 54%, SOUSAPHONE to 64%.
