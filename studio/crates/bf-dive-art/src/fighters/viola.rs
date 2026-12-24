//! Viola, the one nobody notices: a tap on the wrong shoulder, a shadow that is never where one looks, one chair for all, and
//! the oldest joke of the orchestra behind a red door.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => taps(fx, s, p, b),
        Slot::Lv2 => slips(fx, s, p, b),
        Slot::Lv3 => melody(fx, s, p, b),
        Slot::Low => joke(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    lurks(fx, s, it, b);
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => tapped(s, p, b, who),
        Slot::Lv2 if who == p.who => slipping(s, p, b),
        Slot::Lv3 => runs_round(s, p, b, who),
        Slot::Low => run_over(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if who == it.by {
        hiding(s, it, b)
    } else if it.came.who.first() == Some(&who) {
        followed(s, it, b, who)
    } else {
        Body::SAME
    }
}

/// The colours of its things.
const TEAL: V3 = [24.0, 186.0, 172.0];
const DEEP: V3 = [10.0, 88.0, 100.0];
const MINT: V3 = [176.0, 250.0, 234.0];
const COAL: V3 = [46.0, 48.0, 66.0];
const HAIR: V3 = [252.0, 250.0, 240.0];

// ---- Shoulder tap

/// In beats: when its bow reaches over, the two taps, and when the enemy whirls round and the bow is gone again.
const REACHES: f64 = -1.0;
const TAPS: [f64; 2] = [-0.66, -0.36];
const WHIRLS: f64 = -0.24;

/// Whom it taps, the friend that one bumps heads with, and the way over the floor from the Viola to it.
fn whom(s: &Scene, p: &Played) -> Option<(usize, Option<usize>, f64)> {
    let t = p.told("taps")?;
    let foe = *t.who.first()?;
    let way = angle(s.at(p.at), s.at(*t.sq.first()?));
    Some((foe, t.who.get(1).copied(), way))
}

/// A bow from `hand` to `tip`, as long as it takes: a slim stick of red wood that bends toward its white hair, one sees through
/// between the two; a black frog with an eye at the hand, and a grip in the Viola's teal.
fn bow(fx: &mut Fx, hand: P3, tip: P3, a: f64) {
    if a <= 0.02 {
        return;
    }
    const STICK: V3 = [184.0, 78.0, 40.0];
    const FROG: V3 = [50.0, 44.0, 62.0];
    let d = (tip.0 - hand.0, tip.1 - hand.1, tip.2 - hand.2);
    let long = dmath::hypot(dmath::hypot(d.0, d.1), d.2).max(60.0);
    let mut t = Tool::new(Place::axis(hand, (d.0 / long, d.1 / long, d.2 / long)));
    t.slab(
        &[(20.0, -9.0), (20.0, -3.0), (long - 5.0, -2.0), (long - 5.0, -8.0)],
        HAIR,
    )
    .flat()
    .taper(
        &[
            (-2.0, 14.0),
            (0.26 * long, 11.6),
            (0.55 * long, 10.4),
            (0.82 * long, 12.4),
            (long - 1.0, 16.0),
        ],
        4.4,
        3.4,
        STICK,
    )
    // its head, and the ivory on it
    .slab(
        &[
            (long - 9.0, 17.0),
            (long + 5.0, 19.0),
            (long + 1.0, -10.0),
            (long - 6.0, -9.0),
        ],
        STICK,
    )
    .slab(
        &[
            (long - 6.0, -4.0),
            (long + 2.4, -4.0),
            (long + 1.0, -11.0),
            (long - 6.0, -10.0),
        ],
        HAIR,
    )
    .flat()
    .rod((25.0, 12.2), (43.0, 11.4), 5.0, TEAL)
    .slab(&[(0.0, -11.0), (-3.0, 11.0), (22.0, 10.0), (27.0, -10.0)], FROG)
    .dot((11.0, -1.0), 4.4, MINT)
    .flat()
    .rod((-14.0, 14.0), (-6.0, 14.0), 4.6, GOLD);
    fx.tool(t);
}

/// The hand of the Viola high over its ball, and the far shoulder of the enemy: behind its back the tip gets there.
fn over_it(s: &Scene, p: &Played, foe: usize, way: f64, b: f64) -> (P3, P3) {
    let back = seg(b, WHIRLS - 0.04, WHIRLS + 0.14);
    let there = eo(seg(b, REACHES, REACHES + 0.24)) * (1.0 - ei(back));
    let dips: f64 = TAPS.iter().map(|&t| hop(b, t - 0.13, t + 0.13)).sum();
    let mine = s.mid(p.who);
    let hand = behind(
        moved(polar_up(mine, way, 6.0), (0.0, 0.0, lerp(70.0, 104.0, there))),
        24.0,
    );
    let far = behind(
        moved(polar_up(s.mid(foe), way, 50.0), (0.0, 0.0, 70.0 - 40.0 * dips)),
        24.0,
    );
    // (it swings up and down, and is nearly as long all the time: put away it stands upright over the Viola)
    let to = |q: P3| (q.0 - hand.0, q.1 - hand.1, q.2 - hand.2);
    let long = |v: P3| dmath::hypot(dmath::hypot(v.0, v.1), v.2).max(1.0);
    let (rest, far) = ((-24.0 * dmath::cos(way), -40.0, 96.0), to(far));
    let v = between(rest, far, there);
    let k = lerp(long(rest), long(far), there) / long(v);
    (hand, moved(hand, (k * v.0, k * v.1, k * v.2)))
}

/// `p` and `far` along `way`, as high as it is.
fn polar_up(p: P3, way: f64, far: f64) -> P3 {
    let (x, y) = polar((p.0, p.1), way, far);
    (x, y, p.2)
}

fn taps(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((foe, friend, way)) = whom(s, p) else { return };
    let (hand, tip) = over_it(s, p, foe, way, b);
    let shows = there(b, REACHES - 0.05, WHIRLS + 0.22, 0.12);
    bow(fx, hand, tip, shows);
    // tap, tap: three white strokes that fly off its shoulder
    let mid = s.mid(foe);
    for t in TAPS {
        let Some(u) = after(b, t, 0.3) else { continue };
        let on = moved(polar_up(mid, way, 40.0), (0.0, 16.0, 40.0));
        let off = Place::facing(on, 0.0);
        let side = dmath::cos(way);
        let mut lines = Tool::new(off);
        for k in 0..3 {
            let a = 0.5 * dmath::PI - 0.75 * side + 0.7 * f64::from(k - 1);
            let at = |r: f64| (r * dmath::cos(a), r * dmath::sin(a));
            lines.taper(
                &[at(13.0 + 22.0 * eo(u)), at(28.0 + 30.0 * eo(u))],
                5.4 * (1.0 - u),
                3.4 * (1.0 - u),
                WHITE,
            );
            lines.flat();
        }
        fx.tool(lines);
    }
    // it whirls round
    let until = if friend.is_some() { 0.45 } else { 0.06 };
    let spins = there(b, WHIRLS, until, 0.12);
    if spins > 0.0 {
        let turn = dmath::TAU * (ei(seg(b, WHIRLS, 0.0)) + 1.6 * eo(seg(b, 0.0, 0.8)));
        for (h, r) in [(-18.0, 50.0), (14.0, 54.0)] {
            for half in [0.0, dmath::PI] {
                let a = turn + half + 0.02 * h;
                fx.arc3(
                    (mid.0, mid.1, mid.2 + h),
                    r,
                    a - 1.7,
                    a,
                    10.0 * spins,
                    WHITE,
                    0.9 * spins,
                );
            }
        }
    }
    match friend {
        Some(friend) => bump_heads(fx, s, (foe, friend), b, p.sn),
        None => case(fx, s, p, foe, b),
    }
    if b > 0.1 {
        for (i, v) in [Some(foe), friend].into_iter().flatten().enumerate() {
            let k = there(b, 0.12, 1.5, 0.18);
            dizzy(fx, s.top(v), 1.1 * b + 0.5 * i as f64, k, GOLD);
        }
    }
    // it has nothing to do with it, and whistles
    for i in 0..2 {
        let at = 0.3 + 0.42 * f64::from(i);
        if let Some(u) = after(b, at, 0.8) {
            let top = s.top(p.who);
            let side = -dmath::cos(way).signum();
            let on = (
                top.0 + side * (16.0 + 26.0 * u + 5.0 * wave(1.2 * u)),
                top.1 + 4.0,
                top.2 - 6.0 + 52.0 * u,
            );
            fx.note(on, 30.0 * spring(seg(u, 0.0, 0.4)), MINT, 0.2 * wave(u));
        }
    }
}

/// Clonk: both heads at once, and yellow stars all round.
fn bump_heads(fx: &mut Fx, s: &Scene, (foe, friend): (usize, usize), b: f64, seed: u32) {
    let (a, z) = (s.mid(foe), s.mid(friend));
    let mid = between(a, z, 0.5);
    let on = (mid.0, mid.1, mid.2 + 18.0);
    let age = b * s.beat;
    fx.blow(on, None, GOLD, 1.35, age, seed.into());
    if let Some(u) = after(b, 0.0, 0.9) {
        fx.ring3(on, 24.0 + 86.0 * eo(u), 15.0 * (1.0 - 0.7 * u), GOLD, 1.0 - u);
        stars_fly(fx, s, on, u, 7, seed);
    }
}

/// `n` yellow stars that fly off every way from `at`, `u` of their way.
fn stars_fly(fx: &mut Fx, s: &Scene, at: P3, u: f64, n: u32, seed: u32) {
    for i in 0..n {
        let d = |k: u64| dice(seed, 7 * u64::from(i) + k);
        let way = (f64::from(i) + 0.5 * d(0)) * dmath::TAU / f64::from(n);
        let to = polar((at.0, at.1), way, 78.0 + 44.0 * d(1));
        let flies = Throw::new(at, up(to, 10.0), 74.0 + 30.0 * d(2)).in_view(s, 20.0);
        let r = 19.0 * (1.0 - seg(u, 0.72, 1.0));
        little_star(fx, flies.at(eo(u)), r, 5.0 * u + f64::from(i), GOLD);
    }
}

/// Nobody is there: its case drops on the one that looks the wrong way.
fn case(fx: &mut Fx, s: &Scene, p: &Played, foe: usize, b: f64) {
    if !(-0.62..1.1).contains(&b) {
        return;
    }
    let (x, y) = s.foot(foe);
    let side = if dmath::cos(angle(s.at(p.at), (x, y))) < -0.1 {
        -1.0
    } else {
        1.0
    };
    let high = headroom(s, (x, y, 210.0)).min(210.0);
    // it hangs there for a moment, comes down flat on its head, jumps up again and tumbles off behind
    let (comes, falls) = (spring(seg(b, -0.62, -0.3)), ei(seg(b, -0.15, 0.0)));
    let (flat, off) = (104.0 - 34.0 * hop(b, -0.02, 0.2), seg(b, 0.3, 1.0));
    let h = lerp(high, flat, falls) + 60.0 * hop(b, 0.18, 0.85) - 90.0 * ei(off);
    let at = (x + 90.0 * side * off, y - 30.0 * off, h);
    let roll = (0.55 * (1.0 - falls) + 0.1 * hop(b, 0.0, 0.3)) * -side - 2.6 * off * side;
    let size = comes * (1.0 - ei(seg(b, 0.78, 1.05)));
    viola_case(fx, Place::facing(at, roll), size, side);
    let age = b * s.beat;
    fx.blow((x, y + 8.0, 88.0), None, GOLD, 1.35, age, p.sn.into());
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.ring3((x, y, 60.0), 40.0 + 70.0 * eo(u), 14.0 * (1.0 - u), TEAL, 1.0 - u);
    }
    fx.dust((x, y), 84.0, seg(b, 0.0, 0.8), p.sn.into());
}

