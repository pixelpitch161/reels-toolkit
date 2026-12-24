//! Clarinet, the knight: it jumps two squares straight and one to the side on a chessboard, a squeak of its makes a mouse of an
//! enemy and calls a giant cat, a little pawn of its marches off and comes back as a queen, and a blue city grows under an enemy.

use super::prelude::*;

mod pieces;

use pieces::{LAVENDER, horse, paw, pawn, queen};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => knight_move(fx, s, p, b),
        Slot::Lv2 => squeak(fx, s, p, b),
        Slot::Lv3 => stabs(fx, s, p, b),
        Slot::Low => rhapsody(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "mouse" => mouse(fx, s, it, b),
        "pawn" => marches(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => jumps(s, p, b),
        Slot::Ability if p.foe() == Some(who) => stamped_on(b),
        Slot::Lv2 if p.foe() == Some(who) => swatted(b).and(frightened(b)),
        Slot::Lv2 if who == p.who => blows(b),
        Slot::Lv3 if p.foe() == Some(who) => stabbed(b),
        Slot::Low => in_the_city(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "mouse" if it.came.who.contains(&who) => it.all("paw").fold(Body::SAME, |all, t| all.and(swatted(b - t.b))),
        "pawn" => swept(it, b, who),
        _ => Body::SAME,
    }
}

// ---- Knight move

/// The two squares it jumps straight on, and the one round the corner, as steps from the square it jumps from.
fn corner(from: Sq, on: Sq) -> [(i8, i8); 3] {
    let (dc, dr) = (on.c - from.c, on.r - from.r);
    let one = if dc.abs() == 2 {
        (dc.signum(), 0)
    } else {
        (0, dr.signum())
    };
    [one, (2 * one.0, 2 * one.1), (dc, dr)]
}

/// When each of those lights up.
const LIGHTS: [f64; 3] = [-1.42, -1.2, -1.0];
/// When it takes off.
const OFF: f64 = -0.8;

/// Its way through the air.
fn arc(s: &Scene, p: &Played) -> Option<(Throw, Sq, Sq)> {
    let t = p.told("jump")?;
    let (from, on) = (*t.sq.first()?, *t.sq.get(1)?);
    let throw = Throw::new(up(s.at(from), 0.0), up(s.at(on), 0.0), 190.0);
    Some((throw.in_view(s, 92.0), from, on))
}

/// The squares round it turn black and white, a wooden horse's head pops out of its ball, the way of a knight lights up, and it
/// comes down on the enemy like a stamp.
fn knight_move(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((throw, from, on)) = arc(s, p) else { return };
    // the board, a ring of squares on every beat
    for (c, r) in s.geo.squares() {
        let far = (c - i32::from(from.c)).abs().max((r - i32::from(from.r)).abs());
        if far > 2 {
            continue;
        }
        let far = f64::from(far);
        let k = eo(seg(b, -3.0 + 0.4 * far, -2.8 + 0.4 * far)) * (1.0 - eo(seg(b, 0.7 + 0.1 * far, 1.1 + 0.1 * far)));
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 1.5);
        let white = (c + r).rem_euclid(2) == 0;
        let col = if white {
            [176.0, 160.0, 122.0]
        } else {
            [30.0, 22.0, 36.0]
        };
        fx.floor().rect(x, y, w, h, col, 0.94 * k);
        if white {
            fx.light().rect(x, y, w, h, col, 0.05 * k);
        }
    }
    // the way it is going to jump
    for ((dc, dr), at) in corner(from, on).into_iter().zip(LIGHTS) {
        let q = Sq::new(from.c + dc, from.r + dr);
        let k = eo(seg(b, at, at + 0.1)) * (1.0 - eo(seg(b, 0.5, 0.8)));
        if k > 0.0 && s.geo.on(q.c.into(), q.r.into()) {
            const VIOLET: V3 = [84.0, 62.0, 232.0];
            let (x, y, w, h) = s.geo.sq_rect(f64::from(q.c), f64::from(q.r), 1.5);
            fx.floor().rect(x, y, w, h, VIOLET, k);
            fx.light()
                .rect(x, y, w, h, VIOLET, (0.22 + 0.4 * hop(b, at, at + 0.4)) * k);
            fx.light()
                .rect(x + 20.0, y + 20.0, w - 40.0, h - 40.0, VIOLET, 0.35 * k);
        }
    }
    // the horse's head on its ball
    let right = if on.c >= from.c { 1.0 } else { -1.0 };
    let out = spring(seg(b, -3.0, -2.45)) * (1.0 - ei(seg(b, 1.0, 1.3)));
    if out > 0.03 {
        // (it nods on the beats, rears up before it jumps, and butts as it comes down)
        let nods = 0.12 * (hop(b, -2.2, -1.8) + hop(b, -1.4, -1.0));
        let rears = -0.42 * eo(seg(b, -1.0, OFF)) * (1.0 - eo(seg(b, -0.45, -0.1)));
        let butts = 0.4 * ei(seg(b, -0.4, 0.0)) * (1.0 - eo(seg(b, 0.25, 0.7)));
        let (x, y, h) = s.mid(p.who);
        let squash = 1.0 - 0.3 * hop(b, 0.0, 0.35);
        let at = behind((x, y, h + 24.0 * squash), -14.0);
        fx.tool(horse(at, right, out * squash, right * (nods + rears + butts)));
    }
    let u = seg(b, OFF, 0.0);
    if u > 0.0 && u < 1.0 {
        let trail: Vec<P3> = throw
            .trail(u, 0.55)
            .into_iter()
            .map(|p| moved(p, (0.0, 0.0, 42.0)))
            .collect();
        fx.trail(&trail, 46.0, LAVENDER, 0.55);
    }
    fx.dust(s.at(from), 80.0, seg(b, OFF, OFF + 0.5), p.sn.into());
    let (at, foot) = (s.at(on), p.sn);
    fx.blow(up(at, 34.0), None, LAVENDER, 1.7, b * s.beat, foot.into());
    fx.shock(at, 190.0, seg(b, 0.0, 0.7), LAVENDER);
    fx.dust(at, 130.0, seg(b, 0.0, 0.8), foot.into());
}

