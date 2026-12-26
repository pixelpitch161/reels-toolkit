# ENGLISH HORN fighter: design (The Swan of Tuonela, with NEITHER ENGLISH NOR A HORN)

Aedan asked (2026-12-03) for an English Horn fighter, and for the old Horn fighter to be shown as FRENCH HORN (done
separately, PR #38). Three move sets were drawn as animated loops against the target dummy
(https://claude.ai/artifact/Swq5ad5C2w7bu91bux5wy1, source `/mnt/project-files/ballfight-studio/english-horn/`), and
Aedan picked **C1, C2, C3, X1, K4** (2026-12-03 17:29Z): set C, The Swan of Tuonela, with the joke low move NEITHER
ENGLISH NOR A HORN in place of C4, and the colour idea Mauve keywork.

## Intent

A new from-scratch Studio fighter (no Python kit reference: Rust is the source of truth): the cor anglais, the alto
oboe. Its identity comes from its most famous solo, Sibelius's The Swan of Tuonela, where the English horn is the
voice of a swan gliding on the black river round the land of the dead. The fighter brings the swan and the black
water: the floor itself turns against the enemy. Its low move is the joke every English horn player knows: it is
neither English nor a horn.

- **Goals:** a control fighter that reads at a glance (black water spreads, the enemy in it is slow or carried, the
  white swan strikes); built to the 1.9.0 visual standard (shared bold effects S1 to S12, its own side banner); a
  model from real photos in black wood with pale mauve keywork; its own VS-card panel; a Voice Engine 2 voice with
  all of a double reed's techniques, and a Composer 2 sheet.
- **Non-goals:** no install. No change to any other fighter or to any existing fight (new kinds only, no generator
  draws).
- **Anti-goals:** looking or playing like OBOE (the tuning-A beam, DOUBLE REED, ENDLESS NOTE, ILL WIND), CELLO's SWAN
  SONG (the cello itself gliding and diving), FLUGELHORN (wings and feathers: this swan never spreads its wings and
  strikes with its neck), or BARITONE HORN's NOT A EUPHONIUM (the gag is a nod to it, but its hits are stamps and a
  drop, not a rope).

## Approaches considered

- A **Going Home** (Dvořák's Largo): slow homing lanterns, a half-speed bubble, a sunrise wall. Not picked.
- B **Shepherd's Pipe**: a flock of sheep, a sheepdog, counting sheep, a wolf. Not picked (it was my pick).
- C **The Swan of Tuonela** (picked, C1 to C3): the swan and the water.
- X1 **NEITHER ENGLISH NOR A HORN** (picked for the low move, in place of C4 TUONELA).

## The fighter

- Name `ENGLISH HORN`, slug `english_horn`. Fighter colour **dusk mauve** rgb(144, 80, 96), dark rgb(72, 36, 46). Its
  nearest fighter colour is BARITONE HORN's wine at about 27 in CIELAB. Corner blue (as OBOE). Section Woodwinds.
- **Colour design K4, Mauve keywork:** the body stays black grenadilla wood as on the real instrument; the keys, the
  rings, the bent crook and the rim of the pear bell are pale mauve metal (the fighter colour mixed half with white).
  Built into the model's materials; checked on the game renderer.
- Pitched, alto register: a fifth under OBOE. `register` [52, 77], idiom `nasal` as OBOE's (a lyrical solo line).
- Model: built from real web photos on Aedan's PC through Remote Control (image sites are blocked in the cloud): the
  long straight body in three joints, the bent metal crook with the reed, the pear-shaped (bulb) bell, Conservatoire
  keywork. `bf-content/data/models/ENGLISH HORN.json`, generator `studio/scripts/models/english_horn_model.py`, notes
  in `studio/reference/models/english_horn/`.

## Weapon: THE SWAN (new kind `tuonela`)

A white swan swims beside the fighter. A glide takes one cycle of `cycle16` sixteenths (8, two beats; haste divides
it). On the cycle's first sixteenth a fighter that is not stunned and not busy with NEITHER ENGLISH NOR A HORN starts
one: black water runs out along a gentle curve from the fighter toward an aim point (where the enemy will be when the
swan arrives, `lead` of its path, bounced off the ropes; where it stands if it is stunned), no further than `reach`
ball radii. The water takes `run16` sixteenths to run out; the swan glides down it and arrives at sixteenth
`strike16`; its neck strikes: an enemy within `neck` ball radii of the swan's head takes `dmg` (hit kind `swan`) and a
knock of `knock` along the swan's heading. Then the swan glides home and the water fades at the cycle's end.

- While the enemy's centre is in the water (within `wide` ball radii of the curve) it moves at `slow` of its speed.
- `reach` starts at `reach0` and grows by `grow` per strike that lands, up to `reach_max`.
- The swan is not an obstacle and cannot be hit. A glide that has started completes even if the fighter is stunned.

Events: `glide` (owner; aim x, y, when the swan strikes), `swan_strike` (owner; 0/1 landed, x, y).

## Abilities

- **RIVER OF TUONELA** (`river`, unlock 1, every `every_bars` bars): a river `width` ball radii wide opens across the
  whole ring through the enemy, running from the fighter's side toward the far ropes (its axis is the line from the
  fighter through the enemy), for `flow_beats`. It takes `open_beats` to open. While the enemy's centre is in it the
  current carries it downstream at `current` ring units a second, and it cannot swim against it (the part of its own
  motion that runs upstream is taken away); every beat it spends in the water is a small cold hit of `dmg_tick` (kind
  `cold`). THE SWAN keeps gliding meanwhile, so an enemy pinned in the current is easy to strike.
- **STILL WATER** (`still_water`, unlock 2, every `every_bars` bars): a pool of radius `pool` ball radii spreads under the
  enemy where it is. Inside it the enemy moves at `slow` of its speed. After `still_beats` the reflection bursts up:
  an enemy whose centre is still in the pool takes `dmg` (kind `reflection`) and a knock of `knock` away from the
  pool's centre (thrown clear). An enemy that got out is missed. The warning (the dark reflection, closing rings) is
  the whole wait.
- **NEITHER ENGLISH NOR A HORN** (`neither`, below 25 HP, once): any glide is called off and the swan swims home. For
  `wind_beats` its own side banner slides in reading ENGLISH HORN and the ball shakes and goes red (nothing hits yet).
  Then a rubber stamp slams the enemy wherever it is, NOT ENGLISH, a hit of `dmg_stamp` (kind `stamp`); `gap_beats`
  later a second, NOT A HORN; each word is struck out on the banner and stays in red on the floor. Then a mark follows
  the enemy for `aim_beats`, holds still for `drop_beats`, and a giant pear bell lettered ALTO OBOE drops on it: an
  enemy within `drop_r` ball radii of the mark takes `dmg` (kind `alto_oboe`) and a knock of `knock` away from the
  mark. THE SWAN pauses until it is over.

RIVER and STILL WATER can overlap each other and the swan (water on water: the strongest slow wins, the current only
in the river). Not copied by IDENTITY CRISIS (as every Studio fighter).

Numbers, tuned by trial fights (balance is lenient: the Studio handicaps pairs). The first numbers (a neck of 1.4
ball radii, the aim led 0.8 of the way, water at 0.55 speed, 4 a strike) landed four strikes in five and won 38 of 48
fights; with these about two strikes in three land and it wins about half of 48 even fights against six fighters:
THE SWAN `cycle16 8, run16 2, strike16 5, lead 0.6, reach0 6, grow 0.5, reach_max 10, neck 1.0, wide 0.9, slow 0.7,
dmg 3.0, knock 0.8`; RIVER `open_beats 0.5, flow_beats 6, width 3.2, current 1.6, dmg_tick 0.4, every_bars 4`; STILL
WATER `pool 1.5, pool_slow 0.4, still_beats 2, dmg 8.0, knock 2.0, every_bars 6`; NEITHER `wind_beats 2, gap_beats 1,
dmg_stamp 3.0, aim_beats 1, drop_beats 0.5, drop_r 1.6, dmg 9.0, knock 2.2`.

## Engine

`bf-core/src/roster/kinds/tuonela.rs` (settings), `bf-core/src/roster/abilities/{river,still_water,neither}.rs`,
`bf-sim/src/kinds/tuonela.rs` (the swan, the water, the three abilities; no generator draws; its only socket is
`snap.TUONELA`), wired like BARITONE HORN's `triad` (roster enums and tables, `abilities::fire`, `Fight::tuonela`,
the schedule's own sixteenth counter and step, the record's kind list, the sockets test). The water slows through the
ball's own `slow` and `slow_mult` (as SAD TROMBONE's slow), set again each step it stays in; the current moves the
ball's position after the move step and kept inside the ropes. Engine code uses `bf_core::dmath`, never std sin/cos.