/// A viola case lying on its long side, its round end towards `side`.
fn viola_case(fx: &mut Fx, place: Place, size: f64, side: f64) {
    if size <= 0.04 {
        return;
    }
    let mut t = Tool::sized(place, size);
    let x = |v: f64| side * v;
    let shape = |less: f64| -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        for i in 0..=8 {
            let a = dmath::PI * (0.5 - f64::from(i) / 8.0);
            pts.push((x(34.0 + (36.0 - less) * dmath::cos(a)), (36.0 - less) * dmath::sin(a)));
        }
        pts.extend([
            (x(4.0), -(27.0 - less)),
            (x(-24.0), -(28.0 - less)),
            (x(-42.0), -(17.0 - less)),
            (x(-88.0 + less), -(15.0 - less)),
            (x(-88.0 + less), 15.0 - less),
            (x(-42.0), 17.0 - less),
            (x(-24.0), 28.0 - less),
            (x(4.0), 27.0 - less),
        ]);
        pts
    };
    // the handle on top, the case, the seam round it, and its latches
    t.taper(
        &[(x(-14.0), 26.0), (x(-10.0), 42.0), (x(16.0), 43.0), (x(20.0), 28.0)],
        5.0,
        5.0,
        GOLD,
    )
    .slab(&shape(0.0), mix(COAL, INK, 0.4))
    .slab(&shape(6.0), TEAL)
    .slab(&shape(10.0), COAL)
    .slab(
        &[(x(-80.0), 6.0), (x(50.0), 13.0), (x(50.0), 5.0), (x(-80.0), 1.0)],
        [92.0, 98.0, 124.0],
    );
    for v in [-34.0, 30.0] {
        t.slab(
            &[
                (x(v - 7.0), -10.0),
                (x(v + 7.0), -10.0),
                (x(v + 7.0), -24.0),
                (x(v - 7.0), -24.0),
            ],
            GOLD,
        );
    }
    fx.tool(t);
}

/// The one that is tapped, the friend it bumps into, and the Viola, who looks the other way.
fn tapped(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((foe, friend, way)) = whom(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        let (tall, away) = (there(b, -0.92, WHIRLS, 0.14), there(b, WHIRLS, 1.6, 0.2));
        let sways = if b > 0.2 { 5.0 * wave(1.2 * b) * away } else { 0.0 };
        return Body {
            squash: (1.0 - 0.08 * tall, 1.0 + 0.14 * tall),
            turn: 180.0 * away,
            roll: sways,
            by: (-8.0 * away * dmath::cos(way), -8.0 * away * dmath::sin(way), 0.0),
            ..Body::SAME
        };
    }
    let pokes: f64 = TAPS.iter().map(|&t| hop(b, t - 0.03, t + 0.24)).sum();
    let mut now = Body::SAME;
    if who == foe {
        let spins = 360.0 * ei(seg(b, WHIRLS, 0.0)) + 720.0 * eo(seg(b, 0.0, 1.0));
        now = Body {
            turn: spins,
            by: (-7.0 * pokes * dmath::cos(way), -7.0 * pokes * dmath::sin(way), 0.0),
            roll: 9.0 * pokes * dmath::cos(way),
            squash: (1.0 + 0.08 * pokes, 1.0 - 0.1 * pokes),
            ..now
        };
    } else if friend != Some(who) {
        return Body::SAME;
    }
    let Some(friend) = friend else {
        // under the case
        let (flat, back) = (hop(b, -0.02, 0.5), hop(b, 0.4, 0.9));
        now.squash.0 += 0.4 * flat - 0.08 * back;
        now.squash.1 -= 0.5 * flat - 0.1 * back;
        return now;
    };
    let other = if who == foe { friend } else { foe };
    let (a, z) = (s.foot(who), s.foot(other));
    let to = angle(a, z);
    let gap = 0.5 * (dist(a, z) - 2.0 * MID) + 5.0;
    let (back, hit) = (hop(b, WHIRLS, -0.04), ei(seg(b, -0.1, 0.0)) * (1.0 - seg(b, 0.0, 0.14)));
    let off = hop(b, 0.05, 0.7);
    let far = gap * hit - 20.0 * back - 24.0 * off;
    let flat = hop(b, -0.03, 0.2);
    let side = dmath::cos(to).abs();
    now.by = moved(now.by, (far * dmath::cos(to), far * dmath::sin(to), 12.0 * off));
    now.squash.0 += lerp(0.16, -0.26, side) * flat;
    now.squash.1 += lerp(-0.22, 0.12, side) * flat;
    now.glow = 0.4 * flat;
    now.roll += 16.0 * wave(2.0 * (b - 0.1)) * there(b, 0.1, 1.2, 0.3);
    now
}

// ---- BEHIND YOU

/// How far behind the other one it hides, up the stage, and how far to the side it leans out.
const BEHIND: f64 = 38.0;
const LEANS: f64 = 34.0;
/// The two colours of the terrible chord.
const ACID: V3 = [186.0, 255.0, 60.0];
const SHRILL: V3 = [255.0, 40.0, 140.0];
const TORCH: V3 = [255.0, 236.0, 150.0];

/// In the beats of the move: it ducks, and off it goes.
const DUCKS: f64 = -0.9;
const DARTS: f64 = -0.42;