/// It sails over everybody and comes down on the big beat.
fn jumps(s: &Scene, p: &Played, b: f64) -> Body {
    let Some((throw, from, _)) = arc(s, p) else {
        return Body::SAME;
    };
    let bar = 1.0 - eo(seg(b, -3.0, -2.8)) + eo(seg(b, 1.1, 1.35));
    let ducks = hop(b, -1.0, OFF + 0.05) + 1.3 * hop(b, 0.0, 0.35);
    let mut body = Body {
        squash: (1.0 + 0.2 * ducks, 1.0 - 0.2 * ducks),
        bar,
        ..Body::SAME
    };
    if (OFF..0.0).contains(&b) {
        let (x, y) = s.at(from);
        body.by = moved(throw.at(seg(b, OFF, 0.0)), (-x, -y, 0.0));
        body.squash = (0.94, 1.08);
    }
    body
}

/// Whoever stood there is stamped flat, and rolls off.
fn stamped_on(b: f64) -> Body {
    let k = hop(b, -0.04, 0.4);
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.55 * k),
        ..Body::SAME
    }
}

// ---- SQUEAK

/// Two eyes of a cat on the wall behind, `open` so far, as long as it is `dark` there.
fn cats_eyes(fx: &mut Fx, open: f64, dark: f64) {
    if dark <= 0.0 {
        return;
    }
    let lamps = fx.lamps();
    lamps.fill([14.0, 12.0, 40.0], 0.92 * dark);
    let h = 0.86 * open;
    if h < 0.04 {
        return;
    }
    for x in [-1.45, 1.45] {
        let almond = |w: f64, h: f64| {
            [
                (x - w, 0.1 * h),
                (x - 0.45 * w, h),
                (x + 0.45 * w, h),
                (x + w, 0.1 * h),
                (x + 0.4 * w, -0.8 * h),
                (x - 0.4 * w, -0.8 * h),
            ]
        };
        lamps.slab(&almond(1.05, h), [214.0, 255.0, 66.0], dark);
        lamps.slab(
            &[(x - 0.2, 0.0), (x, h), (x + 0.2, 0.0), (x, -0.8 * h)],
            [10.0, 8.0, 20.0],
            dark,
        );
    }
}

