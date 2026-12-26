//! ROOM SERVICE: whoever stands beside the golden bell has to ring it, and every time something bigger falls on that one.

use super::super::prelude::*;
use super::{GOLD_DARK, GOLDEN, LINE, SKY, tinkles};

/// When the bell lands and is rung in the move itself. (As the rules have it.)
const LANDS: f64 = -3.0;
/// How long before it lands a thing hangs up there.
const FALL: f64 = 0.22;

/// One guest: when it rings, on which floor point the bell is, when it falls, and which of the three.
struct Guest {
    who: usize,
    ting: f64,
    falls: f64,
    which: usize,
}

fn guests<'t>(tings: impl Iterator<Item = &'t Told>, falls: impl Iterator<Item = &'t Told>) -> Vec<Guest> {
    let falls: Vec<&Told> = falls.collect();
    let one = |t: &Told| {
        let who = *t.who.first()?;
        let f = falls
            .iter()
            .find(|f| f.b > t.b && f.b < t.b + 2.0 && f.who.contains(&who));
        Some(Guest {
            who,
            ting: t.b,
            falls: f.map_or(t.b + 1.0, |f| f.b),
            which: f.map_or(t.n as usize, |f| f.n as usize),
        })
    };
    tings.filter_map(one).collect()
}

/// What a guest does: it leans over to the bell at `bell`, looks up, and is flat.
fn rings(s: &Scene, g: &Guest, bell: (f64, f64), b: f64) -> Body {
    let mut own = Body::SAME;
    let (x, y) = s.at_rest(g.who);
    let (dx, dy) = (bell.0 - x, bell.1 - y);
    let l = dmath::hypot(dx, dy).max(1.0);
    let hops = hop(b, g.ting - 0.3, g.ting + 0.3);
    own.by = (dx / l * 24.0 * hops, dy / l * 24.0 * hops, 20.0 * hops);
    own.roll = 16.0 * (dx / l) * hops;
    // it looks up: it stretches, and trembles
    let looks = there(b, g.ting + 0.35, g.falls, 0.12);
    own.squash = (1.0 - 0.06 * looks, 1.0 + 0.1 * looks);
    own.by.0 += 2.0 * looks * wave(7.0 * b);
    let (deep, long) = [(0.36, 0.7), (0.62, 1.1), (0.8, 1.7)][g.which.min(2)];
    if b >= g.falls - 0.02 {
        let flat = 1.0 - spring(seg(b, g.falls + 0.45 * long, g.falls + long));
        own.squash.0 *= 1.0 + 0.6 * deep * flat;
        own.squash.1 *= 1.0 - deep * flat;
    }
    own
}

/// (Where somebody stands on the boards.)
trait AtRest {
    fn at_rest(&self, who: usize) -> (f64, f64);
}

impl AtRest for Scene<'_> {
    fn at_rest(&self, who: usize) -> (f64, f64) {
        self.foot(who)
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut own = Body::SAME;
    if who == p.who {
        // a small bow: at your service
        own.roll = 10.0
            * there(b, -3.4, -2.4, 0.3)
            * if s.foot(p.foe().unwrap_or(who)).0 >= s.foot(who).0 {
                1.0
            } else {
                -1.0
            };
        return own;
    }
    let Some(bell) = p.told("ting").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return own;
    };
    for g in guests(p.all("ting"), p.all("falls")).iter().filter(|g| g.who == who) {
        own = own.and(rings(s, g, bell, b));
        // left, right: is it for me?
        own.roll += -20.0 * there(b, -2.1, -1.55, 0.12) + 20.0 * there(b, -1.6, -1.2, 0.12);
    }
    own
}

pub fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mut own = Body::SAME;
    for g in guests(it.all("ting"), it.all("falls")).iter().filter(|g| g.who == who) {
        if (g.ting - 0.4..g.falls + 1.9).contains(&b) {
            let bell = it
                .all("ting")
                .find(|t| t.b == g.ting)
                .and_then(|t| t.sq.first())
                .map_or((0.0, 0.0), |&q| s.at(q));
            own = own.and(rings(s, g, bell, b));
        }
    }
    own
}

