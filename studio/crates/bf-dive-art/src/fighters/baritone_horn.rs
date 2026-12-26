//! Baritone Horn, the bullfighter: a cape with a fence behind it, a plank on somebody's horns, a black bull that charges at
//! whoever moves, and a rose that makes a whole side see red.

use super::prelude::*;

mod wood;

use wood::{Hit, RED, STRIPE, fence, holes, plank};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => ole(fx, s, p, b),
        Slot::Lv2 => point_taken(fx, s, p, b),
        Slot::Lv3 => comes_down(fx, s, p, b),
        Slot::Low => the_rose(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "stuck" => on_its_horns(fx, s, it, b),
        "bull" => stands_and_stares(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => at_the_cape(s, p, b, who),
        Slot::Lv2 => thunk(p, b, who),
        Slot::Lv3 => the_squares_jump(s, p, b, who),
        Slot::Low => sees_red(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "stuck" => bonked(s, it, b, who),
        "bull" => tossed(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- what belongs to a bullfight

/// The cape and its lining, and what horns are made of.
const WINE: V3 = [168.0, 24.0, 58.0];
const FOLD: V3 = [112.0, 12.0, 42.0];
const LINING: V3 = [250.0, 200.0, 72.0];
const BONE: V3 = [252.0, 247.0, 232.0];
const TIP: V3 = [112.0, 100.0, 112.0];

/// Two white horns on the ball of `f`, `k` (0 to 1) of them out, the whole pair leaning by `lean` (radians, clockwise).
fn horns(fx: &mut Fx, s: &Scene, f: usize, k: f64, lean: f64) {
    let Some(((x, y, h), r)) = s.ball(f) else { return };
    if k <= 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing((x, y + 8.0, h + 6.0), lean));
    for side in [-1.0, 1.0] {
        let (x0, y0) = (0.52, 0.58);
        let p = |x: f64, y: f64| (side * r * (x0 + (x - x0) * k), r * (y0 + (y - y0) * k));
        let curve = [
            p(0.52, 0.58),
            p(0.90, 0.70),
            p(1.18, 0.98),
            p(1.26, 1.34),
            p(1.14, 1.72),
        ];
        // (thin buds at first: two fat ones with dark tips would be eyes)
        let thick = r * lerp(0.4, 1.0, seg(k, 0.1, 0.8));
        t.taper(&curve, 0.27 * thick, 0.05 * thick, BONE);
        if k > 0.6 {
            t.taper(
                &[p(1.26, 1.36), p(1.22, 1.56), p(1.14, 1.72)],
                0.11 * thick,
                0.05 * thick,
                TIP,
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// It snorts: puffs of steam to both sides of the ball of `f`, `k` (0 to 1) of them.
fn snorts(fx: &mut Fx, s: &Scene, f: usize, k: f64, b: f64, seed: u32) {
    let Some(((x, y, h), r)) = s.ball(f) else { return };
    if k <= 0.02 {
        return;
    }
    for i in 0..6u32 {
        let u = (1.0 * b + f64::from(i / 2) / 3.0).rem_euclid(1.0);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let at = (x + side * (0.95 * r + 46.0 * eo(u)), y + 10.0, h - 4.0 + 16.0 * u);
        fx.puff(at, 17.0 * k * (0.6 + 0.6 * u), WHITE, u, u64::from(seed + i));
    }
}

/// Clouds of dust that whoever ran from beat `from` to beat `to` has left behind. (`b` and those are beats of the same thing.)
fn dust_behind(fx: &mut Fx, s: &Scene, f: usize, (from, to): (f64, f64), b: f64, seed: u32) {
    let n = ((to - from) / 0.14).ceil().clamp(1.0, 16.0) as u32;
    for i in 0..n {
        let then = lerp(from, to, f64::from(i) / f64::from(n));
        if let Some(u) = after(b, then, 0.9) {
            fx.dust(s.foot_at(f, s.t - (b - then) * s.beat), 40.0, u, u64::from(seed + i));
        }
    }
}

/// Splinters of the red boards out of `at`.
fn splinters(fx: &mut Fx, at: P3, way: Option<f64>, age: f64, n: u64, seed: u32) {
    fx.chips(at, way, age, 1.0, n, 400.0, RED, u64::from(seed));
    fx.chips(at, way, 0.92 * age, 0.9, n / 2, 330.0, STRIPE, u64::from(seed) + 9);
    fx.chips(at, None, age, 0.8, n / 2, 260.0, WOOD, u64::from(seed) + 18);
}

// ---- Olé

/// When the enemy grows its horns, and when the cape is whisked away.
const GROWS: f64 = -2.0;
const WHISK: f64 = -0.34;
/// When it gets its horns out of the wood again.
const FREE: f64 = 1.25;

/// Whom it shakes its cape at, where that one stops, the way it runs, and when it sets off.
struct Run {
    foe: usize,
    stands: (f64, f64),
    ang: f64,
    starts: f64,
}

fn run_of(s: &Scene, p: &Played) -> Option<Run> {
    let t = p.told("cape")?;
    let (from, stands) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
    Some(Run {
        foe: *t.who.first()?,
        stands,
        ang: angle(from, stands),
        starts: -t.n,
    })
}

fn at_the_cape(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(run) = run_of(s, p) else { return Body::SAME };
    let (x, y) = (dmath::cos(run.ang), dmath::sin(run.ang));
    if who == p.who {
        // it hardly moves: a bow to the side as the cape flies up
        let k = there(b, WHISK - 0.1, 2.1, 0.3);
        return Body {
            by: (20.0 * x * k, 14.0 * y * k, 0.0),
            roll: 10.0 * k * if x < -0.2 { -1.0 } else { 1.0 },
            ..Body::SAME
        };
    }
    if who != run.foe {
        // trampled: up it goes, and over
        let Some(hit) = p.blows.iter().find(|h| h.who == who) else {
            return Body::SAME;
        };
        let u = seg(b, hit.b, hit.b + 0.9);
        let land = hop(b, hit.b + 0.85, hit.b + 1.2);
        return Body {
            by: (0.0, 0.0, if b < hit.b { 0.0 } else { 100.0 * bump(u) }),
            roll: 360.0 * eo(u) * f64::from(u8::from(u < 1.0)),
            squash: (1.0 + 0.2 * land, 1.0 - 0.24 * land),
            ..Body::SAME
        };
    }
    let starts = run.starts.min(-0.3);
    let red = there(b, GROWS, 1.0, 0.3);
    let tint = [1.0 + 0.2 * red, 1.0 - 0.28 * red, 1.0 - 0.28 * red];
    let tilt = 13.0 * x;
    if b < starts {
        // it paws the ground, and leans back
        let paws = seg(b, GROWS, GROWS + 0.3);
        let back = 13.0 * eo(seg(b, starts - 0.4, starts)) + 4.0 * paws * wave(2.0 * b).abs();
        return Body {
            by: (-x * back, -y * back, 0.0),
            roll: paws * (4.0 * wave(2.0 * b) - 0.8 * tilt * seg(b, starts - 0.4, starts)),
            tint,
            ..Body::SAME
        };
    }
    if b < 0.0 {
        // it gallops (from next to the cape it only butts)
        let short = run.starts > -0.05;
        let u = seg(b, starts, 0.0);
        let butts = if short {
            13.0 * (1.0 - u) + 17.0 * ei(u)
        } else {
            17.0 * u * u
        };
        return Body {
            by: (
                -x * butts,
                -y * butts,
                15.0 * wave(0.5 * (b - starts) / 0.21).abs() * (1.0 - u * u),
            ),
            roll: tilt,
            squash: (1.08, 0.95),
            tint,
            ..Body::SAME
        };
    }
    if !p.blows.iter().any(|h| h.who == who) {
        return Body::SAME;
    }
    // crash: flat against the wood, and it hangs there and quivers until it gets off
    let flat = 1.0 - eo(seg(b, 0.02, 0.4));
    let twang = (1.0 - seg(b, 0.0, 1.1)) * f64::from(u8::from(b < FREE));
    let off = hop(b, FREE - 0.05, FREE + 0.4);
    let stuck = 1.0 - seg(b, FREE - 0.05, FREE + 0.2);
    Body {
        by: (
            -x * (17.0 * stuck + 16.0 * off),
            -y * (4.0 * stuck + 16.0 * off),
            20.0 * off,
        ),
        roll: tilt * stuck + 8.0 * twang * wave(4.5 * b),
        squash: (
            1.0 - 0.24 * flat * x.abs(),
            1.0 + 0.16 * flat * x.abs() - 0.2 * flat * y.abs(),
        ),
        tint,
        ..Body::SAME
    }
}

/// The cape on its stick, whose middle is at `at`, `k` (0 to 1) of its size, blown by `wind`.
fn cape(fx: &mut Fx, at: P3, roll: f64, k: f64, wind: f64, b: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), k);
    let cloth = |grow: f64| -> Vec<(f64, f64)> {
        let x = |side: f64, v: f64| {
            side * (40.0 + 12.0 * v + grow) + wind * v * 13.0 * wave(1.3 * b - 0.5 * v) + 5.0 * v * side * wave(1.3 * b)
        };
        let y = |v: f64| -92.0 * v;
        let left = (0..=5).map(|i| f64::from(i) / 5.0).map(|v| (x(-1.0, v), y(v)));
        let hem = (1..10).map(|i| f64::from(i) / 10.0).map(|u| {
            let waves = 6.0 * wave(2.0 * u + 1.3 * b);
            (lerp(x(-1.0, 1.0), x(1.0, 1.0), u), -92.0 - grow - waves)
        });
        let right = (0..=5).rev().map(|i| f64::from(i) / 5.0).map(|v| (x(1.0, v), y(v)));
        left.chain(hem).chain(right).collect()
    };
    t.slab(&cloth(7.0), LINING).slab(&cloth(0.0), WINE).flat();
    for (i, x) in [-22.0, 2.0, 25.0].into_iter().enumerate() {
        let sway = wind * 11.0 * wave(1.3 * b - 0.4 + 0.1 * i as f64);
        t.taper(
            &[(x, -10.0), (x * 1.1 + 0.4 * sway, -46.0), (x * 1.25 + sway, -84.0)],
            2.0,
            4.6,
            FOLD,
        )
        .flat();
    }
    t.rod((-52.0, 1.0), (52.0, 1.0), 5.0, WOOD);
    fx.tool(t);
}

fn ole(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(run) = run_of(s, p) else { return };
    let (me, foe) = (s.foot(p.who), run.foe);
    let back = run.ang + dmath::PI;
    let crashed = b >= 0.0 && p.blows.iter().any(|h| h.who == foe);
    // (whoever runs to the front is behind the fence: one sees the tips of its horns come through)
    let gored = dmath::sin(run.ang) > 0.5;
    // the fence stands behind the cape, and the cape is what everybody looks at
    let post = polar(run.stands, back, 0.5 * Geo::SQ);
    let up_now = spring(seg(b, WHISK - 0.1, WHISK + 0.2)) * (1.0 - ei(seg(b, 1.7, 2.1)));
    if up_now > 0.03 {
        let hit = match crashed {
            false => Hit::Not,
            true if gored => Hit::Gored(there(b, 0.0, FREE + 0.1, 0.1)),
            true => Hit::Broken(0.19 * dmath::cos(run.ang)),
        };
        fence(fx, post, run.ang, up_now, hit, b);
    }
    let shows = spring(seg(b, -3.1, -2.7));
    let flies = seg(b, WHISK, 0.5);
    if shows > 0.03 && flies < 1.0 {
        // (beside the ball that holds it, before the fence)
        let far = 0.68 + 0.42 * (-dmath::sin(back)).max(0.0);
        let near = polar(me, back, far * Geo::SQ);
        let away = eo(flies);
        let side = if dmath::cos(run.ang) < -0.2 { -1.0 } else { 1.0 };
        let at = (near.0 + 190.0 * away * side, near.1 + 14.0, 88.0 + 190.0 * away);
        let flick = 0.16 * wave(1.0 * b) + 2.2 * away * side;
        cape(
            fx,
            at,
            flick,
            0.92 * shows * (1.0 - ei(seg(flies, 0.6, 1.0))),
            1.0 + 1.4 * away,
            b,
        );
    }
    // whoever sees it
    let grown = spring(seg(b, GROWS, GROWS + 0.35)) * (1.0 - ei(seg(b, 1.75, 2.05)));
    let grown = if gored && crashed {
        grown * spring(seg(b, FREE, FREE + 0.3))
    } else {
        grown
    };
    let lean = 0.85 * dmath::cos(run.ang) * seg(b, run.starts.min(-0.3) - 0.1, run.starts.min(-0.3) + 0.1);
    let tugs = 0.12 * wave(4.5 * b) * there(b, 0.0, 1.1, 0.05);
    horns(fx, s, foe, grown, lean * (1.0 - seg(b, FREE, FREE + 0.3)) + tugs);
    snorts(fx, s, foe, there(b, GROWS + 0.15, 0.0, 0.2), b, p.sn);
    dust_behind(fx, s, foe, (GROWS + 0.4, run.starts.min(-0.3)), b, p.sn);
    dust_behind(fx, s, foe, (run.starts, 0.0), b, p.sn + 31);
    if (run.starts..0.0).contains(&b) && run.starts < -0.05 {
        let (x, y, h) = s.mid(foe);
        fx.streaks((x, y, h), run.ang, 110.0, 34.0, WHITE, 0.8);
    }
    for hit in p.blows.iter().filter(|h| h.who != foe) {
        let age = (b - hit.b) * s.beat;
        fx.blow(
            up(s.foot(hit.who), 24.0),
            None,
            GOLD,
            0.8,
            age,
            u64::from(p.sn) + hit.who as u64,
        );
    }
    // CRASH (unless something else has got hold of it on its way)
    if !crashed {
        return;
    }
    let hard = 0.8 + 0.7 * seg(-run.starts, 0.0, 0.85);
    let age = b * s.beat;
    let at = (post.0, post.1 + 26.0, 62.0);
    fx.blow(at, Some(run.ang), GOLD, 0.9 * hard, age, u64::from(p.sn));
    fx.shock(post, 130.0 * hard, seg(age, 0.0, 0.4), STRIPE);
    splinters(fx, at, Some(run.ang), age, (12.0 * hard) as u64, p.sn);
    splinters(fx, at, Some(back), age, 6, p.sn + 5);
    let foot = s.foot(foe);
    let top = s.top(foe);
    dizzy(
        fx,
        (top.0, foot.1, top.2 + 8.0),
        0.9 * b,
        there(b, 0.45, 1.9, 0.2),
        GOLD,
    );
}

// ---- POINT TAKEN

/// When the plank flies off, and how long half of it is.
const HURLS: f64 = -0.7;
const HALF: f64 = 148.0;

fn thunk(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it swings back, and throws
        let back = eo(seg(b, HURLS - 0.5, HURLS - 0.05)) * (1.0 - eo(seg(b, HURLS - 0.05, HURLS + 0.12)));
        let weighs = there(b, -2.9, HURLS - 0.4, 0.2);
        return Body {
            squash: (1.0 + 0.16 * back + 0.05 * weighs, 1.0 - 0.18 * back - 0.06 * weighs),
            roll: 3.0 * weighs * wave(1.0 * b) - 12.0 * back,
            ..Body::SAME
        };
    }
    if Some(who) != p.foe() || b < 0.0 {
        return Body::SAME;
    }
    let flat = 1.0 - eo(seg(b, 0.02, 0.45));
    Body {
        squash: (1.0 + 0.32 * flat, 1.0 - 0.36 * flat),
        roll: 9.0 * (1.0 - seg(b, 0.0, 0.9)) * wave(3.0 * b),
        ..Body::SAME
    }
}

fn point_taken(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(aim) = p.told("plank") else { return };
    let (Some(&foe), Some(&to)) = (aim.who.first(), aim.sq.get(1)) else {
        return;
    };
    let to = s.at(to);
    if (-3.2..HURLS).contains(&b) {
        // it balances it on its ball like a seesaw, and draws it back
        let (x, y, h) = s.top(p.who);
        let out = spring(seg(b, -3.2, -2.7));
        let way = angle(s.foot(p.who), to);
        let back = eo(seg(b, HURLS - 0.5, HURLS));
        let turn = lerp(
            0.10 * wave(0.5 * b),
            way + dmath::TAU * f64::from(u8::from(way < 0.0)),
            0.0,
        ) - 0.5 * back;
        plank(
            fx,
            (x, y + 4.0, h + 12.0 + 3.0 * wave(b).abs()),
            turn,
            (-HALF * out, HALF * out),
        );
    }
    if (HURLS..0.0).contains(&b) {
        let from = s.top(p.who);
        let top = s.top(foe);
        let fly = Throw::new(
            up((from.0, from.1), from.2 + 8.0),
            (to.0, to.1 + 4.0, top.2 + ON_HEAD),
            70.0,
        )
        .in_view(s, 20.0);
        let u = seg(b, HURLS, 0.0);
        let q = fly.at(u);
        let turn = -0.5 + (dmath::TAU * 1.0 + 0.5) * u;
        plank(fx, q, turn, (-HALF, HALF));
        for i in 0..2 {
            // (the air it cuts)
            let a = turn + dmath::PI * f64::from(i);
            fx.arc3(q, 0.96 * HALF, a - 1.1, a - 0.15, 9.0, WHITE, 0.6);
        }
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    let (x, y, h) = s.top(foe);
    fx.blow((x, y + 20.0, h + 8.0), None, GOLD, 1.15, age, u64::from(p.sn));
    splinters(fx, (x, y + 10.0, h + 8.0), None, age, 8, p.sn);
}

/// How long before the beat the plank starts to sweep round, how long it sticks where it hits somebody, and when it is all the
/// way round.
const SWEEP: (f64, f64, f64) = (0.32, 0.11, 0.38);
/// How long after its last swing it snaps.
const SNAPS: f64 = 0.5;

/// How high over the ball the plank lies when it lies on its head.
const ON_HEAD: f64 = 6.0;

/// How the plank is at beat `b`: which way it points, how far it has jumped off the horns, and how far it is down on the heads
/// (0 to 1). Once round for every swing, over the first friend it hits on the beat; without any it comes down on its own head.
fn sweeps(s: &Scene, it: &Stay, b: f64) -> (f64, f64, f64) {
    let (mut ang, mut lift, mut down) = (0.05 * wave(0.7 * b), 0.0, 0.0);
    for t in it.all("swing") {
        let u = b - t.b;
        if !(-SWEEP.0..SWEEP.2 + 0.3).contains(&u) {
            continue;
        }
        let hits = t.who.get(1).map(|&v| {
            let to = angle(
                t.sq.first().map_or(s.foot(t.who[0]), |&q| s.at(q)),
                s.foot_at(v, s.t - u * s.beat),
            );
            let to = to.rem_euclid(dmath::PI);
            to + if to < 0.5 * dmath::PI { dmath::PI } else { 0.0 }
        });
        let half = hits.unwrap_or(dmath::TAU);
        ang += match u < 0.0 {
            true => half * ei(1.0 + u / SWEEP.0),
            false => lerp(half, dmath::TAU, eo(seg(u, SWEEP.1, SWEEP.2))),
        };
        if hits.is_none() {
            lift += 44.0 * bump(seg(u, -SWEEP.0, -0.04));
        }
        down += ei(seg(u, -0.2, 0.0)) * (1.0 - eo(seg(u, SWEEP.1, SWEEP.2 + 0.3)));
    }
    (ang, lift, down.min(1.0))
}

/// How high the plank rests on the horns of `on`: over its head, but lower where it would hide whoever stands behind it, and
/// in the last row, where the name is.
fn rests(s: &Scene, on: usize) -> f64 {
    let (x, y, h) = s.top(on);
    let there = (x, y - 80.0);
    let hides = s
        .nearest(there, 122.0, |v| v == on)
        .map_or(0.0, |v| seg(dist(s.foot(v), there), 122.0, 104.0));
    let last = 1.0 - seg(headroom(s, (x, y, h)), 90.0, 160.0);
    h + lerp(66.0, 20.0, hides.max(last))
}

/// Two long horns on the ball of `f`, `k` (0 to 1) of them out, and right through the plank: it rests `high` over the boards, is
/// `now` high, and points toward `ang`. The horns turn with it.
fn through_the_plank(fx: &mut Fx, s: &Scene, f: usize, k: f64, (high, now): (f64, f64), ang: f64) {
    /// How much of a height or of a way to the front one sees.
    const SEEN: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let Some(((x, y, h), r)) = s.ball(f) else { return };
    if k <= 0.04 {
        return;
    }
    let (c, sn) = (dmath::cos(ang), dmath::sin(ang));
    // one horn, out from the middle and up from there, on the screen
    let (root, tip) = ((0.50 * r, 0.50 * r), SEEN * (high - h) + 40.0);
    let line = [
        (0.50 * r, 0.50 * r),
        (0.88 * r, 0.66 * r),
        (1.18 * r, lerp(0.66 * r, tip, 0.30)),
        (1.28 * r, lerp(0.66 * r, tip, 0.64)),
        (1.12 * r, tip),
    ]
    .map(|p| along(root, p, k));
    let (thick, thin) = (0.29 * r, 0.05 * r);
    // where the plank is on it
    let cut = SEEN * (now - h);
    let goes = line.windows(2).position(|w| (w[0].1..=w[1].1).contains(&cut)).map(|i| {
        let u = (cut - line[i].1) / (line[i + 1].1 - line[i].1).max(1e-6);
        (i, u, lerp(line[i].0, line[i + 1].0, u))
    });
    for side in [-1.0, 1.0] {
        // (the one at the back is behind the ball)
        let off = side * 1.1 * r * sn;
        let page = |(a, b): (f64, f64)| (side * a * c, b - SEEN * (side * a * sn - off));
        let mut t = Tool::new(Place::facing((x, y + 8.0 + off, h), 0.0));
        if let Some((i, u, far)) = goes {
            let under: Vec<_> = line[..=i].iter().chain([&(far, cut)]).map(|&p| page(p)).collect();
            t.taper(&under, thick, lerp(thick, thin, (i as f64 + u) / 4.0), BONE);
        } else {
            t.taper(&line.map(page), thick, thin, BONE);
            t.taper(&[page(line[3]), page(line[4])], 0.11 * r, thin, TIP).flat();
        }
        fx.tool(t);
    }
    // and what comes out of it
    let Some((i, u, far)) = goes else { return };
    let at = (x, y + 4.0, now);
    holes(fx, behind(at, -2.0), ang, far, seg(line[4].1 - cut, 0.0, 14.0));
    let mut t = Tool::new(Place::facing(behind(at, -4.0), 0.0));
    let r0 = lerp(thick, thin, (i as f64 + u) / 4.0);
    for side in [-1.0, 1.0] {
        let page = |(a, b): (f64, f64)| (side * a * c, b - cut - SEEN * side * a * sn);
        let out: Vec<_> = [page((far, cut + 1.0))]
            .into_iter()
            .chain(line[i + 1..].iter().map(|&p| page(p)))
            .collect();
        t.taper(&out, r0, thin, BONE);
        let from = if i < 3 { page(line[3]) } else { out[0] };
        t.taper(&[from, page(line[4])], (0.11 * r).min(r0), thin, TIP).flat();
    }
    fx.tool(t);
}

fn bonked(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    it.all("swing").fold(Body::SAME, |all, t| {
        let u = b - t.b;
        let Some(place) = t.who.iter().position(|&v| v == who) else {
            return all;
        };
        if !(0.0..1.0).contains(&u) || place == 0 && t.who.len() > 1 {
            return all;
        }
        let flat = 1.0 - eo(seg(u, 0.02, 0.4));
        if place == 0 {
            // its own head
            return all.and(Body {
                squash: (1.0 + 0.34 * flat, 1.0 - 0.42 * flat),
                roll: 10.0 * (1.0 - seg(u, 0.0, 0.8)) * wave(3.0 * u),
                ..Body::SAME
            });
        }
        let from = t.sq.first().map_or(s.foot(t.who[0]), |&q| s.at(q));
        let (x, y) = polar((0.0, 0.0), angle(from, s.foot(who)), 30.0 * hop(u, 0.0, 0.6));
        all.and(Body {
            by: (x, y, 26.0 * hop(u, 0.0, 0.42)),
            roll: 26.0 * (1.0 - seg(u, 0.0, 0.9)) * wave(1.6 * u) * if x < 0.0 { -1.0 } else { 1.0 },
            squash: (1.0 - 0.14 * flat, 1.0 + 0.10 * flat),
            ..Body::SAME
        })
    })
}

/// The plank on somebody's horns: it sweeps round with every step, and snaps in the end.
fn on_its_horns(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    if !s.there(on) || it.goes < 0.05 {
        return;
    }
    let (x, y, h) = s.top(on);
    let out = b - it.goes - SNAPS;
    // it lands on its head, and its horns push it up
    let grown = spring(seg(b, 0.04, 0.36)) * (1.0 - ei(seg(out, 0.45, 0.75)));
    let (ang, lift, down) = sweeps(s, it, b);
    let ang = ang + 0.10 * (1.0 - seg(b, 0.0, 0.9)) * wave(4.0 * b);
    let high = rests(s, on);
    let on_horns = lerp(h + ON_HEAD, high, if out < 0.0 { grown } else { 1.0 });
    let now = lerp(on_horns, h + ON_HEAD, down) + lift;
    if out < 0.0 {
        plank(fx, (x, y + 4.0, now), ang, (-HALF, HALF));
        through_the_plank(fx, s, on, grown, (high, now), ang);
    } else if out < 1.4 {
        // it snaps: one half falls to each side
        let gone = ei(seg(out, 1.0, 1.4));
        let foot = s.foot(on);
        for side in [-1.0, 1.0] {
            let u = seg(out, 0.0, 0.5);
            let far = 34.0 * eo(u);
            let fall = lerp(now + 30.0 * bump(u), 14.0, ei(u));
            let at = (foot.0 + side * far, foot.1 + 4.0 + 26.0 * u, fall);
            let long = (HALF - 6.0) * (1.0 - gone);
            let turn = 0.55 * side * eo(u);
            plank(fx, at, turn, if side < 0.0 { (-long, -6.0) } else { (6.0, long) });
        }
        splinters(fx, (x, y + 10.0, now + 8.0), None, out * s.beat, 14, it.id);
        fx.star((x, y + 24.0, now + 10.0), 44.0, GOLD, out * s.beat, u64::from(it.id));
        horns(fx, s, on, grown, 0.0);
    }
    snorts(fx, s, on, 0.7 * there(b, 0.6, it.goes, 0.3), 0.7 * b, it.id);
    for t in it.all("swing") {
        let u = b - t.b;
        let Some(&q) = t.sq.first() else { continue };
        if (-SWEEP.0..SWEEP.2 + 0.1).contains(&u) {
            for i in 0..2 {
                let a = ang + dmath::PI * f64::from(i);
                let fades = 1.0 - seg(u, SWEEP.1, SWEEP.2 + 0.1);
                fx.arc3((x, y, now), 0.96 * HALF, a - 1.3, a - 0.12, 11.0, WHITE, 0.75 * fades);
            }
        }
        let age = u * s.beat;
        if t.who.len() < 2 {
            fx.blow((x, y + 26.0, h + 6.0), None, GOLD, 0.95, age, u64::from(it.id) + 3);
            dizzy(fx, (x, y, h + 14.0), 0.9 * b, there(u, 0.2, 1.1, 0.2), GOLD);
        }
        for &v in t.who.iter().skip(1) {
            let (at, way) = s.side(v, s.at(q));
            fx.blow(
                (at.0, at.1 + 16.0, at.2 + 12.0),
                Some(way),
                GOLD,
                0.95,
                age,
                u64::from(it.id) + v as u64,
            );
        }
    }
}

// ---- DON'T MOVE

/// Its black hide, its light side, its muzzle and its hooves.
const HIDE: V3 = [66.0, 58.0, 78.0];
const FAR_LEG: V3 = [46.0, 40.0, 56.0];
const SHINE: V3 = [104.0, 94.0, 122.0];
const MUZZLE: V3 = [132.0, 112.0, 126.0];
const HOOF: V3 = [196.0, 184.0, 176.0];

/// How a bull holds itself.
#[derive(Clone, Copy)]
struct Pose {
    /// 1 looks to the right, -1 to the left.
    face: f64,
    /// How far its legs have run, in strides, and how much they run, 0 to 1.
    strides: f64,
    runs: f64,
    /// How low its head is, and how red its eyes are, 0 to 1.
    low: f64,
    red: f64,
    /// How far back the front hoof scrapes, 0 to 1.
    scrapes: f64,
    /// Its width and height against the usual.
    squash: (f64, f64),
    roll: f64,
}

/// A big black bull with a gold ring in its nose, its hooves over floor point `foot`, `z` high.
fn bull(fx: &mut Fx, foot: (f64, f64), z: f64, b: f64, pose: Pose) {
    let k = 0.80;
    let p = |x: f64, y: f64| (k * pose.face * x * pose.squash.0, k * (y - 14.0) * pose.squash.1);
    let mut t = Tool::new(Place::facing((foot.0, foot.1 + 6.0, z + 8.0), pose.roll * pose.face));
    let leg = |i: f64| pose.runs * 26.0 * wave(pose.strides + i);
    let lifts = |i: f64| pose.runs * 12.0 * wave(pose.strides + i + 0.25).max(0.0);
    for (x, i) in [(-40.0, 0.55), (42.0, 0.1)] {
        let (s, up_now) = (leg(i), lifts(i));
        t.taper(&[p(x, 44.0), p(x + s, 8.0 + up_now)], 10.0 * k, 7.0 * k, FAR_LEG);
    }
    // its tail
    let sways = wave(0.5 * b) + 2.0 * pose.runs * wave(1.5 * b);
    t.taper(
        &[
            p(-70.0, 84.0),
            p(-94.0, 88.0 + 5.0 * sways),
            p(-102.0 - 6.0 * sways, 58.0),
        ],
        5.0 * k,
        3.4 * k,
        HIDE,
    );
    t.oval(p(-104.0 - 7.0 * sways, 50.0), 8.0 * k, 11.0 * k, FAR_LEG);
    // the far horn, behind its head
    let down = 24.0 * pose.low;
    t.taper(
        &[
            p(66.0, 98.0 - down),
            p(84.0, 116.0 - down),
            p(108.0, 124.0 - 1.3 * down),
        ],
        8.0 * k,
        2.2 * k,
        BONE,
    );
    // one mass of a body: rump, belly, and the great hump of its shoulders
    t.taper(
        &[p(-46.0, 66.0), p(-6.0, 66.0), p(28.0, 76.0)],
        33.0 * k,
        44.0 * k,
        HIDE,
    )
    .flat()
    .taper(&[p(28.0, 82.0), p(66.0, 78.0 - down)], 34.0 * k, 25.0 * k, HIDE)
    .flat();
    t.taper(
        &[p(-58.0, 86.0), p(-20.0, 90.0), p(18.0, 108.0), p(36.0, 107.0)],
        4.0 * k,
        6.0 * k,
        SHINE,
    )
    .flat();
    for (x, i) in [(-54.0, 0.0), (28.0, 0.6)] {
        let paws = if x > 0.0 { pose.scrapes } else { 0.0 };
        let (s, up_now) = (leg(i) - 30.0 * paws, lifts(i) + 7.0 * paws);
        t.taper(
            &[p(x, 46.0), p(x + 0.4 * s, 26.0 + 0.5 * up_now), p(x + s, 9.0 + up_now)],
            13.0 * k,
            8.0 * k,
            HIDE,
        );
        t.rod(
            p(x + s - 3.0, 5.0 + up_now),
            p(x + s + 6.0, 5.0 + up_now),
            6.5 * k,
            HOOF,
        );
    }
    // its head: muzzle, ring, ear, horn and eye
    t.oval(p(80.0, 74.0 - down), 25.0 * k, 23.0 * k, HIDE);
    t.oval(p(101.0, 60.0 - 1.15 * down), 17.0 * k, 14.0 * k, MUZZLE);
    t.dot(p(106.0, 65.0 - 1.15 * down), 3.4 * k, FAR_LEG).flat();
    t.oval(p(106.0, 45.0 - 1.15 * down), 10.0 * k, 10.5 * k, GOLD);
    t.oval(p(106.0, 46.5 - 1.15 * down), 5.0 * k, 5.4 * k, FAR_LEG).flat();
    t.taper(&[p(62.0, 92.0 - down), p(44.0, 97.0 - down)], 8.0 * k, 3.0 * k, HIDE);
    t.taper(
        &[
            p(74.0, 94.0 - down),
            p(96.0, 108.0 - 1.1 * down),
            p(124.0, 112.0 - 1.5 * down),
        ],
        10.0 * k,
        2.4 * k,
        BONE,
    );
    let eye = mix(WHITE, [255.0, 44.0, 30.0], pose.red);
    t.oval(p(84.0, 82.0 - down), 9.5 * k, 8.5 * k, eye).hot();
    t.dot(p(87.0, 81.0 - down), 3.8 * k, [24.0, 14.0, 24.0]).flat();
    t.rod(p(73.0, 94.0 - down), p(94.0, 87.0 - down), 3.2 * k, FAR_LEG)
        .flat();
    fx.tool(t);
    if pose.red > 0.0 {
        let at = p(84.0, 82.0 - down);
        fx.glow(
            up((foot.0 + at.0, foot.1 + 10.0), z + 8.0 + 1.41 * at.1),
            17.0,
            [255.0, 60.0, 40.0],
            0.7 * pose.red,
        );
    }
    // the black it stands in
    let flat = 1.0 - seg(z, 0.0, 420.0);
    fx.floor().ellipse(
        foot,
        74.0 * k * (0.5 + 0.5 * flat) * 1.2,
        34.0 * (0.5 + 0.5 * flat),
        [18.0, 10.0, 30.0],
        0.6 * flat,
    );
}

/// Everybody beside it hops as it lands, and the others a little.
fn the_squares_jump(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(q) = p.told("lands").and_then(|t| t.sq.first()) else {
        return Body::SAME;
    };
    let (at, foot) = (s.at(*q), s.foot(who));
    let far = dist(at, foot);
    let hit = p.blows.iter().any(|h| h.who == who);
    if who == p.who && b < -0.2 {
        // it whistles for it
        let k = hop(b, -3.3, -2.8) + hop(b, -2.2, -1.8) + hop(b, -1.2, -0.8);
        return Body {
            squash: (1.0 - 0.08 * k, 1.0 + 0.12 * k),
            ..Body::SAME
        };
    }
    let late = 0.0009 * far;
    let high = if hit {
        74.0
    } else {
        40.0 * (1.0 - seg(far, 100.0, 560.0))
    };
    let (x, y) = polar(
        (0.0, 0.0),
        angle(at, foot),
        if hit { 24.0 * hop(b, 0.0, 0.8) } else { 0.0 },
    );
    Body {
        by: (x, y, high * hop(b, late, late + 0.55)),
        roll: if hit {
            20.0 * wave(1.5 * b) * (1.0 - seg(b, 0.0, 1.1))
        } else {
            0.0
        },
        ..Body::SAME
    }
}

/// Before it lands: its shadow grows, horns and all, and the floor shakes on every beat.
fn comes_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&q) = p.told("lands").and_then(|t| t.sq.first()) else {
        return;
    };
    let foot = s.at(q);
    if b < 0.0 {
        let k = 0.30 + 0.24 * ((b + 3.0).floor() + eo((b + 3.0).rem_euclid(1.0) * 2.5)).clamp(0.0, 3.0);
        let k = k * seg(b, -3.2, -2.95);
        let ink = [16.0, 8.0, 28.0];
        let mut pen = fx.floor();
        pen.ellipse(foot, 92.0 * k, 62.0 * k, ink, 0.86);
        for side in [-1.0, 1.0] {
            let horn = [
                (50.0, -30.0),
                (96.0, -58.0),
                (92.0, -100.0),
                (74.0, -66.0),
                (28.0, -50.0),
            ];
            let horn: Vec<(f64, f64)> = horn
                .iter()
                .map(|&(x, y)| (foot.0 + side * x * k, foot.1 + y * k))
                .collect();
            pen.poly(&horn, ink, 0.86);
        }
        for beat in [-3.0, -2.0, -1.0] {
            if let Some(u) = after(b, beat, 0.6) {
                // (outside of the shadow, whose horns are the point)
                fx.shock(foot, 100.0 + 26.0 * (beat + 3.0), 0.45 + 0.55 * u, SMOKE);
                fx.dust(foot, 92.0 + 24.0 * (beat + 3.0), u, u64::from(p.sn));
            }
        }
        let falls = seg(b, -0.36, 0.0);
        if falls > 0.0 {
            let high = (headroom(s, up(foot, 0.0)) + 160.0).max(330.0);
            let pose = Pose {
                face: faces(s, foot),
                strides: 0.1,
                runs: 0.8,
                low: 0.0,
                red: 0.0,
                scrapes: 0.0,
                squash: (0.94, 1.10),
                roll: 0.0,
            };
            bull(fx, foot, high * (1.0 - ei(falls)), b, pose);
        }
        return;
    }
    let age = b * s.beat;
    // (behind it, so that it stands in the middle of its burst)
    fx.blow((foot.0, foot.1 - 40.0, 16.0), None, GOLD, 2.3, age, u64::from(p.sn));
    for hit in &p.blows {
        let (at, way) = s.side(hit.who, foot);
        fx.star(
            (at.0, at.1 + 10.0, at.2),
            46.0,
            GOLD,
            (b - hit.b) * s.beat,
            u64::from(p.sn) + way.abs() as u64,
        );
    }
    fx.shock(foot, 230.0, seg(age, 0.0, 0.55), WHITE);
    fx.dust(foot, 125.0, seg(b, 0.0, 1.1), u64::from(p.sn));
    fx.dust(foot, 80.0, seg(b, 0.05, 0.9), u64::from(p.sn) + 1);
    fx.chips(up(foot, 10.0), None, age, 1.0, 16, 420.0, WOOD, u64::from(p.sn));
    fx.scorch(foot, 74.0, 0.9 * (1.0 - seg(b, 2.0, 3.0)), u64::from(p.sn));
}

/// Which way it looks from `foot` when it has nobody in its eye: to the middle of the stage.
fn faces(s: &Scene, foot: (f64, f64)) -> f64 {
    if foot.0 <= s.geo.whole().0 { 1.0 } else { -1.0 }
}

/// How long before the hit its eyes go red.
const RED_EYES: f64 = 1.1;

/// How many beats it takes from `from` to `on`: like a train, but so that everybody sees it go by.
fn train(from: (f64, f64), on: (f64, f64)) -> f64 {
    lerp(0.3, 0.55, seg(dist(from, on), 100.0, 450.0))
}

/// Where the bull is at beat `b`, how high, and how it holds itself. It leaps where `gap` says that there are no boards.
fn where_it_is(s: &Scene, it: &Stay, b: f64, gap: impl Fn((f64, f64)) -> bool) -> Option<((f64, f64), f64, Pose)> {
    let mut at = s.at(*it.came.sq.first()?);
    let mut pose = Pose {
        face: faces(s, at),
        strides: 0.0,
        runs: 0.0,
        low: 0.10 + 0.08 * wave(0.25 * b),
        red: 0.0,
        scrapes: 0.0,
        squash: (1.0 + 0.012 * wave(0.5 * b), 1.0 - 0.02 * wave(0.5 * b)),
        roll: 0.0,
    };
    for t in it.all("charge") {
        let (Some(&from), Some(&to), Some(&on)) = (t.sq.first(), t.sq.get(1), t.sq.get(2)) else {
            continue;
        };
        let (from, to, on) = (s.at(from), s.at(to), s.at(on));
        let u = b - t.b;
        let face = if (on.0 - from.0).abs() > 8.0 {
            (on.0 - from.0).signum()
        } else {
            pose.face
        };
        // (it already looks at that one a while before)
        if u > -2.4 {
            pose.face = face;
        }
        if u < -RED_EYES {
            break;
        }
        // straight into it, and then to its new square
        let far = dist(from, on).max(1.0);
        let into = along(from, on, 1.0 - 62.0_f64.min(0.7 * far) / far);
        pose.red = there(u, -RED_EYES, 0.8, 0.2);
        let train = train(from, on);
        if u < -train {
            let paws = seg(u, -RED_EYES, -RED_EYES + 0.15);
            pose.scrapes = paws * (0.5 + 0.5 * wave(3.1 * u));
            pose.low = 0.9 * paws;
            at = along(from, on, -0.10 * paws * 100.0 / dist(from, on).max(1.0));
            return Some((at, 0.0, pose));
        }
        pose.low = 1.0 - 0.8 * seg(u, 0.1, 0.6);
        if u < 0.0 {
            let v = seg(u, -train, 0.0);
            pose.runs = 1.0;
            pose.strides = 3.4 * v * (dist(from, into) / 260.0).max(0.6);
            pose.squash = (1.10, 0.93);
            let leaps = (1..8).any(|i| gap(along(from, into, f64::from(i) / 8.0)));
            let high = if leaps { 120.0 * bump(v) } else { 0.0 };
            return Some((along(from, into, lerp(v, v * v, 0.5)), high, pose));
        }
        at = along(into, to, eo(seg(u, 0.08, 0.5)));
        if u > 0.45 && (on.0 - to.0).abs() > 8.0 {
            pose.face = (on.0 - to.0).signum();
        }
        let bumps = 1.0 - eo(seg(u, 0.0, 0.3));
        pose.squash = (1.0 - 0.14 * bumps, 1.0 + 0.10 * bumps);
    }
    Some((at, 0.0, pose))
}

fn stands_and_stares(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some((mut at, mut z, mut pose)) = where_it_is(s, it, b, |q| !fx.over_boards(q)) else {
        return;
    };
    let lands = 1.0 - eo(seg(b, 0.0, 0.45));
    pose.squash.0 *= 1.0 + 0.24 * lands;
    pose.squash.1 *= 1.0 - 0.32 * lands;
    // it trots off: a few steps, and one great leap out of the picture, the way it came
    let last = it.all("charge").next_back().map_or(-9.0, |t| t.b);
    let out = b - it.goes.max(last + 0.7);
    if out > 0.0 {
        let trots = seg(out, 0.0, 0.7);
        let leaps = seg(out, 0.75, 1.2);
        if leaps >= 1.0 {
            return;
        }
        pose.face = -faces(s, at);
        at.0 += pose.face * (46.0 * trots + 60.0 * leaps);
        pose.runs = 0.7 * there(out, 0.0, 0.75, 0.1) + 0.9 * f64::from(u8::from(leaps > 0.0));
        pose.strides = 2.2 * trots;
        pose.low = 0.0;
        let squat = hop(out, 0.6, 0.86);
        pose.squash = (1.0 + 0.14 * squat, 1.0 - 0.2 * squat);
        pose.roll = -0.4 * leaps;
        z = 9.0 * wave(2.0 * trots).abs() + (headroom(s, up(at, 0.0)) + 260.0).max(420.0) * ei(leaps);
        if let Some(u) = after(out, 0.8, 0.8) {
            fx.dust((at.0 - pose.face * 40.0, at.1), 62.0, u, u64::from(it.id));
        }
    }
    bull(fx, at, z, b, pose);
    // steam out of its nose
    if z < 1.0 {
        let hot = 0.7 + 0.6 * pose.red;
        for i in 0..4u32 {
            let u = (0.75 * b + 0.5 * f64::from(i / 2) + 0.1 * f64::from(i % 2)).rem_euclid(1.0);
            let nose = (
                at.0 + pose.face * (88.0 + 44.0 * u),
                at.1 + 14.0,
                52.0 - 22.0 * pose.low - 6.0 * u,
            );
            fx.puff(nose, 15.0 * hot * (0.6 + 0.7 * u), WHITE, u, u64::from(it.id + i));
        }
    }
    for (i, t) in it.all("charge").enumerate() {
        let (Some(&foe), Some(&from), Some(&on)) = (t.who.first(), t.sq.first(), t.sq.get(2)) else {
            continue;
        };
        let (from, on) = (s.at(from), s.at(on));
        let train = train(from, on);
        let (u, way, seed) = (b - t.b, angle(from, on), it.id * 7 + i as u32);
        if (-train..0.0).contains(&u) {
            fx.streaks((at.0, at.1, 46.0), way, 190.0, 44.0, WHITE, 0.9);
            fx.lane(from, at, 60.0, RED, 0.7);
        }
        for j in 0..7u32 {
            let v = f64::from(j) / 7.0;
            if let Some(k) = after(u, -train * (1.0 - v), 1.0) {
                fx.dust(along(from, on, v * 0.85), 56.0, k, u64::from(seed + j));
            }
        }
        if let Some(k) = after(u, -RED_EYES + 0.1, 0.6) {
            fx.dust((from.0 - pose.face * 26.0, from.1 + 8.0), 40.0, k, u64::from(seed));
        }
        let age = u * s.beat;
        let hit = along(from, on, 1.0 - 24.0 / dist(from, on).max(30.0));
        fx.blow(
            (hit.0, hit.1 + 26.0, MID + 18.0),
            Some(way),
            GOLD,
            1.5,
            age,
            u64::from(seed),
        );
        fx.shock(on, 150.0, seg(age, 0.0, 0.45), WHITE);
        if s.there(foe) {
            let (x, y, h) = s.top(foe);
            dizzy(fx, (x, y, h + 6.0), 0.9 * u, there(u, 1.0, 2.2, 0.2), GOLD);
        }
    }
}

/// Whoever it hits somersaults, and lands on its bottom.
fn tossed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    it.all("charge")
        .filter(|t| t.who.first() == Some(&who))
        .fold(Body::SAME, |all, t| {
            let u = b - t.b;
            if !(0.0..1.6).contains(&u) {
                return all;
            }
            let (from, on) = (t.sq.first().map(|&q| s.at(q)), t.sq.get(2).map(|&q| s.at(q)));
            let way = from.zip(on).map_or(0.0, |(p, q)| angle(p, q));
            let v = seg(u, 0.0, 1.0);
            let land = hop(u, 0.95, 1.35);
            let side = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
            let (x, y) = polar((0.0, 0.0), way, 34.0 * bump(v));
            all.and(Body {
                by: (x, y, 168.0 * bump(v)),
                roll: 720.0 * side * v * f64::from(u8::from(v < 1.0)),
                squash: (1.0 + 0.26 * land, 1.0 - 0.3 * land),
                ..Body::SAME
            })
        })
}

// ---- THE ROSE

const PETAL: V3 = [226.0, 32.0, 58.0];
const BLUSH: V3 = [255.0, 104.0, 122.0];
const DEEP: V3 = [150.0, 12.0, 42.0];
const LEAF: V3 = [70.0, 170.0, 84.0];

/// When the rose lands on somebody's back, when they all grow horns, and when that one starts to go round.
const PLOP: f64 = -3.0;
const ANGRY: f64 = -2.8;
const ROUND: f64 = -2.1;
/// When they have calmed down.
const CALM: f64 = 1.5;

/// A big red rose, the middle of its bloom at `at`, its stem hanging down, turned by `roll`.
fn rose(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.taper(&[(0.0, -16.0), (5.0, -46.0), (-3.0, -80.0)], 4.6, 3.8, LEAF)
        .slab(&[(3.0, -46.0), (16.0, -32.0), (38.0, -34.0), (24.0, -50.0)], LEAF)
        .slab(&[(1.0, -58.0), (-14.0, -46.0), (-32.0, -50.0), (-18.0, -64.0)], LEAF);
    for i in 0..6u32 {
        let (x, y) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 6.0 + 0.3, 17.0);
        t.dot((x, y), 17.5, PETAL).flat();
    }
    for i in 0..4u32 {
        let (x, y) = polar((0.0, 1.0), f64::from(i) * dmath::TAU / 4.0 + 0.9, 9.5);
        t.dot((x, y), 12.0, if i % 2 == 0 { BLUSH } else { PETAL });
    }
    t.dot((0.0, 1.0), 9.5, DEEP);
    t.taper(&[(-5.0, 1.0), (0.0, 6.0), (5.0, 1.0), (1.0, -3.0)], 2.4, 1.6, BLUSH)
        .flat();
    fx.tool(t);
}

/// `n` petals out of `at`, `u` (0 to 1) of the way: up and out, and then they rain down.
fn petals(fx: &mut Fx, at: P3, n: u32, u: f64, seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 8 * u64::from(i) + k);
        let far = 190.0 * (0.25 + 0.75 * d(1)) * eo(u);
        let q = polar((at.0, at.1), dmath::TAU * d(0), far);
        let high = at.2 + 130.0 * (0.4 + 0.8 * d(2)) * eo((3.0 * u).min(1.0));
        let h = lerp(high, 5.0, seg(u, 0.18 + 0.1 * d(3), 0.72 + 0.2 * d(4)));
        let sway = 16.0 * wave(1.6 * u + d(5));
        let size = 9.5 * (0.8 + 0.5 * d(6)) * (1.0 - ei(seg(u, 0.86, 1.0)));
        if size < 2.0 {
            continue;
        }
        let mut t = Tool::new(Place::facing((q.0 + sway, q.1, h), 2.0 * wave(1.1 * u + d(7))));
        t.oval(
            (0.0, 0.0),
            1.35 * size,
            0.85 * size,
            if i % 3 == 0 { BLUSH } else { PETAL },
        );
        fx.tool(t);
    }
}

