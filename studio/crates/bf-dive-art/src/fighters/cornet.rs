//! Cornet, the hustler: a red plunger that puts the floor somewhere else, a derby everybody pays into, three hats one of which
//! hides it, and five plungers that hang in the air while the band stops.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => swaps_the_floor(fx, s, p, b),
        Slot::Lv2 => the_hat_goes_round(fx, s, p, b),
        Slot::Lv3 => three_hats(fx, s, p, b),
        Slot::Low => time_stands(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "hats" {
        two_hats(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => on_the_lid(s, p, b, who),
        Slot::Lv2 => pays(s, p, b, who),
        Slot::Lv3 => guesses(s, p, b, who),
        Slot::Low => from_five_sides(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "hats" && who == it.by {
        under_a_hat(s, it, b)
    } else {
        Body::SAME
    }
}

const RUBBER: V3 = [236.0, 40.0, 40.0];
const RIM: V3 = [170.0, 20.0, 36.0];
const SHINE: V3 = [255.0, 158.0, 146.0];
const STICK: V3 = [246.0, 200.0, 116.0];
const FELT: V3 = [58.0, 52.0, 82.0];
const SHEEN: V3 = [128.0, 120.0, 168.0];
const LINING: V3 = [22.0, 14.0, 32.0];
const BAND: V3 = [240.0, 50.0, 56.0];
const GLOVE: V3 = [250.0, 248.0, 255.0];
const DARK_GOLD: V3 = [208.0, 134.0, 26.0];
const COIN_EDGE: V3 = [112.0, 58.0, 12.0];
const COIN_FACE: V3 = [240.0, 166.0, 34.0];
const STEEL: V3 = [196.0, 206.0, 226.0];
const INK_RED: V3 = [112.0, 8.0, 30.0];
const SLEEVE: V3 = [74.0, 68.0, 126.0];

const PI: f64 = dmath::PI;

/// Slow, fast, slow.
fn eased(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Which way something falls over on the screen that goes toward `way` over the floor: 1 to the right, -1 to the left.
fn leans(way: f64) -> f64 {
    if dmath::cos(way) < -0.05 { -1.0 } else { 1.0 }
}

/// How far the page has to be turned to point from `p` to `q` on the screen (0 up, clockwise).
fn points(p: P3, q: P3) -> f64 {
    dmath::atan2(q.0 - p.0, (q.2 - p.2) - (q.1 - p.1))
}

/// A page that is pressed `w` wide and `h` high.
fn pressed(page: Place, w: f64, h: f64) -> Place {
    let by = |v: P3, k: f64| (v.0 * k, v.1 * k, v.2 * k);
    Place {
        at: page.at,
        x: by(page.x, w),
        y: by(page.y, h),
    }
}

/// The plunger: the open side of its red cup looks down the page and lies `off` above its middle, its stick (`long`, without
/// the cup) goes up. `flat` is how far the cup is pressed together, below 0: pulled long.
fn plunger(fx: &mut Fx, page: Place, off: f64, size: f64, flat: f64, long: f64) {
    if size < 0.05 {
        return;
    }
    let off = off / size;
    let (w, h) = (1.0 + 0.26 * flat, 1.0 - 0.52 * flat);
    let q = |x: f64, y: f64| (x * w, off + y * h);
    let neck = off + 58.0 * h;
    let mut t = Tool::sized(page, size);
    if long > 0.0 {
        t.rod((0.0, neck - 8.0), (0.0, neck + long), 7.5, STICK)
            .dot((0.0, neck + long), 11.0, STICK);
    }
    t.slab(
        &[
            q(-45.0, 4.0),
            q(-44.0, 22.0),
            q(-35.0, 40.0),
            q(-18.0, 50.0),
            q(-13.0, 64.0),
            q(13.0, 64.0),
            q(18.0, 50.0),
            q(35.0, 40.0),
            q(44.0, 22.0),
            q(45.0, 4.0),
        ],
        RUBBER,
    )
    .rod(q(-45.0, 4.0), q(45.0, 4.0), 8.0, RIM)
    .rod(q(-29.0, 20.0), q(-19.0, 35.0), 4.6, SHINE);
    fx.tool(t);
}

/// The plunger for the floor: the rim of its cup lies along the page, and its stick leans from there by `lean`. In the air
/// (`open`) one sees into the cup, on the boards it is shut and sits on them. `flat` and `long` as for [`plunger`]. Tells
/// where the end of its stick is.
fn floor_plunger(fx: &mut Fx, page: Place, lean: f64, (size, long): (f64, f64), flat: f64, open: bool) -> P3 {
    let (w, h) = (1.0 + 0.24 * flat, 1.0 - 0.48 * flat);
    let bend = 0.85 * dmath::tan(lean.clamp(-0.9, 0.9));
    let q = |x: f64, y: f64| (x * w + bend * y * h, y * h);
    let neck = q(0.0, 60.0);
    let (up_x, up_y) = (dmath::sin(lean), dmath::cos(lean));
    let end = (neck.0 + long * up_x, neck.1 + long * up_y);
    let grip = page.point((size * end.0, size * end.1));
    if size < 0.05 {
        return grip;
    }
    // the front of its rim, `y` up
    let front = |y: f64, rx: f64, ry: f64| -> Vec<(f64, f64)> {
        (0..=8)
            .map(|i| f64::from(i) / 4.0 - 1.0)
            .map(|u| q(rx * u, y - ry * (1.0 - u * u).sqrt()))
            .collect()
    };
    let left = [(-38.0, 20.0), (-31.0, 36.0), (-17.0, 47.0), (-13.0, 62.0)];
    let mut cup = front(6.0, 39.0, 12.0);
    cup.extend(left.iter().map(|&(x, y)| q(-x, y)));
    cup.extend(left.iter().rev().map(|&(x, y)| q(x, y)));
    let mut t = Tool::sized(page, size);
    t.rod((neck.0 - 9.0 * up_x, neck.1 - 9.0 * up_y), end, 7.5, STICK);
    t.dot(end, 11.0, STICK);
    if !open {
        t.oval(q(0.0, 3.0), 47.0 * w, 16.0, RIM);
    }
    t.slab(&cup, RUBBER);
    // its dark side, its ribs and a shine
    t.slab(
        &[
            q(21.0, -4.0),
            q(39.0, 6.0),
            q(38.0, 20.0),
            q(31.0, 36.0),
            q(17.0, 47.0),
            q(13.0, 62.0),
            q(4.0, 62.0),
            q(6.0, 46.0),
            q(17.0, 30.0),
        ],
        RIM,
    )
    .flat();
    t.rod(q(-15.0, 47.0), q(15.0, 47.0), 2.2, INK_RED).flat();
    t.rod(q(-27.0, 14.0), q(-20.0, 33.0), 4.6, SHINE).flat();
    if open {
        t.oval(q(0.0, 3.0), 47.0 * w, 15.0, RIM);
        t.oval(q(0.0, 1.0), 37.0 * w, 9.0, LINING).flat();
    }
    fx.tool(t);
    grip
}

/// Its white glove at `at`, the fingers toward `a` on the screen (0 up, clockwise), `open` from a fist (0) to a hand (1).
fn glove(fx: &mut Fx, at: P3, a: f64, open: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, a), size);
    t.slab(&[(-13.0, -18.0), (-19.0, -34.0), (19.0, -34.0), (13.0, -18.0)], BAND);
    for i in -1..=1 {
        let i = f64::from(i);
        let tip = (i * lerp(10.0, 16.0, open), lerp(8.0, 28.0, open));
        t.rod((i * 10.0, 3.0), tip, 8.0, GLOVE);
    }
    t.oval((0.0, -6.0), 20.0, 18.0, GLOVE).rod(
        (-14.0, -6.0),
        (lerp(-8.0, -30.0, open), lerp(5.0, 9.0, open)),
        7.5,
        GLOVE,
    );
    fx.tool(t);
}

/// Its long arm from its ball to the fist that holds something at `to`: a sleeve, and the glove at the end of it.
fn arm(fx: &mut Fx, s: &Scene, who: usize, side: f64, to: P3, k: f64) {
    let Some(((x, y, h), r)) = s.ball(who) else { return };
    let from = (x + side * 0.8 * r, y + 6.0, h - 4.0);
    // (a long one bends more)
    let bend = (0.16 * dmath::hypot(to.0 - from.0, to.2 - from.2 - to.1 + from.1)).min(34.0);
    let on = |u: f64| {
        let (x, y, h) = between(from, to, u);
        (x, y, h + bend * bump(u))
    };
    // (the fist comes out of the sleeve the way that goes)
    let way = points(on(0.75), to);
    if k > 0.15 {
        let pts: Vec<(P3, f64)> = (0..=8).map(|i| (on(0.94 * f64::from(i) / 8.0), 10.0 * k)).collect();
        fx.pipe(&pts, SLEEVE, 0.0);
    }
    glove(fx, behind(to, -0.8 * (from.1 - to.1).max(5.0)), way, 0.0, k);
}

/// Where its glove is, beside its ball toward `side`.
fn its_hand(s: &Scene, who: usize, side: f64) -> P3 {
    let ((x, y, h), r) = s.ball(who).unwrap_or(((0.0, 0.0, -400.0), MID));
    (x + side * (r + 18.0), y + 18.0, h + 2.0)
}

/// Its derby: the brim lies round the middle of the page, the crown goes up it.
fn derby(fx: &mut Fx, page: Place, size: f64, fat: f64) {
    if size < 0.05 {
        return;
    }
    let (w, h) = (39.0 * fat, 50.0 + 12.0 * fat);
    // the front of a ring round the crown, seen from above, `y` up
    let front = |y: f64| {
        (0..=8)
            .map(move |i| f64::from(i) / 4.0 - 1.0)
            .map(move |u| (w * u, y - 11.0 * (1.0 - u * u).sqrt()))
    };
    let over = (0..=10).map(|i| f64::from(i) * PI / 10.0);
    let crown: Vec<(f64, f64)> = front(8.0)
        .chain(over.map(|a| (w * dmath::cos(a), 8.0 + h * dmath::sin(a))))
        .collect();
    let mut top: Vec<(f64, f64)> = front(25.0).collect();
    top.reverse();
    let band: Vec<(f64, f64)> = front(8.0).chain(top).collect();
    let mut t = Tool::sized(page, size);
    t.oval((0.0, 2.0), 27.0 + w, 20.0, FELT)
        .slab(&crown, FELT)
        .slab(&band, BAND)
        .rod((-0.62 * w, 8.0 + 0.56 * h), (-0.34 * w, 8.0 + 0.80 * h), 4.6, SHEEN);
    fx.tool(t);
}

/// The same derby upside down: one looks into it, `full` (0 to 1) of coins. The brim lies round the middle of the page.
fn open_hat(fx: &mut Fx, page: Place, size: f64, fat: f64, full: f64) {
    if size < 0.05 {
        return;
    }
    let (rx, ry) = (41.0 * fat, 33.0 * (0.25 + 0.75 * fat));
    let c = -0.72 * ry;
    // the front of a ring round it at height `y`
    let ring = |y: f64, i: i32| {
        let u = f64::from(i) / 4.0 - 1.0;
        let d = ((y - c) / ry).clamp(-0.98, 0.98);
        (rx * (1.0 - d * d).sqrt() * u, y - 12.0 * (1.0 - u * u).sqrt())
    };
    let band: Vec<(f64, f64)> = (0..=8)
        .map(|i| ring(-20.0, i))
        .chain((0..=8).rev().map(|i| ring(-3.0, i)))
        .collect();
    let mut t = Tool::sized(page, size);
    t.oval((0.0, c), rx, ry, FELT)
        .slab(&band, BAND)
        .rod((-0.66 * rx, c - 0.30 * ry), (-0.42 * rx, c - 0.62 * ry), 4.6, SHEEN)
        .oval((0.0, 0.0), 28.0 + 38.0 * fat.sqrt(), 20.0, FELT)
        .oval((0.0, 1.0), 6.0 + 38.0 * fat.sqrt(), 12.0, LINING);
    if full > 0.02 {
        let wide = 38.0 * fat.sqrt() - 6.0;
        for i in 0..5 {
            let u = f64::from(i) / 2.0 - 1.0;
            let y = 2.0 + 15.0 * full * (1.0 - 0.7 * u * u);
            t.oval((u * wide, y), 13.0, 9.0, if i % 2 == 0 { GOLD } else { DARK_GOLD });
        }
        t.oval((0.0, 4.0 + 20.0 * full), 14.0, 9.5, GOLD);
    }
    fx.tool(t);
}

/// A gold coin that spins (`spin` in turns).
fn coin(fx: &mut Fx, at: P3, r: f64, spin: f64) {
    if r < 3.0 {
        return;
    }
    let thin = wave(spin).abs().max(0.3);
    let mut t = Tool::new(Place::facing(at, 0.4 * wave(0.37 * spin)));
    t.oval((0.0, 0.0), r * thin, r, GOLD)
        .oval((0.0, 0.0), 0.55 * r * thin, 0.58 * r, DARK_GOLD);
    fx.tool(t);
}

// ---- Plunger

/// When the cup sticks, when the lid comes loose, and when it goes over.
const SMACK: f64 = -2.0;
const LOOSE: f64 = -1.4;
const OVER: f64 = -0.62;
/// How long both of them still hop after the slam.
const HOPS_ON: f64 = 0.34;

/// The two squares at beat `b`: the lifted one, and the other one. They go round each other like two cups in a shell game,
/// the high one behind.
fn lids(s: &Scene, t: &Told, b: f64, side: f64) -> Option<(Plate, Plate)> {
    let (&a, &z) = (t.sq.first()?, t.sq.get(1)?);
    let (pa, pz) = (s.at(a), s.at(z));
    let mid = along(pa, pz, 0.5);
    // (in the back rows the high one goes round before the other one)
    let back = if headroom(s, up((mid.0, mid.1 - 60.0), 0.0)) > 190.0 {
        1.0
    } else {
        -1.0
    };
    let to = |p: (f64, f64), turn: f64| {
        let v = (p.0 - mid.0, p.1 - mid.1);
        let way = if pa.0 > mid.0 + 1.0 { -back } else { back };
        let (c, k) = (dmath::cos(PI * turn), 1.35 * way * dmath::sin(PI * turn));
        (mid.0 + v.0 * c - v.1 * k, mid.1 + v.1 * c + v.0 * k)
    };
    let u = eased(seg(b, OVER, 0.0));
    let rise = spring(seg(b, LOOSE, LOOSE + 0.55));
    let on = to(pa, u);
    let most = (headroom(s, up(on, 0.0)) - 100.0).clamp(40.0, 92.0);
    let high = most * rise * (1.0 - ei(seg(b, -0.26, 0.0))) + 15.0 * hop(b, 0.0, HOPS_ON);
    let lid = Plate::of(s, &[a])
        .to((on.0, on.1, high))
        .tipped(0.0, leans_up(b, side))
        .glowing(GOLD, 0.55 * there(b, LOOSE, 0.12, 0.2));
    let on = to(pz, u);
    let low = 30.0 * hop(b, OVER, 0.0) + 11.0 * hop(b, 0.0, 0.8 * HOPS_ON);
    let other = Plate::of(s, &[z])
        .to((on.0, on.1, low))
        .tipped(0.0, 0.24 * hop(b, OVER, 0.0) * leans(angle(pa, pz)));
    Some((lid, other))
}

/// How far the right side of the lifted square is up: it hangs on the plunger, which sticks toward `-side`, and swings.
fn leans_up(b: f64, side: f64) -> f64 {
    there(b, LOOSE - 0.35, -0.05, 0.3) * (0.08 * wave(1.6 * b) - 0.17 * side)
}

fn on_the_lid(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("lifted") else { return Body::SAME };
    let Some(place) = t.who.iter().position(|&v| v == who) else {
        // it leans back and pulls
        let (Some(&a), true) = (t.sq.first(), who == p.who) else {
            return Body::SAME;
        };
        let side = leans(angle(s.at(p.at), s.at(a)));
        let pulls = there(b, -1.75, -0.2, 0.3);
        return Body {
            roll: -side * (13.0 * pulls - 9.0 * hop(b, -2.5, -1.8)),
            by: (-side * 9.0 * pulls, 0.0, 0.0),
            ..Body::SAME
        };
    };
    let side = t.sq.first().map_or(1.0, |&a| leans(angle(s.at(p.at), s.at(a))));
    let Some((lid, other)) = lids(s, t, b, side) else {
        return Body::SAME;
    };
    // (the cup needs a corner of the square)
    let aside = if place == 0 {
        there(b, SMACK - 0.06, 0.75, 0.2)
    } else {
        0.0
    };
    let aside = (15.0 * side * aside, -8.0 * aside);
    let from = if place == 0 { LOOSE - 0.35 } else { OVER };
    let (plate, on) = if place == 0 { (lid, t.sq[0]) } else { (other, t.sq[1]) };
    if !(from..HOPS_ON).contains(&b) {
        // (one more little hop, and it stands)
        let k = if b > 0.0 { hop(b, HOPS_ON, HOPS_ON + 0.4) } else { 0.0 };
        return Body {
            by: (aside.0, aside.1, 16.0 * k),
            ..Body::SAME
        };
    }
    let much = if place == 0 { 1.0 } else { 0.5 };
    let rides = plate.rides(s, who, s.at(on));
    let flat = much * (0.42 * (1.0 - eo(seg(b, 0.0, 0.32))) * seg(b, -0.04, 0.0) - 0.16 * hop(b, -0.3, 0.0));
    let air = much * hop(b, 0.04, HOPS_ON + 0.1);
    Body {
        by: (
            rides.by.0 + aside.0,
            rides.by.1 + aside.1,
            rides.by.2 + 34.0 * air + much * 26.0 * hop(b, -0.34, 0.0),
        ),
        roll: rides.roll + 15.0 * much * wave(1.3 * b + 0.2) * there(b, from, 0.0, 0.2),
        squash: (1.0 + 0.8 * flat, 1.0 - flat),
        ..rides
    }
}

fn swaps_the_floor(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("lifted") else { return };
    let (Some(&a), Some(&z), Some(&foe)) = (t.sq.first(), t.sq.get(1), t.who.first()) else {
        return;
    };
    let (pa, pz, me) = (s.at(a), s.at(z), s.at(p.at));
    let (side, seed) = (leans(angle(me, pa)), u64::from(p.sn));
    let Some((lid, other)) = lids(s, t, b, side) else {
        return;
    };
    // the two squares
    if ((LOOSE - 0.35)..HOPS_ON).contains(&b) {
        let mut holes = vec![a];
        if b > OVER {
            holes.push(z);
        }
        Hole::of(s, &holes[..1])
            .open(eo(seg(b, LOOSE - 0.1, LOOSE + 0.12)))
            .draw(fx);
        if b > OVER {
            Hole::of(s, &holes[1..]).draw(fx);
            let other = match t.who.get(1) {
                Some(&v) => other.ring(s, v, pz),
                None => other,
            };
            other.draw(fx);
        }
        lid.clone().ring(s, foe, pa).draw(fx);
    }
    // the plunger sticks on the corner that is nearest to it: its rim lies on the boards, its stick leans to the hand
    let spot = lid.at((pa.0 - side * 20.0, pa.1 + 27.0, 0.0));
    let (lies, lean) = (-0.71 * leans_up(b, side), -side * 0.44);
    let hand = its_hand(s, p.who, side);
    let look = (0.70, 104.0);
    // (not before its turn: it may still be under one of its hats)
    let k = spring(seg(b, -3.0, -2.7));
    if b < SMACK {
        let wind = eo(seg(b, -2.95, -2.55));
        let u = ei(seg(b, -2.5, SMACK));
        let back = moved(hand, (side * (16.0 - 24.0 * wind), 0.0, 10.0 + 54.0 * wind));
        let at = between(back, spot, u);
        let page = Place::facing(
            (at.0, at.1, at.2 + 58.0 * bump(u)),
            lerp(-side * (0.3 + 0.7 * wind), 0.0, u),
        );
        let long = -0.25 * hop(b, -2.5, SMACK);
        let grip = floor_plunger(fx, page, lean * u, (look.0 * k, look.1), long, true);
        arm(fx, s, p.who, side, grip, k);
    } else {
        let lets_go = seg(b, 0.42, 0.95);
        let sticks = spring(seg(b, SMACK, SMACK + 0.4));
        let pull = there(b, SMACK + 0.35, LOOSE + 0.1, 0.12);
        let flat = lerp(1.0, 0.25, sticks) - 0.55 * pull + 0.7 * hop(b, -0.05, 0.3);
        let away = between(spot, moved(hand, (side * 10.0, 0.0, 16.0)), eo(lets_go));
        let page = Place::facing(
            (away.0, away.1, away.2 + 44.0 * bump(lets_go)),
            lies - side * 0.8 * lets_go,
        );
        let gone = 1.0 - ei(seg(b, 0.95, 1.35));
        let lean = (lean - lies) * (1.0 - lets_go);
        let grip = floor_plunger(
            fx,
            page,
            lean,
            (look.0 * gone, look.1),
            flat * (1.0 - lets_go),
            lets_go > 0.0,
        );
        arm(fx, s, p.who, side, grip, gone);
        if let Some(u) = after(b, SMACK, 0.5) {
            fx.shock((spot.0, spot.1), 96.0, u, RUBBER);
            fx.star(
                up((spot.0, spot.1 + 4.0), 20.0),
                62.0,
                SHINE,
                u * 0.5 * s.beat,
                seed + 1,
            );
        }
        if let Some(u) = after(b, 0.42, 0.4) {
            fx.ring3(spot, 20.0 + 50.0 * u, 9.0 * (1.0 - u), SHINE, 1.0 - u);
        }
    }
    // it comes out of the floor
    let loose = b - LOOSE;
    if (0.0..1.2).contains(&loose) {
        fx.chips(up(pa, 8.0), None, loose * s.beat, 0.7, 9, 230.0, CRUMB, seed + 2);
        fx.dust(pa, 84.0, seg(loose, 0.0, 0.8), seed + 3);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up((pz.0, pz.1 + 30.0), 14.0), None, GOLD, 1.3, age, seed + 4);
        fx.shock(pz, 150.0, seg(b, 0.0, 0.7), GOLD);
        fx.chips(up(pz, 8.0), None, age, 0.8, 10, 280.0, CRUMB, seed + 5);
        fx.dust(pz, 104.0, seg(b, 0.0, 1.1), seed + 6);
        fx.dust(pa, 70.0, seg(b, 0.0, 0.9), seed + 7);
        fx.shock(pa, 88.0, seg(b, 0.0, 0.6), WHITE);
        if let Some(&v) = t.who.get(1) {
            fx.blow(up((pa.0, pa.1 + 30.0), 16.0), None, WHITE, 0.8, age, seed + 8);
            dizzy(fx, s.top(v), 0.6 * b, there(b, 0.2, 1.3, 0.2), GOLD);
        }
        dizzy(fx, s.top(foe), 0.7 * b, there(b, 0.2, 1.6, 0.2), GOLD);
    }
}

// ---- PASS THE HAT

/// When somebody pays.
const PAYS: [f64; 3] = [-3.0, -2.0, -1.0];
/// How far the hat is turned over when it pours.
const POURS: f64 = 1.95;

/// Where the hat lands: beside each one who pays, and on which side of it.
fn landings(s: &Scene, t: &Told) -> Vec<((f64, f64), f64)> {
    let mut all: Vec<((f64, f64), f64)> = Vec::new();
    let Some(&first) = t.sq.first() else { return all };
    let mut from = s.at(first);
    for (i, &sq) in t.sq.iter().skip(1).enumerate() {
        let at = s.at(sq);
        let again = i > 0 && t.who.get(i) == t.who.get(i - 1);
        let mut side = match all.last() {
            Some(last) if again => -last.1,
            _ if from.0 > at.0 + 1.0 => 1.0,
            _ => -1.0,
        };
        // (not where there is no stage)
        let there = |side: f64| s.geo.on(i32::from(sq.c) + side as i32, i32::from(sq.r));
        if !there(side) && there(-side) {
            side = -side;
        }
        all.push(((at.0 + side * 66.0, at.1 + 34.0), side));
        from = at;
    }
    all
}

/// How fat the hat is: it swells with every payment.
fn fat(b: f64, n: usize) -> f64 {
    let more = |t: &f64| 0.30 * spring(seg(b, t + 0.16, t + 0.5));
    1.0 + PAYS.iter().take(n).map(more).sum::<f64>()
}

fn pays(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("hat") else { return Body::SAME };
    let mut all = Body::SAME;
    if who == p.who {
        // it throws the hat with a nod, and gets it back
        all.squash.1 -= 0.16 * hop(b, -3.9, -3.55) + 0.14 * hop(b, 1.1, 1.4);
        all.by.2 += 16.0 * hop(b, -3.6, -3.1);
        return all;
    }
    for ((i, &v), on) in t.who.iter().enumerate().zip(landings(s, t)) {
        if v == who {
            // turned over, and shaken out
            let at = PAYS[i];
            let k = hop(b, at - 0.02, at + 0.46);
            all.roll += on.1 * (38.0 * k + 9.0 * k * wave(7.0 * b));
            all.by.2 += 24.0 * k;
        }
    }
    if p.told("tips").and_then(|t| t.who.first()) == Some(&who) && b >= 0.0 {
        let flat = 0.46 * (1.0 - eo(seg(b, 0.0, 0.4)));
        all.squash = (1.0 + 0.7 * flat, 1.0 - flat);
        all.by.2 -= MID * flat;
        // it wriggles in it up to its neck, and shakes it off
        all.roll += 11.0 * wave(2.0 * b) * there(b, 0.4, 1.6, 0.2);
        all.by.2 += 26.0 * hop(b, 1.25, 1.75);
    }
    all
}

/// The heap of gold round somebody at `q`, `k` high at beat `b`: one coin beside the other, the lower ones nearer.
fn heap(fx: &mut Fx, q: (f64, f64), k: f64, seed: u32, b: f64) {
    if k < 0.03 {
        return;
    }
    // how many lie beside each other, how far out, and how high
    let behind = [(3, 26.0, 62.0), (4, 50.0, 42.0), (5, 70.0, 22.0)];
    let before = [(3, 24.0, 50.0), (4, 46.0, 36.0), (5, 66.0, 21.0), (6, 84.0, 5.0)];
    for (rows, y, at) in [(&behind[..], -24.0, 40), (&before[..], 46.0, 90)] {
        let mut t = Tool::new(Place::facing((q.0, q.1 + y, 0.0), 0.0));
        // (what lies under them)
        let top = rows[0].2;
        let wide = rows[rows.len() - 1].1;
        t.slab(
            &[
                (-wide, -6.0),
                (-0.72 * wide, 0.62 * top * k),
                (-0.3 * wide, top * k),
                (0.3 * wide, top * k),
                (0.72 * wide, 0.62 * top * k),
                (wide, -6.0),
            ],
            DARK_GOLD,
        );
        let mut n = at;
        for &(many, wide, high) in rows {
            for i in 0..many {
                n += 1;
                let r = |j: u64| dice(seed, 7 * n + j);
                let u = 2.0 * f64::from(i) / f64::from(many - 1) - 1.0;
                let c = (u * wide + 7.0 * (r(0) - 0.5), k * (high + 7.0 * (r(1) - 0.5)));
                // (some lie flat, some lean and show their face)
                let (rx, ry) = (15.5 - 2.5 * r(3), 8.0 + 6.5 * r(2));
                t.oval((c.0, c.1 - 1.2), rx + 2.8, ry + 2.8, COIN_EDGE).flat();
                t.oval(c, rx, ry, GOLD).flat();
                t.oval(c, 0.62 * rx, 0.60 * ry, COIN_FACE).flat();
            }
        }
        // and it glitters
        for i in 0..2u64 {
            let c = (
                wide * (1.1 * dice(seed, at + i) - 0.55),
                top * k * (0.3 + 0.5 * dice(seed, at + i + 5)),
            );
            let far = 11.0 * wave(0.8 * b + 0.37 * (i + at) as f64).max(0.0);
            t.rod((c.0 - far, c.1), (c.0 + far, c.1), 1.6, WHITE).flat();
            t.rod((c.0, c.1 - far), (c.0, c.1 + far), 1.6, WHITE).flat();
        }
        fx.tool(t);
    }
}

fn the_hat_goes_round(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("hat") else { return };
    let at = landings(s, t);
    let n = at.len();
    let Some(tips) = p.told("tips").filter(|_| n > 0) else {
        return;
    };
    let (Some(&sq), Some(&last)) = (tips.sq.first(), tips.who.first()) else {
        return;
    };
    let (on, seed) = (s.at(sq), u64::from(p.sn));
    let size = 0.94;
    let deep = |b: f64| 33.0 * (0.25 + 0.75 * fat(b, n)) * 1.66;
    let stands = |i: usize| up(at[i].0, deep(b) * size);
    let head = |s: &Scene| {
        let (x, y, h) = s.top(p.who);
        (x, y + 4.0, h - 12.0)
    };
    // over the last one, as high as there is room
    let room = headroom(s, up((on.0, on.1), 0.0)) - 70.0;
    // (from the side where it stood: so one sees it pour, and the one under it)
    let side = at[n - 1].1;
    let over = (on.0 + 76.0 * side, on.1 + 10.0, room.clamp(100.0, 156.0));
    let fat = fat(b, n);
    let full =
        (0.34 * PAYS.iter().take(n).filter(|&&t| b > t + 0.2).count() as f64).min(1.0) * (1.0 - seg(b, 0.1, 0.45));
    // where the hat is now, and how far it is turned over (0: open side up)
    let next = PAYS.iter().take(n).position(|&t| b < t);
    let (mut place, mut roll, mut press) = match next {
        Some(0) => {
            let u = seg(b, -3.65, PAYS[0]);
            let place = Throw::new(head(s), stands(0), 96.0).in_view(s, 60.0).at(eased(u));
            (place, PI * (1.0 - eased(seg(u, 0.0, 0.8))), 0.0)
        }
        Some(i) => {
            let u = seg(b, PAYS[i] - 0.52, PAYS[i]);
            let place = Throw::new(stands(i - 1), stands(i), 84.0).in_view(s, 60.0).at(u);
            let press = 0.26 * hop(b, PAYS[i] - 0.66, PAYS[i] - 0.48);
            (place, 0.35 * at[i].1 * bump(u) * -1.0, press)
        }
        None => {
            let up_there = PAYS[n - 1] + 0.48;
            let u = seg(b, up_there, -0.24);
            let place = Throw::new(stands(n - 1), over, 30.0).at(eased(u));
            let press = 0.26 * hop(b, up_there - 0.14, up_there + 0.04);
            // it pours, and shakes the last ones out
            let shakes = 0.16 * wave(4.0 * b) * there(b, 0.02, 0.5, 0.08);
            let roll = side * (0.3 * hop(b, -0.42, -0.1) - POURS * eased(seg(b, -0.17, 0.07)) + shakes);
            (place, roll, press)
        }
    };
    if let Some(landed) = PAYS.iter().take(n).find_map(|&t| after(b, t, 0.3)) {
        press += 0.34 * (1.0 - eo(landed));
    }
    if b > 0.5 {
        // empty again, and home on its own head
        let u = eased(seg(b, 0.55, 1.15));
        place = Throw::new(over, head(s), 60.0).in_view(s, 60.0).at(u);
        roll = -side * lerp(POURS, PI, eased(seg(b, 0.55, 0.85)));
    }
    let empties = eo(seg(b, 0.0, 0.5));
    let fat = lerp(fat, 1.0, empties);
    let small = lerp(1.0, 0.72, seg(b, 0.6, 1.1)).min(lerp(0.72, 1.0, seg(b, -3.65, -3.2)));
    let there = spring(seg(b, -4.0, -3.7)) * (1.0 - ei(seg(b, 1.7, 2.0)));
    let turned = roll.abs() > if b > -1.0 { 0.5 * (POURS + PI) } else { 0.5 * PI };
    let page = Place::facing(place, if turned { roll - PI * roll.signum() } else { roll });
    // (it stands on its crown when it is pressed)
    let page = pressed(page, 1.0 + 0.5 * press, 1.0 - press);
    let down = -deep(b) * size * press * if b < -0.5 { 1.0 } else { 0.0 };
    let page = page.moved((page.at.0, page.at.1, page.at.2 + down));
    if turned {
        derby(fx, page, size * small * there, fat);
    } else {
        open_hat(fx, page, size * small * there, fat, full);
    }
    // the coins jump out of everybody into it
    for (i, &v) in t.who.iter().enumerate().take(n) {
        let from = s.mid(v);
        for j in 0..5u32 {
            let start = PAYS[i] + 0.02 + 0.065 * f64::from(j);
            if let Some(u) = after(b, start, 0.3) {
                let to = moved(stands(i), (9.0 * (f64::from(j) - 2.0), 4.0, 8.0));
                let spot = Throw::new(up((from.0, from.1 + 8.0), from.2 + 26.0), to, 66.0).at(u);
                coin(fx, spot, 15.0, 1.4 * u + 0.3 * f64::from(j));
            }
        }
        if let Some(u) = after(b, PAYS[i] + 0.26, 0.4) {
            let (x, y, h) = stands(i);
            fx.ring3((x, y, h + 8.0), 24.0 + 52.0 * u, 9.0 * (1.0 - u), GOLD, 1.0 - u);
            fx.sparks((x, y + 4.0, h + 14.0), GOLD, 8, 0.4 * u * s.beat, seed + i as u64);
        }
        if let Some(u) = after(b, PAYS[i], 0.45) {
            fx.dust(at[i].0, 48.0, u, seed + 10 + i as u64);
        }
    }
    // and out of it
    let mouth = page.point((0.0, 20.0));
    heap(fx, on, eo(seg(b, 0.02, 0.34)) * (1.0 - ei(seg(b, 1.05, 1.75))), p.sn, b);
    for i in 0..24u32 {
        let k = |n: u32| dice(p.sn, u64::from(31 * i + n));
        let start = -0.05 + 0.018 * f64::from(i);
        if let Some(u) = after(b, start, 0.30) {
            let from = moved(mouth, (18.0 * (k(1) - 0.5), 6.0, 60.0 * (k(8) - 0.5)));
            let to = (on.0 + 170.0 * (k(2) - 0.5), on.1 + 30.0 + 40.0 * k(3), 30.0 * k(4));
            coin(fx, Throw::new(from, to, 12.0 + 40.0 * k(5)).at(u), 16.0, 2.0 * u + k(6));
        }
        // some of them roll away over the floor
        if i % 3 == 0
            && let Some(u) = after(b, 0.12 + 0.01 * f64::from(i), 1.1)
        {
            let to = polar(
                (on.0, on.1 + 26.0),
                0.79 * f64::from(i) / 3.0 + 0.3,
                40.0 + 96.0 * eo(u),
            );
            coin(
                fx,
                up(to, 15.0 + 44.0 * hop(u, 0.0, 0.3) + 16.0 * hop(u, 0.3, 0.5)),
                15.0 * (1.0 - ei(u)),
                2.6 * eo(u) + k(7),
            );
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up((on.0, on.1 + 26.0), 76.0), None, GOLD, 1.35, age, seed + 20);
        fx.splash(up((on.0, on.1 + 20.0), 60.0), age, 0.8, 12, 320.0, GOLD, seed + 21);
        fx.shock(on, 150.0, seg(b, 0.0, 0.7), GOLD);
        dizzy(fx, s.top(last), 0.6 * b, there_after(b), GOLD);
    }
}

fn there_after(b: f64) -> f64 {
    there(b, 0.45, 1.7, 0.2)
}

// ---- DERBY HAT

/// How big the three hats are.
const BIG: f64 = 1.12;
/// When each of them lands: the one over the Cornet last.
const LANDS: [f64; 3] = [-2.75, -3.0, -3.12];
/// The shell game.
const GAME: (f64, f64) = (-2.45, -0.62);

/// The three hats of the shell game round an enemy: the Cornet's own, the empty one, the one that is lifted.
struct Game {
    mid: (f64, f64),
    ends: Vec<(f64, f64)>,
    /// Whether there is floor on all sides of it: they go round it. In a corner or at a gap they only swap.
    open: bool,
}

impl Game {
    fn of(s: &Scene, t: &Told) -> Option<Game> {
        let (hats, foe) = (t.sq.get(1..4)?, t.sq.get(4)?);
        let ends = hats.iter().map(|&q| s.at(q)).collect();
        let (c, r) = (i32::from(foe.c), i32::from(foe.r));
        let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .all(|d| s.geo.on(c + d.0, r + d.1));
        Some(Game {
            mid: s.at(*foe),
            ends,
            open,
        })
    }

    /// Where hat `i` stands at beat `b`, and which way it slides there how fast.
    fn at(&self, i: usize, b: f64) -> ((f64, f64), f64, f64) {
        let place = |b: f64| {
            if !self.open {
                return self.swaps(i, seg(b, GAME.0, GAME.1));
            }
            // it starts where another one ends, and goes round once more, two of them one way and one the other
            let (from, to) = (self.ends[(i + 1) % 3], self.ends[i]);
            let turns = if i == 1 { -dmath::TAU } else { dmath::TAU };
            let (a, z) = (angle(self.mid, from), angle(self.mid, to));
            let part = dmath::sin(z - a);
            let part = dmath::atan2(part, dmath::cos(z - a));
            let u = seg(b, GAME.0, GAME.1);
            let e = if u < 0.5 {
                0.5 * eased(2.0 * u)
            } else {
                0.5 + 0.5 * eased(2.0 * u - 1.0)
            };
            let far = lerp(dist(self.mid, from), dist(self.mid, to), e);
            // (outside or inside, so that they get past each other)
            let round = 112.0 + if i == 1 { 14.0 } else { -6.0 };
            let far = lerp(far, round, eo((2.2 * bump(u)).min(1.0)));
            polar(self.mid, a + (part + turns) * e, far)
        };
        let (now, was) = (place(b), place(b - 0.03));
        (now, angle(was, now), dist(was, now) / 0.03)
    }

    /// Hat `i` by the short ways, `u` of the game: over the place of the one to its own, each past the others in a bend of
    /// its own.
    fn swaps(&self, i: usize, u: f64) -> (f64, f64) {
        let stops = [self.ends[(i + 1) % 3], self.ends[(i + 2) % 3], self.ends[i]];
        let leg = usize::from(u >= 0.5);
        let (from, to) = (stops[leg], stops[leg + 1]);
        let e = eased(2.0 * u - leg as f64);
        let bend = [30.0, -30.0, 6.0][i] * bump(e);
        let at = along(from, to, e);
        polar(at, angle(from, to) + 0.5 * PI, bend)
    }
}

/// Where the lifted hat stands, and where on the glass of the one that has lifted it the plunger sticks.
fn from_the_hat(s: &Scene, t: &Told, foe: usize) -> Option<((f64, f64), P3)> {
    let from = s.at(*t.sq.get(3)?);
    let (x, y, h) = s.mid(foe);
    let way = angle((x, y), from);
    Some((
        from,
        (x + 34.0 * dmath::cos(way), y + 34.0 * dmath::sin(way) + 6.0, h + 4.0),
    ))
}

fn guesses(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("guess") else { return Body::SAME };
    let Some(game) = Game::of(s, t) else { return Body::SAME };
    if who == p.who {
        if b >= 0.0 {
            return Body::SAME;
        }
        if b >= LANDS[0] - 0.05 {
            return Body::HIDDEN;
        }
        // it hops to where the hat is going to fall
        let u = eased(seg(b, -3.7, -3.1));
        let (me, to) = (s.at(p.at), game.at(0, -4.0).0);
        return Body {
            by: ((to.0 - me.0) * u, (to.1 - me.1) * u, 64.0 * bump(u)),
            roll: 360.0 * u * leans(angle(me, to)),
            squash: (1.0 + 0.2 * hop(b, -3.95, -3.6), 1.0 - 0.2 * hop(b, -3.95, -3.6)),
            ..Body::SAME
        };
    }
    if t.who.first() != Some(&who) {
        return Body::SAME;
    }
    let to = angle(game.mid, game.ends[2]);
    let side = leans(to);
    if b < 0.0 {
        // giddy from looking round, and then it takes one
        let giddy = there(b, GAME.0, -0.5, 0.3);
        let takes = eased(seg(b, -0.5, -0.12));
        let off = polar((0.0, 0.0), to, 17.0 * takes);
        return Body {
            by: (
                off.0 + 7.0 * giddy * wave(b),
                off.1 + 5.0 * giddy * wave(b + 0.25),
                12.0 * hop(b, -0.5, -0.2),
            ),
            roll: 13.0 * giddy * wave(b + 0.1) + side * 15.0 * takes,
            ..Body::SAME
        };
    }
    knocked(b, to + PI, 1.1).and(Body {
        // it has the plunger on its glass, and shakes it off
        roll: 14.0 * wave(3.0 * b) * there(b, 0.5, 1.1, 0.15),
        ..Body::SAME
    })
}

/// Somebody who is hit and thrown toward `way`, and rolls back to its place within a beat.
fn knocked(b: f64, way: f64, much: f64) -> Body {
    if !(0.0..1.4).contains(&b) {
        return Body::SAME;
    }
    let out = eo(seg(b, 0.0, 0.18)) * (1.0 - eased(seg(b, 0.55, 1.25)));
    let flat = hop(b, -0.01, 0.24);
    let off = polar((0.0, 0.0), way, 36.0 * much * out);
    Body {
        by: (off.0, off.1, 30.0 * much * hop(b, 0.02, 0.5)),
        roll: leans(way) * 34.0 * much * out,
        squash: (1.0 - 0.24 * flat, 1.0 + 0.18 * flat),
        ..Body::SAME
    }
}

/// A steel spring from `p` to `q`.
fn coil(fx: &mut Fx, p: P3, q: P3, wide: f64) {
    let page = Place::facing(p, points(p, q));
    let long = ((q.0 - p.0) * (q.0 - p.0) + 0.5 * (q.2 - p.2 - q.1 + p.1) * (q.2 - p.2 - q.1 + p.1)).sqrt();
    let mut t = Tool::new(page);
    let n = 7;
    let spot = |i: i32| {
        let side = if i == 0 || i == n {
            0.0
        } else if i % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        (wide * side, long * f64::from(i) / f64::from(n))
    };
    for i in 0..n {
        t.rod(spot(i), spot(i + 1), 4.6, STEEL);
    }
    fx.tool(t);
}

/// One of the big hats on the floor at `q`: `h` over it, leaning by `roll`, pressed by `press`.
fn big_hat(fx: &mut Fx, q: (f64, f64), h: f64, roll: f64, press: f64, k: f64) {
    // (the brim lies on the floor, in front of whoever is under it)
    let page = pressed(
        Place::facing((q.0, q.1 + 16.0, h + 12.0), roll),
        1.0 + 0.45 * press,
        1.0 - press,
    );
    derby(fx, page, BIG * k, 1.12);
}

fn three_hats(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("guess") else { return };
    let (Some(game), Some(&foe)) = (Game::of(s, t), t.who.first()) else {
        return;
    };
    let seed = u64::from(p.sn);
    for (i, &lands) in LANDS.iter().enumerate() {
        let (q, way, fast) = game.at(i, b);
        if b < lands - 0.5 {
            continue;
        }
        if let Some(u) = after(b, lands, 0.7) {
            fx.shock(q, 104.0, u, WHITE);
            fx.dust(q, 66.0, u, seed + i as u64);
        }
        if b >= 0.0 || (i == 2 && b > -0.45) {
            continue;
        }
        let falls = 420.0 * (1.0 - seg(b, lands - 0.42, lands));
        let press = 0.42 * (1.0 - eo(seg(b, lands, lands + 0.3))) * if b >= lands { 1.0 } else { 0.0 };
        let goes = (fast / 420.0).min(1.0);
        if goes > 0.15 {
            fx.streaks((q.0, q.1 + 6.0, 34.0), way, 130.0 * goes, 74.0, SHEEN, 0.9 * goes);
            fx.dust(q, 40.0 * goes, (2.0 * b).rem_euclid(1.0), seed + 7 + i as u64);
        }
        big_hat(fx, q, falls, 0.22 * goes * leans(way), press, 1.0);
    }
    // the one it lifts
    let Some((from, glass)) = from_the_hat(s, t, foe) else {
        return;
    };
    if !(-0.45..1.6).contains(&b) {
        return;
    }
    let side = leans(angle(game.mid, from));
    let falls = ei(seg(b, 0.95, 1.2));
    let open = spring(seg(b, -0.45, -0.1)) * (1.0 - falls);
    let gone = 1.0 - ei(seg(b, 1.3, 1.6));
    // up over the plunger, or beside it when there is no room
    big_hat(
        fx,
        (from.0 + side * 34.0 * open, from.1 - 14.0 * open),
        74.0 * open + 6.0 * open * wave(2.0 * b),
        side * (0.62 + 0.08 * wave(2.0 * b)) * open,
        0.3 * hop(b, 1.18, 1.42),
        gone,
    );
    let base = up((from.0, from.1 + 8.0), 8.0);
    let shoots = ei(seg(b, -0.2, 0.0));
    let back = eased(seg(b, 0.78, 1.12));
    let out = shoots * (1.0 - back);
    let k = spring(seg(b, -0.42, -0.2)) * (1.0 - seg(b, 1.05, 1.2));
    if k > 0.05 {
        let rest = up((from.0, from.1 + 10.0), 34.0);
        let tip = between(rest, glass, out);
        let a = points(glass, moved(rest, (0.0, 0.0, 12.0)));
        let flat = if b < 0.0 {
            -0.3 * out
        } else {
            0.75 * (1.0 - spring(seg(b, 0.0, 0.5))) + 0.2 * (1.0 - back) - 0.4 * hop(b, 0.7, 0.86)
        };
        let page = Place::facing(tip, a);
        let size = 0.84 * k;
        let neck = page.point((0.0, size * 60.0 * (1.0 - 0.52 * flat)));
        coil(fx, base, neck, 15.0 * k);
        plunger(fx, page, 0.0, size, flat, 0.0);
    }
    if b >= 0.0 {
        fx.blow(glass, Some(angle(from, game.mid)), SHINE, 1.25, b * s.beat, seed + 11);
        fx.star(moved(glass, (0.0, 8.0, 0.0)), 72.0, RUBBER, b * s.beat, seed + 12);
        if let Some(u) = after(b, 0.8, 0.4) {
            fx.ring3(glass, 16.0 + 44.0 * u, 9.0 * (1.0 - u), SHINE, 1.0 - u);
        }
        dizzy(fx, s.top(foe), 0.6 * b, there(b, 0.5, 1.8, 0.2), GOLD);
    }
}

/// The attack that goes wrong, if there was one: its big beat.
fn wrong(it: &Stay) -> Option<&Told> {
    it.all("wrong").next()
}

/// Where its own hat stands and where the empty one does. (Whoever is under a hat goes with it.)
fn hats_at(s: &Scene, it: &Stay, b: f64) -> Option<((f64, f64), (f64, f64))> {
    let mut empty = *it.came.sq.get(1)?;
    for t in it.all("carried").filter(|t| t.b <= b) {
        if let Some(way) = t.sq.chunks(2).find(|m| m[0] == empty) {
            empty = way[1];
        }
    }
    let own = match wrong(it) {
        Some(t) => s.at(*t.sq.first()?),
        None => s.foot(it.by),
    };
    Some((own, s.at(empty)))
}

fn under_a_hat(_: &Scene, it: &Stay, b: f64) -> Body {
    if b < it.goes {
        return Body::HIDDEN;
    }
    // and there it is
    let u = b - it.goes;
    let flat = 0.3 * (1.0 - eo(seg(u, 0.0, 0.2)));
    Body {
        by: (0.0, 0.0, 44.0 * hop(u, 0.0, 0.5) + 14.0 * hop(u, 0.5, 0.8)),
        squash: (1.0 + flat, 1.0 - flat),
        ..Body::SAME
    }
}

fn two_hats(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some((own, empty)) = hats_at(s, it, b) else { return };
    let (out, seed) = (b - it.goes, u64::from(it.id));
    // both of them twitch, first one, then the other
    let beat = b.rem_euclid(2.0);
    let twitch = |at: f64| hop(beat, at, at + 0.4);
    let hit = wrong(it).map(|t| b - t.b).filter(|&u| u >= 0.0);
    if out >= 0.0 && s.health(it.by).0 <= 0.0 {
        // (it is out: they just fall over)
        for (q, side) in [(own, -1.0), (empty, 1.0)] {
            let k = 1.0 - ei(seg(out, 0.3, 0.9));
            big_hat(
                fx,
                q,
                40.0 * hop(out, 0.0, 0.5),
                1.1 * side * eo(seg(out, 0.0, 0.5)),
                0.0,
                k,
            );
        }
        return;
    }
    // the one that was hit flies up, and there is nothing under it
    let (first, second) = (
        own,
        if hit.is_some() && out >= 0.0 {
            s.foot(it.by)
        } else {
            empty
        },
    );
    if let Some(u) = hit {
        if u < 1.7 {
            let high = 150.0 * bump(seg(u, 0.0, 0.95)) + 26.0 * hop(u, 0.95, 1.25);
            let turns = dmath::TAU * seg(u, 0.0, 0.92);
            big_hat(
                fx,
                first,
                high,
                turns,
                0.35 * hop(u, 0.93, 1.1),
                1.0 - ei(seg(u, 1.3, 1.7)),
            );
            fx.dust(first, 70.0, seg(u, 0.0, 0.8), seed);
            if let Some(v) = after(u, 0.05, 0.9) {
                // nobody there: a last bit of dust
                fx.puff(
                    up((first.0, first.1 + 6.0), 24.0 + 40.0 * v),
                    13.0 + 12.0 * v,
                    SMOKE,
                    v,
                    seed + 1,
                );
            }
        }
    } else {
        let k = if out < 0.0 { 1.0 } else { 1.0 - ei(seg(out, 0.5, 0.9)) };
        let lifts = eo(seg(out, 0.0, 0.3));
        let (x, y) = first;
        let on_head = s.top(it.by).2;
        // (it takes its hat off, puts it on, and is there)
        let h = if out < 0.0 {
            7.0 * twitch(0.0)
        } else {
            lerp(on_head - 14.0, on_head + 26.0, bump(lifts))
        };
        big_hat(fx, (x, y), h, 0.13 * twitch(0.0), 0.0, k * lerp(1.0, 0.62, lifts));
    }
    if out < 0.0 {
        let shake = hit.map_or(0.0, |u| 0.10 * wave(3.0 * u) * there(u, 0.1, 0.75, 0.1));
        big_hat(fx, second, 7.0 * twitch(1.0), -0.13 * twitch(1.0) + shake, 0.0, 1.0);
    } else if hit.is_some() {
        // it was under this one all the time
        let top = s.top(it.by).2;
        let lifts = eo(seg(out, 0.0, 0.3));
        let k = 1.0 - ei(seg(out, 1.1, 1.5));
        big_hat(
            fx,
            second,
            lerp(0.0, top - 10.0 + 30.0 * hop(out, 0.0, 0.5), lifts),
            0.3 * hop(out, 0.0, 0.7),
            0.0,
            k * lerp(1.0, 0.62, lifts),
        );
    } else {
        // nobody under this one
        big_hat(
            fx,
            second,
            60.0 * eo(seg(out, 0.0, 0.4)),
            0.8 * seg(out, 0.0, 0.5),
            0.0,
            1.0 - ei(seg(out, 0.1, 0.6)),
        );
    }
    if (0.0..1.0).contains(&out) {
        // (where it was when it came out)
        let q = s.foot_at(it.by, s.t - (out - 0.02) * s.beat);
        for i in 0..5u32 {
            let way = dmath::TAU * f64::from(i) / 5.0 + 0.3;
            let at = polar(q, way, 34.0 + 46.0 * eo(out));
            fx.puff(
                up(at, 20.0 + 20.0 * out),
                17.0 * (1.0 - 0.5 * out),
                SMOKE,
                out,
                seed + 3 + u64::from(i),
            );
        }
        fx.shock(q, 110.0, seg(out, 0.0, 0.6), GOLD);
    }
}

// ---- STOP-TIME

/// When it hangs up each of the five.
const HANGS: [f64; 5] = [-2.7, -2.3, -1.9, -1.5, -1.1];
/// How long one flies until it stops.
const FLIES: f64 = 0.34;
/// How long they stick to the glass.
const STICKS: f64 = 0.95;

/// For whom each of them is, and from which side of the screen it points at that one (0 from above, clockwise).
fn sides(s: &Scene, p: &Played, t: &Told) -> Vec<(usize, f64)> {
    let fan = |v: usize| -> &[f64] {
        // (in the back row there is no room above)
        let low = headroom(s, up(s.foot(v), 0.0)) < 235.0;
        match (t.who.iter().filter(|&&w| w == v).count(), low) {
            (1, _) => &[0.9],
            (2, _) => &[-1.0, 1.0],
            (3, false) => &[-1.45, 0.0, 1.45],
            (3, true) => &[-1.9, -0.85, 1.35],
            (4, false) => &[-1.9, -0.65, 0.65, 1.9],
            (4, true) => &[-2.0, -0.95, 0.95, 2.0],
            (_, false) => &[-2.05, -1.02, 0.0, 1.02, 2.05],
            (_, true) => &[-2.35, -1.5, -0.68, 0.76, 1.66],
        }
    };
    let me = s.at(p.at);
    let mut all = Vec::new();
    for (i, &v) in t.who.iter().enumerate() {
        let nth = t.who[..i].iter().filter(|&&w| w == v).count();
        let Some(&a) = fan(v).get(nth) else { continue };
        // out of the way of the Cornet itself, if that stands beside it
        let (x, y) = s.foot(v);
        let beside = (y - me.1).abs() < 60.0 && (x - me.0).abs() < 150.0;
        let lean = if beside { 0.28 * (x - me.0).signum() } else { 0.0 };
        all.push((v, a + lean));
    }
    all
}

fn from_five_sides(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("plungers") else { return Body::SAME };
    if who == p.who {
        // a bow at the end of its stroll
        let bow = there(b, -0.95, -0.1, 0.25);
        return Body {
            roll: 9.0 * bow,
            squash: (1.0 + 0.05 * bow, 1.0 - 0.05 * bow),
            ..Body::SAME
        };
    }
    let mine = sides(s, p, t).into_iter().filter(|m| m.0 == who).count();
    if mine == 0 || b < 0.0 {
        return Body::SAME;
    }
    // squeezed from all sides, and then it shakes them off
    let much = 0.6 + 0.08 * mine as f64;
    let k = 0.34 * much * (1.0 - spring(seg(b, 0.0, 0.7)));
    Body {
        by: (0.0, 0.0, 34.0 * much * hop(b, 0.04, 0.5) - MID * k.max(0.0)),
        squash: (1.0 - k, 1.0 - k),
        roll: 24.0 * much * wave(3.0 * b) * there(b, 0.12, 1.2, 0.2),
        ..Body::SAME
    }
}

fn time_stands(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("plungers") else { return };
    let seed = u64::from(p.sn);
    let grey = seg(b, -3.25, -3.0) * (1.0 - seg(b, -0.03, 0.03));
    if grey > 0.0 {
        fx.grey(grey, &[p.who]);
        fx.lights_stand(p.one - 3.0 * s.beat);
    }
    let all = sides(s, p, t);
    fx.keep(|fx| {
        // its little hat
        let (x, y, h) = s.top(p.who);
        let tips = there(b, -0.9, -0.15, 0.2);
        let k = spring(seg(b, -3.05, -2.75)) * (1.0 - ei(seg(b, 1.2, 1.6)));
        derby(
            fx,
            Place::facing((x + 20.0 * tips, y + 4.0, h - 9.0 + 30.0 * tips), 0.10 + 0.5 * tips),
            0.62 * k,
            1.0,
        );
        if tips > 0.05 {
            glove(
                fx,
                (x + 50.0 * tips, y + 14.0, h - 6.0 + 26.0 * tips),
                -0.9,
                0.0,
                0.86 * tips,
            );
        }
        for (i, &(v, a)) in all.iter().enumerate() {
            hanging(fx, s, p, (i, v, a), b);
        }
    });
    if b < 0.0 {
        return;
    }
    for (i, &(v, a)) in all.iter().enumerate() {
        let (x, y, h) = s.mid(v);
        let glass = Place::facing((x, y + 8.0, h), a).point((0.0, 40.0));
        fx.star(
            moved(glass, (0.0, 8.0, 0.0)),
            54.0,
            if i % 2 == 0 { SHINE } else { GOLD },
            b * s.beat,
            seed + i as u64,
        );
        if let Some(u) = after(b, STICKS + 0.07 * i as f64, 0.35) {
            fx.ring3(glass, 12.0 + 36.0 * u, 8.0 * (1.0 - u), SHINE, 1.0 - u);
        }
    }
    for (i, &(v, _)) in all.iter().enumerate() {
        let mine = all.iter().filter(|m| m.0 == v).count();
        if all[..i].iter().all(|m| m.0 != v) {
            let size = 0.7 + 0.16 * mine as f64;
            let (x, y, h) = s.mid(v);
            fx.blow((x, y + 10.0, h), None, SHINE, size, b * s.beat, seed + 20 + v as u64);
            fx.shock(s.foot(v), 70.0 + 22.0 * mine as f64, seg(b, 0.0, 0.7), RUBBER);
            dizzy(fx, s.top(v), 0.6 * b, there(b, 1.0, 2.0, 0.2), GOLD);
        }
    }
    // the band is back
    let u = seg(b, 0.0, 0.5);
    if u < 1.0 {
        fx.ring3(
            up(s.foot(p.who), 30.0),
            60.0 + 420.0 * eo(u),
            16.0 * (1.0 - u),
            GOLD,
            0.9 * (1.0 - u),
        );
    }
}

/// Plunger `i` for enemy `v`, from side `a`: out of its hand, still in the air, onto the glass, and off again.
fn hanging(fx: &mut Fx, s: &Scene, p: &Played, (i, v, a): (usize, usize, f64), b: f64) {
    let (from, size, long) = (HANGS[i], 0.66, 62.0);
    if b < from {
        return;
    }
    let (x, y, h) = s.mid(v);
    let page = Place::facing((x, y + 10.0, h), a);
    let far = 40.0 + 44.0 * (1.0 - ei(seg(b, -0.14, 0.0))) + 15.0 * hop(b, -0.42, -0.02);
    let there = page.point((0.0, far));
    if b < from + FLIES {
        // it turns over once on its way
        let u = eo(seg(b, from, from + FLIES));
        let hand = its_hand(s, p.who, leans(angle(s.foot(p.who), (x, y))));
        let at = between(hand, there, u);
        let turn = a - 2.0 * PI * (1.0 - u) * leans(a);
        plunger(
            fx,
            Place::facing((at.0, at.1, at.2 + 30.0 * bump(u)), turn),
            0.0,
            size * (0.5 + 0.5 * u),
            0.0,
            long,
        );
        return;
    }
    if b < 0.0 {
        // (it hangs quite still)
        plunger(fx, Place::facing(there, a), 0.0, size, -0.3 * seg(b, -0.14, 0.0), long);
        return;
    }
    let off = b - (STICKS + 0.07 * i as f64);
    if off < 0.0 {
        // stuck: it swings on the glass
        let swing = 0.30 * dmath::exp(-3.0 * b) * dmath::sin(26.0 * b + i as f64);
        let flat = 0.85 * (1.0 - spring(seg(b, 0.0, 0.4))) + 0.2;
        plunger(fx, Place::facing(there, a + swing), 0.0, size, flat, long);
    } else if off < 0.6 {
        let u = off / 0.6;
        let out = polar((there.0, there.1), if a > 0.0 { 0.0 } else { PI }, 90.0 * u);
        let high = there.2 * (1.0 - u * u) + 70.0 * bump(u);
        plunger(
            fx,
            Place::facing((out.0, out.1, high), a + 3.4 * u * leans(a)),
            0.0,
            size * (1.0 - ei(u)),
            0.0,
            long,
        );
    }
}
