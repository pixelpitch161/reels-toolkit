//! BASS DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them. A drum kit's bass drum is called the
//! kick, so it kicks: football, with one orange boot on a striped sock and nobody in the sock.
//!
//! - Ordinary, Kick drum (straight, dig): it shoots a football low over the grass, and the enemy goes into the goal
//!   that stands behind it; the net bulges and throws it back.
//! - LV2, FOUL PLAY (2 shots): a sliding tackle, studs first; then a mole in dark glasses comes up out of its hill, blows
//!   its whistle, and slaps the yellow card on the one that was fouled.
//! - LV3, DRIBBLE (wave): the boots dribble the ball in and out between the enemies and off every one of them, and then
//!   step on it.
//! - LOW, SUDDEN DEATH (crash, walks): kick-ups with the enemies, as many as there are, in the air all at once; and then
//!   a volley: the last one flies at us, splat, on the inside of the screen, squeaks down it and drops off.
//!
//! From Boxing: its new world there (the boot, the goal, the mole, the splat). New: what they do here.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(kick).marks(pitch).hit(THUD),
    lv2: Act::new(foul).marks(molehill).hit(KICKED),
    lv3: Act::new(dribble).hit(KICKED),
    low: Act::new(kick_ups).marks(studs).hit(KICKED),
    wears: None,
};

const THUD: Hit = Hit {
    star: 0.75,
    light: 0.25,
    dust: 0.4,
    ..Hit::FULL.in_col(SHOE_HI)
};

/// The specials' hits: they draw their own star ([`stars`]), for the shared one of a special has a frame of ink behind it.
const KICKED: Hit = Hit {
    star: 0.0,
    light: 0.2,
    dust: 0.0,
    ..THUD
};

const SHOE: Col = hex(0xff7a1e);
const SHOE_LO: Col = hex(0xc24e08);
const SHOE_HI: Col = hex(0xffc48e);
const SOCK: Col = hex(0x2a2833);
const SOCK_HI: Col = hex(0xf8f5ee);
const DARK: Col = hex(0x1c1a22);
const LEATHER: Col = hex(0xf9f9f4);
const NET: Col = hex(0xf4f7fa);
const GRASS: Col = hex(0x62b045);
const GRASS_LO: Col = hex(0x3f8232);
const CARD: Col = hex(0xffd530);
const MOLE: Col = hex(0x63545a);
const MOLE_HI: Col = hex(0x95838a);
const PINK: Col = hex(0xffa9b8);
const EARTH: Col = hex(0x85562f);
const EARTH_LO: Col = hex(0x54341a);
const STEEL: Col = hex(0xe2e8f0);

/// The beat a shot lands on.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.age / s.beat
}

/// The middle of what a shot lands on.
fn struck(shot: &Shot) -> P {
    let (touch, way) = shot.at(1.0);
    let deep = if shot.on == On::Ball || shot.on == On::Dome {
        1.0
    } else {
        0.45
    };
    polar(touch, way, deep)
}

/// A star at every blow, where `at` says it lands; under the balls, where it hides nobody.
fn stars(fx: &mut Fx, s: &Strike, r: f64, at: impl Fn(&Blow) -> P) {
    for q in s.blows.iter().filter(|q| q.landed()) {
        fx.star(up(at(q), LOW), r, SHOE_HI, q.now, s.seed + q.i as u64);
    }
}

/// The beat a blow lands on.
fn beat_of(b: &Blow) -> f64 {
    0.5 * b.slot as f64
}

/// A football boot on a striped sock, nobody in it: `at` is its ankle; it looks the way `dir` (1 right, -1 left), `roll`
/// is how far its toe is turned down (radians), `k` its size, `leg` how much of the sock there is.
fn boot(fx: &mut Fx, at: P3, dir: f64, roll: f64, k: f64, leg: f64) {
    if k < 0.05 {
        return;
    }
    let turned = if dir < 0.0 { -roll } else { roll };
    let mut t = Tool::new(Place::facing(at, turned).scaled(dir * k, k));
    for x in [-0.4, -0.08, 0.66, 0.98, 1.28] {
        t.slab(
            &[(x - 0.11, -0.8), (x + 0.11, -0.8), (x + 0.07, -1.06), (x - 0.07, -1.06)],
            DARK,
        );
    }
    let n = (leg / 0.38).ceil() as u32;
    for i in 0..n {
        let (y0, y1) = (
            0.12 + 0.38 * f64::from(i),
            (0.12 + 0.38 * f64::from(i + 1)).min(0.12 + leg),
        );
        let w = |y: f64| 0.34 + 0.09 * (y / 1.2).min(1.0);
        let col = if i % 2 == 0 { SOCK } else { SOCK_HI };
        t.slab(
            &[
                (-w(y0) - 0.08, y0),
                (w(y0) - 0.08, y0),
                (w(y1) - 0.08, y1),
                (-w(y1) - 0.08, y1),
            ],
            col,
        );
    }
    let top = 0.12 + leg;
    t.bar(-0.52, top - 0.08, 0.36, top + 0.14, SHOE);
    t.slab(
        &[
            (-0.58, -0.7),
            (-0.68, -0.15),
            (-0.54, 0.3),
            (0.36, 0.34),
            (0.52, 0.06),
            (0.95, -0.12),
            (1.4, -0.22),
            (1.64, -0.44),
            (1.6, -0.7),
        ],
        SHOE,
    )
    .slab(&[(-0.62, -0.84), (1.6, -0.84), (1.66, -0.66), (-0.6, -0.66)], SOCK_HI)
    .slab(
        &[(1.12, -0.17), (1.4, -0.22), (1.64, -0.44), (1.6, -0.66), (1.06, -0.66)],
        SHOE_HI,
    )
    .flat()
    .slab(
        &[
            (-0.58, -0.66),
            (-0.68, -0.15),
            (-0.54, 0.3),
            (-0.34, 0.3),
            (-0.36, -0.66),
        ],
        SHOE_LO,
    )
    .flat();
    for i in 0..3 {
        let x = 0.4 + 0.2 * f64::from(i);
        let y = 0.02 - 0.09 * f64::from(i);
        t.taper(&[(x - 0.06, y - 0.24), (x + 0.1, y + 0.03)], 0.05 * k, 0.05 * k, WHITE)
            .flat();
    }
    fx.tool(t);
}