/// How often it has gone round its own back at beat `b`: faster and faster.
fn rounds(b: f64) -> f64 {
    let u = (b - ROUND).clamp(0.0, -ROUND);
    0.55 * u + 0.62 * u * u
}

fn sees_red(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let throws = hop(b, -4.0, -3.4);
        // and at the end it takes a bow
        let bows = there(b, 0.35, 1.7, 0.3);
        return Body {
            squash: (1.0 + 0.12 * throws, 1.0 - 0.14 * throws - 0.10 * bows),
            roll: 24.0 * bows,
            ..Body::SAME
        };
    }
    let Some(t) = p.told("rose") else { return Body::SAME };
    let red = there(b, ANGRY, CALM, 0.4);
    let tint = [1.0 + 0.25 * red, 1.0 - 0.34 * red, 1.0 - 0.34 * red];
    if t.who.first() == Some(&who) {
        if b < 0.0 {
            let plop = hop(b, PLOP - 0.02, PLOP + 0.35);
            let k = seg(b, ROUND, ROUND + 0.4);
            let a = dmath::TAU * rounds(b);
            return Body {
                by: (
                    26.0 * k * dmath::cos(a),
                    20.0 * k * dmath::sin(a),
                    7.0 * k * wave(2.0 * rounds(b)).abs(),
                ),
                turn: 360.0 * rounds(b),
                roll: 13.0 * k * -dmath::sin(a),
                squash: (1.0 + 0.16 * plop, 1.0 - 0.2 * plop),
                tint,
                ..Body::SAME
            };
        }
        // it drops: flat on its back
        let falls = ei(seg(b, 0.0, 0.3));
        let up_again = eo(seg(b, CALM, CALM + 0.6));
        let lies = falls * (1.0 - up_again);
        let bounce = 60.0 * hop(b, 0.0, 0.42) + 12.0 * hop(b, 0.42, 0.7);
        return Body {
            by: (0.0, 0.0, bounce),
            roll: 450.0 * eo(seg(b, 0.0, 0.42)) * f64::from(u8::from(b < 0.42))
                + 90.0 * lies * f64::from(u8::from(b >= 0.42)),
            squash: (1.0 + 0.16 * lies, 1.0 - 0.24 * lies),
            tint,
            ..Body::SAME
        };
    }
    if !t.who.contains(&who) {
        return Body::SAME;
    }
    let to = t.sq.get(1).map_or(s.foot(who), |&q| s.at(q));
    let foot = s.foot(who);
    let (way, hit) = (
        angle(foot, to),
        p.blows.iter().find(|h| h.who == who).map_or(0.0, |h| h.b),
    );
    let (x, y) = (dmath::cos(way), dmath::sin(way));
    if b < hit {
        // it paws, and gallops when it runs
        let paws = there(b, ANGRY, hit, 0.3);
        let runs = seg(dist(foot, s.foot_at(who, s.t - 0.05)), 3.0, 9.0);
        return Body {
            by: (
                -x * 6.0 * paws * wave(2.0 * b).abs(),
                0.0,
                16.0 * runs * wave(2.3 * b).abs(),
            ),
            roll: paws * lerp(4.0 * wave(2.0 * b), 14.0 * x, runs),
            tint,
            ..Body::SAME
        };
    }
    // bang, and it bounces off
    let u = b - hit;
    let flat = 1.0 - eo(seg(u, 0.02, 0.35));
    let into = 24.0 * (1.0 - eo(seg(u, 0.0, 0.25))) - 14.0 * hop(u, 0.1, 0.7);
    Body {
        by: (x * into, y * into, 42.0 * hop(u, 0.05, 0.6)),
        roll: -16.0 * x * there(u, 0.05, 1.1, 0.2) + 6.0 * (1.0 - seg(u, 0.0, 1.0)) * wave(2.0 * u),
        squash: (1.0 - 0.2 * flat, 1.0 + 0.12 * flat),
        tint,
        ..Body::SAME
    }
}

