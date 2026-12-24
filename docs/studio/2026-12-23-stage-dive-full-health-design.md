# Stage Dive: the new design

> The repository's copy of the Claude Doc “Stage Dive: the new design” (https://claude.ai/artifact/BMovytKG5hFy2C6SY4mSej), approved by Aedan on 2026-12-23. It replaces the rules of [2026-12-17-stage-dive-design.md](2026-12-17-stage-dive-design.md); that page still holds for everything this one doesn’t change. “You” is Aedan, “my call” is Claude’s.

> On the evening of December 23, after the first videos, Aedan asked for new attacks: “I want to make sure each attack is unique and interesting. [...] Review every fighter and give them all unique attacks. They can be based off of their Boxing counterpart, unless you decide on something more interesting or fit for this mode.” All 196 were redone and approved as a [page](https://claude.ai/artifact/QAiaZYWR33RPoEZnLs2JRc) (“All good”). Sections 2, 3, 5 and 9 are written for the new ones.

Stage Dive becomes a full health fight on a festival stage of any shape. Everyone has 1000 health. One at a time, a fighter walks up to three squares and hits on the big beat with an ability of its own. At zero health the last hit sends it into the crowd, and the last side standing wins.

The codes in brackets are your picks from the four idea pages. “My call” marks what I decided where the picks left a gap, and section 10 lists those calls. What every fighter does is in [stage-dive/moves.csv](stage-dive/moves.csv) (the Moves tab). Aedan approved it on 2026-12-23.

## 1. What stays and what goes

**Stays**, in your words: “Fighters being able to move before attacking. The way the attacks and movements sync to the music. The visuals.”

- The festival at dusk, the LED wall, the crowd, the glass balls with the real instruments and the camera angle.
- Walk, then attack, with every step and every hit on a beat, and music that follows the fight.
- Whoever is knocked out dives into the crowd, so the name still fits. The crowd carries it to its own side, and it watches from there.
- The end shows the winner on the stage, and nothing else.
- No word popups over the stage, no crowd sounds, no camera that bounces to the beat, no higher notes for excitement.
- The desk, Find fights, the fight cards, Episodes and autopilot.

**Goes** (my calls, except the first two):

- Winning by pushing somebody off the edge. Nobody can fall in any more.
- Holding back. Nobody spares anybody, and nobody misses on purpose.
- Best of three. A one on one is one long fight, so the 1000 health has time to matter.
- Hitting your own team-mates. Attacks only hurt the other side.
- The extra fighter for the weaker side. The app evens out the hits instead (section 4).

The old rules are replaced. They don’t stay in the app as a second version.

## 2. A fight

**Kinds of fight** (MX1). You choose the kind when you make a battle.

- **One on one.**
- **Teams** of 2 to 4 a side: the same instrument on every spot, or any mix. Before, mixed teams were pairs only. Both sides have the same number (my calls).
- **Free For All** of 3 to 6, everyone for themselves.

**A turn is one bar** (WM1, TN1): about 2 seconds at 118 bpm.

- The fighter’s ring lights up. It walks 0 to 3 squares, one on each beat, and its hit lands on the big beat, the first one of the next bar.
- Standing still is always fine. Your words: “If a fighter doesn’t want to move, they don’t have to.”
- The Bassoon walks up to 5 squares, two on a beat, right through other fighters. The Octobass is so big that it walks up to 2.
- The sides take turns. Inside a side everybody gets a turn in a fixed order, and whoever is out is skipped. A coin toss decides who starts, and in a Free For All the app draws the order (my call).

**Hits**

- A fighter only swings when somebody is in reach. Otherwise it walks closer or uses a special that needs no target.
- A hit never misses. Only something you can see can stop it, such as a guard, a wall of fog or a brick on the head.
- The main hit lands on the big beat. Some moves lead up to it with small hits on the walking beats, and some play on after it. Every one of those hits is on a note too, down to the quick ones of a drum roll.
- What a move leaves on the stage, such as a marcher or a cobra, acts in other fighters’ turns, also on the beat.
- Hits are as strong in the first bar as in the last (BU1). A little luck makes each one up to 8% stronger or weaker (my call).

**Pushes**

- Many hits also push. A push stops at the edge, at a gap, at a wall or at another fighter (GA1).
- A pull is different. It lifts a fighter over a gap and always sets it down on floor (my call).
- Feet only cross a gap on a bridge. Beams, cannonballs and lightning go over it. What runs along the floor stops there.

**Knocked out.** At zero health the last hit sends a fighter into the crowd, and it is out for good. The last knock-out ends the fight, between 0:49 and 0:53, and it is always a real hit: burning, poison and things on the floor can knock somebody out, but they never end the fight (my call).

## 3. The stages

There are twelve ready shapes and the plain square, and you can build your own (PF1 to PF12, CU1 to CU4).

| Stage | Squares | What it is | Likes it | Struggles there |
| --- | --- | --- | --- | --- |
| The plain square | 6 x 6 | No gaps and no surprises | Ophicleide, Bass Drum, Soprillo Sax | Cello, Piccolo, Bass Trumpet |
| Twin islands (PF1) | 4 x 10 | Your islands, with a bridge on either side | Bass Guitar, Cello, Organ | Turntables, Ophicleide, Trumpet |
| Twin islands, side by side (PF2) | 10 x 4 | Your islands, left against right | Bass Guitar, Cello, Baritone Horn | Turntables, Ophicleide, Soprillo Sax |
| The club (PF3) | 4 x 4 | Everyone is close to everyone | Sub-contrabass Sax, Ophicleide, Mellophone | Cello, Baritone Horn, Piccolo |
| The catwalk (PF4) | 6 x 8 | A square with a long runway into the crowd | Clarinet, Harp, Acoustic Guitar | Trumpet, Cello, English Horn |
| The pit (PF5) | 6 x 6 | A hole in the middle, lit from below | Trumpet, Clarinet, Bass Sax | Cello, Flugelhorn, Bass Trumpet |
| Four corners (PF6) | 7 x 7 | Four islands in a ring, made for a Free For All | Trumpet, Bass Clarinet, Contrabassoon | Bass Guitar, Clarinet, Accordion |
| One bridge (PF7) | 5 x 8 | Two islands and only one way over | Trombone, Bari Sax, Acoustic Guitar | Trumpet, Soprillo Sax, Bass Guitar |
| Four lookouts (PF8) | 8 x 8 | A middle with four small balconies | Ukulele, Trumpet, Bass Trumpet | Bass Guitar, Organ, Baritone Horn |
| The S-bend (PF9) | 6 x 8 | One long way round two gaps | Cello, Piccolo, Bass Guitar | Accordion, Acoustic Guitar, Harp |
| Stepping stones (PF10) | 8 x 8 | Nine little islands joined by planks | Cello, Piccolo, Soprano Sax | Accordion, Baritone Horn, Clarinet |
| The big field (PF11) | 7 x 10 | Room to run, and far shots | Baritone Horn, Bass Guitar, Euphonium | Bass Clarinet, Bass Sax, Ukulele |
| The alley (PF12) | 3 x 10 | Three squares wide, so everyone stands in a row | Baritone Horn, Bass Guitar, Synth | Bari Sax, Acoustic Guitar, Trombone |

“Likes it” is from the test fights of the finished engine, one on one, with all of its own strength evened out. The desk shows it for the fighters you pick.

**Your own stages.** The builder from the idea page becomes part of the desk.

- **Paint** squares as floor, bridge or gap. A mirror keeps both sides equal, and you save a stage under a name.
- **Plus and minus** change the islands, the width, the depth, the gaps and the bridges.
- **Surprise me** rolls a new stage that is the same for both sides. You can also have it roll one for every new fight.
- A stage can be up to 8 squares wide and 12 deep, or 10 wide when it is at most 5 deep. Everyone must be able to reach everyone, with at least 5 squares of floor for every 2 fighters. On the ready shapes only the club is too small for 4 v 4.
- The app tests each new stage and says when it is unfair, too slow or too small for the fight.

**Where everybody starts.** Each side starts on its own end, in a Line, a Wall or an Arrow, by the dice, or where you drag them. On an odd shape the formations take the nearest floor. In a Free For All everyone starts as far apart as the stage allows.

**If you don’t choose a stage**, it is the plain square, sized by the number of fighters as before: 5 x 5 for two, 6 x 6 for up to four, 7 x 7 for more. Autopilot rolls a ready shape that fits, and never the same one twice in a row (my call).

**Speaker towers later.** The rules already know things that stand on a square, belong to a side and can break. Towers can join without starting over.

## 4. Fair, and on time

Three dials keep a fight fair and on time. The first is set once. The other two the app turns itself, with test fights of exactly this match-up on exactly this stage.

1. **Even:** every fighter has its own hit strength, so that over all stages and opponents everybody wins its fair share: half in one on one and in teams, one in four in a Free For All of four.
2. **Home** (AD3): a stage may help the side it suits, up to about 60 wins out of 100. Only beyond that does the other side hit harder, until it is 60. The desk shows who the stage likes before you render.
3. **Pace:** everybody’s hits together, so that a normal fight ends when the video needs it. The first test game set this for each stage only. A few match-ups, such as Drums against Harp on the club, then never ended on time, so it has to be set for each match-up too.

Then **Find fights** keeps a fight only when:

- the last knock-out lands between 0:49 and 0:53;
- everybody lands a hit before it goes out;
- each side shows an LV2 and an LV3. In a Free For All it is enough that somebody does.

With the dials set, 67 of 100 test fights in the finished engine pass all three one on one, and 24 of 100 in a 3 v 3. In the old version, 1 to 7 in 100 ended on time at all.

**When it doesn’t work out.** If a fight can’t be made fair or on time on a stage, the desk says why in one line and offers a stage where it works. Autopilot takes that one by itself.

**Close fights and stomps.** These fights are close by nature: the winners usually end with 7 to 9% of their health. A stomp, where they keep a quarter or more, is about 1 in 23 in a 3 v 3 and hardly ever happens one on one. Both are kept, and each has its own tag.

## 5. Attacks and specials

Every fighter has its own small world: the Trumpet is a king, the Tuba a chef, the Contrabassoon a plumber, the Flute a snake charmer. From it come four tricks that nobody else has: an ability and an LV2, LV3 and LOW, listed in the Moves tab. A special is never just the ability again, twice or bigger.

- **LV2** comes from 0:12 and **LV3** from 0:24, whatever the tempo. Each comes back after three of that fighter’s turns.
- **LOW** comes once, when the fighter is down to 300 health.
- After an LV2 or LV3, that side’s next turn is a normal ability, so every special gets its moment. LOW may always come.
- **What stays on the stage** is part of many attacks: a marcher who walks up and hits, a cobra in its basket that bites whoever comes near, a cloud of fog, a wall of brooms. Most of it stays for two rounds and only hurts the other side. A hole in the floor never cuts the stage in two for good (my call).
- **What sits on a fighter** is always something you can see: a brick on its head, a knot in its trunk, a sticker, a spotlight. No words and no signs say what is going on with it. When the thing is gone, so is the effect.
- When a fighter misses its turn, the next one goes at once. The music never waits.
- Whatever an attack does, it has to work on every stage, the narrow ones and your own too.

## 6. The picture

- **The camera** fits the whole stage, whatever its shape. It leans toward the fighter that is moving, a bit closer on big stages so nobody looks tiny, and pulls back for the big specials. It pushes in when somebody lands in the crowd, and closes in on the winner at the end, where the crowd carries off anyone who would lie in that picture. It never moves to the beat.
- **A pit**, a gap with the stage all round it, has no crowd. Fog drifts in it, and floor lamps shine up through it on the beat (your note on the first videos, December 23). People stand only in the gaps that are open to the field.
- **On screen:** a health bar over every ball, the damage numbers, and the top bar with a token for everyone and its LV2, LV3 and LOW. A token turns red at 300 health and goes dark when its fighter is out. Four dots count the beats of a turn.
- **Only the fighter whose turn it is** shows where it aims. Things that wait, such as a kettle or the pool of STILL WATER, show their squares.
- **A special** puts its name on the LED wall and on the side banner.
- **The first and last seconds** stay as they are: the line-up card, everyone flies to their squares, and at the end K.O. on a gold wall, the winner up close and the team photo.

## 7. The music

- The band plays the theme you chose. Only the fighter whose turn it is plays its tune. The notes walk with its steps and land with its hit.
- A special stops the band while the fighter walks, and the band crashes back in on the hit.
- Whoever is knocked out plays one falling note of its own.
- The last few turns get cooler riffs. They don’t get busier or higher.
- The end is a tape stop, two bars of victory by the whole winning side, and the loop.

## 8. The desk

- **Mode row:** Boxing, Bar Fight, Stage Dive.
- **Match row:** one line sums it up, such as “Teams 3 v 3 · The big field · likes Euphonium”. A click opens the sheet with the kind of fight, the fighters, the stage and a big map where you drag anyone to another square.
- **Stage menu:** small pictures of the ready shapes and your own stages, with the builder and Surprise me next to it.
- **Fight cards and tags:** Comeback, Photo finish, Back and forth and Last-second swing work as in boxing. New ones are One against many (somebody wins alone against two or more), Double knock-out and Stomp.
- **Requests:** a comment can also ask for a stage, such as “Tuba vs Flute on the twin islands”.
- **Autopilot:** each row keeps its switch for the game, with the kind of fight and the stage on it.
- **Not in Stage Dive yet:** the Mic and your ten newest fighters are greyed out until you ask for them.

## 9. Numbers

A turn is one bar at any tempo, so a faster song has more turns and each hit is a little weaker.

| Song | A turn | The last knock-out comes on turn |
| --- | --- | --- |
| 94 bpm | 2.5 s | 19 |
| 106 bpm | 2.3 s | 21 to 22 |
| 118 bpm | 2.0 s | 24 to 25 |
| 130 bpm | 1.8 s | 26 to 27 |
| 142 bpm | 1.7 s | 28 to 30 |
| 157 bpm | 1.5 s | 32 to 33 |
| 173 bpm | 1.4 s | 35 to 37 |

- The video stays 61 seconds, 1080 by 1920, at 30 or 60 frames a second.
- Health is 1000 for everybody. In a one on one a normal attack takes about 70. In a 3 v 3 it takes about 200 from everyone it hits together, because there are three times as many fighters to beat in the same time.
- Sizes come from the real instruments: 13 light, 19 medium and 17 heavy (the Moves tab shows them). They don’t change a fight.
- In the test fights: about 12 specials a fight, 92 of 100 turns land a hit or a special, and the side that was behind halfway wins 43 of 100.

## 10. My calls, please check

- One on one is one long fight, not best of three.
- Mixed teams can have up to four different fighters a side.
- Both sides have the same number of fighters.
- Attacks never hurt your own team.
- Everybody on a side gets a turn in a fixed order, so nobody stands around for the whole fight.
- A turn is one bar at every tempo. The old version took two.
- The planks on Stepping stones, because you picked bridges only.
- A pull lifts a fighter over a gap. A push stops there.
- The last knock-out is always a real hit, never burning or poison.
- After an LV2 or LV3 that side’s next turn is a normal ability.
- What an attack leaves on the stage mostly stays for two rounds.
- A hole never cuts the stage in two for good.
- 8% of luck in every hit.
- The plain square is the stage if you don’t choose one, and autopilot rolls a ready shape.
- The old pushing rules leave the app.
- The new tags One against many, Double knock-out and Stomp.

## 11. Not in this build

- Speaker towers, raised squares, floor pedals and stages that change during a fight.
- Uneven sides, such as one Tuba against three Flutes.
- Moves for the Mic and the ten newest fighters.
- Anything that changes Boxing or Bar Fight.

## 12. For the build

- **How:** I build on the first version (branch claude/project-thread-9b3qp5, PR #126), because its picture, music and desk are what you like. The match rules, the fighters’ brains, the balance and the stage drawing get rewritten. Starting from zero would throw the look away, and keeping both sets of rules would double every test.
- **The source of every rule** is the engine, `studio/crates/bf-dive`: each fighter’s file holds its four moves with their numbers and their texts, and `studio/crates/bf-dive-art` draws them. The Moves tab and [stage-dive/moves.csv](stage-dive/moves.csv) say the same in words, and a test compares them. How it all hangs together is in [HANDOFF.md](HANDOFF.md).
- **Clock times are seconds**, the same at every tempo.
- **Same seed, same fight:** the search, the preview and the finished video always play the same fight.
- **Every render check** passes or fixes itself, as today. New ones make sure that every step and hit is on the beat and that the K.O. is on time.
- **Left to the builder:** the exact hit numbers after tuning in the real engine, how far ahead the brains look, the limits of the tags and the camera’s easing.
- **Install:** only when you ask.

## The pages this comes from

- [New Stage Dive rules](https://claude.ai/artifact/BxkyMSQRn7zwPaNeFHh2Lt): you picked MX1, with room for speaker towers later.
- [Stage shapes](https://claude.ai/artifact/7RiTuzwNy2U9hbt6MSjtZi): PF1 to PF12, CU1 to CU4, GA1, AD3, SC1 and SC2.
- [Stage Dive turns](https://claude.ai/artifact/6ds2XyJpELKb5Lq6HA7EUF): WM1, TN1 and BU1, and nobody has to move.
- [Stage Dive abilities](https://claude.ai/artifact/BBwRdDXpEaHpBXSjaTXnaK): the first set of moves, no longer in the game.
- [Stage Dive new attacks](https://claude.ai/artifact/QAiaZYWR33RPoEZnLs2JRc): the 196 moves of now. You said “All good” to all of them.
- [The first version’s design](https://claude.ai/artifact/4mXG3h4kR2XjERxNAgfRtw): still right for everything this page doesn’t change.