/// The move itself: the bell comes flying, lands, and the first guest rings.
pub fn room_service(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(at) = p.told("ting").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return;
    };
    if (LANDS - 0.7..LANDS).contains(&b) {
        let u = seg(b, LANDS - 0.7, LANDS);
        let fly = Throw::new(s.top(p.who), up(at, 0.0), 150.0).in_view(s, 60.0);
        let (x, y, z) = fly.at(u);
        bell(fx, (x, y, z), 0.5 + 0.5 * u, 0.0, 2.0 * (1.0 - u));
    }
    if b >= LANDS {
        fx.shock(at, 96.0, seg((b - LANDS) * s.beat, 0.0, 0.35), GOLDEN);
        fx.dust(at, 40.0, seg(b, LANDS, LANDS + 0.8), u64::from(p.sn));
    }
    for g in guests(p.all("ting"), p.all("falls")) {
        service(fx, s, &g, b, p.sn);
    }
}

pub fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.last("ting", b).or(it.next("ting", b)).unwrap_or(&it.came).sq.first() else {
        return;
    };
    let foot = s.at(q);
    let all = guests(it.all("ting"), it.all("falls"));
    for (i, g) in all.iter().enumerate() {
        service(fx, s, g, b, it.id * 9 + i as u32);
    }
    // (the hotel is its last guest's; then it goes, still shining)
    let goes = 1.0 - ei(seg(b, it.goes + 0.9, it.goes + 1.3));
    if goes <= 0.0 {
        return;
    }
    // (the first ting is told by the move: two beats after it has landed)
    let ting = all
        .iter()
        .map(|g| g.ting)
        .chain([-LANDS - 1.0])
        .filter(|&t| b >= t - 0.1)
        .fold(-9.0, f64::max);
    let press = hop(b, ting - 0.1, ting + 0.25);
    let land = 1.0 - spring(seg(b, 0.0, 0.5));
    let shakes = 0.09 * wave(5.0 * (b - ting)) * (1.0 - seg(b, ting, ting + 1.0));
    bell(fx, up((foot.0, foot.1), 0.0), goes * (1.0 + 0.2 * land), press, shakes);
    tinkles(fx, up((foot.0, foot.1 + 10.0), 74.0), b - ting);
    // it shines and knows nothing
    let blink = after((b + 0.3 * f64::from(it.id % 3)).rem_euclid(4.0), 2.3, 0.6);
    if let Some(u) = blink {
        little_star(fx, (foot.0 - 20.0, foot.1 + 14.0, 48.0), 13.0 * bump(u), 0.5 * u, WHITE);
    }
}

/// The golden hotel bell on its dark foot, 108 wide and 78 high, its button pressed by `press`.
fn bell(fx: &mut Fx, at: P3, size: f64, press: f64, roll: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let dome = |grow: f64| -> Vec<(f64, f64)> {
        (0..=14)
            .map(|i| {
                let a = dmath::PI * f64::from(i) / 14.0;
                (-(48.0 + grow) * dmath::cos(a), 14.0 + (46.0 + grow) * dmath::sin(a))
            })
            .collect()
    };
    t.oval((0.0, 7.0), 56.0, 14.0, [92.0, 40.0, 34.0]);
    t.oval((0.0, 11.0), 53.0, 11.0, [140.0, 62.0, 48.0]).flat();
    t.taper(
        &[(0.0, 56.0), (0.0, 72.0 - 8.0 * press)],
        5.0,
        5.0,
        [214.0, 222.0, 238.0],
    )
    .metal();
    t.oval((0.0, 74.0 - 9.0 * press), 15.0, 7.0, [236.0, 240.0, 250.0])
        .metal();
    t.slab(&dome(0.0), GOLDEN).metal();
    t.oval((0.0, 14.0), 48.0, 9.0, GOLD_DARK).flat();
    t.taper(
        &[(-36.0, 22.0), (-28.0, 40.0), (-14.0, 51.0)],
        4.0,
        3.0,
        [255.0, 250.0, 214.0],
    )
    .flat();
    t.taper(&[(34.0, 24.0), (30.0, 36.0)], 3.0, 2.0, [255.0, 236.0, 150.0])
        .flat();
    fx.tool(t);
}