/// A football of the radius `r` that rolls along the way `way`, `turned` radians by now.
fn football(fx: &mut Fx, at: P3, way: f64, turned: f64, r: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    t.dot((0.0, 0.0), r, LEATHER);
    let (g, h) = (0.5257, 0.8507);
    let (c, n) = (cos(turned), sin(turned));
    for i in 0..12 {
        let (a, b) = (if i % 2 == 0 { g } else { -g }, if i / 2 % 2 == 0 { h } else { -h });
        let (x, y, z) = match i / 4 {
            0 => (0.0, a, b),
            1 => (a, b, 0.0),
            _ => (b, 0.0, a),
        };
        let (x, z) = (x * c + z * n, z * c - x * n);
        if z > 0.1 {
            t.dot((0.9 * r * x, 0.9 * r * y), r * (0.13 + 0.2 * z), DARK).flat();
        }
    }
    fx.tool(t);
}

// ---- Kick drum: a goal

/// How far behind the enemy the goal's line is, how deep its net and how wide it is to each side.
const LINE: f64 = 1.7;
const DEEP: f64 = 1.8;
const HALF: f64 = 2.5;

/// The goal behind `c` as one sees it from above, its mouth toward where the shot comes from; the net pushed out by
/// `push` in its middle.
fn goal(fx: &mut Fx, c: P, way: f64, k: f64, push: f64) {
    if k < 0.05 {
        return;
    }
    let at = |on: f64, across: f64| off(c, way, LINE + k * on, k * across);
    let deep = |y: f64| {
        let q = (1.0 - (y / HALF) * (y / HALF)).max(0.0);
        DEEP + push * q * q
    };
    let line = |pts: Vec<(P, f64)>, fx: &mut Fx| fx.band(LOW, pts, NET, 0.0, true, 0.95);
    for i in 0..=8 {
        let y = lerp(-HALF, HALF, f64::from(i) / 8.0);
        line(
            vec![
                (at(0.0, y), 0.035),
                (at(0.5 * deep(y), 0.96 * y), 0.035),
                (at(deep(y), 0.9 * y), 0.035),
            ],
            fx,
        );
    }
    for j in 1..=4 {
        let u = f64::from(j) / 4.0;
        let pts = (0..=10)
            .map(|i| {
                let y = lerp(-HALF, HALF, f64::from(i) / 10.0);
                (at(u * deep(y), y * (1.0 - 0.1 * u)), if j == 4 { 0.06 } else { 0.035 })
            })
            .collect();
        line(pts, fx);
    }
    let post = 0.17 * k;
    fx.pipe(LOW + 0.5, &[(at(0.0, -HALF), post), (at(0.0, HALF), post)], WHITE, 0.6);
    for side in [-1.0, 1.0] {
        let mut t = Tool::new(Place::facing(up(at(0.0, side * HALF), LOW + 0.6), 0.0));
        t.dot((0.0, 0.0), 0.27 * k, WHITE);
        fx.tool(t);
    }
}

/// How far into the net the enemy is at the beat `b` after the shot.
fn netted(b: f64) -> f64 {
    3.15 * eo(seg(b, 0.0, 0.24)) - 1.75 * eio(seg(b, 0.42, 0.85)) - 1.4 * eio(seg(b, 0.85, 1.7))
}

