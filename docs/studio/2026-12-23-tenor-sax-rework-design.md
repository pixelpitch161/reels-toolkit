# TENOR SAX, form 2: THE GOOSE (Dec 23, 2026)

One of the ten Boxing reworks of Dec 23. No pick rounds: five designers (subagents) drafted fifteen kits, voted twice and refined the winner; the lead
settled what is below. Merging waits for Aedan.

**The idea.** The tenor is the horn that HONKS, so it is a goose. The glass ball is its body, a long white neck comes out of the top, two webbed feet slap
under it. It has one habit: **it takes things off the screen and hits you with them.** First your own damage numbers, then the letters of your name, then
your health bar.

**Rejected.** The orange cat (four of five designers had it, so everybody would; the Bass Drum and the Cello were on "the enemy is a ball" the same day), film
noir, a taxi, an elevator, a night train, a pool shark, a chef, a lumberjack.

**Not the swan** (English Horn): no water, never silent, the ball IS the body, neck level with the floor when it runs, loot in the beak most of the time.
**Not the famous goose game**: no bell, knife, gardener, bow, quotation marks, no reacting solo piano.

## The rules of the standard attack: FINDERS KEEPERS

- **Numbers fall off.** What the goose loses shows as "-34" as always (hits less than 0.4 s apart add up, 1.5 s at most). When that number is done it does not
  fade: it falls to the floor and lies there as a solid thing. At most two lie about, twelve beats each. Over 90 it breaks into two that say what they are.
- **SNAP** (a whole beat): the beak shuts on the minus sign, which is the handle. **STARE**: a full beat, dead still, looking at the enemy. **RUN**, feet slapping.
  **WHACK** (a whole beat): the number breaks on the enemy and costs EXACTLY what it says (the scales, handicaps and guards are divided out). HONK.
- Swings: SLAP (a sideways sweep, forehand and backhand), SPIN (60 and more is too heavy: round twice with it, then it lets go), THROW (the enemy got away for
  three beats). Under 10 it sometimes swallows it and hiccups it out. A 16, 18, 19, 66, 68 or 86 it notices, turns over, and it is a 91, 81, 61, 99, 89 or 98.
- **Two little ones make a bigger one.** After a number under 30 it takes the next one too, if that lies within 2.6 units, and hits with the sum (9 and 14: -23). So an enemy of many
  small hits (CORNET, CLARINET) gets its numbers back as well, and the sum is exact.
- A miss sticks in the floor, one beat of tugging. Really thrown (a heavy knock) it drops its loot, at most every 12 beats. A knock or a daze stops nothing else: it goes on staring
  while it slides. In somebody's arms it lets a pull or a blow go at once, and everything else after a beat and a half.
- **Every third thing is a letter**, until the word is finished, the first by its second or third turn: the beak shuts on the enemy's rim and PULLS; a letter of its NAME comes out of the
  ball on strings of chewing gum, one beat, POP: -15, both fall back, and it is armed with an E. The name on the score board closes up, and stands over the enemy at double size for a
  beat. TRUMPET, RUMPET, RUMPE, RUMP. Every step of the table was read aloud first. Used letters go over the shoulder onto a heap in its corner.
- Nothing on the floor and no letter due: it pulls a number out of the enemy in the same way, and hits with that.
- At FIGHT! the neck shoots over and takes the **F**: "IGHT!". The F is its first weapon.

## MY KIDS! (level 2; roster WALK THE BAR)
Beats: 0 three goslings march out from behind it, see the enemy and fall in love: they follow it in a line, on its exact path. The goose fights on. 4 "!": it has counted
its children. Everything holds for half a beat. Wings, 3.6 units wide. 6 one charge from rope to rope, right through the enemy, -110; if it misses, the ropes throw
it back for a second pass (8). Bumping a gosling (from beat 2) brings her at once. The second time there are five, then eight. From the second time on one gosling stays with
the enemy, in love, to the end.

## DO NOT FEED (level 3; roster SUBTONE)
Beats: 0 a slice of bread flies, 1 flop, on the enemy's head. 1 to 4 one neck rises behind the ropes, then three, eight, twenty, all looking at the bread, turning as the enemy moves; the goose
itself stands still and stares too. 5 nothing moves. 5.5 one crumb falls. 6 to 8 all of them: a heap of white on the enemy, twelve pecks, -120 in all. 8 HONK, all gone. 9 one gosling comes
back for the last crumb: -1. The second time it is a baguette. The sign on the ropes reads DO NOT FEED THE GEESE every time; each time it lacks one more bite.

**Nobody speaks** (the owner, Dec 23, 15:44Z, for every fighter): the first build wrote HONK! and PEEP! over the ring and let the sign talk back. All of that is gone. HONK above is a sound.

## MINE NOW (below a quarter of its health; roster STAGE DIVE)
Beats (of 0.45 s or so): 0 it turns its back and runs to the front rope; the neck goes over the ropes and down to the score board. 2 the beak shuts on the enemy's HEALTH BAR (its inner, empty end). 3 a screw,
3.5 a screw, 4 SPROING. 4.5 and 5 bonk, bonk: too long for the ropes; it turns its head sideways. Then WHACK and WHACK (reach 3 units): each time a lit piece flies off and that piece is the
damage. Then the enemy grabs the other end: the bar stretches, silence, it looks at YOU, and for the first time in its life it lets go: SNAP, rope slam. The bar breaks: the outer half flies home and
hangs crooked on one screw to the end of the video; the other half it catches, and keeps: from then on it does not look for loot any more, it hits with that, every other beat, from further away.
Letters still to go fall off the name at once.
While its back is turned hits count for a third (0.35), nothing knocks it over and no arms get round it. What already holds it when it starts, or a special of theirs, can still pull it off: then
it shakes itself and sets out again (`tn_mine` a second time).

