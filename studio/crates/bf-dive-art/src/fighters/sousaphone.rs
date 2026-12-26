//! Sousaphone, the drill: No square is safe: it comes from below and takes the stage apart.

use bf_picture::dive::air::Dome;
use bf_picture::dive::tricks::*;

use super::prelude::*;
use drill::{DEEP, LONG, STEEL as SHEEN, drill, screw};

mod drill;
pub mod facets;

pub static ART: Art = Art { play, stay, body, held };

const YELLOW: V3 = [255.0, 196.0, 40.0];
const HOT: V3 = [255.0, 226.0, 120.0];
const STEEL: V3 = [186.0, 198.0, 224.0];
const DOWNWARD: P3 = (0.0, 0.0, -1.0);
const UPWARD: P3 = (0.0, 0.0, 1.0);

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => drill_set(fx, s, p, b),
        Slot::Lv2 => screw_loose(fx, s, p, b),
        Slot::Lv3 => sinkhole(fx, s, p, b),
        Slot::Low => cut_time(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => under_way(s, p, b, who),
        Slot::Lv2 => screwing(s, p, b, who),
        Slot::Lv3 => sinking(s, p, b, who),
        Slot::Low => falling(s, p, b, who),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "screwed" => screwed(fx, s, it, b),
        "funnel" => slope(fx, s, it, b),
        _ => {}
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "screwed" if it.came.who.contains(&who) => stuck(it, b),
        "funnel" => on_the_slope(s, it, b, who),
        _ => Body::SAME,
    }
}

/// How far it has turned at beat `b`, speeding up over the half beat after `from`.
fn spun(b: f64, from: f64) -> f64 {
    const SPEED: f64 = 1.6 * dmath::TAU;
    let t = (b - from).max(0.0);
    SPEED * if t < 0.5 { t * t } else { t - 0.25 }
}

// ---- Drill set

/// A trip under the floor: when it dives in and when it is there, from where to where, and whom it comes up under.
struct Trip {
    dives: f64,
    from: (f64, f64),
    to: (f64, f64),
    on: Sq,
    start: Sq,
    foe: usize,
}

/// How long it takes to get down under the boards.
const DOWN: f64 = 0.3;
/// How high it jumps for that.
const JUMP: f64 = 84.0;

impl Trip {
    fn of(s: &Scene, p: &Played) -> Option<Trip> {
        let t = p.told("drill")?;
        let (&[start, on], &[foe]) = (t.sq.get(..2)?.try_into().ok()?, t.who.get(..1)?.try_into().ok()?);
        Some(Trip {
            dives: t.b,
            from: s.at(start),
            to: s.at(on),
            on,
            start,
            foe,
        })
    }

    fn there(&self) -> f64 {
        -0.1 + 0.17 * self.dives
    }

    /// Where it is under the floor, if it is down there.
    fn under(&self, b: f64) -> Option<(f64, f64)> {
        let u = seg(b, self.dives + 0.6 * DOWN, self.there());
        (b > self.dives + 0.6 * DOWN && b < 0.0).then(|| along(self.from, self.to, lerp(u, ei(eo(u)), 0.4)))
    }

    fn way(&self) -> f64 {
        angle(self.from, self.to)
    }

    /// How much the floor at `p` is lifted by it, and how far along its way that is from there.
    fn lifts(&self, p: (f64, f64), b: f64) -> (f64, f64) {
        let Some(now) = self.under(b) else { return (0.0, 0.0) };
        let (w, d) = (self.way(), (p.0 - now.0, p.1 - now.1));
        let (ahead, aside) = (
            d.0 * dmath::cos(w) + d.1 * dmath::sin(w),
            (d.1 * dmath::cos(w) - d.0 * dmath::sin(w)).abs(),
        );
        if aside > 52.0 || ahead.abs() > 105.0 {
            return (0.0, 0.0);
        }
        (0.5 + 0.5 * dmath::cos(dmath::PI * ahead / 105.0), ahead)
    }

    /// The square `q` as it lies now: lifted by what runs along under it.
    fn plate(&self, s: &Scene, q: Sq, b: f64) -> Option<(Plate, f64)> {
        let (k, ahead) = self.lifts(s.at(q), b);
        // (its own is torn open)
        if k < 0.02 || q == self.start {
            return None;
        }
        // (under who is about to fly it rattles)
        let shakes = if q == self.on {
            seg(b, self.there() - 0.1, 0.0)
        } else {
            0.0
        };
        let jolt = shakes * 7.0 * wave(4.0 * b).abs();
        let plate = (Plate::of(s, &[q]))
            .tipped(
                self.way() + dmath::PI,
                0.26 * k * ahead / 105.0 + 0.09 * shakes * wave(3.0 * b),
            )
            .up(30.0 * k + jolt);
        Some((plate, k))
    }
}