/// It takes a breath on two beats, and is thin after its squeak.
fn blows(b: f64) -> Body {
    let k = 0.09 * eo(seg(b, -3.0, -2.6)) + 0.1 * eo(seg(b, -2.0, -1.65)) - 0.3 * eo(seg(b, -1.42, -1.25));
    let k = k + 0.11 * eo(seg(b, -1.0, -0.6));
    Body {
        squash: (1.0 + k, 1.0 + 0.6 * k),
        roll: 4.0 * wave(8.0 * b) * hop(b, -1.42, -0.95),
        ..Body::SAME
    }
}

/// The squeak flies as a crooked line; what it does to the enemy the mouse's ears show. The lights go down for the cat.
fn squeak(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    const SHRILL: V3 = [255.0, 250.0, 150.0];
    let Some(foe) = p.foe() else { return };
    // (a cat is watching all the time: it opens its eyes a little on every beat, and blinks once)
    let night = eo(seg(b, -0.95, -0.7)) * (1.0 - eo(seg(b, 0.5, 0.9)));
    let open = 0.32 * eo(seg(b, -3.0, -2.7)) + 0.3 * eo(seg(b, -2.0, -1.75)) + 0.38 * eo(seg(b, -1.0, -0.8));
    let open = open * (1.0 - hop(b, -2.45, -2.2)) * (1.0 - eo(seg(b, 0.6, 0.85)));
    cats_eyes(fx, open, eo(seg(b, -3.2, -2.9)) * (1.0 - eo(seg(b, 0.8, 1.2))));
    fx.out.dark = fx.out.dark.max(0.72 * night);
    let (from, to) = (s.mid(p.who), s.mid(foe));
    let u = seg(b, -1.4, -1.0);
    if u > 0.0 && b < -0.8 {
        // (teeth like a saw's, and they get sharper on the way)
        const TEETH: u32 = 11;
        let ang = angle((from.0, from.1), (to.0, to.1)) + dmath::PI / 2.0;
        let pts: Vec<(P3, f64)> = (0..=TEETH)
            .filter(|i| f64::from(*i) <= u * f64::from(TEETH) + 1e-6)
            .map(|i| {
                let k = f64::from(i) / f64::from(TEETH);
                let off =
                    if i % 2 == 0 { 1.0 } else { -1.0 } * lerp(10.0, 30.0, k) * f64::from(u8::from(i > 0 && i < TEETH));
                let (dx, dy) = polar((0.0, 0.0), ang, 0.4 * off);
                (moved(between(from, to, k), (dx, dy, off)), 5.5)
            })
            .collect();
        if pts.len() > 1 {
            fx.pipe(&pts, SHRILL, 0.4);
        }
    }
    for i in 0..2 {
        let at = -1.4 + 0.18 * f64::from(i);
        let u = seg(b, at, at + 0.5);
        if u > 0.0 && u < 1.0 {
            fx.ring3(from, 50.0 + 70.0 * u, 9.0, SHRILL, 0.9 * (1.0 - u));
        }
    }
    comes_down(fx, s, foe, b, p.sn);
}

/// It jumps with fright as the squeak gets into it, and looks round: right, left, right. Nothing there.
fn frightened(b: f64) -> Body {
    let k = hop(b, -1.0, -0.65);
    let looks = if b < 0.0 {
        hop(b, -0.65, -0.45) - hop(b, -0.45, -0.22)
    } else {
        0.0
    };
    Body {
        by: (0.0, 0.0, 34.0 * k),
        squash: (1.0 - 0.12 * k, 1.0 + 0.14 * k),
        turn: 70.0 * looks,
        roll: 9.0 * looks,
        ..Body::SAME
    }
}