## The numbers in the engine (Dec 23)

Of 100 HP, before the fight's scale; shown is ten times that, here at the usual scale of 0.45. All but the numbers it gives back have dice in them: up to half more or less (`DICE`).

| Hit | HP | shown at 0.45 |
|---|---|---|
| a number it gives back | what it says / 10 | what it says, at any scale, handicap or guard |
| a letter or a number pulled out (`pop`) | 3.5 | -16 |
| a blow with a letter | 5.8 | -26 |
| `ram` | 25.6 | -115 |
| twelve `peck`s, no dice | 2.2 each | -119 in all |
| a blow with the whole bar, two of them | 11.6 | -52 |
| `snap` | 21 | -95 |
| a blow with the half bar | 4.2 | -19 |

Every hit on it counts 1.55 times (`FRAIL`), 0.4 of that while it stands and stares at the bread (`CALM`), 0.35 at the ropes (`BUSY`). Three beats at least between two specials; MINE NOW does
not wait. In whole fights against all 59 others in both corners: MY KIDS! comes in every one, DO NOT FEED in nine of ten, the bar comes off in nearly six of ten; the longest of them take 14, 10 and
19 beats. Outside the specials it lands about four blows in ten seconds and looks for something 8% of the time; the first letter goes 5 to 6 s in; it looks at YOU about twice a fight. Standing still for the bread costs it 6 HP on average, and the
enemy 14.

## Win and loss
**Win:** it takes the O of K.O.; the O drops over its head and hangs round its neck; its heap is its nest, the goslings line up. **Loss:** a pillow's worth of feathers, and the letters fly home into the
name.

## The events (the contract between the engine, the picture and the sound)

All times are fight seconds. `who` is the goose's side. Positions are ring units.

| Event | Fields after `who` |
|---|---|
| `tn_f` | t the beak has the F, t it is back with it |
| `tn_drop` | id, value (as shown), from x, y, to x, y, t it lands, piece (0 whole, 1 and 2 the two halves), t it is gone, first hit's t (the pop-up it was) |
| `tn_gone` | id (crumbles, unused) |
| `tn_reach` | id, x, y, t the beak shuts (the neck stretches for it) |
| `tn_snap` | id, value it has now (the second of two little ones: their sum) |
| `tn_flip` | old value, new value, t it is done |
| `tn_gulp` | value, t it comes out again (the hiccup) |
| `tn_stare` | t it ends, 1 if it looks at YOU |
| `tn_wind` | kind (0 slap, 1 spin, 2 throw, 3 the bar, 4 the hiccup), t of the blow, side (1 from its left, -1 from its right), aim x, y |
| `tn_whack` | kind, hit (0 missed, 1 hit, 2 a shield), x, y, what (0 a number, 1 a letter, 2 the bar), value, side |
| `tn_fly` | what, value, from x, y, to x, y, t it lands |
| `tn_stuck` | x, y, t it is out again |
| `tn_lose` | what, x, y (it is thrown and drops what it has) |
| `tn_bite` | t of the pop, what comes out (0 a number, 1 a letter), the letter or the number as text |
| `tn_pop` | what, text, the name after it, x, y |
| `tn_let` | the pull was broken off |
| `tn_heap` | letter, how many lie there now, t it lands |
| `tn_break` | whatever it was doing stops |
| `tn_kids` | how many, t of the "!", t it is over |
| `tn_peep` | x, y (the enemy bumped a gosling) |
| `tn_bang` | t the charge starts |
| `tn_charge` | from x, y, to x, y, t it ends, pass (1, 2) |
| `tn_ram` | x, y |
| `tn_home` | t the kids are home, how many stay with the enemy |
| `tn_bread` | from x, y, t it lands on the enemy, 0 slice or 1 baguette, t of beat 0 |
| `tn_crumb` | |
| `tn_flood` | t it ends |
| `tn_peck` | which, x, y |
| `tn_scatter` | |
| `tn_last` | x, y (the last crumb) |
| `tn_mine` | the spot x, y, t the beak shuts on the bar (again if something pulled it off) |
| `tn_grab` | |
| `tn_screw` | 1, 2 |
| `tn_rip` | |
| `tn_bonk` | 1, 2 |
| `tn_name` | the name with every letter gone that will go (all at once) |
| `tn_piece` | the enemy's HP before and after (shares of full), x, y |
| `tn_grip` | t it lets go (the enemy has the other end) |
| `tn_look` | t it ends (it looks at YOU) |
| `tn_letgo` | |
| `tn_half` | x, y (the bar breaks; from now on it keeps half) |

Hits: `whack` (sub: the value), `pop`, `ram`, `peck`, `crumb`, `bar`, `snap`.

## Drawing (true size 360 x 640, mock in the brainstorm folder)
White 255,253,246 / 228,228,236 / 172,172,196; orange 255,160,64 / 230,110,30 / 130,56,12; outline 40,30,44. Neck radius 6 at the ball, 4 at the head, lit as one tube, burnt orange strap.
Skull 14 x 13, beak 13 long, eye 4 x 4. A front face for the look at YOU, hidden behind a blink. Feet three-clawed fans 16 x 10 in front of the rim. Wings 130 px across.
Loot keeps the pop-up's face: white digits, rim in the enemy's colour, dark side; the minus is 8 cells long because the beak hides half. Never mirrored: level when running right, upright when
running left, level and readable in every stare.

## Sound
The honk has two syllables ("a-HONK"): a grunt 60 ms before the beat, then it breaks to its octave on the contact frame. Heavier loot sounds lower. Under 20 only air. "Go Tell Aunt Rhody" (1752) runs
through the fight: each stolen letter is one line, and it refuses to finish it.
