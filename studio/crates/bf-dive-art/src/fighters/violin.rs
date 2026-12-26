//! Violin, the duellist: a bow that is a sword, a ball in two halves, a duel at sunrise, nine knives, and a blade that hangs on
//! four strings.

use bf_picture::dive::air::Band;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => clean_cut(fx, s, p, b),
        Slot::Lv2 => duel_at_dawn(fx, s, p, b),
        Slot::Lv3 => tremolo(fx, s, p, b),
        Slot::Low => blade_comes_down(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "ring" => ring_of_blades(fx, s, it, b),
        "blade" => on_four_strings(fx, s, it, b),
        _ => {}
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => cut(p, b, who),
        Slot::Lv2 => duelling(p, b, who),
        Slot::Lv3 => thin(p, b, who),
        Slot::Low => ducks(p, b, who),
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "blade" => under_the_blade(it, b, who),
        _ => Body::SAME,
    }
}

/// Its light, and the same nearly white.
const VIOLET: V3 = [176.0, 78.0, 255.0];
const PALE: V3 = [232.0, 208.0, 255.0];
/// Its blades.
const STEEL: V3 = [216.0, 224.0, 242.0];
const SHADE: V3 = [138.0, 148.0, 184.0];
const GRIP: V3 = [92.0, 44.0, 138.0];

/// A gleam with four long rays, `r` out to their tips.
fn gleam(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 2.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..16)
        .map(|i| {
            let out = match i % 4 {
                0 => r,
                2 => 0.34 * r,
                _ => 0.15 * r,
            };
            polar((0.0, 0.0), f64::from(i) * dmath::TAU / 16.0, out)
        })
        .collect();
    let mut star = Tool::new(Place::facing(at, roll));
    star.slab(&pts, col).hot();
    fx.tool(star);
    fx.glow(at, 1.2 * r, col, 0.5);
}

/// A stroke of light from `p` to `q`, `w` wide in its middle and running out to a point at both ends.
fn stroke(fx: &mut Fx, p: P3, q: P3, w: f64, a: f64) {
    if w <= 0.5 || a <= 0.0 {
        return;
    }
    const N: usize = 14;
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| {
            let u = i as f64 / N as f64;
            (between(p, q, u), 0.5 * w * dmath::pow(bump(u), 0.8) + 0.4)
        })
        .collect();
    fx.band(
        Band {
            pts: pts.into(),
            col: VIOLET,
            core: 0.5,
            ink: true,
            a,
        },
        2,
    );
}

/// Its bow, that it holds like a sword: its hand at the middle of `place`, the tip to the right.
fn bow(fx: &mut Fx, place: Place, size: f64) {
    if size < 0.05 {
        return;
    }
    const WOODEN: V3 = [170.0, 74.0, 40.0];
    let mut t = Tool::sized(place, size);
    t.slab(
        &[(6.0, -10.0), (6.0, -3.0), (120.0, 0.0), (120.0, -7.0)],
        [252.0, 250.0, 240.0],
    )
    .taper(
        &[(-14.0, 4.0), (30.0, 7.0), (84.0, 6.0), (125.0, -3.0)],
        4.6,
        3.4,
        WOODEN,
    )
    .slab(
        &[(-6.0, -11.0), (-6.0, 4.0), (17.0, 5.0), (21.0, -10.0)],
        [44.0, 36.0, 54.0],
    )
    .dot((6.0, -3.5), 3.8, GOLD)
    .metal()
    .rod((-17.0, 4.0), (-8.0, 4.0), 5.0, GOLD)
    .metal();
    fx.tool(t);
}

// ---- Clean cut

/// When it takes the bow off its shoulder, when it begins to put it away, and when the two halves are together again: the
/// click is on the big beat.
const LIFTS: f64 = -0.95;
const PUTS: f64 = -0.55;
const SHUT: f64 = 1.25;

/// Its way over the floor points to the right (1) or to the left (-1).
fn heads(p: &Played, s: &Scene) -> f64 {
    let to = p.told("cut").map(|t| s.at(t.sq[2]).0 - s.at(t.sq[0]).0);
    if to.unwrap_or(0.0) < 0.0 { -1.0 } else { 1.0 }
}

fn cut(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it has turned its back on them
        let back = seg(b, -1.0, -0.75) * (1.0 - seg(b, 1.6, 2.1));
        return Body {
            turn: 180.0 * back,
            squash: (1.0 + 0.05 * hop(b, -0.02, 0.25), 1.0 - 0.06 * hop(b, -0.02, 0.25)),
            ..Body::SAME
        };
    }
    if !p.all("cut").any(|t| t.who.first() == Some(&who)) {
        return Body::SAME;
    }
    if (0.1..SHUT).contains(&b) {
        // (two halves are drawn instead)
        return Body {
            hidden: true,
            ..Body::SAME
        };
    }
    let late = b - SHUT;
    let k = if late < 0.0 {
        0.0
    } else {
        0.22 * dmath::exp(-3.5 * late) * wave(1.5 * late + 0.25)
    };
    Body {
        squash: (1.0 - k, 1.0 + k),
        ..Body::SAME
    }
}

fn clean_cut(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let side = heads(p, s);
    to_its_sheath(fx, s, p, b, side);
    for (i, t) in p.all("cut").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        // only a hair of light as it goes through
        let when = p.steps.iter().find(|step| step.1 == t.sq[1]).map(|step| step.0.1);
        if let Some(u) = when.and_then(|at| after(b, at - 0.12, 0.5)) {
            let (x, y) = s.at(t.sq[1]);
            let page = Place::facing(behind((x, y, MID), -60.0), -0.42 * side);
            let far = 96.0 * eo(3.0 * u);
            stroke(
                fx,
                page.point((-far, 0.0)),
                page.point((far, 0.0)),
                6.0 * (1.0 - u),
                0.9,
            );
        }
        if b >= 0.0 && s.there(foe) {
            in_two(fx, s, foe, side, b, p.sn * 5 + i as u32);
        }
    }
}

