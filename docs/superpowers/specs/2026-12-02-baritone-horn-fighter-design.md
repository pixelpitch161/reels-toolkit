# BARITONE HORN fighter: design (Deep Harmony, with NOT A EUPHONIUM)

Aedan asked (2026-12-02) for three new fighters brainstormed in parallel: Bass Sax, Ophicleide and Baritone Horn. For
the Baritone Horn three move sets were drawn as animated loops against the target dummy
(https://claude.ai/artifact/7SCPghiunfGwjTi7nFhek2, source `/mnt/project-files/ballfight-studio/baritone-horn/`), and
Aedan picked **B, Deep Harmony, with A4 NOT A EUPHONIUM as the low move** (2026-12-02 01:19Z).

## Intent

A new from-scratch Studio fighter (no Python kit reference: Rust is the source of truth): the British-style baritone
horn. Its identity comes from the instrument itself. It has three valves, so it has three notes: its three silver
valve caps. Its job in a band is to fill in the chord, so the caps land round the enemy as a triangle and the chord
rings inside it. And it is forever mistaken for a euphonium, which is its low move.

- **Goals:** a trapper that reads at a glance (three beats of warning you can see and hear, the hit on the fourth);
  the chord audibly stacks up root, third, fifth as the caps land; built to the 1.9.0 visual standard (shared bold
  effects S1 to S12, its own side banner); a model from real photos; its own VS-card panel.
- **Non-goals:** no install. No change to any other fighter or to any existing fight (new kinds only, no generator
  draws). No Voice Engine 2 work in this branch (see Sound).
- **Anti-goals:** looking or playing like EUPHONIUM (lobbed shells that hit single spots), TUBA, TROMBONE, or the two
  sibling fighters (Bass Sax: pinball, a whip line of small saxes, bubbles that lift; Ophicleide: floor key cups, a
  trailing serpent, a bull charge). Nothing here lifts the enemy and nothing trails the ball.

## Approaches considered

- A **Countermelody**: weaving ribbons of notes that answer the enemy's attacks. Reactive, so it shows little against
  a quiet enemy. Its low move NOT A EUPHONIUM was kept.
- B **Deep Harmony** (picked): valve-cap chord triangles. The only fighter that attacks the space between points.
- C **Second Baritone**: a partner ball and a note passed through the enemy. Close to BASS CLARINET's ghost twin and
  HORN's echoes in feel, and a second steered body is the most engine work.

## The fighter

- Name `BARITONE HORN`, slug `baritone_horn`. Colour **band-jacket wine** rgb(100, 8, 64), dark rgb(52, 4, 34). Its
  nearest colours by CIELAB distance are MARIMBA, ORGAN and CONTRABASSOON (about 30 or more); the sibling threads took
  midnight blue (24, 28, 84) and tarnished brass (120, 104, 0). Corner blue. Section Brass.
- Pitched, tenor register (written like EUPHONIUM but lighter): `register` about [40, 70], idiom `tenor` as
  EUPHONIUM's (inner harmony and countermelody lines).
- Model: built from real web photos on Aedan's PC through Remote Control (image sites are blocked in the cloud; the
  first PC step, since the fighter's module compiles its model in) (upright bell, tight oval wrap, three top-action pistons with
  pearl buttons and silver caps, lead pipe and small-shank mouthpiece, main tuning slide, silver plate),
  `bf-content/data/models/BARITONE HORN.json`, generator `studio/scripts/models/baritone_horn_model.py`, notes in
  `studio/reference/models/baritone_horn/`.

## Weapon: TRIAD (new kind `triad`)

A chord takes one cycle of `cycle16` sixteenths (16, one bar; haste divides it). On the cycle's first sixteenth a
baritone that is not stunned and not busy with one of its abilities locks an aim point: where the enemy will be when
the chord rings if nothing but the ropes turns it (`lead` of the way along its path, bounced off the ropes; a
stunned enemy is aimed at where it stands). The triangle's three corners sit
`size` ball radii from that point, 120 degrees apart, the first on the side nearest the baritone.

