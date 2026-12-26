# BASS SAX fighter: design

Aedan asked (2026-12-02) for three new fighters brainstormed side by side: BASS SAX, OPHICLEIDE and BARITONE HORN,
each in its own thread. For the BASS SAX three move sets were drawn as animated loops against the target dummy
(https://claude.ai/artifact/BqWumUDKh8PgAx4udVz1w7, source `/mnt/project-files/ballfight-studio/bass-sax/`) and
Aedan picked **A, Pinball** (2026-12-02 01:28Z). He named no colour, so the recommended one, midnight blue, is used,
lifted a little so it reads on the HP bar (my call, said in the thread).

Process rules that apply: made from scratch (Rust is the source of truth, no Python kit reference); once this design
is approved, build it through to a merge into the build branch `claude/project-thread-h102zt` without stopping; do
not install; a lenient balance check (fights auto-balance by handicap and seed); the model is made on Aedan's PC from
real web photos; Engine 1 look only, built to the 1.9.0 bold standard (shared S1 to S12, side banners);
`bold.rs` takes its numbers in `setup_as` (`bold::Nums`); tests run only on Aedan's PC through `PC-Tests:` lines.

## Why Pinball

A bass sax has the biggest key pads of any saxophone: brass lids as wide as a palm, each held up by a spring. They
become pinball bumpers. The fighter scatters them round the ring and the enemy gets bounced from one to the next.
What should make it fun to watch is the **chain**: pop, pop, pop, each one louder, brighter and a note higher.

## Approaches considered

- **Pinball** (picked): pad bumpers, key-lever flippers, pearl-button multiball, a tilting table. Built straight from
  the instrument's parts. Nearest fighters today are CONTRABASSOON (pipes in the ring) and TIMPANI (kettles in the
  ring), but those are only bumped into; bumpers kick back, light up and chain.
- The Flying Saxophones: the smaller saxophones stacked on its shoulders as an acrobat tower that topples on the
  enemy. Funniest of the three, but a tower is a long reach attack, close to what many fighters already do.
- Big Breath: slow soap bubbles that lift the enemy and pop. Gentlest, and its catch is close to TUBA's swallow.

Kept clear of the two sibling fighters: no lids with holes, levers that blast air upward or anything that trails the
ball's own path (OPHICLEIDE), no note ribbons, chord triangles or partner balls (BARITONE HORN).

## The fighter

- Name `BASS SAX`, family Woodwinds, colour **midnight blue**: `color` rgb(48, 64, 112), `dark` rgb(24, 28, 84).
  The page showed (24, 28, 84) as the main colour, but the HUD fills the HP bar with `color` on a well of
  (40, 30, 52) and tints the name with it, and that dark a blue would vanish there. So the true midnight is the
  `dark` and the main colour is the same blue lifted to OCTOBASS's lightness. Its nearest fighters are BASS CLARINET
  and CONTRABASS (CIELAB distance about 29). If the first frames on the PC still read badly, lift it further by
  eye; the fallback is signal red (252, 0, 0), the freest colour by the numbers. OPHICLEIDE has tarnished brass
  (120, 104, 0) and BARITONE HORN wine (100, 8, 64), agreed between the three threads.
- Model: a B flat bass saxophone built from web photos on Aedan's PC: the long straight body, the extra loop of
  tube folded over the top, the upturned bell reaching nearly to the top loop, the very large pad cups, the pearl
  touch pieces, the floor peg. `bf-content/data/models/BASS SAX.json`, generator
  `studio/scripts/models/bass_sax_model.py`, notes and photo list in `studio/reference/models/bass_sax/`.