fn drill_set(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(trip) = Trip::of(s, p) else { return };
    let (me, seed) = (p.who, p.sn);
    let spin = spun(b, trip.dives - 0.6);
    // up it goes, spins itself into a drill, and down head first
    let grown = eo(seg(b, trip.dives - 0.5, trip.dives - 0.1));
    if b < trip.dives + DOWN && grown > 0.0 {
        let mid = s.mid(me);
        drill(
            fx,
            up((mid.0, mid.1), mid.2 - 26.0),
            (0.0, 0.0, -1.0),
            spin,
            grown,
            Some(0.0),
        );
    }
    let foot = up(trip.from, 6.0);
    if let Some(u) = after(b, trip.dives, 0.9) {
        let age = u * 0.9 * s.beat;
        fx.chips(foot, None, age, 0.45, 10, 260.0, CRUMB, seed.into());
        fx.embers(foot, 0.0, age, 0.4, 8, 260.0, HOT, seed.into());
        fx.embers(foot, dmath::PI, age, 0.4, 8, 260.0, HOT, u64::from(seed) + 1);
        fx.dust(trip.from, 62.0, u, seed.into());
    }
    // its square lets it through and clacks shut again
    burst(
        fx,
        s,
        trip.start,
        there(b, trip.dives - 0.08, trip.dives + DOWN + 0.35, 0.16),
    );
    // a crack runs after it over the floor
    let gone = trip.under(b).unwrap_or(trip.to);
    if b > trip.dives + DOWN && b < 0.75 && (0..=40).all(|i| s.geo.holds(along(trip.from, gone, f64::from(i) / 40.0))) {
        let wide = 15.0 * (1.0 - ei(seg(b, 0.35, 0.75)));
        let far = seg(dist(trip.from, gone), 20.0, 90.0);
        rift(
            fx,
            s,
            (trip.from, gone),
            1.0,
            wide * far,
            mix(INK, HOT, 0.1),
            seed.into(),
        );
    }
    // the squares lift one after the other, light in the cracks under them
    if let Some(now) = trip.under(b) {
        for (c, r) in s.geo.squares() {
            let q = Sq::new(c as i8, r as i8);
            if let Some((plate, k)) = trip.plate(s, q, b) {
                Hole::of(s, &[q]).glowing(HOT, k).draw(fx);
                plate.draw(fx);
            }
        }
        fx.lit(up(now, 40.0), YELLOW, 1.3, 120.0);
        if !s.geo.holds(now) {
            // (over a gap it is seen)
            let (w, hop) = (trip.way(), 14.0);
            let dir = (dmath::cos(w), dmath::sin(w), 0.0);
            let at = up(now, hop);
            fx.ball(Ball {
                scale: 0.85,
                yaw_by: spin.to_degrees(),
                ..Ball::new(me, at)
            });
            drill(fx, moved(at, (20.0 * dir.0, 20.0 * dir.1, 0.0)), dir, spin, 0.85, None);
        }
        for i in 0..3u32 {
            let t = (2.0 * b + f64::from(i) / 3.0).rem_euclid(1.0);
            let back = polar(now, trip.way() + dmath::PI, 24.0 + 40.0 * t);
            if s.geo.holds(back) {
                fx.puff(up(back, 26.0), 17.0, CRUMB, t, u64::from(seed * 5 + i));
            }
        }
    }
    // what lit up fades away behind it
    for (c, r) in s.geo.squares() {
        let q = Sq::new(c as i8, r as i8);
        let left = (1..=6).map(|i| f64::from(i) * 0.1);
        let k = left.fold(0.0, |k: f64, ago| {
            k.max(trip.lifts(s.at(q), b - ago).0 * (1.0 - ago / 0.7))
        });
        if k > 0.05 && trip.lifts(s.at(q), b).0 < 0.02 {
            fx.square(q, YELLOW, 0.3 * k);
        }
    }
    // and up under it: the square bursts open
    burst(fx, s, trip.on, there(b, -0.05, 0.75, 0.13));
    let age = b * s.beat;
    if let Some(u) = after(b, 0.0, 1.0) {
        let out = up(trip.to, 24.0);
        fx.blow(up(trip.to, 70.0), None, GOLD, 1.7, age, seed.into());
        fx.chips(out, None, age, 0.75, 16, 420.0, CRUMB, u64::from(seed) + 7);
        fx.embers(out, trip.way(), age, 0.5, 10, 380.0, HOT, u64::from(seed) + 3);
        fx.shock(trip.to, 120.0, seg(u, 0.0, 0.5), HOT);
    }
    let size = out_of_it(b);
    if size > 0.0 {
        let mid = s.mid(me);
        drill(
            fx,
            up((mid.0, mid.1), mid.2 + 26.0),
            (0.0, 0.0, 1.0),
            spin,
            size,
            Some(0.0),
        );
    }
}

/// How big its drill is as it bursts out, point first, and how high it stands over the boards itself by then.
fn out_of_it(b: f64) -> f64 {
    seg(b, -0.05, 0.02) * (1.0 - ei(seg(b, 0.32, 0.56)))
}

fn risen(b: f64) -> f64 {
    if b < 0.3 {
        lerp(-70.0, 62.0, eo(seg(b, 0.0, 0.3)))
    } else {
        62.0 * (1.0 - ei(seg(b, 0.45, 0.85)))
    }
}

/// What a broken board is like inside.
const SPLIT: V3 = [196.0, 140.0, 96.0];

