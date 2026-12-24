//! MARIMBA's show ([`Show`]): its four attacks as Bar Fight's page draws them. In Boxing it throws mallets, and that is
//! all; here its wood is toys and games, and its slowest attack is the national animal of the country whose national
//! instrument it is.
//!
//! - Ordinary, Marble run (bank, plain hit): a wooden marble at the fair, three stalls by turns.
//!   (1) A high striker, its bars the rungs of the tower and the enemy the bell at its top: the mallet tries it, nearly, and
//!   the third time the marble goes all the way up: ding. Then the tower keels over.
//!   (2) Tin cans: they are stacked round the enemy, the marble comes off the page's edge, and they fly; the topmost comes
//!   down last, on the enemy's head.
//!   (3) The run itself: its bars roll out over the page like a mat, the marble plays them all and stops dead in the enemy's
//!   place, which it has knocked into its neighbour; that comes home and wants its mat back.
//! - LV2, TREMOLO (3 shots): whack-a-mole. The enemy ducks into a hole in the page and looks out of the next; the first
//!   mallet falls for it, the second does not.
//! - LV3, DEAD STROKE (freeze): a sloth. It comes down the line at great speed and with no expression, lays its mallet on
//!   the enemy ever so softly, and goes to sleep hugging it for its next turn.
//! - LOW, FIVE OCTAVES (fan, over all): the enemy's half of the page is a rainbow toy xylophone; a giant mallet bounces
//!   up it, a chord a blow, and all of them are thrown up, come down on their bars and are thrown up again.
//!
//! From Boxing: only the mallets, their purple yarn and the rosewood. New: the rest.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, Blow, Col, Fx, Hit, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear,
    Worn, hex, land, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(marble_run).hit(Hit::NONE),
    lv2: Act::new(tremolo).marks(patched).hit(Hit {
        star: 0.0,
        light: 0.3,
        dust: 0.0,
        ..Hit::FULL.in_col(YARN_HI)
    }),
    lv3: Act::new(dead_stroke).hit(Hit {
        star: 0.0,
        light: 0.0,
        chips: 0.0,
        dust: 0.0,
        jolt: 0.0,
        ..Hit::SOFT.in_col(YARN_HI)
    }),
    low: Act::new(five_octaves).hit(Hit {
        star: 0.0,
        light: 0.3,
        dust: 0.0,
        ..Hit::FULL.in_col(AMBER)
    }),
    wears: Some(hugged),
};

const ROSE_LO: Col = hex(0x561e16);
const AMBER: Col = hex(0xe0893c);
const GOLD: Col = hex(0xf4c456);
const YARN: Col = hex(0xa050a0);
const YARN_LO: Col = hex(0x632a66);
const YARN_HI: Col = hex(0xf0c4f0);
const BIRCH: Col = hex(0xf0d6a4);
const CORD: Col = hex(0xf6ead0);
const FUR: Col = hex(0xa38768);
const FUR_LO: Col = hex(0x715a42);
const FUR_HI: Col = hex(0xcbb292);
const MASK: Col = hex(0xf7e8cc);
const PATCH: Col = hex(0x4c3626);
const DARK: Col = hex(0x24150f);

/// The beat a shot lands on.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.age / s.beat
}

/// A mallet, `k` times life size: its yarn head round `head`, its shaft `l` long at the angle `ang` from there.
fn mallet(fx: &mut Fx, head: P3, ang: f64, l: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(head, ang));
    let (rx, ry) = (0.72 * k, 0.86 * k);
    t.taper(&[(0.5 * k, 0.0), (l, 0.0)], 0.12 * k, 0.16 * k, BIRCH)
        .oval((0.0, 0.0), rx, ry, YARN);
    // the windings of its yarn: one way, and over them the other
    for i in 0..4 {
        let x = -0.62 + 0.4 * f64::from(i);
        let y = (1.0 - x * x).max(0.0).sqrt();
        let pts: Vec<P> = (0..=4)
            .map(|j| {
                let v = -0.9 + 0.45 * f64::from(j);
                (rx * (x * (1.0 - 0.25 * v * v) + 0.12 * v), ry * y * v)
            })
            .collect();
        t.taper(&pts, 0.05 * k, 0.05 * k, YARN_LO).flat();
    }
    for i in 0..3 {
        let y = -0.42 + 0.4 * f64::from(i);
        let x = (1.0 - y * y).max(0.0).sqrt();
        let pts = [
            (-0.8 * rx * x, ry * (y - 0.2)),
            (0.0, ry * (y + 0.12)),
            (0.8 * rx * x, ry * (y + 0.2)),
        ];
        t.taper(&pts, 0.055 * k, 0.045 * k, YARN_HI).flat();
    }
    fx.tool(t);
}

/// A thing's way through the air from key to key: its point, how far off that it is, and its height, at the beat `b`.
/// It rises quickly and comes down hard.
fn keyed(b: f64, keys: &[(f64, P, f64, f64)]) -> (P, f64, f64) {
    let k = keys.partition_point(|q| q.0 <= b);
    match (k.checked_sub(1).map(|i| keys[i]), keys.get(k)) {
        (Some(p), Some(&q)) => {
            let u = seg(b, p.0, q.0);
            let v = if q.3 < p.3 { ei(u) } else { eo(u) };
            (along(p.1, q.1, eio(u)), lerp(p.2, q.2, v), lerp(p.3, q.3, v))
        }
        (Some(p), None) => (p.1, p.2, p.3),
        (None, Some(&q)) => (q.1, q.2, q.3),
        (None, None) => ((0.0, 0.0), 0.0, 0.0),
    }
}

// ---- Marble run: a wooden marble at the fair

/// What a marble does to a ball.
const KNOCK: Hit = Hit {
    star: 0.85,
    light: 0.35,
    ..Hit::FULL.in_col(AMBER)
};

/// The ordinary attack: three stalls of the fair, by turns.
fn marble_run(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    match s.nth % 3 {
        0 => high_striker(fx, s, shot),
        1 => tin_cans(fx, s, shot),
        _ => mallet_run(fx, s, shot),
    }
}

/// The blow the marble lands first, and the one on another ball that comes of it later.
fn knocks(s: &Strike) -> (Option<&Blow>, Option<&Blow>) {
    let first = s.blows.iter().find(|b| b.slot == 0);
    let next =
        first.and_then(|f| (s.blows.iter()).find(|b| b.slot > 0 && b.slot < 5 && b.ball != f.ball && !b.friendly));
    (first, next)
}

/// How far under the middle of the ball at its top the tower's foot is, how high it is, and how many bars it has.
const FOOT: f64 = 6.5;
const TALL: f64 = 5.35;
const RUNGS: usize = 8;
/// The beats the mallet comes down on, how far up the marble goes each time, and the beat the tower keels over.
const TRIES: [(f64, f64); 3] = [(-3.0, 0.3), (-2.0, 0.78), (-1.0, 1.0)];
const KEELS: f64 = 2.3;