/// Its way behind that one: a quick bow round it.
fn slipping(s: &Scene, p: &Played, b: f64) -> Body {
    let Some(&foe) = p.told("slips").and_then(|t| t.who.first()) else {
        return Body::SAME;
    };
    if b >= 0.0 {
        // (from here on it is what stays)
        return Body::SAME;
    }
    let (from, to) = (s.mid(p.who), hideout(s, foe, 0.0));
    let u = ei(seg(b, DARTS, 0.0));
    let low = there(b, DUCKS, 0.0, 0.16);
    let at = darts(from, to, u);
    Body {
        by: (at.0 - from.0, at.1 - from.1, at.2 - from.2),
        squash: (1.0 + 0.2 * low, 1.0 - 0.34 * low),
        tint: mix([1.0; 3], SHADE, u),
        ring: 1.0 - seg(u, 0.0, 0.4),
        bar: 1.0 - seg(u, 0.4, 1.0),
        ..Body::SAME
    }
}

/// The point `u` of its way from `from` to `to`: up the stage first.
fn darts(from: P3, to: P3, u: f64) -> P3 {
    let mid = between(from, to, u);
    (mid.0, mid.1 - 46.0 * bump(u), mid.2)
}

/// What is left of its colours back there.
const SHADE: V3 = [0.5, 0.78, 0.8];

/// Right behind fighter `on`, leaning so far out to the right (1) or to the left (-1).
fn hideout(s: &Scene, on: usize, lean: f64) -> P3 {
    // (it is always a little late)
    let (x, y, h) = s.mid_at(on, s.t - 0.05 * s.beat);
    (x + LEANS * lean, y - BEHIND, h - 2.0)
}

/// It leaves nothing but a dashed line.
fn slips(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("slips") else { return };
    let (Some(&from), Some(&foe)) = (t.sq.first(), t.who.first()) else {
        return;
    };
    let from = s.at(from);
    fx.lamps().fill(DEEP, there(b, DUCKS, 1.4, 0.3));
    fx.dust(from, 58.0, seg(b, DARTS, DARTS + 0.7), p.sn.into());
    if (DARTS..0.1).contains(&b) {
        let to = hideout(s, foe, 0.0);
        let u = |b: f64| ei(seg(b, DARTS, 0.0));
        let line: Vec<P3> = (0..=7)
            .map(|i| darts(up(from, MID), to, u(b - 0.03 * f64::from(7 - i))))
            .collect();
        fx.trail(&line, 56.0, TEAL, 0.8 * (1.0 - seg(b, 0.0, 0.1)));
    }
    if let Some(u) = after(b, 0.0, 0.6) {
        // hush: it is gone
        let at = hideout(s, foe, 0.0);
        fx.ring3(at, 44.0 + 40.0 * eo(u), 9.0 * (1.0 - u), MINT, 1.0 - u);
    }
}

/// Where it frightens that one, in the beats of what stays.
fn boo(it: &Stay) -> Option<&Told> {
    it.all("boo").next()
}

/// Which way the one before it looks, right (1) or left (-1): slowly while it waits, and all round on its own turn.
fn looks(it: &Stay, b: f64) -> f64 {
    let end = boo(it).map_or(it.goes, |t| t.b);
    let stops = 1.0 - seg(b, end - 0.55, end - 0.3);
    match it.all("sneaks").filter(|t| b >= t.b).last() {
        Some(t) => -wave(b - t.b) * stops,
        None => 0.7 * wave(0.25 * b) * seg(b, 0.3, 1.0) * stops,
    }
}

/// How far it has come up behind that one, 0 to 1.
fn looms(it: &Stay, b: f64) -> f64 {
    boo(it).map_or(0.0, |t| ei(seg(b, t.b - 0.9, t.b - 0.1)))
}

fn hiding(s: &Scene, it: &Stay, b: f64) -> Body {
    let Some(&on) = it.came.who.first() else {
        return Body::SAME;
    };
    let mid = s.mid(it.by);
    let place = |at: P3| (at.0 - mid.0, at.1 - mid.1, at.2 - mid.2);
    let end = boo(it).map_or(it.goes, |t| t.b);
    if b >= end {
        let since = b - end;
        let back = seg(since, 0.42, 0.85);
        if back >= 1.0 {
            return Body::SAME;
        }
        if boo(it).is_none() {
            // (that one is out: it stands there as if nothing had happened)
            let k = 1.0 - eo(seg(since, 0.0, 0.4));
            let by = place(hideout(s, on, 0.0));
            return Body {
                by: (k * by.0, k * by.1, k * by.2),
                ..Body::SAME
            };
        }
        // up it jumps, twice as big
        let big = spring(seg(since, 0.0, 0.25)) * (1.0 - ei(back));
        let shakes = 5.0 * wave(5.0 * since) * (1.0 - back);
        return Body {
            by: (shakes, -6.0 * big, 44.0 * big),
            scale: 1.0 + 0.75 * big,
            glow: 0.35 * (1.0 - seg(since, 0.0, 0.2)),
            ring: back,
            bar: back,
            ..Body::SAME
        };
    }
    let (looms, look) = (looms(it, b), looks(it, b));
    let at = hideout(s, on, -look);
    Body {
        by: place(moved(at, (0.0, 0.0, 30.0 * looms))),
        scale: 1.0 + 0.16 * looms,
        roll: -13.0 * look,
        tint: SHADE,
        ring: 0.0,
        bar: 0.0,
        ..Body::SAME
    }
}

/// The one before it looks round and round, and never the right way; then it is white as chalk and stiff as a board.
fn followed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let look = looks(it, b);
    let Some(t) = boo(it).filter(|t| b >= t.b) else {
        let shivers = boo(it).map_or(0.0, |t| there(b, t.b - 0.45, t.b, 0.1));
        return Body {
            turn: 58.0 * look,
            by: (7.0 * look + 2.5 * wave(9.0 * b) * shivers, 0.0, 0.0),
            ..Body::SAME
        };
    };
    let since = b - t.b;
    if since < 0.06 || scared_out(s, who) {
        Body {
            glow: 0.8 * (1.0 - seg(since, 0.06, 0.4)),
            ..Body::SAME
        }
    } else if since < STANDS_UP {
        Body {
            hidden: true,
            ring: 0.6,
            ..Body::SAME
        }
    } else {
        let lands = hop(since, STANDS_UP, STANDS_UP + 0.4);
        Body {
            squash: (1.0 + 0.16 * lands, 1.0 - 0.18 * lands),
            ..Body::SAME
        }
    }
}

/// Whether the fright was the last thing that happened to it: then its ball flies off the stage, and there is no board.
fn scared_out(s: &Scene, who: usize) -> bool {
    s.health(who).0 <= 0.0
}

/// In beats after the fright: when it begins to fall, when it hits the boards, when it begins to get up, and when it is
/// itself again.
const TOPPLES: f64 = 0.38;
const THUD: f64 = 0.78;
const RISES: f64 = 1.15;
const STANDS_UP: f64 = 1.45;

fn lurks(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let end = boo(it).map_or(it.goes, |t| t.b);
    // the dashed line where it stood
    if let Some(&from) = it.came.sq.first() {
        let shows = there(b, -0.1, end, 0.25);
        dashed(fx, up(s.at(from), MID), shows, 0.12 * b);
    }
    if b >= 0.0 && b < end {
        // only its rim still shows
        let at = hideout(s, on, -looks(it, b));
        let lifts = 30.0 * looms(it, b);
        let grows = 1.0 + 0.16 * looms(it, b);
        let at = moved(at, (0.0, 6.0, lifts));
        let on = seg(b, 0.0, 0.2);
        fx.arc3(
            at,
            (MID - 1.0) * grows,
            1.1 * dmath::PI,
            1.9 * dmath::PI,
            13.0,
            TEAL,
            on,
        );
        fx.glow(
            moved(at, (0.0, -10.0, 20.0)),
            60.0,
            TEAL,
            0.35 * on + 0.4 * looms(it, b),
        );
    }
    // it looks for it with a torch
    if let Some(t) = it.all("sneaks").filter(|t| t.n > 0.0 && b >= t.b).last() {
        torch(fx, s, on, looks(it, b), there(b, t.b, end - 0.25, 0.2));
    }
    if let Some(t) = boo(it) {
        let foot = t.sq.first().map_or(s.foot(on), |&q| s.at(q));
        frightens(fx, s, (on, foot), b - t.b, it.id);
    }
}

/// A dashed line round where a ball was.
fn dashed(fx: &mut Fx, at: P3, shows: f64, turns: f64) {
    if shows <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for i in 0..9 {
        let a = (f64::from(i) + turns) * dmath::TAU / 9.0;
        let on = |a: f64| (MID * dmath::cos(a), MID * dmath::sin(a));
        t.rod(on(a), on(a + 0.38), 4.6 * shows, MINT).flat();
    }
    fx.tool(t);
}