/// It strolls along with the bow on its shoulder, and puts it away: click.
fn to_its_sheath(fx: &mut Fx, s: &Scene, p: &Played, b: f64, side: f64) {
    let there = there(b, -3.95, 0.72, 0.36);
    if there <= 0.0 {
        return;
    }
    let (x, y, h) = s.mid(p.who);
    // the sheath hangs at its side and points back at them
    const BACK: f64 = 198.0;
    let dir = |deg: f64| {
        let a = deg * dmath::PI / 180.0;
        (side * dmath::cos(a), 0.0, dmath::sin(a))
    };
    let mouth = (x + 14.0 * side, y + 38.0, h - 2.0);
    let d = dir(BACK);
    let up_there = eo(seg(b, LIFTS, PUTS));
    let hand = {
        // first at its shoulder, then before the mouth of the sheath, then in it with a click
        let sway = 4.0 * wave(b) * (1.0 - up_there);
        let shoulder = (x + 30.0 * side, y + 38.0, h + 4.0 + sway);
        let out = 1.0 - 0.8 * eo(seg(b, PUTS, -0.12)) - 0.2 * ei(seg(b, -0.12, 0.0));
        let before = moved(mouth, (-126.0 * out * d.0, 0.0, -126.0 * out * d.2));
        between(shoulder, before, up_there)
    };
    let deg = lerp(128.0 + 4.0 * wave(0.5 * b), BACK, up_there);
    bow(fx, Place::axis(hand, dir(deg)), there);
    let mut sheath = Tool::sized(Place::axis((mouth.0, mouth.1 + 6.0, mouth.2), d), there);
    sheath
        .taper(&[(0.0, -1.0), (60.0, 1.0), (118.0, -2.0)], 10.0, 7.0, GRIP)
        .rod((-2.0, -1.0), (8.0, -1.0), 11.5, GOLD)
        .metal()
        .rod((58.0, 1.0), (62.0, 1.0), 10.0, GOLD)
        .rod((112.0, -1.5), (121.0, -2.0), 7.5, GOLD)
        .metal();
    fx.tool(sheath);
    // a gleam runs up the bow, and the click
    if let Some(u) = after(b, -0.95, 0.4) {
        let along = Place::axis(hand, dir(deg)).point((lerp(10.0, 120.0, u), 2.0));
        gleam(fx, behind(along, -20.0), 24.0 * bump(u), 0.5 * u, WHITE);
    }
    if let Some(u) = after(b, 0.0, 0.7) {
        let at = behind(mouth, -24.0);
        gleam(fx, at, 46.0 * (1.0 - u) * (1.0 - u) + 4.0, 0.8 * u, WHITE);
        fx.ring3(at, 14.0 + 40.0 * eo(u), 5.0, PALE, 1.0 - u);
    }
}

/// Fighter `foe` falls in two, `b` beats after the click: a thin line right across its ball, the halves slide apart, hang
/// there and clap shut.
fn in_two(fx: &mut Fx, s: &Scene, foe: usize, side: f64, b: f64, seed: u32) {
    let (x, y, _) = s.mid(foe);
    let (mid, roll) = ((x, y, MID), -0.42 * side);
    let age = b * s.beat;
    if let Some(u) = after(b, 0.0, 0.75) {
        let page = Place::facing(behind(mid, -60.0), roll);
        let (far, w) = (160.0 + 40.0 * eo(u), 30.0 * (1.0 - u) * (1.0 - u));
        stroke(fx, page.point((-far, 0.0)), page.point((far, 0.0)), w, 1.0);
        fx.flash(up((x, y), 80.0), VIOLET, 2.0, 120.0, age);
        for (k, way) in [(1.0, 0.0), (-1.0, dmath::PI)] {
            let at = page.point((44.0 * k, 0.0));
            fx.embers(at, way, age, 0.5, 7, 300.0, PALE, u64::from(seed) + way as u64);
        }
        fx.shock((x, y), 110.0, seg(age, 0.0, 0.35), VIOLET);
    }
    let open = ei(seg(b, 0.14, 0.5)) * (1.0 - ei(seg(b, SHUT - 0.25, SHUT)));
    if (0.1..SHUT).contains(&b) {
        let glass = mix(s.color(foe), WHITE, 0.2);
        for top in [true, false] {
            let k = if top { 1.0 } else { -1.0 };
            // (the upper half slides down along the cut, and nearly off the other one)
            let c = if top {
                (-side * (52.0 + 3.0 * wave(1.5 * b)) * open, 9.0 * open)
            } else {
                (side * 9.0 * open, -4.0 * open)
            };
            let lean = if top {
                side * (0.2 + 0.05 * wave(1.5 * b)) * open
            } else {
                0.0
            };
            half_a_ball(fx, Place::facing(behind(mid, -6.0 * k), roll), c, lean, top, glass);
        }
        fx.glow(mid, 52.0, VIOLET, 0.7 * open);
        fx.lit(up((x, y + 20.0), 60.0), VIOLET, 1.3 * open, 80.0);
    }
    if let Some(u) = after(b, SHUT, 0.6) {
        fx.ring3(mid, 40.0 + 46.0 * eo(u), 8.0, WHITE, 1.0 - u);
        gleam(
            fx,
            behind(up((x + 22.0, y), 2.0 * MID - 6.0), -50.0),
            30.0 * bump(u),
            0.4,
            WHITE,
        );
        fx.dust((x, y), 46.0, u, seed.into());
    }
}

