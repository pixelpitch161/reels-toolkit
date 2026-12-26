//! STONE GUEST: a slab falls on somebody, and a hooded statue stands far away. Nobody ever sees it move: it is only nearer every
//! time, in the white flash of the big beat.

use bf_picture::dive::tricks::Card;

use super::super::prelude::*;
use super::{BLACK, MARBLE, MOSS, SHADE, SLATE, STONE, hewn};

/// In the beats of the move: the slab comes down, tips over, waits, and falls.
const COMES: f64 = -3.4;
const HANGS: f64 = -2.4;
const TIPS: f64 = -1.5;
const LEVEL: f64 = -1.0;
const FALLS: f64 = -0.13;
/// Half the slab's width, and how long it is.
const WIDE: f64 = 57.0;
const LONG: f64 = 196.0;

/// The four ways it stands, and one more with its arms closed.
#[derive(Clone, Copy, PartialEq)]
enum Pose {
    Folded,
    HeadUp,
    ArmOut,
    Bent,
    Closed,
}

/// The slab with its round top over `at`, its middle `h` high, tipped by `tip` from upright (0) to level (1): a gravestone with
/// the picture of the one it is for. `half` says which half of it there is, if it is broken (-1 or 1), and how far that is off.
fn gravestone(fx: &mut Fx, at: (f64, f64), h: f64, tip: f64, who: usize, size: f64, half: Option<(f64, f64)>) {
    let a = tip * dmath::PI / 2.0;
    let (sn, cs) = (dmath::sin(a), dmath::cos(a));
    let (side, off) = half.unwrap_or((0.0, 0.0));
    // (`u` to the right, `v` along it, `w` out of its face; a half that slides off leans over)
    let on = |u: f64, v: f64, w: f64| {
        let (u, v, w) = (u * size, v * size, w * size);
        let lean = 0.55 * off * u.abs() / WIDE;
        (
            at.0 + u + side * 60.0 * off,
            at.1 - v * sn + w * cs,
            h + v * cs + w * sn - 40.0 * lean,
        )
    };
    let round = |w: f64, grow: f64| -> Vec<P3> {
        let r = WIDE + grow;
        let top = 0.5 * LONG - WIDE;
        let mut pts = vec![(-r, -0.5 * LONG - grow), (-r, top)];
        pts.extend((1..8).map(|i| {
            let (u, v) = polar((0.0, top), dmath::PI - f64::from(i) * dmath::PI / 8.0, r);
            (u, v)
        }));
        pts.extend([(r, top), (r, -0.5 * LONG - grow)]);
        // (broken: only what is on its side of a crooked line)
        if side != 0.0 {
            pts.retain(|p| p.0 * side > 4.0);
            let crack = [
                (6.0, -0.5 * LONG - grow),
                (-9.0, -40.0),
                (8.0, -8.0),
                (-7.0, 30.0),
                (4.0, 0.5 * LONG + grow),
            ];
            if side > 0.0 {
                pts.extend(crack);
            } else {
                pts.extend(crack.into_iter().rev());
            }
        }
        pts.into_iter().map(|(u, v)| on(u, v, w)).collect()
    };
    let mut t = Tool::new(Place::facing((at.0, at.1, h - 14.0), 0.0));
    t.side(&round(-20.0, 0.0), SLATE);
    t.side(&round(-9.0, 0.0), SLATE);
    if side == 0.0 {
        hewn(&mut t, &round(0.0, 0.0), 8.0 * size, STONE);
        // a line cut all round its face, and two worn lines under the picture
        t.side(&round(0.5, -12.0), SHADE).flat();
        t.side(&round(1.0, -16.0), STONE).flat();
        for (v, w) in [(-52.0, 27.0), (-68.0, 19.0)] {
            t.side(
                &[on(-w, v, 1.5), on(-w, v + 6.0, 1.5), on(w, v + 6.0, 1.5), on(w, v, 1.5)],
                SLATE,
            )
            .flat();
        }
        // moss on its foot, and a crack from its edge
        for (u, v, r) in [
            (-46.0, -88.0, 13.0),
            (-30.0, -93.0, 10.0),
            (-52.0, -72.0, 9.0),
            (49.0, 38.0, 9.0),
        ] {
            let pts: Vec<P3> = (0..8)
                .map(|i| polar((u, v), f64::from(i) * dmath::TAU / 8.0, r))
                .map(|(u, v)| on(u, v, 2.0))
                .collect();
            t.side(&pts, MOSS);
        }
        for c in [
            [(57.0, 4.0), (40.0, -8.0), (43.0, -12.0), (57.0, -2.0)],
            [(42.0, -7.0), (36.0, -26.0), (39.0, -27.0), (45.0, -10.0)],
        ] {
            t.side(&c.map(|(u, v)| on(u, v, 2.0)), SLATE).flat();
        }
    } else {
        t.side(&round(0.0, 0.0), STONE);
        t.side(&round(1.0, -12.0), mix(STONE, MARBLE, 0.2));
    }
    fx.tool(t);
    if side == 0.0 {
        // (it lies a little nearer to us than the stone, whichever way that is tipped)
        let face = on(0.0, 20.0 * cs, 4.0);
        let place = Place {
            at: face,
            x: (1.0, 0.0, 0.0),
            y: (0.0, -sn, cs),
        };
        fx.card(Card::instrument(who, place).size(1.35 * size).tint([0.42, 0.45, 0.55]));
    }
}