/// The light of its torch goes over the boards before it.
fn torch(fx: &mut Fx, s: &Scene, on: usize, look: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    let foot = s.foot(on);
    let way = 0.5 * dmath::PI - 1.15 * look;
    let near = |a: f64| polar(polar(foot, way, 40.0), way + a, 14.0);
    let mut pts = vec![near(-1.5), near(1.5)];
    for i in 0..=8 {
        let a = lerp(0.4, -0.4, f64::from(i) / 8.0);
        pts.push(polar(foot, way + a, 232.0 - 60.0 * a.abs()));
    }
    fx.light().poly(&pts, TORCH, 0.28 * k);
    fx.pool(polar(foot, way, 176.0), 74.0, TORCH, 0.45 * k);
    let hand = up(polar(foot, way, 44.0), 40.0);
    let mut t = Tool::sized(Place::along(hand, way), k);
    t.rod((-20.0, 0.0), (12.0, 0.0), 7.5, COAL)
        .slab(&[(10.0, -8.0), (24.0, -14.0), (24.0, 14.0), (10.0, 8.0)], COAL)
        .slab(
            &[(24.0, -12.0), (30.0, -11.0), (30.0, 11.0), (24.0, 12.0)],
            [255.0, 250.0, 214.0],
        )
        .hot();
    fx.tool(t);
}

/// A star with as many points as it likes, no two alike.
fn jagged(at: P3, r: f64, roll: f64, seed: u32) -> (Place, Vec<(f64, f64)>) {
    const N: u32 = 13;
    let pts = (0..2 * N).map(|i| {
        let a = f64::from(i) * dmath::PI / f64::from(N) + 0.12 * (dice(seed, i.into()) - 0.5);
        let r = r * if i % 2 == 0 {
            0.8 + 0.34 * dice(seed, 90 + u64::from(i))
        } else {
            0.52
        };
        (r * dmath::cos(a), r * dmath::sin(a))
    });
    (Place::facing(at, roll), pts.collect())
}

/// One terrible chord right behind it, `b` beats ago: it turns white, and over it goes.
fn frightens(fx: &mut Fx, s: &Scene, (on, foot): (usize, (f64, f64)), b: f64, seed: u32) {
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    // (behind both of them)
    let from = behind((foot.0, foot.1 - 20.0, 78.0), 190.0);
    let shows = eo(seg(b, 0.0, 0.1)) * (1.0 - ei(seg(b, 0.42, 0.62)));
    if shows > 0.0 {
        // (it jumps to another shape all the time)
        let shape = seed * 3 + (b * 8.0).floor() as u32;
        for (k, (r, col)) in [(150.0, SHRILL), (112.0, ACID), (78.0, INK)].into_iter().enumerate() {
            let at = moved(from, (0.0, 3.0 * k as f64, 0.0));
            let (place, pts) = jagged(at, r * shows, 0.2 * wave(2.0 * b + 0.3 * k as f64), shape + k as u32);
            let mut t = Tool::new(place);
            t.slab(&pts, col).flat();
            fx.tool(t);
        }
        let mut wall = fx.lamps();
        wall.fill(SHRILL, 0.9 * shows);
        for (dy, col) in [(0.12, INK), (0.0, ACID)] {
            let at = |i: i32| (0.62 * f64::from(i), if i % 2 == 0 { 0.6 } else { -0.6 } - dy);
            for i in -10..10 {
                wall.line(at(i), at(i + 1), 0.24, col, shows);
            }
        }
    }
    fx.blow(up(foot, MID), None, ACID, 1.3, age, seed.into());
    for i in 0..5u32 {
        let Some(u) = after(b, 0.02 * f64::from(i), 0.8) else {
            continue;
        };
        let way = -0.5 * dmath::PI + 0.62 * (f64::from(i) - 2.0);
        let far = 60.0 + 130.0 * eo(u);
        let at = (
            foot.0 + far * dmath::cos(way),
            foot.1 + 10.0,
            70.0 - 0.8 * far * dmath::sin(way),
        );
        let col = if i % 2 == 0 { ACID } else { SHRILL };
        fx.note(at, 38.0 * (1.0 - ei(u)), col, 0.9 * wave(1.5 * u + 0.2 * f64::from(i)));
    }
    // white as chalk, stiff as a board, and over it goes
    if !(0.06..STANDS_UP).contains(&b) || scared_out(s, on) {
        return;
    }
    let stiff = spring(seg(b, 0.06, 0.24)) * (1.0 - ei(seg(b, RISES + 0.1, STANDS_UP)));
    let side = if foot.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    };
    let rings = 0.09 * dmath::exp(-6.0 * (b - THUD).max(0.0)) * wave(3.0 * (b - THUD).max(0.0)).abs();
    let down = ei(seg(b, TOPPLES, THUD)) - rings - ei(seg(b, RISES, STANDS_UP));
    let lean = 0.5 * dmath::PI * down.max(0.0) * side;
    let shakes = 0.05 * wave(8.0 * b) * (1.0 - seg(b, 0.2, TOPPLES));
    let (wide, high) = (1.0 - 0.42 * stiff, 1.0 + 0.36 * stiff);
    let page = Place::facing(up(foot, 0.0), lean + shakes);
    // (it stands on its lower end, and lies on its side)
    let lies = wide * MID * down.max(0.0);
    let mid = page.point((0.0, high * MID));
    let mid = (mid.0, mid.1 - 0.7 * lies, mid.2 + 0.7 * lies);
    fx.card(
        Card::paper(on, page.moved(mid))
            .squash(wide, high)
            .edge([226.0, 232.0, 244.0], 5.0),
    );
    let falls = page.point((0.0, 1.6 * MID));
    fx.dust((falls.0, falls.1), 74.0, seg(b, THUD, THUD + 0.7), seed.into());
    fx.shock((falls.0, falls.1), 96.0, seg(b, THUD, THUD + 0.4), WHITE);
}

// ---- MELODY AT LAST

/// In the beats of the move: the tune begins and the chair pops up, the tune stops and all of them jump, and the chair folds
/// up again.
const TUNE: f64 = -2.0;
const STOPS: f64 = -0.4;
const FOLDS: f64 = 1.15;
/// How high the cushion is, how far from the chair they run, and how often they go round it.
const CUSHION: f64 = 50.0;
const TRACK: f64 = 100.0;
const ROUNDS: f64 = 2.0;
const RAINBOW: [V3; 6] = [
    [255.0, 76.0, 92.0],
    [255.0, 156.0, 40.0],
    [255.0, 232.0, 80.0],
    [92.0, 232.0, 116.0],
    [80.0, 186.0, 255.0],
    [214.0, 118.0, 255.0],
];

/// What is told of the chair, and where it stands.
fn the_chair<'t>(s: &Scene, p: &'t Played) -> Option<(&'t Told, (f64, f64))> {
    let t = p.told("chair")?;
    Some((t, s.at(*t.sq.first()?)))
}

/// Where fighter `who` ends its run: the Viola where it stood, the others round the chair.
fn runs_to(s: &Scene, p: &Played, t: &Told, who: usize) -> Option<(f64, f64)> {
    if who == p.who {
        return Some(s.at(p.at));
    }
    let i = t.who.iter().position(|&v| v == who)?;
    t.sq.get(i + 1).map(|&q| s.at(q))
}

/// Round and round the chair to floor point `to`, at beat `b`: all of them at the same pace, so nobody ever gets nearer to
/// the next one.
fn round_it(chair: (f64, f64), to: (f64, f64), b: f64) -> (f64, f64) {
    let u = seg(b, TUNE, STOPS);
    let left = ROUNDS * (1.0 - u * lerp(0.7, 1.0, u));
    let r = lerp(TRACK, dist(chair, to), ei(seg(b, STOPS - 0.25, STOPS)));
    polar(chair, angle(chair, to) - dmath::TAU * left, r)
}