/// The ordinary attack.
fn kick(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let b = s.b;
    let dir = s.dir();
    let off_at = b - shot.gone / s.beat;
    let c = struck(shot);
    let (touch, in_way) = shot.at(1.0);
    let scores = shot.on != On::Note;
    let deep = s.blows.first().is_some_and(|q| !q.popped && !q.shielded);
    if scores {
        let k = pop(s.on(-2.4, -1.9)) - ei(s.on(3.5, 4.1));
        let push = if deep {
            (netted(b) - 1.9).max(0.0) * 0.9 + 0.35 * ring(s.since(0.5).max(0.0), 3.0, 0.4)
        } else {
            0.0
        };
        goal(fx, c, in_way, k, push);
    }
    // the ball
    let r = 0.52;
    let tee = 1.15;
    let (p0, way0) = shot.at(tee / shot.len);
    let bonk = polar(touch, in_way, -0.45);
    let (p, h, way, turned) = if b < off_at {
        let falls = s.on(-3.9, -3.5);
        let h = 1.0 + 6.0 * (1.0 - ei(falls)) + 1.3 * bump(s.on(-3.5, -3.15)) + 0.4 * bump(s.on(-3.15, -2.95));
        (p0, h, way0, 0.4)
    } else if b < 0.0 {
        let u = s.on(off_at, 0.0);
        let d = lerp(tee, shot.len - 0.45, u);
        let (p, way) = shot.at(d / shot.len);
        (p, 1.0 + 0.5 * bump((3.0 * u).fract()), way, 0.4 + (d - tee) / r)
    } else {
        // it bounces off, up and to one side, and trickles away
        let side = if rnd(s.seed, 7) < 0.5 { 1.0 } else { -1.0 };
        let to = off(bonk, in_way, -1.6, 1.9 * side);
        let gone = off(to, in_way, -1.5, 0.9 * side);
        let u = s.on(0.0, 1.0);
        let h = 1.0 + 4.4 * bump(u) + 1.6 * bump(s.on(1.0, 1.5)) + 0.5 * bump(s.on(1.5, 1.8));
        let q = along(along(bonk, to, u), gone, eo(s.on(1.0, 3.0)));
        (q, h, in_way + PI, 6.0 * u + 4.0 * eo(s.on(1.0, 3.0)))
    };
    let shrink = 1.0 - ei(s.on(3.4, 3.8));
    if b > -3.9 {
        if b > off_at && b < 0.0 {
            fx.streaks(up(p, h), way, 2.6, 0.55, WHITE, 0.9);
            for i in 0..3u64 {
                // clods of turf along its way
                let t0 = off_at + 0.5 * i as f64 + 0.2;
                if b > t0 {
                    let q = shot.at(lerp(tee, shot.len, seg(t0, off_at, 0.0)) / shot.len).0;
                    fx.chips(up(q, LOW), None, s.since(t0), 0.6, 7, 4.5, GRASS, s.seed + i);
                }
            }
        }
        football(fx, up(p, h), way, turned, r * shrink);
    }
    // the boot: back it goes, and through
    let show = pop(s.on(-3.6, -3.25)) - ei(s.on(-1.5, -1.15));
    let back = eio(s.on(-3.0, off_at - 0.22));
    let through = eo(s.on(off_at - 0.22, off_at + 0.3));
    let swing = -1.25 * back * (1.0 - ei(s.on(off_at - 0.22, off_at)));
    let swing = swing + 1.05 * through * f64::from(b >= off_at) + 0.09 * sin(TAU * 1.5 * b) * (1.0 - back);
    let k = 0.95 * show;
    let long = 3.3;
    let hip = (p0.0 - dir * 2.0, p0.1 - long - 0.42);
    let ankle = (hip.0 + dir * long * sin(swing), hip.1 + long * cos(swing));
    boot(fx, up(ankle, MID + 0.6), dir, -swing, k, 1.9);
    if b >= off_at {
        fx.star(up(p0, MID + 0.9), 1.3, SHOE_HI, s.since(off_at), s.seed);
    }
    // the enemy, in the net and out again
    if let Some(blow) = s.blows.first()
        && deep
        && b >= 0.0
    {
        let on = netted(b);
        fx.pose(
            blow.ball,
            Pose {
                off: polar((0.0, 0.0), in_way, on),
                squash: -0.28 * fade(s.age, 0.12) - 0.16 * bump(s.on(0.2, 0.5)),
                way: in_way,
                roll: dir * (100.0 * on),
                ..Pose::REST
            },
        );
    }
}

/// What the ordinary attack leaves: a strip of mown grass and a white line.
fn pitch(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = struck(shot);
    let way = shot.at(1.0).1;
    let u = eo(s.on(-2.2, -1.6));
    if shot.on == On::Note || u <= 0.0 || !fx.seen(c, 5.0) {
        return;
    }
    let mut pen = fx.stain();
    for i in 0..5 {
        let (x0, x1) = (-1.6 + 1.05 * f64::from(i), -0.55 + 1.05 * f64::from(i));
        let y = 2.9 * u;
        let quad = [
            off(c, way, x0, -y),
            off(c, way, x1, -y),
            off(c, way, x1, y),
            off(c, way, x0, y),
        ];
        let (col, a) = if i % 2 == 0 { (GRASS, 0.27) } else { (GRASS_LO, 0.2) };
        pen.poly(&quad, col, a);
    }
    pen.line(
        off(c, way, LINE, -2.9 * u),
        off(c, way, LINE, 2.9 * u),
        0.16,
        WHITE,
        0.8,
    );
}

// ---- FOUL PLAY: a foul, and the referee

/// Where the mole comes up: beyond the enemy, a little down the page.
fn hill(s: &Strike, c: P) -> P {
    let dir = s.dir();
    let spots = [(2.75, 0.55), (2.4, 1.7), (2.4, -1.4), (-2.6, 1.3)];
    let others: Vec<P> = (s.foes.iter().chain(&s.mates))
        .map(|o| o.at)
        .filter(|&p| dist(p, c) > 0.5)
        .collect();
    spots
        .into_iter()
        .map(|(x, y)| (c.0 + x * dir, c.1 + y))
        .map(|p| {
            let near = others.iter().map(|&o| dist(o, p)).fold(3.0, f64::min);
            let page = (p.0 - 1.0).min(s.page.0 - 1.0 - p.0).min(s.page.1 - 1.2 - p.1).min(0.6);
            (near + page, p)
        })
        .fold((f64::MIN, c), |m, q| if q.0 > m.0 + 0.3 { q } else { m })
        .1
}