/// What the guest gets: a shadow that grows, a thing that hangs up there for half a beat, and CLONK.
fn service(fx: &mut Fx, s: &Scene, g: &Guest, b: f64, seed: u32) {
    let lasts = [1.0, 1.3, 1.9][g.which.min(2)];
    if !(g.ting + 0.2..g.falls + lasts + 0.6).contains(&b) || !s.there(g.who) {
        return;
    }
    // (what has landed stays where it is, whoever walks out from under it; only the flower goes along)
    let foot = if b >= g.falls && g.which > 0 {
        s.foot_at(g.who, s.t - (b - g.falls) * s.beat)
    } else {
        s.foot(g.who)
    };
    let foot = (foot.0, foot.1 + 4.0);
    let wide = [46.0, 84.0, 92.0][g.which.min(2)];
    let k = seg(b, g.ting + 0.2, g.falls);
    if b < g.falls {
        fx.floor().ellipse(
            foot,
            wide * (0.3 + 0.9 * k),
            wide * 0.6 * (0.3 + 0.9 * k),
            INK,
            0.55 * k,
        );
    }
    // up there, then down on its head
    let tall = [70.0, 95.0, 215.0][g.which.min(2)] * std::f64::consts::SQRT_2;
    let hangs = (headroom(s, up(foot, 0.0)) - tall).clamp(150.0, 215.0);
    let head = {
        let flat = if b >= g.falls { s.top(g.who).2 } else { 2.0 * MID };
        // (the tub stays on its head until it slides off)
        flat.clamp(16.0, 2.0 * MID + 10.0) - 6.0
    };
    let fell = ei(seg(b, g.falls - FALL, g.falls));
    let comes = eo(seg(b, g.ting + 0.26, g.ting + 0.48));
    if comes <= 0.0 {
        return;
    }
    let z = lerp(hangs + 260.0 * (1.0 - comes), head, fell);
    let gone = ei(seg(b, g.falls + lasts, g.falls + lasts + 0.25));
    let size = 1.0 - gone;
    let u = b - g.falls;
    let at = (foot.0, foot.1 + 8.0, z);
    let sways = 0.05 * wave(1.5 * b) * (1.0 - fell);
    match g.which {
        0 => {
            if u < 0.0 {
                pot(fx, at, sways, 1.0, false);
            } else {
                // the pot is in pieces, and the flower stands on its head
                fx.chips(
                    up(foot, head + 14.0),
                    None,
                    u * s.beat,
                    0.9,
                    11,
                    260.0,
                    CLAY,
                    u64::from(seed),
                );
                pot(fx, at, 0.16 * wave(2.0 * u) * (1.0 - u.min(1.0)), size, true);
            }
        }
        1 => {
            let slides = eo(seg(u, 0.55, 0.95));
            let at = (
                at.0 + 56.0 * slides,
                at.1 + 10.0 * slides,
                lerp(at.2, 4.0, ei(seg(u, 0.55, 0.85))),
            );
            bathtub(fx, at, sways + 0.42 * slides * (1.0 - seg(u, 0.85, 1.05)), size, b);
            if u >= 0.0 {
                fx.splash(
                    up(foot, head + 60.0),
                    u * s.beat,
                    0.8,
                    16,
                    320.0,
                    [120.0, 206.0, 255.0],
                    seed.into(),
                );
            }
        }
        _ => {
            let shakes = 0.02 * wave(7.0 * u) * (1.0 - seg(u, 0.0, 0.7));
            hotel(
                fx,
                (
                    at.0,
                    at.1,
                    if u >= 0.0 {
                        at.2 * (1.0 - seg(u, 0.0, 0.06)) + 2.0
                    } else {
                        at.2
                    },
                ),
                sways + shakes,
                size,
            );
        }
    }
    let loud = [0.95, 1.35, 1.8][g.which.min(2)];
    let hit = up((foot.0, foot.1 + 16.0), head.max(30.0));
    let age = u * s.beat;
    fx.blow(hit, None, SKY, loud, age, seed.into());
    fx.shock(foot, 110.0 * loud, seg(age, 0.0, 0.45), WHITE);
    if u >= 0.0 && g.which > 0 {
        for i in 0..6u32 {
            let way = dmath::TAU * (f64::from(i) + 0.5) / 6.0;
            let p = polar(foot, way, 50.0 + 70.0 * loud * eo(seg(u, 0.0, 0.8)) * 0.6);
            fx.puff(
                up(p, 14.0),
                20.0 * loud,
                SMOKE,
                0.1 + 0.9 * seg(u, 0.0, 1.0),
                u64::from(seed + i),
            );
        }
    }
    fx.flash(hit, WHITE, 1.0 + 0.4 * loud, 90.0 * loud, age);
}