/// The floor round `at` torn open: a round hole `r.1` in radius, and the boards it was, from `r.0` on, in `n` pieces that stand
/// round it, points up, `k` (0 to 1) of the way.
fn torn(fx: &mut Fx, s: &Scene, at: (f64, f64), r: (f64, f64), n: u32, k: f64, glow: f64) {
    if k < 0.02 {
        return;
    }
    let half = dmath::PI / f64::from(n);
    Hole::round(s, at, r.1 * dmath::cos(half))
        .glowing(HOT, glow)
        .deep(70.0)
        .draw(fx);
    for i in 0..n {
        let way = 2.0 * half * (f64::from(i) + 0.5);
        let foot = polar(at, way, r.1 * dmath::cos(half));
        let corners = [
            polar(at, way - half, r.1),
            polar(at, way + half, r.1),
            polar(at, way, r.0),
        ];
        Plate::cut(s, &corners)
            .thick(7.0)
            .sides(SPLIT)
            .lined(SPLIT)
            .hinged(up(foot, 0.0), way + dmath::PI, (1.7 + 0.25 * f64::from(i % 3)) * k)
            .draw(fx);
    }
}

/// The same with a whole square's worth of floor that something bursts through.
fn burst(fx: &mut Fx, s: &Scene, q: Sq, k: f64) {
    torn(fx, s, s.at(q), (3.0, 48.0), 8, eo(k), 0.35 * k);
}

/// Everybody's body meanwhile.
fn under_way(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(trip) = Trip::of(s, p) else { return Body::SAME };
    let spin = Body {
        turn: spun(b, trip.dives - 0.6).to_degrees(),
        ..Body::SAME
    };
    if who == p.who {
        return match () {
            _ if b < trip.dives => {
                let k = seg(b, trip.dives - 0.55, trip.dives);
                Body {
                    ring: 1.0 - k,
                    ..Body::up((JUMP + LONG * 0.55) * eo(k)).and(spin)
                }
            }
            _ if b < trip.dives + DOWN => {
                let k = seg(b, trip.dives, trip.dives + DOWN);
                Body {
                    ring: 0.0,
                    ..Body::up(lerp(JUMP + LONG * 0.55, -110.0, k)).and(spin)
                }
            }
            _ if b < 0.0 => Body::HIDDEN,
            _ => Body {
                ring: seg(b, 0.6, 0.85),
                bar: seg(b, 0.25, 0.45),
                turn: spin.turn * (1.0 - seg(b, 0.3, 0.85)),
                ..Body::up(risen(b))
            },
        };
    }
    if who == trip.foe && b >= 0.0 {
        // (first on the point of the drill, then on its way)
        let (now, k) = (s.mid(who), 1.0 - seg(b, 0.25, 0.5));
        let tip = risen(b) + MID + 26.0 + LONG * out_of_it(b);
        return Body {
            by: (
                k * (trip.to.0 - now.0),
                k * (trip.to.1 - now.1),
                k * (tip + MID - 8.0 - now.2).max(0.0),
            ),
            roll: 360.0 * eo(seg(b, 0.0, 0.9)),
            ..Body::SAME
        };
    }
    // whoever stands where it passes hops
    let foot = s.foot(who);
    let (c, r) = s.geo.square_at(foot);
    let q = Sq::new(c as i8, r as i8);
    trip.plate(s, q, b)
        .map_or(Body::SAME, |(plate, _)| plate.rides(s, who, foot))
}

// ---- SCREW LOOSE

/// When the screw turns, and how deep it is in the end.
const TURNS: [f64; 3] = [-2.0, -1.0, 0.0];
const NECK: f64 = 47.0;
/// How big its drill is for that.
const BIT: f64 = 0.62;

/// How far the screw has turned at beat `b`, in thirds: each on its beat.
fn thirds(b: f64) -> f64 {
    TURNS.iter().map(|&at| eo(seg(b, at, at + 0.42))).sum()
}

/// How high its thread lifts somebody at `at` who becomes a screw: less in the back rows, where the drill comes down from
/// behind the name; and how much longer than that the thread is.
fn lift(s: &Scene, at: (f64, f64)) -> f64 {
    lerp(16.0, 58.0, seg(headroom(s, up(at, 0.0)), 90.0, 250.0))
}

const ROOT: f64 = 12.0;

/// The hole that somebody is screwed into at `at`, `k` of the way there: only its thread at first, then the whole ball.
fn bored(fx: &mut Fx, s: &Scene, at: (f64, f64), k: f64) {
    let r = lerp(22.0, MID + 5.0, seg(k, 0.3, 0.6));
    torn(fx, s, at, (r - 9.0, r + 11.0), 11, 0.55 * seg(k, 0.0, 0.2), 0.0);
}

/// The head of a screw on top of the ball of `who`: steel, with a cross in it, that has turned so far; `k` (0 to 1) of it, and
/// `hot` (0 to 1) is how much the cross shines.
fn head(fx: &mut Fx, s: &Scene, who: usize, turned: f64, k: f64, hot: f64) {
    let Some((mid, r)) = s.ball(who).filter(|_| k > 0.05) else {
        return;
    };
    let (at, k) = ((mid.0, mid.1 + 2.0, mid.2 + 0.86 * r), k * r / MID);
    let mut t = Tool::sized(Place::level((at.0, at.1, at.2 - 6.0), turned), k);
    t.oval((0.0, 0.0), 26.0, 26.0, SHEEN[3]);
    fx.tool(t);
    let mut t = Tool::sized(Place::level(at, turned), k);
    t.oval((0.0, 0.0), 26.0, 26.0, SHEEN[1]);
    t.oval((0.0, 0.0), 21.0, 21.0, SHEEN[0]).flat();
    let bar = |l: f64, w: f64| [(-l, -w), (l, -w), (l, w), (-l, w)];
    let cross = mix(DEEP, HOT, hot);
    t.slab(&bar(17.5, 5.0), cross).flat();
    t.slab(&bar(5.0, 17.5), cross).flat();
    fx.tool(t);
    fx.glow(at, 40.0, HOT, 0.5 * hot);
}