/// The high striker: a tower of the marimba's own bars, and the ball on top of it is the bell.
fn high_striker(fx: &mut Fx, s: &Strike, shot: &Shot) {
    fx.no_launch();
    let b = s.b;
    let d = s.dir();
    let (first, next) = knocks(s);
    let c = first.map_or_else(|| off(shot.at(1.0).0, shot.at(1.0).1, 1.0, 0.0), |f| f.at);
    // it leans to where there is room for it
    let down = |lean: f64, far: f64| (c.0 - far * sin(lean), c.1 + far * cos(lean));
    let lean = (-3..=3)
        .map(|i| {
            let lean = 0.11 * f64::from(i);
            let room = (s.foes.iter().chain(&s.mates))
                .filter(|o| dist(o.at, c) > 0.5)
                .flat_map(|o| (2..14).map(move |j| dist(o.at, down(lean, 0.5 * f64::from(j)))))
                .fold(2.3, f64::min);
            (room - 0.4 * lean.abs(), lean)
        })
        .fold((f64::MIN, 0.0), |m, q| if q.0 > m.0 { q } else { m })
        .1;
    let foot = down(lean, FOOT);
    let there = pop(s.on(-4.0, -3.55));
    let falls = ei(s.on(KEELS, KEELS + 0.7));
    let lies = s.since(KEELS + 0.7);
    let left = 1.0 - ei(s.on(3.45, 3.95));
    if there < 0.03 || left < 0.03 {
        return;
    }
    let sways = 0.05 * sin(s.t * 9.0) * s.on(1.5, KEELS) * (1.0 - falls);
    let roll = lean + sways - d * (1.5 * falls - 0.1 * ring(lies.max(0.0), 5.0, 0.35) * f64::from(lies > 0.0));
    let place = Place::facing(up(foot, LOW), roll).scaled(left, there * left);
    // where the marble is: how far up the tower
    let (rest, top) = (0.75, FOOT - 1.52);
    let rises = |b: f64| -> f64 {
        let Some(&(t, far)) = TRIES.iter().rfind(|q| q.0 <= b) else {
            return 0.0;
        };
        if far >= 1.0 {
            return seg(b, t, 0.0);
        }
        // up, it thinks about it, and down again
        far * (eo(seg(b, t, t + 0.4)) - ei(seg(b, t + 0.45, t + 0.8)))
    };
    let gone = first.is_some_and(|f| f.popped);
    let along_it = if b < 0.0 {
        lerp(rest, top, rises(b))
    } else if next.is_some() && !gone {
        top
    } else if gone {
        // nobody there: it goes on up, comes down again, and is the bell itself
        FOOT - 0.55 + 6.0 * bump(s.on(0.0, 1.4))
    } else {
        lerp(top, rest, ei(s.on(0.12, 0.8))) + 0.7 * bump(s.on(0.8, 1.1))
    };
    let lit = |i: usize| {
        let y = rung(i);
        let mut lit: f64 = 0.0;
        for &(t, far) in &TRIES {
            let u = (y - rest) / (top - rest) / far;
            if (0.0..1.02).contains(&u) {
                let at = if far >= 1.0 { lerp(t, 0.0, u) } else { t + 0.4 * u * u };
                lit = lit.max(fade(s.since(at), 0.3));
            }
        }
        // ding: from the top all the way down, again and again
        for (j, t) in [0.0, 0.5, 1.0].into_iter().enumerate() {
            let since = s.since(t + 0.045 * (RUNGS - 1 - i) as f64);
            lit = lit.max(fade(since, 0.32) * (1.0 - 0.25 * j as f64));
        }
        lit
    };
    let press = TRIES.iter().map(|q| fade(s.since(q.0), 0.25)).fold(0.0, f64::max);
    tower(fx, place, d, press, lit);
    for &(t, _) in &TRIES {
        let pad = place.point((-1.95 * d, -0.1));
        fx.star(up(pad, MID), 1.0, YARN_HI, s.since(t), s.seed + 7);
        fx.dust(pad, 1.3, seg(b, t, t + 0.8), s.seed + 8);
    }
    // the marble
    let r = 0.56;
    let flown = next.filter(|_| b > 0.12 && !gone);
    if let Some(n) = flown {
        let lands = 0.5 * n.slot as f64;
        let from = place.point((0.0, top));
        let u = s.on(0.12, lands);
        let away = n.way + 1.3;
        let v = s.on(lands, lands + 0.9);
        let rim = off(n.at, angle(from, n.at), -1.3, 0.0);
        let at = off(along(from, rim, u), away, 2.6 * eo(v), 0.0);
        if v < 1.0 {
            let h = MID + 0.8 + 3.0 * bump(u) + 1.6 * bump(v);
            wooden(
                fx,
                up(at, h),
                angle(from, n.at),
                7.0 * u - 6.0 * v,
                r * (1.0 - ei(v)).max(0.05),
            );
        }
    } else if falls < 0.4 {
        let at = place.point((0.0, along_it));
        let h = MID - 0.3 + if gone { 4.5 * bump(s.on(0.0, 1.4)) } else { 0.0 };
        if (-1.0..0.0).contains(&b) {
            fx.streaks(up(at, LOW + 0.1), roll - PI / 2.0, 2.0, 0.8, WHITE, 0.9);
        }
        wooden(fx, up(at, h), roll - PI / 2.0, 1.4 * along_it, r * there.min(1.0));
    }
    if gone && b > 1.4 && b < 2.0 {
        fx.star(up(c, MID + 0.5), 1.2, GOLD, s.since(1.4), s.seed + 21);
    }
    // the mallet that nobody holds: a try, a better one, and then it means it
    let (swing, big) = strikes(s, &TRIES);
    let k = pop(s.on(-3.75, -3.4)) - ei(s.on(0.3, 0.7));
    if k > 0.03 {
        let pad = place.point((-1.95 * d, 0.62 * big));
        let hand = (pad.0 - 3.3 * d, pad.1 - 0.5);
        let a = angle(hand, pad) - d * swing;
        let head = polar(hand, a, dist(hand, pad));
        mallet(fx, up(head, MID + 1.2 + 0.8 * swing), a + PI, 3.9, big * k);
    }
    // whom it is for: it looks down, jumps, trembles, and rings
    if let Some(f) = first.filter(|f| !f.popped) {
        let up_ = lean - PI / 2.0;
        let fright = s.on(-1.0, -0.2) * f64::from(b < 0.0);
        let rings = ring(s.age.max(0.0), 6.0, 1.3) * f64::from(b >= 0.0);
        fx.pose(
            f.ball,
            Pose {
                off: polar(
                    (0.07 * fright * sin(s.t * 70.0), 0.0),
                    up_,
                    0.55 * bump(s.on(-1.75, -1.3)) + 0.3 * bump(s.on(-2.8, -2.4)),
                ),
                roll: if f.shielded { 0.0 } else { 24.0 * rings },
                ..Pose::REST
            },
        );
        if !f.shielded && f.landed() {
            for t in [0.0, 0.5, 1.0] {
                let u = s.on(t, t + 0.55);
                if u > 0.0 && u < 1.0 {
                    for side in [-1.0, 1.0] {
                        let a = up_ + side * 1.35;
                        let far = 1.55 + 1.0 * eo(u);
                        let w = 0.42 * (1.0 - u) * (1.0 - 0.3 * t);
                        fx.arc3(up(c, MID + 0.6), far, a - 0.55, a + 0.55, w, GOLD, 1.0);
                    }
                }
            }
        }
    }
    thud(fx, place.point((0.0, 2.6)), 2.4, lies, s.seed + 9);
    for q in &s.blows {
        let first = q.slot == 0;
        let q = if first {
            Blow {
                way: lean - PI / 2.0,
                rim: down(lean, 1.0),
                ..*q
            }
        } else {
            *q
        };
        land(fx, s, &q, &KNOCK);
    }
}

/// How far back a mallet is swung that comes down on the beats of `tries` (radians), further each time; and how big it is.
fn strikes(s: &Strike, tries: &[(f64, f64)]) -> (f64, f64) {
    let b = s.b;
    let n = tries.len() as f64;
    let mut out = (0.0, 0.95);
    for (i, &(t, _)) in tries.iter().enumerate() {
        let v = (i as f64 + 1.0) / n;
        let from = if i == 0 { t - 0.6 } else { tries[i - 1].0 + 0.2 };
        if b >= from && b < t {
            let (raised, falls) = (eio(seg(b, from, t - 0.32)), ei(seg(b, t - 0.24, t)));
            out.0 = lerp(0.8, 2.1, v) * raised * (1.0 - falls);
        }
        out.1 += 0.22 * v * eio(seg(b, from, t - 0.3));
    }
    out
}

/// How far up the tower its bar `i` lies.
fn rung(i: usize) -> f64 {
    lerp(0.72, TALL - 0.5, i as f64 / (RUNGS - 1) as f64)
}

/// The tower with the middle of its foot at `place`: a cream board, the bars across it, two arms of brass at the top for the
/// bell; its pad on the side `-d`, pressed by `press`.
fn tower(fx: &mut Fx, place: Place, d: f64, press: f64, lit: impl Fn(usize) -> f64) {
    let mut t = Tool::new(place);
    // the pad, its lever and the foot
    let y = -0.12 - 0.2 * press;
    t.taper(&[(0.0, -0.3), (-1.95 * d, y - 0.12)], 0.17, 0.15, BRASS)
        .metal();
    t.oval((-1.95 * d, y), 0.72, 0.24, YARN);
    t.oval((-1.95 * d, y + 0.1), 0.6, 0.14, YARN_HI).flat();
    t.slab(&[(-1.45, -0.55), (1.45, -0.55), (1.12, 0.2), (-1.12, 0.2)], YARN);
    for x in [-0.78, 0.0, 0.78] {
        t.slab(
            &[
                (x - 0.2, -0.5),
                (x + 0.2, -0.5),
                (0.8 * x + 0.17, 0.15),
                (0.8 * x - 0.17, 0.15),
            ],
            CORD,
        )
        .flat();
    }
    // the bell's two arms
    for side in [-1.0, 1.0] {
        let arm = [
            (0.3, TALL - 0.35),
            (0.95, TALL - 0.1),
            (1.22, TALL + 0.55),
            (1.2, TALL + 0.95),
        ];
        t.taper(&smooth(&arm.map(|(x, y)| (side * x, y)), 4), 0.17, 0.13, BRASS)
            .metal();
        t.dot((side * 1.2, TALL + 0.98), 0.2, BRASS_HI);
    }
    t.slab(&[(-0.86, 0.15), (0.86, 0.15), (0.5, TALL), (-0.5, TALL)], hex(0xfff4da));
    for (i, wood) in TOWER.into_iter().enumerate() {
        let (y, u) = (rung(i), i as f64 / (RUNGS - 1) as f64);
        let (l, lit) = (lerp(1.42, 0.82, u), lit(i).clamp(0.0, 1.0));
        let c = mix(wood, hex(0xfffbe0), 0.85 * lit);
        let h = 0.215 + 0.05 * lit;
        t.bar(-l, y - h, l, y + h, c);
        t.bar(-l + 0.12, y + 0.02, l - 0.12, y + 0.12, mix(c, WHITE, 0.45))
            .flat();
        for x in [-0.8, 0.8] {
            t.dot((x * l, y - 0.03), 0.085, hex(0x7a3a24)).flat();
        }
    }
    fx.tool(t);
}

/// Its bars from the bottom up: rosewood as light as the lamp makes it, amber, gold.
const TOWER: [Col; RUNGS] = [
    hex(0xe0603a),
    hex(0xe8703a),
    hex(0xf0823a),
    hex(0xf6953e),
    hex(0xfaa844),
    hex(0xfdba4c),
    hex(0xffcb58),
    hex(0xffdc6c),
];

/// Where the tin cans stand round a ball's middle (to the right, up), and the beat each comes down on.
const STACK: [(P, f64); 5] = [
    ((-1.86, -0.1), -3.5),
    ((1.86, -0.1), -3.5),
    ((-0.98, 1.78), -3.0),
    ((0.98, 1.78), -3.0),
    ((0.0, 3.6), -2.5),
];
/// The beat the topmost comes down on the ball's head.
const CLONK: f64 = 2.0;
/// The bands round them.
const TINS: [Col; 5] = [
    hex(0xff5a6e),
    hex(0x26b6c9),
    hex(0xffc93c),
    hex(0xa95fd0),
    hex(0xff5a6e),
];

/// A tin can upright at `at`, turned by `roll`, `k` of its size, with a band of the colour `col`.
fn tin(fx: &mut Fx, at: P3, roll: f64, k: f64, col: Col) {
    if k < 0.05 {
        return;
    }
    let steel = hex(0xe4eaf4);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.oval((0.0, -0.78), 0.74, 0.22, steel).metal();
    t.bar(-0.74, -0.78, 0.74, 0.74, steel).metal();
    t.bar(-0.74, -0.5, 0.74, 0.44, col);
    t.bar(-0.74, -0.17, 0.74, 0.11, hex(0xfffaf0)).flat();
    for y in [-0.66, 0.58] {
        t.bar(-0.74, y - 0.035, 0.74, y + 0.035, hex(0x8794ad)).flat();
    }
    t.oval((0.0, 0.76), 0.74, 0.25, hex(0xf8fbff));
    t.oval((0.0, 0.75), 0.54, 0.15, hex(0xaab6ca)).flat();
    fx.tool(t);
}