/// The cat's paw that swats `foe` at beat 0: it reaches in from the nearer side, hangs over him, and WHAP.
fn comes_down(fx: &mut Fx, s: &Scene, foe: usize, b: f64, seed: u32) {
    if !(-0.8..1.1).contains(&b) {
        return;
    }
    let foot = s.foot(foe);
    let (left, right) = (s.geo.x0, s.geo.x1());
    let side = if foot.0 - left < right - foot.0 { -1.0 } else { 1.0 };
    let out = if side < 0.0 { left } else { right } + 330.0 * side;
    let high = (headroom(s, up(foot, 0.0)) - 80.0).clamp(96.0, 190.0);
    let comes = eo(seg(b, -0.8, -0.48));
    let goes = ei(seg(b, 0.45, 1.05));
    let lifts = 26.0 * hop(b, -0.4, -0.08);
    let falls = ei(seg(b, -0.13, 0.0)) * (1.0 - eo(seg(b, 0.32, 0.6)));
    let away = (1.0 - comes).max(goes);
    let at = (
        lerp(foot.0, out, away),
        foot.1 + 4.0,
        lerp(high + lifts, 26.0, falls) + 40.0 * away,
    );
    let from = (at.0 + side * 430.0, foot.1 - 60.0, high + 90.0);
    paw(
        fx,
        at,
        from,
        falls,
        side * (0.18 - 0.18 * falls + 0.1 * hop(b, -0.4, -0.08)),
    );
    let age = b * s.beat;
    fx.blow(up(foot, 26.0), None, [140.0, 190.0, 255.0], 1.6, age, seed.into());
    fx.dust(foot, 150.0, seg(b, 0.0, 0.8), seed.into());
    fx.shock(foot, 170.0, seg(b, 0.0, 0.6), [150.0, 200.0, 255.0]);
}

/// Swatted flat, and slowly round again.
fn swatted(b: f64) -> Body {
    if !(-0.02..1.4).contains(&b) {
        return Body::SAME;
    }
    let up = spring(seg(b, 0.45, 1.2));
    Body {
        squash: (lerp(1.6, 1.0, up), lerp(0.16, 1.0, up)),
        ..Body::SAME
    }
}

/// Two round gray ears and a long pink tail on whoever has the squeak in it. They twitch whenever it squeaks.
fn mouse(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    const GRAY: V3 = [152.0, 152.0, 168.0];
    const INNER: V3 = [246.0, 164.0, 184.0];
    let Some(&foe) = it.came.who.first() else { return };
    let gone = b - it.goes;
    let k = spring(seg(b, 0.0, 0.45)) * (1.0 - ei(seg(gone, 0.0, 0.3)));
    if k < 0.03 {
        return;
    }
    let mid = s.mid(foe);
    let squeaks = it.all("paw").map(|t| b - t.b + 0.62).find(|u| (0.0..0.6).contains(u));
    let twitch = squeaks.map_or(0.25 * hop(b.rem_euclid(2.0), 0.0, 0.3), |u| {
        wave(3.0 * u) * (1.0 - u / 0.6)
    });
    // (flat when he is flat)
    let flat = it
        .all("paw")
        .map(|t| b - t.b)
        .chain([b - 1.0])
        .find(|u| (-0.02..1.0).contains(u));
    let low = flat.map_or(1.0, |u| swatted(u).squash.1);
    for side in [-1.0, 1.0] {
        let mut t = Tool::new(Place::facing(behind(mid, 9.0), 0.0));
        let at = (side * (37.0 + 3.0 * twitch), lerp(-26.0, 40.0 + 4.0 * twitch, low));
        t.oval(at, 26.0 * k, 26.0 * k * lerp(0.5, 1.0, low), GRAY);
        t.oval((at.0, at.1 - 1.0), 16.0 * k, 16.0 * k * lerp(0.5, 1.0, low), INNER);
        fx.tool(t);
    }
    let side = if mid.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    };
    let foot = s.foot(foe);
    const PARTS: u32 = 12;
    let tail: Vec<(P3, f64)> = (0..=PARTS)
        .map(|i| {
            let u = f64::from(i) / f64::from(PARTS) * k;
            let sway = 20.0 * u * wave(0.75 * b - 0.8 * u) + 14.0 * u * twitch;
            let at = (
                foot.0 + side * (30.0 + 86.0 * u),
                foot.1 + 18.0 + sway,
                10.0 + 34.0 * u * u,
            );
            (at, lerp(6.5, 3.0, u))
        })
        .collect();
    fx.pipe(&tail, INNER, 0.0);
    // the squeak itself: short lines round its ears
    if let Some(u) = squeaks {
        fx.star(
            moved(mid, (0.0, 0.0, 58.0)),
            44.0,
            [255.0, 250.0, 150.0],
            u * s.beat,
            it.id.into(),
        );
    }
    for t in it.all("paw") {
        comes_down(fx, s, foe, b - t.b, it.id + 7);
    }
    cloud(fx, mid, 50.0, 5, GRAY, seg(gone, 0.0, 0.8), it.id);
}

