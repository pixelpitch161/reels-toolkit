//! Bass Trumpet, the Valkyrie: an iron hammer that always comes home, winged horses for everybody, an enemy as a shield, and a
//! helmet with two long braids for the last song.

use bf_picture::dive::tricks::*;

use super::prelude::*;

mod horse;

use horse::{Horse, shows};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability if p.told("song").is_some() => sings(fx, s, p, b),
        Slot::Ability if p.told("caught").is_some() => catches(fx, s, p, b),
        Slot::Ability => throws(fx, s, p, b),
        Slot::Lv2 => comes_down(fx, s, p, b),
        Slot::Lv3 => on_the_anvil(fx, s, p, b),
        Slot::Low => rams_it_in(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "hammer" => hammer_lies(fx, s, it, b),
        "horse" => horse_under(fx, s, it, b),
        "shield" => shield_on(fx, s, it, b),
        "helmet" => helmet_on(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if p.told("song").is_some() => sung_at(s, p, b, who),
        Slot::Ability if p.told("caught").is_some() => in_its_way(s, p, b, who),
        Slot::Ability => hit_by_it(s, p, b, who),
        Slot::Lv2 => under_hooves(p, b, who),
        Slot::Lv3 => gets_flat(s, p, b, who),
        Slot::Low => shaken_up(p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "horse" => on_horseback(s, it, b, who),
        "shield" => worn(s, it, b, who),
        "helmet" => stands_its_ground(s, it, b, who),
        _ => Body::SAME,
    }
}

const IRON: V3 = [74.0, 74.0, 98.0];
const PALE: V3 = [150.0, 156.0, 186.0];
const HOT: V3 = [255.0, 88.0, 24.0];
const EMBER: V3 = [255.0, 182.0, 64.0];
const LEATHER: V3 = [128.0, 72.0, 44.0];
const WING: V3 = [255.0, 196.0, 58.0];
const STEEL: V3 = [196.0, 206.0, 226.0];
const HAIR: V3 = [255.0, 216.0, 82.0];

const PI: f64 = dmath::PI;

/// Which way something falls over on the screen that goes toward `way` over the floor: 1 to the right, -1 to the left.
fn leans(way: f64) -> f64 {
    if dmath::cos(way) < -0.05 { -1.0 } else { 1.0 }
}

/// Somebody who is hit and thrown toward `way`, and rolls back to its place within a beat.
fn knocked(b: f64, way: f64, much: f64) -> Body {
    if !(0.0..1.3).contains(&b) {
        return Body::SAME;
    }
    let out = eo(seg(b, 0.0, 0.18)) * (1.0 - eo(seg(b, 0.42, 1.1)));
    let flat = hop(b, -0.01, 0.24);
    let off = polar((0.0, 0.0), way, 38.0 * much * out);
    Body {
        by: (off.0, off.1, 30.0 * much * hop(b, 0.02, 0.5)),
        roll: leans(way) * 60.0 * much * out,
        squash: (1.0 - 0.24 * flat, 1.0 + 0.18 * flat),
        ..Body::SAME
    }
}

/// The iron hammer: its shaft goes up the page from (0, 0) to its head, which is `hot` (0 to 1). The point (0, `held`) of it is
/// where the page has its middle.
fn hammer(fx: &mut Fx, page: Place, held: f64, size: f64, hot: f64) {
    if size < 0.05 {
        return;
    }
    let glow = mix(IRON, mix(HOT, EMBER, 0.35 * hot), hot.clamp(0.0, 1.0));
    let y = |y: f64| y - held;
    let mut t = Tool::sized(page, size);
    t.rod((0.0, y(4.0)), (0.0, y(66.0)), 7.5, LEATHER)
        .dot((0.0, y(2.0)), 10.0, WING)
        .rod((-6.0, y(26.0)), (6.0, y(32.0)), 3.0, WING)
        .rod((-6.0, y(40.0)), (6.0, y(46.0)), 3.0, WING);
    let (w, h) = (54.0, 29.0);
    let part = |a: f64, z: f64, cut: f64| {
        [
            (a, y(84.0 - h + cut)),
            (a + if a < 0.0 { cut } else { 0.0 }, y(84.0 - h)),
            (z, y(84.0 - h)),
            (z, y(84.0 + h)),
            (a + if a < 0.0 { cut } else { 0.0 }, y(84.0 + h)),
            (a, y(84.0 + h - cut)),
        ]
    };
    t.slab(&part(-w, 0.0, 9.0), glow);
    t.slab(&part(-w, 0.0, 9.0).map(|(x, y)| (-x, y)), glow);
    // the iron band round its middle
    t.slab(&part(-26.0, 26.0, 0.0), IRON)
        .rod((-20.0, y(84.0 + h - 8.0)), (20.0, y(84.0 + h - 8.0)), 3.4, PALE)
        .dot((0.0, y(82.0)), 11.0, WING)
        .dot((0.0, y(82.0)), 5.0, HOT);
    if hot > 0.3 {
        for side in [-1.0, 1.0] {
            t.rod(
                (side * 44.0, y(84.0 - 12.0)),
                (side * 44.0, y(84.0 + 14.0)),
                5.0,
                mix(EMBER, WHITE, 0.5 * hot),
            )
            .hot();
        }
    }
    fx.tool(t);
    if hot > 0.05 {
        let head = page.point((0.0, size * y(84.0)));
        fx.lit(head, HOT, 1.1 * hot, 120.0);
    }
}

/// Its iron glove at `at`, the fingers toward `a` on the screen (0 up, clockwise), `open` from a fist (0) to a hand (1).
fn gauntlet(fx: &mut Fx, at: P3, a: f64, open: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, a), size);
    t.slab(&[(-15.0, -20.0), (-23.0, -42.0), (23.0, -42.0), (15.0, -20.0)], WING);
    for i in -1..=1 {
        let i = f64::from(i);
        let tip = (i * lerp(11.0, 17.0, open), lerp(10.0, 32.0, open));
        t.rod((i * 11.0, 4.0), tip, 8.0, PALE);
    }
    t.oval((0.0, -6.0), 21.0, 19.0, PALE);
    t.rod(
        (-15.0, -6.0),
        (lerp(-8.0, -32.0, open), lerp(6.0, 10.0, open)),
        7.5,
        PALE,
    )
    .dot((0.0, -7.0), 6.0, IRON);
    fx.tool(t);
}

/// Where its glove is, beside its ball toward `side`.
fn its_hand(s: &Scene, who: usize, side: f64) -> P3 {
    let ((x, y, h), r) = s.ball(who).unwrap_or(((0.0, 0.0, -400.0), MID));
    (x + side * (r + 18.0), y + 18.0, h + 2.0)
}

/// Sparks as from an anvil, straight and long, and a cloud of soot under them.
fn clang(fx: &mut Fx, s: &Scene, at: P3, way: Option<f64>, b: f64, size: f64, seed: u64) {
    let age = b * s.beat;
    if !(0.0..1.6).contains(&b) {
        return;
    }
    fx.blow(at, way, EMBER, size, age, seed);
    let out = way.unwrap_or(-PI / 2.0);
    fx.embers(at, out, age, 0.75, (16.0 * size) as u64, 430.0 * size, EMBER, seed + 1);
    if way.is_none() {
        fx.embers(
            at,
            PI / 2.0,
            age,
            0.75,
            (12.0 * size) as u64,
            380.0 * size,
            EMBER,
            seed + 3,
        );
    }
    fx.sparks(at, HOT, (14.0 * size) as usize, age, seed + 2);
    fx.flash(at, HOT, 2.0 * size, 170.0 * size, age);
}