/// The Viola runs ahead, plays, and jumps on the chair; the others run after it and sit down on nothing.
fn runs_round(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((t, chair)) = the_chair(s, p) else {
        return Body::SAME;
    };
    let Some(to) = runs_to(s, p, t, who) else {
        return Body::SAME;
    };
    if b < TUNE {
        return Body::SAME;
    }
    if b < STOPS {
        let (own, on) = (s.foot(who), round_it(chair, to, b));
        let k = seg(b, TUNE, TUNE + 0.6);
        let k = k * k * (3.0 - 2.0 * k);
        // (over whoever stands in the way)
        let runs = |v: usize| v == p.who || t.who.contains(&v);
        let near = s.nearest(on, 90.0, runs);
        let over = near.map_or(0.0, |v| eo(1.0 - dist(on, s.foot(v)) / 90.0));
        let steps = wave(1.5 * b).abs();
        return Body {
            by: (k * (on.0 - own.0), k * (on.1 - own.1), k * (12.0 * steps + 90.0 * over)),
            roll: -16.0 * k * dmath::sin(angle(chair, on)),
            squash: (1.0 - 0.07 * steps * k, 1.0 + 0.07 * steps * k),
            bar: 1.0 - k,
            ..Body::SAME
        };
    }
    let bar = seg(b, STOPS, -0.1);
    if who == p.who {
        let (sits, off) = (hop(b, -0.05, 0.24), seg(b, FOLDS, FOLDS + 0.34));
        let high = CUSHION * seg(b, STOPS + 0.03, -0.04) * (1.0 - off);
        return Body {
            by: (0.0, 0.0, high + 34.0 * bump(off) - 7.0 * sits),
            squash: (1.0 + 0.16 * sits, 1.0 - 0.18 * sits),
            roll: 8.0 * wave(0.8 * b) * there(b, 0.2, FOLDS, 0.2),
            bar,
            ..Body::SAME
        };
    }
    let (way, jumps) = (angle(to, chair), seg(b, STOPS, 0.0));
    let far = 26.0 * eo(jumps) * (1.0 - seg(b, 0.6, 1.0));
    let flat = hop(b, -0.03, 0.32);
    let sits = seg(b, STOPS, -0.08) * (1.0 - ei(seg(b, 0.7, 1.05)));
    let side = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    Body {
        by: (
            far * dmath::cos(way),
            far * dmath::sin(way),
            78.0 * bump(jumps) + 16.0 * hop(b, 0.1, 0.36) + 12.0 * hop(b, 0.75, 1.05),
        ),
        roll: side * (30.0 * sits + 5.0 * wave(2.0 * b) * there(b, 0.3, 0.9, 0.2)),
        squash: (1.0 + 0.42 * flat, 1.0 - 0.46 * flat),
        bar,
        ..Body::SAME
    }
}

fn melody(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((t, chair)) = the_chair(s, p) else { return };
    let age = b * s.beat;
    party(fx, b);
    // all the lights go out with the tune, but for the one on the chair
    let dark = there(b, -0.08, 1.3, 0.12);
    if dark > 0.0 {
        let (x0, x1, d) = (s.geo.x0, s.geo.x1(), s.geo.depth());
        let all = [(x0, 0.0), (x1, 0.0), (x1, d), (x0, d)];
        fx.floor().poly(&all, INK, 0.56 * dark);
    }
    let lit = there(b, TUNE - 0.6, FOLDS + 0.35, 0.3);
    fx.pool(chair, 126.0, GOLD, (0.7 + 0.4 * dark) * lit);
    fx.light().disc(chair, 86.0, GOLD, 0.3 * dark);
    fx.light().ring(chair, 86.0, 5.0, [255.0, 244.0, 190.0], 0.8 * dark);
    track(fx, chair, b);
    // the chair
    let (pops, folds) = (seg(b, TUNE, TUNE + 0.5), seg(b, FOLDS + 0.06, FOLDS + 0.4));
    let size = spring(pops) * seg(b, TUNE, TUNE + 0.04) * (1.0 - ei(seg(folds, 0.5, 1.0)));
    gold_chair(
        fx,
        chair,
        size,
        1.0 - 0.94 * ei(seg(folds, 0.0, 0.7)),
        hop(b, -0.05, 0.3),
    );
    fx.dust(chair, 66.0, seg(b, TUNE, TUNE + 0.6), p.sn.into());
    fx.dust(chair, 66.0, seg(b, FOLDS + 0.3, FOLDS + 0.9), p.sn.into());
    for (at, n) in [(TUNE, 10), (-0.02, 14)] {
        fx.sparks(up(chair, 70.0), GOLD, n, (b - at) * s.beat, p.sn.into());
    }
    // round and round
    let goes = there(b, TUNE + 0.1, STOPS + 0.16, 0.16);
    if goes > 0.0 {
        for (i, v) in [p.who].into_iter().chain(t.who.iter().copied()).enumerate() {
            let line: Vec<P3> = (0..=8)
                .map(|k| s.mid_at(v, s.t - 0.03 * f64::from(8 - k) * s.beat))
                .collect();
            let col = if i == 0 { TEAL } else { RAINBOW[(2 * i - 2) % 6] };
            fx.trail(&line, 50.0, col, 0.5 * goes);
        }
        // its bow goes to and fro over the strings
        let (x, y, h) = s.mid(p.who);
        let hand = |k: f64| {
            (
                x + 62.0 + 26.0 * wave(1.5 * b) - 118.0 * k,
                y + 34.0,
                h - 16.0 + 46.0 * k,
            )
        };
        bow(fx, hand(0.0), hand(1.0), 1.0);
    }
    tune(fx, s, p, chair, b);
    // thud, thud, thud
    for (i, &v) in t.who.iter().enumerate() {
        let (foot, seed) = (s.foot(v), p.sn + 17 * i as u32);
        fx.blow(up(foot, 18.0), None, GOLD, 1.25, age, seed.into());
        fx.shock(foot, 118.0, seg(b, 0.0, 0.5), WHITE);
        fx.dust(foot, 96.0, seg(b, 0.0, 0.9), seed.into());
        if let Some(u) = after(b, 0.0, 0.9) {
            stars_fly(fx, s, up(foot, 40.0), u, 5, seed);
        }
        dizzy(fx, s.top(v), 1.1 * b + 0.3 * i as f64, there(b, 0.2, 1.35, 0.16), GOLD);
    }
}

/// The wall changes its colour all the time while the tune plays, and goes out when it stops.
fn party(fx: &mut Fx, b: f64) {
    let on = there(b, TUNE - 0.4, 1.3, 0.2);
    if on <= 0.0 {
        return;
    }
    let at = 2.0 * (b - TUNE);
    let col = RAINBOW[(at.floor() as i64).rem_euclid(6) as usize];
    let plays = 1.0 - seg(b, STOPS, STOPS + 0.15);
    // (brightest right on the beat)
    let col = mix(col, INK, 0.3 + 0.3 * at.rem_euclid(1.0));
    fx.lamps().fill(mix([10.0, 8.0, 22.0], col, plays), on);
}

/// The way round the chair, with arrows that run along it.
fn track(fx: &mut Fx, chair: (f64, f64), b: f64) {
    let on = there(b, TUNE, 0.0, 0.25);
    if on <= 0.0 {
        return;
    }
    fx.floor().ring(chair, TRACK, 46.0, INK, 0.34 * on);
    fx.light().ring(chair, TRACK + 24.0, 5.0, GOLD, 0.8 * on);
    fx.light().ring(chair, TRACK - 24.0, 5.0, GOLD, 0.8 * on);
    let run = dmath::TAU * 0.9 * b.min(STOPS);
    for i in 0..8 {
        let a = run + f64::from(i) * dmath::TAU / 8.0;
        let tip = polar(chair, a + 0.12, TRACK);
        for r in [TRACK - 15.0, TRACK + 15.0] {
            fx.light().line(polar(chair, a - 0.08, r), tip, 8.0, GOLD, on);
        }
    }
}

/// The notes of the tune fly round the chair behind the Viola. When it stops they hang there grey, and drop.
fn tune(fx: &mut Fx, s: &Scene, p: &Played, chair: (f64, f64), b: f64) {
    for i in 0..10u32 {
        let n = f64::from(i);
        let born = TUNE + 0.12 + 0.148 * n;
        if !(born..1.0).contains(&b) {
            continue;
        }
        let old = b.min(STOPS) - born;
        let from = round_it(chair, s.at(p.at), born);
        let way = angle(chair, from) + 2.4 * old;
        let foot = polar(chair, way, TRACK + 26.0 * old);
        let (stops, falls) = (seg(b, STOPS, STOPS + 0.2), ei(seg(b, 0.02 * n - 0.04, 0.02 * n + 0.26)));
        let high = 92.0 + 58.0 * eo(old.min(1.0)) + 9.0 * wave(b.min(STOPS) + 0.3 * n);
        let high = high.min(headroom(s, up(foot, 100.0)) - 24.0);
        let lands = 7.0 * hop(b, 0.02 * n + 0.26, 0.02 * n + 0.42);
        let at = up(foot, lerp(high, 15.0, falls) + lands);
        let size = 42.0 * spring(seg(b, born, born + 0.35)) * (1.0 - seg(b, 0.62, 0.84));
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let tilt = lerp(0.24 * wave(1.5 * b.min(STOPS) + 0.2 * n), 1.45 * side, falls);
        fx.note(
            at,
            size,
            mix(RAINBOW[(i % 6) as usize], [126.0, 126.0, 146.0], 0.85 * stops),
            tilt,
        );
    }
}