// ---- PROMOTION

/// The pawn's stab.
fn stabs(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(foe), Some(q)) = (p.foe(), p.told("pawn").and_then(|t| t.sq.first())) else {
        return;
    };
    let (at, way) = s.side(foe, s.at(*q));
    fx.blow(
        (at.0, at.1, 26.0),
        Some(way),
        [255.0, 240.0, 200.0],
        0.9,
        b * s.beat,
        p.sn.into(),
    );
}

/// It hops away from the little spear.
fn stabbed(b: f64) -> Body {
    Body {
        by: (0.0, 0.0, 30.0 * hop(b, 0.0, 0.5)),
        roll: 14.0 * wave(1.5 * b) * (1.0 - seg(b, 0.0, 0.9)) * f64::from(u8::from(b > 0.0)),
        ..Body::SAME
    }
}

/// The pawn plops down and stabs, then hops a square on with every turn's big beat. On the last one it is a queen in a puff of
/// gold, and she slides through her whole line.
fn marches(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&start) = it.came.sq.first() else { return };
    let crown = it.last("crown", it.goes + 9.0).map(|t| t.b);
    let sweeps = it.last("sweeps", it.goes + 9.0);
    let seed = u64::from(it.id);
    let walk = walks(s, &it.did, "step", start, b, &HOPS);
    let foot = (walk.at.0, walk.at.1);
    let age = |at: f64| (b - at) * s.beat;
    if crown.is_none_or(|t| b < t) {
        // (it drops out of a puff, and marks time when somebody is in its way)
        let gone = seg(b - it.goes, 0.0, 0.3);
        if gone >= 1.0 {
            return;
        }
        let lands = seg(b, 0.0, 0.3);
        let high = 150.0 * (1.0 - ei(lands));
        let marks = it.last("waits", b).map_or(0.0, |t| hop(b, t.b - 0.02, t.b + 0.3));
        let hops = seg(walk.u, 0.0, 1.0);
        let stab = hop(b, 0.42, 1.0);
        let foe = it.came.who.first().map(|&v| s.foot(v));
        let right = foe.map_or(1.0, |f| if f.0 >= foot.0 { 1.0 } else { -1.0 });
        let soft = hop(b, 0.28, 0.5) + 0.7 * it.last("step", b).map_or(0.0, |t| hop(b, t.b, t.b + 0.25));
        let k = (1.0 - 0.35 * soft + 0.12 * hop(hops, 0.0, 1.0)) * (1.0 - gone);
        let at = (foot.0 + right * 16.0 * stab, foot.1, walk.at.2 + high + 18.0 * marks);
        // (it points its spear at whom it stabs, and shoulders it for the march)
        let aim = foe.filter(|_| b < 1.3).map(|f| {
            let y = 0.75 * (foot.1 - f.1) + 22.0;
            (dmath::atan2(y, f.0 - foot.0), stab)
        });
        fx.tool(pawn(at, k.max(0.05), right * 0.25 * stab, right, aim));
        fx.dust(s.at(start), 60.0, seg(b, 0.3, 0.9), seed);
        for t in it.all("step") {
            if let Some(q) = t.sq.last() {
                fx.dust(s.at(*q), 44.0, seg(b, t.b, t.b + 0.5), seed + 3);
            }
        }
        // (the square it is about to hop on)
        return;
    }
    let crown = crown.unwrap_or(0.0);
    let line = sweeps.map(|t| (t.b, t.sq.iter().map(|q| s.at(*q)).collect::<Vec<_>>(), t.n));
    let (mut at, mut lean, mut way) = (foot, 0.0, None);
    if let Some((from, squares, tick)) = &line
        && squares.len() > 1
    {
        let far = ((b - from) / tick.max(1e-6)).clamp(0.0, squares.len() as f64 - 1.0);
        let i = (far.floor() as usize).min(squares.len() - 2);
        let u = far - i as f64;
        at = (
            lerp(squares[i].0, squares[i + 1].0, u),
            lerp(squares[i].1, squares[i + 1].1, u),
        );
        let ang = angle(squares[0], squares[1]);
        way = Some(ang);
        lean = 0.32 * dmath::cos(ang) * eo(seg(b, *from, from + 0.12))
            - 0.22 * dmath::cos(ang) * hop(b, from - 0.3, *from);
        if b > *from && far > 0.0 {
            let on = 1.0 - eo(seg(b, it.goes, it.goes + 0.5));
            fx.lane(squares[0], at, 74.0, LAVENDER, 1.5 * on);
        }
    }
    let gone = b - it.goes;
    let up_ = spring(seg(b, crown, crown + 0.5)) * (1.0 - ei(seg(gone, 0.0, 0.18)));
    if up_ > 0.04 {
        // (as tall as there is room under the ribbon)
        let most = ((headroom(s, up(at, 0.0)) - 4.0) / 138.0).clamp(0.62, 1.0);
        fx.tool(queen(up(at, 2.0), most * up_, lean));
        if let Some(way) = way
            && line.as_ref().is_some_and(|l| b > l.0)
        {
            fx.streaks(up(at, 60.0), way, 150.0, 40.0, LAVENDER, 0.8);
        }
    }
    cloud(
        fx,
        up(foot, 40.0),
        80.0,
        9,
        GOLD,
        seg(b, crown - 0.06, crown + 0.8),
        it.id,
    );
    fx.star(up(foot, 90.0), 62.0, GOLD, age(crown), seed);
    fx.shock(foot, 130.0, seg(b, crown, crown + 0.6), GOLD);
    fx.chips(up(foot, 90.0), None, age(crown), 1.0, 10, 230.0, GOLD, seed);
    if let Some((from, squares, tick)) = &line {
        let foes = sweeps.map_or(&[][..], |t| &t.who[..]);
        for &foe in foes {
            let on = squares.iter().position(|q| dist(*q, s.foot(foe)) < 40.0).unwrap_or(1);
            let (at, way) = s.side(foe, squares[on.saturating_sub(1)]);
            fx.blow(
                at,
                Some(way),
                LAVENDER,
                1.5,
                age(from + tick * on as f64),
                seed + foe as u64,
            );
        }
        if let Some(last) = squares.last() {
            cloud(fx, up(*last, 50.0), 80.0, 8, LAVENDER, seg(gone, 0.0, 0.8), it.id + 5);
        }
    }
}