// ---- Hammer

/// When it lets go, and when the hammer stands behind the enemy.
const LETS_GO: f64 = -0.62;
const STANDS: f64 = 0.44;

fn squares(t: &Told, s: &Scene) -> Vec<(f64, f64)> {
    t.sq.iter().map(|&q| s.at(q)).collect()
}

fn hit_by_it(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("throw") else { return Body::SAME };
    let at = squares(t, s);
    let way = angle(at[0], at[1]);
    if t.who.contains(&who) {
        return knocked(b, way, 1.0);
    }
    if who != p.who {
        return Body::SAME;
    }
    // it leans far back and throws itself after the hammer
    let back = eo(seg(b, -1.5, -0.85)) * (1.0 - seg(b, LETS_GO - 0.1, LETS_GO + 0.05));
    let after = eo(seg(b, LETS_GO - 0.08, LETS_GO + 0.1)) * (1.0 - eo(seg(b, -0.25, 0.3)));
    let off = polar((0.0, 0.0), way, 20.0 * after - 16.0 * back);
    Body {
        by: (off.0, off.1, 0.0),
        roll: leans(way) * (24.0 * after - 26.0 * back),
        ..Body::SAME
    }
}

fn throws(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("throw") else { return };
    let at = squares(t, s);
    let way = angle(at[0], at[1]);
    let side = leans(way);
    let hand = its_hand(s, p.who, side);
    let k = spring(seg(b, -3.9, -3.5));
    // upright beside it at first, then far back over its ball
    let back = eo(seg(b, -1.6, -0.85));
    let hand = moved(hand, (-side * 40.0 * back, -34.0 * back, 34.0 * back));
    let first = side * (0.22 - 1.55 * back + 0.06 * wave(b) * (1.0 - back));
    let hot = 0.55 + 0.45 * seg(b, -2.5, -0.8);
    if b < LETS_GO {
        hammer(fx, Place::facing(hand, first), 24.0, k, hot);
        gauntlet(fx, up((hand.0, hand.1 + 6.0), hand.2), first, 0.0, k);
        return;
    }
    let mid = up(at[1], MID + 6.0);
    let turns = side * 2.0 * dmath::TAU;
    if b < 0.0 {
        let u = seg(b, LETS_GO, 0.0);
        let (x, y, h) = between(hand, mid, u);
        let spot = (x, y + 10.0, h + 74.0 * bump(u));
        hammer(fx, Place::facing(spot, first + turns * u), 70.0, 1.12, 1.0);
        fx.streaks(spot, way, 150.0, 60.0, HOT, 0.9 * bump(u));
    } else if let (Some(&to), true) = (at.get(2), b < STANDS) {
        // off the enemy, once more round, and down on its head
        let u = seg(b, 0.0, STANDS);
        let mut last = side * PI;
        while side * last < side * (first + turns) + 1.0 {
            last += side * dmath::TAU;
        }
        let (x, y, h) = between(mid, up(to, 26.0), u);
        let spot = (x, y + 10.0, h + 96.0 * bump(u));
        hammer(fx, Place::facing(spot, lerp(first + turns, last, u)), 84.0, 1.12, 1.0);
    }
    let hand = its_hand(s, p.who, side);
    gauntlet(fx, hand, side * 1.4, 1.0, 1.0 - seg(b, 0.6, 1.0));
    let from = (mid.0 - 34.0 * dmath::cos(way), mid.1 + 20.0, mid.2 + 8.0);
    clang(fx, s, from, Some(way), b, 1.35, u64::from(p.sn));
    fx.star((from.0, from.1 + 6.0, from.2), 78.0, EMBER, b * s.beat, u64::from(p.sn));
    if let Some(&to) = at.get(2) {
        let u = b - STANDS;
        if u >= 0.0 {
            fx.shock(to, 120.0, seg(u, 0.0, 0.6), HOT);
            fx.dust(to, 74.0, seg(u, 0.0, 1.0), u64::from(p.sn) + 9);
            fx.chips(up(to, 12.0), None, u * s.beat, 0.7, 8, 240.0, IRON, u64::from(p.sn) + 4);
        }
    }
}

/// It stands on its head and steams, until it is called.
fn hammer_lies(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(q) = it.came.sq.first().map(|&q| s.at(q)) else {
        return;
    };
    if b < STANDS {
        return;
    }
    let side = if it.id.is_multiple_of(2) { 1.0 } else { -1.0 };
    let out = b - it.goes;
    let home = it.all("home").next();
    let fetched = it.all("fetched").next();
    // (it hears the call long before it flies)
    let call = home.map_or(0.0, |t| seg(b - t.b, -2.4, 0.0));
    let stands = up((q.0, q.1 + 6.0), 0.0);
    let shakes = call * wave(7.0 * b);
    let thud = dmath::exp(-5.0 * (b - STANDS));
    let hot = (0.30 + 0.70 * dmath::exp(-0.45 * (b - STANDS))).max(call) + 0.12 * (1.0 - b.rem_euclid(1.0));
    let lean = PI + side * (0.20 + 0.16 * shakes) + 0.25 * thud * wave(3.0 * b);
    let call_to = |t: &Told| t.sq.last().map(|&q| s.at(q));
    match (home, fetched) {
        (Some(t), _) if b >= t.b => {
            // home, through everybody: slowly at first, then like a bullet
            let u = seg(b, t.b, t.b + t.n);
            if u >= 1.0 {
                return;
            }
            let Some(to) = call_to(t) else { return };
            let way = angle(q, to);
            let hand = its_hand(s, it.by, -leans(way));
            let spot = between(up(q, 30.0 + 34.0 * eo(seg(u, 0.0, 0.4))), hand, u * u);
            hammer(
                fx,
                Place::facing(spot, lean + leans(way) * 5.0 * PI * u * u),
                78.0,
                1.12,
                1.0,
            );
            fx.streaks(spot, way, 60.0 + 190.0 * u, 60.0, HOT, 0.95 * u);
            fx.streaks(spot, way, 40.0 + 120.0 * u, 30.0, EMBER, 0.95 * u);
            return;
        }
        (None, Some(t)) if b >= t.b => {
            let u = seg(b, t.b, t.b + 0.65);
            if u < 1.0 {
                let Some(to) = call_to(t) else { return };
                let (x, y, h) = between(up(q, 20.0), up(to, 90.0), u);
                let spot = (x, y, h + 80.0 * bump(u));
                hammer(fx, Place::facing(spot, lean + 3.0 * PI * u), 78.0, 1.12, 1.0);
            }
            return;
        }
        _ => {}
    }
    // (its Bass Trumpet is out: it falls to dust)
    let gone = seg(out, 0.0, 0.7);
    let hop_up = 10.0 * call * hop(b.rem_euclid(0.5), 0.0, 0.4);
    let spot = (stands.0, stands.1, stands.2 + hop_up);
    hammer(fx, Place::facing(spot, lean), 112.0, 1.12 * (1.0 - gone), hot.min(1.0));
    if gone > 0.0 {
        fx.dust(q, 60.0, gone, u64::from(it.id));
        return;
    }
    fx.scorch(q, 58.0, 0.7, u64::from(it.id));
    // it steams with every beat, and more when it is called
    for k in 0..2 {
        let a = b - f64::from(k);
        let (n, u) = (a.floor().max(0.0) as u32, a.rem_euclid(1.0) / 2.0 + 0.5 * f64::from(k));
        if a >= 0.0 {
            let way = 30.0 * dice(it.id + n, 3) - 15.0;
            let puff = (q.0 + way * u, q.1 - 4.0, 60.0 + 100.0 * u);
            cloud(fx, puff, 24.0 + 18.0 * u, 5, mix(WHITE, SMOKE, 0.2), u, it.id * 7 + n);
        }
    }
    if call > 0.0 {
        fx.sparks(
            up(q, 30.0),
            HOT,
            7,
            b.rem_euclid(0.5) * s.beat,
            u64::from(it.id) + (2.0 * b) as u64,
        );
    }
}