/// A small gold chair with a red cushion on floor point `at`: `size` of its size, folded down to `high` of its height, and
/// `sat` on, 0 to 1.
fn gold_chair(fx: &mut Fx, at: (f64, f64), size: f64, high: f64, sat: f64) {
    if size <= 0.04 {
        return;
    }
    const LIGHT: V3 = [255.0, 224.0, 104.0];
    const FRONT: V3 = [246.0, 186.0, 52.0];
    const SIDE: V3 = [190.0, 124.0, 30.0];
    const RED: [V3; 3] = [[232.0, 52.0, 70.0], [190.0, 30.0, 54.0], [142.0, 18.0, 44.0]];
    // (turned a little, so that one sees what it is)
    let (c, d) = (dmath::cos(0.3), dmath::sin(0.3));
    let on = |x: f64, y: f64, h: f64| {
        let (x, y) = (size * x, size * y);
        (at.0 + x * c - y * d, at.1 + x * d + y * c, size * high * h + 1.0)
    };
    let mut t = Tool::new(Place::facing(up(at, 0.4 * CUSHION), 0.0));
    let mut block = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), (h0, h1): (f64, f64), [top, front, side]: [V3; 3]| {
        t.side(&[on(x1, y0, h0), on(x1, y1, h0), on(x1, y1, h1), on(x1, y0, h1)], side)
            .side(&[on(x0, y1, h0), on(x1, y1, h0), on(x1, y1, h1), on(x0, y1, h1)], front)
            .side(&[on(x0, y0, h1), on(x1, y0, h1), on(x1, y1, h1), on(x0, y1, h1)], top);
    };
    let gold = [LIGHT, FRONT, SIDE];
    let seat = CUSHION - 10.0 - 4.0 * sat;
    // its back legs, its back, its front legs, the seat and the cushion
    for x in [-30.0, 30.0] {
        block((x - 5.0, x + 5.0), (-32.0, -23.0), (0.0, seat), gold);
        block((x - 5.0, x + 5.0), (-34.0, -27.0), (seat, 134.0), gold);
        block((x - 8.0, x + 8.0), (-37.0, -24.0), (134.0, 146.0), gold);
    }
    block((-25.0, 25.0), (-33.0, -28.0), (70.0, 128.0), gold);
    block((-18.0, 18.0), (-28.0, -27.0), (77.0, 121.0), RED);
    block((-13.0, 13.0), (-34.0, -27.0), (128.0, 140.0), gold);
    for x in [-30.0, 30.0] {
        block((x - 5.0, x + 5.0), (22.0, 31.0), (0.0, seat), gold);
    }
    block((-37.0, 37.0), (-33.0, 33.0), (seat - 9.0, seat), gold);
    block((-31.0, 31.0), (-26.0, 28.0), (seat, seat + 10.0 - 5.0 * sat), RED);
    fx.tool(t);
}

// ---- VIOLA JOKE

/// In the beats of the move: the door drops and lands, somebody knocks twice, the handle goes down, the door flies open, and
/// it falls over.
const DROPS: f64 = -3.28;
const LANDS: f64 = -3.0;
const KNOCKS: [f64; 2] = [-2.0, -1.0];
const HANDLE: f64 = -0.6;
const OPENS: f64 = -0.2;
const OVER: f64 = 1.12;
/// As in the rules: how long the violas take from one square to the next, in beats.
const PACE: f64 = 0.14;
/// How many there are, and when the last but one comes out. (The last one is late, as always.)
const SECTION: u32 = 12;
const ALL_OUT: f64 = 0.42;
const LATE: f64 = 0.7;
const LAMPLIGHT: V3 = [255.0, 226.0, 128.0];

/// Where all of it happens, on the floor.
struct Joke {
    /// Under the door, under who opens it, and the middle of the last square of the row.
    door: (f64, f64),
    at: (f64, f64),
    end: (f64, f64),
    /// Who opens it, and which way they run.
    foe: usize,
    way: f64,
}

fn the_joke(s: &Scene, p: &Played) -> Option<Joke> {
    let t = p.told("door")?;
    let (door, at) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
    Some(Joke {
        door,
        at,
        end: s.at(*t.sq.last()?),
        foe: *t.who.first()?,
        way: angle(door, at),
    })
}

impl Joke {
    /// How many squares from the one who opens the door fighter `who` stands on the violas' way; none if it doesn't.
    fn on_its_way(&self, s: &Scene, who: usize) -> Option<f64> {
        let foot = s.foot(who);
        let (far, long) = (dist(self.at, foot), dist(self.at, self.end));
        let on = polar(self.at, self.way, far);
        (far > 50.0 && far < long + 30.0 && dist(on, foot) < 40.0).then_some(far / 100.0)
    }
}

/// Who opens the door is run flat, and gets up only to be run over by the last one; all others in the row fly up.
fn run_over(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(j) = the_joke(s, p) else {
        return Body::SAME;
    };
    let (dx, dy) = (dmath::cos(j.way), dmath::sin(j.way));
    if who == p.who && j.on_its_way(s, who).is_none() {
        // it can hardly keep from laughing, and then it can't any more
        let (holds, laughs) = (there(b, HANDLE - 0.3, -0.06, 0.25), there(b, 0.04, 1.6, 0.2));
        let ha = wave(1.75 * b).abs() * laughs;
        return Body {
            by: (2.0 * wave(9.0 * b) * holds, 0.0, 22.0 * ha),
            squash: (1.0 + 0.1 * holds - 0.08 * ha, 1.0 - 0.15 * holds + 0.12 * ha),
            roll: 13.0 * wave(0.875 * b) * laughs,
            ..Body::SAME
        };
    }
    if who != j.foe {
        let Some(k) = j.on_its_way(s, who) else {
            return Body::SAME;
        };
        let at = PACE * k;
        if s.ring(who) != s.ring(j.foe) {
            // (a friend jumps over them)
            return Body::up(76.0 * hop(b, at - 0.12, at + 0.5));
        }
        let (flies, lands) = (hop(b, at, at + 0.66), hop(b, at + 0.64, at + 0.9));
        let side = if dx < -0.1 { -1.0 } else { 1.0 };
        return Body {
            by: (0.0, 0.0, 92.0 * flies),
            roll: 360.0 * side * eo(seg(b, at, at + 0.66)),
            squash: (1.0 + 0.2 * lands, 1.0 - 0.24 * lands),
            ..Body::SAME
        };
    }
    if b < 0.0 {
        let starts = hop(b, LANDS - 0.02, LANDS + 0.34);
        let hops: f64 = KNOCKS.iter().map(|&k| hop(b, k, k + 0.32)).sum();
        // it turns to the door and goes up to it
        let goes = seg(b, KNOCKS[0] + 0.3, KNOCKS[0] + 0.6) * (1.0 - seg(b, OPENS, -0.06));
        let opens = seg(b, HANDLE - 0.2, HANDLE) * (1.0 - seg(b, OPENS, -0.06));
        let gasps = seg(b, OPENS, -0.06);
        let near = 7.0 * goes + 12.0 * opens;
        return Body {
            by: (-near * dx, -near * dy, 20.0 * starts + 13.0 * hops),
            turn: 34.0 * goes * if dx > 0.1 { -1.0 } else { 1.0 },
            roll: -dx * (5.0 * goes + 9.0 * opens),
            squash: (1.0 - 0.16 * gasps, 1.0 + 0.2 * gasps),
            ..Body::SAME
        };
    }
    // (the last one is over it at the beat LATE + PACE)
    let up_again = 0.5 * ei(seg(b, ALL_OUT + 0.16, LATE + PACE - 0.03));
    let round = if b < LATE + PACE {
        up_again
    } else {
        spring(seg(b, LATE + PACE + 0.1, LATE + PACE + 0.5))
    };
    let shakes = 0.05 * wave(7.0 * b) * (1.0 - seg(b, ALL_OUT, ALL_OUT + 0.15));
    let far = 9.0 * (1.0 - round) * seg(b, 0.0, 0.06);
    Body {
        by: (far * dx, far * dy, 24.0 * hop(b, LATE + PACE + 0.1, LATE + PACE + 0.42)),
        squash: (1.0 + 0.52 * (1.0 - round), 1.0 - (0.72 + shakes) * (1.0 - round)),
        ..Body::SAME
    }
}

