# The Main Event Remaster (ME1)

Aedan picked ME5, The entrance, on 2026-12-23 and it is the Main Event now. On 2026-12-24 (01:31Z) he added: "Also make ME1".
This is the short design for it. The long one, with the way both were chosen, is
`2026-12-23-main-event-entrance-design.md`; the page it was picked from is https://claude.ai/artifact/FtnMZv18JJogi1ARi9L2Rf.

## What it is

The old Main Event, every part in its old place, and every part drawn again until it is finished. It is an arena of its own
**beside** the new Main Event. In the app: **Main Event Remaster**, the second row of the arena list's mood arenas; in a fight
file `venue = "remaster"`.

What stays from the old one: the camera (pitch 58, distance 27.5, still but for its shake), the ring, the bowl and the round
boards where they stood, the double circle with the star flower, the slanted card that breaks like glass, the health bars
under the ring, left half of the crowd for fighter 1 and right half for fighter 2.

What is new, part by part:

| Part | What it is |
|---|---|
| Crowd | people with faces, hair, arms and clothes in their fighter's colour (the same people as in The entrance), from the front on the far side, from behind on the near side |
| Boards | higher, a frame of metal, a strip of lamps with both names, always whole and never cut by the post; a light runs through them; they flash at specials and say K.O. and who won |
| Ring | a cloth in each fighter's own card pattern with the mood's hem, padded posts with caps, seams, scuffs and stitches in the canvas |
| Floor | mats, planks or marble with a painted line, ten low lamps, a bucket and a bottle at each side |
| Health | a scoreboard at the front of the round boards: both balls as medals at its ends, name, wins and losses, bar, number, the three specials; a line of lamps on top says who is ahead; the winner's half turns to gold |
| Card | both patterns pressed into enamel, a polished edge along the cut, big glass balls, thick letters, plates of cloth and lamps; the balls jump out of it into the ring as it breaks |
| Comment | on the card, then drawn up over the ring on two wires until FIGHT! |
| Words | one family of thick letters. Move names on slanted ribbons of the fighter's cloth from the side; K.O., the winner and the question on a big ribbon over the ring; the count in gold in the ring |
| Last stretch | when one is under a quarter of his health the house lights go down and the lamp over the ring beats like a heart |

## The six moods

Purple, Red hot, Ice blue, Black and gold, Classic boxing, and **Emerald** in the place of The entrance's Winter gala. A mood
changes eleven things: colours, canvas print, cloth hem, floor, board lamps, light, clothes, what people hold, the air, what
falls at the K.O., and the letters.

| Mood | Print | Hem | Floor | Boards | Light | People | Air | K.O. |
|---|---|---|---|---|---|---|---|---|
| Purple | star flower | tassels | mats | lamps | pools | today's clothes, phones | haze | paper, streamers |
| Red hot | sun | flames | mats | neon | beats | summer, small flags | embers | embers, streamers |
| Ice blue | snowflake | icicles | mats | frost | crossed beams | winter, scarves | snow | flakes, streamers |
| Black and gold | laurel | fringe | marble | bulbs | mirror ball | evening dress, sparklers | gold dust | gold leaf |
| Classic boxing | badge | valance | planks | painted | one cone | hats of the thirties | smoke | hats, streamers |
| Emerald | woven clover | half moons | mats | rails | a band that walks up the rows | street clothes, light sticks | fireflies | silver, streamers |

Word for the sixth: `emerald`. Each of the two arenas offers its own six; the other's sixth word on it means Purple.

## Approaches

1. Change The entrance's code so that it can also draw this one. Less code, but both would be tangled for good, and The entrance
   is approved and checked: any slip shows in it.
2. **A module of its own, `ring/remaster/`, that uses The entrance's small tools** (pixels, people, cloth, the crowd's life) and
   has its own hall, boards, scoreboard, card, words. Chosen.
3. Only new colours and textures on the old arena's drawing. Fast, but the mock-up he picked is not that.

## Rules that hold as before

No BALLFIGHT or BF anywhere, no white flashes, the winner is never given away early, nothing zooms on the beat, the request
signs, records in green and red, REMATCH and the series' tag, camera flashes, the crowd takes sides and laughs, the Damage
numbers slider, 30 and 60 fps, words inside TikTok's safe area (20, 96, 340, 500), and right of x 300 none from y 290 down.
Every fighter's effects must read in all six moods. The other arenas, The entrance included, stay the same to the byte.

## My calls

- It is an arena beside the new Main Event and does not replace anything; new fights still start in the Main Event, Purple.
- The camera stands still, so what does not move is painted once and a frame costs no more than The entrance's.
- The scoreboard's words stand between x 62 and 298, so the apps' buttons do not cover them, and end at y 500.
- CALLED IT stands under the winner's ribbon, as in the mock-up.