/// Whoever is in the queen's line goes up in the air and round.
fn swept(it: &Stay, b: f64, who: usize) -> Body {
    let hit = it.all("sweeps").find(|t| t.who.contains(&who));
    let Some(u) = hit.and_then(|t| after(b, t.b + 0.25, 0.9)) else {
        return Body::SAME;
    };
    Body {
        by: (0.0, 0.0, 74.0 * hop(u, 0.0, 1.0)),
        roll: 360.0 * eo(u),
        ..Body::SAME
    }
}

// ---- RHAPSODY

/// The first roof he comes down on, the second one, and when he tips off the highest.
const TIPS: f64 = -1.05;
const FIRST: f64 = -2.0 / 3.0;
const SECOND: f64 = -1.0 / 3.0;
/// The city sinks.
const SINKS: f64 = 0.55;

/// How high the tower on `q` is, and whether it is one: the enemy's is the highest, those in the corners are the lowest. They
/// grow floor by floor, on every half beat.
fn high(s: &Scene, city: &[Sq], q: Sq, b: f64) -> f64 {
    let Some(&mid) = city.first() else { return 0.0 };
    if !city.contains(&q) {
        return 0.0;
    }
    const FLOORS: u32 = 4;
    let most = (headroom(s, up(s.at(mid), 0.0)) - 92.0).clamp(84.0, 172.0);
    let part = match (q.c - mid.c).abs() + (q.r - mid.r).abs() {
        0 => 1.0,
        1 => 0.6,
        _ => 0.33,
    };
    let grown: f64 = (0..FLOORS)
        .map(|i| {
            let at = -3.0 + 0.45 * f64::from(i);
            let u = seg(b, at, at + 0.3);
            eo(u) + 0.12 * hop(u, 0.4, 1.0)
        })
        .sum();
    let sinks = 1.0 - ei(seg(b, SINKS, SINKS + 0.75));
    most * part * grown / f64::from(FLOORS) * sinks
}