/// Half a glass ball on `page`, its flat side in the middle of it but for `c`, and leaning by `lean`: the `top` one or the
/// one below, with half of what is in it.
fn half_a_ball(fx: &mut Fx, page: Place, c: (f64, f64), lean: f64, top: bool, glass: V3) {
    let k = if top { 1.0 } else { -1.0 };
    let (cs, sn) = (dmath::cos(lean), dmath::sin(lean));
    let on = |(x, y): (f64, f64)| (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs);
    let round = |r: f64, from: f64, to: f64, n: u32| -> Vec<(f64, f64)> {
        (0..=n)
            .map(|i| {
                let (x, y) = polar((0.0, 0.0), dmath::PI * lerp(from, to, f64::from(i) / f64::from(n)), r);
                on((x, k * y))
            })
            .collect()
    };
    let mut t = Tool::new(page);
    t.slab(&round(MID, 0.0, 1.0, 16), glass)
        .slab(&round(17.0, 0.0, 1.0, 10), mix(GOLD, WOOD, 0.25))
        .metal()
        .slab(&round(8.0, 0.0, 1.0, 8), [86.0, 50.0, 40.0]);
    // where it was cut it glows
    t.slab(
        &[
            on((-MID, 0.0)),
            on((MID, 0.0)),
            on((MID - 3.0, 6.0 * k)),
            on((3.0 - MID, 6.0 * k)),
        ],
        PALE,
    )
    .hot();
    if top {
        t.taper(&round(31.0, 0.58, 0.84, 5), 3.4, 2.2, WHITE).hot();
    } else {
        t.taper(&round(33.0, 0.2, 0.5, 5), 2.4, 1.6, mix(glass, WHITE, 0.6));
    }
    fx.tool(t);
}

// ---- DUEL AT DAWN

/// When the Violin turns, far too early, and is round.
const CHEATS: (f64, f64) = (-0.72, -0.45);
/// How long the other one is in the air, and when it gets up.
const LANDS: f64 = 0.7;
const GETS_UP: f64 = 1.75;

/// The sun's colours on the boards.
const PINK: V3 = [255.0, 104.0, 150.0];
const DAWN: V3 = [255.0, 176.0, 88.0];

fn duelling(p: &Played, b: f64, who: usize) -> Body {
    let paces = p.all("pace").filter(|t| t.who.first() == Some(&who));
    // (who has no room marks time)
    let marks: f64 = paces.filter(|t| t.n > 0.0).map(|t| hop(b, t.b - 0.4, t.b)).sum();
    let turned = seg(b, -3.8, -3.4);
    let mut body = Body {
        by: (0.0, 0.0, 16.0 * marks),
        ..Body::SAME
    };
    if who == p.who {
        body.turn = 180.0 * turned * (1.0 - eo(seg(b, CHEATS.0, CHEATS.1)));
        // up on its toes, and into the stroke
        let lunge = hop(b, -0.1, 0.7);
        body.squash = (1.0 + 0.1 * lunge, 1.0 - 0.1 * lunge);
        return body;
    }
    if p.told("duel").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    body.turn = 180.0 * turned * (1.0 - seg(b, -0.12, 0.1));
    let Some(way) = p.told("strike").map(|t| f64::from(t.sq[1].c - t.sq[0].c)) else {
        return body;
    };
    // head over heels, flat on its back, and up again
    let side = if way < 0.0 { -1.0 } else { 1.0 };
    let fly = seg(b, 0.02, LANDS);
    let lies = seg(b, LANDS - 0.02, LANDS) * (1.0 - eo(seg(b, GETS_UP, GETS_UP + 0.45)));
    let splat = lies * (0.6 + 0.4 * (1.0 - seg(b, LANDS, LANDS + 0.4)));
    body.and(Body {
        by: (18.0 * side * bump(fly), 0.0, 74.0 * bump(fly)),
        roll: side * (360.0 * eo(fly) - 90.0 * (1.0 - seg(b, LANDS - 0.02, LANDS)) * seg(fly, 0.5, 1.0) - 90.0 * lies),
        squash: (1.0 + 0.24 * splat, 1.0 - 0.36 * splat),
        ..Body::SAME
    })
}