/// How the hammer comes to it, in floor units over the floor.
fn call_way(s: &Scene, p: &Played) -> Option<(f64, f64)> {
    let t = p.told("caught")?;
    let at = squares(t, s);
    Some((angle(at[0], at[1]), t.n))
}

fn in_its_way(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((way, _)) = call_way(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        let pushed = eo(seg(b, -0.02, 0.12)) * (1.0 - eo(seg(b, 0.35, 1.0)));
        let calls = there(b, -2.2, -0.05, 0.4);
        let off = polar((0.0, 0.0), way, 34.0 * pushed - 8.0 * calls);
        return Body {
            by: (off.0, off.1, 0.0),
            roll: leans(way) * (30.0 * pushed - 10.0 * calls),
            squash: (1.0 - 0.14 * hop(b, -0.02, 0.25), 1.0 + 0.10 * hop(b, -0.02, 0.25)),
            ..Body::SAME
        };
    }
    let hit = p.blows.iter().find(|h| h.who == who);
    hit.map_or(Body::SAME, |h| {
        let u = b - h.b;
        let turn = if u >= 0.0 { 360.0 * eo(seg(u, 0.0, 0.9)) } else { 0.0 };
        Body {
            roll: leans(way) * turn,
            ..knocked(u, way, 0.9)
        }
    })
}

/// The open glove, the last enemies in the way, and the catch.
fn catches(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((way, _)) = call_way(s, p) else { return };
    let side = -leans(way);
    let hand = its_hand(s, p.who, side);
    let k = spring(seg(b, -3.7, -3.3)) * (1.0 - seg(b, 1.3, 1.7));
    let caught = b >= -0.01;
    // toward the hammer: its way on the screen
    let a = side * 1.45;
    if caught {
        let swing = -side * 0.5 * dmath::exp(-2.6 * b) * dmath::cos(9.0 * b);
        // and over its shoulder with it, so that everybody is seen again
        let over = eo(seg(b, 0.45, 0.95));
        let a = 0.25 * side + swing - side * 1.1 * over;
        let hand = moved(hand, (-side * 52.0 * over, -40.0 * over, 30.0 * over));
        hammer(fx, Place::facing(hand, a), 24.0, 1.12 * k, 1.0 - 0.5 * seg(b, 0.0, 1.5));
        gauntlet(fx, (hand.0, hand.1 + 6.0, hand.2), a, 0.0, k);
        let age = b * s.beat;
        fx.star(
            (hand.0, hand.1 + 20.0, hand.2 + 20.0),
            74.0,
            EMBER,
            age,
            u64::from(p.sn),
        );
        fx.shock((hand.0, hand.1), 130.0, seg(b, 0.0, 0.7), HOT);
        fx.dust(s.foot(p.who), 70.0, seg(b, 0.0, 1.0), u64::from(p.sn));
    } else {
        let wants = 1.0 + 0.12 * wave(4.0 * b) * seg(b, -2.4, 0.0);
        gauntlet(fx, hand, a, 1.0, 0.92 * k * wants);
        // it calls
        let call = (b * 1.0).rem_euclid(1.0);
        if b > -2.6 {
            let r = 26.0 + 60.0 * call;
            let from = dmath::PI / 2.0 - a;
            fx.arc3(
                hand,
                r,
                from - 0.6,
                from + 0.6,
                6.0 * (1.0 - call) + 1.0,
                HOT,
                0.9 * (1.0 - call),
            );
        }
    }
    for (i, h) in p.blows.iter().enumerate() {
        let u = b - h.b;
        let (x, y, z) = up(s.foot_at(h.who, p.one), MID);
        clang(
            fx,
            s,
            (x, y + 22.0, z),
            Some(way),
            u,
            1.15,
            u64::from(p.sn) * 3 + i as u64,
        );
    }
}

// ---- VALKYRIE RIDE

/// How high one sits on a winged horse, and when that is under it, in beats after it has come.
const SITS: f64 = Horse::BACK;
const GETS_ON: f64 = 0.5;
/// The big beat of the first ride, in beats after its horse has come.
const HIT: f64 = 3.0;
/// How high a head is that somebody stamps on.
const HEAD: f64 = 44.0;

/// The first ride: over all these points, two squares a beat, on the head of the last but one with the big beat, and down.
struct Ride {
    pts: Vec<(f64, f64)>,
    /// How high it flies over each of them: over a head, or as high as one still sees its rider.
    flies: Vec<f64>,
    /// How much higher than a head it gets before it comes down on that.
    leaps: f64,
}

impl Ride {
    fn of(s: &Scene, it: &Stay) -> Option<Ride> {
        let pts = squares(&it.came, s);
        let on = *it.came.who.first()?;
        let foe = *pts.get(pts.len().checked_sub(2)?)?;
        let room = |p: (f64, f64)| headroom(s, up(p, 0.0)) + CLOSER - SITS - RIDER;
        let leaps = (room(foe) - 0.5 * CLOSER - HEAD).clamp(16.0, 96.0);
        let flies = pts
            .iter()
            .map(|&p| {
                let head = s.nearest(p, 30.0, |v| v == on).is_some();
                room(p).clamp(if head { HEAD + 16.0 } else { 10.0 }, 66.0)
            })
            .collect();
        (pts.len() > 2).then_some(Ride { pts, flies, leaps })
    }

    /// Where it is `b` beats after the horse came: over the floor, how high, and which way it goes.
    fn at(&self, b: f64) -> ((f64, f64), f64, f64) {
        let n = self.pts.len() - 2;
        let last = angle(self.pts[n - 1], self.pts[n]);
        if b >= HIT {
            let u = seg(b, HIT + 0.10, HIT + 0.62);
            let (a, z) = (self.pts[n], self.pts[n + 1]);
            let way = if dist(a, z) > 1.0 { angle(a, z) } else { last };
            let h = HEAD * (1.0 - ei(u)) + 46.0 * bump(u);
            return (
                (lerp(a.0, z.0, u), lerp(a.1, z.1, u)),
                h,
                turned(last, way, seg(u, 0.0, 0.5)),
            );
        }
        let k = ((b - HIT) * 2.0 + n as f64).max(0.0);
        let i = (k.floor() as usize).min(n - 1);
        let u = (k - i as f64).clamp(0.0, 1.0);
        let (a, z) = (self.pts[i], self.pts[i + 1]);
        let way = angle(a, z);
        let way = if i > 0 {
            turned(angle(self.pts[i - 1], a), way, seg(u, 0.0, 0.4))
        } else {
            way
        };
        let flies = self.flies[i + 1];
        let from = if i == 0 { 0.0 } else { self.flies[i] };
        let h = if i == n - 1 {
            // high up, and down with all four hooves
            lerp(from, HEAD, u) + self.leaps * bump(u * u)
        } else {
            lerp(from, flies, eo(u)) + 14.0 * bump(u)
        };
        ((lerp(a.0, z.0, u), lerp(a.1, z.1, u)), h, way)
    }

    fn rides(&self, b: f64) -> f64 {
        let n = (self.pts.len() - 2) as f64;
        there(b, HIT - 0.5 * n - 0.1, HIT + 0.65, 0.2)
    }
}