const CLAY: V3 = [214.0, 106.0, 58.0];

/// A flowerpot with a daisy in it, 70 high and 96 with the flower; `broken`: only what was in it.
fn pot(fx: &mut Fx, at: P3, roll: f64, size: f64, broken: bool) {
    if size <= 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), 1.15 * size);
    let from = if broken { 4.0 } else { 50.0 };
    t.taper(&[(0.0, from), (4.0, from + 20.0), (0.0, from + 36.0)], 5.4, 5.4, LINE)
        .flat();
    t.taper(
        &[(0.0, from), (4.0, from + 20.0), (0.0, from + 36.0)],
        3.2,
        3.2,
        [70.0, 176.0, 70.0],
    );
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (2.0, from + 8.0),
                (side * 14.0, from + 22.0),
                (side * 24.0, from + 18.0),
                (side * 14.0, from + 8.0),
            ],
            [90.0, 200.0, 84.0],
        );
    }
    let c = (0.0, from + 46.0);
    for i in 0..8 {
        let p = polar(c, dmath::TAU * f64::from(i) / 8.0, 15.0);
        t.dot(p, 9.4, LINE).flat();
    }
    for i in 0..8 {
        let p = polar(c, dmath::TAU * f64::from(i) / 8.0, 15.0);
        t.dot(p, 7.6, WHITE);
    }
    t.dot(c, 10.0, [255.0, 206.0, 40.0]);
    if broken {
        t.oval((0.0, 2.0), 22.0, 9.0, [98.0, 58.0, 38.0]);
    } else {
        t.oval((0.0, 50.0), 27.0, 6.0, [98.0, 58.0, 38.0]);
        t.slab(&[(-24.0, 44.0), (-18.0, 0.0), (18.0, 0.0), (24.0, 44.0)], CLAY);
        t.slab(
            &[(-30.0, 34.0), (-30.0, 50.0), (30.0, 50.0), (30.0, 34.0)],
            [236.0, 130.0, 76.0],
        );
    }
    fx.tool(t);
}

/// A white bathtub with golden lion feet, foam and a tap, 170 wide and 95 high.
fn bathtub(fx: &mut Fx, at: P3, roll: f64, size: f64, b: f64) {
    if size <= 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    const ENAMEL: V3 = [246.0, 250.0, 255.0];
    // the feet: a paw with a curl above it
    for side in [-1.0, 1.0] {
        t.taper(
            &[(side * 44.0, 26.0), (side * 58.0, 16.0), (side * 52.0, 6.0)],
            9.0,
            7.0,
            GOLDEN,
        )
        .metal();
        t.oval((side * 57.0, 4.0), 13.0, 7.0, GOLDEN).metal();
        for i in 0..3 {
            t.rod(
                (side * 57.0 - 7.0 + 7.0 * f64::from(i), 0.0),
                (side * 57.0 - 7.0 + 7.0 * f64::from(i), 5.0),
                1.3,
                GOLD_DARK,
            )
            .flat();
        }
    }
    // the tap
    t.taper(
        &[(66.0, 66.0), (66.0, 100.0), (56.0, 108.0), (44.0, 104.0), (42.0, 94.0)],
        6.0,
        6.0,
        [204.0, 214.0, 232.0],
    )
    .metal();
    t.rod((56.0, 114.0), (76.0, 114.0), 4.5, [204.0, 214.0, 232.0]).metal();
    // foam looks over the rim
    for i in 0..9 {
        let x = -64.0 + 13.5 * f64::from(i);
        t.dot(
            (x, 78.0 + 6.0 * dice(3, i as u64) + 1.5 * wave(b + 0.3 * f64::from(i))),
            13.0 + 5.0 * dice(4, i as u64),
            [214.0, 240.0, 255.0],
        );
    }
    // the tub, round below and wide above
    t.slab(
        &[
            (-84.0, 76.0),
            (-80.0, 52.0),
            (-68.0, 30.0),
            (-48.0, 18.0),
            (48.0, 18.0),
            (68.0, 30.0),
            (78.0, 52.0),
            (82.0, 76.0),
        ],
        ENAMEL,
    );
    t.slab(
        &[
            (-78.0, 50.0),
            (-67.0, 30.0),
            (-48.0, 19.0),
            (48.0, 19.0),
            (67.0, 30.0),
            (76.0, 50.0),
            (40.0, 34.0),
            (-40.0, 34.0),
        ],
        [196.0, 208.0, 232.0],
    )
    .flat();
    t.rod((-86.0, 77.0), (84.0, 77.0), 6.5, WHITE);
    t.taper(&[(-60.0, 62.0), (-54.0, 46.0)], 4.0, 3.0, WHITE).flat();
    fx.tool(t);
}