pub fn slab(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let at = s.foot(foe);
    let seed = p.sn * 23 + 9;
    let room = headroom(s, up(at, 0.0));
    let size = (room / 300.0).clamp(0.66, 1.0);
    if (COMES..0.0).contains(&b) {
        let u = eo(seg(b, COMES, HANGS));
        let hangs = (room - 100.0 * size).clamp(140.0, 215.0);
        let tip = seg(b, TIPS, LEVEL);
        let tip = tip * tip * (3.0 - 2.0 * tip);
        let fall = seg(b, FALLS, 0.0);
        let h = lerp(hangs + 420.0 * (1.0 - u), 66.0, fall * fall);
        gravestone(fx, at, h + 7.0 * wave(0.5 * b) * (1.0 - tip), tip, foe, size, None);
        // its shadow
        let k = there(b, COMES, 0.2, 0.8);
        fx.floor().disc((at.0, at.1), 74.0 * size, [20.0, 12.0, 40.0], 0.4 * k);
        return;
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    if b < 1.0 {
        // it breaks in two over its head, and both halves slide off
        let off = ei(seg(b, 0.12, 0.6));
        let gone = seg(b, 0.6, 1.0);
        let h = lerp(66.0, 14.0, off) - 40.0 * ei(gone);
        for side in [-1.0, 1.0] {
            if gone < 0.9 {
                gravestone(fx, at, h, 1.0, foe, size, Some((side, off)));
            }
        }
    }
    fx.blow((at.0, at.1 + 34.0, 92.0), None, MARBLE, 1.2, age, seed.into());
    fx.shock(at, 190.0, seg(age, 0.0, 0.42), MARBLE);
    dusts(fx, at, seg(b, 0.0, 0.9), 100.0, seed);
}

fn dusts(fx: &mut Fx, at: (f64, f64), u: f64, r: f64, seed: u32) {
    for i in 0..10u32 {
        let way = (f64::from(i) + 0.5 * dice(seed, i.into())) * dmath::TAU / 10.0;
        let (x, y) = polar(at, way, r * (0.6 + 0.6 * eo(u)));
        fx.puff((x, y, 14.0 + 26.0 * u), 36.0, SMOKE, u, u64::from(seed + i));
    }
}

/// The statue on floor point `at`, looking to `side` (-1 left, 1 right). It is `lit` white all over in the flash it has jumped in.
fn statue(fx: &mut Fx, at: (f64, f64), side: f64, pose: Pose, size: f64, lit: bool) {
    let tone = |col: V3| if lit { WHITE } else { col };
    let (stone, shade, deep) = (tone(STONE), tone(SHADE), tone(SLATE));
    let mut t = Tool::sized(Place::facing((at.0, at.1, 0.0), 0.0), size);
    // (`k` turns what is drawn as if it looked to the right)
    let k = side;
    let m = |pts: &[(f64, f64)]| pts.iter().map(|&(u, v)| (k * u, v)).collect::<Vec<_>>();
    let bent = matches!(pose, Pose::Bent | Pose::Closed);
    // what it stands on
    t.slab(&[(-58.0, -4.0), (-58.0, 12.0), (58.0, 12.0), (58.0, -4.0)], tone(SLATE));
    t.slab(&[(-62.0, 9.0), (-62.0, 16.0), (62.0, 16.0), (62.0, 9.0)], shade);
    // the cloak, and the folds in it
    let robe = [
        (-52.0, 14.0),
        (-46.0, 60.0),
        (-37.0, 120.0),
        (-33.0, 152.0),
        (33.0, 152.0),
        (37.0, 120.0),
        (46.0, 60.0),
        (52.0, 14.0),
    ];
    t.slab(&robe, stone);
    t.slab(
        &m(&[
            (-52.0, 14.0),
            (-46.0, 60.0),
            (-37.0, 120.0),
            (-33.0, 150.0),
            (-18.0, 150.0),
            (-24.0, 70.0),
            (-28.0, 14.0),
        ]),
        shade,
    );
    for (u0, u1, w) in [(-10.0, -8.0, 5.0), (14.0, 9.0, 5.0), (33.0, 22.0, 4.0)] {
        t.slab(&m(&[(u0 - w, 14.0), (u1, 96.0), (u0 + w, 14.0)]), deep);
    }
    // the hood: how far its head hangs, and how far it leans over
    let (over, drop) = match pose {
        Pose::Folded => (6.0, 16.0),
        Pose::HeadUp | Pose::ArmOut => (2.0, 0.0),
        Pose::Bent | Pose::Closed => (0.0, 26.0),
    };
    let head = |u: f64, v: f64| (u + over, v - drop);
    let hood = [
        head(-40.0, 138.0),
        head(-37.0, 172.0),
        head(-22.0, 200.0),
        head(-2.0, 214.0),
        head(18.0, 202.0),
        head(34.0, 174.0),
        head(36.0, 138.0),
        head(16.0, 122.0),
        head(-20.0, 122.0),
    ];
    t.slab(&m(&hood), stone);
    t.slab(
        &m(&[
            head(-40.0, 138.0),
            head(-37.0, 172.0),
            head(-22.0, 200.0),
            head(-14.0, 176.0),
            head(-18.0, 140.0),
            head(-20.0, 122.0),
        ]),
        shade,
    );
    // black inside: a narrow slit while its head hangs, all of it once it looks up
    let (low, high, half) = match pose {
        Pose::Folded => (128.0, 158.0, 17.0),
        _ => (130.0, 190.0, 21.0),
    };
    let opening = |g: f64| {
        let mid = 0.5 * (low + high);
        (0..14)
            .map(|i| {
                let (u, v) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 14.0, 1.0);
                head(6.0 + (half + g) * u, mid + (0.5 * (high - low) + g) * v)
            })
            .collect::<Vec<_>>()
    };
    t.slab(&m(&opening(4.5)), shade);
    t.slab(&m(&opening(0.0)), BLACK).flat();
    // its arms
    match pose {
        Pose::Folded | Pose::HeadUp => {
            for s in [-1.0, 1.0] {
                t.slab(
                    &[
                        (s * 37.0, 134.0),
                        (s * 41.0, 98.0),
                        (s * 6.0, 84.0),
                        (s * 4.0, 104.0),
                        (s * 22.0, 116.0),
                    ],
                    if s * k < 0.0 { shade } else { stone },
                );
            }
            t.oval((0.0, 95.0), 13.0, 10.0, stone);
            t.slab(&[(-1.5, 87.0), (-1.5, 104.0), (1.5, 104.0), (1.5, 87.0)], deep);
        }
        Pose::ArmOut => {
            t.slab(
                &m(&[
                    (-37.0, 134.0),
                    (-41.0, 98.0),
                    (-8.0, 84.0),
                    (-6.0, 104.0),
                    (-22.0, 116.0),
                ]),
                shade,
            );
            // the other one points at you
            t.slab(
                &m(&[
                    (26.0, 144.0),
                    (86.0, 142.0),
                    (92.0, 104.0),
                    (76.0, 98.0),
                    (58.0, 112.0),
                    (30.0, 112.0),
                ]),
                stone,
            );
            t.slab(&m(&[(92.0, 104.0), (86.0, 142.0), (80.0, 136.0), (82.0, 108.0)]), deep);
            t.oval((k * 98.0, 126.0), 12.0, 9.0, stone);
            t.rod((k * 104.0, 129.0), (k * 124.0, 131.0), 4.6, stone);
        }
        Pose::Bent | Pose::Closed => {}
    }
    fx.tool(t);
    if !bent {
        return;
    }
    // both arms come from its shoulders round whoever stands before it: spread, or closed (on the same page, but before the ball)
    let mut t = Tool::new(Place::facing((at.0, at.1 + 90.0, 0.0), 0.0));
    let page = Place::facing((at.0, at.1, 0.0), 0.0);
    for s in [-1.0, 1.0] {
        let on = |(u, v): (f64, f64)| page.point((s * u * size, v * size));
        let part = |t: &mut Tool, pts: &[(f64, f64)], col: V3| {
            t.side(&pts.iter().map(|&p| on(p)).collect::<Vec<_>>(), col);
        };
        let col = if s * k < 0.0 { mix(stone, shade, 0.5) } else { stone };
        let round = |c: (f64, f64), r: f64| -> Vec<(f64, f64)> {
            (0..10).map(|i| polar(c, f64::from(i) * dmath::TAU / 10.0, r)).collect()
        };
        if pose == Pose::Bent {
            for f in 0..4 {
                let v = 48.0 - 10.0 * f64::from(f);
                part(
                    &mut t,
                    &[(66.0, v + 5.0), (66.0, v - 5.0), (39.0, v - 13.0), (37.0, v - 4.0)],
                    col,
                );
            }
            part(&mut t, &round((70.0, 38.0), 17.0), col);
            let sleeve = [
                (20.0, 142.0),
                (42.0, 144.0),
                (88.0, 104.0),
                (94.0, 50.0),
                (54.0, 44.0),
                (56.0, 86.0),
                (28.0, 104.0),
            ];
            part(&mut t, &sleeve, col);
            part(&mut t, &[(94.0, 50.0), (54.0, 44.0), (53.0, 52.0), (94.0, 59.0)], deep);
        } else {
            let sleeve = [
                (20.0, 142.0),
                (42.0, 144.0),
                (80.0, 98.0),
                (74.0, 30.0),
                (24.0, -18.0),
                (4.0, 12.0),
                (46.0, 52.0),
                (50.0, 84.0),
                (28.0, 104.0),
            ];
            part(&mut t, &sleeve, col);
            part(&mut t, &[(24.0, -18.0), (4.0, 12.0), (11.0, 18.0), (31.0, -11.0)], deep);
            part(&mut t, &round((4.0, -8.0), 16.0), col);
        }
    }
    fx.tool(t);
}