/// The way somebody goes just now, and how fast it is (0 to 1).
fn goes_along(s: &Scene, who: usize) -> (f64, f64) {
    let (p, q) = (s.foot_at(who, s.t - 0.06), s.foot_at(who, s.t + 0.06));
    let far = dist(p, q);
    (if far > 0.5 { angle(p, q) } else { 0.0 }, (far / 14.0).clamp(0.0, 1.0))
}

/// How high its horse jumps over whoever is under it just now.
fn over_heads(s: &Scene, who: usize) -> f64 {
    let at = s.foot(who);
    let under = s.nearest(at, 105.0, |v| v == who);
    under.map_or(0.0, |v| HEAD * (1.0 - seg(dist(at, s.foot(v)), 45.0, 105.0)))
}

/// How high a rider's bar is over its horse's back.
const RIDER: f64 = 2.4 * MID + 12.0;
/// The farthest a horse comes to the front.
const CLOSER: f64 = 70.0;

/// How far to the front a horse comes that is `h` over the boards at `at`, so that the ribbon with the move's name does not
/// hide whoever sits on it: in the back rows. `on` a head (0 to 1) it is less, or it would hide that one.
fn comes_closer(s: &Scene, at: (f64, f64), h: f64, on: f64) -> f64 {
    let top = h + SITS + RIDER;
    (top - headroom(s, up(at, 0.0))).clamp(0.0, lerp(CLOSER, 0.5 * CLOSER, on))
}

fn on_horseback(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() == Some(&who) {
        let off = b - it.goes;
        let sits = spring(seg(b, GETS_ON - 0.12, GETS_ON + 0.25)) * (1.0 - ei(seg(off, 0.0, 0.32)));
        let thud = hop(off, 0.30, 0.55);
        let mut body = Body {
            by: (0.0, 0.0, SITS * sits),
            squash: (1.0 + 0.2 * thud, 1.0 - 0.2 * thud),
            ..Body::SAME
        };
        let foot = s.foot(who);
        if let Some(ride) = Ride::of(s, it).filter(|_| b < HIT + 1.0) {
            let ((x, y), h, way) = ride.at(b);
            let closer = sits * comes_closer(s, (x, y), h, there(b, HIT - 0.35, HIT + 0.55, 0.3));
            body.by = (x - foot.0, y - foot.1 + closer, h + SITS * sits);
            body.roll = leans(way) * 10.0 * ride.rides(b);
        } else {
            let (way, fast) = goes_along(s, who);
            let fast = if off > 0.0 { 0.0 } else { fast };
            let over = over_heads(s, who);
            let h = fast * (16.0 + over);
            body.by.1 += sits * comes_closer(s, foot, h, fast * over / HEAD);
            body.by.2 += h;
            body.roll = leans(way) * 10.0 * fast;
        }
        return body;
    }
    // whoever the hooves of the others come down on
    let mut all = Body::SAME;
    for t in it.all("tramples").filter(|t| t.who.first() == Some(&who)) {
        all = all.and(stamped_on(b - t.b, 0.7));
    }
    all
}

/// Somebody under four hooves.
fn stamped_on(b: f64, much: f64) -> Body {
    if !(-0.02..1.4).contains(&b) {
        return Body::SAME;
    }
    let flat = eo(seg(b, -0.02, 0.04)) * (1.0 - spring(seg(b, 0.22, 0.75)));
    Body {
        squash: (1.0 + 0.55 * much * flat, 1.0 - 0.62 * much * flat),
        ..Body::SAME
    }
}

fn under_hooves(p: &Played, b: f64, who: usize) -> Body {
    let hit = p.blows.iter().find(|h| h.who == who);
    hit.map_or(Body::SAME, |h| stamped_on(b - h.b, if h.b < -0.01 { 0.7 } else { 1.0 }))
}

/// To which side the horse of `on` holds its head while it stands at `at`, with everybody else where they were at second `t`:
/// to its nearest enemy (1 right, -1 left), or away from somebody right beside it, so that it hides nobody.
fn heads_to(s: &Scene, on: usize, at: (f64, f64), t: f64) -> f64 {
    let others: Vec<(usize, (f64, f64))> = (0..12)
        .filter(|&v| v != on && s.ball_at(v, t).is_some())
        .map(|v| (v, s.foot_at(v, t)))
        .collect();
    let foe = others
        .iter()
        .filter(|(v, _)| s.ring(*v) != s.ring(on))
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)));
    let side = if foe.is_some_and(|f| f.1.0 < at.0) { -1.0 } else { 1.0 };
    let taken = |side: f64| {
        others.iter().any(|(_, p)| {
            let (x, y) = (side * (p.0 - at.0), p.1 - at.1);
            (40.0..160.0).contains(&x) && (-140.0..30.0).contains(&y)
        })
    };
    if taken(side) && !taken(-side) { -side } else { side }
}

/// The horse under somebody: it swoops down, carries it, and flies away again.
fn horse_under(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let Some(((x, y, h), _)) = s.ball(on) else { return };
    let off = b - it.goes;
    let ride = Ride::of(s, it).filter(|_| b < HIT + 1.0);
    // it stands with its side to us, a little to the front, and turns round on a beat
    let since = b.rem_euclid(1.0);
    let heads = |b0: f64| {
        let t = s.t + (b0 - b) * s.beat;
        // (on its first ride it knows already where it will stand)
        let at = match &ride {
            Some(r) if b0 < HIT => r.pts[0],
            Some(r) => r.pts[r.pts.len() - 1],
            None => s.foot_at(on, t),
        };
        heads_to(s, on, at, t)
    };
    let side = heads(if off > 0.0 { it.goes } else { b - since });
    let was = if off > 0.0 { side } else { heads(b - since - 1.0) };
    let aside = |side: f64| if side > 0.0 { 0.50 } else { PI - 0.50 };
    let stands = turned(aside(was), aside(side), eo(seg(since, 0.0, 0.45)));
    let (way, fast) = match &ride {
        Some(r) => (turned(stands, r.at(b).2, r.rides(b)), r.rides(b)),
        None => {
            let (way, fast) = goes_along(s, on);
            (turned(stands, way, fast), fast)
        }
    };
    let comes = eo(seg(b, 0.0, GETS_ON));
    let foot = (x, y - 3.0, h - MID - SITS);
    let mut at = (
        foot.0 - side * 230.0 * (1.0 - comes),
        foot.1 - 40.0 * (1.0 - comes),
        foot.2.max(0.0) + 300.0 * (1.0 - comes),
    );
    let mut beats = fast.max(1.0 - comes);
    let leaves = seg(off, 0.05, 1.5);
    if off > 0.0 {
        let ground = s.foot(on);
        let u = ei(leaves);
        at = (
            ground.0 + side * (24.0 + 330.0 * u),
            ground.1 - 6.0 - 60.0 * u,
            30.0 * eo(leaves) + 420.0 * u,
        );
        beats = 1.0;
    }
    if leaves >= 1.0 {
        return;
    }
    let horse = Horse {
        run: 2.0 * b,
        much: beats,
        flap: lerp(0.84 + 0.12 * wave(0.5 * b), flaps(b, 2.0), beats),
        b,
    };
    horse.draw(fx, at, shows(way, side), 1.0);
    if fast > 0.3 || comes < 1.0 || off > 0.0 {
        // embers behind it
        let mane = (at.0, at.1, at.2 + 70.0);
        fx.embers(
            mane,
            way + PI,
            b.rem_euclid(0.5) * s.beat,
            0.4,
            5,
            200.0,
            EMBER,
            (2.0 * b) as u64 + u64::from(it.id),
        );
    }
    if off > 0.0 && off < 0.9 {
        fx.dust(s.foot(on), 50.0, seg(off, 0.3, 0.9), u64::from(it.id));
    }
    for (i, t) in it.all("tramples").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        horseshoes(fx, s, s.foot(foe), b - t.b, 0.75, u64::from(it.id) * 5 + i as u64);
    }
}