fn joke(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(j) = the_joke(s, p) else { return };
    let (seed, age) = (p.sn, b * s.beat);
    let knocks: f64 = KNOCKS.iter().map(|&k| hop(b, k - 0.02, k + 0.3)).sum();
    let light = seg(b, OPENS, OPENS + 0.1) * (1.0 - seg(b, OVER - 0.2, OVER + 0.1));
    // the wall holds its breath, and then it is all violas
    let mut wall = fx.lamps();
    wall.fill([58.0, 12.0, 38.0], there(b, LANDS - 0.1, 0.0, 0.2));
    wall.fill([214.0, 46.0, 60.0], 0.8 * knocks);
    let beats = 0.5 + 0.5 * wave(4.0 * b);
    wall.fill(mix(TEAL, MINT, 0.4 * beats), there(b, OPENS, 1.1, 0.1));
    // their light falls out of the door
    fx.pool(polar(j.door, j.way, 30.0), 130.0, LAMPLIGHT, 0.9 * light);
    fx.pool(polar(j.door, j.way, 130.0), 100.0, LAMPLIGHT, 0.6 * light);
    // thump, knock, knock
    fx.dust(j.door, 92.0, seg(b, LANDS, LANDS + 0.8), seed.into());
    fx.shock(j.door, 124.0, seg(b, LANDS, LANDS + 0.45), SMOKE);
    let fits = (headroom(s, up(j.door, 100.0)) / 206.0).clamp(0.66, 1.0);
    for k in KNOCKS {
        if let Some(u) = after(b, k, 0.42) {
            knock_marks(fx, up(j.door, 80.0 * fits), 98.0 * fits, u);
        }
    }
    let lands = hop(b, LANDS - 0.01, LANDS + 0.3);
    let falls = seg(b, OVER, OVER + 0.26);
    let bounce = 0.12 * hop(b, OVER + 0.26, OVER + 0.44);
    front_door(
        fx,
        &j,
        &Door {
            size: fits * seg(b, DROPS, DROPS + 0.04) * (1.0 - ei(seg(b, OVER + 0.44, OVER + 0.66))),
            lift: 330.0 * (1.0 - ei(seg(b, DROPS, LANDS))),
            squash: (1.0 + 0.14 * lands, 1.0 - 0.2 * lands + 0.03 * knocks),
            leans: 0.045 * wave(5.0 * b) * knocks,
            opens: 0.14 * knocks + 2.6 * spring(seg(b, OPENS, OPENS + 0.55)),
            handle: ei(seg(b, HANDLE, HANDLE + 0.22)),
            tips: 1.5 * ei(falls) - bounce,
            light: light.max(0.25 * there(b, LANDS, OPENS, 0.2)),
        },
        b,
    );
    fx.dust(
        polar(j.door, facing(j.way), -96.0),
        84.0,
        seg(b, OVER + 0.24, OVER + 0.9),
        seed.into(),
    );
    fx.glow(up(j.door, 80.0 * fits), 110.0, LAMPLIGHT, 0.6 * light);
    // and out they come
    for i in 0..SECTION {
        little_viola(fx, (p.who, &j), i, b, seed);
    }
    let n = (dist(j.at, j.end) / 100.0).round() as u32;
    let long_x = dmath::cos(j.way).abs();
    for k in 0..=n {
        let (at, on) = (PACE * f64::from(k), polar(j.at, j.way, 100.0 * f64::from(k)));
        fx.dust(on, 72.0, seg(b, at, at + 0.7), (seed + k).into());
        // small footprints
        let shows = 0.6 * seg(b, at + 0.05, at + 0.1) * (1.0 - seg(b, 1.3, 1.9));
        for f in 0..6u32 {
            let d = |m: u64| dice(seed + 31 * k, 2 * u64::from(f) + m) - 0.5;
            let on = polar(polar(on, j.way, 90.0 * d(0)), j.way + 0.5 * dmath::PI, 66.0 * d(1));
            fx.floor()
                .ellipse(on, 4.0 + 4.0 * long_x, 7.0 - 3.0 * long_x, INK, shows);
        }
    }
    let hit = up(j.at, 26.0);
    fx.blow(hit, Some(j.way), GOLD, 1.8, age, seed.into());
    fx.shock(j.at, 150.0, seg(b, 0.0, 0.5), WHITE);
    dizzy(fx, s.top(j.foe), 1.1 * b, there(b, LATE + PACE + 0.2, 1.9, 0.16), GOLD);
    // whoever else stands in the row
    for h in p.blows.iter().filter(|h| h.who != j.foe) {
        let Some(k) = j.on_its_way(s, h.who) else { continue };
        let at = PACE * k;
        let foot = s.foot(h.who);
        fx.blow(
            up(foot, 40.0),
            Some(j.way),
            TEAL,
            1.15,
            (b - at) * s.beat,
            (seed + 7).into(),
        );
        fx.shock(foot, 100.0, seg(b, at, at + 0.4), MINT);
    }
}

/// Short white lines round the upper half of what is knocked on: `on` is its middle, `r` how far they are from that.
fn knock_marks(fx: &mut Fx, on: P3, r: f64, u: f64) {
    let mut t = Tool::new(Place::facing(on, 0.0));
    for i in 0..6 {
        let a = dmath::PI * (0.5 + 0.17 * (f64::from(i) - 2.5));
        let at = |r: f64| (r * dmath::cos(a), r * dmath::sin(a));
        let from = r + 22.0 * eo(u);
        t.rod(at(from), at(from + 30.0 * (1.0 - u)), 6.5 * (1.0 - u), WHITE)
            .flat();
    }
    fx.tool(t);
}

/// Which way the door looks when they run out of it `way`: down the row, but half round to who looks on.
fn facing(way: f64) -> f64 {
    let (dx, dy) = (dmath::cos(way), dmath::sin(way));
    if dx > 0.5 {
        0.92
    } else if dx < -0.5 {
        dmath::PI - 0.92
    } else {
        way - 0.22 * dy
    }
}

/// How the door stands there.
struct Door {
    size: f64,
    /// How high it still hangs.
    lift: f64,
    squash: (f64, f64),
    /// To its side.
    leans: f64,
    /// How far it is open, in radians, and how far its handle is down, 0 to 1.
    opens: f64,
    handle: f64,
    /// How far it has fallen over, in radians.
    tips: f64,
    /// The light behind it, 0 to 1.
    light: f64,
}

