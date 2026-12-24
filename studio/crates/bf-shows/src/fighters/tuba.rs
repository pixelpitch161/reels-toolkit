//! TUBA's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, The bell (curve, area): a big sound blast.
//! - LV2, OOMPAH (2 shots): oom on the one, pah on three.
//! - LV3, BRASS WALL (shield): a brass dome over the side.
//! - LOW, SUBSONIC (every ball): the page ripples like water under every enemy ball.
//!
//! What is drawn: it takes three gulps of air and blows its own bell off. The first time the bell bangs on whom it hits,
//! mouth first, and tolls; the second only a soap bubble comes out, takes the enemy in and floats up with it, and the bell
//! drops on both from above; the third a garden gnome has been asleep in there, and out he goes, hat first: he comes down
//! on the enemy's head, jumps up and down on it, and then stands on the paper beside it as if nothing had been. In a felt
//! hat it throws a mug full of orange soda (oom) and a pretzel (pah). A castle of brass shuts round every ball of its side,
//! four sides on four beats; the drawbridge falls on the enemy across the page, tosses it, carries it to the gate, and the
//! portcullis drops before its nose. And the enemies' half is a swimming pool: in bathing cap and goggles the tuba bounces
//! three times on a springboard and does a belly flop.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Blow, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SMOKE, Shot, Show, Strike,
    Tool, WHITE, Wants, Wear, Worn, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(the_bell).hit(TOLL),
    lv2: Act::new(oompah).marks(spilt),
    lv3: Act::new(brass_wall)
        .marks(printed)
        .camera(Wants::Shooter((0.6, 0.0), 2.4), -1.5, 3.4)
        .hit(CLAP)
        .cold(),
    low: Act::new(belly_flop)
        .marks(flopped)
        .camera(Wants::Shooter((1.8, -1.2), 3.6), -4.0, -1.0)
        .hit(Hit {
            dust: 0.0,
            chips: 0.0,
            star: 0.0,
            ..Hit::FULL.in_col(WATER)
        }),
    wears: Some(castles),
};

/// The bell's hoops are its hit: no star and no second ring beside them.
const TOLL: Hit = Hit {
    light: 0.0,
    ..Hit::SOFT
};

/// A wall that claps shut.
const CLAP: Hit = Hit {
    dust: 1.5,
    light: 0.8,
    ..Hit::FULL
};

const GOLD: Col = hex(0xffc62e);
const SODA: Col = hex(0xff7a1c);
const FOAM: Col = hex(0xfff8e6);
const STRAW: Col = hex(0xe23a4a);
const GLASS: Col = hex(0xc4dbe8);
const DOUGH: Col = hex(0xb5652b);
const FELT: Col = hex(0x3f7d43);
const WATER: Col = hex(0x4f8dff);

// ---- The bell: three gulps of air, and it blows its own bell off

/// What comes out of it this time: the bell; a soap bubble, and the bell after it; or a garden gnome.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Load {
    Bell,
    Bubble,
    Gnome,
}

/// When the bell goes that hung fire behind the bubble, beats from the one: it is down on the next beat.
const HICCUP: f64 = 0.45;
/// When it comes down on the bubble, which bursts.
const BURSTS: f64 = 0.86;

fn the_bell(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let load = [Load::Bell, Load::Bubble, Load::Gnome][s.nth % 3];
    breath(fx, s, shot, load);
    if load == Load::Bubble {
        bubble(fx, s, shot);
        return;
    }
    if load == Load::Gnome {
        evicted(fx, s, shot);
        return;
    }
    if shot.flies() {
        // it is lobbed: up over the page and down on its mark, its mouth first
        let h = MID + 0.5 + 3.4 * bump(shot.u);
        let tail = shot.tail_at(shot.u - 2.2 / shot.len, 5.0);
        fx.trail(MID, &tail, 1.3, GOLD, 0.6);
        fx.streaks(
            up(off(shot.head, shot.way, -2.6, 0.0), h),
            shot.way,
            3.6,
            1.0,
            WHITE,
            0.9,
        );
        let wobble = 0.22 * sin(9.0 * shot.gone);
        bell(
            fx,
            up(off(shot.head, shot.way, -SHORT * shot.u, 0.0), h),
            shot.way + wobble,
            1.0,
            (1.0, 1.0),
            Some(0.5 * sin(16.0 * shot.gone)),
        );
        fx.pool(shot.head, 2.6, GOLD, 0.6);
    } else if shot.age >= 0.0 {
        let (touch, way) = shot.at(1.0);
        toll(fx, s, touch, way, shot.age);
        for b in s.blows.iter().filter(|b| b.slot == 0 && b.landed()) {
            hums(fx, s, b);
        }
    }
}

/// Whom the bell has struck cannot stop humming: the ball shivers, and its hum stands in the air at both its sides, louder
/// on each beat and less from one to the next, until the third.
fn hums(fx: &mut Fx, s: &Strike, b: &Blow) {
    let left = s.on(0.45, 0.65) * (1.0 - s.on(1.9, 3.0));
    let gone = s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed());
    if left <= 0.0 || b.shielded || gone {
        return;
    }
    let again = fade(s.since(s.b.floor()), 0.35);
    let quick = sin(TAU * 10.0 * s.t);
    let shiver = 0.11 * left * quick;
    fx.pose(
        b.ball,
        Pose {
            off: (shiver, 0.0),
            roll: 6.0 * left * quick,
            ..Pose::REST
        },
    );
    let mut t = Tool::new(Place::page(MID + 0.35));
    for side in [0.0, PI] {
        for i in 0..3 {
            let i = f64::from(i);
            // the outermost goes first
            let k = (1.5 * left - 0.3 * i).clamp(0.0, 1.0);
            let r = 1.42 + 0.48 * i + 0.2 * again + 0.07 * sin(TAU * 10.0 * s.t + 2.0 * i);
            let pts: Vec<P> = (0..=8)
                .map(|j| {
                    polar(
                        (b.at.0 + shiver, b.at.1),
                        side + 0.5 * k * (0.25 * f64::from(j) - 1.0),
                        r,
                    )
                })
                .collect();
            if k > 0.1 {
                t.taper(&pts, 0.1, 0.1, FOAM).flat();
            }
        }
    }
    fx.tool(t);
}

/// The tuba's bell, its mouth's middle at `at` and pointing at `way`, `k` its size, drawn `sq` as long and as wide, its
/// clapper swung to one side by `clap`; without one it has lost its clapper and its ring.
fn bell(fx: &mut Fx, at: P3, way: f64, k: f64, sq: (f64, f64), clap: Option<f64>) {
    let mut t = Tool::new(Place::along(at, way).scaled(k * sq.0, k * sq.1));
    if clap.is_some() {
        t.taper(&hoop(), 0.17 * k, 0.17 * k, BRASS).metal();
    }
    t.bell(-2.55, 0.0, 0.36, 1.5, 0.62, BRASS);
    t.bar(-2.35, -0.5, -2.08, 0.5, hex(0xfff3cf)).metal();
    t.bar(-1.76, -0.54, -1.52, 0.54, hex(0x5a4fd8)).metal();
    if let Some(clap) = clap {
        t.rod((-0.25, 0.25 * clap), (0.18, clap), 0.09 * k, BRASS_LO)
            .dot((0.28, 1.1 * clap), 0.3 * k, BRASS_HI)
            .metal();
    }
    fx.tool(t);
}

/// The ring it hangs by, behind its throat.
fn hoop() -> Vec<P> {
    (0..=20)
        .map(|i| polar((-2.98, 0.0), f64::from(i) * TAU / 20.0, 0.5))
        .collect()
}

/// How far before the ball's rim the middle of its mouth stops: its lip strikes the ball and does not cover it.
const SHORT: f64 = 0.45;

/// The bell on its mark, `age` seconds after it struck `touch` along `way`: it claps on, tolls, and is thrown off to roll away
/// on the page, to the side that has room.
fn toll(fx: &mut Fx, s: &Strike, touch: P, way: f64, age: f64) {
    let (c, r) = (off(touch, way, 0.9, 0.0), s.reach.max(2.4));
    // thrown off after it has tolled twice
    let fly = seg(age, 0.2, 0.95);
    let swing = 0.3 * ring(age, 4.0, 0.7) * (1.0 - fly);
    let flat = fade(age, 0.12);
    let sq = (1.0 - 0.2 * flat + 0.1 * ring(age, 6.0, 0.5), 1.0 + 0.14 * flat);
    let rolls = seg(age, 0.95, 2.2);
    let rest = |side: f64, fly: f64, rolls: f64| {
        off(
            touch,
            way,
            -SHORT - 4.6 * eo(fly) - 0.5 * rolls,
            side * (2.2 * fly + 1.1 * eo(rolls)),
        )
    };
    let room = |side: f64| {
        let p = off(rest(side, 1.0, 1.0), way, -1.2, 0.0);
        let near = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p)).fold(9.0, f64::min);
        near + if (1.0..s.page.1 - 1.0).contains(&p.1) {
            0.0
        } else {
            -3.0
        }
    };
    let side = if room(1.0) >= room(-1.0) { 1.0 } else { -1.0 };
    let p = rest(side, fly, rolls);
    let h = if fly < 1.0 {
        MID + 0.7 + 3.6 * bump(fly) - 1.6 * fly
    } else {
        0.7
    };
    let turned = way + swing + side * (fly * 1.25 * TAU + 1.2 * eo(rolls));
    // its sound: a fat hoop out to where it reaches, the page shivering under it, and a thin one as it tolls again
    let run = seg(age, 0.0, 0.5);
    if run < 1.0 {
        fx.ripple(c, r * (0.5 + 0.7 * eo(run)), 1.0, 1.6, 0.2 * (1.0 - run));
    }
    for (from, w, col) in [(-0.02, 0.56, FOAM), (0.26, 0.26, GOLD)] {
        let u = seg(age, from, from + 0.5);
        if u > 0.0 && u < 1.0 {
            fx.ring3(
                up(c, LOW),
                r * (0.62 + 0.52 * eo(u)),
                w * (1.0 - 0.7 * u),
                col,
                (1.0 - u) * 1.8,
            );
        }
    }
    fx.cracks(
        c,
        1.05 * r,
        9,
        0.45 + 0.55 * eo(age / 0.12),
        0.9 * (1.0 - s.on(2.6, 4.2)),
        s.seed,
    );
    if fly < 0.4 {
        // it shakes: a mark on both its sides
        for dir in [-1.0, 1.0] {
            let a = turned + PI + dir * 1.35;
            let q = up(polar(p, turned + PI + dir * 1.5, 0.0), MID + 0.6);
            fx.arc3(q, 2.4, a - 0.5, a + 0.5, 0.26, WHITE, 0.95 * (1.0 - 2.5 * fly));
        }
    }
    let clap = 0.75 * ring(age + 0.06, 4.0, 1.4);
    bell(fx, up(p, h), turned, 1.0, sq, Some(clap));
    if fly >= 1.0 {
        fx.dust(p, 1.2, seg(age, 0.95, 1.4), s.seed + 3);
    }
    fx.flash(up(c, 2.6), GOLD, 1.8, r, age);
}

const HAT: Col = hex(0xff5145);
const JACKET: Col = hex(0x4fa6ff);
const SKIN: Col = hex(0xffcfa6);
const BOOTS: Col = hex(0x8c5a34);
/// How tall the gnome is, from his soles to the tip of his hat.
const TALL: f64 = 3.5;