/// A horseshoe on the page at `at`, turned by `roll`: a flat bow of steel with its nail holes.
fn horseshoe(fx: &mut Fx, at: P3, roll: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    const N: u32 = 14;
    // from one heel over the toe to the other: its middle line, and which way is out
    let bow = |i: f64| {
        let a = -0.92 + (dmath::PI + 1.84) * i / f64::from(N);
        ((16.0 * dmath::cos(a), 18.5 * dmath::sin(a)), dmath::sin(a))
    };
    let edge = |i: u32, side: f64| {
        let ((x, y), high) = bow(f64::from(i));
        let k = 1.0 + side * lerp(0.23, 0.33, seg(high, -0.8, 1.0));
        (x * k, y * k)
    };
    let line: Vec<(f64, f64)> = (0..=N)
        .map(|i| edge(i, 1.0))
        .chain((0..=N).rev().map(|i| edge(i, -1.0)))
        .collect();
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.slab(&line, STEEL);
    for i in [1.6, 3.2, 4.8, 9.2, 10.8, 12.4] {
        t.dot(bow(i).0, 2.3, [40.0, 38.0, 60.0]).flat();
    }
    fx.tool(t);
}

/// Four horseshoes jump off a head that somebody has just ridden over.
fn horseshoes(fx: &mut Fx, s: &Scene, foot: (f64, f64), b: f64, size: f64, seed: u64) {
    if !(0.0..1.5).contains(&b) {
        return;
    }
    let age = b * s.beat;
    let top = up((foot.0, foot.1 + 14.0), 60.0);
    fx.blow(top, None, WING, size, age, seed);
    fx.sparks(top, WING, (22.0 * size) as usize, age, seed + 1);
    fx.shock(foot, 150.0 * size, seg(b, 0.0, 0.8), WING);
    // (two to each side: one far, one high)
    for (side, far, high) in [
        (-1.0, 165.0, 90.0),
        (1.0, 175.0, 100.0),
        (-1.0, 78.0, 170.0),
        (1.0, 88.0, 180.0),
    ] {
        let out = far * size * eo(seg(b, 0.0, 1.2));
        let h = 60.0 + high * size * bump(seg(b, 0.0, 1.25)) - 30.0 * b;
        let at = (top.0 + side * out, top.1 + 8.0 + 0.1 * out, h.max(4.0));
        let k = 1.0 - seg(b, 0.9, 1.4);
        horseshoe(fx, at, side * (0.4 + 3.0 * b), 0.95 * size * k);
    }
}

fn comes_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    for (i, h) in p.blows.iter().enumerate() {
        let size = if h.b < -0.01 { 0.75 } else { 1.3 };
        horseshoes(
            fx,
            s,
            s.foot_at(h.who, p.one),
            b - h.b,
            size,
            u64::from(p.sn) * 7 + i as u64,
        );
    }
}

// ---- B FLAT

/// How high the anvil is.
const ANVIL: f64 = 52.0;
/// What is left of the height of a ball after each blow.
const FLATTER: [f64; 4] = [1.0, 0.70, 0.42, 0.14];
/// When the Bass Trumpet takes the plate, and when it has it on its arm.
const TAKES: (f64, f64) = (0.40, 0.95);

/// How flat somebody is at beat `b`, how high it is thrown up, and how it wobbles.
fn flattened(b: f64) -> f64 {
    let mut high = 1.0;
    for (i, t) in [-2.0, -1.0, 0.0].into_iter().enumerate() {
        let k = seg(b, t - 0.03, t + 0.03);
        high = lerp(high, FLATTER[i + 1], k);
        if b > t {
            high *= 1.0 + 0.12 * dmath::exp(-6.0 * (b - t)) * dmath::sin(18.0 * (b - t));
        }
    }
    high
}

fn gets_flat(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("anvil") else { return Body::SAME };
    let at = squares(t, s);
    let way = angle(at[1], at[0]);
    if who == p.who {
        // with all its weight behind every blow
        let u = (b + 3.0).rem_euclid(1.0);
        let on = there(b, -2.9, 0.1, 0.1);
        let lifts = on * eo(seg(u, 0.1, 0.6)) * (1.0 - ei(seg(u, 0.8, 1.0)));
        let off = polar((0.0, 0.0), way, 10.0 * on - 14.0 * lifts);
        let proud = hop(b, 0.75, 1.3);
        return Body {
            by: (off.0, off.1, 16.0 * lifts + 22.0 * proud),
            roll: leans(way) * (14.0 * on - 30.0 * lifts),
            ..Body::SAME
        };
    }
    if !t.who.contains(&who) || b > 0.0 {
        return Body::SAME;
    }
    let high = flattened(b);
    let sits = spring(seg(b, -2.75, -2.35));
    let jumps = 26.0 * hop(b, -2.8, -2.25);
    Body {
        by: (0.0, 0.0, ANVIL * sits + jumps - MID * (1.0 - high)),
        squash: (1.0 + 0.62 * (1.0 - high), high),
        ..Body::SAME
    }
}

/// A black anvil on the floor at `q`, `k` of it out of the boards.
fn anvil(fx: &mut Fx, q: (f64, f64), side: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let y = |v: f64| v * k;
    let x = |v: f64| -side * v;
    // its top, seen from above
    let mut top = Tool::new(Place::level((q.0, q.1, y(ANVIL)), 0.0));
    top.slab(&[(-58.0, -20.0), (-58.0, 20.0), (58.0, 20.0), (58.0, -20.0)], PALE);
    fx.tool(top);
    let mut t = Tool::sized(Place::facing((q.0, q.1 + 20.0, 0.0), 0.0), 1.0);
    t.slab(
        &[
            (x(-44.0), y(0.0)),
            (x(-34.0), y(12.0)),
            (x(34.0), y(12.0)),
            (x(44.0), y(0.0)),
        ],
        IRON,
    )
    .slab(
        &[
            (x(-20.0), y(10.0)),
            (x(-16.0), y(28.0)),
            (x(16.0), y(28.0)),
            (x(20.0), y(10.0)),
        ],
        mix(IRON, INK, 0.35),
    )
    .slab(
        &[
            (x(-56.0), y(52.0)),
            (x(-56.0), y(28.0)),
            (x(34.0), y(26.0)),
            (x(52.0), y(34.0)),
            (x(86.0), y(50.0)),
            (x(50.0), y(52.0)),
        ],
        IRON,
    )
    .rod((x(-52.0), y(48.0)), (x(58.0), y(48.0)), 3.6, PALE);
    fx.tool(t);
}