- Cap `i` (0, 1, 2) pops off at sixteenth `i * gap16` (2, so one an eighth), flies in an arc for `fly16` sixteenths (2)
  and sticks in the floor at corner `i`. Each landing sounds its chord note: root, third, fifth.
- At sixteenth `ring16` (8, beat three) the chord rings: an enemy whose centre is inside the triangle, or within
  `pad` ball radii of its edge, takes `dmg` (hit kind `chord`) and a knock of `knock` away from the triangle's centre.
  Then the caps fly home.
- `size` starts at `size0` and grows by `grow` per chord that lands, up to `size_max`.
- Once the first cap has popped the chord completes even if the baritone is stunned meanwhile. Caps on the floor are
  not obstacles and cannot be hit.

Events: `cap_pop` (owner; cap, x, y, landing time), `cap_land` (owner; cap), `chord` (owner; 0/1 landed, size).
Recorded per frame as `TRIAD` rows (see Engine).

## Abilities

- **INVERSION** (`inversion`, unlock 1, every `every_bars` bars): any chord in progress is called off. All three
  caps land at once round where the enemy will be at the middle crossing, `size` ball radii out, after `land_beats`. Then each fires through
  the middle to the opposite point, one every `gap_beats`, taking `cross_beats`; a cap that passes within reach of
  the enemy hits once for `dmg_cross` (kind `inversion`). `ring_beats` after the last crossing the flipped triangle
  rings for `dmg` and `knock` (kind `chord`), then the caps fly home.
- **SUSPENSION** (`suspension`, unlock 2, every `every_bars` bars): any chord in progress is called off. The caps
  land wide round the enemy (`size` ball radii) after `land_beats`. If the enemy is still inside the triangle (same
  test as the chord) strings pull tight: the pin is a small hit of `dmg_pin` (optional, 0.5 by default, kind
  `suspend`), so a shield or a ghosted enemy is respected as for any hit, and it is stunned (the engine's stun: it
  holds still and starts no attack) for `hold_beats`. When the hold ends the chord resolves: `dmg` (kind `suspension`) and a knock of `knock` away from the
  baritone. If the enemy got out before the caps landed, the move misses and the caps fly home.
- **NOT A EUPHONIUM** (`not_a_euphonium`, below 25 HP, once): any chord in progress is called off. For `wind_beats`
  its banner gets the name wrong and it steams (nothing hits yet). Then a rope of ribbons runs from the bell to the
  enemy wherever it is: one small hit of `dmg_tap` (kind `rope`) every `gap16` sixteenths, as many as the hits the
  baritone has taken this fight, at least `n_min` and at most `n_max` (12). One beat after the last small hit, a
  final heavy note: `dmg` (kind `not_euph`) and a knock of `knock` away from the baritone.

TRIAD pauses while any of the three runs (the caps are busy; NOT A EUPHONIUM keeps the look clear).