/// The garden gnome, his soles at `at` and his hat to where `up_way` points, `k` his size, pressed by `flat`: a red hat, a
/// nose, a beard, and very little below them.
fn gnome(fx: &mut Fx, at: P3, up_way: f64, k: f64, flat: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, up_way).scaled(k * (1.0 - 0.24 * flat), k * (1.0 + 0.2 * flat)));
    let both = |half: &[P]| -> Vec<P> {
        let mut line = half.to_vec();
        line.extend(half.iter().rev().map(|p| (p.0, -p.1)));
        line
    };
    for y in [-0.46, 0.46] {
        t.oval((0.2, y), 0.24, 0.46, BOOTS);
    }
    let body = both(&[(0.24, 0.82), (0.7, 1.06), (1.2, 1.0), (1.75, 0.66)]);
    t.slab(&smooth(&body, 2), JACKET);
    t.taper(
        &[(0.62, -1.0), (0.56, 0.0), (0.62, 1.0)],
        0.26 * k,
        0.26 * k,
        hex(0x35241c),
    )
    .flat();
    t.oval((0.57, 0.0), 0.24, 0.28, GOLD).metal();
    t.dot((1.9, 0.0), 0.82, SKIN);
    let mut beard = smooth(&both(&[(1.9, 0.86), (1.5, 0.94), (1.1, 0.64), (0.84, 0.2)]), 2);
    beard.push((1.6, 0.0));
    t.slab(&beard, WHITE);
    for y in [-0.34, 0.34] {
        t.dot((2.03, y), 0.13, hex(0x1c1420)).flat();
        // (he has been asleep in there, and is not pleased)
        t.taper(&[(2.16, 0.5 * y), (2.3, 1.7 * y)], 0.15 * k, 0.15 * k, WHITE)
            .flat();
    }
    t.dot((1.78, 0.0), 0.3, hex(0xff8d74));
    let hat = [
        (2.2, 1.02),
        (2.75, 0.62),
        (3.2, 0.26),
        (TALL, 0.1),
        (3.42, -0.12),
        (3.0, -0.36),
        (2.6, -0.7),
        (2.2, -1.02),
        (2.34, 0.0),
    ];
    t.slab(&hat, HAT);
    fx.tool(t);
}

/// What sleeps in a tuba that nobody has cleaned for a while: a garden gnome. He flies, hat first, tock; up, and down on the
/// enemy's head with both boots, so that its neighbours feel it too; jumps up and down on it; and then stands beside it, stiff,
/// as they do.
fn evicted(fx: &mut Fx, s: &Strike, shot: &Shot) {
    /// When he lands on its head, how often he jumps there, a jump every half beat, and when he stands on the paper.
    const LANDS: f64 = 1.0;
    const OFF: f64 = 2.5;
    const STANDS: f64 = 3.0;
    let (touch, way) = shot.at(1.0);
    if shot.flies() {
        let (p, a) = shot.at(lerp(shot.u, ei(shot.u), 0.3));
        let h = MID + 0.8 + 3.0 * bump(shot.u);
        let tail = shot.tail_at(shot.u - 1.6 / shot.len, 6.0);
        fx.trail(MID + 0.2, &tail, 1.1, FOAM, 0.75);
        // (over and over, hat first on the beat)
        let turned = a - s.dir() * 2.0 * TAU * (1.0 - shot.u);
        let mid = off(p, a, -0.5 * TALL, 0.0);
        gnome(fx, up(off(mid, turned, -0.5 * TALL, 0.0), h), turned, 1.0, 0.0);
        fx.pool(p, 2.4, WHITE, 0.4);
        return;
    }
    if shot.age < 0.0 {
        return;
    }
    let first = s.blows.iter().find(|b| b.slot == 0);
    let c = first.filter(|b| !b.shielded).map_or(touch, |b| b.at);
    // (whom it hits twice, the second one may take out of the glass)
    let gone = s
        .blows
        .iter()
        .any(|b| b.popped && first.is_some_and(|f| f.ball == b.ball));
    let there = first.is_some_and(|b| !b.shielded) && !gone;
    let reach = s.reach.max(2.4);
    let nearest = |x: f64| {
        (s.foes.iter().chain(&s.mates))
            .filter(|b| dist(b.at, c) > 0.5)
            .map(|b| dist(b.at, (c.0 + x, c.1 + 0.4)))
            .fold(9.0, f64::min)
    };
    let side = if nearest(-2.4) + 0.6 >= nearest(2.4) { -1.0 } else { 1.0 };
    // (in the page's top row the bars are over its head: there he stamps on the paper beside it, and it is the ball that hops)
    let beside = there && c.1 < 0.42 * s.page.1;
    let head = match (there, beside) {
        (false, _) => (c.0, c.1 + 0.8),
        (true, true) => (c.0 + 2.0 * side, c.1 + 1.8),
        (true, false) => (c.0 - 0.3, c.1 - 0.8),
    };
    let lies = if beside { head } else { (c.0 + 2.3 * side, c.1 + 1.25) };
    let upright = -PI / 2.0;
    let turn = (upright - way + 3.0 * PI).rem_euclid(TAU) - PI;
    let u = s.on(0.0, LANDS);
    let v = s.on(OFF, STANDS);
    let (soles, a, h) = if u < 1.0 {
        // (it is his middle that flies, and he turns round it)
        let from = off(touch, way, -0.5 * TALL, 0.0);
        let to = (head.0, head.1 - 0.5 * TALL);
        let mid = along(from, to, eo(u));
        let mid = (mid.0, mid.1 - 2.2 * bump(u));
        let a = way + (turn + TAU * turn.signum()) * u;
        (off(mid, a, -0.5 * TALL, 0.0), a, MID + 1.0 + 3.2 * bump(u))
    } else if !there {
        (head, upright + 0.14 * ring(s.since(LANDS), 3.0, 0.9), MID + 0.2)
    } else if s.b < OFF {
        let hop = bump((2.0 * (s.b - LANDS)).fract());
        (
            (head.0, head.1 - 1.15 * hop),
            upright - 0.1 * side * hop,
            MID + 1.0 + 1.6 * hop,
        )
    } else {
        // one somersault, and he stands there as if he had never been away
        let p = along(head, lies, v);
        let mid = (p.0, p.1 - 0.5 * TALL - 1.6 * bump(v));
        let a = upright + side * TAU * eio(v) + 0.12 * ring(s.since(STANDS), 3.0, 0.5);
        if v < 1.0 {
            (off(mid, a, -0.5 * TALL, 0.0), a, MID + 1.0 + 1.6 * bump(v))
        } else {
            (lies, a, MID + 0.2)
        }
    };
    let jumps: &[f64] = if there { &[1.0, 1.5, 2.0, 2.5] } else { &[1.0] };
    let lands = jumps.iter().map(|&j| fade(s.since(j), 0.16)).fold(0.0, f64::max);
    let k = 1.0 - ei(s.on(3.5, 3.85));
    gnome(
        fx,
        up(soles, h),
        a,
        k,
        lands.max(fade(s.age, 0.12)).max(fade(s.since(STANDS), 0.14)),
    );
    fx.star(up(touch, MID + 0.5), 2.2, GOLD, s.now, s.seed + 2);
    // both boots: the paper jumps, and all who stand on it
    let thud = s.since(LANDS);
    for (late, col) in [(0.0, WHITE), (0.09, GOLD)] {
        let u = seg(thud - late, 0.0, 0.42);
        fx.ring3(
            up((c.0, c.1 + 0.4), LOW + 0.1),
            0.6 + reach * eo(u),
            0.42 * (1.0 - u),
            col,
            1.0 - u,
        );
    }
    fx.scraps(up((c.0, c.1 + 0.4), MID), thud, 1.1, 14, 7.0, hex(0xf4ead2), s.seed + 3);
    fx.dust((c.0, c.1 + 0.5), 0.7 * reach, seg(thud, 0.0, 0.7), s.seed + 4);
    if there {
        fx.dust((lies.0, lies.1 + 0.1), 1.3, seg(s.since(STANDS), 0.0, 0.45), s.seed + 5);
    }
    let mut had: Vec<usize> = Vec::new();
    for b in s.blows.iter().filter(|b| b.slot > 0 && b.landed() && !b.popped) {
        if !had.contains(&b.ball) && first.is_none_or(|f| f.ball != b.ball) {
            had.push(b.ball);
            let hop = bump(seg(thud, 0.0, 0.34)) + 0.35 * bump(seg(thud, 0.34, 0.56));
            fx.pose(
                b.ball,
                Pose {
                    off: (0.0, -0.8 * hop),
                    lift: 1.6 * hop,
                    roll: 14.0 * hop * if b.i % 2 == 0 { 1.0 } else { -1.0 },
                    ..Pose::REST
                },
            );
        }
    }
    if let Some(b) = first.filter(|_| there) {
        let again = jumps[1..].iter().map(|&j| fade(s.since(j), 0.2)).fold(0.0, f64::max);
        let hop: f64 = jumps.iter().map(|&j| bump(seg(s.since(j), 0.0, 0.24))).sum();
        fx.pose(
            b.ball,
            if beside {
                Pose {
                    off: (0.0, -0.5 * hop),
                    lift: 1.2 * hop,
                    roll: 10.0 * hop * side,
                    ..Pose::REST
                }
            } else {
                Pose {
                    squash: -0.34 * fade(thud, 0.2) - 0.24 * again,
                    way: PI / 2.0,
                    ..Pose::REST
                }
            },
        );
    }
}

/// The soap bubble: it is all that comes out, and takes its time; it takes the enemy in, and up they float, ever so softly.
/// That was all? It was not: the bell comes after it, from above.
fn bubble(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let first = s.blows.iter().find(|b| b.slot == 0);
    let (touch, way) = shot.at(1.0);
    let c = first.map_or(off(touch, way, 0.0, 0.0), |b| b.at);
    const BIG: f64 = 1.85;
    if shot.flies() {
        // (it floats: off its way to both sides, in no hurry)
        let u = shot.u;
        let lips = polar(s.me, s.way, 1.9);
        let to = shot.at(u).0;
        let near = eio(seg(u, 0.75, 1.0));
        let p = along(along(lips, to, seg(u, 0.0, 0.3)), c, near);
        let sway = (0.45 * sin(3.1 * shot.gone) * bump(u), -0.7 * bump(u));
        let k = BIG * (0.35 + 0.65 * eo(seg(u, 0.0, 0.3)));
        soap(fx, (p.0 + sway.0, p.1 + sway.1), k, s.t, 1.0);
        return;
    }
    if shot.age < 0.0 {
        return;
    }
    // (whoever still stands is in it, and floats, till the bell is there)
    let rider = first.filter(|b| !b.popped && !b.shielded);
    let ends = if rider.is_some() { s.since(BURSTS) } else { s.now - 0.07 };
    let floats = eio(s.on(0.04, 0.55)) * (1.0 - ei(s.on(BURSTS, 1.0)));
    let drift = (0.34 * sin(PI * 1.6 * s.b) * floats, -1.25 * floats);
    if let Some(b) = rider.filter(|_| s.b < 1.0) {
        fx.pose(
            b.ball,
            Pose {
                off: drift,
                lift: 1.6 * floats,
                roll: 24.0 * sin(PI * 1.6 * s.b) * floats,
                ..Pose::REST
            },
        );
    }
    let c0 = c;
    let c = (c.0 + drift.0, c.1 + drift.1);
    let burst = seg(ends, 0.0, 0.29);
    if burst <= 0.0 {
        soap(fx, c, BIG * (1.0 + 0.12 * floats), s.t, 1.0);
    } else if burst < 1.0 {
        for i in 0..12u64 {
            let a = i as f64 * TAU / 12.0 + 0.2;
            let r = BIG * (1.0 + 0.7 * eo(burst));
            fx.band(
                MID + 0.8,
                vec![(polar(c, a, r), 0.02), (polar(c, a, r + 0.55 * (1.0 - burst)), 0.12)],
                [WHITE, hex(0xffa8e8), hex(0x9ff4ff)][(i % 3) as usize],
                0.0,
                true,
                1.0 - burst,
            );
        }
    }
    fx.splash(up(c, 2.0), None, ends, 0.5, 8, 4.5, hex(0xd9f6ff), s.seed + 3);
    let c = c0;
    // the bell, after all
    let hung = s.since(HICCUP);
    if hung < 0.0 {
        return;
    }
    let from = polar(s.me, s.way, 2.3);
    let on = (c.0, c.1 - 1.0);
    let u = s.on(HICCUP, 1.0);
    if u < 1.0 {
        let p = along(from, (on.0, on.1 - SHORT), eo(u));
        let turned = s.way + (PI / 2.0 - s.way) * u + TAU * u * s.dir();
        bell(
            fx,
            up((p.0, p.1 - 5.0 * bump(u)), MID + 1.0 + 5.0 * bump(u)),
            turned,
            1.0,
            (1.0, 1.0),
            Some(0.4 * sin(30.0 * hung)),
        );
        return;
    }
    toll(fx, s, on, PI / 2.0, s.since(1.0));
    // whom it lands on is driven into its mat
    if let Some(b) = first.filter(|b| !b.popped && !b.shielded) {
        let age = s.since(1.0);
        fx.pose(
            b.ball,
            Pose {
                squash: -0.34 * fade(age, 0.22) + 0.14 * ring(age, 5.0, 0.5),
                way: PI / 2.0,
                roll: 9.0 * ring(age, 4.0, 0.7),
                ..Pose::REST
            },
        );
    }
}