fn duel_at_dawn(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(duel) = p.told("duel") else { return };
    let Some(&foe) = duel.who.first() else { return };
    let (me, it) = (s.foot(p.who), s.foot(foe));
    sunrise(fx, s, there(b, -3.95, 2.4, 0.7), seg(b, -4.0, -0.6));
    // which way each of them walks
    let apart = if dist(me, it) < 1.0 { 0.0 } else { angle(it, me) };
    let out = there(b, -3.95, 2.3, 0.35);
    let sway = 0.10 * wave(0.5 * b);
    // the Violin's bow: up before it, and round it comes, too early
    let round = eo(seg(b, CHEATS.0, CHEATS.1));
    let lunge = 26.0 * (ei(seg(b, -0.12, 0.0)) - eo(seg(b, 0.35, 1.0)));
    let hand = polar(me, apart, 38.0 * (1.0 - 2.0 * round) - lunge);
    let hand = (hand.0, hand.1 + 16.0, 34.0 + 10.0 * round);
    let (cx, cy) = (dmath::cos(apart), dmath::sin(apart));
    let lean = (0.22 + sway) * (1.0 - round) - round;
    bow(
        fx,
        Place::axis(hand, (lean * cx, lean * cy, 1.0 - 0.93 * round)),
        1.05 * out,
    );
    if let Some(u) = after(b, CHEATS.1, 0.42) {
        let tip = moved(hand, (-118.0 * cx, -118.0 * cy, 10.0));
        gleam(fx, behind(tip, -10.0), 34.0 * bump(u), 0.6 * u, WHITE);
    }
    // the other one's rapier: up, and it stays up until it is too late
    if b < 0.0 {
        let hand = polar(it, apart, -38.0);
        let lean = -0.22 + sway;
        let place = Place::axis((hand.0, hand.1 + 16.0, 34.0), (lean * cx, lean * cy, 1.0));
        rapier(fx, place, out);
    } else {
        rapier_flies(fx, s, it, apart, b);
    }
    for (i, t) in p.all("pace").enumerate() {
        let (Some(&who), Some(u)) = (t.who.first(), after(b, t.b, 0.7)) else {
            continue;
        };
        let at = s.foot_at(who, p.one + t.b * s.beat);
        fx.dust(at, 48.0, u, u64::from(p.sn) * 7 + i as u64);
        fx.shock(at, 66.0, seg(u, 0.0, 0.8), DAWN);
    }
    if b < 0.0 {
        return;
    }
    // one flash right across the stage
    let Some(strike) = p.told("strike") else { return };
    let (a, z, age) = (s.at(strike.sq[0]), s.at(strike.sq[1]), b * s.beat);
    let way = angle(a, z);
    let k = 1.0 - seg(b, 0.12, 0.62);
    let (from, to) = (polar(a, way, 20.0), polar(z, way, 130.0));
    stroke(
        fx,
        up((from.0, from.1 + 30.0), 60.0),
        up((to.0, to.1 + 30.0), 60.0),
        34.0 * k * k,
        1.0,
    );
    fx.light().line(from, to, 30.0 * k, VIOLET, 0.5 * k);
    if s.there(foe) {
        let ((x, y, h), way) = s.side(foe, a);
        let at = up((x, y), h.min(MID) + 12.0);
        fx.blow(at, Some(way), VIOLET, 1.3, age, p.sn.into());
        fx.dust(it, 74.0, seg(b, LANDS, LANDS + 0.9), u64::from(p.sn) * 3);
        fx.shock(it, 96.0, seg(b, LANDS, LANDS + 0.6), DAWN);
        dizzy(
            fx,
            up(it, 1.5 * MID),
            0.6 * b,
            there(b, LANDS + 0.1, GETS_UP + 0.5, 0.25),
            GOLD,
        );
    }
}

/// The sun comes up at the back of the stage, `k` (0 to 1) of its light there and `u` of its way up: rays over all the boards, and
/// everybody's long shadow.
fn sunrise(fx: &mut Fx, s: &Scene, k: f64, u: f64) {
    if k <= 0.0 {
        return;
    }
    let sun = (0.5 * (s.geo.x0 + s.geo.x1()), s.geo.y0 - 6.0);
    fx.out.dark = fx.out.dark.max(0.5 * k);
    const RAYS: u32 = 11;
    let turn = 0.05 * wave(0.12 * s.t);
    for i in 0..RAYS {
        let a = dmath::PI * (f64::from(i) + 0.5) / f64::from(RAYS) + turn;
        let wide = 0.5 * dmath::PI / f64::from(RAYS);
        let ray = [sun, polar(sun, a - wide, 1700.0), polar(sun, a + wide, 1700.0)];
        let col = if i % 2 == 0 { PINK } else { DAWN };
        fx.floor().poly(&ray, col, 0.62 * k);
        fx.light().poly(&ray, col, 0.05 * k);
    }
    let r = 172.0 * eo(u) * (1.0 + 0.03 * wave(0.5 * s.t));
    for (r, col) in [
        (1.36 * r, [255.0, 122.0, 118.0]),
        (1.05 * r, INK),
        (r, [255.0, 150.0, 40.0]),
        (0.76 * r, [255.0, 196.0, 64.0]),
        (0.5 * r, [255.0, 232.0, 130.0]),
    ] {
        fx.floor().disc(sun, r, col, k);
    }
    fx.light().disc(sun, 0.9 * r, [255.0, 170.0, 70.0], 0.10 * k);
    fx.lit((sun.0, sun.1 + 60.0, 190.0), [255.0, 150.0, 110.0], 0.9 * k, 560.0);
    for (foot, r) in fx.clear.clone() {
        let away = angle(sun, foot);
        let (side, long) = (away + dmath::PI / 2.0, 90.0 + 170.0 * k);
        let end = polar(foot, away, long);
        let shade = [
            polar(foot, side, 0.86 * r),
            polar(end, side, 0.5 * r),
            polar(polar(foot, away, long + 26.0), side, 0.0),
            polar(end, side, -0.5 * r),
            polar(foot, side, -0.86 * r),
        ];
        fx.floor().poly(&shade, [62.0, 12.0, 66.0], 0.72 * k);
    }
}

/// A plain rapier with a round guard: its hand at the middle of `place`, the point to the right.
fn rapier(fx: &mut Fx, place: Place, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(place, size);
    t.taper(&[(4.0, 0.0), (104.0, 0.0)], 4.4, 1.8, STEEL)
        .metal()
        .rod((-20.0, 0.0), (0.0, 0.0), 4.6, [74.0, 60.0, 70.0])
        .oval((4.0, 0.0), 6.0, 15.0, BRASS)
        .metal()
        .dot((-22.0, 0.0), 6.0, BRASS)
        .metal();
    fx.tool(t);
}