/// How high one stands at floor point `at`.
fn roof(s: &Scene, city: &[Sq], at: (f64, f64), b: f64) -> f64 {
    let near: Vec<(f64, f64)> = (city.iter())
        .map(|&q| ((1.0 - dist(at, s.at(q)) / 100.0).max(0.0), high(s, city, q, b)))
        .collect();
    let all: f64 = near.iter().map(|n| n.0).sum();
    near.iter().map(|n| n.0 * n.1).sum::<f64>() / all.max(1.0)
}

/// Where whoever falls is at `b`, over the floor and how high his foot is: he tips off his roof, bounces on two others and comes
/// down on the street, or on a friend and off him.
fn falls(s: &Scene, p: &Played, b: f64) -> Option<(P3, f64)> {
    let (city, way) = (p.told("city")?, p.told("falls")?);
    let &[mid, first, last, street, end] = way.sq.get(..5)? else {
        return None;
    };
    let on = |q: Sq| up(s.at(q), high(s, &city.sq, q, b.min(0.0)));
    let friend = if way.who.len() > 1 { 78.0 } else { 0.0 };
    let down = up(s.at(street), friend);
    let throw = |p: P3, q: P3, lift: f64| Throw::new(p, q, lift).in_view(s, 46.0);
    let ways = [
        (TIPS, FIRST, throw(on(mid), on(first), 34.0)),
        (FIRST, SECOND, throw(on(first), on(last), 40.0)),
        (SECOND, 0.0, throw(on(last), down, 46.0)),
        (
            0.0,
            0.4,
            throw(down, up(s.at(end), roof(s, &city.sq, s.at(end), b)), 30.0),
        ),
    ];
    let &(a, z, throw) = ways.iter().find(|w| b < w.1).unwrap_or(&ways[3]);
    Some((throw.at(seg(b, a, z)), b))
}