/// A red front door in a white frame, with a light over it.
fn front_door(fx: &mut Fx, j: &Joke, now: &Door, b: f64) {
    if now.size <= 0.04 {
        return;
    }
    const FRAME: V3 = [250.0, 240.0, 218.0];
    const RIM: V3 = [188.0, 166.0, 146.0];
    const LEAF: V3 = [222.0, 38.0, 48.0];
    const INSIDE: V3 = [150.0, 22.0, 44.0];
    // its own ways: to its right, out of its front, up
    let yaw = facing(j.way);
    let (cn, sn) = (dmath::cos(yaw), dmath::sin(yaw));
    let (ct, st) = (dmath::cos(now.tips), dmath::sin(now.tips));
    let on = |x: f64, n: f64, h: f64| -> P3 {
        let (n, h) = (now.size * n, now.size * now.squash.1 * h);
        let x = now.size * now.squash.0 * x + now.leans * h;
        let (n, h) = (n * ct - h * st, h * ct + n * st);
        (
            j.door.0 + x * sn + n * cn,
            j.door.1 - x * cn + n * sn,
            (h + now.lift).max(0.5),
        )
    };
    let front = sn >= 0.0;
    let (near, far) = if front { (0.0, -14.0) } else { (-14.0, 0.0) };
    let arch = |r: f64| -> Vec<(f64, f64)> {
        let at = |i: i32| dmath::PI * f64::from(i) / 10.0;
        (0..=10)
            .map(|i| (-r * dmath::cos(at(i)), 140.0 + r * dmath::sin(at(i))))
            .collect()
    };
    let plate = |pts: &[(f64, f64)], n: f64| -> Vec<P3> { pts.iter().map(|&(x, h)| on(x, n, h)).collect() };
    let boxed = |x0: f64, x1: f64, h0: f64, h1: f64| [(x0, h0), (x1, h0), (x1, h1), (x0, h1)];
    let mut t = Tool::new(Place::facing((j.door.0, j.door.1 - 18.0, 4.0 + now.lift), 0.0));
    // its thick rim
    let line: Vec<(f64, f64)> = [(-57.0, 0.0)]
        .into_iter()
        .chain(arch(57.0))
        .chain([(57.0, 0.0)])
        .collect();
    for w in line.windows(2) {
        let ((x0, h0), (x1, h1)) = (w[0], w[1]);
        t.side(
            &[on(x0, near, h0), on(x1, near, h1), on(x1, far, h1), on(x0, far, h0)],
            RIM,
        );
    }
    // the light in it
    let glows = mix([74.0, 30.0, 58.0], LAMPLIGHT, now.light);
    t.side(&plate(&boxed(-43.0, 43.0, 0.0, 140.0), 0.5 * (near + far)), glows)
        .flat();
    let leaf = |t: &mut Tool| {
        let side = if cn >= 0.0 { 1.0 } else { -1.0 };
        let (c, d) = (dmath::cos(now.opens), dmath::sin(now.opens));
        // `w` from its hinges, `out` of its front
        let at = |w: f64, h: f64, out: f64| on(side * (43.0 - w * c + out * d), w * d + out * c, h);
        let looks = -side * d * cn + c * sn;
        let (own, out) = if looks >= 0.0 { (LEAF, 2.0) } else { (INSIDE, -2.0) };
        let quad = |w0: f64, w1: f64, h0: f64, h1: f64, k: f64| {
            [
                at(w0, h0, k * out),
                at(w1, h0, k * out),
                at(w1, h1, k * out),
                at(w0, h1, k * out),
            ]
        };
        t.side(&quad(0.0, 86.0, 1.0, 137.0, 0.0), own);
        if looks.abs() < 0.12 {
            return;
        }
        for (w0, w1) in [(11.0, 38.0), (48.0, 75.0)] {
            for (h0, h1) in [(12.0, 54.0), (80.0, 126.0)] {
                t.side(&quad(w0, w1, h0, h1, 1.0), mix(own, INK, 0.42))
                    .side(&quad(w0 + 4.0, w1 - 1.0, h0 + 1.0, h1 - 4.0, 1.2), mix(own, WHITE, 0.2));
            }
        }
        // the handle
        let (hc, hd) = (dmath::cos(0.95 * now.handle), dmath::sin(0.95 * now.handle));
        let grip = |l: f64, v: f64| at(77.0 - l * hc - v * hd, 68.0 - l * hd + v * hc, 1.6 * out);
        t.side(&quad(72.0, 82.0, 56.0, 80.0, 1.3), [206.0, 140.0, 36.0]).side(
            &[grip(-3.0, -4.0), grip(21.0, -4.0), grip(21.0, 4.0), grip(-3.0, 4.0)],
            [255.0, 236.0, 140.0],
        );
    };
    if !front {
        leaf(&mut t);
    }
    // the frame, and the round window over it with some heads behind the glass
    let mut band = arch(57.0);
    band.extend(arch(43.0).into_iter().rev());
    let half: Vec<(f64, f64)> = arch(43.0);
    t.side(
        &plate(&half, near),
        mix([120.0, 70.0, 70.0], LAMPLIGHT, 0.35 + 0.65 * now.light),
    )
    .flat();
    for (i, x) in [-22.0, 2.0, 24.0].into_iter().enumerate() {
        let h = 146.0 + 6.0 * wave(1.5 * b + 0.37 * i as f64).abs() + 4.0 * f64::from(i == 1);
        let head: Vec<(f64, f64)> = (0..8)
            .map(|k| f64::from(k) * dmath::TAU / 8.0)
            .map(|a| (x + 7.0 * dmath::cos(a), h + 9.0 + 7.0 * dmath::sin(a)))
            .collect();
        t.side(&plate(&boxed(x - 3.0, x + 3.0, 140.0, h + 8.0), near), DEEP)
            .flat();
        t.side(&plate(&head, near), DEEP).flat();
    }
    for a in [0.25, 0.5, 0.75] {
        let (c, d) = (dmath::cos(dmath::PI * a), dmath::sin(dmath::PI * a));
        let p = |r: f64, w: f64| (r * c - w * d, 140.0 + r * d + w * c);
        t.side(
            &plate(&[p(0.0, -2.5), p(44.0, -2.5), p(44.0, 2.5), p(0.0, 2.5)], near),
            FRAME,
        );
    }
    t.side(&plate(&band, near), FRAME)
        .side(&plate(&boxed(-57.0, -43.0, 0.0, 140.0), near), FRAME)
        .side(&plate(&boxed(43.0, 57.0, 0.0, 140.0), near), FRAME)
        .side(&plate(&boxed(-50.0, 50.0, 136.0, 143.0), near), FRAME);
    if front {
        // its doorstep
        let step = |x: f64, n: f64, h: f64| on(x, n, h);
        t.side(
            &[
                step(-60.0, 24.0, 0.0),
                step(60.0, 24.0, 0.0),
                step(60.0, 24.0, 9.0),
                step(-60.0, 24.0, 9.0),
            ],
            [120.0, 116.0, 136.0],
        )
        .side(
            &[
                step(-60.0, 0.0, 9.0),
                step(60.0, 0.0, 9.0),
                step(60.0, 24.0, 9.0),
                step(-60.0, 24.0, 9.0),
            ],
            [178.0, 176.0, 194.0],
        );
        leaf(&mut t);
    }
    fx.tool(t);
}

/// One of the section, a little viola on two legs: out of the door, over whoever opened it, down the row and off its end.
fn little_viola(fx: &mut Fx, (who, j): (usize, &Joke), i: u32, b: f64, seed: u32) {
    let last = i + 1 == SECTION;
    let d = |k: u64| dice(seed, 40 + 5 * u64::from(i) + k);
    let n = f64::from(i) / f64::from(SECTION - 2);
    let out = if last { LATE } else { ALL_OUT * n + 0.02 * d(0) } - if last { 0.0 } else { PACE };
    if b <= out {
        return;
    }
    let far = 100.0 * (b - out) / PACE;
    let ends = dist(j.door, j.end) + 66.0;
    let off = (far - ends).max(0.0);
    if off > 180.0 {
        return;
    }
    let lane = if last {
        0.0
    } else {
        27.0 * (f64::from(i * 2 % 3) - 1.0) + 12.0 * (d(1) - 0.5)
    };
    let foot = polar(j.door, j.way, far);
    let foot = polar(foot, j.way + 0.5 * dmath::PI, lane * seg(far, 0.0, 70.0));
    let run = far / 62.0 + d(2);
    // (up on who lies there, and off the end in a leap)
    let over = bump(seg(far, 45.0, 155.0));
    let h = 9.0 * wave(run).abs() + 24.0 * over + 0.95 * off - 0.0092 * off * off;
    let size = if last {
        0.66
    } else if i == 0 {
        1.16
    } else {
        0.9 + 0.14 * d(3)
    };
    let size = size * seg(far, 4.0, 40.0) * (1.0 - seg(off, 110.0, 180.0));
    let (dx, dy) = (dmath::cos(j.way), dmath::sin(j.way));
    viola_runs(fx, who, up(foot, h), (dx, dy), size, run);
}

/// A little viola that runs the way `(dx, dy)`, its feet at `at`: the instrument of fighter `who`, on two legs.
fn viola_runs(fx: &mut Fx, who: usize, at: P3, (dx, dy): (f64, f64), size: f64, run: f64) {
    if size <= 0.05 {
        return;
    }
    let page = Place::facing(at, 0.2 * dx + 0.09 * wave(run));
    let mut legs = Tool::sized(page.moved(behind(at, 4.0)), size);
    for k in 0..2 {
        let u = run + 0.5 * f64::from(k);
        let (step, lift) = (18.0 * wave(u), 11.0 * wave(u + 0.25).max(0.0));
        let side = if k == 0 { -7.0 } else { 7.0 };
        let foot = (side * (0.4 + 0.6 * dy.abs()) + step * dx, 3.5 + lift - 0.3 * step * dy);
        let knee = (0.5 * (side + foot.0) + 5.0 * dx, 0.5 * foot.1 + 9.0);
        legs.taper(&[(0.8 * side, 20.0), knee, foot], 3.6, 3.2, COAL)
            .rod(foot, (foot.0 + 6.0 * dx, foot.1), 4.4, HAIR);
    }
    fx.tool(legs);
    // (in its ball the instrument leans to the left, and it is brown)
    let mid = page.point((0.0, 44.0 * size));
    fx.card(
        Card::instrument(who, page.moved(mid))
            .size(size)
            .roll(0.75)
            .tint([0.4, 3.6, 4.4])
            .edge(MINT, 3.6),
    );
    // it looks where it runs
    if dy > -0.5 {
        let on = page.point((0.0, 29.0 * size));
        let mut eyes = Tool::sized(page.moved(behind(on, -4.0)), size);
        for x in [-5.6, 5.6] {
            eyes.dot((x + 2.0 * dx, 0.0), 5.0, WHITE).flat();
            eyes.dot((x + 3.8 * dx, -0.3), 2.6, INK).flat();
        }
        fx.tool(eyes);
    }
}