/// Tin cans: they are stacked round the enemy, and the marble comes off the cushion.
fn tin_cans(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let b = s.b;
    let d = s.dir();
    let (first, next) = knocks(s);
    let (rim, came) = shot.at(1.0);
    let c = first.map_or_else(|| off(rim, came, 1.0, 0.0), |f| f.at);
    let gone = first.is_some_and(|f| f.popped);
    let left = 1.0 - ei(s.on(3.4, 3.9));
    // they burst a frame before the picture stands still, so that it shows them flying
    let blown = s.age + 0.07;
    let free = |p: P| -> P {
        let near = (s.foes.iter().chain(&s.mates)).min_by(|x, y| dist(x.at, p).total_cmp(&dist(y.at, p)));
        match near {
            Some(o) if dist(o.at, p) < 2.1 => polar(o.at, angle(o.at, p), 2.1),
            _ => p,
        }
    };
    // which of them goes for the neighbour: the one that stands nearest to it
    let sent = next.map(|n| {
        let far = |i: &usize| dist((c.0 + STACK[*i].0.0, c.1 - STACK[*i].0.1), n.at);
        (0..4).min_by(|x, y| far(x).total_cmp(&far(y))).unwrap_or(0)
    });
    for (i, &((x, y), lands)) in STACK.iter().enumerate() {
        let stands = (c.0 + x, c.1 - y);
        let col = TINS[i];
        if blown < 0.0 || first.is_none() {
            // down it comes, clack
            let u = s.on(lands - 0.42, lands);
            if u <= 0.0 {
                continue;
            }
            let shakes = 0.1 * ring(s.since(lands), 5.0, 0.3) + 0.03 * sin(s.t * 40.0 + x) * s.on(-0.8, 0.0);
            let h = LOW + 6.5 * (1.0 - ei(u));
            tin(fx, up(stands, h), shakes, left * u.clamp(0.3, 1.0), col);
            continue;
        }
        let spin = if x == 0.0 { d } else { x.signum() };
        if i == 4 {
            // the topmost: high up, over and over, and down on the head of whoever sits there
            let u = s.on(-0.05, CLONK);
            let head = (c.0 + 0.1 * d, c.1 - if gone { 0.0 } else { 1.05 });
            let at = along(stands, head, eio(u));
            let wobble = ring(s.since(CLONK).max(0.0), 4.0, 0.6) * f64::from(b > CLONK);
            let roll = 0.16 * d + d * 2.0 * TAU * (eo(u) - 1.0) + 0.35 * wobble;
            let off_ = ei(s.on(3.1, 3.7));
            let at = off(at, 0.0, 2.6 * d * off_, 1.2 * off_ * off_);
            let h = lerp(LOW, MID + 0.8, u) + 7.0 * bump(u) + bump(off_);
            tin(fx, up(at, h), roll + 1.7 * d * off_, left, col);
            continue;
        }
        if let (Some(n), true) = (next, sent == Some(i)) {
            // on to the neighbour's head
            let lands = 0.5 * n.slot as f64;
            let u = s.on(-0.05, lands);
            let head = (n.at.0 - 0.15 * d, n.at.1 - if n.popped { 0.0 } else { 1.05 });
            let wobble = ring(s.since(lands).max(0.0), 4.0, 0.5) * f64::from(b > lands);
            let off_ = ei(s.on(2.9, 3.5));
            let at = off(along(stands, head, u), 0.0, -2.6 * d * off_, 1.2 * off_ * off_);
            let roll = -0.2 * d + spin * TAU * (u - 1.0) + 0.35 * wobble - 1.7 * d * off_;
            let h = lerp(LOW, MID + 0.8, u) + 4.0 * bump(u) + bump(off_);
            tin(fx, up(at, h), roll, left, col);
            continue;
        }
        // the others: out to all sides, a bounce, and there they lie on their backs and roll
        let way = angle(c, stands) + 0.25 * rnd(s.seed, i as u64) * spin;
        let u = seg(blown, 0.0, 0.95);
        let to = free(polar(stands, way, 3.4 + 0.8 * rnd(s.seed, 20 + i as u64)));
        let at = along(stands, to, eo(u));
        let h = LOW + 3.6 * bump(seg(u, 0.0, 0.7)) + 0.9 * bump(seg(u, 0.7, 1.0));
        let roll = spin * (PI / 2.0 + TAU) * eo(u);
        tin(fx, up(at, h), roll, left, col);
    }
    // the ball in the middle of it: it looks up at every can, and it is what is left standing
    if let Some(f) = first.filter(|f| !f.popped) {
        let clack: f64 = STACK.iter().map(|q| fade(s.since(q.1), 0.16)).fold(0.0, f64::max);
        let clonk = fade(s.since(CLONK), 0.3);
        fx.pose(
            f.ball,
            Pose {
                squash: -0.14 * clack - 0.3 * clonk,
                way: PI / 2.0,
                off: (0.05 * sin(s.t * 60.0) * s.on(-1.5, -0.1) * f64::from(b < 0.0), 0.0),
                ..Pose::REST
            },
        );
    }
    if first.is_some() {
        let head = (c.0, c.1 - 1.2);
        fx.star(up(head, MID + 0.5), 1.25, GOLD, s.since(CLONK), s.seed + 31);
        if gone {
            thud(fx, c, 1.5, s.since(CLONK), s.seed + 32);
        }
    }
    // the marble: it takes a run on its own mat, and goes off the cushion
    let r = 0.62;
    if shot.gone < 0.0 {
        let k = pop(s.on(-3.9, -3.6));
        let u = s.on(-3.5, -2.5);
        let back = -0.55 * bump(seg(u, 0.0, 0.5)) - 1.1 * bump(seg(u, 0.5, 1.0));
        let at = off(shot.at(0.0).0, s.way, 1.0 + back, 0.0);
        wooden(fx, up(at, MID + 1.0), s.way, 2.2 * back, r * k);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.5 * back),
                roll: 10.0 * back,
                ..Pose::REST
            },
        );
    } else if shot.flies() {
        let (at, way) = shot.at(ei(shot.u).max(0.35 * shot.u));
        fx.streaks(up(at, MID), way, 3.2, 0.9, CORD, 0.9);
        wooden(fx, up(at, MID + 0.8), way, 14.0 * shot.u, r);
        fx.pool(at, 1.8, GOLD, 0.35);
    } else {
        let u = seg(shot.age, 0.0, 0.9);
        let at = off(rim, came + PI, 0.5 + 3.4 * eo(u), -1.4 * u);
        if u < 1.0 {
            let h = MID + 0.8 + 3.0 * bump(u);
            wooden(fx, up(at, h), came, 14.0 - 8.0 * u, r * (1.0 - ei(u)).max(0.05));
        }
    }
    for q in &s.blows {
        land(fx, s, q, &KNOCK);
    }
}

// ---- its third stall: the run itself

/// The beats the ball is knocked off on, and leaps off the last bar.
const OFF: f64 = -2.5;
const LEAP: f64 = -0.7;
/// The beats it comes down on the last bar again.
const PLINKS: [f64; 4] = [1.0, 1.5, 1.75, 1.88];

/// The wooden way along a shot's: from where to where, in balls, and how many bars.
struct Run<'a> {
    shot: &'a Shot,
    from: f64,
    to: f64,
    n: u32,
}

impl Run<'_> {
    fn of(shot: &Shot) -> Run<'_> {
        let from = 0.75;
        let to = (shot.len - 2.4).max(from + 1.4);
        Run {
            shot,
            from,
            to,
            n: ((to - from) / 0.7).round().max(2.0) as u32,
        }
    }

    /// The point `d` balls along it and the way it runs there: the shot's own way, its bend rounded off.
    fn at(&self, d: f64) -> (P, f64) {
        let at = |d: f64| self.shot.at(d / self.shot.len).0;
        let (a, b, c) = (at(d - 1.0), at(d), at(d + 1.0));
        (
            (0.25 * (a.0 + c.0) + 0.5 * b.0, 0.25 * (a.1 + c.1) + 0.5 * b.1),
            angle(a, c),
        )
    }

    /// How far along its bar `i` lies.
    fn bar(&self, i: u32) -> f64 {
        lerp(self.from, self.to, f64::from(i) / f64::from(self.n - 1))
    }

    /// The beat the ball rolls over the point `d` on.
    fn beat(&self, d: f64) -> f64 {
        lerp(OFF, LEAP, (d - self.from) / (self.to - self.from))
    }
}

/// The wood of the bar `u` of the way up: rose, amber, gold, as light as those of the tower.
fn wood(u: f64) -> Col {
    if u < 0.5 {
        mix(TOWER[0], TOWER[5], 2.0 * u)
    } else {
        mix(TOWER[5], hex(0xffeeb0), 2.0 * u - 1.0)
    }
}

/// A wooden bar across the way `way`: `l` half its length, `w` half its width, sounding by `lit`.
fn bar(fx: &mut Fx, at: P3, way: f64, l: f64, w: f64, col: Col, lit: f64) {
    let c = mix(col, hex(0xfff3cc), 0.72 * lit);
    let q = 0.45 * w;
    let mut t = Tool::new(Place::along(at, way));
    t.slab(
        &[
            (-w, -l + q),
            (-w + q, -l),
            (w - q, -l),
            (w, -l + q),
            (w, l - q),
            (w - q, l),
            (-w + q, l),
            (-w, l - q),
        ],
        c,
    )
    .bar(-0.5 * w, -0.86 * l, 0.3 * w, 0.86 * l, mix(c, WHITE, 0.25))
    .flat()
    .dot((0.0, 0.62 * l), 0.3 * w, CORD)
    .flat()
    .dot((0.0, -0.62 * l), 0.3 * w, CORD)
    .flat();
    fx.tool(t);
}

/// The strokes a struck bar gives off at both its ends.
fn sounds(fx: &mut Fx, at: P, way: f64, l: f64, h: f64, age: f64) {
    let u = seg(age, 0.0, 0.3);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    for side in [-1.0, 1.0] {
        for lean in [-0.5, 0.0, 0.5] {
            let ang = way + side * PI / 2.0 + lean;
            let from = off(at, way, 0.2 * lean, side * l);
            let (r0, r1) = (0.2 + 0.7 * eo(u), 0.5 + 0.75 * eo(u));
            fx.band(
                h,
                vec![
                    (polar(from, ang, r0), 0.09 * (1.0 - u)),
                    (polar(from, ang, r1), 0.05 * (1.0 - u)),
                ],
                GOLD,
                0.0,
                true,
                1.0,
            );
        }
    }
}