fn the_rose(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("rose") else { return };
    let (Some(&foe), Some(&to)) = (t.who.first(), t.sq.get(1)) else {
        return;
    };
    let to = s.at(to);
    // over it flies, turning
    const FLIES: f64 = -3.8;
    if (FLIES..PLOP).contains(&b) {
        let from = s.mid_at(p.who, p.one + FLIES * s.beat);
        let fly = Throw::new(
            up((from.0, from.1), 2.0 * MID),
            up((to.0, to.1 + 8.0), 1.9 * MID),
            130.0,
        )
        .in_view(s, 40.0);
        let u = seg(b, FLIES, PLOP);
        fx.trail(&fly.trail(u, 0.35), 12.0, BLUSH, 0.6);
        rose(fx, fly.at(u), 1.5 * dmath::TAU * u, 0.6 + 0.4 * u);
    }
    if b < PLOP {
        return;
    }
    let (x, y, h) = s.mid(foe);
    let r = s.ball(foe).map_or(MID, |q| q.1);
    let since = (b - PLOP) * s.beat;
    fx.star(up((to.0, to.1 + 20.0), 1.9 * MID), 48.0, BLUSH, since, u64::from(p.sn));
    if b < 0.0 {
        // on its back it always is just behind it
        let k = seg(b, ROUND, ROUND + 0.4);
        let a = dmath::TAU * rounds(b) - 0.5 * dmath::PI;
        let back = (
            x + 0.95 * r * k * dmath::cos(a),
            y + 2.0 + 0.85 * r * k * dmath::sin(a),
            h + r * lerp(0.95, 0.55, k),
        );
        let lean = 0.35 * wave(0.5 * b) * (1.0 - k) + 0.8 * k * dmath::cos(a);
        rose(fx, back, lean, 1.0);
        // round and round: a red whirl
        let fast = seg(b, -1.5, -0.2);
        for i in 0..3u32 {
            let a = a + dmath::TAU * f64::from(i) / 3.0;
            let far = 74.0 + 13.0 * f64::from(i);
            fx.arc3(
                (to.0, to.1, 22.0 + 24.0 * f64::from(i)),
                far,
                a - 1.9,
                a - 0.2,
                9.0 + 12.0 * fast,
                PETAL,
                0.9 * seg(b, ROUND, -1.2),
            );
        }
        fx.pool(to, 110.0, PETAL, 0.9 * seg(b, ROUND, -0.5));
        for i in 0..8u32 {
            if let Some(u) = after(b, ROUND + 0.25 * f64::from(i), 0.7) {
                fx.dust(to, 62.0 + 22.0 * fast, u, u64::from(p.sn + i));
            }
        }
    }
    // the whole side sees red
    let grown = spring(seg(b, ANGRY, ANGRY + 0.4)) * (1.0 - ei(seg(b, CALM, CALM + 0.35)));
    for (i, &v) in t.who.iter().enumerate() {
        if !s.there(v) {
            continue;
        }
        let hit = p.blows.iter().find(|h| h.who == v).map_or(0.0, |h| h.b);
        let was = s.foot_at(v, s.t - 0.06);
        let foot = s.foot(v);
        let runs = if v == foe {
            0.0
        } else {
            ((foot.0 - was.0) / 22.0).clamp(-0.5, 0.5)
        };
        // (flat on its back they lie down with it)
        let lies = if v == foe && b > 0.42 {
            0.5 * dmath::PI * (1.0 - eo(seg(b, CALM, CALM + 0.5)))
        } else {
            0.0
        };
        horns(fx, s, v, grown, runs + lies);
        snorts(fx, s, v, there(b, ANGRY + 0.2, hit, 0.3), b, p.sn + 7 * i as u32);
        if v != foe {
            for j in 0..14u32 {
                let then = -2.6 + 0.2 * f64::from(j);
                let (p0, p1) = (
                    s.foot_at(v, s.t - (b - then) * s.beat),
                    s.foot_at(v, s.t - (b - then - 0.1) * s.beat),
                );
                if let Some(u) = after(b, then, 0.9).filter(|_| dist(p0, p1) > 4.0) {
                    fx.dust(p0, 40.0, u, u64::from(p.sn + 20 * i as u32 + j));
                }
            }
            let (at, way) = s.side(v, to);
            fx.blow(
                (at.0, at.1 + 18.0, at.2 + 10.0),
                Some(way),
                GOLD,
                1.0,
                (b - hit) * s.beat,
                u64::from(p.sn) + v as u64,
            );
        }
    }
    if b < 0.0 {
        return;
    }
    // down it goes, and petals rain on it
    let age = b * s.beat;
    fx.blow((to.0, to.1 + 30.0, MID + 20.0), None, PETAL, 1.7, age, u64::from(p.sn));
    fx.shock(to, 170.0, seg(age, 0.0, 0.45), BLUSH);
    fx.flash(up(to, 80.0), PETAL, 2.0, 230.0, age);
    fx.dust(to, 86.0, seg(b, 0.35, 1.2), u64::from(p.sn));
    petals(fx, up(to, 60.0), 22, seg(b, 0.0, 2.3), p.sn);
    let (x, y, h) = s.top(foe);
    dizzy(fx, (x, y, h + 6.0), 0.9 * b, there(b, 0.6, CALM + 0.3, 0.2), GOLD);
}
