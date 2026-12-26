# Alto Sax rework: design

The seventh fighter of the fighter-by-fighter rework, after the Tuba, the Euphonium, the Flute, the French Horn, the
Violin and the Piccolo. Aedan tried a new way for it (2026-12-10 01:28Z): each move started as a big batch of simple
sketch ideas, then a batch of variations on his pick, then real in-game renders of the pick in four themes. Every
move he picked was built as a try-out in the real engine and watched as a fight clip with sound, so this design is
short: it says which try-outs become the real Alto Sax and what changes on the way.

## What the Alto Sax becomes

- **Standard attack: AFTERGLOW (AL10N, second take).** A variation on the spotlight sweep (AA7). Every other beat a
  spotlight runs a lane across the whole ring, and the floor it crossed stays lit as a glass neon tube in the
  Alto's own orchid. Four lanes make the four sides of a box round the enemy (a rope can be a side), then the box
  seals with a flare, square rings of neon and a wall of light. Touching a tube burns and throws them back, so the
  tubes are a fence, and a seal that catches them inside burns hard and stuns. Aedan's steer for the second take:
  "Make all the neon tubes the purple color of the Alto's fighter color. I also think it should try staying away
  from the enemy behind it's afterglow", so its footwork hides behind a lit tube (or the next to light), going
  round the enemy by a corner rather than past it. Picked 2026-12-10 02:49Z.
- **Level 2: CONSTELLATION (AN15P), form 1's OCTAVE KEY.** From the neon sign idea (AS29). Stars come out one at a
  time round the outline of a giant saxophone drawn round the enemy, each stinging as it lights; lines join them,
  and the joined lines are a fence; then the bell lets go a shooting star that lands on them. The canvas turns into
  a planetarium dome. Aedan picked the planetarium look and asked for the sax to stand upright on screen; approved
  06:08Z.
- **Level 3: SATELLITE (AU13S), form 1's ALTISSIMO.** From the ascension idea (AT30). It rises, circles the ring
  high over the ropes with orchid panels and a beacon, pours a white-hot column down on them that chases them,
  burns on every 16th and thumps on every beat, then flies clear and lands with a ring of force. Picked 16:05Z.
- **Low: LAST DANCE (AF19R), form 1's ENCORE.** From the last dance idea (AE30). Below a quarter of its health the
  floor becomes a 6 by 6 disco floor, every tile its own colour, rolling each beat. On each of eight beats a
  pattern lights and every lit tile shoots a column of light; the rise hits and knocks them toward a dark tile, a
  lit tile burns. The Alto hops between dark tiles. Picked 2026-12-11 01:30Z.

## The names

The banners still said form 1's names. The build names the moves after what they are: CONSTELLATION, SATELLITE and
LAST DANCE (`bf_core::roster::shown_move`, from form 2 on; the roster keeps OCTAVE KEY, ALTISSIMO and ENCORE, so
older fights replay as they were). The names are easy to change in one place if Aedan wants others.

## What changes on the way

- The try-out codes and the unpicked looks (lava, laser grid, burnt gold; constellation, fireflies, gold leaf; moon,
  drone, planetarium; light columns, orchid neon, cathedral) are gone. The events still carry the look number the
  try-outs used, so the picture reads them as before.
- **Balance (ground rule 9).** Untuned it won 96% of its K.O. fights. Every damage number is scaled by `TUNE = 0.56`:
  63% (12 seeds 62%), and 71% of its fights end without a K.O. (it hides behind its tubes).
- **Every arena.** The try-outs were made on the original violet canvas. CONSTELLATION's night, SATELLITE's dimmed
  ring and LAST DANCE's darkened floor are made by dimming the floor, and a dark floor (Neon Grid, Rock Festival) had
  nothing to dim. In a venue the night is now a deep blue dome painted on the floor (`PictureCtx::floor_paint`), so
  it reads on every floor; the original arena is unchanged. `ballfight arenas --roster --only "ALTO SAX"` and four
  staged fights pass in all 17 arenas.