Record key `TUONELA`, rows of 10 numbers `(owner, kind, a, b, c, d, e, f, g, h)`:
kind 0 the swan off the fighter `(owner, 0, state, x, y, heading, strike 0..1, 0, 0, 0)` with state 0 gliding out, 1
striking, 2 gliding home; kind 1 the swan's water `(owner, 1, run 0..1, x0, y0, cx, cy, x1, y1, fade 0..1)` (a
quadratic curve from `x0, y0` through control `cx, cy` to `x1, y1`); kind 2 the river `(owner, 2, phase, x, y, dx, dy,
width, open 0..1, fade 0..1)` (a line through `x, y` along `dx, dy`); kind 3 the still pool `(owner, 3, phase, x, y,
radius, charge 0..1, 0, 0, 0)`; kind 4 the joke `(owner, 4, stage, mark x, mark y, enemy x, enemy y, stamps done,
charge 0..1, 0)` with stage 0 winding up, 1 stamping, 2 the mark following, 3 the mark held, 4 the drop.

Events (the look and the part read these): `glide`, `swan_strike`, `river` (opens; x, y, dx, dy, when it ends),
`river_tick` (landed), `river_end`, `still` (x, y, radius, when it bursts), `still_burst` (landed), `neither` (when the
first stamp lands, when the bell drops), `stamp` (which, landed, x, y), `alto_oboe` (landed, x, y).