/// A wooden ball of the radius `r` with a purple band that rolls along the way `way`, `turned` radians by now.
fn wooden(fx: &mut Fx, at: P3, way: f64, turned: f64, r: f64) {
    let mut t = Tool::new(Place::along(at, way));
    t.dot((0.0, 0.0), r, BIRCH);
    for q in 0..2 {
        let half = (turned / PI + 0.5 * f64::from(q)).rem_euclid(1.0) * PI;
        let c = -cos(half);
        let pts: Vec<P> = (0..=6)
            .map(|j| {
                let y = -0.93 + 0.31 * f64::from(j);
                (r * c * (1.0 - y * y).max(0.0).sqrt(), r * y)
            })
            .collect();
        let w = (0.05 + 0.13 * sin(half)) * r;
        let (w, col) = if q == 0 {
            (1.5 * w, YARN)
        } else {
            (0.4 * w, hex(0xc79a5c))
        };
        t.taper(&pts, w, w, col).flat();
    }
    fx.tool(t);
}

/// The run: a mat of bars, a mallet that knocks the marble off, and what comes of it at the other end.
fn mallet_run(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let run = Run::of(shot);
    for q in &s.blows {
        land(fx, s, q, &KNOCK);
    }
    // whom it knocks off its mat for good or for a while: there the marble stays
    let (first, next) = knocks(s);
    let ousted = first.filter(|f| !f.shielded && shot.on == On::Ball);
    let b = s.b;
    let out = eio(s.on(-3.95, -2.7)) - ei(s.on(2.5, 3.9));
    let front = lerp(run.from - 0.7, run.to + 0.6, out);
    let len = |u: f64| lerp(1.35, 1.05, u);
    if out > 0.0 {
        // the two cords it is strung on
        let last = front.min(run.to + 0.45);
        for side in [-1.0, 1.0] {
            let n = ((last - run.from + 0.45) / 0.45).max(1.0) as u32;
            let pts: Vec<(P, f64)> = (0..=n)
                .map(|i| {
                    let u = f64::from(i) / f64::from(n);
                    let d = lerp(run.from - 0.45, last, u);
                    let (p, way) = run.at(d);
                    (off(p, way, 0.0, side * 0.62 * len(u)), 0.05)
                })
                .collect();
            fx.pipe(0.25, &pts, CORD, 0.2);
        }
        for i in 0..run.n {
            let d = run.bar(i);
            if d > front {
                break;
            }
            let (p, way) = run.at(d);
            if !fx.seen(p, 2.0) {
                continue;
            }
            let u = f64::from(i) / f64::from(run.n - 1);
            let spring = i == run.n - 1;
            let since = s.since(run.beat(d));
            let mut lit = fade(since, 0.32);
            let mut dip = -0.32 * fade(since, 0.16) + 0.12 * ring(since, 6.0, 0.3);
            sounds(fx, p, way, len(u), LOW, since);
            if spring {
                dip = 0.9 * ring(since.max(0.0), 4.5, 0.4) * f64::from(since > 0.0);
                for (j, plink) in PLINKS.into_iter().enumerate().filter(|_| ousted.is_none()) {
                    let since = s.since(plink);
                    lit += fade(since, 0.4) / (1.0 + j as f64);
                    dip -= 0.4 * fade(since, 0.14) / (1.0 + j as f64);
                    if j < 2 {
                        sounds(fx, p, way, len(u), LOW, since);
                    }
                }
            }
            let (l, w) = if spring { (1.05, 0.36) } else { (len(u), 0.27) };
            let h = (0.42 + dip).max(0.05);
            bar(fx, up(p, h), way, l, w, wood(u), lit.min(1.0));
        }
    }
    // the part of it that is still rolled up
    if out > 0.0 && out < 1.0 {
        let r = 0.3 + 0.55 * (1.0 - out).sqrt();
        let (p, way) = run.at(front);
        let l = len(out);
        let mut t = Tool::new(Place::along(up(p, LOW + r), way));
        t.bar(-r, -l, r, l, ROSE_LO);
        for i in 0..13 {
            let a = (front / r + f64::from(i) * TAU / 13.0).rem_euclid(TAU);
            if a < PI {
                let (x, w) = (-r * cos(a), 0.18 * r * sin(a));
                let c = mix(ROSE_LO, mix(wood(out), WHITE, 0.25 * sin(a)), 0.3 + 0.7 * sin(a));
                t.bar(x - w, -l, x + w, l, c).flat();
            }
        }
        fx.tool(t);
    }
    croquet(fx, s, &run);
    // the ball
    if b < -3.15 || front < run.to - 0.2 && b > 2.0 {
        return;
    }
    let (p0, _) = run.at(run.from);
    let (p1, way1) = run.at(run.to);
    let bonk = off(shot.at(1.0).0, shot.at(1.0).1, -0.5, 0.0);
    let (stand, r) = (1.15, 0.8);
    if let (Some(f), true) = (ousted, b >= 0.0) {
        in_its_place(fx, s, f, next, bonk, r);
        return;
    }
    let (at, h, way, turned) = if b < OFF {
        let u = s.on(-3.15, -2.85);
        let h = stand + 5.0 * (1.0 - ei(u)) + 0.35 * bump(s.on(-2.85, -2.68));
        (p0, h, run.at(run.from).1, 0.3)
    } else if b < LEAP {
        let d = lerp(run.from, run.to, s.on(OFF, LEAP));
        let (p, way) = run.at(d);
        (p, stand, way, 0.3 + (d - run.from) / r)
    } else if b < 0.0 {
        let u = s.on(LEAP, 0.0);
        let h = lerp(stand, 2.3, u) + 3.4 * bump(u);
        (along(p1, bonk, u), h, way1, 9.0 * u)
    } else {
        let u = s.on(0.0, PLINKS[0]);
        let mut h = lerp(2.3, stand, u) + 4.2 * bump(u);
        for (j, w) in PLINKS.windows(2).enumerate() {
            h += [1.3, 0.35, 0.1][j] * bump(s.on(w[0], w[1]));
        }
        (along(bonk, p1, u), h, way1, -7.0 * u - 0.9 * s.on(1.0, 1.9))
    };
    if b > OFF && b < LEAP {
        fx.streaks(up(at, h), way, 1.6, 0.9, CORD, 0.8);
    }
    wooden(fx, up(at, h), way, turned, r);
}

/// The beat the ousted ball is home again on.
const HOME: f64 = 2.6;

/// The marble comes from `bonk` and stops dead in the place of the ball it hits, as in the toy with the five steel balls; that
/// one rolls into its neighbour, looks back, sees who is lying on its mat, and comes and rolls it off.
fn in_its_place(fx: &mut Fx, s: &Strike, f: &Blow, next: Option<&Blow>, bonk: P, r: f64) {
    let b = s.b;
    let sent = next.map_or(f.way, |n| angle(f.at, n.at));
    let far = next.map_or(3.0, |n| (dist(f.at, n.at) - 1.95).max(0.6));
    let there = next.map_or(0.9, |n| 0.5 * n.slot as f64);
    let (mut c, mut way, mut turned) = (along(bonk, f.at, eo(s.on(0.0, 0.3))), sent, 2.0 * eo(s.on(0.0, 0.3)));
    let mut left = 1.0;
    if f.popped {
        // nobody left to want it back: it turns on the spot, pleased with itself
        turned += 9.0 * eo(s.on(0.3, 2.6));
        left = 1.0 - ei(s.on(3.2, 3.7));
    } else {
        // away, a bump, a little way back; it sees; and home at a run
        let out = far * eo(s.on(0.03, there)) - 0.45 * eo(s.on(there, there + 0.5));
        let u = ei(s.on(1.75, HOME));
        let d = out * (1.0 - u);
        let sees = bump(s.on(1.45, 1.75));
        fx.pose(
            f.ball,
            Pose {
                off: polar((0.0, 0.0), sent, d),
                roll: (d * 180.0 / PI) * cos(sent).signum()
                    + 14.0 * ring(s.since(HOME).max(0.0), 4.0, 0.5) * f64::from(b > HOME),
                lift: 1.1 * sees,
                ..Pose::REST
            },
        );
        let touch = 1.0 + r;
        if b > 1.75 && d < touch {
            // it is rolled off the mat, on over the page, and away
            let on = (touch - d) + 2.6 * eo(s.on(HOME, 3.6));
            way = sent + PI;
            c = polar(f.at, way, on);
            turned = on / r;
            left = 1.0 - ei(s.on(3.1, 3.7));
        }
    }
    if left > 0.05 {
        wooden(fx, up(c, MID - 0.2), way, turned, r * left);
    }
}

/// The mallet that knocks the ball off, as one does at croquet.
fn croquet(fx: &mut Fx, s: &Strike, run: &Run) {
    let k = pop(s.on(-3.6, -3.2)) - ei(s.on(-1.9, -1.55));
    if k <= 0.02 {
        return;
    }
    let (p, way) = run.at(run.from);
    // held from the side that has more room
    let side = if p.1 > 0.5 * s.page.1 { -1.0 } else { 1.0 };
    let side = if cos(way) > 0.0 { side } else { -side };
    let back = -1.25 * eio(s.on(-3.2, -2.78)) * (1.0 - ei(s.on(-2.78, OFF)));
    let swing = back + 0.85 * eo(s.on(OFF, -2.1));
    let hand = off(p, way, -0.75, side * 3.0);
    let ang = way - side * PI / 2.0 + side * swing;
    let head = polar(hand, ang, 3.0);
    mallet(fx, up(head, 2.0 + 0.8 * swing.abs()), ang + PI, 3.4, 0.85 * k);
}

// ---- TREMOLO: whack-a-mole

/// How far from its place the other holes are, and how wide they are.
const APART: f64 = 2.85;
const HOLE: f64 = 1.26;

/// The game: the enemy that plays the mole, the three holes (the last its own place), and where it is hit each time.
struct Game {
    ball: Option<usize>,
    /// The way to the shooter, whose mallets they are.
    base: f64,
    holes: [P; 3],
    /// The beat of each blow and where it falls.
    whacks: Vec<(f64, P, bool)>,
    /// The beat it is popped on, if it is.
    pops: f64,
    /// Whether it wears a dome, which has to break before it can duck.
    domed: bool,
}