/// It flies out of its hand, turning over and over, and sticks in the boards.
fn rapier_flies(fx: &mut Fx, s: &Scene, foe: (f64, f64), apart: f64, b: f64) {
    const DOWN: f64 = 1.2;
    let size = 1.0 - seg(b, 2.0, 2.3);
    let side = if dmath::cos(apart) > 0.0 { -1.0 } else { 1.0 };
    let mut to = (foe.0 + 62.0 * side, foe.1 + 46.0);
    if !fx.over_boards(to) {
        to = (foe.0 - 62.0 * side, foe.1 + 46.0);
    }
    if !fx.over_boards(to) {
        to = (foe.0 - 62.0 * side, foe.1 - 46.0);
    }
    let u = seg(b, 0.0, DOWN);
    if u < 1.0 {
        let fly = Throw::new(up(foe, 70.0), up(to, 60.0), 170.0).in_view(s, 60.0);
        rapier(
            fx,
            Place::facing(fly.at(u), 1.5 * dmath::PI * side + side * 13.0 * u),
            1.0,
        );
        return;
    }
    let late = b - DOWN;
    let quiver = 0.3 * dmath::exp(-3.0 * late) * wave(3.0 * late);
    let dir = (0.18 * side + quiver, 0.0, -1.0);
    rapier(fx, Place::axis(up(to, 92.0), dir), size);
    fx.dust(to, 26.0, seg(b, DOWN, DOWN + 0.5), 5);
}

// ---- TREMOLO

/// How long a knife flies, beats.
const FLIES: f64 = 0.45;

/// The one in the middle makes itself thin, and jumps from side to side.
fn thin(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // a flick with every knife
        let throws = p.all("blade").map(|t| t.b - FLIES).chain([-FLIES]);
        let flick = throws.map(|at| hop(b, at - 0.08, at + 0.2)).fold(0.0, f64::max);
        return Body {
            roll: 9.0 * flick,
            squash: (1.0 + 0.05 * flick, 1.0 - 0.05 * flick),
            ..Body::SAME
        };
    }
    if p.told("ring").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    let mid = p.told("ring").map(|t| t.sq[0]);
    let k = there(b, -3.1, 0.04, 0.3);
    let mut body = Body {
        squash: (1.0 - 0.24 * k, 1.0 + 0.16 * k),
        ..Body::SAME
    };
    for t in p.all("blade") {
        let jump = hop(b, t.b - 0.06, t.b + 0.34);
        let away = mid.map_or(0.0, |m| f64::from(m.c - t.sq[0].c));
        body.by.0 += 11.0 * away * jump;
        body.by.2 += 15.0 * jump;
        body.roll += 11.0 * away * jump;
    }
    // it trembles as the ninth does
    body.roll += 13.0 * quiver(b);
    body
}

/// How a blade trembles `b` beats after it has stuck: 1 at most.
fn quiver(b: f64) -> f64 {
    if b < 0.0 {
        0.0
    } else {
        dmath::exp(-1.9 * b) * wave(3.5 * b + 0.25)
    }
}

fn tremolo(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(ring) = p.told("ring") else { return };
    let (Some(&foe), Some(&mid)) = (ring.who.first(), ring.sq.first()) else {
        return;
    };
    let from = |at: f64| {
        let (x, y, _) = s.mid_at(p.who, p.one + at * s.beat);
        (x, y, MID + 34.0)
    };
    for (i, t) in p.all("blade").enumerate() {
        let fired = t.b - FLIES;
        let to = up(s.at(t.sq[0]), 0.0);
        if (fired..t.b).contains(&b) {
            let fly = Throw::new(from(fired), to, 46.0);
            thrown_knife(fx, &fly, seg(b, fired, t.b), 1.0);
        } else if b >= t.b && b < 0.0 {
            knife_in(fx, s, t.sq[0], b - t.b, 1.0, i);
        }
        if b >= t.b && b < 0.0 {
            fx.square(t.sq[0], VIOLET, 0.55 + 0.45 * (1.0 - seg(b, t.b, t.b + 0.5)));
        }
        landed(fx, s, t.sq[0], (b - t.b) * s.beat, u64::from(p.sn) * 9 + i as u64);
    }
    // the ninth, right in the middle
    let at = s.at(mid);
    let shooter = from(-FLIES);
    let way = angle((shooter.0, shooter.1), at);
    let hit = up(polar(at, way, -0.72 * MID), MID + 14.0);
    if (-FLIES..0.0).contains(&b) {
        let fly = Throw::new(shooter, hit, 26.0);
        thrown_knife(fx, &fly, seg(b, -FLIES, 0.0), 1.35);
    }
    if b < 0.0 || !s.there(foe) {
        return;
    }
    let age = b * s.beat;
    fx.blow(hit, Some(way), VIOLET, 1.35, age, p.sn.into());
    fx.shock(at, 150.0, seg(age, 0.0, 0.45), VIOLET);
    // it sticks there and trembles, and drops off
    let left = 1.0 - ei(seg(b, 1.5, 1.9));
    if left > 0.0 {
        let (x, y, h) = s.mid(foe);
        let tip = (
            x - 0.5 * MID * dmath::cos(way),
            y - 0.5 * MID * dmath::sin(way) + 12.0,
            h + 12.0,
        );
        let shake = 0.5 * quiver(b);
        let dir = (dmath::cos(way), dmath::sin(way), -0.42 + shake);
        knife(fx, Place::axis(tip, dir), 1.35 * left);
    }
}

/// A knife on its way, `u` through `fly`, its point first and a line of light behind it.
fn thrown_knife(fx: &mut Fx, fly: &Throw, u: f64, size: f64) {
    fx.trail(&fly.trail(u, 0.6), 17.0 * size, PALE, 0.8);
    knife(fx, Place::axis(fly.at(u), fly.way(u)), size);
}