/// The referee: a mole, up out of its hill by `out`; `arm` is where its card hand is (a page point), `blow` how hard it
/// whistles.
fn mole(fx: &mut Fx, at: P, dir: f64, out: f64, look: f64, blow: f64) {
    let rise = 1.55 * out;
    let place = Place::facing(up((at.0, at.1 - rise + 0.55), MID + 0.2), 0.05 * look).scaled(dir, 1.0);
    let mut t = Tool::new(place);
    // its shirt is black, as a referee's is
    t.oval((0.0, -0.5), 0.74, 0.95, DARK)
        .slab(&[(-0.3, 0.2), (0.0, -0.12), (0.3, 0.2)], WHITE)
        .flat();
    let x = 0.14 * look;
    t.oval((x, 0.55), 0.62, 0.6, MOLE)
        .oval((x + 0.3, 0.42), 0.46, 0.3, MOLE_HI);
    t.dot((x + 0.76, 0.5), 0.15, PINK);
    // dark glasses: it has never seen a thing
    t.taper(&[(x - 0.5, 0.72), (x + 0.4, 0.76)], 0.04, 0.04, DARK).flat();
    for q in [-0.16, 0.3] {
        t.oval((x + q, 0.73), 0.21, 0.19, DARK)
            .taper(&[(x + q - 0.09, 0.77), (x + q + 0.02, 0.83)], 0.035, 0.02, WHITE)
            .flat();
    }
    for i in 0..3 {
        let q = -0.2 + 0.18 * f64::from(i);
        t.taper(&[(x + q, 1.08), (x + q - 0.06, 1.3)], 0.07, 0.02, MOLE);
    }
    if blow > 0.02 {
        t.bar(x + 0.62, 0.1, x + 1.0, 0.27, STEEL)
            .metal()
            .dot((x + 1.0, 0.1), 0.17, STEEL)
            .metal();
        t.dot((x + 0.42, 0.2), 0.16 + 0.12 * blow, MOLE_HI);
    }
    fx.tool(t);
    if blow > 0.3 {
        let q = place.point((x + 1.25, 0.25));
        for i in -1..=1 {
            let a = if dir > 0.0 { -0.25 } else { PI + 0.25 } + 0.55 * f64::from(i);
            fx.band(
                MID + 1.0,
                vec![
                    (polar(q, a, 0.15), 0.09 * blow),
                    (polar(q, a, 0.15 + 0.75 * blow), 0.04),
                ],
                WHITE,
                0.0,
                true,
                1.0,
            );
        }
    }
}

/// The hill it comes out of: `front` is what lies before it.
fn mound(fx: &mut Fx, at: P, k: f64, front: bool) {
    if k < 0.05 {
        return;
    }
    let h = if front { MID + 0.5 } else { LOW };
    let mut t = Tool::new(Place::facing(up((at.0, at.1 + 0.55), h), 0.0).scaled(k, k));
    if front {
        t.slab(
            &[
                (-1.35, -0.42),
                (-1.15, -0.05),
                (-0.75, 0.2),
                (-0.35, 0.08),
                (0.0, 0.2),
                (0.4, 0.06),
                (0.8, 0.22),
                (1.15, -0.02),
                (1.35, -0.42),
                (0.7, -0.62),
                (-0.7, -0.62),
            ],
            EARTH,
        );
        for (x, y, r) in [
            (-0.8, -0.18, 0.17),
            (-0.25, -0.3, 0.14),
            (0.3, -0.12, 0.18),
            (0.85, -0.25, 0.13),
        ] {
            t.dot((x, y), r * k, mix(EARTH, WHITE, 0.14));
        }
    } else {
        t.oval((0.0, 0.0), 1.4, 0.72, EARTH)
            .oval((0.0, 0.12), 0.86, 0.4, EARTH_LO)
            .flat();
    }
    fx.tool(t);
}

/// A shot's angle as a boot that looks the way `dir` sees it: 0 level, more is down the page.
fn slope(way: f64, dir: f64) -> f64 {
    let a = if dir > 0.0 { way } else { PI - way };
    (a + PI).rem_euclid(TAU) - PI
}