/// Where it stands at `b`, how, and since when.
fn now(s: &Scene, it: &Stay, b: f64) -> Option<((f64, f64), Pose, f64)> {
    let mut best = ((0.0, 0.0), Pose::Folded, 0.0);
    best.0 = s.at(*it.came.sq.first()?);
    for t in it.did.iter().filter(|t| t.b <= b) {
        let Some(at) = t.sq.first().map(|&q| s.at(q)) else {
            continue;
        };
        let pose = match (t.name.as_str(), t.n as u32) {
            ("stands", 1) => Pose::HeadUp,
            ("stands", _) => Pose::ArmOut,
            ("behind", _) => Pose::Bent,
            ("crunch", _) => Pose::Closed,
            _ => continue,
        };
        best = (at, pose, t.b);
    }
    Some(best)
}

pub fn stands(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some((at, mut pose, since)) = now(s, it, b) else {
        return;
    };
    let on = (it.did.iter().rev().filter(|t| t.b <= b)).find_map(|t| t.who.first().copied());
    let Some(on) = on.or_else(|| it.came.who.first().copied()) else {
        return;
    };
    let age = b - since;
    let gone = b - it.goes;
    // when it has closed its arms and the dust is gone, it stands there as it did at first
    if pose == Pose::Closed && age > 0.75 {
        pose = Pose::Folded;
    }
    if gone > 1.85 || gone > 0.0 && it.all("crunch").next().is_none() {
        // (it goes as it came, in a flash; or crumbles, if there is nobody left to come for)
        if (0.0..0.7).contains(&gone) {
            dusts(fx, at, gone / 0.7, 60.0, it.id);
        }
        return;
    }
    // (behind whoever stands on that square)
    let bent = matches!(pose, Pose::Bent | Pose::Closed);
    let back = if bent || pose == Pose::Folded && age > 0.75 && it.goes <= b {
        44.0
    } else {
        14.0
    };
    let place = (at.0, at.1 - back);
    let side = if s.foot(on).0 >= at.0 { 1.0 } else { -1.0 };
    let size = (headroom(s, up(place, 0.0)) / 235.0).clamp(0.7, 1.0);
    statue(fx, place, side, pose, size, age < 0.07);
    if pose != Pose::Closed {
        // a little dust round its foot where it stands now: that is all one gets to see
        for k in [-1.0, 1.0] {
            let u = seg(age, 0.0, 0.6);
            fx.puff(
                (place.0 + k * (64.0 + 26.0 * u), place.1 + 12.0, 8.0),
                20.0,
                SMOKE,
                u,
                u64::from(it.id) + 3,
            );
        }
        return;
    }
    let (x, y) = s.foot(on);
    fx.blow(
        (x, y + 40.0, 74.0),
        None,
        MARBLE,
        1.4,
        age * s.beat,
        u64::from(it.id) + 11,
    );
    fx.shock((x, y), 200.0, seg(age * s.beat, 0.0, 0.42), MARBLE);
    dusts(fx, (x, y), seg(age, 0.0, 1.0), 92.0, it.id * 7 + 1);
}

pub fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if p.foe() != Some(who) || !(0.0..1.0).contains(&b) {
        return Body::SAME;
    }
    // pressed flat, and round again as the halves slide off
    let round = spring(seg(b, 0.2, 0.75));
    Body {
        squash: (lerp(1.32, 1.0, round), lerp(0.42, 1.0, round)),
        ..Body::SAME
    }
}

pub fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(behind) = it.all("behind").next().filter(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let crunch = it.all("crunch").next().map_or(f64::MAX, |t| t.b);
    if b >= crunch {
        let round = spring(seg(b, crunch + 0.35, crunch + 0.9));
        return Body {
            squash: (lerp(0.62, 1.0, round), lerp(1.22, 1.0, round)),
            ..Body::SAME
        };
    }
    // it feels something behind it, stands still, and slowly turns round to it
    let u = seg(b, behind.b + 0.9, behind.b + 1.35);
    Body {
        turn: 180.0 * u * u * (3.0 - 2.0 * u),
        by: (1.6 * wave(7.0 * b) * seg(b, behind.b + 1.4, behind.b + 1.5), 0.0, 0.0),
        ..Body::SAME
    }
}