/// A silver throwing knife, its point at the middle of `place` and flying to the right.
fn knife(fx: &mut Fx, place: Place, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(place, size);
    t.slab(
        &[(0.0, 0.0), (-20.0, 10.5), (-60.0, 9.0), (-60.0, -9.0), (-20.0, -10.5)],
        STEEL,
    )
    .slab(&[(0.0, 0.0), (-20.0, -10.5), (-60.0, -9.0), (-60.0, 0.0)], SHADE)
    .rod((-68.0, 0.0), (-92.0, 0.0), 5.6, GRIP)
    .rod((-63.0, -15.0), (-63.0, 15.0), 4.6, GOLD)
    .metal()
    .dot((-97.0, 0.0), 7.2, GOLD)
    .metal();
    fx.tool(t);
}

/// The `i`th knife stuck in the boards of square `q`, `b` beats ago, `size` of its size. (It makes room for a ball.)
fn knife_in(fx: &mut Fx, s: &Scene, q: Sq, b: f64, size: f64, i: usize) {
    let mut at = s.at(q);
    if let Some(f) = s.nearest(at, 78.0, |_| false) {
        at.1 += 40.0 * (1.0 - seg(dist(s.foot(f), at), 34.0, 78.0));
    }
    let lean = [-0.24, 0.2, -0.1, 0.28, 0.14, -0.2, 0.24, -0.14][i % 8];
    let shake = 0.42 * quiver(b) + 0.03 * wave(4.0 * b + 0.3 * i as f64);
    knife(fx, Place::axis(up(at, -3.0), (lean + shake, 0.0, -1.0)), size);
}

/// A knife has gone into the boards of `q`, `age` seconds ago.
fn landed(fx: &mut Fx, s: &Scene, q: Sq, age: f64, seed: u64) {
    if !(0.0..0.6).contains(&age) {
        return;
    }
    let at = s.at(q);
    fx.star(up(at, 10.0), 26.0, PALE, age, seed);
    fx.chips(up(at, 8.0), None, age, 0.5, 4, 210.0, WOOD, seed);
    fx.shock(at, 52.0, seg(age, 0.0, 0.3), VIOLET);
}

/// The eight that have missed stand round the square, for a round.
fn ring_of_blades(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    for (i, &q) in it.came.sq.iter().skip(1).enumerate() {
        let late = out - 0.05 * i as f64;
        // they jump out of the boards at the end, and are gone
        let gone = seg(late, 0.0, 0.5);
        let since = it.last("cut", b).filter(|t| t.sq.first() == Some(&q)).map(|t| b - t.b);
        let size = 1.0 - ei(gone);
        if size > 0.05 && gone <= 0.0 {
            knife_in(fx, s, q, since.unwrap_or(b + 0.5 + 0.2 * i as f64), 1.0, i);
        } else if size > 0.05 {
            let at = up(s.at(q), 90.0 * eo(gone) - 3.0);
            knife(fx, Place::axis(at, (6.0 * gone, 0.0, -1.0 + gone)), size);
        }
        let beat = 0.62 - 0.27 * b.rem_euclid(1.0);
        fx.square(q, VIOLET, beat * (1.0 - seg(late, 0.0, 0.4)));
        if let Some(u) = after(late, 0.2, 0.5) {
            gleam(fx, up(s.at(q), 74.0), 22.0 * bump(u), u, PALE);
        }
    }
    for t in it.all("cut") {
        let Some(&q) = t.sq.first() else { continue };
        let ((x, y), age) = (s.at(q), (b - t.b) * s.beat);
        let seed = u64::from(it.id) * 13 + (4.0 * t.b) as u64;
        fx.blow((x - 26.0, y + 30.0, 30.0), None, VIOLET, 0.8, age, seed);
        if let Some(u) = after(b, t.b, 0.45) {
            let page = Place::facing(behind((x, y, MID), -60.0), 0.7);
            stroke(
                fx,
                page.point((-88.0, 0.0)),
                page.point((88.0, 0.0)),
                13.0 * (1.0 - u) * (1.0 - u),
                1.0,
            );
        }
    }
}

// ---- BY A THREAD

/// How long the big blade is on its page, from its point to its pommel.
const LONG: f64 = 207.0;
/// Where its four strings are tied, on its page.
const TIED: [(f64, f64); 4] = [(-47.0, 150.0), (47.0, 150.0), (-13.0, 200.0), (13.0, 200.0)];

/// How much of it there is room for over floor point `p`, under the ribbon.
fn room(s: &Scene, p: (f64, f64)) -> f64 {
    (headroom(s, up(p, 0.0)) - 2.0 * MID) * dmath::cos(dmath::PI / 4.0) / LONG
}

/// How big it is over floor point `p`: so big that there is room for its strings over it.
fn room_for(s: &Scene, p: (f64, f64)) -> f64 {
    (0.72 * room(s, p)).clamp(0.54, 1.0)
}

/// Where its point is over the ball of fighter `foe`: on its top, or before it if it stands so far back that there is no room for
/// a blade over it.
fn over(s: &Scene, foe: usize) -> P3 {
    let (x, y, h) = s.top(foe);
    let low = 0.7 * MID * (1.0 - seg(room(s, (x, y)), 0.38, 0.56));
    (x, y + low, h - low)
}

/// The great blade, its point at `tip`, leaning by `roll`, `size` of its size.
fn great_blade(fx: &mut Fx, tip: P3, roll: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(tip, roll), size);
    t.slab(
        &[(0.0, 0.0), (-21.0, 36.0), (-19.0, 134.0), (19.0, 134.0), (21.0, 36.0)],
        STEEL,
    )
    .slab(&[(0.0, 0.0), (0.0, 134.0), (19.0, 134.0), (21.0, 36.0)], SHADE)
    .rod((0.0, 46.0), (0.0, 126.0), 3.6, WHITE)
    .hot()
    .rod((0.0, 146.0), (0.0, 186.0), 10.0, GRIP)
    .rod((-10.0, 157.0), (10.0, 161.0), 2.6, GOLD)
    .rod((-10.0, 170.0), (10.0, 174.0), 2.6, GOLD)
    .taper(&[(-48.0, 146.0), (0.0, 136.0), (48.0, 146.0)], 9.5, 9.5, GOLD)
    .metal()
    .dot((-48.0, 146.0), 12.0, GOLD)
    .dot((48.0, 146.0), 12.0, GOLD)
    .dot((0.0, 138.0), 12.0, VIOLET)
    .hot()
    .dot((0.0, 194.0), 14.0, GOLD)
    .metal();
    fx.tool(t);
}