/// A soap bubble round `c`, `r` out: hardly there but for its rim in all colours and the window that shines in it.
fn soap(fx: &mut Fx, c: P, r: f64, t: f64, a: f64) {
    let w = 0.06 * sin(9.0 * t);
    let mut tool = Tool::new(Place::facing(up(c, MID + 0.9), 0.0).scaled(r * (1.0 + w), r * (1.0 - w)));
    tool.oval((0.0, 0.0), 1.0, 1.0, hex(0xdff7ff)).glass(0.26 * a);
    fx.tool(tool);
    let at = |an: f64, k: f64| (c.0 + r * (1.0 + w) * k * cos(an), c.1 + r * (1.0 - w) * k * sin(an));
    let arc = |from: f64, to: f64, k: f64, wide: f64| -> Vec<(P, f64)> {
        (0..=12)
            .map(|i| {
                let u = f64::from(i) / 12.0;
                (at(lerp(from, to, u), k), wide * (0.25 + 0.75 * bump(u)))
            })
            .collect()
    };
    for (from, to, k, wide, col) in [
        (0.0, TAU, 0.95, 0.13, WHITE),
        (0.2, 1.9, 0.81, 0.17, hex(0xff8adf)),
        (2.0, 3.5, 0.81, 0.17, hex(0x76ecff)),
        (-2.6, -1.5, 0.72, 0.21, WHITE),
        (-1.2, -0.9, 0.72, 0.15, WHITE),
    ] {
        let ink = to - from > 6.0;
        let pts = if ink {
            (0..=32).map(|i| (at(f64::from(i) * TAU / 32.0, k), wide)).collect()
        } else {
            arc(from + 0.12 * sin(2.0 * t), to, k, wide)
        };
        fx.band(MID + 1.0, pts, col, 0.0, ink, a);
    }
}

/// The wind-up: it gulps air on three eighths and swells, its bell opening before it; then it is all blown out, or, with
/// the bubble in it, nearly nothing is.
fn breath(fx: &mut Fx, s: &Strike, shot: &Shot, load: Load) {
    let full: f64 = (0..3)
        .map(|i| eo(s.since(-4.0 + 0.5 * f64::from(i)) / 0.18) / 3.0)
        .sum();
    let gulp = (0..3)
        .map(|i| fade(s.since(-4.0 + 0.5 * f64::from(i)), 0.2))
        .fold(0.0, f64::max);
    let gone = shot.gone;
    if gone < 0.0 {
        // (it holds its breath, shaking, before it blows)
        let held = seg(gone, -0.3, 0.0);
        let k = (0.45 + 0.55 * full) * (1.0 + 0.1 * gulp);
        let at = polar(s.me, s.way, 0.85 + 1.5 * k);
        bell(
            fx,
            up(at, MID + 0.5),
            s.way + 0.05 * held * sin(s.t * 70.0),
            k,
            (1.0, 1.0),
            Some(0.0),
        );
        if load == Load::Gnome {
            // somebody is in there: with every gulp his hat comes out a little further, and shakes
            let out = (-3.1 + 2.0 * full + 0.3 * held + 0.35 * gulp) * k;
            let shakes = 0.08 * (full + held) * sin(s.t * 60.0);
            let soles = off(at, s.way, out, 0.6 * shakes);
            gnome(fx, up(soles, MID + 0.7), s.way + shakes, 0.9 * k, 0.0);
        }
        for i in 0..9u64 {
            let own = (s.t * 2.4 + i as f64 / 9.0).fract();
            let an = s.way + 1.15 * rnd2(s.seed, i);
            let (r0, r1) = (3.6 * (1.0 - own), 3.6 * (1.0 - own) + 1.2);
            fx.trail(
                MID + 0.6,
                &[polar(at, an, r1), polar(at, an, r0)],
                0.22,
                WHITE,
                0.9 * bump(own) * (1.0 - held),
            );
        }
        fx.pose(
            s.who,
            Pose {
                size: 1.0 + 0.24 * full + 0.05 * gulp,
                off: polar((0.0, 0.0), s.way, -0.14 * held),
                ..Pose::REST
            },
        );
        return;
    }
    let mut gone = gone;
    if load == Load::Bubble {
        let hung = s.since(HICCUP);
        if hung < 0.0 {
            // a bubble: it stands there with its cheeks full, the bell hangs its head, and it looks after it
            let droops = eo(seg(gone, 0.0, 0.4));
            let held = seg(hung, -0.25, 0.0);
            let k = 1.0 + 0.12 * held;
            bell(
                fx,
                up(polar(s.me, s.way, 2.35), MID + 0.5),
                s.way + 0.3 * droops * (1.0 - held) * s.dir() + 0.07 * held * sin(s.t * 70.0),
                k,
                (1.0, 1.0),
                Some(0.2 * ring(gone, 2.0, 1.2)),
            );
            fx.pose(
                s.who,
                Pose {
                    size: 1.24 + 0.1 * held,
                    ..Pose::REST
                },
            );
            return;
        }
        gone = hung;
    }
    if load == Load::Gnome {
        // (the bell is still on it, and rings from the blow)
        let k = 1.0 - ei(seg(gone, 0.55, 1.0));
        let kick = 0.6 * fade(gone, 0.3);
        bell(
            fx,
            up(polar(s.me, s.way, 2.35 - kick), MID + 0.5),
            s.way + 0.16 * ring(gone, 3.4, 0.35),
            k,
            (1.0, 1.0),
            Some(0.3 * ring(gone, 4.0, 0.4)),
        );
    }
    let blown = fade(gone, 0.45);
    let lips = polar(s.me, s.way, 1.5);
    fx.star(up(polar(s.me, s.way, 1.6), MID + 0.8), 1.6, GOLD, gone, s.seed);
    fx.blast(up(lips, MID + 0.2), s.way, 4.2, 0.75, GOLD, gone / 0.5, 4);
    for i in 0..6u64 {
        let u = seg(gone, 0.02 * i as f64, 0.7);
        let p = off(
            lips,
            s.way,
            0.2 + 2.6 * eo(u) * rnd(s.seed, 30 + i),
            1.2 * rnd2(s.seed, 20 + i) * eo(u),
        );
        if u > 0.0 {
            fx.puff(up(p, MID), 0.75, SMOKE, u, s.seed + i);
        }
    }
    fx.flash(up(lips, 2.4), GOLD, 1.4, 3.0, gone);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 - 0.14 * blown,
            off: polar((0.0, 0.0), s.way, -0.42 * blown),
            squash: -0.26 * blown + 0.12 * ring(gone, 4.0, 0.6),
            way: s.way,
            ..Pose::REST
        },
    );
}

// ---- OOMPAH: in its felt hat, a stein on the one and a pretzel after it

fn oompah(fx: &mut Fx, s: &Strike) {
    band(fx, s);
    for shot in &s.shots {
        if shot.i % 2 == 0 {
            stein(fx, s, shot);
        } else {
            pretzel(fx, s, shot);
        }
    }
}

/// The wind-up: it dances, heavy on the oom and light on the pah, in a felt hat with a feather.
fn band(fx: &mut Fx, s: &Strike) {
    let half = (s.b * 2.0).floor();
    let since = s.since(half / 2.0);
    let oom = half.rem_euclid(2.0) < 0.5;
    let dance = eo(s.on(-4.0, -3.8)) * (1.0 - s.on(3.0, 3.6));
    let hop = if oom { 0.0 } else { 0.55 * bump(since / (0.5 * s.beat)) };
    let lean = if (half / 2.0).floor().rem_euclid(2.0) < 0.5 {
        1.0
    } else {
        -1.0
    };
    let sway = lean * 0.3 * eio(since / (0.5 * s.beat)).min(1.0);
    let thump = if oom { fade(since, 0.22) } else { 0.0 };
    let pose = Pose {
        off: (sway * dance, 0.0),
        lift: 0.9 * hop * dance,
        squash: -0.2 * thump * dance,
        way: PI / 2.0,
        roll: 13.0 * sway / 0.3 * dance,
        ..Pose::REST
    };
    fx.pose(s.who, pose);
    if oom && s.b < 3.0 {
        fx.dust(s.me, 1.5, seg(since, 0.0, 0.4), s.seed + (half + 20.0) as u64);
        fx.shock(s.me, 2.4, seg(since, 0.0, 0.35), mix(GOLD, WHITE, 0.4));
    }
    let on = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.2, 3.8)));
    if on > 0.05 {
        let (c, lift) = ((s.me.0 + pose.off.0, s.me.1), pose.lift);
        let top = (
            c.0 + 0.16 + 0.25 * sway,
            c.1 - (0.86 + 0.1 * thump + 0.12 * hop) * (1.0 + 0.07 * lift),
        );
        // it falls on from above, and hops a little later than its wearer
        let drop = 2.2 * (1.0 - eo(s.on(-4.0, -3.75)));
        let roll = 0.2 + 0.24 * sway / 0.3 * dance;
        let mut t = Tool::new(
            Place::facing(up((top.0, top.1 - drop), MID + 1.0 + lift), roll).scaled(on, on * (1.0 - 0.18 * thump)),
        );
        t.taper(&[(0.42, 0.2), (0.72, 0.72), (0.95, 1.28)], 0.17, 0.05, WHITE)
            .taper(&[(0.38, 0.16), (0.6, 0.6)], 0.13, 0.12, hex(0xd8324a))
            .oval((0.0, 0.0), 1.02, 0.25, mix(FELT, INK, 0.25))
            .slab(
                &[
                    (-0.6, 0.02),
                    (-0.5, 0.66),
                    (-0.2, 0.82),
                    (0.02, 0.7),
                    (0.3, 0.84),
                    (0.52, 0.62),
                    (0.62, 0.02),
                ],
                FELT,
            )
            .slab(&[(-0.6, 0.04), (-0.57, 0.26), (0.6, 0.26), (0.62, 0.04)], hex(0xf0c040))
            .flat();
        fx.tool(t);
    }
}

