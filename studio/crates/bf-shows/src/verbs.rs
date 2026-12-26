//! The verbs a show is drawn with, one by one, for the guide's pictures (`docs/studio/bar-fight/shows.md`) and for
//! looking at the engine itself: `cargo run --profile show -p bf-shows --bin show -- --verbs`.

use bf_picture::page::strike::geom::{P, PI, TAU, curve, eo, off, polar, seg, sin};
use bf_picture::page::strike::{
    Act, BRASS, Fx, HIGH, Hit, INK, LOW, MID, Place, Pose, SCRAP, SILVER, SMOKE, Show, Strike, Tool, WHITE, charge,
    hex, jagged, thud, up,
};

const GOLD: [f64; 3] = hex(0xffc830);
const RED: [f64; 3] = hex(0xe23c4a);
const BLUE: [f64; 3] = hex(0x3f7bff);
const BEER: [f64; 3] = hex(0xf0a01c);
const DARK: [f64; 3] = hex(0x2c2440);

/// One verb as the guide shows it.
pub struct Verb {
    /// Its call, as a show writes it.
    pub name: &'static str,
    /// What it draws, in a line.
    pub what: &'static str,
    /// The seconds after its start it is shown at: four moments, or one for what does not move.
    pub ages: &'static [f64],
    /// Draws it round the page point, that many seconds in.
    pub draw: fn(&mut Fx, &Strike, P, f64),
}

const fn verb(
    name: &'static str,
    what: &'static str,
    ages: &'static [f64],
    draw: fn(&mut Fx, &Strike, P, f64),
) -> Verb {
    Verb { name, what, ages, draw }
}

/// What does not move.
const STILL: &[f64] = &[0.0];