/// Its four strings from a blade at `tip` up out of sight; `gone` is how many beats ago each has snapped. What is left of one
/// that has snapped droops from its knot as long as the blade hangs there: they can be counted.
fn strings(fx: &mut Fx, tip: P3, roll: f64, size: f64, gone: [Option<f64>; 4]) {
    const R: f64 = 3.4;
    let page = Place::facing(tip, roll);
    for (&(x, y), gone) in TIED.iter().zip(gone) {
        let foot = page.point((size * x, size * y));
        // (straight up, whichever way the blade leans)
        let high = |h: f64| (foot.0, foot.1, foot.2 + h);
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let mut end = Tool::sized(Place::facing(behind(foot, -14.0), 0.0), size.max(0.75));
        match gone {
            None => fx.pipe(&[(high(0.0), R), (high(900.0), R)], WHITE, 1.0),
            Some(u) => {
                // its upper end whips away, its lower one springs into a curl and then only droops
                let k = seg(u, 0.0, 0.7);
                if k < 1.0 {
                    fx.pipe(&[(high(60.0 + 900.0 * k), R), (high(1000.0), R)], WHITE, 1.0);
                }
                const N: u32 = 10;
                let mut pts = vec![(0.0, 0.0)];
                for i in 0..N {
                    let v = (f64::from(i) + 0.5) / f64::from(N);
                    let turn = dmath::PI * (eo(k) * (0.5 + 0.46 * v) + 0.9 * v * bump(k));
                    let (px, py) = pts[pts.len() - 1];
                    pts.push((px + side * 5.0 * dmath::sin(turn), py + 5.0 * dmath::cos(turn)));
                }
                end.taper(&pts, 3.2, 2.4, WHITE).flat();
            }
        }
        // the knot it is tied with
        end.dot((0.0, 0.0), 6.0, WHITE);
        fx.tool(end);
    }
}

/// It gets smaller and smaller under what comes down there.
fn ducks(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it plays its last note on every string it lets go
        let pluck = [-3.0, -2.0, -1.0, 0.0].map(|at| hop(b, at - 0.12, at + 0.25));
        let k = pluck.into_iter().fold(0.0, f64::max);
        return Body {
            roll: -7.0 * k,
            ..Body::SAME
        };
    }
    if p.told("blade").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    let k = 0.16 * seg(b, -2.2, -0.1) * (1.0 - seg(b, 0.1, 0.5)) + 0.1 * hop(b, -0.02, 0.3);
    Body {
        squash: (1.0 + 0.6 * k, 1.0 - k),
        ..Body::SAME
    }
}

/// It is let down on its strings, a bit with every beat, until its point touches the glass.
fn blade_comes_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p
        .told("blade")
        .and_then(|t| t.who.first())
        .or(p.blows.first().map(|h| &h.who))
    else {
        return;
    };
    if !(-3.6..0.0).contains(&b) {
        if b >= 0.0 && s.there(foe) {
            let top = s.top(foe);
            let age = b * s.beat;
            fx.blow((top.0, top.1 + 10.0, top.2 + 6.0), None, VIOLET, 0.75, age, p.sn.into());
            fx.shock(s.foot(foe), 90.0, seg(age, 0.0, 0.4), VIOLET);
        }
        return;
    }
    let steps = [(-3.0, 0.32), (-2.0, 0.26), (-1.0, 0.24), (0.0, 0.18)];
    let down: f64 = steps.iter().map(|&(at, by)| by * eo(seg(b, at - 0.35, at))).sum();
    let (x, y, h) = over(s, foe);
    let size = room_for(s, (x, y));
    let jerk = steps.iter().map(|&(at, _)| hop(b, at, at + 0.4)).sum::<f64>();
    // (just out of sight before the first of them)
    let high = (headroom(s, up((x, y), 0.0)) - h).max(90.0) + 90.0;
    let tip = (x, y, h + high * (1.0 - down) - 5.0 * jerk);
    let roll = 0.05 * wave(0.5 * b);
    strings(fx, tip, roll, size, [None; 4]);
    great_blade(fx, tip, roll, size);
    let near = down * down;
    fx.pool(s.foot(foe), 70.0, VIOLET, 0.9 * near);
}

/// The big blade over somebody, until it falls and has split the square.
fn on_four_strings(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let fall = it.all("fall").next();
    let late = fall.map_or(b - it.goes, |t| b - t.b);
    let snaps: Vec<&Told> = it.all("snap").collect();
    // each snap is one of the four; what holds it still goes with the last
    let mut gone = [None; 4];
    for (i, g) in gone.iter_mut().enumerate() {
        let own = snaps.get(i).map(|t| b - t.b).filter(|&u| u >= 0.0);
        *g = own.or((late > -0.16).then_some(late + 0.16));
    }
    for (i, t) in snaps.iter().enumerate().take(4) {
        let Some(u) = after(b, t.b, 0.55) else { continue };
        let size = room_for(s, s.foot(foe));
        let at = Place::facing(over(s, foe), 0.0).point((size * TIED[i].0, size * TIED[i].1 + 16.0));
        gleam(fx, behind(at, -40.0), 40.0 * (1.0 - u), 0.7 * u, WHITE);
        fx.ring3(behind(at, -20.0), 10.0 + 34.0 * eo(u), 5.0, PALE, 1.0 - u);
    }
    if late < 0.0 {
        if !s.there(foe) {
            return;
        }
        hanging(fx, s, it, foe, b, late, gone);
        return;
    }
    let Some(&q) = fall.and_then(|t| t.sq.first()) else {
        return;
    };
    split(fx, s, s.at(q), late, it.id);
}