/// A mug full of orange soda, foam on it and a red straw in it, standing at `at` turned by `roll`, `k` its size.
fn mug(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.taper(
        &smooth(&[(0.6, 0.42), (1.12, 0.45), (1.22, 0.0), (1.05, -0.45), (0.6, -0.5)], 5),
        0.14 * k,
        0.14 * k,
        GLASS,
    )
    .bar(-0.72, -1.0, 0.72, 0.62, GLASS)
    .bar(-0.6, -0.84, 0.6, 0.62, SODA)
    .flat();
    for x in [-0.38, 0.0, 0.38] {
        t.bar(x - 0.09, -0.74, x + 0.06, 0.44, hex(0xffc074)).flat();
    }
    t.taper(&[(0.18, 0.5), (0.5, 1.95)], 0.13 * k, 0.13 * k, STRAW);
    for (x, y, r) in [
        (-0.66, 0.42, 0.2),
        (0.62, 0.5, 0.18),
        (-0.5, 0.72, 0.32),
        (0.48, 0.74, 0.32),
        (0.0, 0.84, 0.42),
        (-0.2, 0.62, 0.3),
        (0.26, 0.62, 0.28),
    ] {
        t.dot((x, y), r * k, FOAM);
    }
    fx.tool(t);
}

/// How far before the ball's rim the middles of the mug and of the pretzel are as they strike it: they touch it and do not
/// cover it.
const FOOT: f64 = 1.15;
const LOOP: f64 = 1.25;

/// OOM: the mug, thrown end over end, smashed on whom it hits.
fn stein(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let k = 1.3;
    // it strikes with its foot, the straw and the foam behind it
    let last = way - PI / 2.0 + 0.35;
    if shot.flies() {
        let h = MID + 0.5 + 3.6 * bump(shot.u);
        let turn = last - (1.0 - shot.u) * 2.0 * TAU;
        fx.trail(MID, &shot.tail_at(shot.u - 1.0 / shot.len, 4.5), 1.2, SODA, 0.7);
        // what it spills on its way
        let every = 0.09;
        for i in 0..7 {
            let left = (shot.gone / every).floor() * every - every * f64::from(i);
            if left > 0.0 {
                let from = shot.at(shot.u - (shot.gone - left) / shot.gone.max(1e-6) * shot.u).0;
                let seed = s.seed + (left / every) as u64;
                fx.splash(
                    up(from, 2.5),
                    Some(shot.way + PI),
                    shot.gone - left,
                    0.6,
                    3,
                    4.0,
                    SODA,
                    seed,
                );
            }
        }
        mug(fx, up(off(shot.head, shot.way, -FOOT * shot.u, 0.0), h), turn, k);
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let c = off(touch, way, 1.0, 0.0);
    // the soda bursts out from under the ball, foam on it
    fx.crown(up(c, LOW), 3.5, seg(age, -0.03, 0.62), SODA, s.seed + 64);
    fx.crown(up(c, LOW + 0.1), 2.2, seg(age, -0.03, 0.5), FOAM, s.seed + 65);
    if age < 0.03 {
        mug(fx, up(off(touch, way, -FOOT, 0.0), MID + 0.7), last, k);
    } else {
        // only its handle is left, and flies off
        let fly = seg(age, 0.03, 0.9);
        let p = off(touch, way, -1.0 - 3.0 * eo(fly), -1.8 * fly);
        let mut t = Tool::new(Place::facing(up(p, MID + 3.4 * bump(fly) - 1.3 * fly), last - 9.0 * fly).scaled(k, k));
        t.taper(
            &smooth(
                &[(-0.4, 0.46), (0.12, 0.45), (0.22, 0.0), (0.05, -0.45), (-0.4, -0.5)],
                5,
            ),
            0.14 * k,
            0.14 * k,
            GLASS,
        );
        fx.tool(t);
    }
    let seed = s.seed + 60;
    if age > 0.012 {
        fx.splash(up(c, 1.6), None, age, 0.9, 6, 9.5, SODA, seed);
        fx.chips(up(touch, 1.8), None, age, 1.3, 10, 9.0, GLASS, seed + 2);
    }
    for i in 0..5u64 {
        let u = seg(age, 0.0, 0.75 + 0.3 * rnd(seed, i));
        let p = polar(
            c,
            i as f64 * TAU / 5.0 + rnd(seed, 40 + i),
            1.2 + (0.5 + 1.2 * rnd(seed, 50 + i)) * eo(u),
        );
        fx.puff(up(p, 0.9), 0.5, FOAM, u, seed + i);
    }
    fx.flash(up(c, 2.4), SODA, 1.6, 3.0, age);
}

/// PAH: the pretzel, spinning flat over the page, bitten in two by the blow.
fn pretzel(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (touch, way) = shot.at(1.0);
    let k = 1.35;
    if shot.flies() {
        fx.trail(
            MID,
            &shot.tail_at(shot.u - 1.0 / shot.len, 4.5),
            0.9,
            hex(0xe8a45c),
            0.6,
        );
        fx.streaks(
            up(off(shot.head, shot.way, -1.2, 0.0), MID),
            shot.way,
            2.6,
            1.0,
            WHITE,
            0.9,
        );
        let at = off(shot.head, shot.way, -LOOP * shot.u, 0.0);
        knot(fx, up(at, MID + 0.6), 15.0 * shot.gone, k, 1.0);
        return;
    }
    let age = shot.age;
    if age < 0.0 {
        return;
    }
    let fly = seg(age, 0.03, 0.75);
    let again = seg(age, 0.75, 1.0);
    let p = off(touch, way, -LOOP - 2.6 * eo(fly) - 0.4 * again, 1.9 * fly + 0.2 * again);
    let h = if fly < 1.0 {
        lerp(MID + 0.7, 0.3, fly) + 3.6 * bump(fly)
    } else {
        0.3 + 0.6 * bump(again)
    };
    let flat = 1.0 - 0.3 * fade(age, 0.12);
    knot(fx, up(p, h), 0.4 + 11.0 * eo(fly) + 0.7 * again, k, flat);
    if age > 0.012 {
        fx.chips(up(touch, 1.8), None, age, 1.4, 12, 8.0, DOUGH, s.seed + 80);
        fx.chips(up(touch, 1.8), None, age, 1.4, 7, 9.0, WHITE, s.seed + 81);
    }
}

/// The pretzel itself.
fn knot(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    const LINE: [P; 15] = [
        (-0.44, -0.6),
        (-0.02, 0.0),
        (0.16, 0.42),
        (0.52, 0.72),
        (0.92, 0.5),
        (0.95, -0.02),
        (0.6, -0.52),
        (0.0, -0.74),
        (-0.6, -0.52),
        (-0.95, -0.02),
        (-0.92, 0.5),
        (-0.52, 0.72),
        (-0.16, 0.42),
        (0.02, 0.0),
        (0.44, -0.6),
    ];
    let line = smooth(&LINE, 4);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * flat));
    t.taper(&line, 0.2 * k, 0.2 * k, DOUGH);
    // the strand that crosses lies on top, and salt all over
    t.taper(&line[line.len() - 9..], 0.2 * k, 0.17 * k, DOUGH);
    for (i, p) in line.iter().enumerate().skip(2).step_by(4) {
        let side = 0.07 * rnd2(5, i as u64);
        t.dot((p.0 + side, p.1 - side), 0.045 * k, FOAM).flat();
    }
    fx.tool(t);
}

/// What the oompah leaves: the soda soaked into the page with its ring of foam, and crumbs.
fn spilt(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 0.0) {
        let seed = s.seed + 100 * i as u64;
        if i % 2 == 0 {
            let r = 2.3 * eo(m.age / 0.35 + 0.35);
            let dry = seg(m.age, 1.0, 8.0);
            fx.soak(m.at, r, hex(0xf0b24c), lerp(1.0, 0.72, dry), seed);
            let mut pen = fx.paper();
            for j in 0..16u64 {
                let p = polar(
                    m.at,
                    j as f64 * TAU / 16.0 + 0.3 * rnd(seed, 60 + j),
                    r * (0.84 + 0.12 * rnd(seed, 80 + j)),
                );
                pen.disc(
                    p,
                    (0.1 + 0.12 * rnd(seed, 90 + j)) * (1.0 - 0.6 * dry),
                    FOAM,
                    0.9 * (1.0 - 0.7 * dry),
                );
            }
        } else {
            let mut pen = fx.paper();
            for j in 0..18u64 {
                let p = polar(m.at, rnd(seed, j) * TAU, 0.6 + 2.2 * rnd(seed, 20 + j));
                let k = 0.06 + 0.1 * rnd(seed, 40 + j);
                pen.disc((p.0 + 0.03, p.1 + 0.04), k + 0.03, INK, 0.5).disc(
                    p,
                    k,
                    if j % 4 == 0 { FOAM } else { DOUGH },
                    1.0,
                );
            }
        }
    }
}

// ---- BRASS WALL: a castle shuts round every ball of its side, and its drawbridge falls on whom it aims at

/// The castles' pale stone, the faces of their walls in the shade, and what stands in the light: their teeth.
const STONE: Col = hex(0xf0e2c4);
const SHADE: Col = hex(0xb99d78);
const TEETH: Col = hex(0xfffbee);
/// Their violet roofs, the lit side of one, and the pennants on them.
const ROOF: Col = hex(0x6d45dd);
const ROOF_HI: Col = hex(0xb096ff);
const PENNANT: Col = hex(0xff4a5c);
/// The drawbridge's light oak, board by board, and the iron round it.
const OAK: [Col; 2] = [hex(0xf6dcae), hex(0xe3bd80)];
const IRON: Col = hex(0x3a3850);

/// How far a castle's walls stand from its ball's middle.
const KEEP: f64 = 1.62;
/// How far before the gate the drawbridge hangs, and half its width.
const HINGE: f64 = 1.95;
const WIDE: f64 = 1.2;
/// When the bridge begins to fall, when the gate drops again behind it, beats from the one.
const FALLS: f64 = -1.5;
const SHUTS: f64 = 2.5;

/// A castle round the ball at `at`, its gate toward `dir`: how far each of its four sides is in its place (0 far out, 1
/// there), how far its gate is shut, how white it flashes and how it shakes.
struct Castle {
    at: P,
    dir: f64,
    sides: [f64; 4],
    gate: f64,
    hot: f64,
    shake: f64,
    wave: f64,
}

impl Castle {
    /// Its sides stand: whose gate toward `dir`, open or shut.
    fn whole(at: P, dir: f64, gate: f64, t: f64) -> Castle {
        Castle {
            at,
            dir,
            sides: [1.0; 4],
            gate,
            hot: 0.0,
            shake: 0.0,
            wave: sin(t * 7.0 + at.1),
        }
    }

    /// Where the corner `(x, y)` (each -1 or 1, `x` toward the gate) stands, moved out with its side by `u`.
    fn corner(&self, x: f64, y: f64, out: P) -> P {
        (self.at.0 + self.dir * (x * KEEP + out.0), self.at.1 + y * KEEP + out.1)
    }

