//! Bass Oboe, old Father Time: two hands of a clock that close, a long white beard to step on, three birthdays in a row, and an hourglass
//! whose last grain weighs a ton.

use super::prelude::*;

mod things;

use bf_picture::dive::air::Panes;
use things::{
    CREAM, Hourglass, LIGHT_GOLD, OLD_GOLD, beard, blots, cake, cherry, chin, dial, grain, hand, length, party_hat,
    smeared,
};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => closing_time(fx, s, p, b),
        Slot::Lv2 => step_on_it(fx, s, p, b),
        Slot::Lv3 => happy_returns(fx, s, p, b),
        Slot::Low => the_last_grain(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "beard" => trails(fx, s, it, b),
        "hat" => birthdays(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return old_father_time(p, b);
    }
    match p.slot {
        Slot::Ability => swept_up(s, p, b, who),
        Slot::Lv2 => pulled_by_the_beard(s, p, b, who),
        Slot::Lv3 => blows_it_out(s, p, b, who),
        Slot::Low => in_the_glass(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    match it.came.name.as_str() {
        "beard" => yanked(s, it, b),
        "hat" => surprised(s, it, b),
        _ => Body::SAME,
    }
}

/// What it does itself: ticks, hops onto a beard, is glad about a birthday, turns with the glass.
fn old_father_time(p: &Played, b: f64) -> Body {
    match p.slot {
        Slot::Ability => {
            let tick =
                |at: f64, side: f64| side * 13.0 * seg(b, at - 0.06, at + 0.06) * (1.0 - seg(b, at + 0.5, at + 0.8));
            Body {
                roll: tick(-2.0, -1.0) + tick(-1.0, 1.0),
                squash: (1.0 + 0.16 * hop(b, -0.03, 0.4), 1.0 - 0.2 * hop(b, -0.03, 0.4)),
                ..Body::SAME
            }
        }
        Slot::Lv2 => {
            let on = hop(b, -0.98, -0.52);
            let lifts = hop(b, -0.34, 0.0);
            let stamps = 0.8 * hop(b, -0.54, -0.3) + hop(b, -0.04, 0.5);
            Body {
                by: (0.0, 0.0, 84.0 * on + 26.0 * lifts),
                squash: (1.0 + 0.24 * stamps, 1.0 - 0.28 * stamps),
                roll: 8.0 * on,
                ..Body::SAME
            }
        }
        Slot::Lv3 => Body {
            // (glad twice)
            by: (0.0, 0.0, 26.0 * hop(b, 0.5, 0.95) + 20.0 * hop(b, 0.95, 1.35)),
            ..Body::SAME
        },
        Slot::Low => Body {
            roll: 360.0 * eo(seg(b, -3.4, -2.7)),
            by: (0.0, 0.0, 24.0 * hop(b, -3.4, -2.9)),
            ..Body::SAME
        },
    }
}

// ---- Closing time

/// How far its two hands have closed at beat `b`: 0 at quarter to three, PI / 2 at twelve.
fn closed(b: f64) -> f64 {
    let deg = 31.0 * spring(seg(b, -2.0, -1.62)) + 25.0 * spring(seg(b, -1.0, -0.62)) + 6.0 * eo(seg(b, -0.55, -0.4));
    (deg + 17.0 * ei(seg(b, -0.16, 0.0)) - 5.0 * hop(b, 0.0, 0.35)).to_radians()
}

/// When the first one pops out, and how much later every next one.
const POPS: (f64, f64) = (0.5, 0.32);

/// The half thickness of a hand.
const BEAM: f64 = 14.0;

/// Where on the dial the `i`-th of `n` is that the hands sweep up, standing at `from` before: its floor point, and how wide it is pressed.
fn between_the_hands(mid: (f64, f64), from: (f64, f64), i: usize, n: usize, b: f64) -> ((f64, f64), f64) {
    let (dx, dy) = (from.0 - mid.0, mid.1 - from.1);
    let side = if dx.abs() < 20.0 { 0.0 } else { dx.signum() };
    let (r0, a0) = (dist(mid, from), dmath::atan2(dy.max(0.0), dx.abs()));
    let far = if n == 1 {
        r0.clamp(104.0, 178.0)
    } else {
        94.0 + 126.0 * i as f64 / (n - 1) as f64
    };
    let r = lerp(r0, far, eo(seg(b, -1.9, -0.7)));
    let hands = closed(b);
    // (it lies on the hand that comes for it)
    let lead = dmath::asin(((MID + BEAM) / r).min(0.95));
    let pushed = lerp(a0, (hands + lead).max(a0), eo(seg(b, -2.6, -2.2)));
    let a = pushed.min(dmath::PI / 2.0);
    let gap = r * dmath::cos(hands) - BEAM;
    let tight = seg(a, 1.15, 1.5);
    let wide = lerp(1.0, (gap / MID).clamp(0.32, 1.0), tight);
    ((mid.0 + side * r * dmath::cos(a), mid.1 - r * dmath::sin(a)), wide)
}

fn closing_time(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (mid, age) = (s.at(p.at), b * s.beat);
    let fade = 1.0 - ei(seg(b, 1.5, 2.1));
    let tick = |at: f64| if b < at { 0.0 } else { 1.0 - seg(b, at, at + 0.5) };
    let lit = 0.5 + 0.5 * tick(-2.0) + 0.5 * tick(-1.0) + 1.4 * tick(0.0);
    dial(fx, mid, seg(b, -3.3, -2.35), lit, fade);
    let long = spring(seg(b, -2.75, -2.25)) * (1.0 - ei(seg(b, 1.3, 1.9)));
    // (they shake with it)
    let shakes = if b > 0.0 {
        0.035 * wave(9.0 * b) * (1.0 - seg(b, 0.0, 0.8))
    } else {
        0.0
    };
    let h = 40.0 - 24.0 * ei(seg(b, 1.3, 1.9));
    let opens = 0.5 * eo(seg(b, 0.42, 1.0));
    for side in [-1.0, 1.0] {
        let a = closed(b) - opens;
        let way = if side > 0.0 { -a } else { a - dmath::PI };
        // (the short one and the long one)
        let (end, wide) = if side > 0.0 { (238.0, 27.0) } else { (196.0, 34.0) };
        hand(fx, mid, way + shakes, end * long, wide, h);
    }
    // the hub they turn on
    let mut hub = Tool::new(Place::level(up((mid.0, mid.1 + 34.0), 5.0), 0.0));
    hub.oval((0.0, 0.0), 26.0 * long, 16.0 * long, OLD_GOLD).metal();
    fx.tool(hub);
    // every tick: a small shock along the rim
    for at in [-2.0, -1.0] {
        if let Some(u) = after(b, at, 0.45) {
            fx.floor()
                .ring(mid, 238.0, 16.0 * (1.0 - u), LIGHT_GOLD, 0.8 * (1.0 - u));
        }
    }
    if b < 0.0 {
        return;
    }
    // DONG
    let twelve = (mid.0, mid.1 - 150.0);
    fx.blow(
        behind(up(twelve, 2.6 * MID), 90.0),
        None,
        LIGHT_GOLD,
        1.5,
        age,
        u64::from(p.sn),
    );
    for i in 0..2 {
        if let Some(u) = after(b, 0.3 * f64::from(i), 1.1) {
            let a = (1.0 - u) * (1.0 - u);
            fx.ring3(
                up(twelve, 2.4 * MID),
                60.0 + 190.0 * eo(u),
                9.0 * (1.0 - u),
                LIGHT_GOLD,
                0.8 * a,
            );
        }
    }
    fx.shock(twelve, 210.0, seg(age, 0.0, 0.5), OLD_GOLD);
    let Some(told) = p.told("clock") else { return };
    for (i, &v) in told.who.iter().enumerate().filter(|(_, v)| s.there(**v)) {
        fx.dust(
            s.foot(v),
            62.0,
            seg(b, pops(i) + 0.42, pops(i) + 1.0),
            u64::from(p.sn) + i as u64,
        );
    }
}

/// When the `i`-th of them pops out.
fn pops(i: usize) -> f64 {
    POPS.0 + POPS.1 * i as f64
}

/// Swept along like a crumb, pressed thin and tall, and out like a pip.
fn swept_up(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("clock") else { return Body::SAME };
    let Some(i) = told.who.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let (Some(&from), pop) = (told.sq.get(i), pops(i)) else {
        return Body::SAME;
    };
    if !(-2.6..pop + 1.2).contains(&b) {
        return Body::SAME;
    }
    let ((x, y), wide) = between_the_hands(s.at(p.at), s.at(from), i, told.who.len(), b.min(0.0));
    let foot = s.foot(who);
    let out = eo(seg(b, pop, pop + 0.42));
    let flies = hop(b, pop, pop + 0.42);
    let hums = if b > 0.0 {
        5.0 * wave(9.0 * b) * (1.0 - seg(b, 0.0, 0.5))
    } else {
        0.0
    };
    let slides = if (-2.0..-0.4).contains(&b) { 26.0 } else { 0.0 };
    let side = if s.at(from).0 < s.at(p.at).0 { 1.0 } else { -1.0 };
    let wide = lerp(wide, 1.0, spring(seg(b, pop, pop + 0.5)));
    Body {
        by: (
            (x + hums - foot.0) * (1.0 - out),
            (y - foot.1) * (1.0 - out),
            96.0 * flies,
        ),
        roll: slides * side * (hop(b, -2.02, -1.5) + hop(b, -1.02, -0.5)) + 360.0 * out,
        squash: (wide, 1.0 + 0.84 * (1.0 - wide)),
        ..Body::SAME
    }
}

// ---- STEP ON IT

/// How wide it is.
const WIDE: f64 = 58.0;

/// When it starts to roll out, and when its end is there.
const ROLLS: (f64, f64) = (-2.6, -1.05);

/// The points it lies on, from beside the ball on point `foot` on: `drop` and `aside` for [`chin`].
fn from_its_chin(foot: (f64, f64), then: &[(f64, f64)]) -> (Vec<(f64, f64)>, (f64, f64)) {
    let next = then
        .iter()
        .copied()
        .find(|&q| dist(q, foot) > 24.0)
        .unwrap_or((foot.0, foot.1 + 60.0));
    let way = angle(foot, next);
    let start = polar(foot, way, 20.0);
    let mut line = vec![start];
    line.extend(then.iter().copied().filter(|&q| dist(q, foot) > 24.0));
    (line, (MID - 4.0 + 0.4 * (start.1 - foot.1), start.0 - foot.0))
}

/// A loud snap along the beard from `p` to `q`, pulled tight.
fn twang(fx: &mut Fx, p: P3, q: P3, since: f64, beat: f64, seed: u64) {
    let Some(u) = after(since, 0.0, 0.5) else { return };
    let line = |i: u32, side: f64| {
        let v = f64::from(i) / 10.0;
        let at = between(p, q, v);
        up(
            (at.0, at.1),
            at.2 + side * 20.0 * bump(v) * (1.0 - u) * wave(8.0 * since),
        )
    };
    for side in [-1.0, 1.0] {
        let pts: Vec<P3> = (0..=10).map(|i| line(i, side)).collect();
        fx.trail(&pts, 5.0 * (1.0 - u), WHITE, 0.8 * (1.0 - u));
    }
    fx.blow(p, None, WHITE, 0.9, since * beat, seed);
}

/// A puff, and it grows and rolls out like a carpet, right up to the one who steps on it.
fn step_on_it(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(told), Some(foe)) = (p.told("grows"), p.foe()) else {
        return;
    };
    let ((x, y, h), r) = s.ball(foe).unwrap_or((s.mid(foe), MID));
    fx.dust(s.foot(foe), 74.0, seg(b, -3.05, -2.2), u64::from(p.sn));
    cloud(
        fx,
        (x, y + 0.7 * r, h - 0.3 * r),
        46.0,
        6,
        SMOKE,
        seg(b, -3.05, -2.3),
        p.sn,
    );
    if !(-3.0..0.0).contains(&b) {
        // FLOP
        fx.dust(s.foot(foe), 84.0, seg(b, 0.5, 1.2), u64::from(p.sn) + 1);
        return;
    }
    let to: Vec<(f64, f64)> = told.sq.iter().skip(1).map(|&q| s.at(q)).collect();
    let (line, (drop, aside)) = from_its_chin(s.foot(foe), &to);
    let u = seg(b, ROLLS.0, ROLLS.1);
    let u = u * u * (3.0 - 2.0 * u);
    let whole = length(&line);
    // (a foot lands on it, and it gets tight)
    let taut = 0.75 * eo(seg(b, -0.5, -0.1)) + 0.25 * hop(b, -0.54, -0.3);
    beard(fx, &line, whole * u, WIDE, taut, b);
    if let Some(v) = after(b, -0.52, 0.5) {
        fx.dust(s.at(p.at), 66.0, v, u64::from(p.sn) + 2);
        fx.shock(s.at(p.at), 84.0, v, WHITE);
    }
    let k = spring(seg(b, -2.95, -2.4));
    chin(fx, (x, y, h), r, 0.0, k, drop, aside, b);
    // the roll that it still is before it
    if u > 0.0 && u < 1.0 {
        let (at, way) = along_path(&line, u);
        let r = 27.0 * (1.0 - 0.45 * u);
        let turn = whole * u / 40.0 * if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
        let mut t = Tool::new(Place::facing(up((at.0, at.1 + 4.0), r), 0.0));
        t.oval((0.0, 0.0), r, r, things::HAIR);
        let curl: Vec<(f64, f64)> = (0..=16)
            .map(|i| {
                let v = f64::from(i) / 16.0;
                polar((0.0, 0.0), turn + 9.5 * v, 0.84 * r * (1.0 - 0.9 * v))
            })
            .collect();
        t.taper(&curl, 3.2, 1.8, things::GREY).flat();
        fx.tool(t);
    }
}

/// The ground goes from under it: it is jerked toward the foot, and lies on its back.
fn flops(way: f64, since: f64, jerk: f64, rests: f64) -> Body {
    let side = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    let falls = ei(seg(since, 0.0, 0.5));
    let gets_up = eo(seg(since, rests, rests + 0.45));
    let bounce = hop(since, 0.5, 0.8);
    let flat = hop(since, 0.46, 0.75);
    let jerked = jerk * eo(seg(since, 0.0, 0.3)) * (1.0 - gets_up);
    Body {
        by: (
            jerked * dmath::cos(way),
            jerked * dmath::sin(way),
            52.0 * hop(since, 0.0, 0.5) + 12.0 * bounce,
        ),
        roll: side * (105.0 * falls + 9.0 * wave(0.9 * since) * seg(since, 0.6, 0.8)) * (1.0 - gets_up),
        squash: (1.0 + 0.24 * flat, 1.0 - 0.28 * flat),
        ..Body::SAME
    }
}

fn pulled_by_the_beard(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if Some(who) != p.foe() || b < -3.0 {
        return Body::SAME;
    }
    let shakes = there(b, -3.0, -2.3, 0.2) * wave(5.0 * b);
    let looks = there(b, -1.6, 0.0, 0.3);
    if b < 0.0 {
        let to = s.at(p.at);
        let side = if to.0 < s.foot(who).0 { -1.0 } else { 1.0 };
        return Body {
            roll: 5.0 * shakes + 8.0 * side * looks + 14.0 * side * eo(seg(b, -0.5, -0.1)),
            ..Body::SAME
        };
    }
    // (from the big beat on see `yanked`)
    Body::SAME
}

/// Everything about a beard at one moment.
struct Trail {
    line: Vec<(f64, f64)>,
    long: f64,
    taut: f64,
}

/// Where it lies at beat `b`, from under the ball on point `foot` on: it trails behind the steps of whoever wears it, its end last.
fn as_it_lies(s: &Scene, it: &Stay, b: f64, foot: (f64, f64)) -> Trail {
    let points = |t: &Told| -> Vec<(f64, f64)> { t.sq.iter().map(|&q| s.at(q)).collect() };
    let mut line = vec![foot];
    let since = |t: &Told| b - t.b;
    // somebody's foot is on it: it is tight from there to the ball
    let yank = it.all("yank").rfind(|t| (0.0..0.5).contains(&since(t)));
    if let Some(y) = yank {
        let rest = it.all("beard").find(|t| t.b > y.b + 0.3);
        line.extend(
            rest.map(points)
                .unwrap_or_else(|| y.sq.first().map(|&q| s.at(q)).into_iter().collect()),
        );
        let long = length(&line);
        return Trail {
            line,
            long,
            taut: 1.0 - ei(seg(since(y), 0.25, 0.5)),
        };
    }
    let cur = it.all("beard").rfind(|t| t.b <= b).unwrap_or(&it.came);
    let next = it.all("beard").find(|t| t.b > b && t.b - b < 0.4);
    if let Some(next) = next {
        let mut all = points(next);
        let whole = length(&all);
        if cur.sq.len() == next.sq.len() {
            all.extend(cur.sq.last().map(|&q| s.at(q)));
        }
        let u = 1.0 - (next.b - b) / 0.4;
        let gone = length(&all) - whole;
        line.extend(all);
        let long = length(&line) - gone * u;
        return Trail { line, long, taut: 0.0 };
    }
    line.extend(points(cur));
    let long = length(&line);
    let pulled = if b < 0.5 { 1.0 - ei(seg(b, 0.25, 0.5)) } else { 0.0 };
    Trail {
        line,
        long,
        taut: pulled,
    }
}

/// The beard trails behind whoever wears it, and whoever steps on it yanks it down.
fn trails(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let off = seg(b, it.goes, it.goes + 1.3);
    if off >= 1.0 {
        return;
    }
    if off > 0.0 {
        // it has come off: it lies there for a moment more, and is dust
        let last = it.all("beard").next_back().unwrap_or(&it.came);
        let line: Vec<(f64, f64)> = last.sq.iter().map(|&q| s.at(q)).collect();
        beard(
            fx,
            &line,
            length(&line) * (1.0 - ei(off)),
            WIDE * (1.0 - 0.5 * off),
            0.0,
            b,
        );
        for (i, &q) in line.iter().enumerate() {
            cloud(fx, up(q, 16.0), 34.0, 3, SMOKE, seg(off, 0.1, 0.9), it.id + i as u32);
        }
        return;
    }
    if !s.there(on) {
        return;
    }
    let ((x, y, h), r) = s.ball(on).unwrap_or((s.mid(on), MID));
    let trail = as_it_lies(s, it, b, (x, y));
    let (line, (drop, aside)) = from_its_chin((x, y), &trail.line[1..]);
    // (as long as it was before the first bit of it went under the ball)
    let long = trail.long - (length(&trail.line) - length(&line)).max(0.0);
    beard(fx, &line, long, WIDE, trail.taut, b);
    let in_air = h - r;
    chin(fx, (x, y, h), r, 0.0, 1.0, drop + in_air.max(0.0), aside, b);
    // the first one is its own move
    let first = (0.0, trail.line.last().copied().unwrap_or((x, y)));
    let feet = it.all("yank").filter_map(|t| Some((t.b, s.at(*t.sq.first()?))));
    for (i, (at, foot)) in std::iter::once(first).chain(feet).enumerate() {
        let since = b - at;
        if !(0.0..1.6).contains(&since) {
            continue;
        }
        let seed = u64::from(it.id) * 9 + i as u64;
        twang(fx, (x, y + 10.0, h), up(foot, 22.0), since, s.beat, seed);
        if i > 0 {
            fx.dust((x, y), 80.0, seg(since, 0.5, 1.2), seed);
        }
        dizzy(fx, s.top(on), 0.6 * since, there(since, 0.55, 1.5, 0.2), CREAM);
    }
}

fn yanked(s: &Scene, it: &Stay, b: f64) -> Body {
    if b > it.goes + 1.6 {
        return Body::SAME;
    }
    let Some(&on) = it.came.who.first() else {
        return Body::SAME;
    };
    let foot = s.foot(on);
    let mut body = Body::SAME;
    if (0.0..2.4).contains(&b)
        && let Some(&end) = it.came.sq.last()
    {
        body = body.and(flops(angle(foot, s.at(end)), b, 30.0, 1.5));
    }
    for t in it.all("yank") {
        let since = b - t.b;
        if let &[_, was, _] = t.sq.as_slice()
            && (0.0..1.4).contains(&since)
        {
            let to = t.sq.first().map_or(foot, |&q| s.at(q));
            body = body.and(flops(angle(s.at(was), to), since, 0.0, 0.8));
        }
    }
    body
}

// ---- HAPPY RETURNS

/// The side the first cake comes from: the one that the Bass Oboe was on as it struck, at second `one`.
fn first_side(s: &Scene, by: usize, foe: usize, one: f64) -> f64 {
    if s.foot_at(by, one).0 <= s.foot_at(foe, one).0 {
        -1.0
    } else {
        1.0
    }
}

/// Where the hat sits on the ball of `who`: a bit crooked, to the `side` where the first cake is not, so that its bar is seen.
fn hat_on(fx: &mut Fx, s: &Scene, who: usize, side: f64, up_by: f64, b: f64) {
    let ((x, y, h), r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let top = s.top(who).2 - h;
    let at = (x + 0.56 * side * r, y, h + 0.74 * top + up_by);
    party_hat(
        fx,
        Place::facing(behind(at, -0.5 * r), 0.56 * side + 0.05 * wave(0.5 * b)),
        0.86,
    );
}

/// Smoke of candles that have gone out.
fn smoke(fx: &mut Fx, at: P3, u: f64, seed: u32) {
    for i in 0..4u32 {
        let v = seg(u, 0.12 * f64::from(i), 0.5 + 0.12 * f64::from(i));
        let x = at.0 + 9.0 * wave(0.9 * v + dice(seed, i.into()));
        fx.puff(
            (x, at.1, at.2 + 74.0 * v),
            13.0 + 9.0 * v,
            SMOKE,
            v,
            u64::from(seed) + u64::from(i),
        );
    }
}

/// SPLAT: a cake burst on the ball round `at`.
fn splat(fx: &mut Fx, at: P3, way: Option<f64>, since: f64, beat: f64, seed: u32) {
    fx.blow(at, way, CREAM, 1.25, since * beat, seed.into());
    blots(fx, at, way, 150.0, seg(since, 0.0, 1.7), seed);
}

/// A cherry that comes late, onto the ball of `who`: when it lands is beat 0 of `since`.
fn cherry_on_top(fx: &mut Fx, s: &Scene, who: usize, since: f64) {
    if !(-0.7..0.9).contains(&since) {
        return;
    }
    let (x, y, top) = s.top(who);
    let (at, k) = if since < 0.0 {
        (up((x, y), lerp(300.0, top + 9.0, ei(seg(since, -0.7, 0.0)))), 1.0)
    } else {
        // (once off its head, and away over the boards)
        let u = seg(since, 0.0, 0.9);
        let off = Throw::new(up((x, y), top + 9.0), up((x + 105.0, y + 46.0), 10.0), 60.0);
        (off.at((1.5 * u).min(1.0)), 1.0 - ei(seg(u, 0.7, 1.0)))
    };
    cherry(fx, behind(at, -30.0), 12.0 * k, 3.0 * since);
}

/// Its first birthday: a cake with one candle, a hat, one long puff, dark; and lit again, and SPLAT.
fn happy_returns(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let side = first_side(s, p.who, foe, p.one);
    let ((x, y, h), r) = s.ball(foe).unwrap_or((s.mid(foe), MID));
    let foot = s.foot(foe);
    let stands = (foot.0 + 108.0 * side, foot.1 + 34.0);
    if (-3.4..0.0).contains(&b) {
        let comes = eo(seg(b, -3.4, -2.85));
        let brakes = 0.10 * hop(b, -2.95, -2.5);
        let lit = (1.0 - ei(seg(b, -1.85, -1.5))) + spring(seg(b, -0.52, -0.3)) * 1.25;
        let blown = there(b, -2.0, -1.5, 0.12);
        // it crouches, and jumps
        let sinks = eo(seg(b, -0.42, -0.2));
        let jumps = ei(seg(b, -0.2, 0.0));
        let at = up((lerp(stands.0 + 230.0 * side, stands.0, comes), stands.1), 10.0);
        let onto = (x + 20.0 * side, y + 0.8 * r, h - 10.0);
        let at = between(moved(at, (16.0 * side * sinks, 0.0, 0.0)), onto, jumps);
        let place = Place::facing(at, side * (brakes - 0.16 * sinks) - 1.25 * side * jumps);
        cake(fx, place, 1.0 - 0.1 * sinks * (1.0 - jumps), 1, lit, side * blown, b);
        fx.dust(stands, 60.0, seg(b, -2.9, -2.3), u64::from(p.sn));
        let wick = place.point((0.0, 96.0));
        smoke(fx, wick, seg(b, -1.55, -0.45), p.sn);
        if let Some(u) = after(b, -0.52, 0.4) {
            fx.star(wick, 26.0, FIRE, u * 0.1, p.sn.into());
            fx.chips(wick, None, u * 0.4 * s.beat, 0.4, 7, 120.0, LIGHT_GOLD, p.sn.into());
        }
        // its breath
        if blown > 0.0 {
            for i in 0..3u32 {
                let v = (seg(b, -2.0, -1.5) * 1.6 + 0.33 * f64::from(i)).fract();
                let from = (x + 0.8 * r * side, y + r, h + 14.0);
                fx.puff(
                    between(from, wick, v),
                    12.0 + 10.0 * v,
                    WHITE,
                    0.15 + 0.8 * v,
                    u64::from(i),
                );
            }
        }
        // the hat
        if b > -2.95 {
            let falls = ei(seg(b, -2.95, -2.5));
            hat_on(fx, s, foe, -side, 210.0 * (1.0 - falls), b);
        }
        return;
    }
    let to_ball = if side < 0.0 { 0.0 } else { dmath::PI };
    splat(fx, (x + 0.4 * r * side, y + r, h), Some(to_ball), b, s.beat, p.sn);
    let sticks = spring(seg(b, 0.0, 0.2)) * (1.0 - ei(seg(b, 1.9, 2.4)));
    smeared(fx, (x, y, h), r, sticks, seg(b, 0.1, 1.8));
}

/// It bends over and puffs, is proud of itself, and sees the candle again.
fn blows_it_out(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if Some(who) != p.foe() {
        return Body::SAME;
    }
    let side = first_side(s, p.who, who, p.one);
    let hat = hop(b, -2.52, -2.2);
    let breath = seg(b, -2.4, -2.05) * (1.0 - seg(b, -2.0, -1.55));
    let bends = there(b, -2.1, -1.35, 0.2);
    let glad = hop(b, -1.3, -0.95) + 0.8 * hop(b, -0.95, -0.62);
    let stares = there(b, -0.5, 0.0, 0.08);
    let hit = hop(b, 0.0, 0.8);
    Body {
        by: (-34.0 * side * hit, 0.0, 18.0 * glad + 24.0 * hit),
        roll: side * (24.0 * bends - 8.0 * breath + 5.0 * stares * wave(6.0 * b) - 46.0 * hit),
        squash: (1.0 + 0.12 * breath + 0.08 * hat, 1.0 + 0.10 * breath - 0.16 * hat),
        ..Body::SAME
    }
}

/// The hat stays on, and on each of its next two turns there is another cake: from behind, and from below.
fn birthdays(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let off = b - it.goes;
    if !s.there(on) || off > 2.6 {
        return;
    }
    let (x, y, h) = s.mid(on);
    if off < 0.0 {
        hat_on(fx, s, on, -first_side(s, it.by, on, it.from), 0.0, b);
    } else if let Some(u) = after(off, 0.0, 1.1) {
        // up it goes with the third one, and away
        let at = Throw::new((x - 20.0, y, h + 40.0), (x - 150.0, y + 20.0, 8.0), 170.0).at(u);
        party_hat(fx, Place::facing(at, -7.0 * u), 1.0 - ei(seg(u, 0.75, 1.0)));
    }
    for t in it.all("cake") {
        let since = b - t.b;
        if t.n < 2.5 {
            second_cake(fx, s, it, since, on);
        } else {
            third_cake(fx, s, it, since, on);
        }
    }
}

/// Two candles, from behind.
fn second_cake(fx: &mut Fx, s: &Scene, it: &Stay, since: f64, on: usize) {
    if !(-0.85..2.0).contains(&since) {
        return;
    }
    let ((x, y, h), r) = s.ball(on).unwrap_or((s.mid(on), MID));
    let side = -first_side(s, it.by, on, it.from);
    let seed = it.id * 7 + 2;
    if since < 0.0 {
        // it comes out of the back, stands there, and jumps
        let comes = eo(seg(since, -0.85, -0.5));
        let sinks = eo(seg(since, -0.36, -0.2));
        let jumps = ei(seg(since, -0.2, 0.0));
        let foot = s.foot(on);
        let x1 = (foot.0 + 112.0 * side).clamp(s.geo.x0 + 46.0, s.geo.x1() - 46.0);
        let stands = up(
            (x1 + side * (240.0 * (1.0 - comes) + 16.0 * sinks), foot.1 - 38.0),
            10.0,
        );
        let onto = (x + 24.0 * side, y - 0.6 * r, h);
        let place = Place::facing(between(stands, onto, jumps), side * (-0.16 * sinks - 1.1 * jumps));
        cake(fx, place, 1.0, 2, 1.0, 0.25 * side * (1.0 - comes), since);
        return;
    }
    let way = if side < 0.0 { 0.0 } else { dmath::PI };
    splat(
        fx,
        (x + 0.5 * r * side, y - 0.5 * r, h + 12.0),
        Some(way),
        since,
        s.beat,
        seed,
    );
}

/// It ducks, and nothing comes; then three candles, from below.
fn third_cake(fx: &mut Fx, s: &Scene, it: &Stay, since: f64, on: usize) {
    if !(0.0..2.7).contains(&since) {
        return;
    }
    let seed = it.id * 7 + 3;
    let at = s.foot_at(on, s.t - (since - 0.5).max(0.0) * s.beat);
    // a hatch in the boards, and up on a spring
    let open = eo(seg(since, 0.12, 0.34)) * (1.0 - ei(seg(since, 1.14, 1.32)));
    if open > 0.0 {
        Hole::round(s, at, 66.0 * open).draw(fx);
    }
    let rises = spring(seg(since, 0.3, 0.62)) * (1.0 - ei(seg(since, 0.95, 1.2)));
    if since > 0.3 && since < 1.2 {
        let h = lerp(-104.0, 30.0, rises);
        let spring_top = up((at.0, at.1 + 8.0), h);
        let mut t = Tool::new(Place::facing(up((at.0, at.1 + 4.0), 0.0), 0.0));
        let turns: Vec<(f64, f64)> = (0..=10)
            .map(|i| {
                let v = f64::from(i) / 10.0;
                (if i % 2 == 0 { -20.0 } else { 20.0 }, 0.7 * (h - 6.0).max(0.0) * v)
            })
            .collect();
        if h > 10.0 {
            t.taper(&turns, 4.0, 4.0, [168.0, 176.0, 196.0]).metal();
            fx.tool(t);
        }
        if h > -40.0 {
            // (only what is above the boards)
            cake(
                fx,
                Place::facing(spring_top, 0.05 * wave(2.0 * since)),
                0.98 * seg(h, -50.0, 0.0),
                3,
                1.0,
                0.0,
                since,
            );
        }
    }
    let hit = since - 0.5;
    if hit >= 0.0 {
        splat(fx, up((at.0, at.1 + 0.6 * MID), 1.9 * MID), None, hit, s.beat, seed);
        cherry_on_top(fx, s, on, hit - 1.3);
    }
}

/// Splat from behind: it nearly falls over; before the third one it ducks, and then it goes up.
fn surprised(s: &Scene, it: &Stay, b: f64) -> Body {
    let mut body = Body::SAME;
    let Some(&on) = it.came.who.first() else { return body };
    for t in it.all("cake") {
        let since = b - t.b;
        if t.n < 2.5 {
            let hit = hop(since, 0.0, 0.7);
            let side = -first_side(s, it.by, on, it.from);
            body = body.and(Body {
                by: (-20.0 * side * hit, 26.0 * hit, 14.0 * hit),
                roll: -52.0 * side * hit,
                ..Body::SAME
            });
        } else {
            let ducks = seg(since, -0.12, 0.05) * (1.0 - seg(since, 0.45, 0.52));
            let flies = hop(since, 0.5, 1.45);
            body = body.and(Body {
                by: (0.0, 0.0, 168.0 * flies),
                roll: 360.0 * eo(seg(since, 0.5, 1.45)) + 4.0 * ducks * wave(3.0 * since),
                squash: (1.0 + 0.32 * ducks, 1.0 - 0.45 * ducks),
                ..Body::SAME
            });
        }
    }
    body
}

// ---- THE LAST GRAIN

/// When the one in the neck drops, and when it is on its feet again.
const DROPS: f64 = -1.5;
const LANDS: f64 = -1.12;
/// The one last grain: it is at the neck, and lets go.
const TINK: f64 = -0.5;

/// The glass at beat `b`, round the middle of the square on which it stands.
fn the_glass(s: &Scene, p: &Played, b: f64) -> Option<Hourglass> {
    let mid = s.at(*p.told("glass")?.sq.first()?);
    // (as high as there is room; in the back rows it stands a bit nearer, or nobody would see its neck)
    let room = 0.707 * headroom(s, up(mid, 0.0)) - 6.0;
    let high = room.clamp(256.0, 430.0);
    let foot = (mid.0, mid.1 + (0.78 * high - room).max(0.0) / 0.707);
    let runs = seg(b, -2.75, -2.05);
    let out = seg(b, DROPS + 0.02, -1.0);
    Some(Hourglass {
        foot,
        high,
        k: spring(seg(b, -3.35, -2.9)).max(0.0),
        sand: ((0.9 - 0.45 * runs) * (1.0 - out), 0.5 * runs + 0.5 * out),
        stream: if b < -2.1 {
            (0.0, seg(b, -2.95, -2.7))
        } else if b < DROPS {
            (seg(b, -2.1, -1.95), 1.0)
        } else {
            (seg(b, -1.1, -0.92), seg(b, DROPS + 0.05, DROPS + 0.2))
        },
    })
}

/// To which side the one that drops goes, and the one under it goes to the other.
fn its_side(s: &Scene, told: &Told) -> f64 {
    let (Some(&mid), Some(&foe)) = (told.sq.first(), told.who.first()) else {
        return 1.0;
    };
    if told.who.len() < 2 {
        0.0
    } else if s.foot(foe).0 < s.at(mid).0 - 5.0 {
        -1.0
    } else {
        1.0
    }
}

fn the_last_grain(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(glass) = the_glass(s, p, b) else { return };
    let (age, seed, mid) = (b * s.beat, u64::from(p.sn), glass.foot);
    let night = if b < 0.0 {
        0.45 * seg(b, -1.02, -0.9) + 0.4 * seg(b, TINK - 0.06, TINK + 0.04)
    } else {
        0.0
    };
    if night > 0.0 {
        fx.out.dark = fx.out.dark.max(night);
        fx.lights_stand(p.one - s.beat);
    }
    if (-3.35..0.0).contains(&b) {
        glass.back(fx);
        glass.front(fx);
        fx.dust(mid, 130.0, seg(b, -2.98, -2.2), seed);
        fx.shock(mid, 170.0, seg(b, -2.98, -2.4), OLD_GOLD);
        fx.pool(mid, 190.0, LIGHT_GOLD, 0.35 * glass.k * (1.0 - 0.6 * night));
        // PLOP
        fx.blow(
            behind(glass.point(0.0, 112.0), -30.0),
            None,
            CREAM,
            0.8,
            (b - DROPS) * s.beat,
            seed + 1,
        );
        fx.dust(mid, 70.0, seg(b, LANDS, LANDS + 0.6), seed + 2);
    }
    if (TINK..0.0).contains(&b) {
        // tink: one golden grain, and nothing else moves
        let falls = seg(b, TINK + 0.2, 0.0);
        let at = glass.point(0.0, lerp(glass.neck() - 4.0, 26.0, falls * falls));
        let at = behind(at, -96.0);
        let swells = spring(seg(b, TINK, TINK + 0.2));
        grain(fx, at, 17.0 * swells, 0.6 + 1.4 * falls);
        fx.glow(at, 40.0, LIGHT_GOLD, 0.55 * swells);
        fx.lit(at, GOLD, 3.4 * swells, 210.0);
        if let Some(u) = after(b, TINK, 0.42) {
            for i in 0..8 {
                let a = f64::from(i) * dmath::TAU / 8.0;
                let ray = |r: f64| moved(at, (r * dmath::cos(a), 0.0, r * dmath::sin(a)));
                let long = if i % 2 == 0 { 58.0 } else { 34.0 };
                let w = 3.4 * (1.0 - u);
                fx.pipe(
                    &[(ray(lerp(16.0, long, eo(u))), w), (ray(long), 0.4 * w)],
                    LIGHT_GOLD,
                    0.0,
                );
            }
        }
    }
    if b < 0.0 {
        return;
    }
    // BURST: it weighs a ton
    let squares: Vec<Sq> = p
        .told("grain")
        .map(|t| t.sq.iter().skip(1).copied().collect())
        .unwrap_or_default();
    if !squares.is_empty() {
        // (its middle is on them, also where the glass had to stand a bit nearer)
        let (mut low, mut high) = (s.at(squares[0]), s.at(squares[0]));
        for q in squares.iter().map(|&q| s.at(q)) {
            low = (low.0.min(q.0), low.1.min(q.1));
            high = (high.0.max(q.0), high.1.max(q.1));
        }
        breaks_in(
            fx,
            s,
            &squares,
            (mid.0.clamp(low.0, high.0), mid.1.clamp(low.1, high.1)),
            b,
            p.sn,
        );
    }
    fx.blow(up((mid.0, mid.1 + 30.0), 40.0), None, GOLD, 2.3, age, seed + 3);
    fx.shock(mid, 330.0, seg(age, 0.0, 0.55), LIGHT_GOLD);
    fx.dust(mid, 190.0, seg(b, 0.0, 1.5), seed + 4);
    fx.lit(up(mid, 60.0), GOLD, 4.0 * (1.0 - seg(b, 0.0, 0.8)), 320.0);
    fx.chips(up(mid, 90.0), None, age, 0.9, 26, 300.0, [246.0, 200.0, 96.0], seed + 5);
    shards(fx, &glass, b, p.sn);
}

/// How far the broken boards lift whoever stands on them.
fn lifted(b: f64) -> f64 {
    16.0 * eo(seg(b, 0.0, 0.08)) * (1.0 - eo(seg(b, 1.1, 1.5)))
}

/// The boards of `squares` are pressed in and cracked from the middle `mid` out, and come up again.
fn breaks_in(fx: &mut Fx, s: &Scene, squares: &[Sq], mid: (f64, f64), b: f64, seed: u32) {
    // for a moment they are a crater: big pieces that stand up round the middle
    let k = lifted(b) / 16.0;
    if k > 0.01 {
        Hole::of(s, squares).deep(60.0).draw(fx);
        for piece in Plate::of(s, squares).splinters(11, seed) {
            let way = angle(mid, piece.mid());
            piece.tipped(way, 0.3 * k).up(17.0 * k).draw(fx);
        }
    }
    let heals = 1.0 - seg(b, 2.4, 3.0);
    if heals <= 0.0 {
        return;
    }
    let run = eo(seg(b, 0.0, 0.16));
    let on = |p: (f64, f64)| {
        squares
            .iter()
            .any(|&q| (s.at(q).0 - p.0).abs() < 50.0 && (s.at(q).1 - p.1).abs() < 50.0)
    };
    let mut cracks = Vec::new();
    for i in 0..9u64 {
        let d = |n: u64| dice(seed, 17 * i + n);
        let mut way = (i as f64 + 0.5 * d(0)) * dmath::TAU / 9.0;
        let mut at = polar(mid, way, 8.0);
        for j in 0..5u64 {
            way += 1.1 * (d(1 + j) - 0.5);
            let to = polar(at, way, 40.0 * (0.8 + 0.4 * d(8 + j)));
            if f64::from(j as u32) / 5.0 > run || !on(to) {
                break;
            }
            let wide = 11.0 * (1.0 - 0.17 * j as f64) * heals;
            cracks.push((at, to, wide));
            if j == 1 || j == 3 {
                let side = way + if d(20 + j) < 0.5 { 0.9 } else { -0.9 };
                cracks.push((to, polar(to, side, 30.0), 0.55 * wide));
            }
            at = to;
        }
    }
    let mut pen = fx.floor();
    pen.disc(mid, 34.0 * run, [18.0, 12.0, 34.0], 0.95 * heals);
    for &(p, q, w) in &cracks {
        pen.line(
            (p.0, p.1 + 3.0),
            (q.0, q.1 + 3.0),
            w,
            [214.0, 196.0, 236.0],
            0.8 * heals,
        );
    }
    for &(p, q, w) in &cracks {
        pen.line(p, q, w, [18.0, 12.0, 34.0], heals);
    }
}

/// The glass flies apart, and its brass with it.
fn shards(fx: &mut Fx, glass: &Hourglass, b: f64, seed: u32) {
    let Some(u) = after(b, 0.0, 1.9) else { return };
    for i in 0..26u64 {
        let d = |n: u64| dice(seed, 40 * i + n);
        let y = 30.0 + (glass.high - 50.0) * d(0);
        let from = glass.point(80.0 * (2.0 * d(1) - 1.0), y);
        let a = dmath::TAU * d(2);
        let to = up(polar(glass.foot, a, 110.0 + 170.0 * d(3)), 5.0);
        let at = Throw::new(from, to, 70.0 * d(4)).at(eo((1.5 * u).min(1.0)));
        let r = (15.0 + 17.0 * d(5)) * (1.0 - ei(seg(u, 0.72, 1.0)));
        let place = Place::facing(at, 9.0 * d(6) * (1.0 - (1.5 * u).min(1.0)) + 6.0 * d(7)).turned(1.1 * (d(8) - 0.5));
        let edge: Vec<P3> = [(-0.7, -0.6), (0.9, -0.3), (0.1, 1.0)]
            .map(|(x, y)| place.point((x * r, y * r)))
            .to_vec();
        let panes = vec![(
            edge.clone(),
            if i % 3 == 0 { WHITE } else { [176.0, 216.0, 250.0] },
            0.75,
        )];
        fx.panes(
            at,
            Panes {
                edge,
                panes,
                glint: 1.0,
            },
        );
    }
    // the upper plate comes down beside it, and the pillars
    let falls = Throw::new(
        glass.point(0.0, glass.high),
        up((glass.foot.0 + 40.0, glass.foot.1 - 120.0), 8.0),
        90.0,
    );
    let k = 1.0 - ei(seg(u, 0.8, 1.0));
    if k > 0.05 {
        let at = falls.at((1.4 * u).min(1.0));
        let mut t = Tool::sized(Place::facing(at, 5.0 * eo((1.4 * u).min(1.0))), k);
        t.oval((0.0, 0.0), 104.0, lerp(70.0, 26.0, u), OLD_GOLD).metal();
        t.oval((0.0, 2.0), 72.0, lerp(46.0, 15.0, u), LIGHT_GOLD).flat();
        fx.tool(t);
        for side in [-1.0, 1.0] {
            let to = up((glass.foot.0 + 210.0 * side, glass.foot.1 + 40.0), 9.0);
            let at = Throw::new(glass.point(108.0 * side, 0.5 * glass.high), to, 60.0).at((1.4 * u).min(1.0));
            let mut t = Tool::sized(
                Place::facing(at, side * lerp(0.1, 1.5 + dmath::TAU, eo((1.4 * u).min(1.0)))),
                k,
            );
            t.rod((0.0, -80.0), (0.0, 80.0), 8.0, OLD_GOLD).metal();
            t.dot((0.0, -80.0), 12.0, OLD_GOLD).dot((0.0, 80.0), 12.0, OLD_GOLD);
            fx.tool(t);
        }
    }
}

/// The one goes up into the glass, gets stuck in its neck, long and thin, and drops onto the other one; it gets up, and turns to go.
fn in_the_glass(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(told), Some(glass)) = (p.told("glass"), the_glass(s, p, b)) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    let mid = glass.foot;
    let side = its_side(s, told);
    // (thrown out of it to where it is by the rules)
    let out = eo(seg(b, 0.0, 0.62));
    let thrown = hop(b, 0.0, 0.62);
    if told.who.get(1) == Some(&who) {
        let aside = eo(seg(b, DROPS, LANDS)) * (1.0 - out);
        let hit = hop(b, DROPS - 0.02, DROPS + 0.4);
        let looks = there(b, -1.0, 0.0, 0.2);
        let stays = eo(seg(b, -3.3, -3.0)) * (1.0 - out);
        return Body {
            by: (
                (mid.0 - foot.0) * stays - 47.0 * side * aside,
                (mid.1 - foot.1) * stays,
                74.0 * thrown + lifted(b),
            ),
            roll: -9.0 * side * looks - 360.0 * side * out * f64::from(u8::from(b < 1.0)),
            squash: (1.0 + 0.3 * hit, 1.0 - 0.4 * hit),
            ..Body::SAME
        };
    }
    if told.who.first() != Some(&who) {
        let hit = p.told("grain").is_some_and(|t| t.who.contains(&who));
        return if hit {
            Body::up(60.0 * thrown + lifted(b))
        } else {
            Body::SAME
        };
    }
    if b < -3.1 {
        return Body::SAME;
    }
    let to = |at: P3, body: Body| Body {
        by: (at.0 - foot.0, at.1 - foot.1, at.2 - MID),
        ..body
    };
    let (neck, high) = (glass.neck(), glass.high);
    let above = glass.point(0.0, lerp(neck, high, 0.5));
    let in_neck = glass.point(0.0, neck + 4.0);
    let on_head = glass.point(0.0, 100.0);
    let floats = Body {
        ring: 0.0,
        ..Body::SAME
    };
    if b < -2.6 {
        // up in a high bow, and in from above
        let from = told.sq.get(1).map_or(foot, |&q| s.at(q));
        let u = seg(b, -3.1, -2.6);
        let bow = Throw::new(up(from, MID), above, 60.0);
        return to(
            bow.at(eo(u)),
            Body {
                roll: 360.0 * eo(u),
                ..floats
            },
        );
    }
    if b < DROPS - 0.1 {
        let sinks = ei(seg(b, -2.5, -2.0));
        let tries = there(b, -2.0, DROPS, 0.1) * wave(4.0 * b);
        let thin = seg(b, -2.3, -2.0);
        return to(
            between(above, in_neck, sinks),
            Body {
                squash: (
                    lerp(1.0, 0.38, thin) * (1.0 + 0.06 * tries),
                    lerp(1.0, 2.35, thin) * (1.0 - 0.05 * tries),
                ),
                roll: 5.0 * wave(1.5 * b) * (1.0 - thin),
                bar: 1.0 - thin,
                ..floats
            },
        );
    }
    let stands = up((mid.0 + 47.0 * side, mid.1 + 4.0), MID);
    if b < DROPS {
        let u = ei(seg(b, DROPS - 0.1, DROPS));
        let onto = if side == 0.0 { up(mid, MID) } else { on_head };
        return to(
            between(in_neck, onto, u),
            Body {
                squash: (lerp(0.38, 0.8, u), lerp(2.35, 1.2, u)),
                bar: 0.0,
                ..floats
            },
        );
    }
    if b < LANDS {
        let u = seg(b, DROPS, LANDS);
        let from = if side == 0.0 { up(mid, MID) } else { on_head };
        let bow = Throw::new(from, stands, 30.0);
        let flat = hop(b, DROPS, DROPS + 0.2);
        return to(
            bow.at(u),
            Body {
                roll: 180.0 * side * u,
                squash: (1.0 + 0.3 * flat, 1.0 - 0.34 * flat),
                ..Body::SAME
            },
        );
    }
    // on its feet: it turns its back, and rolls off; and hears something
    let gets_up = eo(seg(b, LANDS, LANDS + 0.3));
    let goes = seg(b, -0.8, TINK) * (1.0 - out);
    let sd = if side == 0.0 { 1.0 } else { side };
    let hears = seg(b, TINK, TINK + 0.05) * (1.0 - seg(b, 0.0, 0.05));
    let at = between(moved(stands, (16.0 * sd * goes, 0.0, 0.0)), up(foot, MID), out);
    if b > 0.8 {
        return Body::up(lifted(b));
    }
    to(
        at,
        Body {
            by: (0.0, 0.0, 0.0),
            roll: 180.0 * side * (1.0 - gets_up) + 14.0 * sd * goes * (1.0 - hears) + 360.0 * sd * out,
            turn: 180.0 * eo(seg(b, -1.05, -0.75)) * (1.0 - out),
            squash: (1.0 + 0.4 * hop(b, -0.02, 0.3), 1.0 - 0.5 * hop(b, -0.02, 0.3)),
            ..Body::SAME
        },
    )
    .and(Body::up(92.0 * thrown + lifted(b)))
}