- Pitched. Register MIDI 32 to 58 (its real lowest note is concert A flat 1, about 52 Hz). Idiom `honk` (BARI SAX's),
  unless a two-beat slap-tongue bass idiom is quick to add (builder's call).
- Starter pairing BASS SAX v TUBA (the two rivals for the bass chair of a 1920s dance band), home theme `hot_jazz`.

## Weapon: PAD BUMPERS (new kind `bumpers`)

Every `every` beats (a haste divides it) a bass sax that is not stunned tosses one pad. It lands `air16` sixteenths
later, `ahead` ball radii in front of the enemy along the enemy's heading, moved inside the ropes and at least `gap`
from every other bumper and from both balls (so a pad never lands under a ball). Once landed it is a round
bumper of radius `r` that only the enemy touches; the owner rolls over its own bumpers freely.

- **Pop.** An enemy that touches a live bumper is hit for `dmg` and knocked (`Fight::knock`, strength `kick`) along
  the line from the bumper's centre through the enemy, bent by up to `aim` degrees toward the nearest other live
  bumper, so chains happen often. A bumper then sleeps for `cool` seconds.
- **Chain.** A pop within `chain_t` seconds of the last pop continues the chain. Pop number n of a chain does
  `dmg` x (1 + `chain_k` x (n - 1)), with n counted up to `chain_max`.
- **Grow.** The bass sax keeps `n0` bumpers at first. When a chain of `chain_min` or more pops ends, it keeps one
  more, up to `n_max`. Tossing one more than it keeps removes the oldest.

Events `bumper_toss` (owner; id, from, to, landing time), `bumper` (owner; id, x, y, r), `bumper_off` (owner; id),
`bumper_pop` (owner; id, chain number, x, y), `bumper_grow` (owner; kept). Hits of kind `bumper` (sub-number: the
chain number). Recorded per frame as `BUMPERS`: each pad in the air or on the floor with its place, radius, whether
it sleeps, and the time of its last pop, so the look and the part read the same thing. Nothing draws from the
generator, so a fight without a bass sax is unchanged.

## Abilities

- **FLIPPERS** (`flippers`, unlock 1, every `every_bars` bars): for `dur_beats` beats two long key levers are hinged
  on the two ropes that meet at the corner nearest the enemy, `inset` along each rope from the corner, pointing at
  each other like a pinball table's flippers. While they are up the table **drains**: the enemy's heading is bent
  steadily toward that corner (`drain`). On every beat both levers flip up through `sweep` degrees; an enemy inside
  a lever's sweep is hit once for `dmg` and knocked (`knock`) toward the nearest live bumper, or the ring's centre
  when there is none. So the loop is: drift down, batted up into the bumpers, drift down again. Events `flippers`
  (owner; corner, until, the two hinges), `flip` (owner; number); hit kind `flipper`. Recorded as `FLIPPERS`
  (each lever's hinge, length and angle).
- **MULTIBALL** (`multiball`, unlock 2, every `every_bars` bars): three pearl key buttons fire from the bell,
  `gap16` sixteenths apart, fanned `fan` degrees round the line to the enemy, at `speed`, and live `dur_beats`
  beats. A pearl bounces off the ropes, off the owner's bumpers (each such bounce multiplies its speed by `boost`,
  up to `speed_max`, and lights the bumper; no damage) and off the enemy (a sting of `dmg` and a small knock
  `knock`, then it will not sting again for `cool` seconds). Events `multiball` (owner; until), `pearl` (owner;
  index), `pearl_bounce` (owner; index, what it hit, x, y); hit kind `pearl`. Recorded as `PEARLS` (each pearl's
  place and velocity).
- **TILT** (`tilt`, below 25 HP): the bass sax plants its floor peg and honks for `tele_beats` beats; from then to
  the end of the move it cannot be knocked. **Downhill** is the direction from the enemy to the corner of the ring
  farthest from the enemy at that moment, so there is always a long run (the ring is 10 ball radii across, so at
  least 7). During the wind-up **every pad hops into a lane**, the ones already in the ring included, and pads are
  added until `n_max` are down: spread evenly from `lane0` in front of the enemy to `lane_end` short of the
  corner, stepped `zig` to alternate sides, and nudged along the lane off the bass sax if it stands there. Then the
  table tips for `dur_beats` beats: the enemy's heading is bent hard downhill (`slide`) and it speeds up. Every
  bumper it meets pops it on down the slope, bent toward the next pad downhill (each bumper once, the chain rule
  with the cap lifted to `tilt_chain_max`). When it reaches the downhill ropes, or the beats run out, the ring
  slams level: `slam_dmg`, a knock back toward the centre and a stun of `stun_beats`. Afterwards the pads stay
  where they are and the number kept goes back to what it was (the oldest extras close). Events `tilt_start`
  (owner; downhill direction, until), `tilt_slam` (owner; x, y); hit kinds `bumper` and `tilt`.

Starting numbers, to be settled by the lenient check (40 quick fights against a few opponents and the target dummy):
`every` 2, `air16` 2, `ahead` 2.5, `gap` 2.2 ball radii, `r` 0.55 ball radii, `dmg` 1.2, `kick` 1.6, `aim` 35,
`cool` 0.35, `chain_t` 1.2, `chain_k` 0.5, `chain_max` 4, `chain_min` 2, `n0` 2, `n_max` 5; FLIPPERS `dur_beats` 8,
`inset` 0.3 of a rope, lever length 2.4 ball radii, `sweep` 70, `drain` 1.2, `dmg` 2.5, `knock` 1.8, `every_bars` 5;
MULTIBALL `gap16` 2, `fan` 24, `speed` 1.6 x the shared speed, `boost` 1.14, `speed_max` 2.6, `dur_beats` 8,
`dmg` 0.9, `knock` 0.3, `cool` 0.4, `every_bars` 6; TILT `tele_beats` 1, `dur_beats` 4, `lane0` 1.8, `lane_end` 1.2, `zig` 0.7,
`slide` 3.0, `tilt_chain_max` 6, `slam_dmg` 6, `stun_beats` 1. A full TILT should land about 12 to 15 HP, like the
other low-HP moves.

## Look

One look with a classic branch (plain shapes, no extras) and the bold branch that every app fight uses. Bold:

- **Bumpers** lie flat on the floor (the camera would hide a tilted lid): dark outline, brass rim, pale centre disc,
  a short spring skirt, a soft shadow. S3: a target ring on the floor where a tossed pad will land, and the pad
  seen flying with its shadow. On a pop the bumper flashes white-gold and throws a ring, the enemy stops for a
  blink where it touched (S1) and the shared hit pop grows with the chain (S4). The chain count shows over the pop
  as gold pips (digits if the toolkit has them). A sleeping bumper is dimmed. S11 pop on the ball when it keeps one
  more. S10: the ropes bow when a chain rattles the enemy into them.
- **FLIPPERS**: two brass key levers with a pearl touch piece at the tip, drawn over the ropes; a pale arc on the
  floor shows their reach before the first flip (S3); a flip holds on contact for three frames (S1); a draining
  ring round the corner shows the time left (S12); faint chevrons on the floor point toward the corner while the
  table drains.
- **MULTIBALL**: three pearl-white balls with short white trails, loaded at the bell with a glint before they fire
  (S3); trails lengthen as they speed up (S6); every bumper they strike lights; the ball's ring shows the time
  left (S12).
- **TILT**: the low-HP spotlight and the big name come by themselves (S7). The floor is shaded dark uphill and
  light downhill with chevrons running downhill, the low-side ropes sag, a peg mark is planted under the bass sax.
  If a small roll of the whole ring picture in `after_grade` reads well and leaves the banners alone, add it;
  otherwise the shading and arrows carry it. The slam is a heavy shake, a Quake wave and a red TILT blink.
- Knock-out shards: pad cups, pearls and springs.
- **VS-card panel** `panels::bass_sax`: rows of round pads seen from above, like a pinball table, in midnight blue
  with brass rings.
- Card text: never the lone word of the retired fighter; write "saxophone" in sentences.

## Sound

- Voice: a bass saxophone built from how it works (a big single reed on a long, wide brass cone): BARI SAX's voice
  module is the template, a fourth lower, darker, with more breath and a slower, fatter attack. The build branch
  has no technique interface yet (it lives on the Voice Engine 2 branch, PR #29), so the fighter ships with today's
  voice system and nothing here waits on that branch. The builder messages the Voice Engine 2 thread once, when
  the fighter merges, that BASS SAX joins the reeds family and must get every technique there: slap tongue, growl, flutter tongue, breathy
  subtone, honks, key clacks, overtones, split notes, vibrato, scoops, falls, bends, circular breathing.
- Moves (made in the fighter's own `sound.rs`, as the other fighters do): a key clack on a toss and a soft thunk on landing; every pop is a slap-tongue pop, each pop of a chain the
  next scale note up in the theme's key; FLIPPERS a lever clack on each beat and a short honk when it bats;
  MULTIBALL light pearl ticks and a ding from each bumper struck; TILT one long low growling honk that bends down
  while the table tips, cut off by the slam's thud.
- Personality motifs (invented): a two-beat slap-tongue bass line, a hot upward break in the manner of 1920s
  bass saxophone solos, and a honk with a fall.

## Calls left to the builder

Exact numbers after the lenient balance run. Card text, tags, theme fit traits and the count bumps (the list in the
SOPRANO SAX notes; BASS SAX may be the 43rd, 44th or 45th fighter depending on which of the three merges first)
follow the other made-from-scratch fighters' modules, OCTOBASS and BASS GUITAR being the nearest templates. Dev
fights `fights/dev/bold_bass_sax.toml` and `bold_bass_sax_low.toml`, quick test `bass_sax_fights.rs`, and
`all_pairings` with 40 seeds once (a new weapon kind), all through `PC-Tests:` lines.