fn screw_loose(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("screw") else { return };
    let (Some(&at), Some(&foe), seed) = (t.sq.get(1), t.who.first(), u64::from(p.sn)) else {
        return;
    };
    let (at, turned) = (s.at(at), 2.0 * dmath::TAU * thirds(b) / 1.5);
    let mid = s.mid(p.who);
    let size = BIT * eo(seg(b, -2.9, -2.4)) * (1.0 - ei(seg(b, 0.35, 0.6)));
    drill(fx, up((mid.0, mid.1), mid.2 - 24.0), DOWNWARD, turned * 2.0, size, None);
    if b < 0.0 {
        bored(fx, s, at, thirds(b) / 3.0);
        // a thread grows out under it and a head on top: a screw
        let mid = s.mid(foe);
        let long = (lift(s, at) + ROOT) * eo(seg(b, -2.75, -2.4));
        screw(fx, (mid.0, mid.1, mid.2 - 30.0), long, turned, Some(0.0));
        head(fx, s, foe, turned, spring(seg(b, -2.6, -2.3)), 1.0 - seg(b, -2.3, -1.8));
    }
    for (i, &one) in TURNS.iter().enumerate() {
        let Some(u) = after(b, one, 0.8) else { continue };
        let (age, last) = (u * 0.8 * s.beat, i == 2);
        // sparks round the hole, thrown out the way it turns
        for k in 0..6u64 {
            let a = k as f64 * dmath::TAU / 6.0 + 3.0 * u;
            let from = up(polar(at, a, MID + 6.0), 8.0);
            fx.embers(
                from,
                a + 1.0,
                age,
                0.45,
                if last { 7 } else { 4 },
                330.0,
                HOT,
                seed * 31 + k + 7 * i as u64,
            );
        }
        fx.shock(at, if last { 125.0 } else { 88.0 }, seg(u, 0.0, 0.6), HOT);
        if last {
            fx.blow(up((at.0, at.1 + 34.0), 14.0), None, HOT, 1.5, age, seed);
            fx.chips(up(at, 10.0), None, age, 0.7, 12, 330.0, CRUMB, seed + 5);
        } else {
            fx.star(up((at.0 + 34.0, at.1 + 26.0), 16.0), 30.0, HOT, age, seed + i as u64);
            fx.chips(up(at, 10.0), None, age, 0.5, 6, 240.0, CRUMB, seed + 9 * i as u64);
        }
    }
}

fn screwing(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("screw") else { return Body::SAME };
    let (Some(&at), Some(&foe)) = (t.sq.get(1), t.who.first()) else {
        return Body::SAME;
    };
    let at = s.at(at);
    let turn = 480.0 * thirds(b);
    // (up on its thread first)
    let lift = lift(s, at);
    let deep = (lift + NECK) * thirds(b) / 3.0 - lift * eo(seg(b, -2.75, -2.4));
    if who == foe && b < 0.0 {
        return Body {
            turn,
            ring: 1.0 - seg(b, -2.0, -1.9),
            ..Body::up(-deep)
        };
    }
    if who != p.who {
        return Body::SAME;
    }
    // over its head, down on it, and with it into the floor
    let foot = s.foot(who);
    let (go, home) = (seg(b, -3.0, -2.45), seg(b, 0.3, 0.85));
    let k = eo(go) * (1.0 - ei(home));
    let stands = 2.0 * MID + LONG * BIT - 22.0;
    let drop = 34.0 * (1.0 - ei(seg(b, -2.3, -2.0)));
    Body {
        by: (
            k * (at.0 - foot.0),
            k * (at.1 - foot.1),
            k * (stands - deep) + go * (1.0 - home) * drop * eo(go),
        ),
        turn: turn * (1.0 - home),
        ring: 1.0 - k,
        ..Body::SAME
    }
}

/// How deep somebody still is, and how far it has turned back: three spins, and out like a cork.
fn unscrewed(it: &Stay, b: f64) -> (f64, f64) {
    let Some(t) = it.last("unscrews", b) else {
        return (1.0, 0.0);
    };
    let step = ((it.goes - t.b) / 3.0).max(0.1);
    let n: f64 = (0..3)
        .map(|i| eo(seg(b, t.b + step * f64::from(i), t.b + step * (f64::from(i) + 0.75))))
        .sum();
    (1.0 - 0.8 * n / 3.0, n)
}