fn game(s: &Strike) -> Game {
    let home = s.blows.first().map_or(s.to, |b| b.at);
    let ball = s.blows.first().map(|b| b.ball);
    let (w, h) = s.page;
    let others: Vec<P> = (s.foes.iter().chain(&s.mates))
        .map(|o| o.at)
        .filter(|&p| dist(p, home) > 0.5)
        .collect();
    let room = |a: f64| {
        let p = polar(home, a, APART);
        let page = p.0.min(w - p.0).min(p.1 - 1.0).min(h - p.1) - 1.5;
        let near = others.iter().map(|&o| dist(o, p)).fold(9.0, f64::min) - 2.6;
        near.min(page).min(0.0) + 0.12 * cos(a).abs()
    };
    let best = |ok: &dyn Fn(f64) -> bool| {
        (0..16)
            .map(|i| f64::from(i) * TAU / 16.0 + 0.2)
            .filter(|&a| ok(a))
            .fold((f64::MIN, 0.0), |b, a| if room(a) > b.0 { (room(a), a) } else { b })
            .1
    };
    let a = best(&|_| true);
    let c = best(&|x| cos(x - a) < -0.3);
    let holes = [polar(home, a, APART), polar(home, c, APART), home];
    // (what a popped ball left over flies on to another one: no mallet's blow)
    let mine: Vec<&Blow> = s.blows.iter().filter(|b| Some(b.ball) == ball).collect();
    let popped = mine.iter().find(|b| b.popped).map(|b| 0.5 * b.slot as f64);
    let pops = popped.unwrap_or(99.0);
    let domed = mine.iter().any(|b| b.shielded);
    let whacks = (s.shots.iter().take(3).enumerate())
        .map(|(k, shot)| {
            let beat = lands(s, shot);
            let hits = mine.iter().any(|b| (0.5 * b.slot as f64 - beat).abs() < 0.1);
            let at = if shot.on == On::Note && !hits {
                shot.at(1.0).0
            } else if domed && k == 0 || (beat - pops).abs() < 0.1 {
                home
            } else {
                holes[k]
            };
            (beat, at, hits)
        })
        .collect();
    Game {
        ball,
        base: angle(home, s.me),
        holes,
        whacks,
        pops,
        domed,
    }
}

/// The mole at the beat `b`: where it is, and how far it is up out of its hole.
fn mole(g: &Game, b: f64) -> (P, f64) {
    let home = g.holes[2];
    let at = |k: usize| g.whacks.get(k).map_or(home, |w| w.1);
    let hit = |k: usize| g.whacks.get(k).is_some_and(|w| w.2);
    let up = |a: f64| pop(seg(b, a, a + 0.24));
    let down = |a: f64| 1.0 - ei(seg(b, a, a + 0.2));
    if b < 0.0 {
        if g.domed || !hit(0) {
            (home, 1.0)
        } else if b < -1.6 {
            (home, down(-2.35))
        } else if b < -0.5 {
            // it looks out of the one it will be hit in second
            (g.holes[1], 0.62 * (eo(seg(b, -1.3, -1.05)) - ei(seg(b, -0.72, -0.6))))
        } else {
            (at(0), up(-0.44))
        }
    } else if b < 0.5 {
        (at(0), down(0.14))
    } else if b < 1.5 {
        let p = if hit(1) { at(1) } else { g.holes[1] };
        (p, if b < 1.0 { up(0.6) } else { down(1.14) })
    } else if b < 2.6 {
        (home, if b < 2.0 { up(1.55) } else { down(2.14) })
    } else {
        (home, eo(seg(b, 3.0, 3.35)))
    }
}

/// LV2.
fn tremolo(fx: &mut Fx, s: &Strike) {
    let g = game(s);
    let b = s.b;
    let home = g.holes[2];
    // the holes
    for (i, &p) in g.holes.iter().enumerate() {
        let r = HOLE * (pop(s.on(-3.2 + 0.2 * i as f64, -2.9 + 0.2 * i as f64)) - ei(s.on(3.4, 3.65)));
        if r > 0.1 && fx.seen(p, 2.0) {
            let pts: Vec<P> = (0..22u32)
                .map(|j| {
                    let ruff = 1.0 + 0.05 * (rnd(s.seed + i as u64, u64::from(j)) - 0.5);
                    polar(p, f64::from(j) * TAU / 22.0, r * ruff)
                })
                .collect();
            fx.hole(&pts, s.seed + i as u64);
        }
    }
    // the mole
    let (p, out) = mole(&g, b);
    let alive = b < g.pops;
    if let (Some(ball), true) = (g.ball, alive) {
        let last = g.whacks.iter().rfind(|w| w.0 <= b && w.2);
        let since = last.map_or(9.0, |w| s.since(w.0));
        let looks = bump(s.on(-0.25, -0.02)) - bump(s.on(0.8, 0.98)) + ring(s.since(1.72).max(0.0), 2.6, 0.5)
            - 0.7 * bump(s.on(-1.1, -0.72))
            + 0.6 * ring(s.since(3.3).max(0.0), 1.3, 0.9);
        fx.pose(
            ball,
            Pose {
                off: (p.0 - home.0, p.1 - home.1 - 0.16 * out * f64::from(b > -2.4 && b < 3.4)),
                size: lerp(0.1, 1.0, out),
                squash: -0.4 * fade(since, 0.16) - 0.1 * bump(s.on(-2.75, -2.4)),
                way: PI / 2.0,
                roll: 24.0 * looks + 6.0 * ring(s.since(-2.8).max(0.0), 5.0, 0.3),
                ..Pose::REST
            },
        );
        // a lump for every blow, one on top of the other
        let lumps = g.whacks.iter().filter(|w| w.2 && w.0 < b).count();
        let glass = s.blows.first().map_or(WHITE, |q| q.glass);
        let k = out * (1.0 - ei(s.on(4.0, 4.4)));
        let mut y = p.1 - 0.94 * k;
        for (j, w) in g.whacks.iter().filter(|w| w.2).take(lumps).enumerate() {
            let r = [0.46, 0.36, 0.27][j.min(2)] * k * pop(seg(b, w.0 + 0.02, w.0 + 0.3));
            if k < 0.3 || r < 0.05 {
                break;
            }
            y -= 0.62 * r;
            let mut t = Tool::new(Place::facing((p.0 + 0.05 * rnd(3, j as u64), y, MID + 0.3), 0.0));
            t.dot((0.0, 0.0), r, mix(glass, hex(0xffb0a8), 0.55))
                .dot((-0.3 * r, 0.32 * r), 0.22 * r, WHITE)
                .flat();
            fx.tool(t);
            y -= 0.75 * r;
        }
        // and it sees stars
        let u = s.on(3.1, 4.3);
        if u > 0.0 && u < 1.0 {
            for j in 0..3 {
                let a = 5.5 * u + f64::from(j) * TAU / 3.0;
                let q = (home.0 + 1.35 * cos(a), home.1 - 1.5 + 0.42 * sin(a));
                let h = if sin(a) > 0.0 { MID + 1.0 } else { LOW };
                twinkle(fx, up(q, h), 0.34 * bump(u).sqrt(), 3.0 * a);
            }
        }
    }
    whack(fx, s, &g);
}

/// A little star with four points.
fn twinkle(fx: &mut Fx, at: P3, r: f64, turned: f64) {
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                turned + f64::from(i) * PI / 4.0,
                if i % 2 == 0 { r } else { 0.4 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, YARN_HI);
    fx.tool(t);
}

/// The two mallets: the first falls for the hole the mole looked out of, and waits there for it.
fn whack(fx: &mut Fx, s: &Strike, g: &Game) {
    let b = s.b;
    let home = g.holes[2];
    let at = |k: usize| g.whacks.get(k).map_or(home, |w| w.1);
    let hit = |k: usize| g.whacks.get(k).is_some_and(|w| w.2);
    let far = |a: f64| polar(home, a, 5.0);
    // which side of the way to the shooter each comes from
    let side = |p: P| {
        if sin(angle(home, p) - g.base) >= 0.0 { 1.0 } else { -1.0 }
    };
    let (one, two) = (at(1), at(0));
    let sides = if side(one) == side(two) {
        (side(one), -side(one))
    } else {
        (side(one), side(two))
    };
    let (a1, a2) = (g.base + 0.5 * sides.0, g.base + 0.5 * sides.1);
    // on a ball its head stops at the rim, on the page in the middle of the hole
    let rim = |k: usize| if hit(k) { (1.42, 2.7) } else { (0.0, 0.8) };
    let (r0, r1, r2) = (rim(0), rim(1), rim(2));
    let fake = g.holes[1];
    // first they roll on the page before the shooter, left, right, left, right: that is what a tremolo is
    let warm = |side: f64| off(s.me, s.way, 2.1, 0.85 * side);
    let first = [
        (-2.1, warm(sides.0), 0.0, 1.4),
        (-1.7, far(a1), 1.5, 6.0),
        (-1.2, fake, 2.0, 5.0),
        (-0.74, fake, 2.4, 5.8),
        (-0.56, fake, 0.0, 0.8),
        (-0.38, fake, 0.0, 0.8),
        (0.05, fake, 1.9, 5.0),
        (0.35, fake, 2.0, 5.2),
        (0.8, one, 2.4, 5.6),
        (1.0, one, r1.0, r1.1),
        (1.16, one, r1.0 - 0.1, r1.1),
        (1.55, at(2), 2.2, 5.0),
        (1.8, at(2), 2.4, 5.6),
        (2.0, at(2), r2.0, r2.1),
        (2.16, at(2), r2.0 - 0.1, r2.1),
        (2.7, far(a1), 2.0, 6.5),
        (3.1, far(a1), 9.0, 7.0),
    ];
    let second = [
        (-2.1, warm(sides.1), 0.0, 1.4),
        (-1.6, far(a2), 1.5, 6.0),
        (-1.3, far(a2), 1.5, 6.0),
        (-0.8, two, 2.2, 5.4),
        (-0.2, two, 2.4, 5.8),
        (0.0, two, r0.0, r0.1),
        (0.16, two, r0.0 - 0.1, r0.1),
        (0.6, two, 2.0, 5.2),
        (1.2, at(2), 2.2, 5.2),
        (1.8, at(2), 2.4, 5.6),
        (2.0, at(2), r2.0, r2.1),
        (2.16, at(2), r2.0 - 0.1, r2.1),
        (2.7, far(a2), 2.0, 6.5),
        (3.1, far(a2), 9.0, 7.0),
    ];
    if b > -3.85 && b <= -2.1 {
        let come = 1.0 - eo(s.on(-3.85, -3.5));
        for (i, (ang, side)) in [(a1, sides.0), (a2, sides.1)].into_iter().enumerate() {
            let beats = (4.0 * b + i as f64).rem_euclid(2.0) / 2.0;
            let q = polar(warm(side), ang, 7.0 * come + 0.5 * bump(beats));
            mallet(fx, up(q, 1.2 + 2.4 * bump(beats) + 4.0 * come), ang, 15.0, 0.95);
            if come <= 0.0 {
                sounds(fx, warm(side), ang, 0.7, MID, beats * s.beat / 2.0);
            }
        }
    }
    for (keys, ang) in [(&first[..], a1), (&second[..], a2)] {
        let (from, to) = (keys[0].0, keys[keys.len() - 1].0);
        if b < from || b > to {
            continue;
        }
        let (p, back, h) = keyed(b, keys);
        mallet(fx, up(polar(p, ang, back), h), ang, 15.0, 0.95);
    }
    // whoever else is hit gets a plain knock
    for q in s.blows.iter().filter(|q| Some(q.ball) != g.ball) {
        fx.star(up(q.rim, MID + 1.0), 1.5, YARN_HI, q.now, s.seed + q.i as u64);
    }
    // it hits nothing but paper, and hard
    let miss = s.since(-0.56);
    if miss > 0.0 {
        fx.dust(fake, 1.6, seg(miss, 0.0, 0.5), s.seed);
    }
    for w in &g.whacks {
        let since = s.since(w.0);
        if since > 0.0 && since < 0.4 {
            let from = if w.0 > 0.5 && w.0 < 1.5 { a1 } else { a2 };
            let p = if w.2 { polar(w.1, from, 0.9) } else { w.1 };
            for j in 0..5 {
                let a = from + 0.55 * (f64::from(j) - 2.0) + 0.25;
                let u = eo(seg(since, 0.0, 0.3));
                let k = 1.0 - seg(since, 0.1, 0.3);
                fx.band(
                    MID + 1.5,
                    vec![
                        (polar(p, a, 0.8 + 0.9 * u), 0.12 * k),
                        (polar(p, a, 1.3 + 1.2 * u), 0.05 * k),
                    ],
                    YARN_HI,
                    0.0,
                    true,
                    1.0,
                );
            }
        }
    }
}