/// It hangs over fighter `foe`; `late` is how many beats ago it fell (below 0 as it hangs).
fn hanging(fx: &mut Fx, s: &Scene, it: &Stay, foe: usize, b: f64, late: f64, gone: [Option<f64>; 4]) {
    let (x, y, h) = over(s, foe);
    let size = room_for(s, (x, y));
    let left = it.last("snap", b).map_or(4.0, |t| t.n);
    // it swings after whom it hangs over, the more the fewer strings there are
    let was = s.foot_at(foe, s.t - 0.09);
    let swing = [0.0, 0.17, 0.10, 0.06, 0.03][left as usize % 5] * wave(0.5 * b);
    let tug = it
        .last("snap", b)
        .map_or(0.0, |t| 0.16 * dmath::exp(-3.0 * (b - t.b)) * wave(1.5 * (b - t.b)));
    let roll = swing + tug + ((x - was.0) * 0.007).clamp(-0.3, 0.3);
    // (the last string is gone, and it hangs there a moment all the same)
    let up_now = 16.0 * eo(seg(late, -0.45, -0.18));
    let drop = ei(seg(late, -0.14, 0.0));
    let tip = (x, y, lerp(h + 3.0 + 3.0 * wave(0.5 * b) + up_now, 0.0, drop));
    let roll = roll * (1.0 - drop);
    strings(fx, tip, roll, size, gone);
    great_blade(fx, tip, roll, size);
    if drop > 0.0 {
        fx.streaks(up((x, y), tip.2 + 120.0), dmath::PI / 2.0, 90.0, 30.0, PALE, drop);
    }
    fx.pool((x, y), 62.0, VIOLET, 0.55 - 0.2 * b.rem_euclid(1.0));
}

/// The blade has come down on `q`, `b` beats ago: the square is split by violet light, and the blade dissolves in it.
fn split(fx: &mut Fx, s: &Scene, q: (f64, f64), b: f64, seed: u32) {
    let age = b * s.beat;
    let size = room_for(s, q);
    let left = 1.0 - seg(b, 0.9, 1.5);
    if left > 0.0 {
        let shake = 0.06 * quiver(b);
        great_blade(fx, (q.0, q.1 - 10.0, -4.0), shake, size * left);
    }
    let k = 1.0 - seg(b, 0.2, 1.6);
    if k > 0.0 {
        // a crack from edge to edge, and light out of it
        let zig: Vec<(f64, f64)> = (0..=6)
            .map(|i| {
                let u = f64::from(i) / 6.0;
                let off = if i % 2 == 0 { -9.0 } else { 9.0 };
                (q.0 + off * (1.0 - (2.0 * u - 1.0).abs()), q.1 - 78.0 + 156.0 * u)
            })
            .collect();
        for w in zig.windows(2) {
            fx.floor().line(w[0], w[1], 17.0 * k, INK, 0.9);
            fx.floor().line(w[0], w[1], 10.0 * k, PALE, 1.0);
            fx.light().line(w[0], w[1], 22.0 * k, VIOLET, 0.8);
        }
        fx.pool(q, 130.0, VIOLET, 1.4 * k);
        fx.lit(up(q, 70.0), VIOLET, 3.0 * k * k, 150.0);
    }
    let blow = (q.0, q.1 + 34.0, 40.0);
    fx.blow(blow, None, VIOLET, 1.6, age, u64::from(seed) * 7);
    fx.chips(up(q, 20.0), None, age, 0.9, 12, 380.0, WOOD, seed.into());
    fx.dust(q, 104.0, seg(b, 0.0, 1.4), u64::from(seed) * 3);
    fx.shock(q, 210.0, seg(age, 0.0, 0.5), VIOLET);
    if let Some(u) = after(b, 0.0, 0.5) {
        let w = 46.0 * (1.0 - u) * (1.0 - u);
        stroke(fx, up((q.0, q.1 + 20.0), 0.0), up((q.0, q.1 + 20.0), 330.0), w, 1.0);
    }
    for i in 0..6u32 {
        let d = |n: u64| dice(seed, 10 * u64::from(i) + n);
        let Some(u) = after(b, 0.9 + 0.3 * d(0), 0.7) else {
            continue;
        };
        let at = (q.0 + 60.0 * (d(1) - 0.5), q.1 + 10.0, 30.0 + 190.0 * d(2) + 60.0 * u);
        gleam(fx, at, 20.0 * bump(u), u, PALE);
    }
}

/// Whoever it falls on is driven into the boards, and pops out again.
fn under_the_blade(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let Some(fall) = it.all("fall").next() else {
        return Body::SAME;
    };
    let late = b - fall.b;
    if late < 0.0 {
        // it knows, and makes itself small
        let k = 0.16 * seg(late, -0.45, -0.1);
        return Body {
            squash: (1.0 + 0.5 * k, 1.0 - k),
            ..Body::SAME
        };
    }
    let down = 1.0 - seg(late, 1.05, 1.25);
    let out = hop(late, 1.2, 1.75);
    Body {
        by: (0.0, 0.0, -40.0 * down + 46.0 * out),
        squash: (1.0 + 0.16 * down - 0.1 * out, 1.0 - 0.12 * down + 0.12 * out),
        ..Body::SAME
    }
}