fn screwed(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (Some(&foe), Some(&at)) = (it.came.who.first(), it.came.sq.first()) else {
        return;
    };
    let (at, (_, back)) = (s.at(at), unscrewed(it, b));
    let turned = 4.0 * dmath::TAU - 2.0 * dmath::TAU * back / 1.5;
    if b < it.goes {
        bored(fx, s, at, 1.0);
        fx.dome(Dome {
            foot: at,
            r: MID,
            col: s.color(foe),
            a: 0.9 * (1.0 - seg(back, 0.0, 0.5)),
            sheen: 2.0,
            crack: (0.0, 0.0),
        });
        head(fx, s, foe, turned, 1.0, 0.0);
        if back > 0.0 && back < 3.0 {
            let way = turned + 0.6;
            fx.puff(
                up(polar(at, way, MID + 10.0), 10.0),
                20.0,
                CRUMB,
                (3.0 * back).rem_euclid(1.0),
                u64::from(it.id),
            );
        }
        return;
    }
    let u = it.out(b, 0.7);
    bored(fx, s, at, 1.0 - seg(u, 0.55, 1.0));
    // (its thread is seen once more as it flies out)
    let (mid, left) = (s.mid(foe), 1.0 - ei(seg(u, 0.45, 0.8)));
    if left > 0.0 {
        screw(fx, (mid.0, mid.1, mid.2 - 30.0), 70.0 * left, dmath::TAU * u, Some(0.0));
        head(fx, s, foe, turned, left, 0.0);
    }
    if let Some(u) = after(b, it.goes, 0.7) {
        let age = u * 0.7 * s.beat;
        fx.star(up((at.0, at.1 + 20.0), 26.0), 44.0, WHITE, age, it.id.into());
        fx.ring3(up(at, 10.0 + 70.0 * eo(u)), 34.0 + 34.0 * eo(u), 9.0, HOT, 1.0 - u);
        fx.dust(at, 64.0, u, it.id.into());
        fx.chips(up(at, 12.0), None, age, 0.5, 7, 300.0, CRUMB, it.id.into());
    }
}

fn stuck(it: &Stay, b: f64) -> Body {
    let (deep, back) = unscrewed(it, b);
    if b < it.goes {
        // (it strains at it on every beat)
        let strain = if back > 0.0 { 0.0 } else { 3.0 * wave(b + 0.25).max(0.0) };
        return Body {
            turn: 1440.0 - 480.0 * back,
            ring: 0.0,
            ..Body::up(strain - NECK * deep)
        };
    }
    let u = it.out(b, 0.65);
    Body {
        turn: 360.0 * eo(u),
        ring: seg(u, 0.4, 1.0),
        ..Body::up(lerp(-NECK * deep, 0.0, seg(u, 0.0, 0.12)) + 88.0 * bump(seg(u, 0.05, 1.0)))
    }
}

// ---- SINKHOLE

const VIOLET: V3 = [120.0, 40.0, 226.0];
const EMBER: V3 = [236.0, 34.0, 26.0];
/// What the two rings of the bowl are dyed with: the deeper, the darker, and red at the bottom.
const UPPER: V3 = [84.0, 58.0, 150.0];
const LOWER: V3 = [112.0, 28.0, 60.0];
/// How deep the Sousaphone lies in it.
const SUNK: f64 = 104.0;

/// From when until when it sinks in: as soon as it has walked there.
fn sinks_in(p: &Played) -> (f64, f64) {
    let from = p.steps.last().map_or(-2.7, |s| s.0.1 + 0.1);
    (from, (from + 1.5).min(-0.45))
}

/// The floor tipped inwards round `at`, `k` of the way, and the glowing hole with the steel point in it.
fn draw_funnel(fx: &mut Fx, s: &Scene, at: Sq, k: f64, b: f64) {
    let foot = s.at(at);
    Hole::of(s, &[at])
        .deep(90.0)
        .glowing(EMBER, 0.75 * k)
        .rim(EMBER)
        .draw(fx);
    for (q, plate) in funnel(s, at, k, LOWER, UPPER) {
        if k > 0.15 {
            Hole::of(s, &[q]).rim([60.0, 30.0, 70.0]).draw(fx);
        }
        plate.draw(fx);
    }
    fx.lit(up(foot, 50.0), EMBER, 1.1 * k * (0.8 + 0.2 * wave(b)), 150.0);
}

/// How deep the flange of the drill lies when only its point is left to be seen.
const SINKS: f64 = -58.0;

/// The point of the drill that waits at the bottom, `k` of it.
fn point(fx: &mut Fx, at: (f64, f64), k: f64, b: f64) {
    let spin = 1.6 * dmath::TAU * b;
    drill(fx, up(at, lerp(-160.0, SINKS, k)), UPWARD, spin, 1.25, Some(2.0));
}

/// The body of somebody who slides over the slope from floor point `foot` where it is by the rules, `by` away from there: it
/// lies on the plate there, and on its back while it skids.
fn rides(s: &Scene, at: Sq, k: f64, who: usize, by: (f64, f64), back: f64) -> Body {
    let foot = s.foot(who);
    let on = (foot.0 + by.0, foot.1 + by.1);
    let (c, r) = s.geo.square_at(on);
    let q = Sq::new(c as i8, r as i8);
    let away = if foot.0 < s.at(at).0 { 1.0 } else { -1.0 };
    let lies = Body {
        roll: 105.0 * back * away,
        ring: 0.0,
        ..Body::up(0.0)
    };
    let moved = Body {
        by: (by.0, by.1, 0.0),
        ..Body::SAME
    };
    let plate = funnel(s, at, k, LOWER, UPPER).into_iter().find(|p| p.0 == q);
    match plate {
        Some((_, plate)) => {
            // (where the plate has it, wherever the rules have it)
            let (x, y, h) = plate.at((on.0, on.1, MID));
            let (mx, my, _) = s.mid(who);
            let lean = plate.rides(s, who, on);
            Body {
                by: (x - mx, y - my, (h - MID).max(0.0)),
                roll: lean.roll * (1.0 - back) + lies.roll,
                ring: 0.0,
                ..Body::SAME
            }
        }
        None if q == at => Body {
            ring: 0.0,
            ..moved.and(lies)
        },
        None => moved,
    }
}