    fn draw(&self, fx: &mut Fx) {
        let gone = |i: usize| 3.4 * (1.0 - self.sides[i]);
        let shown = |i: usize| self.sides[i] > 0.001;
        let warm = |col: Col| mix(col, WHITE, self.hot);
        let s = self.shake;
        // the far wall and its two towers, under the ball
        if shown(0) {
            let mut t = Tool::new(Place::facing(
                up((self.at.0, self.at.1 - KEEP - gone(0)), LOW + 0.1),
                0.0,
            ));
            battlement(&mut t, KEEP, warm(STONE), warm(SHADE), warm(TEETH));
            fx.tool(t);
        }
        // the wall behind it
        if shown(1) {
            let x = self.at.0 - self.dir * (KEEP + gone(1));
            let mut t = Tool::new(Place::facing(up((x, self.at.1), LOW + 0.2), 0.0));
            t.bar(-0.27, -KEEP, 0.27, KEEP, warm(STONE));
            for i in 0..4 {
                let y = -KEEP + 0.42 + 0.81 * f64::from(i);
                t.bar(
                    -0.27,
                    y - 0.2,
                    -0.27 + 0.54,
                    y + 0.2,
                    warm(if i % 2 == 0 { TEETH } else { SHADE }),
                );
            }
            fx.tool(t);
        }
        // its gate: a grille of brass bars with points on it
        if shown(3) {
            let x = self.at.0 + self.dir * (KEEP + gone(3));
            let mut t = Tool::new(Place::facing(up((x, self.at.1), LOW + 0.2), 0.0));
            t.bar(-0.22, -KEEP, 0.22, KEEP, warm(SHADE));
            t.bar(-0.12, -1.12, 0.12, 1.12, INK).flat();
            fx.tool(t);
        }
        if shown(0) {
            tower(
                fx,
                self.corner(-1.0, -1.0, (0.0, -gone(0))),
                LOW + 0.3,
                s,
                self.wave * self.dir,
                self.hot,
            );
        }
        if shown(3) {
            tower(
                fx,
                self.corner(1.0, -1.0, (gone(3), 0.0)),
                LOW + 0.3,
                -s,
                self.wave * self.dir,
                self.hot,
            );
            if self.gate > 0.03 {
                self.grille(fx, warm(BRASS_HI));
            }
        }
        // the near wall, before the ball
        if shown(2) {
            let mut t = Tool::new(Place::facing(
                up((self.at.0, self.at.1 + KEEP + gone(2)), MID + 0.3),
                0.0,
            ));
            battlement(&mut t, KEEP, warm(STONE), warm(SHADE), warm(TEETH));
            fx.tool(t);
        }
        if shown(1) {
            tower(
                fx,
                self.corner(-1.0, 1.0, (-gone(1), 0.0)),
                MID + 0.4,
                -s,
                self.wave * self.dir,
                self.hot,
            );
        }
        if shown(2) {
            tower(
                fx,
                self.corner(1.0, 1.0, (0.0, gone(2))),
                MID + 0.4,
                s,
                self.wave * self.dir,
                self.hot,
            );
        }
    }

    /// The portcullis in the gate, let down as far as the gate is shut.
    fn grille(&self, fx: &mut Fx, col: Col) {
        let long = 0.8 * self.gate;
        let place = Place::along(
            up((self.at.0 + self.dir * (KEEP + 0.16), self.at.1), MID + 0.35),
            if self.dir > 0.0 { 0.0 } else { PI },
        );
        let mut t = Tool::new(place);
        for i in 0..5 {
            let y = -0.92 + 0.46 * f64::from(i);
            t.taper(&[(0.0, y), (long, y)], 0.1, 0.1, col)
                .taper(&[(long, y), (long + 0.22, y)], 0.12, 0.02, col);
        }
        for x in [0.24, 0.62] {
            t.rod((x * self.gate, -1.02), (x * self.gate, 1.02), 0.09, col).metal();
        }
        fx.tool(t);
    }
}

/// A wall seen from its front, `w` to each side of its place: its face, its top, its teeth.
fn battlement(t: &mut Tool, w: f64, top: Col, face: Col, teeth: Col) {
    t.bar(-w, -0.5, w, 0.12, face);
    for i in 0..5 {
        let x = -w + 0.36 + (2.0 * w - 0.72) / 4.0 * f64::from(i);
        t.bar(x - 0.21, 0.0, x + 0.21, 0.42, teeth);
    }
    t.bar(-w, -0.12, w, 0.14, top);
}

/// A tower with its foot on `p`: pale stone, a pointed violet roof, a pennant that flies toward `wave`'s side.
fn tower(fx: &mut Fx, p: P, h: f64, roll: f64, wave: f64, hot: f64) {
    let warm = |col: Col| mix(col, WHITE, hot);
    let mut t = Tool::new(Place::facing(up(p, h), roll));
    t.bar(-0.05, 1.1, 0.05, 1.98, IRON).flat();
    let way = if wave.abs() > 2.0 { wave.signum() } else { 1.0 };
    t.slab(
        &[
            (0.05, 2.0),
            (0.42 * way, 1.86 + 0.08 * wave),
            (0.86 * way, 1.74 - 0.1 * wave),
            (0.05, 1.52),
        ],
        PENNANT,
    )
    .flat();
    t.bar(-0.5, -0.62, 0.5, 0.42, warm(STONE));
    t.bar(0.14, -0.62, 0.5, 0.42, warm(SHADE)).flat();
    t.bar(-0.13, -0.22, 0.09, 0.2, INK).flat();
    t.slab(&[(-0.74, 0.32), (0.0, 1.5), (0.74, 0.32)], warm(ROOF));
    t.slab(&[(-0.74, 0.32), (0.0, 1.5), (-0.1, 0.32)], warm(ROOF_HI)).flat();
    fx.tool(t);
}

/// The drawbridge from the gate at `g` to `e`, `down` of its way down: 0 it stands upright, 1 it lies flat; `h` the height
/// it is drawn at.
struct Bridge {
    g: P,
    way: f64,
    long: f64,
    down: f64,
}

impl Bridge {
    fn new(g: P, e: P, down: f64) -> Bridge {
        Bridge {
            g,
            way: angle(g, e),
            long: dist(g, e),
            down,
        }
    }

    /// The page point `u` of its length out and `v` of its half width across, as it is seen; and how high it is there.
    fn at(&self, u: f64, v: f64) -> (P, f64) {
        let turned = self.down * PI / 2.0;
        let high = self.long * u * cos(turned);
        // (its hinge lies along the gate)
        let skew = WIDE * (sin(self.way) / cos(self.way)).clamp(-1.0, 1.0) * (1.0 - u) * (1.0 - u);
        let wide = WIDE * (1.0 + 0.055 * high.min(12.0));
        (
            off(self.g, self.way, self.long * u * sin(turned) + skew * v, wide * v),
            high,
        )
    }

    fn draw(&self, fx: &mut Fx, h: f64) {
        let p = |u: f64, v: f64| self.at(u, v).0;
        let quad = |u0: f64, u1: f64, v0: f64, v1: f64| [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)];
        let mut t = Tool::new(Place::page(h));
        let one = 1.0 / self.long;
        for i in 0..4usize {
            let v = -1.0 + 0.5 * i as f64;
            let end = 1.0 - one * [0.0, 0.12, 0.03, 0.1][i];
            t.slab(&quad(0.0, end, v, v + 0.5), OAK[i % 2]);
        }
        for i in 1..4 {
            let v = -1.0 + 0.5 * f64::from(i);
            t.slab(&quad(0.0, 0.985, v - 0.035, v + 0.035), hex(0x8a5a30)).flat();
        }
        for (u, w) in [(0.27, 0.17), (0.62, 0.17), (1.0 - 0.36 * one, 0.3)] {
            t.slab(&quad(u - w * one, u + w * one, -1.07, 1.07), IRON);
            for v in [-0.75, 0.0, 0.75] {
                t.dot(p(u, v), 0.12, hex(0xe6e9f8)).flat();
            }
        }
        fx.tool(t);
    }

    /// Its two chains, from the towers beside the gate to where they hold it.
    fn chains(&self, fx: &mut Fx, h: f64) {
        for v in [-1.0, 1.0] {
            let from = (self.g.0, self.g.1 + 1.45 * v);
            let to = self.at(0.6, v).0;
            let n = (dist(from, to) / 0.42).ceil().max(2.0) as usize;
            let mut t = Tool::new(Place::page(h));
            t.taper(&[from, to], 0.05, 0.05, BRASS_LO).flat();
            for i in 0..=n {
                let r = if i % 2 == 0 { 0.17 } else { 0.11 };
                t.dot(along(from, to, i as f64 / n as f64), r, BRASS_HI);
            }
            fx.tool(t);
        }
    }
}

fn brass_wall(fx: &mut Fx, s: &Strike) {
    // on every eighth a side of each castle slams to, its tower with it
    for (j, g) in s.given.iter().enumerate().filter(|(_, g)| g.what == Wear::Shield) {
        let seed = s.seed + 40 * j as u64;
        if g.age >= 0.0 {
            continue;
        }
        let mut castle = Castle::whole(g.at, s.dir(), 1.0, s.t);
        for i in 0..4usize {
            // (each strikes on the eighth, a sixth of a second after it set out)
            let age = s.since(-3.5 + 0.5 * i as f64) + 0.16;
            let slams = ei(seg(age, 0.0, 0.16));
            castle.sides[i] = if age < 0.0 { 0.0 } else { slams.max(0.01) };
            let clang = fade(age - 0.16, 0.14);
            castle.hot = castle.hot.max(0.45 * clang);
            castle.shake += 0.16 * ring(age - 0.16, 7.0, 0.3);
            let u = seg(age, 0.16, 0.6);
            if u > 0.0 && u < 1.0 {
                let an = [
                    -PI / 2.0,
                    PI / 2.0 + PI / 2.0 * s.dir(),
                    PI / 2.0,
                    PI / 2.0 - PI / 2.0 * s.dir(),
                ][i];
                for side in [-0.5, 0.0, 0.5] {
                    let p = polar(g.at, an + side, 2.0 + 0.8 * eo(u));
                    fx.puff(up(p, 0.4), 0.5, SMOKE, u, seed + i as u64);
                }
            }
        }
        if g.ball == s.who {
            castle.gate = 1.0 - eio(s.on(-2.0, -1.6));
        } else {
            castle.gate = 1.0 - eio(s.on(-1.8, -1.4));
        }
        castle.draw(fx);
    }
    // it stands in its court and gives the word: a hop on every clang, and it leans back as the bridge falls
    let hop = (0..4)
        .map(|i| fade(s.since(-3.5 + 0.5 * f64::from(i)), 0.2))
        .fold(0.0, f64::max);
    let lands = fade(s.age, 0.3);
    fx.pose(
        s.who,
        Pose {
            squash: -0.16 * hop - 0.2 * lands,
            way: PI / 2.0,
            size: 1.0 - 0.04 * hop,
            ..Pose::REST
        },
    );
    // (its castle too, where it has one already)
    let Some(shot) = s.shots.first() else { return };
    let first = s.blows.iter().find(|b| b.slot == 0);
    let c = first.map_or(shot.at(1.0).0, |b| b.at);
    let gate = (s.me.0 + s.dir() * HINGE, s.me.1);
    let way = angle(gate, c);
    let end = off(c, way, if first.is_some() { -1.05 } else { 0.0 }, 0.0);
    // who rides home on it: a ball that stays, once nothing hits it any more
    let rider = first.filter(|b| !b.shielded && !s.blows.iter().any(|o| o.ball == b.ball && o.popped));
    let last = rider.map_or(0.0, |r| {
        (s.blows.iter().filter(|o| o.ball == r.ball))
            .map(|o| 0.5 * o.slot as f64)
            .fold(0.0, f64::max)
    });
    let rides = rider.filter(|_| last <= 1.0);
    let down = if s.b < 0.0 {
        ei(s.on(FALLS, 0.0)) * 0.97 + 0.03 * s.on(FALLS - 0.5, FALLS)
    } else if rides.is_some() {
        // creak, creak: up a little on two eighths, then all of it
        1.0 - 0.12 * eio(s.on(1.4, 1.8)) - 0.14 * eio(s.on(1.9, 2.4)) - 0.74 * eio(s.on(2.6, 3.5))
    } else {
        // it has a look at what is left under it, falls on it once more, and goes
        1.0 - 0.16 * bump(s.on(0.45, 1.0)) - eio(s.on(1.1, 2.1))
    };
    let shown = s.b > FALLS - 0.5 && down > 0.01;
    let bridge = Bridge::new(gate, end, down);
    if shown {
        // its shadow runs ahead of it
        if s.age < 0.0 {
            let far = (1.25 * sin(down * PI / 2.0) + 0.12).min(1.0);
            let flat = Bridge::new(gate, end, 1.0);
            let k = 0.75 + 0.25 * down;
            let pts = [(0.0, -k), (far, -k), (far, k), (0.0, k)].map(|(u, v)| flat.at(u, v).0);
            fx.paper().poly(&pts, INK, 0.34 * s.on(FALLS, -0.6));
        }
        let h = if s.b < 0.0 {
            LOW + 6.0 * (1.0 - down)
        } else {
            LOW + 3.0 * seg(1.0 - down, 0.35, 0.8)
        };
        if down > 0.12 {
            bridge.chains(fx, h - 0.05);
        }
        bridge.draw(fx, h);
    }
    if s.age >= 0.0 {
        slams(fx, s, &bridge, end, way);
    }
    if let Some(b) = rides {
        ride(fx, s, b, &bridge, gate);
    } else if let Some(b) = rider.filter(|b| b.landed()) {
        tossed(fx, s, b, (0.0, 0.0));
    }
    // the others start as it falls
    for f in s.foes.iter().filter(|f| Some(f.ball) != first.map(|b| b.ball)) {
        if dist(f.at, c) < 7.0 && s.age >= 0.0 {
            fx.pose(
                f.ball,
                Pose {
                    lift: 1.6 * bump(seg(s.age, 0.0, 0.32)),
                    ..Pose::REST
                },
            );
        }
    }
}