/// LV2.
fn foul(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let b = s.b;
    let dir = s.dir();
    let off_at = b - shot.gone / s.beat;
    let c = struck(shot);
    let second = s.shots.get(1).map_or(1.0, |q| lands(s, q));
    // the tackle: a run-up on the spot, and then it slides, studs first
    let show = pop(s.on(-3.8, -3.4));
    let lies = eio(s.on(off_at - 0.35, off_at));
    let gone = ei(s.on(0.4, 1.0));
    let (p0, _) = shot.at(0.0);
    let trot = (4.0 * b).rem_euclid(1.0);
    let (at, roll) = if b < off_at {
        let stand = (p0.0 + 0.1 * dir, p0.1 - 0.9 - 0.45 * bump(trot) * (1.0 - lies));
        let way = slope(shot.at(0.0).1, dir);
        (stand, lerp(0.22 * sin(TAU * 2.0 * b), way - 0.5 * PI, lies))
    } else {
        let u = s.on(off_at, 0.0);
        let d = lerp(0.0, shot.len - 0.95, u) + 0.55 * eo(s.on(0.0, 0.35));
        let (p, way) = shot.at(d / shot.len);
        let p = if d > shot.len { polar(p, way, d - shot.len) } else { p };
        // and then it makes itself scarce
        (
            (p.0 - 7.0 * dir * gone, p.1 + 0.25 * eo(u) - 0.5 * gone),
            lerp(slope(way, dir) - 0.5 * PI, 0.0, eio(s.on(0.3, 0.5))),
        )
    };
    if gone < 1.0 && show > 0.0 {
        if b > off_at && b < 0.3 {
            let u = b.min(0.0);
            for i in 0..5u64 {
                let t0 = off_at + (u - off_at) * i as f64 / 5.0;
                let q = shot.at(seg(t0, off_at, 0.0)).0;
                fx.chips(
                    up(q, LOW),
                    None,
                    s.since(t0),
                    0.5,
                    6,
                    5.0,
                    if i % 2 == 0 { GRASS } else { EARTH },
                    s.seed + i,
                );
            }
            fx.streaks(up(at, MID), if dir > 0.0 { 0.0 } else { PI }, 2.6, 0.9, WHITE, 0.8);
        }
        boot(fx, up(at, MID + 0.4), dir, roll, 0.95 * show, 1.7);
    }
    // the referee
    let m = hill(s, c);
    let heap = pop(s.on(-0.35, 0.1));
    let out = pop(s.on(0.12, 0.42)) - eio(s.on(2.95, 3.35));
    let whistle = bump(s.on(0.42, 0.86)).min(0.7) / 0.7;
    mound(fx, m, heap, false);
    if (-0.35..0.6).contains(&b) {
        fx.chips(up(m, MID), None, s.since(-0.3), 0.7, 9, 4.0, EARTH, s.seed + 50);
    }
    let toward = if c.0 >= m.0 { 1.0 } else { -1.0 };
    if out > 0.02 {
        // it looks the other way, then this way
        let look = lerp(0.0, 1.0, s.on(0.5, 0.8)) - 1.6 * bump(s.on(1.9, 2.6));
        mole(fx, m, toward, out, look, whistle);
    }
    // the card: up, and slap
    let up_card = eo(s.on(second - 0.42, second - 0.14));
    let slap = ei(s.on(second - 0.14, second));
    let peels = ei(s.on(second + 1.7, second + 2.2));
    let hand = (m.0 + 0.75 * toward, m.1 - 0.75);
    let high = (m.0 + 0.3 * toward, m.1 - 2.9);
    // (it sticks to the side of the ball that is nearer to the mole)
    let away = angle(c, m);
    let stuck = polar(c, away, 0.62);
    if out > 0.5 && b < second + 0.75 {
        let p = along(along(hand, high, up_card), stuck, slap);
        let p = along(p, hand, eio(s.on(second + 0.15, second + 0.5)));
        let from = (m.0 + 0.5 * toward, m.1 - 0.35);
        let mut t = Tool::new(Place::page(MID + 0.7));
        t.taper(&[from, along(from, p, 0.55), p], 0.2, 0.17, DARK)
            .dot(p, 0.24, PINK);
        fx.tool(t);
    }
    if b > second - 0.42 && peels < 1.0 {
        let p = along(along(hand, high, up_card), stuck, slap);
        let p = (p.0, p.1 + 2.4 * peels);
        let lean = 0.3 * toward * (1.0 - slap) - 0.22 * toward * slap
            + 2.6 * peels
            + 0.25 * ring(s.since(second).max(0.0), 5.0, 0.25);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.9), lean).scaled(1.0 - 0.6 * peels, 1.0));
        t.slab(&[(-0.44, -0.62), (0.44, -0.62), (0.44, 0.62), (-0.44, 0.62)], CARD)
            .slab(
                &[(-0.34, -0.5), (-0.2, -0.5), (-0.2, 0.5), (-0.34, 0.5)],
                mix(CARD, WHITE, 0.6),
            )
            .flat();
        fx.tool(t);
    }
    stars(fx, s, 1.5, |q| {
        if beat_of(q) > 0.0 {
            polar(q.at, away, 1.0)
        } else {
            q.rim
        }
    });
    // the victim: off its feet, and then this
    let Some(first) = s.blows.first() else { return };
    let popped = s.blows.iter().any(|q| q.popped && b >= beat_of(q));
    if b < 0.0 || popped || s.blows.iter().any(|q| q.shielded) {
        return;
    }
    let u = s.on(0.0, 0.72);
    let since = s.since(second);
    let push = if c.0 >= m.0 { 1.0 } else { -1.0 };
    fx.pose(
        first.ball,
        Pose {
            off: (push * 0.35 * fade(since, 0.25) + 0.5 * dir * bump(u), -0.9 * bump(u)),
            lift: 1.7 * bump(u),
            squash: -0.24 * fade(s.since(0.72), 0.16) * f64::from(b >= 0.72) - 0.22 * fade(since, 0.16),
            way: if b < 0.95 { PI / 2.0 } else { away },
            roll: dir * 360.0 * eo(u) + push * 16.0 * ring(since.max(0.0), 3.0, 0.35),
            ..Pose::REST
        },
    );
}