fn sinkhole(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(at) = p.told("funnel").and_then(|t| t.sq.first().copied()) else {
        return;
    };
    let (foot, seed) = (s.at(at), u64::from(p.sn));
    let (from, to) = sinks_in(p);
    if b < 0.0 {
        let k = tips(b);
        if b > from {
            if k > 0.0 {
                draw_funnel(fx, s, at, k, b);
            } else {
                Hole::round(s, foot, (MID + 6.0) * eo(seg(b, from, from + 0.4))).draw(fx);
            }
        }
        // the drill grows out of its bell, whirls and takes it down
        let mid = s.mid(p.who);
        let spin = 1.6 * dmath::TAU * b;
        let base = (mid.2 + 24.0).max(SINKS);
        drill(
            fx,
            up((mid.0, mid.1), base),
            UPWARD,
            spin,
            1.25 * eo(seg(b, from - 0.6, from - 0.1)),
            Some(2.0),
        );
        for i in 0..4u64 {
            let a = i as f64 * dmath::TAU / 4.0 + 5.0 * b;
            let u = (2.0 * b + 0.25 * i as f64).rem_euclid(1.0);
            if (from..to).contains(&b) {
                fx.puff(up(polar(foot, a, 40.0 + 40.0 * u), 8.0), 22.0, CRUMB, u, seed + i);
            }
        }
        for one in [from + 0.1, 0.5 * (from + to), to] {
            if let Some(u) = after(b, one, 0.5) {
                fx.shock(foot, 110.0, u, VIOLET);
                fx.chips(up(foot, 10.0), None, u * 0.5 * s.beat, 0.4, 7, 260.0, CRUMB, seed);
            }
        }
    }
    if let Some(u) = after(b, 0.0, 1.0) {
        // the whole bowl clanks into place
        let age = u * s.beat;
        fx.shock(foot, 250.0, seg(u, 0.0, 0.7), VIOLET);
        fx.flash(up(foot, 40.0), EMBER, 1.6, 200.0, age);
        fx.chips(up(foot, 16.0), None, age, 0.6, 10, 330.0, CRUMB, seed + 3);
    }
}

/// How far the floor has tipped before the big beat, and a bit too far on it.
fn tips(b: f64) -> f64 {
    ei(seg(b, -0.6, -0.12)) + 0.14 * hop(b, -0.12, 0.25)
}

fn sinking(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("funnel") else { return Body::SAME };
    let Some(&at) = t.sq.first() else { return Body::SAME };
    if b >= 0.0 {
        return Body::SAME;
    }
    if who == p.who {
        let (from, to) = sinks_in(p);
        let half = 0.5 * (from + to);
        let k = (eo(seg(b, from, half)) + eo(seg(b, half, to))) / 2.0;
        return Body {
            turn: -900.0 * (b - from + 0.6).max(0.0),
            ring: 1.0 - seg(b, from, from + 0.2),
            bar: 1.0 - seg(b, from + 0.2, half),
            ..Body::up(16.0 * hop(b, from - 0.6, from) - SUNK * k)
        };
    }
    let foot = s.foot(who);
    let mid = s.at(at);
    if !t.who.contains(&who) || tips(b) <= 0.0 {
        return rides(s, at, tips(b), who, (0.0, 0.0), 0.0);
    }
    // those next to it are at the drill on the big beat
    let near = dist(foot, mid) < 1.5 * Geo::SQ;
    let k = if near { ei(seg(b, -0.45, 0.0)) } else { 0.0 };
    rides(
        s,
        at,
        tips(b),
        who,
        (0.72 * k * (mid.0 - foot.0), 0.72 * k * (mid.1 - foot.1)),
        if near { seg(b, -0.45, -0.2) } else { 0.0 },
    )
}

/// How far the bowl is still tipped: flat again half a beat after it goes.
fn bowl(it: &Stay, b: f64) -> f64 {
    (1.0 + 0.14 * hop(b, -0.12, 0.25)) * (1.0 - ei(it.out(b, 0.45)))
}

fn slope(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&at) = it.came.sq.first() else { return };
    let (k, foot) = (bowl(it, b), s.at(at));
    if k > 0.01 {
        draw_funnel(fx, s, at, k, b);
        point(fx, foot, 1.0 - it.out(b, 0.4), b);
        if b < it.goes && s.there(it.by) {
            // its bar hangs over the point
            let h = 118.0;
            fx.bar(Bar::of(
                s,
                it.by,
                (foot.0 - 30.0, foot.1, h),
                (foot.0 + 30.0, foot.1, h),
            ));
        }
        // crumbs run down to it
        for i in 0..5u32 {
            let u = (0.5 * b + f64::from(i) / 5.0).rem_euclid(1.0);
            let a = 2.4 * f64::from(i) + 0.7 * u;
            let far = lerp(230.0, 40.0, u);
            fx.puff(
                up(polar(foot, a, far), 12.0 + 0.3 * far),
                14.0,
                VIOLET,
                u,
                u64::from(it.id * 9 + i),
            );
        }
    }
    for t in it.all("skids").filter(|t| t.n > 0.5) {
        let Some(u) = after(b, t.b, 1.0) else { continue };
        let (age, seed) = (u * s.beat, u64::from(it.id) * 13 + (4.0 * t.b).round() as u64);
        let hit = up((foot.0, foot.1 + 10.0), 74.0);
        fx.blow(hit, None, HOT, 1.6, age, seed);
        for i in 0..3u64 {
            let a = (i as f64 + dice(it.id, i)) * dmath::TAU / 3.0;
            fx.embers(hit, a, age, 0.6, 7, 460.0, HOT, seed + i);
        }
    }
}