/// What it leaves: the holes, patched with tape.
fn patched(fx: &mut Fx, s: &Strike) {
    let g = game(s);
    for (i, &p) in g.holes.iter().enumerate() {
        let u = s.on(3.5 + 0.12 * i as f64, 3.75 + 0.12 * i as f64);
        if u <= 0.0 || !fx.seen(p, 2.5) {
            continue;
        }
        let mut pen = fx.paper();
        pen.ring(p, 1.02, 0.1, hex(0x7a5a44), 0.5 * u);
        for (j, a) in [0.75, -0.7].into_iter().enumerate() {
            let a = a + 0.2 * (rnd(s.seed, (3 * i + j) as u64) - 0.5);
            let l = 1.75 * eo(seg(u, 0.4 * j as f64, 0.6 + 0.4 * j as f64));
            if l < 0.1 {
                continue;
            }
            let w = 0.36;
            let tape = |k: f64, l: f64| -> Vec<P> {
                vec![
                    off(p, a, -l, -w * k),
                    off(p, a, -l + 0.12, 0.0),
                    off(p, a, -l, w * k),
                    off(p, a, l, w * k),
                    off(p, a, l - 0.12, 0.0),
                    off(p, a, l, -w * k),
                ]
            };
            pen.poly(&tape(1.15, l + 0.05), hex(0x8d6f52), 0.4)
                .poly(&tape(1.0, l), hex(0xf3dfa8), 0.86)
                .poly(&tape(0.3, l - 0.1), hex(0xfff4d0), 0.5);
        }
    }
}

// ---- DEAD STROKE: a sloth

/// A sloth's face round `c` in a tool's own page, `k` times its size, its eyes open by `eyes`.
fn face(t: &mut Tool, (x, y): P, k: f64, eyes: f64) {
    for (dx, dy) in [(-0.2, 0.68), (0.02, 0.74), (0.2, 0.66)] {
        t.taper(
            &[(x + 0.5 * dx * k, y + 0.42 * k), (x + dx * k, y + dy * k)],
            0.1 * k,
            0.02 * k,
            FUR,
        );
    }
    t.oval((x, y), 0.64 * k, 0.56 * k, FUR)
        .oval((x, y - 0.03 * k), 0.52 * k, 0.43 * k, MASK)
        .flat();
    for side in [-1.0, 1.0] {
        // the dark stripe that droops from its eye
        t.taper(
            &[
                (x + side * 0.12 * k, y + 0.12 * k),
                (x + side * 0.26 * k, y + 0.05 * k),
                (x + side * 0.46 * k, y - 0.14 * k),
            ],
            0.115 * k,
            0.06 * k,
            PATCH,
        )
        .flat();
        let e = (x + side * 0.2 * k, y + 0.07 * k);
        if eyes > 0.15 {
            t.oval(e, 0.085 * k, 0.085 * k * eyes.min(1.0), WHITE)
                .flat()
                .oval((e.0, e.1 - 0.01 * k), 0.055 * k, 0.062 * k * eyes.min(1.0), DARK)
                .flat();
        } else {
            t.taper(
                &[
                    (e.0 - 0.085 * k, e.1 + 0.015 * k),
                    (e.0, e.1 - 0.04 * k),
                    (e.0 + 0.085 * k, e.1 + 0.015 * k),
                ],
                0.022 * k,
                0.022 * k,
                MASK,
            )
            .flat();
        }
    }
    t.oval((x, y - 0.07 * k), 0.1 * k, 0.07 * k, DARK).flat().taper(
        &[
            (x - 0.24 * k, y - 0.16 * k),
            (x - 0.1 * k, y - 0.24 * k),
            (x + 0.1 * k, y - 0.24 * k),
            (x + 0.24 * k, y - 0.16 * k),
        ],
        0.024 * k,
        0.024 * k,
        PATCH,
    );
    t.flat();
}

/// Three claws at `p` in a tool's own page that point the way `ang`.
fn claws(t: &mut Tool, p: P, ang: f64, k: f64) {
    for i in -1..=1 {
        let a = ang + 0.32 * f64::from(i);
        let q = off(p, ang, 0.05 * k, 0.09 * k * f64::from(i));
        let m = polar(q, a, 0.16 * k);
        t.taper(&[q, m, polar(m, a - 0.7, 0.13 * k)], 0.05 * k, 0.018 * k, MASK);
    }
}

/// The rope: a line of the staff that is taut from the shooter to past the enemy, and gives where the sloth hangs.
struct Rope {
    from: P,
    to: P,
}

impl Rope {
    fn of(s: &Strike, c: P) -> Rope {
        let dir = s.dir();
        let (y0, y1) = (s.me.1 - 3.3, c.1 - 3.35);
        Rope {
            from: (s.me.0 - 5.0 * dir, y0),
            to: (c.0 + 9.0 * dir, y1),
        }
    }

    fn y(&self, s: &Strike, c: P, x: f64) -> f64 {
        lerp(
            self.from.1,
            self.to.1,
            eio(seg((x - s.me.0) / (c.0 - s.me.0), 0.1, 0.72)),
        )
    }
}

/// The sloth on its rope at the page point `at`: `roll` is how it swings (radians), `reach` how far its mallet has come
/// down onto the page point `tip`, and `climb` which of its limbs is on its way.
struct Hanging {
    at: P,
    dir: f64,
    roll: f64,
    tip: Option<P>,
    climb: f64,
    eyes: f64,
    wind: f64,
}

fn hanging(fx: &mut Fx, h: &Hanging) {
    let k = 1.2;
    let place = Place::facing(up(h.at, MID + 0.5), h.roll).scaled(h.dir, 1.0);
    let hand = |x: f64, on: f64| (k * (x + 0.28 * on), k * (0.02 - 0.32 * bump(seg(on, 0.02, 0.98))));
    let step = |i: f64| seg(h.climb, i, i + 1.0);
    // behind it: the far arm and leg
    let mut t = Tool::new(place);
    for (hip, on, x) in [((0.5, -0.8), step(1.0), 0.66), ((-0.55, -0.85), step(3.0), -0.5)] {
        let q = hand(x, on);
        t.taper(
            &[(k * hip.0, k * hip.1), (k * (0.5 * (hip.0 + x) - 0.1), -0.42 * k), q],
            0.2 * k,
            0.13 * k,
            FUR_LO,
        );
        claws(&mut t, q, PI / 2.0 - 0.2, k);
    }
    // its body: a hammock of fur, the belly up
    t.oval((-0.02 * k, -1.12 * k), 0.98 * k, 0.56 * k, FUR)
        .oval((0.0, -0.95 * k), 0.7 * k, 0.3 * k, FUR_HI)
        .flat();
    for i in 0..7u64 {
        let x = -0.75 + 0.22 * i as f64;
        let y = -1.12 - 0.5 * (1.0 - x * x).max(0.0).sqrt();
        let l = 0.18 + 0.12 * rnd(9, i);
        t.taper(
            &[
                (k * x, k * (y + 0.1)),
                (k * (x - 0.05 - 0.5 * h.wind), k * (y - l + 0.2 * h.wind)),
            ],
            0.12 * k,
            0.02 * k,
            FUR,
        );
    }
    // before it: the near leg, and the near arm where it carries no mallet
    let q = hand(-0.78, step(2.0));
    t.taper(
        &[(-0.6 * k, -1.05 * k), (-0.92 * k, -0.5 * k), q],
        0.23 * k,
        0.15 * k,
        FUR,
    );
    claws(&mut t, q, PI / 2.0 - 0.2, k);
    fx.tool(t);
    // the near arm with the mallet, behind its head: whatever it does, one sees its face
    let shoulder = place.point((0.42 * k, -1.02 * k));
    let rest = place.point((1.75 * k, -0.55 * k));
    let tip = h.tip.unwrap_or(rest);
    let ang = angle(tip, shoulder);
    let grip = polar(tip, ang, 0.62 * dist(tip, shoulder));
    mallet(fx, up(tip, MID + 0.55), ang, 0.72 * dist(tip, shoulder), 0.6);
    let bend = off(along(shoulder, grip, 0.5), ang, 0.0, 0.18 * h.dir);
    let mut arm = Tool::new(Place::page(MID + 0.6));
    arm.taper(&[shoulder, bend, grip], 0.25 * k, 0.15 * k, FUR);
    fx.tool(arm);
    let mut head = Tool::new(Place {
        at: up(h.at, MID + 0.7),
        ..place
    });
    face(&mut head, (1.02 * k, -1.16 * k), 1.08 * k, h.eyes);
    fx.tool(head);
}