/// What LV2 leaves: the track of the slide, and a molehill.
fn molehill(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = struck(shot);
    let off_at = s.b - shot.gone / s.beat;
    let u = s.on(off_at, 0.0);
    if u > 0.0 {
        let pts: Vec<P> = (0..=12).map(|i| shot.at(u * f64::from(i) / 12.0).0).collect();
        let mut pen = fx.stain();
        pen.stroke(&pts, 0.5, 0.75, EARTH, 0.28);
        for side in [-0.3, 0.0, 0.3] {
            let q: Vec<P> = pts.iter().map(|p| (p.0, p.1 + side)).collect();
            pen.stroke(&q, 0.05, 0.07, EARTH_LO, 0.42);
        }
    }
    let k = seg(s.b, 3.0, 3.3);
    let m = hill(s, c);
    if k > 0.0 && fx.seen(m, 2.5) {
        // a ragged heap of crumbs round a dark hole
        let at = (m.0, m.1 + 0.55);
        let heap = |r: f64, o: P| -> Vec<P> {
            (0..20u64)
                .map(|i| {
                    let (a, r) = (TAU * i as f64 / 20.0, r * (1.0 + 0.17 * rnd2(s.seed, 60 + i)));
                    (at.0 + o.0 + r * cos(a), at.1 + o.1 + 0.6 * r * sin(a))
                })
                .collect()
        };
        let mut pen = fx.paper();
        pen.poly(&heap(1.42, (0.1, 0.14)), DARK, 0.2 * k)
            .poly(&heap(1.36, (0.0, 0.0)), EARTH_LO, k)
            .poly(&heap(1.12, (-0.05, -0.08)), EARTH, k);
        for i in 0..18u64 {
            let (a, r) = (
                TAU * (i as f64 + 0.6 * rnd(s.seed, 90 + i)) / 18.0,
                0.75 + 0.95 * rnd(s.seed, 120 + i),
            );
            let col = [EARTH_LO, mix(EARTH, WHITE, 0.22), EARTH][(i % 3) as usize];
            pen.disc(
                (at.0 + r * cos(a), at.1 - 0.05 + 0.6 * r * sin(a)),
                0.09 + 0.09 * rnd(s.seed, 150 + i),
                col,
                k,
            );
        }
        fx.stain().oval((at.0, at.1 - 0.06), 0.55, 0.27, 0.0, DARK, 0.9 * k);
    }
}

// ---- DRIBBLE: in and out, and off every one of them

/// The way the ball takes: past every enemy it hits, on that enemy's beat.
struct Dribble {
    /// The beat and the point of every touch, in order.
    on: Vec<(f64, P)>,
    /// The beat of the last enemy.
    last: f64,
}