fn on_the_anvil(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("anvil") else { return };
    let at = squares(t, s);
    let (q, me) = (at[0], at[1]);
    let side = leans(angle(me, q));
    let k = spring(seg(b, -2.8, -2.4)) * (1.0 - ei(seg(b, 1.0, 1.4)));
    anvil(fx, q, side, k);
    if (0.0..0.8).contains(&(b + 2.7)) {
        fx.dust(q, 70.0, seg(b, -2.7, -1.9), u64::from(p.sn));
    }
    // the hammer goes up slowly and comes down on every beat
    let u = (b + 3.0).rem_euclid(1.0);
    let rests = b >= 0.0;
    let lifts = if rests {
        eo(seg(b, 0.2, 0.6))
    } else {
        eo(seg(u, 0.12, 0.62)) * (1.0 - dmath::pow(seg(u, 0.80, 1.0), 3.0))
    };
    let lifts = if b < -2.95 {
        0.8
    } else {
        lifts.max(1.0 - seg(b, -2.95, -2.2))
    };
    let size = seg(b, -3.4, -2.9) * (1.0 - seg(b, 0.55, 0.95));
    let top = ANVIL + 2.0 * MID * flattened(b);
    let hand = (
        q.0 - side * (88.0 + 6.0 * lifts),
        q.1 + 20.0,
        lerp(top + 30.0, 128.0, lifts),
    );
    let a = side * lerp(PI / 2.0, -0.55, lifts);
    hammer(fx, Place::facing(hand, a), 0.0, 1.12 * size, 1.0);
    gauntlet(fx, (hand.0, hand.1 + 6.0, hand.2), a, 0.0, size);
    for (i, t0) in [-2.0, -1.0, 0.0].into_iter().enumerate() {
        let on = up((q.0, q.1 + 24.0), ANVIL + 2.0 * MID * FLATTER[i + 1]);
        clang(
            fx,
            s,
            on,
            None,
            b - t0,
            0.85 + 0.3 * i as f64,
            u64::from(p.sn) * 3 + i as u64,
        );
        if b >= t0 {
            fx.shock(q, 100.0 + 40.0 * i as f64, seg(b - t0, 0.0, 0.6), HOT);
        }
    }
}

/// Where the shield is `b` beats after the last blow, how far it is turned up from lying (0 to 1), and toward which side it hangs.
fn shield_place(s: &Scene, it: &Stay, b: f64) -> Option<(P3, f64, f64)> {
    let at = squares(&it.came, s);
    let (&q, &me) = (at.first()?, at.get(1)?);
    let ((x, y, h), r) = s.ball(it.by)?;
    let side = leans(angle(me, q));
    let mut arm = (x + side * 0.72 * r, y + 30.0, h - 4.0);
    // toward whoever hits it
    for t in it.all("dong") {
        let Some(&foe) = t.who.first() else { continue };
        let k = there(b, t.b - 0.55, t.b + 0.9, 0.3);
        let way = angle((x, y), s.foot(foe));
        let kick = 16.0 * dmath::exp(-5.0 * (b - t.b).max(0.0)) * f64::from(u8::from(b >= t.b));
        let to = polar((x, y), way, 0.95 * r - kick);
        arm = between(arm, (to.0, to.1 + 16.0, h), k);
    }
    let u = seg(b, TAKES.0, TAKES.1);
    let (px, py, ph) = between(up(q, ANVIL + 8.0), arm, eo(u));
    Some(((px, py, ph + 60.0 * bump(u)), eo(u), side))
}

/// The page of somebody flat that is turned up from lying by `k` and leans by `a`.
fn plate_page(at: P3, k: f64, a: f64) -> Place {
    let v = lerp(0.16, 1.0, k) * PI / 2.0;
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    let page = |x: f64, y: f64| (x, -y * dmath::cos(v), y * dmath::sin(v));
    Place {
        at,
        x: page(co, -si),
        y: page(si, co),
    }
}

fn worn(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let out = b - it.goes;
    let foot = s.foot(who);
    if out < 0.0 {
        let Some((at, ..)) = shield_place(s, it, b) else {
            return Body::HIDDEN;
        };
        return Body {
            by: (at.0 - foot.0, at.1 - foot.1, at.2 - MID),
            ..Body::HIDDEN
        };
    }
    // off its arm, and round again with a plop
    let Some(((x, y, h), ..)) = shield_place(s, it, it.goes - 0.01) else {
        return Body::SAME;
    };
    let left = 1.0 - seg(out, 0.0, 0.7);
    let from = s.foot_at(who, s.t - out * s.beat);
    let pops = spring(seg(out, 0.05, 0.6));
    let thud = 0.22 * hop(out, 0.68, 0.95);
    Body {
        by: ((x - from.0) * left, (y - from.1) * left, (h - MID) * left),
        roll: 360.0 * (1.0 - left),
        squash: (lerp(1.25, 1.0, pops) + thud, lerp(0.3, 1.0, pops) - thud),
        ..Body::SAME
    }
}

fn shield_on(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let out = b - it.goes;
    if out >= 0.0 {
        if let Some((at, ..)) = shield_place(s, it, it.goes - 0.01) {
            fx.puff(at, 40.0, WHITE, seg(out, 0.0, 0.7), u64::from(it.id));
            fx.star(at, 44.0, STEEL, out * s.beat, u64::from(it.id));
        }
        return;
    }
    let Some((at, up_by, side)) = shield_place(s, it, b) else {
        return;
    };
    let mut wobble = 0.10 * wave(0.5 * b) * up_by;
    if b < TAKES.0 {
        wobble += 0.22 * dmath::exp(-5.0 * b) * dmath::sin(26.0 * b);
    }
    let mut yaw = 0.0;
    let mut size = 1.18;
    for (i, t) in it.all("dong").enumerate() {
        let u = b - t.b;
        if !(0.0..2.0).contains(&u) {
            continue;
        }
        yaw += 34.0 * dmath::exp(-2.6 * u) * dmath::cos(30.0 * u);
        size += 0.18 * dmath::exp(-7.0 * u);
        let age = u * s.beat;
        let seed = u64::from(it.id) * 11 + i as u64;
        let front = (at.0, at.1 + 14.0, at.2);
        fx.blow(front, None, STEEL, 1.05, age, seed);
        // it rings like a gong
        for k in 0..3 {
            let v = seg(u, 0.16 * f64::from(k), 0.16 * f64::from(k) + 0.8);
            if v > 0.0 && v < 1.0 {
                fx.ring3(
                    front,
                    54.0 + 120.0 * eo(v),
                    11.0 * (1.0 - v),
                    mix(STEEL, WHITE, 0.4),
                    1.0 - v,
                );
            }
        }
    }
    let page = plate_page(at, up_by, side * 0.14 * up_by + wobble);
    fx.card(Card::new(foe, page).size(size).yaw(yaw).edge(STEEL, 8.0));
    if up_by > 0.9 {
        // the glove that holds it, at its edge
        let hand = (at.0 - side * 40.0, at.1 + 6.0, at.2 - 26.0);
        gauntlet(fx, hand, side * 0.9, 0.0, 0.72);
    }
}

// ---- NOT OVER YET

/// How long the spear is.
const LONG: f64 = 196.0;