/// The bridge as it slams down on `end`: dust shoots out along both its sides, the paper shivers.
fn slams(fx: &mut Fx, s: &Strike, bridge: &Bridge, end: P, way: f64) {
    let age = s.age;
    let u = seg(age, 0.0, 0.55);
    if u < 1.0 {
        let n = (bridge.long / 1.1).floor() as u64;
        for i in 0..=n {
            for side in [-1.0, 1.0] {
                let on = bridge.long * (i as f64 + 0.35 * rnd(s.seed, i)) / n as f64;
                let far = WIDE + 0.25 + (0.7 + 0.9 * rnd(s.seed, 20 + i)) * eo(u);
                let p = off(bridge.g, way, on, side * far);
                fx.puff(up(p, 0.5), 0.62, hex(0xf3e6cd), u, s.seed + 2 * i + (side > 0.0) as u64);
            }
        }
        fx.ripple(end, 1.0 + 9.0 * u, 1.6, 2.0, 0.4 * (1.0 - u));
    }
    fx.dust(end, 2.6, seg(age, 0.0, 0.5), s.seed + 3);
    fx.cracks(end, 2.6, 9, eo(age / 0.1), 0.85 * (1.0 - s.on(2.4, 4.0)), s.seed);
    if age > 0.012 {
        fx.chips(up(end, 1.0), Some(way), age, 1.1, 9, 8.0, OAK[1], s.seed + 9);
    }
    fx.flash(up(end, 2.4), hex(0xffe9b8), 1.5, 3.4, age);
}

