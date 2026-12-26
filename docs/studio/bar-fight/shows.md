# Bar Fight's shows: how a fighter's attacks are drawn

Every fighter of Bar Fight has four attacks: an ordinary one and three specials (LV2, LV3, LOW). A **show** is the file that
draws them. All sixty have theirs. This page is for whoever changes one, or draws a new fighter's.

What there is of a fighter without a show, and what a show makes of it:

![TROMBONE without a show: its four attacks in nine moments](before.png)

*TROMBONE, a stub: a row an attack, a column a moment. Four different attacks, one white glyph.*

![TUBA's show](tuba.png)

*TUBA, with a show: The bell, OOMPAH, BRASS WALL, SUBSONIC. The same rules, the same hits, the same moments.*

The bar is Stage Dive, about which the owner says "very good, even better than Boxing now". His word for the first picture
was "uninspired and bland". The pictures decide, not the tests.

Contents: [Start here](#start-here) · [The idea](#the-idea) · [What a show is told](#what-a-show-is-told) ·
[Form by form](#form-by-form) · [Time](#time) · [Size](#size) · [Height and passes](#height-and-passes) ·
[Colour and light](#colour-and-light) · [The shared hit](#the-shared-hit) · [What stays](#what-stays) ·
[The verbs](#the-verbs) · [Do and don't](#do-and-dont) · [The bench](#the-bench) · [Tests and cost](#tests-and-cost) ·
[Working beside others](#working-beside-others) · [Before you say it is done](#before-you-say-it-is-done)

## Start here

A fighter's show is one file, `studio/crates/bf-shows/src/fighters/<name>.rs`. Its head says what the four attacks are. You
change that file and no other.

```rust
/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(stick),       // draws the turn, from the aim to its end
    lv2: Act::new(roll).marks(dust), // ... and what a special leaves on the page to the end of the match
    lv3: Act::OLD,                   // not drawn yet: as it was
    low: Act::OLD,
    wears: None,                     // what an attack leaves on a ball (a dome, ice, a charge)
};
```

The loop, from `studio/`:

```sh
cargo build --profile show -p bf-shows --bin show    # 2 to 4 minutes the first time, then 1 to 3 seconds
./target/show/show DRUMS --told                      # what flies, when it leaves and lands, what it hits
./target/show/show DRUMS --attack ordinary           # a sheet of one attack, big: about 1.5 seconds
./target/show/show DRUMS                             # all four at the size a phone shows them: 2 to 3 seconds
./target/show/show DRUMS --attack ordinary --strip /tmp/a.mp4   # it moving, at 30 frames a second
./target/show/show DRUMS --check                     # every frame of every way it can end: about a minute
```

A change to one show is seen in under ten seconds. Look after every change.

A whole small show, with what it draws:

```rust
use bf_picture::page::strike::geom::{bump, eo, fade, off, polar, seg};
use bf_picture::page::strike::{Act, Col, Fx, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, hex, up};

pub const SHOW: Show = Show {
    ordinary: Act::new(stick),
    ..Show::STUB
};

const WOOD: Col = hex(0xd9994f);

fn stick(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if shot.gone < 0.0 {
        // the wind-up: a tap on every beat, the ball flinching under it, until the stick leaves
        let tap = fade(s.since(s.b.floor()), 0.2);
        let way = s.way - 0.9 + 0.8 * tap;
        draw(fx, up(polar(s.me, way, 1.7), MID + 1.0), way);
        fx.pose(
            s.who,
            Pose {
                squash: -0.18 * tap,
                way: s.way,
                ..Pose::REST
            },
        );
    } else if shot.flies() {
        // the flight: end over end along its recorded way, light on the page under it
        fx.streaks(up(off(shot.head, shot.way, -1.4, 0.0), MID), shot.way, 3.2, 0.9, WHITE, 0.9);
        draw(fx, up(shot.head, MID + 1.0), shot.way + 21.0 * shot.gone);
        fx.pool(shot.head, 2.4, s.col, 0.5);
    } else {
        // the hit: the shared burst does the work; the stick springs back, falls and lies there
        let (touch, way) = shot.at(1.0);
        let fly = seg(shot.age, 0.0, 0.55);
        let at = off(touch, way, -0.6 - 2.6 * eo(fly), 1.7 * fly);
        draw(fx, up(at, 0.6 + 3.0 * bump(fly) + (1.0 - fly)), way + 7.0 * eo(fly));
    }
}

/// The stick, its middle at `at`, pointing at `way`.
fn draw(fx: &mut Fx, at: P3, way: f64) {
    let mut t = Tool::new(Place::along(at, way));
    t.taper(&[(-1.8, 0.0), (1.3, 0.0)], 0.24, 0.13, WOOD)
        .oval((1.5, 0.0), 0.34, 0.24, hex(0xf3d9a4))
        .bar(-1.75, -0.22, -0.8, 0.22, hex(0xb3242f));
    fx.tool(t);
}
```

![The drumstick: two taps, end over end, the hit, and it falls and lies there](example.png)

The function is called for every frame of the turn, and every frame is drawn afresh from nothing. Nothing is kept from one
frame to the next: where a thing is follows from the time alone. That is why the video can be drawn in any order, and why the
same frame is always the same.

This one is right, and it is not good enough. It is a stick that flies. For what is missing, read on.

## The idea

Say what happens in one sentence with somebody doing something to somebody. If the sentence is "a gold wave flies at the
target", there is no idea yet. The eight that are drawn:

| Attack | What the rules say | What happens |
|---|---|---|
| TRUMPET, Red carpet | a plain hit, on the one and on 1.5 | It is a herald. A carpet roll as heavy as a steamroller goes right over the enemy; then the rug is pulled from under it, and a glove pins a medal on what is left. |
| KNIGHTY KNIGHT | the target loses its next turn | It knights the enemy: ting, one shoulder, ting, the other, and for the third the sword is too heavy. It sleeps in its new helmet. |
| GUARD OF HONOR | three shots, the last one late | Guards that are all bearskin hat bat the enemy down the carpet and back. It breathes out, and the big glove comes. |
| IF THE CROWN FITS | a crash that hits its target four times | A crown four times too big drops round the enemy, and two giant gloves hammer it smaller until it fits. |
| TUBA, The bell | a blast round the target | Three gulps of air and it blows its own bell off, which tolls on whom it hits. |
| OOMPAH | two shots | In a felt hat it throws a full stein (oom) and a pretzel (pah). |
| BRASS WALL | a dome over every ball of its side | A castle of brass goes up round each of them, and its drawbridge comes down: on you. |
| SUBSONIC | it hits every enemy ball | In a bathing cap and goggles it bounces on a springboard, higher every time. The page is a swimming pool, the enemy bathes in it, and the heaviest one there is comes down on its belly. |

![TRUMPET's show](trumpet.png)

How to find one:

1. **The name, the instrument and the rules together.** `docs/studio/bar-fight/attacks.csv` and `specials.csv` say what each
   attack is and does; the fighter's own Boxing art (`studio/crates/bf-content/src/fighters/<name>/`, above all its
   `bold.rs`, if it has one) says who it is. `ballfight moves <a Boxing fight file> --out <a new folder>` draws that as sheets.
   Keep the soul, not the drawing.
2. **What is the instrument made of?** Valves, bows, bellows, a bell, a reed, strings, spit. The best things to throw are its
   own parts.
3. **Take the name at its word.** DERBY HAT, MIC DROP, WALK THE BAR. People laugh when a phrase is meant literally.
4. **The second idea, not the first.** The first is what everybody would draw.

Then decide on **one picture**: the frame of the hit. It would have to work alone, as the video's thumbnail. Draw that first,
with `--at 0`. Then the wind-up that promises it, then the flight, then what it leaves.

The four parts, and what each is for:

| Part | When (beats from the hit) | What it does |
|---|---|---|
| Wind-up | -4 until the shot leaves (-3.5 to -2) | The shooter does something, on the beats, bigger each time. Who it is and what is coming must be clear before anything flies. |
| Flight | until 0 | One big solid thing on its recorded way. It rushes in at the end and **touches the ball at 0**. |
| Hit | 0 to about 1.5 | The one picture. Loud, then gone: after about a second one can see the page again. |
| After | to 4, a special's mark to the end | The thing bounces off, breaks, lies there. From 4 to 4.5 a `Tool` and a pipe shrink away by themselves; a ring, a band, a beam, a ghost or light that you still draw at 4.5 is gone in one frame, so let it run out before. |

Quiet, then loud. An attack that is busy in all four parts has no hit.

## What a show is told

`fn attack(fx: &mut Fx, s: &Strike)` gets the turn (`s`) and something to draw with (`fx`). A show never looks at the match
itself. `show NAME --told` prints all this in words for a real turn of each attack.

Points and lengths are in **balls**: 1 is the radius a ball is drawn with. `x` runs to the right, `y` down, and angles turn
clockwise on the screen (0 is to the right, `PI / 2` down). Times are in seconds, `age` since something, negative before it.

| `s.` | |
|---|---|
| `b`, `beat` | Beats from the hit, -4 at the aim, 0 on it, 4 at the end; how many seconds a beat is (0.35 to 0.65) |
| `age`, `now`, `t` | Seconds from the hit: `age` stands still while the picture does, `now` runs on; the video's own time |
| `on(b0, b1)` | How far through the beats `b0` to `b1` it is, 0 to 1: `eo(s.on(-4.0, -3.5))` |
| `since(b)`, `since_eighth(n)` | Seconds since the beat `b`, since the `n`th eighth from the hit |
| `who`, `me`, `way` | The ball that shoots, its middle, the way it looks |
| `aim`, `to`, `spot()` | The ball it aims at, if it does; where it goes, always; where its first hit or blast lands, on a note too: the **rim** of the ball it strikes, not its middle |
| `reach` | How far its blast reaches round where it lands (0 without one) |
| `level` | Which special of its fighter's this is (a copied one says what it copies), none for the ordinary attack |
| `held` | How long the picture stands still on the hit, seconds (0 where nothing lands) |
| `shots` | What flies: see below |
| `blows` | Its hits on balls, in the order they land: see below |
| `given`, `walls`, `marks` | What it gives to balls, the walls it writes, the places it marks on the page |
| `foes`, `mates` | The balls standing as it lands: the other side's and its own (itself among them) |
| `col`, `dark`, `seed` | Its side's colour and the dark one; this turn's own number for what chance decides |
| `nth` | How many times this side has fired this very attack before in this match: 0, 1, 2 ... An ordinary attack comes six to ten times, so let it be another one each time: `match s.nth % 3`. Never by chance: chance shows the same twice running. (The first is always 0; in every other match, and on the other side, 2 comes before 1.) What a ball wears is told it too (`w.nth`) |
| `side`, `dir()`, `page` | 0 on the left or 1 on the right; 1 or -1 to match; how big the page is |
| `front(y, speed)` | Where a wave's front is in the page's row `y`, so that it meets every ball on that ball's own hit |

A **shot** (`s.shots`) is one thing in the air, from where it leaves to where it lands:

| `shot.` | |
|---|---|
| `gone`, `age`, `flies()` | Seconds since it left, since it landed; whether it is in the air |
| `u`, `len` | How far through its flight it is, 0 to 1; how long its way is, in balls |
| `head`, `way` | Where it is and which way it flies |
| `at(u)` | The point and the angle at `u` of its way. `shot.at(ei(shot.u))` starts slow and rushes in; `shot.at(1.0)` is where it lands |
| `tail(long)`, `tail_at(u, long)` | Its last `long` balls of way, for something that trails |
| `line()`, `end()` | Its whole way, on past where it lands; the end of that (a beam's far edge) |
| `on` | What it lands on: `On::Ball`, `Dome`, `Note` (a note stopped it: in old records only), `Page` (nothing did) |
| `from_hit` | Whether it leaves from a hit (a chain's jump, a piece of a split one) and not from the shooter |

A **blow** (`s.blows`) is one hit on one ball: `ball`, `at` (the ball's middle), `rim` (where on it), `way` (which way it
drives), `age`, `now`, `held` (how long the ball is pressed before it is let go: 0 for all but what lands on the one), `slot`
(which eighth), `size` (`Small`, `Middle`, `Big`), `above` (from above: nothing flew), `kind` (why it was hit: `HitKind::Own`, or
the blast's `Ring`, a `Piece`, a `Jump`, a `Glance` at the neighbour ...), and how it ends: `popped` (the ball is gone), `shell` and `knocked` (its glass
bursts, and it goes on in its next one at another place, [below](#spare-glasses)), `last` (the match's last pop), `shielded` (a
dome took it), `friendly` (one of its own). The rest is small: `s.given` has a `ball`, `at`, `what` and `age`; `s.walls` and
`s.marks` have `at`, `r` and `age`; `s.foes` and `s.mates` have a `ball`, `at` and `domed` (it stands under a dome already: a
special that gives domes gives this one none, so show that dome lock again).

**A turn can end in many ways, and the same function draws them all**: a hit, a pop, a dome, one of its own, a note in the
way, nothing at all. Do not write "the target": go through `s.shots` and `s.blows`, and take what they say.

## Form by form

What the rules make of the attacks (counted for the first 50 fighters), and what a show gets for each. "At" is in beats from the hit.

| Ordinary attacks | | A show gets | How to draw it |
|---|---|---|---|
| Plain hit | 19 | 1 shot, 1 blow at 0. A burst has one of each an eighth. | One thing, thrown. `valve_combo` in `trumpet.rs` is a burst. |
| Area | 10 | The same and `reach` (2.3, a small one 1.6) | Something that goes off: fill `reach`. `the_bell` in `tuba.rs`. |
| Pierce | 5 | Blows on later eighths on what stands behind | `shot.line()` goes on through the ball: let the thing go on too. |
| Sticky | 5 | `given: Left` at 0; it goes off at 4 | It sticks: draw it in `wears` until it goes off. |
| Split | 4 | Three more shots `from_hit`, flying from 0 to 1 | It breaks into three things, not three sparks. |
| Chain | 3 | Shots `from_hit`, ball to ball: 0 to 0.5 to 1 | One line that ties them together and stays. |
| Dig | 3 | One shot that bites deep through the notes | It eats its way: chips and dust all along. |
| Makes cover | 1 | `walls` at 0 | The wall rises by itself; make the thing that writes it. |

They leave at -2 (straight, boomerang), -2.5 (curve, bank), -3 (wave path, steps) or -3.5 (homing).

| Specials | | A show gets | How to draw it |
|---|---|---|---|
| Two shots | 23 | Shots and blows at 0 and 1 | Two **different** things: question and answer. `oompah`. |
| Wave | 15 | No shot, no aim; blows on the eighths 0, 1, 2 ..., nearest the middle of the page first | A front over the whole page: `s.front` for its place, `fx.ridge` for the paper it lifts. See below. |
| Fan | 14 | Five shots at once, on balls, notes and the bare page | A burst of one kind of thing, each landing for itself (`thud` on the bare page). |
| Three shots | 13 | At 0, 1 and 2 | It grows: small, bigger, too big. |
| Big ring | 11 | One shot, `reach` 3.6 | It lands, and something stands up all round. `fanfare`. |
| Crash | 11 | No shot; `aim` and `reach` 1.8; a blow from above | Something heavy falls: its shadow and a lit mark grow through the aim, it comes down from `HIGH` with `HIGH * (1.0 - ei(u))`. |
| Trap | 10 | One shot, `given: Left`; it goes off at 4 | What is put on the ball sits there and threatens (`wears`), then snaps. |
| Shield | 7 | One shot, as strong as the ordinary one, and a dome for every ball of its side at 0 | **The shot is a thing of its own, never the ordinary attack once more**: best of all, what makes the dome hits the enemy too. Build the dome through the aim (`given`, `age` below 0), keep it in `wears`, break it there. `brass_wall`. |
| Giant | 8 | One shot | The thing itself, far too big: 5 balls and more. |
| Beam | 7 | One shot across the page, `marks` along it | From `me` to `shot.end()`, held while it burns. `high_c`. |
| Every ball | 6 | No shot, no aim; blows from above an eighth apart, nearest first | It happens under or over each of them. `subsonic`. |
| Freeze | 6 | One shot, `given: Frozen` | What holds the ball still? It need not be ice. |
| Swarm | 5 | Two or three shots an eighth apart, no aim, long winding ways | Small creatures with a will: each a little late, each its own. |
| Many shots | 4 | 4 to 8 shots, an eighth apart | A machine that keeps going: one small thing, drawn cheaply. |
| Chain | 3 | As above | |
| Trick | 4 | LIGHTS OUT, 33 CENTIMETRES, YOUR OWN SIZE: a shot. REWIND: only HP that comes back, `given: Healed` | LIGHTS OUT has the lamp in its own hand: `fx.dim(1.0)` puts it out. |
| Cover | 1 | A shot, and three walls before its own balls | |

IDENTITY CRISIS (EUPHONIUM's LV3) fires the enemy's last special back and is drawn by the enemy's show, its marks too. Its own
act is called with the same turn and goes over it, for the whole turn: a disguise.

A wave has no shot to follow, so here are its bones:

```rust
/// A wave: a steel string as long as the page is high, plucked, running over it on a fold of the paper.
fn strum(fx: &mut Fx, s: &Strike) {
    // where it is in every row of the page; it meets each ball on that ball's own hit
    let front: Vec<P> = (-1..=18)
        .map(|i| 1.8 * f64::from(i))
        .map(|y| (s.front(y, 7.0), y))
        .collect();
    fx.ridge(&front, 1.6, 0.35);
    // it still swings from the pluck
    let string = front.iter().enumerate().map(|(i, &(x, y))| {
        let swing = 0.12 * sin(s.t * 60.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
        ((x + swing, y), 0.1)
    });
    fx.band(MID + 0.5, string.collect::<Vec<_>>(), WHITE, 0.6, true, 1.0);
    // the shooter plucks it as it passes over it
    let pluck = s.front(s.me.1, 7.0) - s.me.0;
    let near = fade(pluck.abs(), 2.5);
    fx.pose(
        s.who,
        Pose {
            squash: -0.2 * near,
            way: s.way,
            size: 1.0 + 0.1 * bump(near),
            ..Pose::REST
        },
    );
    fx.lit(up((s.front(s.to.1, 7.0), s.to.1), 2.0), WHITE, 0.5, 4.0);
}
```

![A string runs over the page on a fold of the paper and meets each ball on its own hit](wave.png)

## Time

- The hit is on the first beat of the second bar, and the music plays on the same beats. `s.b` counts them from the hit: put a
  tap, a pump, a cocked valve on a beat or an eighth (-4, -3.5, -3 ...), never between.
- **The picture stands still on the hit** for a sixteenth, about four frames: `age` stays at 0 through it. Then it runs at
  twice its pace for another sixteenth and has caught up by the next eighth. `now` runs on all the time. What should be frozen
  goes by `age` (all things in flight, what falls); what should live through the standstill goes by `now` (a star, a flash,
  a tremble, a glow).
- `s.t` is for what never stops: a flame's flicker, a wheel, water. `sin(s.t * 70.0)` trembles.
- Things rush. `ei` for coming (slow, then fast), `eo` for going (fast, then settling), `pop` for a thing that jumps into
  place, `bump` for up and down again, `ring(age, turns, life)` for a struck thing swinging out. Nothing real moves evenly.
- A thing that leaves a ball or a hand starts there. A thing that hits is **on the ball at `age` 0**, not near it and not
  through it.

**The camera** films a turn by what it strikes: the aim, then the ball the blow is meant for. Where a second act plays
somewhere else (your own ball winds itself up, somebody rings a bell beside it, a cat lies on the page's edge), nobody sees
it unless the attack says so, in its own line of the table:

```rust
low: Act::new(scream).camera(Wants::Shooter((0.0, -1.0), 2.5), -4.0, -0.5),
```

- `Wants::Shooter((x, y), r)`: a circle beside the shooter, its middle and radius in balls (`x` is to the right on the left-hand
  side and mirrored on the other). `Wants::Foes(r)`: every enemy ball that stands, each with `r` balls round it. `Wants::Foot(h)`: the
  page's lower edge, `h` balls high.
- The two numbers are the beats from which to which it counts. The camera goes there in one glide, or takes it into the hit's
  picture where that costs little.
- `--check` says in how many of these frames the camera has what it wants, and finds fault below a third. `--video` shows it.
- A wish only where it is needed: a turn has two pictures as it is.

## Size

- **1 is the ball's radius as it is drawn**, whatever the zoom. The camera comes closer and goes back, so that is 17 to 29
  pixels while somebody aims (mostly 23), 26 to 31 on the hit (mostly 28; less where many are struck far apart), 35 at the
  K.O., and 41 on the winner. One number in the engine says how big a ball is drawn (`drawn_r` in `page/balls.rs`), and a
  show that keeps to balls follows it.
- The whole frame is 16 of them wide while somebody aims, 13 on the hit. The shooter and its target are both in the picture till
  the camera leans in along the shot, one to three beats before the hit; the blow then lands in the middle, on the row 330 of
  640. **The hit's picture is 5 to 7 across**: what is bigger goes under the bars and the phone's buttons.
- What flies: 1.5 to 3.5 long. What matters is at least 0.25 thick (6 pixels). A line of 0.12 is 3 pixels at a hit and 2 as
  somebody aims. Five big parts read; twelve small ones are noise.
- Everything is drawn at the frame's own 360 x 640 pixels with hard edges, and the video shows each three times as large. What
  you cannot read in the plain sheet, a viewer will not see.

## Height and passes

The camera looks straight down, so **a height never moves a thing on the screen**. It does three things: which side of the balls
the thing passes, how big it is drawn, how far its shadow lies from it. `up(p, h)` puts the page point `p` at the height `h`:
`LOW` (0.7) passes under the balls, `MID` (1.7) is their middle and over them from there on, `HIGH` (7) is where things are
dropped from. A thrown thing is lobbed with `MID + 3.0 * bump(u)`.

A frame is built in this order. Within a pass, what is drawn later lies on top.

1. The paper itself, bent, moved or torn: `ripple`, `ridge`, `slide`, `hole`. All that is printed bends with it.
2. What soaks into it: `stain`, `soak`. The staves show through.
3. Paint on it: `paper`, `scorch`, `cracks`, `press`. The lamp and the shadows fall on it. The notes stand over it.
4. Light on the page: `light`, `pool`, `shock`, `splat`, `lane`. It shines by itself.
5. Shadows of what is in the air, then what is in the air **under** the balls (height below `MID`).
6. The balls, as `pose` has them.
7. What is in the air **over** the balls (from `MID` up), glows, and last the bars and numbers, which are not yours.

## Colour and light

- **Solid first.** A thing is three flat tones and one dark outline, lit from above, and at least two colours besides. `Tool`
  does the tones and the outline by itself: say the colour and `.metal()`, `.hot()` or `.flat()`.
- **The page is bright.** Light on it hardly shows: a glow is a pale smear, and four of them are the picture at the top of this
  page. On paper a colour shows by its **dark edge**. `heats(col)` gives the three steps, deep, bright, white hot; `beam`,
  `boom`, `star` and `shock` use them already.
- Light is the companion of a solid thing: `fx.pool` under what flies, `fx.flash` where it lands. `fx.lit` falls on paper, notes
  and balls alike. A frame keeps its six strongest lights.
- In the dark a thing is as dim as the room, but what is `.hot()` or `.flat()` keeps its colour: give a flat thing that does not
  shine a darker one there.
- `fx.dim(k)` takes the lamp down for a special that glows: 0.5 is plenty, 1 is for LIGHTS OUT alone. Slowly in, slowly out: two
  beats for the half, three for all of it. Never the whole screen white.
- Whose blow it is shows in the side's colour (`s.col`, `s.dark`): the shared hit's star, ring and light have it. The thing thrown
  has its own colours: brass is brass on both sides.
- **Red light means one thing: it hit one of its own.** `colour(s, blow, own)` gives red for such a blow and `own` for any other.

## The shared hit

Every blow gets, without a line from you: the ball pressed flat, white and trembling while the picture stands still; an impact
star between the two, under the ball; its colour on the paper; then a hard ring that runs out, the paper's shiver under it, the
knock back, dust, and the notes that hop as the ring reaches them. How big goes by how much of a glass it takes (`blow.size`: under
15 %, up to 35 %, more) and by the special, whose first blow stands in one dark frame of ink (small enough for `--check`: no show
needs `star: 0.0` because of it any more). A blow from above has its star all round the ball. One on a dome is ice, and nothing of
it gets in. A note that the shot tears through on its way (no note stops one: it flies on with half its strength) throws a small
star of ink, chips and scraps, leaps and tips. A blast's ring runs on to the balls it reaches; a chord's note rings in its glass,
with no star.

It is what makes a hit a hit, and it is the same for everybody. When your own picture says it better, turn it down:

| | |
|---|---|
| `Act::new(f)` | All of it (`Hit::FULL`) |
| `.hit(Hit::SOFT)` | No star, half the light, less dust, all of the ball's jolt: for a hit that fills the place itself |
| `.hit(Hit::JOLT)` | Only the ball's jolt |
| `.hit(Hit::NONE)` | Nothing: you draw the whole hit, the ball's `pose` too |
| `.hit(Hit { dust: 0.0, ..Hit::FULL })` | Any part of it: `star`, `light` (its colour and its rings), `chips` (off a note that the shot tears), `dust`, `jolt` |
| `.hit(Hit::FULL.in_col(GOLD))` | In another colour than the side's |

**What the ball loses is the ball's.** Its drink in drops that leave stains, the chips of its glass, the gauge on its mat that runs
dry, and of one that pops the shards, the instrument thrown out of it and the pool: all that goes by the blow alone, and no `Hit`
switches it off. Nor does it switch off a blow that the rules add to the turn (`blow.kind`): the note that joins a chord, the drink
that flies on from a popped ball, a shot that a dome throws back always have the whole shared hit.

Two rings round one hit fight each other, and so do two stars. If the picture is crowded at 0, take away before you add.
`land(fx, s, blow, &Hit::FULL)` draws it where you call it, for an act that asked for `NONE` and wants it on some blows.

The page draws some things itself round your show: the target's ring until the hit (`fx.no_ring()` leaves it out), the bite in
a note or in the paper with its glowing rim, a beam's bright lane and the brown one it leaves (`Act::new(f).cold()` leaves both out,
for a beam that burns nothing: OBOE's is a wire), the damage number, the special's name. Around the shooter: its side's colour on the
paper while it aims, its lean away from the shot with its drink piled up behind it, a small star and two puffs at its rim as
something leaves it (`fx.no_launch()` leaves both out, called in every frame: for a shooter that has got up from its mat itself, as
TENOR SAX's goose, or whose blow comes from somewhere else), its kick back (a show that moves its shooter with `fx.pose` has the lean and the kick to itself). In the bar
after: the struck ball's mates start, the side that landed one hops, the struck ball shakes the last drops off, the next shooter is
called. And what goes from ball to ball with no shot of its own: the drink that flies on from a popped ball, the shot that a dome
throws back. Do not draw them again.

### Spare glasses

With one ball a side a fighter has three glasses, which hold a quarter, a third and the rest of its HP; with two a side each ball
has two, a third and the rest (with more it has the one it stands in). The spares wait small and full on the corners of its mat, 1.2
balls out and away from the enemy. When a glass is empty it bursts as a popped ball does, only without the rest a pop has
(`blow.shell`): star, shards, ring, the colour of the glass. Its instrument is tossed up, the next glass hops into the middle within a
quarter of a second and catches it. The first glass is 12 % bigger than a plain ball, the second 6 %.

And the ball does not stay: the last blow of that turn on it knocks it away, and it slides, mat and all, to another free place of the
page. It is there a beat after the blow, as a chord's note rings, and fights on from there. All of that is the page's. To a show such
a ball is gone, as a popped one is: its blow says `popped` (and `knocked`, for one that wants to tell the two apart). So let go of it
then, and let what held it fall on the bare page. A show's poses for that ball do nothing from the moment the blow lets it go.

`s.me`, `s.foes`, `s.mates`, `blow.at` are where the balls are as the shot lands. `given.at` and the `at` of what a ball wears go along
with a ball that slides. To look at it: `film A B --balls 1`, or `show NAME --balls 1`.

## What stays

- **`marks`** is called every frame from the hit to the end of the match, once for each time the special was fired. It paints on the
  paper only (`paper`, `stain`, `soak`, `scorch`, `cracks`, `press`): something printed, spilt or pressed flat, not light and
  nothing in the air. It should tell which attack it was. Without one a special leaves today's mark; `.marks(|_, _| {})` leaves
  none. An ordinary attack leaves nothing for good.
- **`wears`** draws what a ball wears: `Wear::Shield`, `Frozen`, `Weak`, `Left` (the charge of a trap or a sticky shot). It is
  called for every frame it lasts, and for 1.2 seconds after its end with `ended` counting (`blow` is the way the blow that broke
  it drove). It is told `what`, `level` (which special gave it, none for the ordinary attack), `ball`, `at`, `age`, `t`, `beat`, `b`,
  `seed`, `col` and `dark` as a turn is. Without it the ball wears the page's own signs: a dome 1.8 balls round, over the whole mat,
  that bursts into slabs; a block of ice with a fermata over it; a note with a burning flag on the mat's corner and an arc that runs
  down until it goes off; sinking arrows and a *p* for a weak one. With it none of these, nor their pieces, are drawn: yours says it
  all, how long it still lasts too (`left`). (`Healed` is in `s.given` only: HP that came back is not worn.) `side` is
  the side that gave it (0 left, 1 right): what stands before a ball faces the other one. `at` is where the ball is in this very
  frame: what it wears goes along where a later act carries the ball off or knocks it (`fx.pose`'s `off`), and is not drawn while the
  act has the ball posed smaller than a fifth of its size: swallowed, in a pipe, down a drain.

## The verbs

Everything is drawn with these. All sizes are in balls, all colours `hex(0xffc62e)`. `a` is how much a thing covers, `k` how
strong a light is, `u` how far through its life something is (0 to 1), `age` seconds since it started, `seed` which one of its
kind (`s.seed + i`). The moments of a moving one run from left to right. `show --verbs` draws the pictures.

### The paper

Points of the page, `(x, y)`. What these draw lies in the paper or on it. A pen (`fx.paper()`, `fx.stain()`,
`fx.light()`) draws any flat shape: `poly(&pts, col, a)`, `disc(c, r, col, a)`, `ring(c, r, w, col, a)`, `line(p, q, w,
col, a)`, `stroke(&pts, w0, w1, col, a)` (`w0` wide at its start, `w1` at its end), `arc(c, r, w, a0, a1, col, a)`,
`oval(c, rx, ry, turn, col, a)`. Calls can be strung together. A pen has no outline: draw the shape a little bigger in
`INK` first.

| | |
|---|---|
| `ripple(at, front, wave, n, amp)`<br>The page as water: n rings, wave long and amp high, their first at front; all that is printed shifts. | ![ripple](verbs/ripple.png) |
| `ridge(pts, w, amp)`<br>The page folds up along a line: move it, and a wave runs under the staves. | ![ridge](verbs/ridge.png) |
| `slide(pts, turn, by)`<br>A piece of the page moved, with all that is printed on it; the desk shows where it lay. | ![slide](verbs/slide.png) |
| `hole(pts, seed)`<br>A hole torn through the page: the dark desk, its torn edge standing up round it. | ![hole](verbs/hole.png) |
| `stain().disc / poly / stroke ...`<br>The paper's pen for your own wet shapes: it soaks in, the staves show through. | ![stain](verbs/stain.png) |
| `soak(at, r, col, a, seed)`<br>A puddle soaking into the paper, a tide line round it; the staves show through. | ![soak](verbs/soak.png) |
| `paper().disc / ring / poly / line / stroke / arc`<br>Paint on the paper, under everything: it covers the print, the lamp's light and the shadows fall on it. | ![paper](verbs/paper.png) |
| `scorch(at, r, a, seed)`<br>Burnt paper, brown to black toward its middle. | ![scorch](verbs/scorch.png) |
| `cracks(at, r, n, u, a, seed)`<br>Cracks that run out from a point as u goes 0 to 1. | ![cracks](verbs/cracks.png) |
| `press(pts, k)`<br>A shape stamped into the paper, k deep: a seal, a tread, a coin. | ![press](verbs/press.png) |

### Light on the page

It shines by itself, whatever the lamp does.

| | |
|---|---|
| `light().disc / ring / poly / line`<br>The same pen in light: it shines by itself, whatever the lamp and the shadows do. | ![light](verbs/light.png) |
| `pool(at, r, col, k)`<br>A soft pool of coloured light on the page. | ![pool](verbs/pool.png) |
| `lane(p, q, w, col, k)`<br>A lit lane from p to q, for what is about to come down it. | ![lane](verbs/lane.png) |
| `shock(at, r, u, col)`<br>A shock ring running out flat over the page to r; every hit has one already. | ![shock](verbs/shock.png) |
| `splat(at, r, col, a, seed)`<br>A jagged star of light that a hard blow throws on the page. | ![splat](verbs/splat.png) |

### Solid things

A `Tool` is built of parts on its own small page (`x` to the right, `y` **up**, in balls), stood over the real one by a
`Place` and put there with `fx.tool(t)`. One dark outline goes round all of it, and later parts lie over earlier ones.
The parts: `slab(&pts, col)`, `bar(x0, y0, x1, y1, col)`, `oval(c, rx, ry, col)`, `rod(p, q, r, col)`, `taper(&pts, r0,
r1, col)`, `dot(c, r, col)`, `bell(x0, x1, r0, r1, open, col)` (a horn's bell from its throat to its mouth). After a
part, `.metal()`, `.hot()`, `.flat()` or `.glass(a)` says how that part is finished; `.shrink(k)` and `.tint(col, k)`
are for all of it.

`Place::along(at, way)` points it somewhere, for a thing seen from the side; `Place::facing(at, roll)` stands it upright
on the screen, for one that is not; `Place::page(h)` is the page itself, for one cut out along a path over it (TRUMPET's
tongue); `.scaled(sx, sy)` squeezes it (a coin that spins), and `place.point(p)` says where a point of its page is.

| | |
|---|---|
| `tool(Tool: slab, bar, oval, rod, taper, dot, bell)`<br>A solid thing out of simple shapes, lit from above in three tones with one ink outline. | ![tool](verbs/tool.png) |
| `metal(), hot(), flat(), glass(a), tint(col, k)`<br>How the last shape of a Tool is finished: polished, glowing, one flat tone, seen through; and all of it coloured over. | ![metal](verbs/metal.png) |
| `Place::along / facing at LOW, MID, 4 and HIGH`<br>A height makes a thing bigger and its shadow longer; it never moves it. | ![place](verbs/place.png) |
| `pipe(h, pts, col, shine)`<br>A round tube along points, each with its own thickness: a hose, a snake, a slide. | ![pipe](verbs/pipe.png) |

### Force and speed

Points with a height: `up(p, h)`.

| | |
|---|---|
| `blade(c, r, a0, a1, w, col, a)`<br>The crescent a swing leaves, sharp at both ends. | ![blade](verbs/blade.png) |
| `beam(p, q, w, col, a)`<br>A beam: white core, two hotter bands, ink outside. | ![beam](verbs/beam.png) |
| `bolt(h, pts, w, col, a, flick)`<br>Lightning along points; another flick, another way. | ![bolt](verbs/bolt.png) |
| `ring3(at, r, w, col, a)`<br>A solid hoop in the air. | ![ring3](verbs/ring3.png) |
| `arc3(at, r, a0, a1, w, col, a)`<br>A part of one: a shake, a bow wave, a sound coming off. | ![arc3](verbs/arc3.png) |
| `blast(at, ang, len, spread, col, u, n)`<br>Sound running out in a cone, n fronts of it. | ![blast](verbs/blast.png) |
| `trail(h, pts, w, col, a)` and `shot(h, path, r, col)`<br>A tail that thins out behind, and a plain glowing shot with one: seldom what you want. | ![trail](verbs/trail.png) |
| `streaks(at, ang, len, wide, col, a)` and `note(at, size, col, tilt)`<br>Speed lines behind something fast, and a note in the air. | ![streaks](verbs/streaks.png) |

### Impacts, and what flies off

`way` is `Some(angle)` for what is thrown one way, `None` for all round. `life` about 0.5 to 1 second, `speed` 4 to 10
balls a second.

| | |
|---|---|
| `star(at, r, col, age, seed)`<br>The impact star: small and full, whole, breaking up into slivers; every hit has one already. | ![star](verbs/star.png) |
| `boom(at, r, age, [outer, middle, inner], seed)`<br>A round explosion that turns to smoke. | ![boom](verbs/boom.png) |
| `crown(at, r, u, col, seed)`<br>Liquid struck hard: it bursts out flat in uneven fingers, loose drops flying on ahead. | ![crown](verbs/crown.png) |
| `thud(fx, at, r, age, seed)`<br>Something heavy coming down on the bare page: ring, dust and torn paper together. | ![thud](verbs/thud.png) |
| `chips(at, way, age, life, n, speed, col, seed)`<br>Hard splinters thrown up, that tumble and lie where they fall. | ![chips](verbs/chips.png) |
| `scraps(at, age, life, n, speed, col, seed)`<br>Torn paper or confetti, that flutters down. | ![scraps](verbs/scraps.png) |
| `splash(at, way, age, life, n, speed, col, seed)`<br>Drops thrown up, gone where they land. | ![splash](verbs/splash.png) |
| `embers(at, way, age, life, n, speed, col, seed)`<br>Sparks: streaks of light with a hot head. | ![embers](verbs/embers.png) |
| `puff(at, r, col, u, seed)` and `dust(at, r, u, seed)`<br>One ball of smoke, and a ring of dust rolling out. | ![puff](verbs/puff.png) |

### Light in the air

A frame keeps its six strongest. `fx.dim(k)` takes the lamp down.

| | |
|---|---|
| `lit(at, col, k, r)` and `glow(at, r, col, k)`<br>A light over the page that falls on paper, notes and balls, and the haze round a hot thing itself. | ![lit](verbs/lit.png) |
| `flash(at, col, k, r, age)`<br>The same light as a flash that dies away; every hit has one already. | ![flash](verbs/flash.png) |

### The balls

`pose` never moves a ball in the game: it is back in its place as soon as no show poses it. Several poses of one ball
add up: a loop over `s.blows` that poses by the turn's beat moves a ball twice as far when two blows strike it. Pose it once a ball,
or by the blow's own `b.age`.

| | |
|---|---|
| `pose(ball, Pose { off, lift, size, squash, way, roll, white, glow })`<br>A real ball acting: here squashed, thrown up, swollen and glowing, rolled and pushed aside. | ![pose](verbs/pose.png) |
| `ghost(side, at, r, a)`<br>A side's ball with its instrument, where there is none: a double, a soul, an afterimage. | ![ghost](verbs/ghost.png) |
| `instrument(side, at, r, turn)`<br>A side's instrument out of its glass, as big as in a ball `r` in radius, turned by `turn`; its shadow comes with it. | ![instrument](verbs/instrument.png) |
| `charge(fx, s, col, k, until)`<br>The wind-up every special may share: strength gathering in the shooter on the beats. | ![charge](verbs/charge.png) |

Without a picture: `no_mat(ball)` leaves out a ball's mat and its gauge for this frame, for a show that takes the mat and draws it
itself; `band(h, pts, col, core, ink, a)` is the bare band the ones above are made of, each point with its own half width;
`shock`, `star` and `flash` are in the shared hit already.

### Points, curves and chance

`page::strike::geom` has what a show reckons with. Use its `sin` and `cos`, never the standard library's: these are the same on
every machine, so a video is.

| | |
|---|---|
| `polar(p, ang, d)`, `off(p, ang, on, across)` | The point `d` away at an angle; `on` ahead and `across` to the right of a way |
| `along(p, q, u)`, `lerp(a, b, u)`, `turn(a, b, u)` | Between two points, two numbers, two angles (the short way round) |
| `angle(p, q)`, `dist(p, q)` | The angle from one to the other, and how far |
| `seg(t, a, b)` | How far `t` is from `a` to `b`, held to 0 to 1: nearly every time in a show starts with it |
| `ei`, `eo`, `eio`, `pop`, `bump` | Slow then fast; fast then slow; both; past its end and back; up and down again |
| `fade(age, life)`, `ring(age, turns, life)` | 1 at the start and gone after `life`; a struck spring swinging out |
| `curve(a, b, c, n)`, `smooth(pts, n)`, `along_path(pts, u)` | A bent line; a smooth one through all the points; a point on a line and its angle |
| `rnd(seed, n)`, `rnd2(seed, n)` | A steady number from 0 to 1, from -1 to 1: chance that is the same in every frame |

`jagged(...)`, `blob(...)` and `inside(...)` make a star, a puddle's edge, and tell whether a point lies in a shape. `mix(a, b, k)`
mixes colours; `BRASS`, `BRASS_HI`, `BRASS_LO`, `SILVER` ..., `SMOKE`, `DUST`, `SCRAP`, `INK` and `WHITE` are there.

### How do I ...

All of this is out of a show that runs (`c` is where it lands, `thing` draws a `Tool` at a `Place`).

```rust
// spinning end over end; and turning like a coin
if let Some(shot) = s.shots.first().filter(|shot| shot.flies()) {
    thing(fx, Place::along(up(shot.head, MID + 1.0), shot.way + 20.0 * shot.gone));
    thing(fx, Place::along(up(shot.head, MID + 1.0), shot.way).scaled(1.0, cos(12.0 * shot.gone)));
}
// lobbed over the page, and rushing in at the end
if let Some(shot) = s.shots.first().filter(|shot| shot.flies()) {
    let (at, way) = shot.at(ei(shot.u));
    thing(fx, Place::along(up(at, MID + 3.0 * bump(shot.u)), way));
}
// dropped from above: its shadow comes in under it by itself, a mark says where
if u > 0.0 && u < 1.0 {
    fx.paper().ring(c, 2.0, 0.16, INK, 0.7 * u);
    thing(fx, Place::facing(up(c, MID + HIGH * (1.0 - ei(u))), 0.0));
}
// a rope, a trunk, a string from the shooter to the head of its shot
if let Some(shot) = s.shots.first() {
    let line: Vec<(P, f64)> = shot.tail(99.0).into_iter().map(|p| (p, 0.3)).collect();
    fx.pipe(MID, &line, RED, 0.2);
}
// eight of them standing up all round
let out = pop(seg(s.age, 0.0, 0.2));
for i in 0..8 {
    let an = f64::from(i) * TAU / 8.0;
    thing(fx, Place::along(up(polar(c, an, 1.4 + 1.6 * out), MID + 0.5), an).scaled(out, out));
}
// a ball tossed up and caught; one that swells as it holds its breath
for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
    let u = seg(b.age, 0.0, 0.7);
    fx.pose(b.ball, Pose { lift: 5.0 * bump(u), roll: 360.0 * u, ..Pose::REST });
}
fx.pose(s.who, Pose { size: 1.0 + 0.2 * s.on(-4.0, -2.0) * (1.0 - s.on(-2.0, -1.8)), ..Pose::REST });
// on the beats: a thump at each, dying away until the next
let thump = fade(s.since(s.b.floor()), 0.25);
fx.pool(s.me, 2.0 + thump, s.col, 0.6 * thump);
// ripped open, with a dark hole under it
fx.hole(&blob(c, 1.8 * eo(seg(s.age, 0.0, 0.15)), 1.0, s.seed), s.seed);
// your own flat shape on the paper: ink round it, then its colour
let star = |r: f64| jagged(c, r, 8, 0.5, 0.2, 0.0, s.seed);
fx.paper().poly(&star(2.1), INK, 1.0).poly(&star(1.9), RED, 1.0);
```

## Do and don't

**Do**

- Let the shooter act. A pose on every beat, a hat, a prop, a deep breath: it is the character, and for a bar there is nobody else
  to look at.
- Give things weight. They fall, bounce once, roll, lie; `dust` where they come down. What is heavy starts late and stops hard.
- Let the struck ball play along: toss it, spin it, flatten it, ring it like a bell.
- Let the paper play along: it bends, tears, soaks, cracks, folds. No other mode can do that.
- Keep the struck ball in sight in the frame of the hit, two thirds of it. Put the big thing beside it, round it, or under it at
  `LOW`.
- Make a fighter's four attacks four different things, with different colours and different movements, and none of them the
  thing the fighter beside it in its family throws.
- Clear up. A second after the hit the page can be read again, and the next shooter starts on a clean one.
- Put a joke where there is room for one. A good one is short.
- **What hits is light**: white, cream or another light colour inside a thick dark line (black only with a bright rim). The page round the
  ball is middle-bright on the hit and dark before it: steel grey, brass, oak and blue have a contrast of 1.2 to 2.3 there and are not seen on
  a phone, cream has 2.8 on the hit and 10 before it.
- **An ending for the ball that is gone.** Half of all specials burst a ball. What does one see then? The empty mat needs its own small joke
  (the duck that sits down on the open pipe, the hat that hangs in the air), between beats 0.5 and 2: at the K.O. the camera stays two beats there
  and goes to the winner.
- **An ordinary attack is three.** One idea with three endings, by count (`s.nth % 3`), the first the clearest: the opening card lies over the
  first attack's wind-up, and one sees it from the hit on only. An ending that winds up on other beats than the first has its own row in
  the table of wind-ups (`AGAIN` in `bf-barfight/src/cues/winds.rs`): the sound and the camera go by it.
- Keep clear of the page's own: the damage number stands at the ball's upper right, a special's banner over the picture's upper left until
  beat 1.2. The joke goes below or to the left.

**Don't**

- **No special that fires the ordinary attack again**, bigger, twice or beside a dome. (`the_ordinary_attack_is_not_a_special` counts it.)
- No glyph with a trail, no ball of light as the whole attack. `fx.shot` and `fx.trail` are for the small ones among many.
- No whole white screen, no flicker, nothing that jumps to the beat over the whole picture. The mode has no flashes: the picture as
  a whole may get brighter or darker by at most 8 levels of 255 from one frame to the next (`--check` says it; the beat after the
  match's last pop may have 18). A big light grows
  over three or four frames; a long one runs out with the thing that gives it, as HIGH C's beam does. A show cannot move the
  camera, and it should not feel as if it did.
- **Nobody speaks.** The owner, on 23 December: "I don't want the fighters to "speak" during their attacks or moves." So no
  speech bubble, no written line, no spoken or shouted word, no stamp, sign or tag with letters on it: say it with a picture
  (no crossed-out picture either: that is a sign). MIC sings without a word.
- No names, no numbers either. The page has the special's name and the damage.
- No ring, ropes, crowd, stage or lamps of a hall. This is a page of music on a desk: things fall on it, grow out of it, are
  printed on it.
- No red light or red star for a blow at the enemy: red says "that was one of its own".
- No shadow of your own: everything solid throws one, close by, as the owner wants it.
- Do not draw the instrument over its own ball again. It is in there. A double is `fx.ghost`.
- Do not cover up the ball that is hit. The thing stops **at its rim**: TUBA's bell strikes with its lip, the tongue lies round the
  near side. Two thirds of the ball show on the hit itself, all of it soon after; the other balls are never covered.
- Do not take the first shot or blow for granted: `let Some(shot) = s.shots.first() else { return };`.
- Do not count pixels. `fx.px()` is there for the rare thing that must be a number of them.
- Do not mirror by hand. `Place::along` keeps a thing seen from the side the right way up on both sides; `s.dir()` is for the rest.
- Nothing by chance but `rnd`, no clock, no standard `sin`, nothing kept between frames.

## The bench

`./target/show/show NAME` finds real matches by itself (against TRUMPET, else TUBA, PIANO, DRUMS, BASS CLARINET, VIOLIN), with the
real instruments in the balls. `--help` lists everything. What you will use:

| | |
|---|---|
| `--attack ordinary` (`lv2`, `lv3`, `low`) | One attack, drawn bigger |
| `--at=-3,-1,0,0.5` or `--at=-1:1:0.1` | These moments, in beats from the hit; a run of them |
| `--end hit` (`pop`, `dome`, `friend`, `miss`, `many`; `note` finds none under the rules of today) | A turn that ends so |
| `--nth 2` | The second of an ordinary attack's three endings (1, 2 or 3) |
| `--side B`, `--balls 1`, `--vs PIANO`, `--bpm 160`, `--pick 2` | From the right-hand side; how many a side; the enemy; the tempo; the second turn that fits |
| `--ball 26`, `--zoom 0.5` | How big the balls are (without it as big as the video's camera has them then); the whole page's zoom |
| `--cell 240x200`, `--whole`, `--look me` | What each cell shows; the whole frame; the shooter all the time |
| `--video` | The frame as the video has it: its own camera, bars and numbers |
| `--strip a.mp4`, `--strip a.gif`, `--slow 3` | It moving, at 30 frames a second; three times slower |
| `--told` | What the show is told, in words |

The sheet of all four shows them at about the size a phone does. Judge there first; the big one is for finding out what is wrong.
Then look at it move. A still hides what stutters, floats or comes late.

## Tests and cost

`show NAME --check` draws every frame of all four attacks, in every way they can end, from both sides, with 1, 3 and 4 balls a
side, as the video sees it, close up and over the page's four corners. It says so when

- a frame between the wind-up and the hit has nothing in it,
- nothing happens on the ball in the very frame of a hit,
- the same frame comes out different the second time,
- something panics,
- the whole picture gets brighter or darker by more than 8 levels of 255 from one frame to the next, in the beat after the match's
  last pop by more than 18 (with the camera held still),
- a frame takes more than 1.5 times as long as without the show on average, or more than 2 times at its slowest.

`cargo test --release -p bf-shows` does the same for all sixty with every sixth frame, but for the last two. There is no test of
how a show looks, and none is wanted: nobody should have to change a test to make a better picture.

What a frame may cost is a rule of the whole mode: twice Boxing's mean frame on average, three times that at its slowest.
`cargo test --release -p bf-content --test bar_frame_cost -- --ignored --nocapture` measures it and says what the shows add.
TRUMPET's and TUBA's take 1.03 to 1.06 times as long as the same frame without them, and up to 1.3 at the slowest. Draw what the
picture needs: one verb is not to be felt. What adds up is hundreds of small parts, and light over the whole frame. Skip what is
out of sight (`fx.seen(p, r)`).

## Working beside others

- Your own fighters' files, and nothing else. The table (`fighters.rs`) already names all sixty.
- What two of your fighters share (a saxophone's body, a bow) goes into one of your files as `pub(super) fn`; the other calls
  `super::alto_sax::body(...)`.
- If a verb is missing, build it in your file out of the pens, `Tool` and `band`. If it should be everybody's, say so to whoever holds
  the engine (`studio/crates/bf-picture/src/page/strike/`) and go on without it. The engine, the bench, the page and Boxing's look
  kit (`boxlook/`) are not yours to change: ten people draw with them.
- One worktree each with its own `studio/target` (1.5 GB; in a shared one you would overwrite each other's `show`), `nice -n 10`,
  `-j 3`: a machine is shared.
- Commit by path, one attack at a time: `git add studio/crates/bf-shows/src/fighters/<name>.rs`.

## Before you say it is done

1. The sheet of all four, at its plain size: would somebody who does not know the fighter say what happens in each row? Forget
   what it should be and ask what you would **call** it. A whale was a mask with two eyes first, a tongue a pink
   tube, a beer a heap of bones. It was never the details: the outline was wrong. Think it filled in black. If it is not what it
   is then, draw its outline again.
2. Beside TUBA's sheet above: as big, as solid, as colourful? Are the four as different from each other as those are?
3. `--at 0`: would that one frame stop somebody who scrolls?
4. `--strip`: does it land on the beat, touch the ball, have weight, and is it gone in time?
5. `--end pop`, `dome`, `friend`, `miss`, `many`; `--side B`; `--balls 1` and `--balls 4`.
6. `--video`: does it still read with the bars and the video's own camera, and does it hide nobody?
7. `--check`: nothing wrong.
8. The file's head says in a sentence what each attack shows; `cargo fmt`; `cargo clippy --release -p bf-shows --all-targets -- -D
   warnings`; commit.