/// Blue towers shoot up floor by floor under an enemy, and he falls from roof to roof.
fn rhapsody(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    const NIGHT: V3 = [16.0, 26.0, 92.0];
    const LIT: V3 = [255.0, 222.0, 116.0];
    let (Some(city), Some(way)) = (p.told("city"), p.told("falls")) else {
        return;
    };
    let night = eo(seg(b, -3.1, -2.7)) * (1.0 - eo(seg(b, 0.9, 1.4)));
    fx.out.dark = fx.out.dark.max(0.55 * night);
    for (c, r) in s.geo.squares() {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        fx.floor().rect(x, y, w, h, NIGHT, 0.62 * night);
        fx.light().rect(x, y, w, h, [10.0, 22.0, 90.0], 0.5 * night);
    }
    // a skyline with yellow windows on the wall behind
    let lamps = fx.lamps();
    lamps.fill([30.0, 58.0, 168.0], 0.9 * night);
    for i in 0..13u32 {
        let d = |k: u64| dice(p.sn + i, k);
        let (x, w, top) = (-6.0 + f64::from(i), 0.36 + 0.12 * d(1), -0.5 + 1.1 * d(2));
        lamps.slab(
            &[(x - w, -1.0), (x - w, top), (x + w, top), (x + w, -1.0)],
            [8.0, 14.0, 52.0],
            night,
        );
        for j in 0..3u32 {
            let at = (
                x + w * (1.2 * d(5 + u64::from(j)) - 0.6),
                lerp(-0.8, top - 0.2, d(9 + u64::from(j))),
            );
            lamps.disc(at, 0.09, LIT, 0.9 * night);
        }
    }
    for (i, &q) in city.sq.iter().enumerate() {
        let h = high(s, &city.sq, q, b);
        if h < 3.0 {
            continue;
        }
        let blue = mix([44.0, 84.0, 206.0], [92.0, 70.0, 216.0], dice(p.sn, 40 + i as u64));
        Plate::of(s, &[q])
            .sized(0.84)
            .up(h)
            .thick(h)
            .sides(blue)
            .painted(mix(blue, [120.0, 160.0, 255.0], 0.25), 0.9)
            .glowing(blue, 0.2)
            .windows(LIT, u64::from(p.sn) + i as u64)
            .draw(fx);
        // (a smaller storey and a mast with a red lamp on those nobody falls on)
        let taken = way.sq.contains(&q);
        let grown = eo(seg(b, -1.75, -1.5)) * (1.0 - eo(seg(b, SINKS, SINKS + 0.2)));
        if !taken && grown > 0.02 {
            let storey = 26.0 * grown;
            Plate::of(s, &[q])
                .sized(0.46)
                .up(h + storey)
                .thick(storey)
                .sides(mix(blue, [20.0, 24.0, 70.0], 0.3))
                .painted(mix(blue, [120.0, 160.0, 255.0], 0.4), 0.9)
                .draw(fx);
            let mut mast = Tool::new(Place::facing(up(s.at(q), h + storey), 0.0));
            mast.rod((0.0, 0.0), (0.0, 40.0 * grown), 2.6, [120.0, 134.0, 190.0]);
            mast.dot((0.0, 42.0 * grown), 5.0, [255.0, 70.0, 70.0]);
            fx.tool(mast);
        }
        fx.dust(s.at(q), 74.0, seg(b, -3.0, -2.3), i as u64);
        fx.dust(s.at(q), 84.0, seg(b, SINKS, SINKS + 0.9), 20 + i as u64);
    }
    let &[_, first, last, street, _] = &way.sq[..] else {
        return;
    };
    let age = b * s.beat;
    for (at, q, size) in [(FIRST, first, 0.8), (SECOND, last, 0.95)] {
        let top = up(s.at(q), high(s, &city.sq, q, at) + 8.0);
        fx.blow(top, None, LIT, size, (b - at) * s.beat, p.sn.into());
    }
    let down = s.at(street);
    fx.blow(up(down, 24.0), None, [170.0, 200.0, 255.0], 2.1, age, p.sn.into());
    fx.shock(down, 240.0, seg(b, 0.0, 0.8), [120.0, 170.0, 255.0]);
    fx.scorch(
        down,
        74.0,
        0.8 * (1.0 - seg(b, 1.0, 1.8)) * f64::from(u8::from(b > 0.0)),
        p.sn.into(),
    );
    fx.dust(down, 170.0, seg(b, 0.0, 0.9), p.sn.into());
    fx.chips(
        up(down, 12.0),
        None,
        age,
        1.0,
        16,
        330.0,
        [70.0, 104.0, 210.0],
        p.sn.into(),
    );
}

/// Whoever stands on a tower rides up on it and down again. The enemy on the highest one falls off.
fn in_the_city(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(city), Some(way)) = (p.told("city"), p.told("falls")) else {
        return Body::SAME;
    };
    if way.who.first() == Some(&who) && b >= TIPS {
        let Some((at, _)) = falls(s, p, b) else {
            return Body::SAME;
        };
        // (the rules have him down there from the big beat on)
        let base = s.at(if b < 0.0 { way.sq[0] } else { way.sq[4] });
        let right = if s.at(way.sq[3]).0 >= s.at(way.sq[0]).0 {
            1.0
        } else {
            -1.0
        };
        let hits = hop(b, FIRST - 0.03, FIRST + 0.14) + hop(b, SECOND - 0.03, SECOND + 0.14) + 1.5 * hop(b, 0.0, 0.5);
        return Body {
            by: (at.0 - base.0, at.1 - base.1, at.2),
            roll: right * 360.0 * seg(b, TIPS, 0.0) * f64::from(u8::from(b < 0.0)),
            squash: (1.0 + 0.24 * hits, 1.0 - 0.3 * hits),
            ..Body::SAME
        };
    }
    let foot = s.foot(who);
    let squashed = if way.who.get(1) == Some(&who) {
        1.3 * hop(b, 0.0, 0.55)
    } else {
        0.0
    };
    Body {
        by: (0.0, 0.0, roof(s, &city.sq, foot, b)),
        squash: (1.0 + 0.3 * squashed, 1.0 - 0.36 * squashed),
        ..Body::SAME
    }
}