/// The ball `b` that was hit, tossed up for a beat; it comes down `by` balls from its place.
fn tossed(fx: &mut Fx, s: &Strike, b: &Blow, by: P) {
    let u = seg(b.age, 0.02, s.beat);
    let k = eio(u);
    fx.pose(
        b.ball,
        Pose {
            off: (by.0 * k, by.1 * k),
            lift: 6.5 * bump(u),
            roll: 360.0 * u,
            squash: -0.25 * fade(b.age - s.beat, 0.2),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// The ball `b` on the bridge: tossed up on the one, it comes down on the bridge's end; the end goes up, and it slides down
/// the boards toward the open gate, faster and faster, and the gate drops before its nose. It flies all the way home.
fn ride(fx: &mut Fx, s: &Strike, b: &Blow, bridge: &Bridge, gate: P) {
    /// Where on the bridge it comes down, balls from its end; when it begins to slide, when it is home again.
    const ON: f64 = 1.1;
    const SLIDES: f64 = 1.5;
    const HOME: f64 = 3.5;
    let start = 1.0 - ON / bridge.long;
    let rel = |p: P| (p.0 - b.at.0, p.1 - b.at.1);
    if !b.landed() {
        return;
    }
    if s.b < SLIDES {
        tossed(fx, s, b, rel(bridge.at(start, 0.0).0));
        let age = s.since(1.0);
        fx.shock(bridge.at(start, 0.0).0, 4.2, seg(age, 0.0, 0.35), hex(0xffe9b8));
        fx.dust(bridge.at(start, 0.0).0, 1.5, seg(age, 0.0, 0.4), s.seed + 8);
        return;
    }
    // (its middle as it lies against the bars)
    let stop = (gate.0 + s.dir() * 1.45, gate.1);
    let hangs = s.since(SHUTS);
    if hangs < 0.0 {
        let u = lerp(start, 0.08, ei(s.on(SLIDES, SHUTS)));
        let (p, high) = bridge.at(u, 0.0);
        let near = ei(s.on(SHUTS - 0.3, SHUTS));
        let p = along(p, stop, near);
        fx.streaks(
            up(p, MID - 0.2),
            bridge.way + PI,
            3.0 * s.on(SLIDES, SHUTS),
            0.8,
            WHITE,
            0.8,
        );
        fx.pose(
            b.ball,
            Pose {
                off: rel(p),
                lift: high.min(3.0),
                roll: -40.0 * s.on(SLIDES, SHUTS),
                squash: 0.12 * s.on(SLIDES, SHUTS),
                way: bridge.way,
                ..Pose::REST
            },
        );
        return;
    }
    let fly = s.on(SHUTS + 0.35, HOME);
    let u = eo(fly);
    let flat = 1.0 - seg(fly, 0.0, 0.12);
    let p = along(stop, b.at, u);
    fx.pose(
        b.ball,
        Pose {
            off: rel(p),
            lift: 5.0 * bump(fly),
            roll: 540.0 * fly * -s.dir(),
            squash: -0.42 * flat * (0.75 + 0.25 * cos(hangs * 40.0)) - 0.2 * fade(s.since(HOME), 0.2),
            way: if fly < 0.5 { 0.0 } else { PI / 2.0 },
            ..Pose::REST
        },
    );
    fx.star(
        up((stop.0 - 0.8 * s.dir(), stop.1), LOW + 0.5),
        2.4,
        TEETH,
        hangs,
        s.seed + 5,
    );
    fx.shock(stop, 3.4, seg(hangs, 0.0, 0.35), BRASS_HI);
    for side in [-1.0, 1.0] {
        let a = PI / 2.0 * side;
        fx.arc3(
            up(stop, MID + 0.5),
            1.6 + 1.4 * seg(hangs, 0.0, 0.2),
            a - 0.5,
            a + 0.5,
            0.16,
            WHITE,
            fade(hangs, 0.3),
        );
    }
    fx.dust(b.at, 1.4, seg(s.since(HOME), 0.0, 0.35), s.seed + 11);
}

/// The castle as it stands round a ball, and as a blow bursts it.
fn castles(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let Some(gone) = w.ended else {
        // its gate drops when the bridge is up again, and not before
        let falls = w.age - SHUTS * w.beat;
        let gate = ei(seg(falls, -0.07, 0.0));
        let mut castle = Castle::whole(w.at, dir, gate, w.t);
        castle.shake = 0.12 * ring(falls, 8.0, 0.35) + 0.06 * ring(w.age, 7.0, 0.35);
        castle.hot = (0.35 * fade(falls, 0.12)).max(0.3 * fade(w.age, 0.12));
        castle.draw(fx);
        return;
    };
    // its towers are thrown out, tumbling, its walls in lumps between them
    let left = 1.0 - ei(seg(gone, 0.85, 1.2));
    if left > 0.03 {
        for i in 0..4u64 {
            let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i as usize];
            let an = angle((0.0, 0.0), (x, y));
            let hit = w.blow.map_or(0.5, |b| 0.5 + 0.5 * cos(an - b));
            let fly = seg(gone, 0.0, 0.75 + 0.2 * rnd(w.seed, i));
            let p = polar(
                w.at,
                an + 0.3 * rnd2(w.seed, 10 + i) * fly,
                1.41 * KEEP + (1.2 + 2.2 * hit) * eo(fly),
            );
            let h = MID + 0.5 + (2.0 + 2.0 * hit) * bump(fly) - (MID + 0.2) * fly;
            let spin = x * (1.4 + 3.0 * rnd(w.seed, 20 + i)) * eo(fly);
            falling_tower(fx, p, h, spin, left);
            for j in 0..2u64 {
                let an = an + 0.5 + 0.55 * j as f64;
                let p = polar(w.at, an, KEEP + (1.0 + 2.6 * rnd(w.seed, 30 + 2 * i + j)) * eo(fly));
                let mut t = Tool::new(
                    Place::facing(
                        up(p, 0.4 + 2.6 * bump(fly)),
                        5.0 * rnd2(w.seed, 40 + 2 * i + j) * eo(fly),
                    )
                    .scaled(left, left),
                );
                t.bar(-0.46, -0.34, 0.46, 0.3, SHADE).bar(-0.46, 0.0, 0.46, 0.34, STONE);
                fx.tool(t);
            }
        }
    }
    if gone > 0.012 {
        fx.chips(up(w.at, MID), w.blow, gone, 1.0, 12, 9.0, STONE, w.seed);
    }
    fx.dust(w.at, 2.6, seg(gone, 0.0, 0.5), w.seed + 1);
    fx.shock(w.at, 4.2, seg(gone, 0.0, 0.36), TEETH);
}

/// A tower that was thrown out of its place, `left` of it still there.
fn falling_tower(fx: &mut Fx, p: P, h: f64, spin: f64, left: f64) {
    let mut t = Tool::new(Place::facing(up(p, h), spin).scaled(left, left));
    t.bar(-0.5, -0.62, 0.5, 0.42, STONE);
    t.bar(0.14, -0.62, 0.5, 0.42, SHADE).flat();
    t.slab(&[(-0.74, 0.32), (0.0, 1.5), (0.74, 0.32)], ROOF);
    t.slab(&[(-0.74, 0.32), (0.0, 1.5), (-0.1, 0.32)], ROOF_HI).flat();
    fx.tool(t);
}

/// What the wall leaves: the drawbridge's end stamped into the paper, its boards and its iron.
fn printed(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let first = s.blows.iter().find(|b| b.slot == 0);
    let c = first.map_or(shot.at(1.0).0, |b| b.at);
    let gate = (s.me.0 + s.dir() * HINGE, s.me.1);
    let way = angle(gate, c);
    let end = off(c, way, if first.is_some() { -1.05 } else { 0.0 }, 0.0);
    if s.age < 0.0 {
        return;
    }
    let long = dist(gate, end).min(5.2);
    let quad =
        |x0: f64, x1: f64, y0: f64, y1: f64| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| off(end, way, x, y));
    fx.press(&quad(-long, 0.0, -WIDE, WIDE), 0.5);
    let mut pen = fx.stain();
    for i in 0..4 {
        let y = -WIDE + 0.5 * WIDE * f64::from(i);
        let from = -long * (0.82 + 0.18 * rnd(s.seed, 50 + i as u64));
        pen.poly(&quad(from, 0.0, y + 0.06, y + 0.5 * WIDE - 0.06), hex(0xcfa56c), 0.5);
    }
    for x in [-0.3, -2.4] {
        pen.poly(&quad(x - 0.2, x + 0.2, -WIDE, WIDE), hex(0x6b5a66), 0.6);
    }
}

// ---- SUBSONIC: three bounces on the springboard, and it falls flat on its belly among the enemies

/// The pool's water, its light, and the tiles round it.
const POOL: Col = hex(0x2fb6e6);
const SHINE: Col = hex(0xb6f3ff);
const TILE: Col = hex(0xf2f6ff);
/// The bathing cap and its stripe; the board and its rubber.
const CAP: Col = hex(0xff5aa8);
const STRIPE: Col = hex(0xfff3fa);
const BOARD: Col = hex(0xfdf4de);
const RUBBER: Col = hex(0x2f7fe0);
/// The skin of a belly that has just met the water.
const SORE: Col = hex(0xff6f8e);

/// How big it is as it lies there, how many of its own size.
const BELLY: f64 = 2.9;
/// When it is gone upward, and when it comes down again out of the top of the picture, beats from the one.
const AWAY: f64 = -1.0;
const DOWN: f64 = -0.42;
/// When it goes under, and when it stands on its mat again.
const SINKS: (f64, f64) = (2.0, 3.3);

/// Where it falls: among the enemies, as far from each as there is room for, and how big it can be there.
fn berth(s: &Strike) -> (P, f64) {
    let mut best = (f64::MIN, s.to, BELLY);
    for i in 0..110u64 {
        let p = polar(s.to, i as f64 * 2.4, 0.5 * (i as f64).sqrt());
        let on = (p.0 - 0.5 * s.page.0) * s.dir();
        if on < 2.2 || on > 0.5 * s.page.0 - 3.0 || !(3.4..s.page.1 - 3.4).contains(&p.1) {
            continue;
        }
        let room = s.foes.iter().map(|b| dist(b.at, p)).fold(9.0, f64::min);
        let score = room.min(BELLY + 1.4) - 0.22 * dist(p, s.to) - 0.12 * (on - 5.0).abs();
        if score > best.0 {
            best = (score, p, (room - 1.1).clamp(1.9, BELLY));
        }
    }
    (best.1, best.2)
}

fn belly_flop(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let (c, r) = berth(s);
    fx.dim(0.25 * eio(s.on(-4.0, -2.5)) * (1.0 - eio(s.on(2.6, 3.8))));
    pool(fx, s, c, r);
    if s.b < 1.0 {
        springboard(fx, s);
    }
    if s.b < AWAY + 0.4 {
        bounces(fx, s);
    } else {
        flops(fx, s, c, r);
    }
    for b in &s.blows {
        thrown(fx, s, b, c);
    }
}

/// The swimming pool on the enemies' half of the page: it runs full through the aim and runs out again at the end.
fn pool(fx: &mut Fx, s: &Strike, c: P, r: f64) {
    let full = eio(s.on(-4.0, -2.4)) * (1.0 - eio(s.on(3.2, 4.3)));
    if full <= 0.01 {
        return;
    }
    let (near, far) = (
        0.5 * s.page.0 + 0.4 * s.dir(),
        if s.side == 0 { s.page.0 - 0.7 } else { 0.7 },
    );
    let (x0, x1) = (near.min(far), near.max(far));
    let (y0, y1) = (0.7, s.page.1 - 0.7);
    // (its corners are round)
    let shape = |g: f64, r: f64| -> Vec<P> {
        let mut pts = Vec::new();
        for (cx, cy, a) in [
            (x1 - g - r, y1 - g - r, 0.0),
            (x0 + g + r, y1 - g - r, 0.5 * PI),
            (x0 + g + r, y0 + g + r, PI),
            (x1 - g - r, y0 + g + r, 1.5 * PI),
        ] {
            for i in 0..=5 {
                pts.push(polar((cx, cy), a + f64::from(i) * PI / 10.0, r));
            }
        }
        pts
    };
    fx.paper()
        .poly(&shape(-0.16, 1.7), INK, 0.9 * full)
        .poly(&shape(0.0, 1.6), TILE, full)
        .poly(&shape(0.6, 1.1), INK, 0.9 * full)
        .poly(&shape(0.72, 1.0), POOL, full);
    // (it shines by itself: under the lamp of a low special it would be a hole)
    let mut pen = fx.light();
    pen.poly(&shape(0.0, 1.6), TILE, 0.62 * full)
        .poly(&shape(0.6, 1.1), hex(0x12446c), full)
        .poly(&shape(0.72, 1.0), POOL, 0.86 * full)
        .poly(&shape(1.9, 0.8), hex(0x239fd4), 0.6 * full);
    // the joints between its tiles
    let joint = hex(0x6f86b4);
    let n = ((x1 - x0 - 3.2) / 1.1).floor() as i32;
    for i in 0..=n {
        let x = x0 + 1.6 + (x1 - x0 - 3.2) * f64::from(i) / f64::from(n);
        for (a, b) in [(y0, y0 + 0.6), (y1 - 0.6, y1)] {
            pen.line((x, a), (x, b), 0.08, joint, full);
        }
    }
    let n = ((y1 - y0 - 3.2) / 1.1).floor() as i32;
    for i in 0..=n {
        let y = y0 + 1.6 + (y1 - y0 - 3.2) * f64::from(i) / f64::from(n);
        for (a, b) in [(x0, x0 + 0.6), (x1 - 0.6, x1)] {
            pen.line((a, y), (b, y), 0.08, joint, full);
        }
    }
    // light on the water: short waves that sway
    for i in 0..26u64 {
        let p = (
            x0 + 1.8 + (x1 - x0 - 3.6) * rnd(41, i),
            y0 + 1.6 + (y1 - y0 - 3.2) * ((i as f64 + rnd(42, i)) / 26.0),
        );
        let long = 0.5 + 0.6 * rnd(43, i);
        let sway = 0.35 * sin(s.t * 1.7 + i as f64);
        let pts: Vec<P> = (0..=6)
            .map(|j| {
                let u = f64::from(j) / 6.0;
                (
                    p.0 + sway + 2.0 * long * (u - 0.5),
                    p.1 + 0.14 * sin(u * TAU + s.t * 3.0 + i as f64),
                )
            })
            .collect();
        pen.stroke(&pts, 0.13, 0.13, SHINE, 0.75 * full);
    }
    // its shadow grows on it before it falls
    let grows = s.on(AWAY - 0.1, 0.0);
    if grows > 0.0 && s.age < 0.0 {
        let k = r * (0.25 + 0.95 * grows);
        pen.oval(c, 1.15 * k, 0.95 * k, 0.0, hex(0x0a2c5c), 0.3 + 0.5 * grows);
    }
    // rings run out from where it has gone in
    for from in [0.0, 0.6, 2.2, 2.9] {
        let u = seg(s.since(from), 0.0, 1.1);
        if u > 0.0 && u < 1.0 {
            pen.ring(c, 2.6 + 4.6 * eo(u), 0.24 * (1.0 - u), SHINE, (1.0 - u) * full);
        }
    }
}

/// The springboard beside its mat, seen from the side: how far its tip is bent down.
fn bent(s: &Strike) -> f64 {
    let mut bend = 0.0;
    for (b, k) in [(-3.0, 0.55), (-2.0, 0.85), (-1.0, 1.2)] {
        let age = s.since(b);
        bend += k * (fade(-age, 0.05) * f64::from(age < 0.0) + ring(age + 0.03, 5.0, if b < -1.5 { 0.4 } else { 0.9 }));
    }
    bend
}

/// Where the board's tip is, unbent.
fn tip(s: &Strike) -> P {
    (s.me.0 + 3.0 * s.dir(), s.me.1 + 0.9)
}

fn springboard(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - ei(s.on(0.3, 0.9)));
    if out < 0.05 {
        return;
    }
    let d = s.dir();
    let end = tip(s);
    let bend = bent(s);
    let foot = (end.0 - 4.4 * d, end.1);
    let mut t = Tool::new(Place::facing(up((foot.0, foot.1), LOW), 0.0).scaled(d * out, out));
    // its stand: two chrome posts, the rungs of its ladder between them
    for x in [0.1, 0.95] {
        t.bar(x - 0.1, -2.2, x + 0.1, 0.0, hex(0xdfe6f2)).metal();
    }
    for y in [-1.85, -1.35, -0.85, -0.35] {
        t.bar(0.1, y - 0.07, 0.95, y + 0.07, hex(0xaab4c8));
    }
    t.dot((1.9, -0.22), 0.24, RUBBER);
    // the board, its last part in rubber
    let line = |u: f64| (4.9 * u - 0.1, -bend * u * u);
    let part = |a: f64, b: f64, over: f64, under: f64| -> Vec<P> {
        let mut pts: Vec<P> = (0..=8)
            .map(|i| line(lerp(a, b, f64::from(i) / 8.0)))
            .map(|p| (p.0, p.1 + over))
            .collect();
        pts.extend(
            (0..=8)
                .rev()
                .map(|i| line(lerp(a, b, f64::from(i) / 8.0)))
                .map(|p| (p.0, p.1 - under)),
        );
        pts
    };
    t.slab(&part(0.0, 1.0, 0.2, 0.3), BOARD);
    t.slab(&part(0.5, 1.0, 0.2, 0.02), RUBBER).flat();
    fx.tool(t);
    // the twang: lines over and under its tip
    for b in [-3.0, -2.0, -1.0] {
        let u = seg(s.since(b), 0.0, 0.4);
        if u > 0.0 && u < 1.0 {
            for side in [-1.0, 1.0] {
                let p = (end.0 + 0.1 * d, end.1 + side * (0.75 + 0.5 * u) + bend * 0.5);
                fx.band(
                    MID + 0.3,
                    vec![((p.0 - 0.7 * d, p.1), 0.02), (p, 0.09), ((p.0 + 0.7 * d, p.1), 0.02)],
                    WHITE,
                    0.0,
                    true,
                    1.0 - u,
                );
            }
        }
    }
}

/// Up on the board in its bathing cap: it bounces on three beats, higher each time, and the third takes it out of the
/// picture.
fn bounces(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let end = tip(s);
    let stands = (end.0 - 0.75 * d, end.1 - 1.12);
    let beat = s.b.floor().max(-4.0);
    let u = (s.b - beat).clamp(0.0, 1.0);
    let bend = bent(s).max(0.0) * 0.8;
    let (p, lift, squash, roll) = if s.b < -3.0 {
        // it hops up onto the board from its mat
        let p = along(s.me, stands, eio(u));
        ((p.0, p.1 - 2.0 * bump(u)), 0.5 * bump(u), 0.0, 14.0 * d * bump(u))
    } else if s.b < AWAY {
        let high = if s.b < -2.0 { 1.9 } else { 3.4 };
        let up = 4.0 * u * (1.0 - u);
        let press = fade(s.since(beat), 0.12);
        (
            (stands.0, stands.1 - high * up + bend * press),
            1.3 * high * up,
            -0.3 * press + 0.12 * up,
            0.0,
        )
    } else {
        // and up, and away
        let v = seg(s.b, AWAY, AWAY + 0.4);
        ((stands.0 + 1.5 * d * v, stands.1 - 17.0 * v), 7.0 * v, 0.25 * v, 0.0)
    };
    fx.pose(
        s.who,
        Pose {
            off: (p.0 - s.me.0, p.1 - s.me.1),
            lift,
            squash,
            way: PI / 2.0,
            roll,
            ..Pose::REST
        },
    );
    let k = 1.0 + 0.075 * lift;
    let on = pop(s.on(-4.0, -3.7));
    cap(
        fx,
        p,
        k * on.max(0.05),
        1.0 + squash,
        roll.to_radians(),
        MID + 0.6,
        false,
    );
    if s.b >= AWAY {
        fx.streaks(up((p.0, p.1 + 1.2), MID), -PI / 2.0, 6.0, 1.6, WHITE, 0.9);
    }
}