/// The whole hotel, 100 wide and 215 high: rows of lit windows, a red awning over the door, a roof with a little tower.
fn hotel(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    if size <= 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    const WALL: V3 = [232.0, 128.0, 112.0];
    const SHADE: V3 = [176.0, 78.0, 86.0];
    const LIT: V3 = [255.0, 226.0, 120.0];
    // its side in the shade, its front, its roof
    t.slab(&[(46.0, 0.0), (46.0, 176.0), (62.0, 168.0), (62.0, 8.0)], SHADE);
    t.slab(&[(-50.0, 0.0), (-50.0, 176.0), (48.0, 176.0), (48.0, 0.0)], WALL);
    t.slab(
        &[(-58.0, 174.0), (-44.0, 200.0), (42.0, 200.0), (66.0, 170.0)],
        [70.0, 92.0, 150.0],
    );
    t.slab(&[(-16.0, 196.0), (-16.0, 214.0), (14.0, 214.0), (14.0, 196.0)], WALL);
    t.slab(&[(-22.0, 212.0), (-1.0, 232.0), (20.0, 212.0)], [70.0, 92.0, 150.0]);
    t.dot((-1.0, 204.0), 5.0, LIT).hot();
    t.rod((-52.0, 174.0), (50.0, 174.0), 4.0, [255.0, 236.0, 214.0]);
    // windows, all lit but two
    for row in 0..5 {
        for col in 0..4 {
            let (x, y) = (-39.0 + 23.6 * f64::from(col), 58.0 + 23.0 * f64::from(row));
            let on = (row * 4 + col) % 11 != 6;
            t.slab(
                &[
                    (x - 7.6, y - 9.0),
                    (x - 7.6, y + 9.0),
                    (x + 7.6, y + 9.0),
                    (x + 7.6, y - 9.0),
                ],
                [110.0, 44.0, 56.0],
            )
            .flat();
            let w = &[
                (x - 5.6, y - 7.0),
                (x - 5.6, y + 7.0),
                (x + 5.6, y + 7.0),
                (x + 5.6, y - 7.0),
            ];
            if on {
                t.slab(w, LIT).flat();
            } else {
                t.slab(w, [74.0, 70.0, 116.0]).flat();
            }
        }
    }
    // the door under its awning, and two little trees
    t.slab(
        &[(-15.0, 0.0), (-15.0, 28.0), (13.0, 28.0), (13.0, 0.0)],
        [255.0, 206.0, 110.0],
    )
    .flat();
    t.rod((-1.0, 0.0), (-1.0, 28.0), 1.3, [110.0, 44.0, 56.0]).flat();
    for i in 0..5 {
        let x = -28.0 + 10.8 * f64::from(i);
        let col = if i % 2 == 0 { [226.0, 34.0, 60.0] } else { WHITE };
        t.slab(&[(x + 2.0, 42.0), (x + 9.0, 42.0), (x + 10.8, 27.0), (x, 27.0)], col);
    }
    for x in [-38.0, 36.0] {
        t.slab(
            &[(x - 6.0, 0.0), (x - 6.0, 9.0), (x + 6.0, 9.0), (x + 6.0, 0.0)],
            [150.0, 86.0, 50.0],
        );
        t.dot((x, 17.0), 10.0, [74.0, 170.0, 84.0]);
    }
    fx.tool(t);
}