fn on_the_slope(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&at) = it.came.sq.first() else {
        return Body::SAME;
    };
    if who == it.by {
        let up_again = eo(it.out(b, 0.45));
        return Body {
            ring: up_again,
            bar: up_again,
            turn: 720.0 * (1.0 - up_again),
            ..Body::up(-SUNK * (1.0 - up_again))
        };
    }
    let (k, foot, mid) = (bowl(it, b), s.foot(who), s.at(at));
    // down to the drill, and from there up to the rim
    let its = || it.all("skids").filter(|t| t.who.contains(&who));
    if let Some(t) = its().find(|t| t.n > 0.5 && b >= t.b - 0.42 && b < t.b + 0.8) {
        let to = (0.72 * (mid.0 - foot.0), 0.72 * (mid.1 - foot.1));
        if b < t.b {
            let u = seg(b, t.b - 0.42, t.b);
            return rides(s, at, k, who, (ei(u) * to.0, ei(u) * to.1), seg(u, 0.0, 0.5));
        }
        // (its flight starts where it was hit)
        let left = 1.0 - eo(seg(b, t.b, t.b + 0.35));
        let land = rides(s, at, k, who, (0.0, 0.0), 0.0);
        let k = seg(b, t.b + 0.35, t.b + 0.75);
        return Body {
            by: (left * to.0, left * to.1, left * 40.0),
            roll: 360.0 * eo(seg(b, t.b, t.b + 0.7)) + 105.0 * left,
            ring: 0.0,
            ..Body::SAME
        }
        .part(1.0 - k)
        .and(land.part(k));
    }
    let skids = its().find(|t| t.n < 0.5 && b >= t.b && b < t.b + 0.7);
    let back = skids.map_or(0.0, |t| there(b, t.b, t.b + 0.65, 0.15));
    let far = dist(foot, mid) < 3.0 * Geo::SQ && s.geo.holds(foot);
    if !far {
        return Body::SAME;
    }
    // (who flies over it doesn't touch it)
    let high = (s.mid(who).2 - MID).max(0.0);
    let ride = rides(s, at, k, who, (0.0, 0.0), back);
    ride.part(1.0 - seg(high, 4.0, 40.0))
}

// ---- CUT TIME

/// How deep the stage falls, and when.
const FLOOR: f64 = 74.0;
const CRACK: f64 = -1.0;
const FALLS: f64 = -0.5;

/// How far down the stage is: it drops, lies there, and is winched up again in three pulls.
fn down(b: f64) -> f64 {
    const PULLS: [f64; 3] = [0.6, 0.85, 1.1];
    let up: f64 = PULLS.iter().map(|&at| eo(seg(b, at, at + 0.2))).sum();
    ei(seg(b, FALLS, FALLS + 0.22)) * (1.0 - up / 3.0)
}

/// The line round its square, from its back left corner on.
fn round_it(s: &Scene, at: Sq) -> Vec<(f64, f64)> {
    outline(s, &[at])
}

/// How far its drill has come round it.
fn drilled(b: f64) -> f64 {
    let u = seg(b, -3.1, CRACK - 0.12) * 4.0;
    (u.floor() + eo(u - u.floor()).min(1.0)) / 4.0
}