/// The opera helmet on the ball of `who`: two horns and two long yellow braids that hang out by `flies` (0 down, 1 level).
fn helmet(fx: &mut Fx, s: &Scene, who: usize, lift: f64, roll: f64, flies: (f64, f64), k: f64) {
    let Some(((x, y, h), r)) = s.ball(who) else { return };
    if k < 0.05 {
        return;
    }
    let size = k * (1.0 + 0.55 * (r / MID - 1.0));
    let a = roll * PI / 180.0;
    let top = Place::facing((x, y, h), a).point((0.0, 0.52 * r));
    let page = Place::facing((top.0, top.1 + 20.0, top.2 + 8.0 + lift), a);
    let mut t = Tool::sized(page, size);
    for (side, out) in [(-1.0, flies.0), (1.0, flies.1)] {
        // a braid: thick links and a bow
        let mut p = (side * 33.0, 0.0);
        for i in 0..5 {
            let u = f64::from(i) / 4.0;
            let ang = side * (0.16 + 1.5 * out + 0.25 * u * out);
            let q = (p.0 + 17.0 * dmath::sin(ang), p.1 - 17.0 * dmath::cos(ang));
            t.oval(
                q,
                11.5 - 1.2 * f64::from(i),
                11.5,
                if i % 2 == 0 { HAIR } else { mix(HAIR, HOT, 0.22) },
            );
            p = q;
        }
        t.dot((p.0 - 9.0, p.1 - 6.0), 7.0, RED)
            .dot((p.0 + 9.0, p.1 - 6.0), 7.0, RED)
            .taper(
                &[(p.0, p.1 - 6.0), (p.0 + 5.0 * side * out, p.1 - 22.0)],
                6.0,
                10.0,
                HAIR,
            );
        // a horn
        t.taper(
            &[
                (side * 26.0, 20.0),
                (side * 48.0, 26.0),
                (side * 62.0, 44.0),
                (side * 62.0, 72.0),
            ],
            12.0,
            3.5,
            mix(WHITE, WING, 0.18),
        );
    }
    let dome: Vec<(f64, f64)> = (0..=10)
        .map(|i| {
            let a = PI * f64::from(i) / 10.0;
            (41.0 * dmath::cos(a), 42.0 * dmath::sin(a))
        })
        .collect();
    t.slab(&dome, STEEL)
        .metal()
        .rod((0.0, 4.0), (0.0, 42.0), 5.0, WING)
        .rod((-41.0, 1.0), (41.0, 1.0), 7.5, WING)
        .metal()
        .dot((0.0, 2.0), 9.0, HOT);
    fx.tool(t);
}

/// The spear, its foot in the floor at `q`, leaning by `a`.
fn spear(fx: &mut Fx, q: P3, a: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(q, a), k);
    t.rod((0.0, 0.0), (0.0, LONG - 40.0), 6.4, LEATHER)
        .rod((-15.0, LONG - 48.0), (15.0, LONG - 48.0), 6.0, WING)
        .slab(
            &[
                (-13.0, LONG - 40.0),
                (-19.0, LONG - 20.0),
                (0.0, LONG + 26.0),
                (19.0, LONG - 20.0),
                (13.0, LONG - 40.0),
            ],
            STEEL,
        )
        .metal()
        .rod((0.0, LONG - 34.0), (0.0, LONG + 6.0), 2.4, WHITE)
        .slab(&[(4.0, LONG - 56.0), (42.0, LONG - 68.0), (4.0, LONG - 86.0)], RED);
    fx.tool(t);
}

/// Where the spear is in the floor, beside the one who has rammed it in.
fn spear_foot(s: &Scene, sq: Sq) -> P3 {
    let (x, y) = s.at(sq);
    let side = if s.geo.on(i32::from(sq.c) + 1, i32::from(sq.r)) {
        1.0
    } else {
        -1.0
    };
    (x + side * 54.0, y + 8.0, 0.0)
}

fn shaken_up(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let lifts = eo(seg(b, -1.3, -0.5)) * (1.0 - ei(seg(b, -0.18, 0.0)));
        let thud = hop(b, -0.01, 0.35);
        return Body {
            by: (0.0, 0.0, 26.0 * lifts),
            squash: (1.0 + 0.2 * thud, 1.0 - 0.2 * thud),
            ..Body::SAME
        };
    }
    if !p.blows.iter().any(|h| h.who == who) {
        return Body::SAME;
    }
    let k = hop(b, 0.0, 0.85);
    Body {
        by: (0.0, 0.0, 74.0 * k),
        roll: 40.0 * wave(1.2 * b) * k,
        squash: (1.0 + 0.24 * hop(b, 0.8, 1.15), 1.0 - 0.24 * hop(b, 0.8, 1.15)),
        ..Body::SAME
    }
}

/// The helmet comes down out of a light, the spear goes up and into the floor.
fn rams_it_in(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let foot = spear_foot(s, p.at);
    let at = s.at(p.at);
    if b < 0.0 {
        let k = spring(seg(b, -3.3, -2.8));
        let ((x, y, h), r) = s.ball(p.who).unwrap_or((up(at, MID), MID));
        let side = if foot.0 > at.0 { 1.0 } else { -1.0 };
        let near = eo(seg(b, -1.0, -0.4));
        let hand = (lerp(x + side * (r + 14.0), foot.0, near), y + 10.0, h - 24.0);
        spear(
            fx,
            (hand.0, hand.1, hand.2 - 14.0 + 30.0 * near * (1.0 - seg(b, -0.18, 0.0))),
            0.0,
            k,
        );
        gauntlet(fx, (hand.0, hand.1 + 6.0, hand.2 + 26.0), 0.0, 0.0, 0.85 * k);
        let falls = ei(seg(b, -1.1, 0.0));
        if b > -2.2 {
            // (as high as it can be seen)
            let most = (headroom(s, up(at, 0.0)) - 190.0).clamp(24.0, 130.0);
            let high = lerp(most, 0.0, falls) + 6.0 * wave(0.5 * b) * (1.0 - falls);
            fx.pool(at, 70.0, WING, 0.8 * seg(b, -2.2, -1.4));
            helmet(
                fx,
                s,
                p.who,
                high.max(0.0),
                6.0 * wave(0.5 * b) * (1.0 - falls),
                (0.9 * falls + 0.1, 0.9 * falls + 0.1),
                eo(seg(b, -2.2, -1.7)),
            );
        }
        return;
    }
    let age = b * s.beat;
    let seed = u64::from(p.sn);
    fx.blow((foot.0, foot.1 + 10.0, 10.0), None, WING, 1.25, age, seed);
    for (i, r) in [150.0, 210.0].into_iter().enumerate() {
        fx.shock(
            (foot.0, foot.1),
            r,
            seg(b, 0.14 * i as f64, 0.8 + 0.14 * i as f64),
            if i == 0 { WING } else { HOT },
        );
    }
    fx.dust((foot.0, foot.1), 90.0, seg(b, 0.0, 1.2), seed);
    fx.chips((foot.0, foot.1, 8.0), None, age, 0.9, 12, 330.0, LEATHER, seed);
}

/// When it sings, if that is told.
fn singing(it: &Stay) -> Option<&Told> {
    it.all("sings").next()
}

/// How much bigger it is with its breath held.
const SWELLS: f64 = 0.62;

/// How big it swells up before it sings: `u` beats from the big one.
fn swells(u: f64) -> f64 {
    let breath = 0.45 * eo(seg(u, -3.0, -1.7)) + 0.65 * eo(seg(u, -1.5, -0.45));
    breath * (1.0 - eo(seg(u, SOUNDS, 0.55)))
}

fn stands_its_ground(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if who != it.by {
        return Body::SAME;
    }
    let mut all = Body::SAME;
    // one last sliver: the bar in the picture is its own
    if last_sliver(s, it, b) {
        all.bar = 0.0;
    }
    for t in it.all("shaken") {
        let u = b - t.b;
        if (0.0..1.0).contains(&u) {
            let k = dmath::exp(-4.0 * u) * dmath::sin(22.0 * u);
            all.roll += 16.0 * k;
        }
    }
    if let Some(t) = singing(it) {
        let u = b - t.b;
        let big = swells(u);
        let blows = there(u, SOUNDS, 0.8, 0.15);
        all.scale = 1.0 + SWELLS * big;
        all.by.2 += MID * SWELLS * big;
        all.roll += 5.0 * wave(4.0 * u) * blows;
        all.squash = (1.0 + 0.10 * blows * wave(3.0 * u), 1.0 - 0.10 * blows * wave(3.0 * u));
    }
    all
}