/// Every verb.
pub const VERBS: &[Verb] = &[
    verb(
        "paper().disc / ring / poly / line / stroke / arc",
        "paint on the paper, under everything: it covers the print, the lamp's light and the shadows fall on it",
        STILL,
        |fx, _, c, _| {
            fx.paper()
                .disc(off(c, 0.0, -1.7, -0.6), 0.7, hex(0x2a1710), 0.5)
                .ring(off(c, 0.0, 0.2, -0.7), 0.8, 0.16, RED, 0.9)
                .line(off(c, 0.0, -2.4, 0.9), off(c, 0.0, 2.4, 0.9), 0.14, INK, 0.9)
                .stroke(
                    &curve(off(c, 0.0, -2.0, 1.5), c, off(c, 0.0, 2.4, 1.5), 10),
                    0.05,
                    0.4,
                    BLUE,
                    0.8,
                )
                .arc(off(c, 0.0, 1.9, -0.7), 0.6, 0.2, 0.0, 4.2, hex(0x2f7d4a), 0.9);
        },
    ),
    verb(
        "soak(at, r, col, a, seed)",
        "a puddle soaking into the paper, a tide line round it; the staves show through",
        &[0.05, 0.15, 0.3, 0.6],
        |fx, _, c, age| fx.soak(c, 2.0 * eo(age / 0.35 + 0.3), BEER, 1.0 - 0.3 * age, 5),
    ),
    verb(
        "stain().disc / poly / stroke ...",
        "the paper's pen for your own wet shapes: it soaks in, the staves show through",
        STILL,
        |fx, _, c, _| {
            let lick = curve(
                off(c, 0.0, -2.2, 0.9),
                off(c, 0.0, 0.0, -1.8),
                off(c, 0.0, 2.2, 0.7),
                12,
            );
            fx.stain()
                .stroke(&lick, 0.15, 0.62, hex(0xb99a94), 1.0)
                .stroke(&lick, 0.08, 0.5, hex(0xe3c4bf), 1.0);
        },
    ),
    verb(
        "splat(at, r, col, a, seed)",
        "a jagged star of light that a hard blow throws on the page",
        &[0.0, 0.08, 0.16, 0.24],
        |fx, _, c, age| {
            fx.splat(c, 2.1 + 2.0 * age, GOLD, 0.95 * (1.0 - age / 0.3), 3);
        },
    ),
    verb(
        "scorch(at, r, a, seed)",
        "burnt paper, brown to black toward its middle",
        STILL,
        |fx, _, c, _| fx.scorch(c, 2.2, 0.9, 5),
    ),
    verb(
        "cracks(at, r, n, u, a, seed)",
        "cracks that run out from a point as u goes 0 to 1",
        &[0.02, 0.05, 0.1, 0.2],
        |fx, _, c, age| {
            fx.cracks(c, 2.5, 7, eo(age / 0.14), 0.9, 4);
        },
    ),
    verb(
        "press(pts, k)",
        "a shape stamped into the paper, k deep: a seal, a tread, a coin",
        STILL,
        |fx, _, c, _| {
            let round: Vec<P> = (0..20)
                .map(|i| polar(off(c, 0.0, -1.4, 0.0), f64::from(i) * TAU / 20.0, 1.1))
                .collect();
            fx.press(&round, 1.0);
            for i in 0..3 {
                let x = 0.6 + 0.8 * f64::from(i);
                fx.press(
                    &[
                        off(c, 0.0, x, -0.9),
                        off(c, 0.0, x + 0.45, -0.7),
                        off(c, 0.0, x + 0.45, 0.9),
                        off(c, 0.0, x, 0.7),
                    ],
                    0.7,
                );
            }
        },
    ),
    verb(
        "hole(pts, seed)",
        "a hole torn through the page: the dark desk, its torn edge standing up round it",
        STILL,
        |fx, _, c, _| fx.hole(&jagged(c, 1.7, 9, 0.75, 0.25, 0.3, 4), 4),
    ),
    verb(
        "ripple(at, front, wave, n, amp)",
        "the page as water: n rings, wave long and amp high, their first at front; all that is printed shifts",
        &[0.1, 0.25, 0.4, 0.6],
        |fx, _, c, age| {
            fx.ripple(c, 5.0 * age + 0.6, 0.9, 3.0, 0.42 * (1.0 - age / 0.9));
        },
    ),
    verb(
        "ridge(pts, w, amp)",
        "the page folds up along a line: move it, and a wave runs under the staves",
        &[0.0, 0.15, 0.3, 0.45],
        |fx, _, c, age| {
            let x = -1.8 + 8.0 * age;
            fx.ridge(&[off(c, 0.0, x, -1.9), off(c, 0.0, x, 1.9)], 0.8, 1.0);
        },
    ),
    verb(
        "slide(pts, turn, by)",
        "a piece of the page moved, with all that is printed on it; the desk shows where it lay",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, _, c, age| {
            let u = eo(age / 0.3);
            let piece = [
                off(c, 0.0, -1.5, -1.2),
                off(c, 0.0, 1.3, -1.4),
                off(c, 0.0, 1.5, 1.2),
                off(c, 0.0, -1.3, 1.3),
            ];
            fx.slide(&piece, 0.35 * u, (0.7 * u, 0.2 * u));
        },
    ),
    verb(
        "light().disc / ring / poly / line",
        "the same pen in light: it shines by itself, whatever the lamp and the shadows do",
        STILL,
        |fx, _, c, _| {
            fx.light()
                .disc(off(c, 0.0, -1.5, 0.0), 0.8, GOLD, 0.8)
                .disc(off(c, 0.0, -1.5, 0.0), 0.4, WHITE, 0.9)
                .ring(off(c, 0.0, 0.5, 0.0), 0.8, 0.2, BLUE, 0.9)
                .line(off(c, 0.0, 1.8, -1.0), off(c, 0.0, 2.2, 1.0), 0.3, RED, 0.9);
        },
    ),
    verb(
        "pool(at, r, col, k)",
        "a soft pool of coloured light on the page",
        STILL,
        |fx, _, c, _| {
            fx.pool(off(c, 0.0, -1.3, 0.0), 1.6, GOLD, 1.0);
            fx.pool(off(c, 0.0, 1.5, 0.0), 1.3, BLUE, 1.0);
        },
    ),
    verb(
        "lane(p, q, w, col, k)",
        "a lit lane from p to q, for what is about to come down it",
        STILL,
        |fx, _, c, _| fx.lane(off(c, 0.0, -2.6, 0.0), off(c, 0.0, 2.4, 0.0), 1.8, GOLD, 1.0),
    ),
    verb(
        "shock(at, r, u, col)",
        "a shock ring running out flat over the page to r; every hit has one already",
        &[0.04, 0.12, 0.22, 0.32],
        |fx, _, c, age| fx.shock(c, 2.7, seg(age, 0.0, 0.4), GOLD),
    ),
    verb(
        "tool(Tool: slab, bar, oval, rod, taper, dot, bell)",
        "a solid thing out of simple shapes, lit from above in three tones with one ink outline",
        STILL,
        |fx, _, c, _| {
            let mut t = Tool::new(Place::facing(up(c, MID + 0.5), 0.0));
            t.bar(-2.7, -0.4, -1.9, 0.7, BRASS)
                .oval((-1.2, 0.1), 0.45, 0.8, SILVER)
                .metal()
                .rod((-0.5, -0.7), (-0.1, 0.9), 0.22, RED)
                .taper(&[(0.4, -0.5), (0.95, 0.1), (0.75, 0.9)], 0.12, 0.36, BLUE)
                .dot((1.5, 0.75), 0.3, GOLD)
                .hot()
                .bell(1.3, 2.6, 0.2, 0.75, 0.6, BRASS);
            fx.tool(t);
        },
    ),
    verb(
        "metal(), hot(), flat(), glass(a), tint(col, k)",
        "how the last shape of a Tool is finished: polished, glowing, one flat tone, seen through; and all of it coloured over",
        STILL,
        |fx, _, c, _| {
            for (i, x) in [-2.4, -1.2, 0.0, 1.2, 2.4].into_iter().enumerate() {
                let mut t = Tool::new(Place::facing(up(off(c, 0.0, x, 0.0), MID + 0.3), 0.0));
                t.bar(-0.45, -0.9, 0.45, 0.9, GOLD);
                match i {
                    0 => t.metal(),
                    1 => t.hot(),
                    2 => t.flat(),
                    3 => t.glass(0.4),
                    _ => t.tint(RED, 0.6),
                };
                fx.tool(t);
            }
        },
    ),
    verb(
        "Place::along / facing at LOW, MID, 4 and HIGH",
        "a height makes a thing bigger and its shadow longer; it never moves it",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, _, c, age| {
            let h = [LOW, MID, 4.0, HIGH][((age * 10.0 + 0.5) as usize).min(3)];
            let mut t = Tool::new(Place::along(up(c, h), -0.4));
            t.rod((-1.3, 0.0), (0.6, 0.0), 0.24, hex(0xc98f52))
                .bar(0.5, -0.8, 1.3, 0.8, SILVER)
                .metal();
            fx.tool(t);
        },
    ),
    verb(
        "pipe(h, pts, col, shine)",
        "a round tube along points, each with its own thickness: a hose, a snake, a slide",
        STILL,
        |fx, _, c, _| {
            let pts: Vec<(P, f64)> = (0..=24)
                .map(|i| {
                    let u = f64::from(i) / 24.0;
                    (off(c, 0.0, -2.4 + 4.8 * u, 0.8 * sin(u * TAU)), 0.16 + 0.2 * u)
                })
                .collect();
            fx.pipe(2.0, &pts, RED, 0.2);
        },
    ),
    verb(
        "blade(c, r, a0, a1, w, col, a)",
        "the crescent a swing leaves, sharp at both ends",
        &[0.0, 0.04, 0.08, 0.12],
        |fx, _, c, age| {
            let a1 = -2.6 + 3.6 * eo((age + 0.02) / 0.14);
            fx.blade(up(off(c, 0.0, -0.8, 0.4), 2.4), 2.0, a1 - 1.7, a1, 0.8, SILVER, 1.0);
        },
    ),
    verb(
        "beam(p, q, w, col, a)",
        "a beam: white core, two hotter bands, ink outside",
        STILL,
        |fx, _, c, _| {
            fx.beam(
                up(off(c, 0.0, -2.6, 0.5), 2.2),
                up(off(c, 0.0, 2.6, -0.5), 2.2),
                0.9,
                GOLD,
                1.0,
            );
        },
    ),
    verb(
        "bolt(h, pts, w, col, a, flick)",
        "lightning along points; another flick, another way",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, _, c, age| {
            let pts = [off(c, 0.0, -2.5, -0.6), off(c, 0.0, 0.0, 0.7), off(c, 0.0, 2.5, -0.3)];
            fx.bolt(2.2, &pts, 0.24, hex(0x7fd4ff), 1.0, (age * 30.0) as u64);
        },
    ),
    verb(
        "trail(h, pts, w, col, a) and shot(h, path, r, col)",
        "a tail that thins out behind, and a plain glowing shot with one: seldom what you want",
        STILL,
        |fx, _, c, _| {
            let arch = |y: f64, top: f64| curve(off(c, 0.0, -2.6, y), off(c, 0.0, 0.0, top), off(c, 0.0, 2.3, y), 12);
            fx.trail(1.2, &arch(-0.8, -1.8), 0.7, BLUE, 0.8);
            fx.shot(2.2, &arch(1.1, 0.0), 0.42, RED);
        },
    ),
    verb(
        "streaks(at, ang, len, wide, col, a) and note(at, size, col, tilt)",
        "speed lines behind something fast, and a note in the air",
        STILL,
        |fx, _, c, _| {
            fx.streaks(up(off(c, 0.0, 0.6, 0.0), 2.2), 0.0, 2.8, 0.9, WHITE, 1.0);
            fx.note(up(off(c, 0.0, 1.7, 0.3), 2.2), 1.7, INK, -0.2);
        },
    ),
    verb(
        "star(at, r, col, age, seed)",
        "the impact star: small and full, whole, breaking up into slivers; every hit has one already",
        &[0.0, 0.05, 0.12, 0.17],
        |fx, _, c, age| fx.star(up(c, 2.4), 1.7, GOLD, age, 5),
    ),
    verb(
        "boom(at, r, age, [outer, middle, inner], seed)",
        "a round explosion that turns to smoke",
        &[0.02, 0.14, 0.32, 0.6],
        |fx, _, c, age| {
            fx.boom(up(c, 2.2), 1.9, age, [hex(0xc8501c), hex(0xf0a020), hex(0xfff0a0)], 3);
        },
    ),
    verb(
        "crown(at, r, u, col, seed)",
        "liquid struck hard: it bursts out flat in uneven fingers, loose drops flying on ahead",
        &[0.02, 0.1, 0.24, 0.4],
        |fx, _, c, age| fx.crown(up(c, LOW), 2.3, age / 0.5, BLUE, 4),
    ),
    verb(
        "blast(at, ang, len, spread, col, u, n)",
        "sound running out in a cone, n fronts of it",
        &[0.08, 0.16, 0.26, 0.36],
        |fx, _, c, age| {
            fx.blast(up(off(c, 0.0, -2.4, 0.0), 2.2), 0.0, 4.6, 0.62, GOLD, age / 0.42, 4);
        },
    ),
    verb(
        "ring3(at, r, w, col, a)",
        "a solid hoop in the air",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, _, c, age| {
            fx.ring3(up(c, 2.2), 0.6 + 6.0 * age, 0.34, GOLD, 1.0 - 2.4 * age);
        },
    ),
    verb(
        "arc3(at, r, a0, a1, w, col, a)",
        "a part of one: a shake, a bow wave, a sound coming off",
        STILL,
        |fx, _, c, _| {
            for i in 0..3 {
                let r = 1.2 + 1.1 * f64::from(i);
                fx.arc3(up(off(c, 0.0, -1.8, 0.0), 2.2), r, -0.8, 0.8, 0.4, GOLD, 1.0);
            }
        },
    ),
    verb(
        "chips(at, way, age, life, n, speed, col, seed)",
        "hard splinters thrown up, that tumble and lie where they fall",
        &[0.05, 0.15, 0.3, 0.6],
        |fx, _, c, age| fx.chips(up(c, 1.4), None, age, 1.0, 14, 8.0, BRASS, 3),
    ),
    verb(
        "scraps(at, age, life, n, speed, col, seed)",
        "torn paper or confetti, that flutters down",
        &[0.05, 0.15, 0.3, 0.6],
        |fx, _, c, age| fx.scraps(up(c, 0.6), age, 1.1, 12, 8.0, SCRAP, 3),
    ),
    verb(
        "splash(at, way, age, life, n, speed, col, seed)",
        "drops thrown up, gone where they land",
        &[0.05, 0.12, 0.2, 0.3],
        |fx, _, c, age| fx.splash(up(c, 1.0), None, age, 0.7, 16, 8.0, DARK, 3),
    ),
    verb(
        "embers(at, way, age, life, n, speed, col, seed)",
        "sparks: streaks of light with a hot head",
        &[0.03, 0.1, 0.2, 0.35],
        |fx, _, c, age| {
            fx.embers(up(off(c, 0.0, -1.5, 0.0), MID), Some(0.0), age, 0.6, 18, 11.0, GOLD, 3);
        },
    ),
    verb(
        "puff(at, r, col, u, seed) and dust(at, r, u, seed)",
        "one ball of smoke, and a ring of dust rolling out",
        &[0.05, 0.2, 0.35, 0.5],
        |fx, _, c, age| {
            fx.puff(up(off(c, 0.0, -1.6, 0.0), 1.0), 0.9, SMOKE, age / 0.6, 2);
            fx.dust(off(c, 0.0, 1.2, 0.0), 1.3, age / 0.6, 7);
        },
    ),
    verb(
        "thud(fx, at, r, age, seed)",
        "something heavy coming down on the bare page: ring, dust and torn paper together",
        &[0.03, 0.14, 0.3, 0.55],
        |fx, _, c, age| thud(fx, c, 2.4, age, 4),
    ),
    verb(
        "lit(at, col, k, r) and glow(at, r, col, k)",
        "a light over the page that falls on paper, notes and balls, and the haze round a hot thing itself",
        STILL,
        |fx, _, c, _| {
            fx.lit(up(off(c, 0.0, -1.2, 0.0), 1.6), RED, 1.4, 1.9);
            fx.glow(up(off(c, 0.0, 1.6, 0.0), 1.8), 1.5, BLUE, 0.4);
        },
    ),
    verb(
        "flash(at, col, k, r, age)",
        "the same light as a flash that dies away; every hit has one already",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, _, c, age| fx.flash(up(c, 1.8), GOLD, 2.0, 2.4, age),
    ),
    verb(
        "ghost(side, at, r, a)",
        "a side's ball with its instrument, where there is none: a double, a soul, an afterimage",
        STILL,
        |fx, _, c, _| {
            for (i, a) in [0.25, 0.45, 0.8].into_iter().enumerate() {
                fx.ghost(0, up(off(c, 0.0, -1.7 + 1.6 * i as f64, 0.0), 1.9), 1.0, a);
            }
        },
    ),
    verb(
        "instrument(side, at, r, turn)",
        "a side's instrument out of its glass, as big as in a ball `r` in radius, turned; its shadow comes with it",
        STILL,
        |fx, _, c, _| {
            for (i, turn) in [-0.4, 0.0, 0.4].into_iter().enumerate() {
                fx.instrument(0, up(off(c, 0.0, -1.7 + 1.7 * i as f64, 0.0), 0.3), 1.2, turn);
            }
        },
    ),
    verb(
        "pose(ball, Pose { off, lift, size, squash, way, roll, white, glow })",
        "a real ball acting: here squashed, thrown up, swollen and glowing, rolled and pushed aside",
        &[0.0, 0.1, 0.2, 0.3],
        |fx, s, _, age| {
            let pose = match (age * 10.0 + 0.5) as usize {
                0 => Pose {
                    squash: -0.25,
                    way: PI / 2.0,
                    ..Pose::REST
                },
                1 => Pose {
                    lift: 5.0,
                    ..Pose::REST
                },
                2 => Pose {
                    size: 1.25,
                    glow: 1.0,
                    ..Pose::REST
                },
                _ => Pose {
                    off: (0.9, 0.3),
                    roll: 50.0,
                    white: 0.6,
                    ..Pose::REST
                },
            };
            fx.pose(s.who, pose);
        },
    ),
    verb(
        "charge(fx, s, col, k, until)",
        "the wind-up every special may share: strength gathering in the shooter on the beats",
        &[-1.6, -1.1, -0.6, -0.2],
        |fx, s, _, _| charge(fx, s, GOLD, 0.8, 0.0),
    ),
];