## Look, sound, voice

- **Look** (`bf-content/src/fighters/english_horn/`): the model as the ball's sprite. Classic and bold versions of
  each move, the bold ones in `bold.rs` behind `if p.bold`, numbers taken in `setup_as` (the `bold::Nums` pattern,
  never `p.cfg`). The water is near-black with a cold blue sheen and slow ripples; the swan is a small white swan with
  a black beak tip, a wake behind it (S2), a solid hit flash on the strike (S4), a cold ring on a slowed enemy (S12).
  RIVER: a crack of black water across the ring, widening, streaming lines that carry the enemy, a frost ring on each
  cold tick (S12, S4, S8: the water drains away and leaves no mark). STILL WATER: a mirror-still pool with dying
  ripples, a dark upside-down copy of the enemy in it, rings closing in as the warning (S3), the reflection bursting
  up on a heavy hit (S4). NEITHER ENGLISH NOR A HORN: the low-HP spotlight (S7); the fighter's own side banner slides
  in reading ENGLISH HORN, a red NOT is stamped over ENGLISH, then over HORN (through BARITONE HORN's
  `Look::bold_banner` hook, `bold::BannerPlay`, extended only as far as two words need); the ball shakes and flushes
  red; each stamp leaves its word in red on the floor; the closing mark (S3) and a giant mauve pear bell lettered ALTO
  OBOE that drops with a heavy hit (S4).
- **Sound** (`sound.rs`): the glide is a soft held note of the fighter's voice with a water swirl under it; the strike
  an accented note; RIVER a low held note with a rushing current, a cold tick on each tick; STILL WATER a
  hushed note that the reflection breaks with a loud one; the joke: two stamp thuds with an indignant squawk each, and
  the bell's big drop with a fortissimo low note. Pitches from the current harmony so they always fit the music.
- **Voice** (`voice.rs`): the classic voice is OBOE's block a fifth down with a darker, veiled tone (the pear bell
  takes the edge off); under Composed it plays on Voice Engine 2's reed engine as a new voice **Eh1**, the English
  horn: OBOE's double reed and cone a fifth lower, a slightly wider reed, a lower bocal resonance and the bulb bell's
  softer, lower formant, with every double-reed technique the oboe has (single, double and soft tonguing, slurs,
  breath vibrato, flutter, shakes and trills, bends, scoops and falls), in a room of its own.
- **Composer 2:** a sheet in `composer2/idiom/reeds.rs` like OBOE's, a fifth lower, its plain hits and moves read
  from the events above.
- **Card, personality, panel:** card text from the move descriptions on the concepts page; personality motifs (the
  swan's long phrase in falling steps, and a three-note call); VS-card panel `panels::english_horn` (black water with
  slow mauve ripples and a white swan's silhouette gliding on it).

## Offering it

`roster_new.json` entry; `fighters::NEW`; `PORTED` in `registry.rs`; music starts from FLUTE's home config as every
Studio fighter's; the Woodwinds section of `cards.rs`; composer, fit, personality and levels tables; the colour table
in `docs/ballfight/RULES.md`; its line in the Classic lock (`classic.txt` from the cloud, `classic-windows.txt` from
the PC); dev fights `fights/dev/english_horn_vs_target_dummy.toml`, `bold_english_horn.toml`,
`bold_english_horn_low.toml`; fighter counts wherever they are written (46 fighters).

## Checks

In the cloud (the project's rule since 2026-12-02): `cargo fmt`, `cargo clippy`, a quick-fights test
(`bf-sim/tests/english_horn_fights.rs`: fights against several fighters and the target dummy end, K.O.s happen, each
move fires and lands at least sometimes), the bf-content registry and personality tests, the voice tests, contact
sheets of the bold moves, and single frames. The full suite runs on GitHub's Windows machines from the PR.

## Left to the builder

Final numbers after the quick-fights run; card wording; theme-fit traits; the exact panel drawing; the exact shape of
the two-word banner gag.