fn dribbled(s: &Strike) -> Dribble {
    let dir = s.dir();
    let start = off(s.me, if dir > 0.0 { 0.0 } else { PI }, 2.3, 0.0);
    let start = (start.0, start.1 + 0.7);
    let mut on = vec![(-9.0, start), (-2.3, start)];
    let mut order: Vec<(f64, P)> = s.blows.iter().map(|q| (beat_of(q), q.at)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    if order.is_empty() {
        order.push((0.0, s.to));
    }
    for (i, &(beat, at)) in order.iter().enumerate() {
        let from = on[on.len() - 1].1;
        let q = polar(at, angle(at, from), 1.45);
        if i == 0 {
            // on its way over it is played from one foot to the other
            for (j, side) in [1.0, -1.0, 1.0].into_iter().enumerate() {
                let u = (j as f64 + 1.0) / 4.0;
                let p = along(start, q, u);
                on.push((lerp(-2.3, beat, u), off(p, angle(start, q), 0.0, 0.8 * side)));
            }
        }
        on.push((beat, q));
    }
    let (last, q) = on[on.len() - 1];
    // off the last one, and on over the page
    let away = (q.0 - 0.3 * dir, q.1 + 1.9);
    on.push((last + 0.5, away));
    on.push((last + 1.3, (away.0 + 6.0 * dir, away.1 + 1.4)));
    Dribble { on, last }
}

impl Dribble {
    fn at(&self, b: f64) -> (P, f64) {
        let k = self.on.partition_point(|q| q.0 <= b).clamp(1, self.on.len() - 1);
        let ((b0, p), (b1, q)) = (self.on[k - 1], self.on[k]);
        let u = seg(b, b0, b1);
        (along(p, q, if b1 - b0 > 3.0 { 0.0 } else { eo(u) }), u)
    }
}

/// LV3.
fn dribble(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let dir = s.dir();
    let way = dribbled(s);
    let slips = way.last + 0.5;
    let (p, u) = way.at(b);
    let (q, _) = way.at(b + 0.04);
    let show = pop(s.on(-3.9, -3.5));
    if show <= 0.0 {
        return;
    }
    // before it sets off it juggles it from one foot to the other on the spot
    let idle = b < -2.3;
    let p = if idle { (p.0 + 0.55 * sin(TAU * b), p.1) } else { p };
    let heading = if idle || dist(p, q) < 1e-6 {
        if dir > 0.0 { 0.0 } else { PI }
    } else {
        angle(p, q)
    };
    let h = 0.95 + 0.7 * bump(u) * f64::from(!idle);
    if b < way.last + 1.3 {
        let rolled = 2.2 * (p.0 + p.1);
        if !idle {
            fx.streaks(up(p, h), heading, 1.5 * (1.0 - u) + 0.3, 0.5, WHITE, 0.8);
        }
        football(fx, up(p, h), if idle { 0.0 } else { heading }, rolled, 0.55 * show);
    }
    stars(fx, s, 1.5, |q| q.rim);
    // the two boots after it, whose turn it is swinging through
    let body = {
        let (a, _) = way.at((b - 0.1).min(slips));
        (a.0 - 1.35 * dir, a.1 - 1.15)
    };
    let falls = s.on(slips, slips + 0.62);
    let fades = 1.0 - ei(s.on(slips + 1.6, slips + 2.0).min(1.0));
    for i in 0..2 {
        let phase = TAU * b + PI * f64::from(i);
        let (sw, rise) = (sin(phase), cos(phase).max(0.0));
        let far = f64::from(i);
        let stand = (body.0 + dir * (0.62 * sw - 0.1 * far), body.1 - 0.42 * rise - 0.3 * far);
        let (at, roll) = if falls <= 0.0 {
            (stand, -0.45 * sw + 0.12)
        } else {
            // whoops: both go up in the air and come down on their backs, soles up
            let up_air = 2.6 * bump(falls);
            let end = (
                stand.0 + dir * (0.9 * falls + 0.9 * far),
                stand.1 - up_air + 0.7 * ei(falls),
            );
            let kicks = 0.12 * sin(TAU * 1.5 * b + 2.0 * far) * f64::from(falls >= 1.0);
            (end, -(PI + 0.35 - 0.7 * far) * eo(falls) + kicks)
        };
        boot(fx, up(at, MID + 0.5 - 0.2 * far), dir, roll, 0.8 * show * fades, 1.0);
    }
    if falls >= 1.0 {
        fx.dust(
            (body.0 + 1.4 * dir, body.1 + 1.0),
            1.8,
            s.on(slips + 0.62, slips + 1.3),
            s.seed,
        );
    }
}

// ---- SUDDEN DEATH: kick-ups

/// How big the boot is that does them.
const BIG: f64 = 1.2;

/// Its kicks: the first blow on each of its five eighths. The others are none: a note that joins a chord, what a popped ball
/// left over, what a dome throws back.
fn kicks_of(s: &Strike) -> Vec<&Blow> {
    (0..5)
        .filter_map(|slot| s.blows.iter().find(|q| q.slot == slot && q.ball != s.who))
        .collect()
}

/// LOW.
fn kick_ups(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let dir = s.dir();
    // its kicks, when and where: each falls on the nearest other enemy that still stands
    let mine = kicks_of(s);
    let mut kicks: Vec<(f64, P)> = mine.iter().map(|q| (beat_of(q), q.at)).collect();
    if kicks.is_empty() {
        kicks = (0..5).map(|i| (0.5 * f64::from(i), s.to)).collect();
    }
    let last = kicks.len() - 1;
    // where the boot stands so that the one it kicks lies on its toe
    let stand = |c: P| (c.0 - 1.5 * BIG * dir, c.1 + 1.85);
    let (start, first) = ((s.me.0 + 1.6 * dir, s.me.1 - 0.7), stand(kicks[0].1));
    // it hops over on its one leg, having tapped its toe for a while
    let hops = 4.0;
    let u = s.on(-2.35, -0.4);
    let hop = bump((hops * u).fract());
    let tap = if b < -2.4 { bump((2.0 * b).rem_euclid(1.0)) } else { 0.0 };
    let show = pop(s.on(-3.9, -3.5)) - ei(s.on(3.7, 4.2));
    let mut at = along(start, first, u);
    at.1 -= 1.5 * hop + 0.05;
    let mut roll = -0.32 * tap + 0.25 * hop * sin(TAU * hops * u);
    for (i, &(t, c)) in kicks.iter().enumerate() {
        // every kick: down, and a flick of the toe
        let dips = bump(seg(b, t - 0.3, t));
        let flick = eo(seg(b, t - 0.07, t + 0.05)) - eio(seg(b, t + 0.08, t + 0.34));
        if i == last && last > 0 {
            // the volley: all the way back, and all the way through
            let back = eio(seg(b, t - 0.42, t - 0.12)) - ei(seg(b, t - 0.12, t));
            let through = eo(seg(b, t, t + 0.22)) - eio(seg(b, t + 0.6, t + 1.1));
            roll += 0.95 * back - 1.25 * through;
            at.0 += dir * (-1.6 * back + 1.0 * through);
            let meets = eio(seg(b, t - 0.4, t)) - eio(seg(b, t + 0.6, t + 1.1));
            at.1 -= 0.7 * back + 1.0 * through + 1.05 * meets;
        } else {
            roll += 0.28 * dips - 0.6 * flick;
            at.1 += 0.22 * dips - 0.5 * flick;
        }
        // and in one hop over to the next one, which is on its way down
        if let Some(&(t1, to)) = kicks.get(i + 1) {
            let v = eio(seg(b, t + 0.08, t1 - 0.05));
            let far = dist(c, to);
            at.0 += (to.0 - c.0) * v;
            at.1 += (to.1 - c.1) * v - (0.3 * far).min(1.7) * bump(v);
            roll += 0.5 * (far / 6.0).min(1.0) * bump(v);
        }
    }
    // (under the balls: the enemy lies on the toe, and when it bursts nothing stands before it)
    boot(fx, up(at, MID - 0.3), dir, roll, BIG * show, 2.7);
    if u > 0.0 && u < 1.0 {
        let land = (hops * u).floor() / hops;
        let q = along(start, first, land);
        fx.dust((q.0, q.1 + 1.0), 1.0, (hops * u).fract(), s.seed + (hops * u) as u64);
    }
    let kicked = |q: &Blow| mine.iter().any(|k| k.i == q.i);
    stars(fx, s, 1.5, |q| if kicked(q) { (q.at.0, q.at.1 + 0.95) } else { q.rim });
    // the enemies: each is in the air until the boot is back under it
    for (i, &q) in mine.iter().enumerate() {
        let t0 = beat_of(q);
        let next = mine[i + 1..].iter().find(|o| o.ball == q.ball).map(|o| beat_of(o));
        if b < t0 || next.is_some_and(|t1| b >= t1) || q.popped || q.shielded {
            continue;
        }
        if i == last {
            at_us(fx, s, q, t0);
            continue;
        }
        // (one that is not kicked again comes down by itself, and bounces once)
        let t1 = next.unwrap_or(t0 + 1.0);
        let v = seg(b, t0, t1);
        let again = if next.is_some() {
            0.0
        } else {
            bump(seg(b, t1, t1 + 0.4))
        };
        let high = [2.1, 2.3, 2.6, 3.3][i.min(3)] * ((t1 - t0) / 0.5).min(1.6);
        let sway = [0.3, -0.35, 0.3, 0.0][i.min(3)] * bump(v);
        let turns = if i % 2 == 0 { 360.0 } else { -360.0 };
        fx.pose(
            q.ball,
            Pose {
                off: (dir * sway, -high * 4.0 * v * (1.0 - v) - 0.5 * again),
                lift: 0.8 * bump(v),
                squash: -0.26 * fade(s.since(t0), 0.09) - 0.2 * fade(s.since(t1), 0.12) * f64::from(b >= t1),
                way: PI / 2.0,
                roll: dir * turns * v,
                ..Pose::REST
            },
        );
    }
}

/// The volley on the beat `volley`: the one it hits flies at us, onto the glass of the screen.
fn at_us(fx: &mut Fx, s: &Strike, q: &Blow, volley: f64) {
    let (b, c, dir) = (s.b, q.at, s.dir());
    let splat = volley + 0.34;
    let drops = splat + 1.05;
    let near = ei(seg(b, volley, splat));
    let falls = eio(seg(b, drops, drops + 0.4));
    let slides = eio(seg(b, splat + 0.3, drops));
    let hits = s.since(splat);
    let size = lerp(lerp(1.0, 2.75, near), 1.0, falls);
    let on_glass = b >= splat && b < drops;
    fx.pose(
        q.ball,
        Pose {
            off: (
                0.3 * dir * near * (1.0 - falls),
                (-1.7 * near + 2.2 * slides) * (1.0 - falls),
            ),
            lift: 4.0 * near * (1.0 - falls),
            size,
            squash: -0.2 * fade(hits, 0.2) * f64::from(b >= splat) + 0.09 * slides * (1.0 - falls)
                - 0.3 * fade(s.since(drops + 0.4), 0.16) * f64::from(b >= drops + 0.4),
            way: PI / 2.0,
            roll: dir * (25.0 * near * (1.0 - slides) + 12.0 * sin(TAU * 1.5 * b) * f64::from(on_glass) * slides),
            ..Pose::REST
        },
    );
    if b >= splat {
        // the glass of the screen cracks where it was hit: a star of thin lines, and some across from one to the next
        let a = 1.0 - seg(b, drops, drops + 0.35);
        let o = (c.0 + 0.3 * dir, c.1 - 1.7);
        let grown = eo(seg(hits, 0.0, 0.07));
        let ang = |i: u64| i as f64 * TAU / 9.0 + 0.3 * rnd2(s.seed, i % 9);
        for i in 0..9 {
            let l = (3.6 + 1.8 * rnd(s.seed, 20 + i)) * grown;
            let line: Vec<(P, f64)> = (0..=5u64)
                .map(|j| {
                    let u = j as f64 / 5.0;
                    let jag = 0.2 * rnd2(s.seed, 40 + 6 * i + j) * bump(u);
                    (off(o, ang(i), lerp(0.25, l, u), jag), lerp(0.045, 0.014, u))
                })
                .collect();
            fx.band(9.0, line, WHITE, 0.0, false, 0.9 * a);
        }
        for (i, r) in [(0, 1.7), (1, 2.6), (3, 2.0), (4, 2.9), (6, 1.8), (7, 2.5)] {
            let across = vec![
                (polar(o, ang(i), r * grown), 0.022),
                (polar(o, 0.5 * (ang(i) + ang(i + 1)), 0.9 * r * grown), 0.03),
                (polar(o, ang(i + 1), 1.08 * r * grown), 0.022),
            ];
            fx.band(9.0, across, WHITE, 0.0, false, 0.8 * a);
        }
        // (behind the ball, which is as big as the screen)
        fx.star(up(o, LOW), 4.3, SHOE_HI, hits, s.seed + 3);
    }
    if b >= drops + 0.4 {
        fx.dust(c, 1.9, seg(b, drops + 0.4, drops + 1.1), s.seed + 5);
    }
}

/// What the LOW leaves: a print of its studs by each one it kicked.
fn studs(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let col = mix(INK, EARTH_LO, 0.5);
    for q in kicks_of(s) {
        let (i, c) = (q.i as u64, q.at);
        let u = seg(s.b, beat_of(q), beat_of(q) + 0.2);
        if u <= 0.0 || !fx.seen(c, 4.0) {
            continue;
        }
        let o = (
            c.0 - dir * (1.9 + 0.5 * rnd2(s.seed, i)),
            c.1 + 1.6 + 0.6 * rnd2(s.seed, 9 + i),
        );
        let lean = 0.25 * rnd2(s.seed, 18 + i);
        let mut pen = fx.stain();
        for (x, y, r) in [
            (-0.45, -0.14, 0.12),
            (-0.45, 0.14, 0.12),
            (0.4, -0.2, 0.13),
            (0.4, 0.2, 0.13),
            (0.8, -0.16, 0.12),
            (0.8, 0.16, 0.12),
            (1.1, 0.0, 0.12),
        ] {
            let p = off(o, if dir > 0.0 { lean } else { PI - lean }, x, y);
            pen.disc(p, r, col, 0.5 * u);
        }
    }
}