/// LV3.
fn dead_stroke(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let dir = s.dir();
    let c = s
        .blows
        .first()
        .map_or(s.shots.first().map_or(s.to, |q| q.at(1.0).0), |q| q.at);
    let rope = Rope::of(s, c);
    let stays = !s.given.iter().any(|g| g.what == Wear::Frozen);
    // (what comes after its boop is none of the sloth's: a note that joins a chord, what a popped ball left over)
    for q in s.blows.iter().skip(1).filter(|q| q.landed()) {
        fx.star(up(q.rim, MID + 1.0), 1.1, YARN_HI, q.now, s.seed + q.i as u64);
    }
    // the rope: it is pulled out of the staff, and let go again
    let (go, end) = if stays { (3.3, 3.8) } else { (1.35, 1.9) };
    let out = eio(s.on(-4.0, -3.45));
    let slack = ei(s.on(go, end));
    // where it is: it takes one step, thinks better of it, and lets itself slide
    let step = 0.5 * eio(s.on(-3.3, -2.45));
    let slides = eio(s.on(-2.45, -0.85));
    let start = s.me.0 + 0.6 * dir;
    let halt = c.0 - 2.7 * dir;
    let x = lerp(
        start + step * dir - 8.0 * dir * (1.0 - eo(s.on(-4.0, -3.45))),
        halt,
        slides,
    );
    let off_rope = if stays { 0.0 } else { ei(s.on(1.02, 1.32)) };
    let sag = 0.4 * (1.0 - off_rope);
    if out > 0.0 && slack < 1.0 {
        let (x0, x1) = (rope.from.0, lerp(rope.from.0, rope.to.0, out));
        let pts: Vec<(P, f64)> = (0..=30)
            .map(|i| {
                let q = lerp(x0, x1, f64::from(i) / 30.0);
                let near = 1.0 / (1.0 + 0.12 * (q - x) * (q - x));
                let shiver = 0.25 * ring(s.since(1.05).max(0.0), 6.0, 0.4) * near * f64::from(off_rope > 0.0);
                let y = rope.y(s, c, q) + sag * near + shiver - 6.0 * slack;
                ((q, y), 0.075)
            })
            .collect();
        fx.pipe(MID + 0.45, &pts, hex(0x3a2a26), 0.25);
    }
    if !stays && off_rope >= 1.0 {
        return;
    }
    let y = rope.y(s, c, x) + sag - 6.0 * slack;
    // how it swings: it lags behind as it flies, and swings through as it stops
    let speed = bump(s.on(-2.45, -0.85));
    let roll = dir
        * (0.55 * speed * (1.0 - s.on(-1.3, -0.95))
            - 0.5 * ring(s.since(-1.05).max(0.0), 1.5, 0.45)
            - 0.35 * ring(s.since(-3.5).max(0.0), 1.6, 0.4));
    // the mallet: from high up, ever so slowly, onto its head; there it stays, that nothing rings on
    let lays = eio(s.on(-0.95, 0.0));
    let touch = (c.0 + 0.05 * dir, c.1 - 1.32);
    let high = (c.0 - 0.2 * dir, c.1 - 3.3);
    let tip = (b > -1.0).then(|| along(high, touch, lays));
    let tip = match tip {
        Some(p) if b < -0.75 => {
            let place = Place::facing(up((x, y), MID + 0.5), roll).scaled(dir, 1.0);
            Some(along(place.point((2.1, -0.66)), p, s.on(-1.0, -0.75)))
        }
        other => other,
    };
    if let Some(q) = s.blows.first() {
        // boop: it gives a little, and a small ring goes off, that is all
        let u = s.on(0.0, 0.7);
        if s.age >= 0.0 && u < 1.0 {
            fx.ring3(
                up(touch, MID + 1.0),
                0.35 + 1.1 * eo(u),
                0.09 * (1.0 - u),
                YARN_HI,
                1.0 - u,
            );
            fx.ring3(
                up(touch, MID + 1.0),
                0.2 + 0.7 * eo(u),
                0.07 * (1.0 - u),
                WHITE,
                1.0 - u,
            );
        }
        if s.age >= 0.0 && q.popped {
            // (one boop too many)
            fx.star(up((touch.0, c.1 - 0.75), MID + 1.0), 1.3, YARN_HI, s.age, s.seed);
        }
        if s.age >= 0.0 && !q.popped && !q.shielded {
            fx.pose(
                q.ball,
                Pose {
                    squash: -0.17 * fade(s.age, 0.3) + 0.05 * ring(s.age, 3.0, 0.4),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
    }
    let drop = off_rope * 1.2;
    let sleeps = if stays { s.on(1.2, 2.2) } else { 0.0 };
    let blink = 1.0 - bump(s.on(0.35, 0.55)) - bump(s.on(-3.0, -2.75));
    if speed > 0.25 {
        fx.streaks(
            (x - 1.2 * dir, y + 1.2, MID + 0.4),
            if dir > 0.0 { 0.0 } else { PI },
            3.2 * speed,
            1.3,
            CORD,
            0.8,
        );
    }
    hanging(
        fx,
        &Hanging {
            at: (lerp(x, c.0, off_rope), y + drop),
            dir,
            roll: roll * (1.0 - off_rope),
            tip: if off_rope > 0.0 { None } else { tip },
            climb: 4.0 * s.on(-3.3, -2.45),
            eyes: 0.62 * blink * (1.0 - sleeps),
            wind: speed,
        },
    );
}

/// What the frozen ball wears: the sloth, which hugs it and sleeps.
fn hugged(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let t = w.age / w.beat;
    if t < 1.32 {
        return;
    }
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let e = w.ended.unwrap_or(-1.0);
    let gone = seg(e, 0.4, 0.95);
    if gone >= 1.0 {
        return;
    }
    let lands = ring(w.age - 1.32 * w.beat, 3.2, 0.35);
    // (the deepest on the one, a breath a bar)
    let breath = 0.5 + 0.5 * cos(TAU * w.b / 4.0);
    let eyes = if e >= 0.0 {
        1.25 * eo(seg(e, 0.0, 0.18))
    } else {
        0.62 * (1.0 - eio(seg(t, 1.7, 2.7)))
    };
    // awake, it is off along its line as it came: at great speed and with no expression
    let at = (
        w.at.0 + dir * 16.0 * ei(gone),
        w.at.1 + 0.12 * lands.abs() - 2.4 * eo(seg(e, 0.15, 0.4)),
    );
    let k = 1.0 + 0.035 * breath;
    let lift = f64::from(e > 0.15);
    let mut t0 = Tool::new(Place::facing(up(at, lerp(LOW, MID + 0.2, lift)), 0.3 * dir * gone));
    for i in 0..18u64 {
        let a = i as f64 * TAU / 18.0 + 0.2 * rnd(4, i);
        t0.taper(
            &[
                polar((0.0, 0.1), a, 1.25 * k),
                polar((0.0, 0.1), a - 0.16, (1.56 + 0.12 * rnd(6, i)) * k),
            ],
            0.2,
            0.03,
            FUR,
        );
    }
    t0.oval((0.0, 0.1), 1.42 * k, 1.38 * k, FUR);
    fx.tool(t0);
    let mut t1 = Tool::new(Place::facing(up(at, MID + 0.4), 0.3 * dir * gone));
    for side in [-1.0, 1.0] {
        // an arm down each side of the ball, and a leg up from below
        for (a0, a1, r0, r1, turn) in [(1.0, -0.12, 0.27, 0.2, -1.0), (-1.32, -0.62, 0.27, 0.21, 1.0)] {
            let pts: Vec<P> = (0..=6)
                .map(|j| {
                    let a = lerp(a0, a1, f64::from(j) / 6.0);
                    (side * 1.2 * k * cos(a), 1.2 * k * sin(a))
                })
                .collect();
            let end = pts[6];
            t1.taper(&pts, r0, r1, FUR);
            let way = a1 + turn * (PI / 2.0 + 0.5);
            claws(&mut t1, end, if side > 0.0 { way } else { PI - way }, 1.0);
        }
    }
    face(&mut t1, (0.12 * dir, 1.24 + 0.05 * breath), 1.12, eyes);
    fx.tool(t1);
    // asleep, it blows a bubble
    let asleep = seg(t, 2.6, 3.2);
    if asleep > 0.0 {
        let burst = seg(e, 0.0, 0.06);
        let r = (0.14 + 0.4 * breath) * asleep * (1.0 - burst);
        if r > 0.03 {
            let p = (at.0 + dir * (0.3 + 0.95 * r), at.1 - 1.14 - 0.35 * r);
            let mut b = Tool::new(Place::facing(up(p, MID + 0.6), 0.0));
            b.dot((0.0, 0.0), r, hex(0xcdf0ff))
                .glass(0.55)
                .dot((-0.35 * r, 0.35 * r), 0.2 * r, WHITE)
                .flat();
            fx.tool(b);
        }
    }
}

// ---- FIVE OCTAVES: a rainbow toy xylophone

/// Its bars from the lowest, the longest, up. (No red: that is what danger looks like.)
const TOY: [Col; 8] = [
    hex(0x9b6be6),
    hex(0x5a83f0),
    hex(0x38bfe6),
    hex(0x35c98e),
    hex(0x9bd84c),
    hex(0xffd548),
    hex(0xff9e40),
    hex(0xff6fae),
];

/// The toy on the enemy's half of the page.
struct Toy {
    dir: f64,
    /// Where the middle of the page is, and how far from there its bars begin and end.
    mid: f64,
    near: f64,
    far: f64,
    /// The lowest bar's row, and how far one is from the next.
    low: f64,
    step: f64,
}

impl Toy {
    fn of(s: &Strike) -> Toy {
        let (w, h) = s.page;
        let step = (h - 1.0) / TOY.len() as f64;
        Toy {
            dir: s.dir(),
            mid: 0.5 * w,
            near: 0.4,
            far: 0.5 * w - 0.5,
            low: h - 0.5 - 0.5 * step,
            step,
        }
    }

    fn row(&self, i: usize) -> f64 {
        self.low - self.step * i as f64
    }

    /// From where to where the bar `i` runs, counted from the page's middle.
    fn ends(&self, i: usize) -> (f64, f64) {
        (self.near + 0.34 * i as f64, self.far - 0.2 * i as f64)
    }

    /// The bar the point `p` lies on.
    fn under(&self, p: P) -> usize {
        (((self.low - p.1) / self.step).round().max(0.0) as usize).min(TOY.len() - 1)
    }

    /// The beat the bar `i` comes sliding in on, and the one it goes on.
    fn comes(&self, i: usize) -> f64 {
        -3.4 + 0.15 * i as f64
    }
}

/// LOW.
fn five_octaves(fx: &mut Fx, s: &Strike) {
    let toy = Toy::of(s);
    let b = s.b;
    let n = TOY.len();
    // where the mallet comes down and runs up: on the lowest bar, in a column where nobody stands
    let i0 = 0;
    let (a, z) = toy.ends(n - 1);
    let free = (0..12)
        .map(|k| {
            let x = toy.mid + toy.dir * lerp(a + 0.6, z - 1.0, f64::from(k) / 11.0);
            let near = (s.foes.iter().chain(&s.mates))
                .map(|o| (o.at.0 - x).abs())
                .fold(3.0, f64::min);
            (near - 0.03 * f64::from(k), x)
        })
        .fold((f64::MIN, 0.0), |m, q| if q.0 > m.0 { q } else { m })
        .1;
    let slam = (free, toy.row(i0));
    // the beats it strikes on, a few bars further up each time; and then it runs all the way down
    // (what comes later is none of its own: a note that joins a chord, what a popped ball left over)
    let mine: Vec<&Blow> = s.blows.iter().filter(|q| q.slot < 4 && q.ball != s.who).collect();
    let mut beats: Vec<f64> = mine.iter().map(|q| 0.5 * q.slot as f64).collect();
    beats.dedup();
    if beats.is_empty() {
        beats = vec![0.0, 0.5, 1.0, 1.5];
    }
    let last = beats.len() - 1;
    let end = beats[last];
    let bar = |k: usize| i0 + (k * (n - 1) + last / 2) / last.max(1);
    let run = |i: usize| end + 0.3 + 0.1 * (n - 1 - i) as f64;
    // its two rails
    let slid = |i: usize| {
        1.0 - eo(s.on(toy.comes(i), toy.comes(i) + 0.5)) + ei(s.on(3.1 + 0.1 * i as f64, 3.6 + 0.1 * i as f64))
    };
    let away = |i: usize| toy.dir * 17.0 * slid(i);
    if slid(0) < 1.0 {
        for (at, lean) in [(0.24, 0.1), (0.78, -0.06)] {
            let (p, q) = (toy.ends(0), toy.ends(n - 1));
            let x0 = toy.mid + toy.dir * lerp(p.0, p.1, at) + away(0);
            let x1 = toy.mid + toy.dir * lerp(q.0, q.1, at + lean * 0.2) + away(0);
            let mut t = Tool::new(Place::page(0.12));
            t.taper(
                &[(x0, toy.low + 0.35 * toy.step), (x1, toy.row(n - 1) - 0.35 * toy.step)],
                0.32,
                0.26,
                CORD,
            );
            fx.tool(t);
        }
    }
    for (i, &col) in TOY.iter().enumerate() {
        if slid(i) >= 1.0 {
            continue;
        }
        let (x0, x1) = toy.ends(i);
        let (y, l) = (toy.row(i), 0.5 * (x1 - x0));
        let x = toy.mid + toy.dir * 0.5 * (x0 + x1) + away(i);
        // it sounds under every blow, the near ones after it like a wave, and as the mallet runs over it
        let mut lit = fade(s.since(run(i)), 0.34);
        let mut h = 0.42 - 0.2 * fade(s.since(run(i)), 0.14);
        for (k, &t) in beats.iter().enumerate() {
            let far = bar(k).abs_diff(i) as f64;
            let hit = s.since(t + 0.05 * far);
            lit += fade(hit, 0.35) / (1.0 + 0.25 * far);
            h += (0.9 - 0.12 * far).max(0.0) * bump(seg(hit, 0.0, 0.2));
            if k == last {
                h += 0.16 * ring((hit - 0.2).max(0.0), 5.0, 0.3);
            }
        }
        // and under every ball that comes down on it
        for q in mine.iter().filter(|q| toy.under(q.at) == i && q.landed()) {
            lit += fade(q.age, 0.35);
            h -= 0.26 * fade(q.age, 0.14);
        }
        toy_bar(fx, (x, y, h.max(0.14)), l, 0.4 * toy.step, col, lit.min(1.0));
    }
    // the balls: thrown up by every blow, down on the next one, and after the last one high up and over
    for o in &s.foes {
        let ball = o.ball;
        let its = || mine.iter().filter(move |q| q.ball == ball);
        let had = its().filter(|q| q.landed()).count();
        let Some(q) = its().take(had).last() else {
            // (one that nothing hits hops along)
            let hop = beats.iter().map(|&t| bump(s.on(t + 0.03, t + 0.4))).sum::<f64>();
            fx.pose(
                o.ball,
                Pose {
                    lift: 0.6 * hop,
                    ..Pose::REST
                },
            );
            continue;
        };
        if q.popped || q.shielded {
            continue;
        }
        let t0 = 0.5 * q.slot as f64;
        let next = its().nth(had);
        let t1 = next.map_or(t0 + 1.25, |p| 0.5 * p.slot as f64);
        let (v, again) = (s.on(t0, t1), s.on(t1, t1 + 0.45));
        let high = if next.is_some() { 1.9 + 0.35 * had as f64 } else { 5.4 };
        let turn = if next.is_some() { 0.0 } else { 360.0 * eio(v) };
        let sway = if had % 2 == 0 { 14.0 } else { -14.0 };
        fx.pose(
            o.ball,
            Pose {
                lift: high * bump(v) + 0.8 * bump(again),
                squash: -0.28 * fade(s.since(t0), 0.1) - 0.22 * fade(s.since(t1), 0.12) * f64::from(b >= t1),
                way: PI / 2.0,
                roll: s.dir() * (turn + sway * bump(v)),
                ..Pose::REST
            },
        );
    }
    for q in s.blows.iter().filter(|q| q.landed()) {
        fx.star(up(q.at, LOW), 1.5, YARN_HI, q.now, s.seed + q.i as u64);
    }
    // the giant mallet
    let from = if s.side == 0 { PI } else { 0.0 };
    let tilt = from - 0.5 * s.dir();
    let up_bars = |i: f64| (free + 0.12 * toy.dir * i, toy.low - toy.step * i);
    let me = (s.me.0 - 0.4 * toy.dir, s.me.1 - 2.4);
    let top = n as f64 - 1.0;
    let mut keys = vec![
        (-3.9, (me.0 - 5.0 * toy.dir, me.1 + 1.0), 0.0, 6.0),
        (-3.35, me, 0.0, 3.4),
        (-2.5, (me.0, me.1 - 0.3), 0.0, 3.8),
        (-1.5, (me.0 - 0.9 * toy.dir, me.1 - 0.8), 0.0, 5.0),
        (-0.55, (slam.0 - 0.5 * toy.dir, slam.1 - 2.2), 0.0, 8.0),
        (-0.2, (slam.0 - 0.3 * toy.dir, slam.1 - 1.6), 0.0, 8.6),
    ];
    for (k, &t) in beats.iter().enumerate() {
        // down on the bar, a moment there, and up again on the way to the next
        let on = up_bars(bar(k) as f64);
        keys.extend([(t, on, 0.0, 1.6), (t + 0.1, on, 0.0, 1.6)]);
        if k < last {
            let to = up_bars(0.5 * (bar(k) + bar(k + 1)) as f64);
            keys.push((t + 0.3, (to.0 - 0.3 * toy.dir, to.1 - 0.9), 0.0, 5.2));
        }
    }
    let (from_top, to_low) = (run(n - 1), run(0));
    keys.extend([
        (from_top, up_bars(top), 0.0, 1.1),
        (to_low, up_bars(0.0), 0.0, 1.1),
        (to_low + 0.6, (free - 7.0 * toy.dir, toy.row(0) + 1.5), 0.0, 8.0),
    ]);
    if b > keys[0].0 && b < keys[keys.len() - 1].0 {
        let (mut p, _, mut h) = keyed(b, &keys);
        if (from_top..to_low).contains(&b) {
            // down over the bars it runs evenly, and hops from one to the next, lower than the balls it has thrown up
            let u = (1.0 - s.on(from_top, to_low)) * top;
            p = up_bars(u);
            h = 1.05 + 0.5 * bump(u.fract());
        }
        let twirl = TAU * eio(s.on(-3.2, -2.5)) * toy.dir;
        mallet(fx, up(p, h), tilt + twirl, 14.0, 1.45);
    }
    for (k, &t) in beats.iter().enumerate().filter(|q| b >= *q.1) {
        let wide = if k == 0 || k == last { 5.5 } else { 3.5 };
        fx.shock(up_bars(bar(k) as f64), wide, s.on(t, t + 0.9), CORD);
    }
}

/// A bar of the toy: thick, round at its ends, two screws in it.
fn toy_bar(fx: &mut Fx, at: P3, l: f64, w: f64, col: Col, lit: f64) {
    let c = mix(col, hex(0xfffbe8), 0.6 * lit);
    let q = 0.6 * w;
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(
        &[
            (-l, -w + q),
            (-l + 0.3 * q, -w + 0.3 * q),
            (-l + q, -w),
            (l - q, -w),
            (l - 0.3 * q, -w + 0.3 * q),
            (l, -w + q),
            (l, w - q),
            (l - 0.3 * q, w - 0.3 * q),
            (l - q, w),
            (-l + q, w),
            (-l + 0.3 * q, w - 0.3 * q),
            (-l, w - q),
        ],
        c,
    )
    .bar(-l + q, -0.96 * w, l - q, -0.66 * w, mix(c, hex(0x2a1838), 0.3))
    .flat()
    .bar(-l + q, 0.42 * w, l - q, 0.68 * w, mix(c, WHITE, 0.5))
    .flat();
    for x in [-0.86, 0.86] {
        t.dot((x * l, 0.0), 0.22, CORD)
            .flat()
            .taper(
                &[(x * l - 0.14, -0.05), (x * l + 0.14, 0.05)],
                0.045,
                0.045,
                hex(0x6a5a4a),
            )
            .flat();
    }
    fx.tool(t);
}