fn cut_time(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(at) = p.told("cut").and_then(|t| t.sq.first().copied()) else {
        return;
    };
    let (line, seed) = (round_it(s, at), u64::from(p.sn));
    let (deep, u) = (down(b), drilled(b));
    // the holes, still glowing where it has just been
    if b < 1.4 {
        const HOLES: usize = 24;
        for i in 0..HOLES {
            let v = (i as f64 + 0.5) / HOLES as f64;
            if v > u {
                break;
            }
            let (q, _) = along_path(&line, v);
            let hot = 1.0 - seg(u - v, 0.0, 0.3);
            let mut pen = fx.floor();
            pen.disc(q, 9.0, mix([70.0, 60.0, 84.0], HOT, hot), 1.0);
            pen.disc(q, 6.4, [8.0, 5.0, 12.0], 1.0);
        }
    }
    let (now, way) = along_path(&line, u);
    if b > -3.2 && b < CRACK {
        // its drill on the way round, sawdust flying
        let mid = s.mid(p.who);
        let size = 0.6 * eo(seg(b, -3.4, -3.1)) * (1.0 - seg(b, CRACK - 0.12, CRACK));
        drill(
            fx,
            up((mid.0, mid.1), mid.2 - 24.0),
            DOWNWARD,
            1.6 * dmath::TAU * b,
            size,
            Some(0.0),
        );
        fx.lit(up(now, 30.0), HOT, 0.9, 90.0);
        for i in 0..5u64 {
            let t = (3.0 * b + 0.2 * i as f64).rem_euclid(1.0);
            let from = along_path(&line, (u - 0.05 * t).max(0.0)).0;
            fx.puff(
                up(
                    polar(from, way + dmath::PI + 0.4 * (i as f64 - 2.0), 10.0 + 34.0 * t),
                    8.0 + 18.0 * t,
                ),
                15.0,
                DUSTY,
                t,
                seed + i,
            );
            fx.chips(
                up(now, 8.0),
                Some(way + dmath::PI),
                t * 0.3,
                0.3,
                2,
                240.0,
                DUSTY,
                seed * 3 + i,
            );
        }
    }
    if let Some(u) = after(b, CRACK, 0.5) {
        // crack
        trace(fx, &line, 1.0, 7.0 * (1.0 - u) + 2.0, WHITE, 0.0);
        fx.chips(up(now, 12.0), None, u * 0.5 * s.beat, 0.3, 9, 260.0, DUSTY, seed);
        fx.star(
            up((s.at(at).0 + 50.0, s.at(at).1 + 50.0), 14.0),
            34.0,
            WHITE,
            u * 0.5 * s.beat,
            seed,
        );
    }
    if deep > 0.0 {
        fx.stage(Moved::up(-FLOOR * deep));
        fx.piece(at, at, Moved::STILL);
    }
    if let Some(u) = after(b, 0.0, 1.0) {
        let age = u * s.beat;
        for (i, &foe) in p.blows.iter().map(|h| &h.who).enumerate() {
            let foot = s.foot(foe);
            fx.blow(up((foot.0, foot.1 + 26.0), 16.0), None, GOLD, 1.6, age, seed + i as u64);
            fx.dust(foot, 96.0, u, seed + 20 + i as u64);
            fx.shock(foot, 130.0, seg(u, 0.0, 0.5), SMOKE);
        }
        // dust all along its edges
        let (x0, x1, front) = (s.geo.x0, s.geo.x1(), s.geo.front());
        for i in 0..12u64 {
            let v = (i as f64 + 0.5) / 12.0;
            let q = (lerp(x0, x1, v), front - 8.0);
            fx.puff(
                up(q, 10.0 + 40.0 * u),
                46.0 + 14.0 * dice(p.sn, i),
                SMOKE,
                u,
                seed + 40 + i,
            );
        }
    }
    chains(fx, s, b);
}

const DUSTY: V3 = [214.0, 176.0, 120.0];

/// Four chains come down, hook the stage by its corners and pull it up again.
fn chains(fx: &mut Fx, s: &Scene, b: f64) {
    let k = eo(seg(b, 0.2, 0.55)) * (1.0 - ei(seg(b, 1.35, 1.75)));
    if k <= 0.01 {
        return;
    }
    let low = -FLOOR * down(b) + 6.0;
    let (x0, x1, y0, y1) = (s.geo.x0 + 14.0, s.geo.x1() - 14.0, 18.0, s.geo.depth() - 16.0);
    fx.apart_from_stage(|fx| {
        for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] {
            let foot = lerp(620.0, low, k);
            // a hook, and links over it
            let mut hook = Tool::new(Place::facing(up((x, y), foot + 16.0), 0.0));
            hook.taper(
                &[(0.0, 16.0), (0.0, 4.0), (9.0, -6.0), (2.0, -15.0), (-9.0, -9.0)],
                5.0,
                2.6,
                [226.0, 170.0, 60.0],
            )
            .metal();
            fx.tool(hook);
            for i in 0..20 {
                let h = foot + 42.0 + 24.0 * f64::from(i);
                if h > 640.0 {
                    break;
                }
                let mut link = Tool::new(Place::facing(up((x, y), h), 0.0));
                let wide = if i % 2 == 0 { 8.0 } else { 2.6 };
                link.oval((0.0, 0.0), wide + 3.5, 17.0, INK).flat();
                link.oval((0.0, 0.0), wide, 13.5, STEEL);
                if i % 2 == 0 {
                    link.oval((0.0, 0.0), 3.6, 8.0, INK).flat();
                }
                fx.tool(link);
            }
        }
    });
}

fn falling(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(at) = p.told("cut").and_then(|t| t.sq.first().copied()) else {
        return Body::SAME;
    };
    if who == p.who {
        if b < CRACK + 0.4 {
            // over its drill, all the way round its own square
            let (q, foot) = (along_path(&round_it(s, at), drilled(b)).0, s.foot(who));
            let k = eo(seg(b, -3.5, -3.1)) * (1.0 - eo(seg(b, CRACK, CRACK + 0.3)));
            return Body {
                turn: 900.0 * (b + 3.4).max(0.0) * k,
                ring: 1.0 - k,
                ..Body {
                    by: (
                        k * (q.0 - foot.0),
                        k * (q.1 - foot.1),
                        k * 52.0 + 20.0 * hop(b, CRACK, CRACK + 0.35),
                    ),
                    ..Body::SAME
                }
            };
        }
        return Body::SAME;
    }
    // everybody else hangs in the air for a moment, and comes down after the stage
    let hangs = down(b.min(0.0)) * (1.0 - ei(seg(b, -0.2, 0.0)));
    if b < 0.0 {
        return Body {
            roll: 9.0 * wave(2.0 * b) * hangs,
            ..Body::up(FLOOR * hangs)
        };
    }
    let flat = hop(b, -0.05, 0.45);
    Body {
        squash: (1.0 + 0.3 * flat, 1.0 - 0.42 * flat),
        ..Body::SAME
    }
}