/// The first verb that is drawn on the shooter's own ball.
const ON_BALL: usize = VERBS.len() - 2;

/// Where the verb `i` is drawn on a page whose balls stand at `balls`, clear of them, and how long after the hit it
/// starts, seconds: what finds no place on the page has one a second later. No place for one that is drawn on the
/// shooter's ball.
pub fn spot(i: usize, balls: &[P]) -> (Option<P>, f64) {
    if i >= ON_BALL {
        return (None, 0.0);
    }
    let clear = |p: &P| balls.iter().all(|b| (b.0 - p.0).abs() > 4.2 || (b.1 - p.1).abs() > 3.2);
    let spots: Vec<P> = (0..25)
        .map(|k| (3.6 + 6.2 * f64::from(k % 5), 2.8 + 5.8 * f64::from(k / 5)))
        .filter(clear)
        .collect();
    (Some(spots[i % spots.len()]), (i / spots.len()) as f64)
}

/// A show that draws every verb, each on its own spot in its own second.
pub static SHOW: Show = Show {
    ordinary: Act::new(all).hit(Hit::NONE),
    ..Show::STUB
};

fn all(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.solid = 1.0;
    let balls: Vec<P> = s.foes.iter().chain(&s.mates).map(|b| b.at).collect();
    for (i, v) in VERBS.iter().enumerate() {
        let (at, from) = spot(i, &balls);
        let (c, age) = (at.unwrap_or(s.me), s.now - from);
        let (first, last) = (v.ages[0], v.ages[v.ages.len() - 1]);
        if age > first - 1e-6 && age < last + 1e-6 && fx.seen(c, 2.0) {
            (v.draw)(fx, s, c, age);
        }
    }
}