/// Its bathing cap on the ball round `c`, its goggles pushed up on it, `k` its size, pressed `flat`, turned by `roll`; `off`
/// the ball, it is a whole one, swimming by itself.
fn cap(fx: &mut Fx, c: P, k: f64, flat: f64, roll: f64, h: f64, off: bool) {
    let mut t = Tool::new(Place::facing(up(c, h), roll).scaled(k * (1.0 - 0.55 * (flat - 1.0)), k * flat));
    let low = if off { -0.05 } else { 0.42 };
    let from = if off { 0.0 } else { 0.42 };
    let arc = |a: f64, b: f64, r: f64| -> Vec<P> {
        (0..=14)
            .map(|i| polar((0.0, 0.0), lerp(a, b, f64::from(i) / 14.0), r))
            .collect()
    };
    let mut dome = arc(from, PI - from, 1.1);
    dome.extend([(-0.55, low + 0.12), (0.0, low + 0.2), (0.55, low + 0.12)]);
    t.slab(&dome, CAP);
    // a white stripe from its front to its back
    t.slab(
        &[(-0.2, low + 0.16), (-0.17, 1.08), (0.17, 1.08), (0.2, low + 0.16)],
        STRIPE,
    )
    .flat();
    t.taper(&[(-0.78, 0.62), (-0.5, 0.86)], 0.06 * k, 0.06 * k, STRIPE)
        .flat();
    // the goggles: a strap, two blue glasses with the light in them
    let y = low + 0.2;
    t.taper(
        &smooth(
            &[
                (-1.04, y - 0.12),
                (-0.5, y + 0.02),
                (0.0, y + 0.06),
                (0.5, y + 0.02),
                (1.04, y - 0.12),
            ],
            3,
        ),
        0.1 * k,
        0.1 * k,
        hex(0x2c2f55),
    );
    for x in [-0.36, 0.36] {
        t.oval((x, y + 0.03), 0.33, 0.25, hex(0x2c2f55));
        t.oval((x, y + 0.03), 0.24, 0.17, hex(0x57e0ff)).flat();
        t.oval((x - 0.07, y + 0.09), 0.08, 0.05, WHITE).flat();
    }
    fx.tool(t);
}

/// It comes down flat out of the top of the picture; and there it lies, very pink, until it goes under and only its cap is
/// left.
fn flops(fx: &mut Fx, s: &Strike, c: P, r: f64) {
    if s.age < 0.0 {
        // (between the two it is nowhere: high over the page)
        let falls = s.on(DOWN, 0.0);
        let p = (c.0, c.1 - 19.0 * (1.0 - falls * (0.35 + 0.65 * falls)));
        lies(fx, s, p, r, 0.16, 0.0);
        if falls > 0.0 {
            fx.streaks(up((p.0, p.1 - r), MID), PI / 2.0, 7.0, 1.7 * r, WHITE, 0.9);
        }
        return;
    }
    // the crown of water that it throws up, foam all round it
    let grown = seg(s.now, -0.03, 0.17);
    let foam = 1.0 - ei(s.on(0.55, 1.5));
    if foam > 0.03 {
        let wide = (r + 0.5 + 2.1 * eo(grown)) * (0.7 + 0.3 * foam);
        let edge = |k: f64, inner: f64, n: u64| -> Vec<P> {
            let mut pts = jagged((0.0, 0.0), wide * k, 17, inner, 0.45, 0.25, s.seed + n);
            pts.push(pts[0]);
            smooth(&pts, 3)
        };
        let mut t = Tool::new(Place::facing(up(c, 0.3), 0.0).scaled(1.12, 0.92));
        t.slab(&edge(1.0, 0.8, 0), WHITE)
            .slab(&edge(0.86, 0.84, 1), SHINE)
            .flat()
            .slab(&edge(0.72, 0.9, 2), mix(POOL, WHITE, 0.25))
            .flat();
        fx.tool(t);
    }
    fx.crown(up(c, LOW + 0.2), r + 3.4, seg(s.now, -0.02, 0.85), SHINE, s.seed + 5);
    for i in 0..12u64 {
        let an = (i as f64 + 0.6 * rnd(s.seed, 60 + i)) * TAU / 12.0;
        let u = seg(s.now, 0.0, 0.6 + 0.2 * rnd(s.seed, 70 + i));
        let p = polar(c, an, r + 0.4 + (2.2 + 1.2 * rnd(s.seed, 80 + i)) * eo(u));
        fx.puff(up(p, 0.6), 0.75, TILE, u, s.seed + i);
    }
    if s.age > 0.012 {
        fx.splash(up(c, 1.4), None, s.age, 1.1, 18, 13.0, SHINE, s.seed);
    }
    fx.ripple(c, r + 9.0 * s.age, 1.8, 2.0, 0.5 * fade(s.age, 1.1));
    let press = 0.30 * fade(s.age, 0.3) + 0.1 * ring(s.age, 3.4, 1.1);
    let under = eio(s.on(SINKS.0, SINKS.1));
    if under < 1.0 {
        lies(fx, s, c, r * (1.0 - 0.75 * under), -0.12 - press, under);
    }
    // bubbles where it went
    for i in 0..9u64 {
        let u = s.on(2.3 + 0.13 * i as f64, 3.0 + 0.13 * i as f64);
        if u > 0.0 && u < 1.0 {
            let p = polar(c, 2.4 * i as f64, 0.5 * r * rnd(s.seed, 90 + i));
            let q = (0.16 + 0.2 * rnd(s.seed, 95 + i)) * (0.5 + 0.5 * u);
            fx.ring3(up((p.0, p.1 - 0.5 * u), MID + 0.4), q, 0.09, WHITE, 1.0 - u * u);
        }
    }
    // its cap swims on
    if under > 0.35 {
        let k = r * lerp(0.62, 0.42, seg(under, 0.35, 1.0));
        let bob = 0.12 * sin(s.t * 5.0);
        let own = seg(under, 0.35, 0.8);
        cap(
            fx,
            (c.0, c.1 + 0.4 * k + bob),
            k,
            0.85,
            0.16 * sin(s.t * 3.1),
            MID + 0.5,
            own > 0.5,
        );
    }
    // and it is back on its mat, wet through
    if s.b > SINKS.1 {
        let u = s.on(SINKS.1, SINKS.1 + 0.35);
        fx.pose(
            s.who,
            Pose {
                size: 0.3 + 0.7 * pop(u),
                roll: 14.0 * ring(s.since(SINKS.1), 8.0, 0.5),
                ..Pose::REST
            },
        );
        fx.splash(up(s.me, 1.8), None, s.since(SINKS.1), 0.6, 8, 6.0, SHINE, s.seed + 7);
    }
}

/// The tuba's own ball as it falls and lies: `r` of its size round `p`, pressed or stretched by `flat` down the page, its
/// belly the pinker the longer it lies there, `under` water by so much.
fn lies(fx: &mut Fx, s: &Strike, p: P, r: f64, flat: f64, under: f64) {
    fx.pose(
        s.who,
        Pose {
            off: (p.0 - s.me.0, p.1 - s.me.1),
            size: r,
            squash: flat,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let (tall, wide) = (1.0 + flat, 1.0 - 0.55 * flat);
    if s.age >= 0.0 {
        let pink = seg(s.age, 0.05, 0.5) * (1.0 - 0.6 * under);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.1), 0.0).scaled(r * wide, r * tall));
        t.oval((0.0, -0.12), 0.8, 0.74, SORE)
            .glass((0.5 * pink).max(0.01))
            .flat();
        if under > 0.0 {
            t.oval((0.0, 0.0), 1.06, 1.06, POOL).glass(0.9 * under);
        }
        fx.tool(t);
    }
    if under <= 0.35 {
        cap(fx, p, r, tall, 0.0, MID + 0.3, false);
    }
}

/// An enemy's ball as the wave gets there: it bobs on the water before it, is thrown up and out, and drops back in.
fn thrown(fx: &mut Fx, s: &Strike, b: &Blow, c: P) {
    let first = !s.blows.iter().any(|o| o.ball == b.ball && o.i < b.i);
    if b.age < 0.0 {
        if first {
            let on = eio(s.on(-3.0, -2.0));
            fx.pose(
                b.ball,
                Pose {
                    off: (0.0, 0.06 * on * sin(s.t * 4.0 + b.ball as f64)),
                    roll: 7.0 * on * sin(s.t * 2.6 + 2.0 * b.ball as f64),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // the water throws every ball up, a fountain under each
    fx.crown(
        up(b.at, LOW),
        2.1,
        seg(b.now, -0.05, 0.5),
        SHINE,
        s.seed + 20 + b.i as u64,
    );
    if b.popped || !first {
        return;
    }
    let an = angle(c, b.at);
    let u = seg(b.age, 0.0, 1.5 * s.beat);
    fx.pose(
        b.ball,
        Pose {
            off: polar((0.0, 0.0), an, 1.1 * bump(u)),
            lift: 7.0 * bump(u),
            roll: 360.0 * eio(u),
            squash: -0.25 * fade(b.age - 1.5 * s.beat, 0.2),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let drops = b.age - 1.5 * s.beat;
    fx.crown(up(b.at, LOW), 2.4, seg(drops, 0.0, 0.5), SHINE, s.seed + b.ball as u64);
}

/// What the belly flop leaves: its wet print on the page, and the cap.
fn flopped(fx: &mut Fx, s: &Strike) {
    let a = s.on(3.2, 4.3);
    if a <= 0.0 {
        return;
    }
    let (c, r) = berth(s);
    fx.soak(c, 1.1 * r, hex(0xa9cfee), 0.7 * a, s.seed + 9);
    if s.b < 4.4 {
        return;
    }
    let k = 0.42 * r;
    let at = |p: P| (c.0 + k * p.0, c.1 + 0.4 * k - 0.85 * k * p.1);
    let dome = |g: f64| -> Vec<P> {
        let mut pts: Vec<P> = (0..=14)
            .map(|i| polar((0.0, 0.0), PI * f64::from(i) / 14.0, 1.1 + g))
            .collect();
        pts.extend([(-0.6 - g, -0.02 - g), (0.0, 0.06 - g), (0.6 + g, -0.02 - g)]);
        pts.into_iter().map(at).collect()
    };
    let mut pen = fx.paper();
    pen.poly(&dome(0.1), INK, 0.95).poly(&dome(0.0), CAP, 1.0);
    pen.poly(
        &[(-0.2, 0.05), (-0.17, 1.08), (0.17, 1.08), (0.2, 0.05)].map(at),
        STRIPE,
        1.0,
    );
    pen.line(at((-1.0, 0.1)), at((1.0, 0.1)), 0.2 * k, hex(0x2c2f55), 1.0);
    for x in [-0.36, 0.36] {
        pen.oval(at((x, 0.16)), 0.36 * k, 0.26 * k, 0.0, hex(0x2c2f55), 1.0)
            .oval(at((x, 0.16)), 0.24 * k, 0.16 * k, 0.0, hex(0x57e0ff), 1.0);
    }
}