**One cap move at a time** (builder's call): the three caps can only be in one figure, so a fighter never has two
triangles. INVERSION and SUSPENSION call off a TRIAD chord that is building, but wait for each other: an unlock whose
time has come while the other one (or NOT A EUPHONIUM) is still running fires on the first beat after it ends (the
engine's `Fight::waits` gate, as a snip or a hook waits for its moment). NOT A EUPHONIUM waits for nothing: it calls
off whatever is running. A SUSPENSION cut short that way gives no resolve hit (the enemy stays stunned for what is
left of its hold, and the rope's hits take the resolve's place).

**Not copied by IDENTITY CRISIS** (builder's call, as every Studio fighter): EUPHONIUM copies only the eleven kit
kinds in `COPYABLE`; against a baritone it falls back as it does against any Studio fighter. EUPHONIUM's engine
module is not touched.

Numbers, tuned by trial fights (balance is lenient: the Studio handicaps pairs). The first numbers (a cap a beat,
the chord on beat four, aimed half-way along a straight path, a triangle of 2.2 to 3.2 ball radii) landed one chord
in six and lost every fight; with these it wins about six in ten of 80 even fights against ten fighters:
TRIAD `cycle16 16, gap16 2, fly16 2, ring16 8, lead 1.0, size0 3.0, grow 0.15, size_max 4.0, pad 0.5, dmg 5.0,
knock 0.8`; INVERSION `land_beats 0.5, size 2.4, gap_beats 0.5, cross_beats 0.25, dmg_cross 1.5, ring_beats 0.5,
dmg 4.0, knock 0.8, every_bars 4`; SUSPENSION `land_beats 0.5, size 3.0, hold_beats 2, dmg 7.0, knock 1.6,
every_bars 6`; NOT A EUPHONIUM `wind_beats 2, gap16 1, n_min 6, n_max 12, dmg_tap 0.5, dmg 8.0, knock 2.0`.

## Engine

`bf-core/src/roster/kinds/triad.rs` (settings), `bf-core/src/roster/abilities/{inversion,suspension,not_a_euphonium}.rs`,
`bf-sim/src/kinds/triad.rs` (the caps, the chords, the three abilities; no generator draws; its only socket is
`snap.TRIAD`), wired like OCTOBASS's `levers` (roster enums and tables, `abilities::fire`, `Fight::triad`, the
schedule's own sixteenth counter and step, the record's kind list, the sockets test). Engine code uses
`bf_core::dmath`, never std sin/cos.

Record key `TRIAD`, rows of 8 numbers `(owner, kind, a, x, y, b, c, d)`:
kind 0 a cap `(owner, 0, cap, x, y, height 0..1 of its arc, state, 0)` with state 0 flying out, 1 planted, 2 flying
home, 3 crossing (INVERSION); kind 1 a triangle `(owner, 1, phase, cx, cy, size, charge 0..1, mode)` with mode 0
TRIAD, 1 INVERSION, 2 SUSPENSION and phase 0 building, 1 closed, 2 holding (a SUSPENSION that caught the enemy); kind 2 a string of SUSPENSION
`(owner, 2, cap, x0, y0, x1, y1, tension 0..1)`; kind 3 the rope `(owner, 3, taps done, x0, y0, x1, y1, stage)` with
stage 0 winding up, 1 drilling, 2 the last note.

Events (the look and the part read these): `triad` (mode, centre, size in ball radii, when it rings), `cap_pop`
(cap, where it will land, when), `cap_land` (cap, mode), `cap_cross` (cap), `chord` (landed, size, mode), `suspend`
(caught, when the hold ends), `resolve` (landed), `rope_start` (taps, first tap's time, last note's time),
`rope_end` (landed).

## Look, sound, voice

- **Look** (`bf-content/src/fighters/baritone_horn/`): the model as the ball's sprite. Classic and bold versions of
  each move, the bold ones in `bold.rs` behind `if p.bold`, numbers taken in `setup_as` (the `bold::Nums` pattern,
  never `p.cfg`). Caps are silver with a pearl button on a short stem, a white trail in flight (S2), a small ring
  when they stick. A bar of gold light joins planted caps; the closed triangle's floor glows and pulses (S3) and the
  chord is a white flash of the whole triangle with a brass ring running outward (S4 solid hit, S8 no lasting floor
  mark). A wider dotted outline flickers after a landed chord (S11). INVERSION: streaks behind crossing caps, tap
  stars on the enemy. SUSPENSION: wavy strings that straighten and brighten as they tighten, the pinned mark (S12),
  a heavy hit on the resolve. NOT A EUPHONIUM: the low-HP spotlight (S7); the fighter's own side banner slides in
  reading EUPHONIUM, shakes, and NOT A is stamped across it in red (built: a small hook, `Look::bold_banner`
  returning a `bold::BannerPlay`, which every other fighter leaves at its default, so their banners are untouched); the ball flushes red and steams; ribbons fan out
  and twist into one rope; tap stars, then a heavy hit and a rope bow where the enemy lands (S10).
- **Sound** (`sound.rs`): each cap landing plays its chord tone on the fighter's voice (root, third, fifth of the
  current harmony from the theme, so it always fits the music), a soft valve click on each pop, and the full chord
  with a brass swell on the ring. INVERSION: three quick tones in first-inversion order, then the chord. SUSPENSION:
  a held sus4 chord that resolves on the hit to the current chord's own third (minor in a minor theme: it always fits
  the music; builder's call). Stacked tones are placed with `mix.place` (brass is one-voice under Composed). NOT A EUPHONIUM: an indignant rip up to a long loud note,
  fast tongued notes for the taps, one fortissimo note for the last.
- **Voice** (`voice.rs`): the build branch's current voice system, shaped like EUPHONIUM's voice but lighter and
  brighter (narrower bore, smaller bell: less low-mid weight, a clearer attack), with its articulations (`Art`:
  staccato, accent, legato, flutter-tongue, rip, fall, mute) for its part. Under Composed it has a real horn's
  slower start and quicker stop and repeats that differ; its overtones are its own, built from the instrument's
  parts, with no correction table (builder's call: FluidR3 has no baritone, its tuba is far darker than a baritone
  should be, and the project's sound rule is to build from the parts and sound good, not to match a recording). Its
  part plays under Composed like the other brass (`composed_parts.rs`, one voice).
- **Techniques:** Voice Engine 2, where every instrument's techniques live behind `Play`, is not in the build branch
  yet (PR #29). This branch ships the current-system voice. When this fighter merges, the Voice Engine 2 thread gets
  a techniques sheet for the baritone (single, double and triple tonguing, slurs and lip slurs, lip trills, flutter,
  growl, half-valve, shakes, falls and rips, vibrato, pedal notes, straight/cup/practice mutes) so it joins the brass
  engine there with all of them.
- **Card, personality, panel:** card text from the move descriptions on the concepts page; personality motifs
  invented (a hymn-like inner line in thirds and sixths, and an off-beat "pah" figure); VS-card panel
  `panels::baritone_horn` (a brass band march card: stave lines with three valve-cap dots in a triangle).

## Offering it

`roster_new.json` entry; `fighters::NEW`; `PORTED` in `registry.rs`; its music starts from FLUTE's home config as
every Studio fighter's does (`starter.rs` needs no entry); the Brass section of `cards.rs`; composer, fit,
personality and levels tables; the colour table in `docs/ballfight/RULES.md`; its line in the Classic lock (`bf-harness/tests/golden/classic.txt`, and `classic-windows.txt` from the PC); dev fights `fights/dev/baritone_horn_vs_target_dummy.toml`, `bold_baritone_horn.toml`,
`bold_baritone_horn_low.toml`; fighter counts wherever they are written (the two sibling fighters merge around the
same time: whoever merges second and third bumps the counts again by hand).

## Checks

Per the project's rules: `cargo fmt`, `cargo clippy`, `cargo check` and single still frames in the cloud; no tests
in the cloud. On Aedan's PC by `PC-Tests:` lines or Remote Control: a quick-fights test
(`bf-sim/tests/baritone_horn_fights.rs`, against four or five different fighters and the target dummy: fights end,
K.O.s happen in a normal share of seeds, each move fires and lands at least sometimes), `all_pairings`, the
bf-content registry and personality tests, the bold dev-fight draws, and one render of the target dummy fight whose
own checks pass. The full suite runs on GitHub's machines from the PR.

## Left to the builder

Final numbers after the quick-fights run; card wording; theme-fit traits; the exact panel drawing; how the NOT A
EUPHONIUM banner gag hooks into the bold side banners.