/// Whether it is held up by nothing but the helmet.
fn last_sliver(s: &Scene, it: &Stay, b: f64) -> bool {
    b < it.goes && s.health(it.by).0 < 0.012
}

fn helmet_on(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let out = b - it.goes;
    let Some(((x, y, h), r)) = s.ball(it.by) else { return };
    // the braids hang and swing, and fly up with every hit
    let hits = it.all("shaken").map(|t| b - t.b).filter(|u| (0.0..2.0).contains(u));
    let hit = hits.map(|u| dmath::exp(-1.6 * u)).fold(0.0, f64::max);
    let mut out_by = (0.10 + 0.07 * wave(0.5 * b), 0.10 - 0.07 * wave(0.5 * b));
    let thud = dmath::exp(-2.5 * b);
    let fly = (0.85 * hit).max(0.95 * thud);
    out_by.0 += fly * (0.8 + 0.2 * wave(3.0 * b));
    out_by.1 += fly * (0.8 - 0.2 * wave(3.0 * b));
    let sung = singing(it);
    if let Some(t) = sung {
        let u = b - t.b;
        let blows = there(u, SOUNDS, 0.9, 0.12);
        out_by.0 = lerp(out_by.0, 0.95 + 0.12 * wave(4.0 * u), blows);
        out_by.1 = lerp(out_by.1, 0.95 - 0.12 * wave(4.0 * u), blows);
    }
    // off with a hop when it has sung
    let goes = seg(out, 0.0, 0.9);
    helmet(fx, s, it.by, 150.0 * eo(goes), 200.0 * goes, out_by, 1.0 - ei(goes));
    if let Some(&sq) = it.came.sq.first() {
        let foot = spear_foot(s, sq);
        let shakes = 0.16 * dmath::exp(-2.2 * b) * dmath::sin(30.0 * b) + 0.10 * hit * dmath::sin(24.0 * b);
        spear(fx, (foot.0, foot.1, -170.0 * ei(goes).min(0.0)), shakes, 1.0 - ei(goes));
        fx.scorch((foot.0, foot.1), 26.0, 0.8 * (1.0 - goes), u64::from(it.id));
    }
    if last_sliver(s, it, b) {
        // its bar hangs on one last red sliver
        let tilt = 10.0 * hit * wave(4.0 * b) + 4.0 * wave(0.5 * b);
        let mid = (x, y, h + r + 12.0);
        let beat = 1.0 - b.rem_euclid(1.0);
        fx.bar(
            Bar::of(
                s,
                it.by,
                (mid.0 - 36.0, mid.1, mid.2 + tilt),
                (mid.0 + 36.0, mid.1, mid.2 - tilt),
            )
            .filled(0.07 + 0.03 * beat)
            .thick(1.3),
        );
    }
}

fn sung_at(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("song") else { return Body::SAME };
    if !t.who.contains(&who) {
        return Body::SAME;
    }
    let at = squares(t, s);
    let way = angle(at[0], at[1]);
    let side = leans(way);
    // off its feet, over backwards, and up again
    let u = b;
    if !(0.0..2.2).contains(&u) {
        return Body::SAME;
    }
    let far = eo(seg(u, 0.0, 0.35)) * (1.0 - eo(seg(u, 1.0, 1.8)));
    let off = polar((0.0, 0.0), way, 62.0 * far);
    Body {
        by: (off.0, off.1, 66.0 * hop(u, 0.0, 0.6) + 18.0 * hop(u, 0.6, 0.9)),
        roll: side * (360.0 * eo(seg(u, 0.0, 0.8)) + 90.0 * far),
        squash: (1.0 + 0.2 * hop(u, 0.55, 0.8), 1.0 - 0.2 * hop(u, 0.55, 0.8)),
        ..Body::SAME
    }
}

/// It breathes in, and one thick gold wave rolls over the whole stage.
fn sings(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("song") else { return };
    let at = squares(t, s);
    let (from, to) = (at[0], at[1]);
    let way = angle(from, to);
    let Some((ball, r)) = s.ball(p.who) else { return };
    // air goes in from all sides
    for i in 0..7 {
        let u = (0.8 * b + 0.143 * f64::from(i)).rem_euclid(1.0);
        let a = dmath::TAU * f64::from(i) / 7.0 + 0.4;
        let far = lerp(200.0, r, ei(u));
        let (co, si) = (dmath::cos(a), dmath::sin(a));
        let at = (
            ball.0 + far * co,
            ball.1 + 0.5 * far * si,
            ball.2 + 0.4 * far * si.abs(),
        );
        let k = bump(u) * there(b, -3.0, -0.3, 0.3);
        if k > 0.05 {
            fx.puff(at, 22.0 * k, WHITE, 0.25, i as u64);
        }
    }
    if b < SOUNDS {
        return;
    }
    let far = dist(from, to).max(1.0);
    let mouth = up(polar(from, way, 34.0), ball.2 + 4.0);
    let seed = u64::from(p.sn);
    let foe = t.who.first().map_or(up(to, MID), |&v| up(s.foot_at(v, p.one), MID));
    // the wave: thick gold rings, bigger and bigger, that fly along its way
    let flies = dmath::atan2(0.87 * (foe.1 - from.1), foe.0 - from.0);
    let (co, si) = (dmath::cos(flies), dmath::sin(flies));
    for i in 0..5 {
        let v = seg(b, SOUNDS + 0.17 * f64::from(i), SOUNDS + 0.17 * f64::from(i) + 0.62);
        if v <= 0.0 || v >= 1.0 {
            continue;
        }
        let u = 1.35 * v;
        let at = between(mouth, (foe.0, foe.1, foe.2), u);
        let r = lerp(26.0, 100.0, v);
        let mut t = Tool::new(Place::facing((at.0, at.1 + 16.0, at.2), 0.0));
        let ring: Vec<(f64, f64)> = (0..=16)
            .map(|j| {
                let a = dmath::TAU * f64::from(j) / 16.0;
                // (narrow along its way)
                let (x, y) = (0.36 * r * dmath::cos(a), r * dmath::sin(a));
                (x * co + y * si, y * co - x * si)
            })
            .collect();
        let w = 13.0 * (1.0 - seg(v, 0.6, 1.0)).max(0.12);
        t.taper(&ring, w, w, if i % 2 == 0 { WING } else { mix(WING, WHITE, 0.6) });
        fx.tool(t);
    }
    // one giant note flies ahead of it, hits, and bounces off
    let side = leans(way);
    let v = seg(b, SOUNDS, 0.0);
    let gone = seg(b, 0.0, 1.2);
    let hits = (foe.0 - 30.0 * side, foe.1 + 26.0, foe.2 + 30.0);
    let spot = if b < 0.0 {
        between(mouth, hits, v)
    } else {
        (
            hits.0 - 60.0 * side * eo(gone),
            hits.1,
            hits.2 + 40.0 * eo(gone) + 120.0 * bump(0.6 * gone),
        )
    };
    let k = (0.35 + 0.65 * v) * (1.0 - ei(seg(gone, 0.5, 1.0)));
    if k > 0.05 && far > 0.0 {
        fx.note(spot, 104.0 * k, WING, side * (0.25 - 1.4 * gone));
    }
    if b < 0.0 {
        return;
    }
    fx.blow(
        (foe.0, foe.1 + 18.0, foe.2 + 6.0),
        Some(way),
        WING,
        1.5,
        b * s.beat,
        seed,
    );
    fx.shock(from, 230.0, seg(b, 0.0, 0.7), WING);
    fx.flash(mouth, WING, 2.4, 260.0, b * s.beat);
}

/// When the first of it is heard, a moment before the big beat.
const SOUNDS: f64 = -0.32;
