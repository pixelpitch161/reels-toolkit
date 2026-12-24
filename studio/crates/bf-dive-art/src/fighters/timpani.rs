//! Timpani, the flying saucer: A copper saucer that picks up whatever it likes, you or a piece of the stage, and puts it down again all wrong.

mod cow;
mod crop;
mod saucer;
mod ship;

use super::prelude::*;
use cow::{LEGS, Pose, bursts, cow, shows};
use crop::Crop;
use saucer::{COPPER_LIT, Look, MINT, light, saucer};
use ship::Cut;

pub static ART: Art = Art {
    play,
    stay: the_cow,
    body,
    held: in_the_cow,
};

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => abduction(fx, s, p, b),
        Slot::Lv2 => holy_cow(fx, s, p, b),
        Slot::Lv3 => crop_circle(fx, s, p, b),
        Slot::Low => mothership(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => abducted(s, p, b, who),
        Slot::Lv2 => sucked_in(s, p, b, who),
        Slot::Lv3 => drawn_with(s, p, b, who),
        Slot::Low => rides(s, p, b, who),
    }
}

/// Whatever fighter `who` is just now, its ball with its middle at `to` instead.
fn put(s: &Scene, who: usize, to: P3) -> Body {
    let (x, y, h) = s.mid(who);
    Body {
        by: (to.0 - x, to.1 - y, to.2 - h),
        ..Body::SAME
    }
}

/// `u` (0 to 1) begun and ended softly.
fn soft(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Pressed flat `b` beats ago: `k` of the way (0 to 1), for as long as it `lies`, and then it springs up again.
fn flattened(b: f64, k: f64, lies: f64) -> Body {
    let k = k * (1.0 - spring(seg(b, lies, lies + 0.8)));
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.7 * k),
        ..Body::SAME
    }
}

/// Something heavy has come down at floor point `at`, `b` beats ago: dust and crumbs, and a dent in the boards.
fn thud(fx: &mut Fx, s: &Scene, at: (f64, f64), size: f64, b: f64, seed: u32) {
    let age = b * s.beat;
    if b < 0.0 || !fx.over_boards(at) {
        return;
    }
    let k = 1.0 - seg(b, 1.1, 2.2);
    if k > 0.0 {
        let mut pen = fx.floor();
        pen.disc(at, 56.0 * size, [22.0, 14.0, 34.0], 0.5 * k);
        pen.disc((at.0, at.1 + 5.0 * size), 42.0 * size, [12.0, 6.0, 22.0], 0.5 * k);
        pen.arc(
            at,
            54.0 * size,
            6.0,
            0.2,
            dmath::PI - 0.2,
            [232.0, 220.0, 246.0],
            0.7 * k,
        );
        for i in 0..7_u32 {
            let a = (f64::from(i) + 0.6 * dice(seed, i.into())) * dmath::TAU / 7.0;
            let bend = a + 0.5 * (dice(seed, u64::from(i) + 20) - 0.5);
            let (p, q) = (polar(at, a, 46.0 * size), polar(at, bend, 74.0 * size));
            pen.line(p, q, 6.0, [12.0, 6.0, 22.0], 0.8 * k);
            pen.line(q, polar(q, a, 22.0 * size), 4.0, [12.0, 6.0, 22.0], 0.8 * k);
        }
    }
    fx.dust(at, 104.0 * size, seg(age, 0.0, 0.7), seed.into());
    fx.shock(at, 120.0 * size, seg(age, 0.0, 0.4), [250.0, 236.0, 214.0]);
    fx.chips(up(at, 10.0), None, age, 0.6, 9, 300.0 * size, CRUMB, seed.into());
}

// ---- Abduction

/// Its way in Abduction: over the one it picks up, on to where it lets go, and down on its own square.
struct Flight {
    /// Whom it takes along, and on whose head that comes down.
    foe: usize,
    below: Option<usize>,
    /// Where it picks it up, where it drops it, and where that one ends.
    from: (f64, f64),
    down: (f64, f64),
    ends: (f64, f64),
}

/// When its light goes on, when the enemy hangs below it, when they are there, and when the light goes out again.
const LIGHT: f64 = -3.35;
const HANGS: f64 = -2.35;
const THERE: f64 = -0.55;
const OUT: f64 = -0.32;

/// How far under its own middle whoever hangs in its light is.
const BELOW: f64 = 200.0;

impl Flight {
    fn of(s: &Scene, p: &Played) -> Option<Flight> {
        let t = p.told("drops")?;
        let at = |i: usize| t.sq.get(i).map(|&q| s.at(q));
        Some(Flight {
            foe: *t.who.first()?,
            below: t.who.get(1).copied(),
            from: at(0)?,
            down: at(1)?,
            ends: at(2)?,
        })
    }

    /// How high its middle is over floor point `at` at beat `b`: so high that whoever it carries is off the floor, and at last
    /// over somebody's head. (Over the back rows there is not so much room.)
    fn high(&self, s: &Scene, at: (f64, f64), b: f64) -> f64 {
        let head = if self.below.is_some() {
            48.0 * seg(b, HANGS, THERE - 0.3)
        } else {
            0.0
        };
        (MID + 50.0 + BELOW + head).min(headroom(s, up(at, 0.0)) + 60.0)
    }

    /// The floor point it is over, with whom it carries.
    fn over(&self, b: f64) -> (f64, f64) {
        along(self.from, self.down, soft(seg(b, HANGS, THERE)))
    }

    /// The middle of its own ball at beat `b`.
    fn at(&self, s: &Scene, p: &Played, b: f64) -> P3 {
        let (home, base) = (s.at(p.from), up(s.at(p.at), MID));
        let over = self.over(b);
        let mut at = up(over, self.high(s, over, b) + 5.0 * wave(0.5 * b));
        // (rid of its load it leaps up)
        at.2 += 26.0 * hop(b, OUT, 0.5);
        let up_there = between(up(home, MID), at, soft(seg(b, -4.0, LIGHT)));
        between(up_there, base, soft(seg(b, 0.2, 1.2)))
    }

    /// Which way it leans: into its flight, and back as it stops.
    fn lean(&self, b: f64) -> f64 {
        let go = (self.down.0 - self.from.0).clamp(-300.0, 300.0) / 300.0;
        let u = seg(b, HANGS, THERE);
        0.32 * go * dmath::sin(dmath::TAU * u) + 0.03 * wave(0.5 * b)
    }

    /// The middle of the ball of the one it carries.
    fn hangs(&self, s: &Scene, b: f64) -> P3 {
        let over = self.over(b);
        let high = (self.high(s, over, b) - BELOW).max(MID + 6.0);
        // it lags behind, swings on a bit, and falls
        let swing = 34.0 * self.lean(b) / 0.32;
        let hangs = up((over.0 - swing, over.1), high + 5.0 * wave(0.5 * b + 0.2));
        let at = between(up(self.from, MID), hangs, soft(seg(b, LIGHT + 0.15, HANGS + 0.15)));
        let head = if self.below.is_some() { 62.0 } else { 0.0 };
        between(at, up(self.down, MID + head), ei(seg(b, OUT, 0.0)))
    }
}

/// It flies, it hangs, it falls, and whoever is below is flat.
fn abducted(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(f) = Flight::of(s, p) else {
        return Body::SAME;
    };
    if who == p.who && b < 1.4 {
        return put(s, who, f.at(s, p, b));
    }
    if who == f.foe && b < 0.0 {
        let hangs = seg(b, LIGHT, HANGS);
        let roll = 26.0 * wave(0.25 * (b - LIGHT)) * hangs * (1.0 - seg(b, OUT, 0.0));
        return Body {
            roll,
            turn: 200.0 * (b - LIGHT).max(0.0),
            ring: 1.0 - seg(b, LIGHT, LIGHT + 0.3),
            bar: 1.0 - seg(b, LIGHT, LIGHT + 0.3),
            ..put(s, who, f.hangs(s, b))
        };
    }
    if who == f.foe && b < 1.0 {
        // off the other one's head it rolls
        if f.below.is_none() {
            return flattened(b, 0.8, 0.25);
        }
        let u = seg(b, 0.06, 0.62);
        let (x, y) = along(f.down, f.ends, u);
        let h = lerp(MID + 40.0, MID, u) + 74.0 * 4.0 * u * (1.0 - u);
        let way = if f.ends.0 < f.down.0 { -1.0 } else { 1.0 };
        return Body {
            roll: 360.0 * way * u,
            ring: seg(u, 0.7, 1.0),
            ..put(s, who, (x, y, h))
        }
        .and(flattened(b - 0.62, if b < 0.62 { 0.0 } else { 0.4 }, 0.0));
    }
    if f.below == Some(who) && b < 1.4 {
        let bar = 1.0 - there(b, THERE - 0.6, 0.6, 0.2);
        return if b < 0.0 {
            Body { bar, ..Body::SAME }
        } else {
            Body {
                bar,
                ..flattened(b, 1.0, 0.4)
            }
        };
    }
    Body::SAME
}

fn abduction(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(f) = Flight::of(s, p) else { return };
    let (at, lean) = (s.mid(p.who), f.lean(b));
    let out = spring(seg(b, -4.0, -3.5)) * (1.0 - eo(seg(b, 1.1, 1.5)));
    // (the light flickers as it goes on)
    let flicker = if b < LIGHT + 0.25 && dmath::sin(40.0 * b) > 0.2 {
        0.35
    } else {
        1.0
    };
    let on = seg(b, LIGHT, LIGHT + 0.12) * (1.0 - seg(b, OUT, OUT + 0.08)) * flicker;
    let look = Look {
        out,
        lean,
        open: on,
        ..Look::default()
    };
    saucer(fx, at, look, b);
    if b < 0.2 {
        light(fx, at, lean, f.over(b), 76.0, f.hangs(s, b).2, on, b);
    }
    // the wind of its flight
    let u = seg(b, HANGS, THERE);
    if u > 0.1 && u < 0.9 && dist(f.from, f.down) > 60.0 {
        fx.streaks(
            at,
            angle(f.from, f.down),
            90.0 * bump(u),
            60.0,
            COPPER_LIT,
            0.5 * bump(u),
        );
    }
    if b >= 0.0 {
        let seed = p.sn * 31;
        let from = if f.below.is_some() { MID + 26.0 } else { 14.0 };
        fx.blow(
            up(f.down, from),
            None,
            [255.0, 232.0, 170.0],
            1.5,
            b * s.beat,
            seed.into(),
        );
        thud(fx, s, f.down, 1.0, b, seed);
        if f.below.is_some() {
            thud(fx, s, f.ends, 0.5, b - 0.62, seed + 5);
        }
        if let Some(v) = f.below.filter(|_| (0.3..2.2).contains(&b)) {
            dizzy(fx, s.top(v), 0.8 * b, there(b, 0.3, 2.2, 0.3), GOLD);
        }
    }
}

// ---- HOLY COW

/// When it is over the enemy, when that is in, when its belly bulges, and when the cow falls out.
const OVER: f64 = -2.3;
const IN: f64 = -1.1;
const BULGES: [f64; 2] = [-0.92, -0.6];
const FALLS: f64 = -0.3;

/// Whom it sucks in, and the middle of its own ball at beat `b`.
fn sucks(s: &Scene, p: &Played, b: f64) -> Option<(usize, P3)> {
    let t = p.told("cow")?;
    let (home, over) = (s.at(p.at), s.at(*t.sq.first()?));
    let high = (MID + 260.0).min(headroom(s, up(over, 0.0)) + 6.0);
    let there = up(
        over,
        high + 5.0 * wave(0.5 * b) - 9.0 * hop(b, FALLS - 0.1, FALLS + 0.3),
    );
    let at = between(up(home, MID), there, soft(seg(b, -4.0, OVER)));
    let (x, y, h) = between(at, up(home, MID), soft(seg(b, 0.35, 1.45)));
    // (it doesn't creep over the boards on its way)
    Some((
        *t.who.first()?,
        (
            x,
            y,
            h + 60.0 * (hop(b, -4.0, OVER) + hop(b, 0.35, 1.45)) * seg(dist(home, over), 0.0, 300.0),
        ),
    ))
}

fn sucked_in(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((foe, at)) = sucks(s, p, b) else {
        return Body::SAME;
    };
    if who == p.who && b < 1.6 {
        return put(s, who, at);
    }
    if who != foe || b >= 0.0 {
        return Body::SAME;
    }
    let (x, y, h) = s.mid(who);
    let hatch = saucer::hatch(at, 0.0);
    if b < FALLS {
        // up it goes, round and round, and thinner as it gets through
        let u = seg(b, OVER + 0.2, IN);
        let to = between((x, y, h), (hatch.0, hatch.1, hatch.2), u * u * (1.6 - 0.6 * u));
        return Body {
            roll: 560.0 * u * u,
            squash: (1.0 - 0.45 * seg(u, 0.6, 1.0), 1.0 + 0.3 * hop(u, 0.5, 1.2)),
            scale: 1.0 - 0.45 * ei(seg(u, 0.5, 1.0)),
            ring: 1.0 - seg(u, 0.0, 0.2),
            bar: 1.0 - seg(u, 0.0, 0.2),
            hidden: b > IN,
            ..put(s, who, to)
        };
    }
    let u = seg(b, FALLS, 0.0);
    let to = between(hatch, up((x, y), MID + LEGS), u * u);
    Body {
        scale: lerp(0.5, 1.0, eo(seg(u, 0.0, 0.5))),
        ring: 0.0,
        bar: 0.0,
        ..put(s, who, to)
    }
}

fn holy_cow(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((foe, _)) = sucks(s, p, b) else { return };
    let at = s.mid(p.who);
    // somebody kicks in its belly, once, twice
    let kick = |i: usize| hop(b, BULGES[i] - 0.12, BULGES[i] + 0.18);
    let kicks = kick(0) + kick(1);
    let shakes = if b > IN && b < FALLS {
        0.05 * dmath::sin(46.0 * b)
    } else {
        0.0
    };
    let home = angle(s.at(p.at), s.foot(foe));
    let lean = shakes + 0.24 * dmath::cos(home) * (hop(b, -3.7, OVER) - hop(b, 0.4, 1.4));
    let on = there(b, OVER, IN + 0.1, 0.15) + there(b, FALLS - 0.05, 0.12, 0.05);
    let look = Look {
        out: (spring(seg(b, -4.0, -3.5)) + 0.06 * kicks) * (1.0 - eo(seg(b, 1.3, 1.7))),
        lean,
        open: on,
        kick: (kicks, if kick(0) > 0.0 { -1.0 } else { 1.0 }),
        ..Look::default()
    };
    saucer(fx, at, look, b + 2.0 * seg(b, IN, FALLS));
    let foot = s.foot(foe);
    if b < 0.2 && b > OVER - 0.1 {
        light(fx, at, lean, foot, 72.0, s.mid(foe).2, on, 1.8 * b);
    }
    for (i, t) in BULGES.into_iter().enumerate() {
        if let Some(u) = after(b, t, 0.4) {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let on = Place::facing(at, lean).point((70.0 * side, -90.0));
            fx.star(on, 40.0, COPPER_LIT, (b - t) * s.beat, u64::from(p.sn) + i as u64);
            fx.arc3(
                at,
                92.0 + 40.0 * eo(u),
                0.2,
                dmath::PI - 0.2,
                12.0 * (1.0 - u),
                MINT,
                0.8 * (1.0 - u),
            );
        }
    }
    let me = up(s.at(p.at), MID);
    if (FALLS..0.0).contains(&b) {
        cow(fx, s.mid(foe), &fallen(s, foe, me, b), b);
    }
    if b >= 0.0 {
        let seed = p.sn * 37;
        fx.blow(
            up((foot.0, foot.1 + 20.0), 26.0),
            None,
            [255.0, 246.0, 220.0],
            1.4,
            b * s.beat,
            seed.into(),
        );
        thud(fx, s, foot, 0.9, b, seed);
        // (it was the end of this one: there is nobody in the costume any more)
        if p.all("cow").count() < 2 {
            if let Some(u) = after(b, 0.0, 1.3) {
                bursts(fx, up(foot, MID + LEGS), u, seed);
            }
        }
    }
}

/// The cow as she falls out of the saucer, lands, and looks down at herself; `b` from when she lands. `me` is where the one is
/// that did it.
fn fallen(s: &Scene, on: usize, me: P3, b: f64) -> Pose {
    let mid = s.mid(on);
    let side = if me.0 < mid.0 - 1.0 { -1.0 } else { 1.0 };
    let way = shows(angle((mid.0, mid.1), (me.0, me.1)), side);
    let looks_down = there(b, 0.35, 1.7, 0.25);
    let look = between(me, moved(mid, (0.0, 0.0, -60.0)), looks_down);
    Pose {
        way,
        // (all four legs in the air, and then she stands)
        run: if b < 0.0 { (3.0 * b, 1.0) } else { (0.0, 0.0) },
        nod: 0.85 * looks_down,
        look,
        open: 1.0 + 1.0 * (1.0 - seg(b, 2.4, 2.8)),
        size: s.ball(on).map_or(1.0, |ball| ball.1 / MID),
    }
}

/// How she stands, trots and butts, `b` beats after she came.
fn poses(s: &Scene, it: &Stay, on: usize, b: f64) -> Pose {
    let home = it.came.sq.first().map_or(s.foot(on), |&q| s.at(q));
    // (where the one that did it is when it is back on the boards)
    let me = s.mid_at(it.by, it.from + 2.0 * s.beat);
    let first = fallen(s, on, me, b);
    let Some(trots) = it.did.iter().find(|t| t.name == "trots").map(|t| t.b) else {
        return first;
    };
    // (she trots off with her turn, which begins just before)
    if b < trots - 0.5 {
        return first;
    }
    let butts = it.all("butts").next();
    let at = butts.and_then(|t| t.who.first()).map(|&v| s.mid(v));
    // (its walk is over two beats after its first step)
    let walks = b < trots + 2.0;
    let when = |by: f64| s.foot_at(on, it.from + (b + by).min(trots + 2.0) * s.beat);
    let (now, soon, end) = (when(0.0), when(0.25), when(9.0));
    let goes = |p: (f64, f64), q: (f64, f64)| (dist(p, q) > 30.0).then(|| angle(p, q));
    let toward = at.map(|q| angle(now, (q.0, q.1))).filter(|_| !walks);
    let way = toward.or_else(|| goes(now, end)).or_else(|| goes(home, end));
    let side = if at.unwrap_or(me).0 < home.0 { -1.0 } else { 1.0 };
    let head = butts.map_or(0.0, |t| there(b, t.b - 0.9, t.b + 0.45, 0.35));
    Pose {
        way: way.map_or(first.way, |w| shows(w, side)),
        run: (1.1 * b, seg(dist(now, soon), 1.0, 14.0)),
        nod: 0.75 * head,
        look: at.unwrap_or(me),
        open: 1.0,
        size: first.size,
    }
}

/// Where she is before whom she butts, `b` beats from the bump: a bit back, for there is no room for her head else; further
/// back, and forward into it.
fn lunges(b: f64) -> f64 {
    -44.0 * there(b, -1.6, 0.7, 0.4) - 26.0 * there(b, -0.8, -0.12, 0.25) + 34.0 * hop(b, -0.12, 0.3)
}

fn in_the_cow(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    // out of the costume it drops
    let up_there = LEGS * (1.0 - eo(seg(b, it.goes, it.goes + 0.35)));
    let mut body = Body::up(up_there);
    if b < 1.0 {
        // (down on her belly, and up again on her legs)
        let k = 1.0 - spring(seg(b, 0.12, 1.0));
        body = body.and(Body {
            squash: (1.0 + 0.2 * k, 1.0 - 0.25 * k),
            by: (0.0, 0.0, -0.9 * LEGS * k),
            ..Body::SAME
        });
    }
    if let Some(t) = it.all("butts").next() {
        if let Some(&v) = t.who.first() {
            let (x, y) = polar((0.0, 0.0), angle(s.foot(who), s.foot(v)), lunges(b - t.b));
            body = body.and(Body {
                by: (x, y, 0.0),
                ..Body::SAME
            });
        }
    }
    if let Some(u) = after(b, it.goes, 0.7) {
        body.roll += 360.0 * eo(u);
    }
    body
}

fn the_cow(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    if b < it.goes {
        // the zip gives way
        let tight = 1.0 + 0.1 * seg(b, it.goes - 0.25, it.goes) * wave(9.0 * b).abs();
        let mut pose = poses(s, it, on, b);
        pose.size *= tight;
        cow(fx, s.mid(on), &pose, b);
    } else if let Some(u) = after(b, it.goes, 1.4) {
        let (x, y) = s.foot(on);
        bursts(fx, (x, y, MID + LEGS), u, it.id * 41 + 3);
    }
    if let Some((t, &v)) = it.all("butts").next().and_then(|t| Some((t, t.who.first()?))) {
        let age = (b - t.b) * s.beat;
        if age >= 0.0 {
            let (at, way) = s.side(v, s.foot(on));
            fx.blow(at, Some(way), [255.0, 238.0, 200.0], 1.0, age, u64::from(it.id) + 77);
        }
    }
}

// ---- CROP CIRCLE

/// The middle of its own ball at beat `b`: over the pen, then over the forehead for the stamping, and home.
fn writes(s: &Scene, p: &Played, c: &Crop, b: f64) -> P3 {
    let home = up(s.at(p.at), MID);
    let high = |q: (f64, f64)| (MID + 250.0).min(headroom(s, up(q, 0.0)) + 4.0);
    let over = c.over(b.clamp(-3.2, -0.8));
    let pen = up(over, high(over));
    let top = (c.mid.0, c.mid.1 - 20.0);
    let stamps = up(top, high(top) - 16.0 * hop(b, -0.12, 0.3) + 14.0 * hop(b, -0.6, -0.1));
    let at = between(home, pen, soft(seg(b, -4.0, -3.1)));
    let at = between(at, stamps, soft(seg(b, -1.1, -0.55)));
    let (x, y, h) = between(at, home, soft(seg(b, 0.85, 1.75)));
    (x, y, h + 4.0 * wave(0.5 * b) * there(b, -3.4, 1.0, 0.4))
}

fn drawn_with(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(c) = Crop::of(s, p) else {
        return Body::SAME;
    };
    if who == p.who && b < 1.8 {
        return put(s, who, writes(s, p, &c, b));
    }
    if who == c.pen {
        if b < 0.0 {
            // it ploughs, and rolls as it does
            let u = seg(b, -2.4, -0.8);
            return Body {
                roll: 540.0 * u + 360.0 * seg(b, -0.8, 0.0),
                ring: 1.0 - there(b, -3.2, 0.0, 0.2),
                bar: 1.0 - there(b, -3.2, 0.0, 0.2),
                ..put(s, who, c.pen_at(b))
            };
        }
        return flattened(b, 0.8, 0.25);
    }
    if c.under.contains(&who) {
        let at = c.ploughs(s.foot(who));
        if b >= at {
            return flattened(b - at, 1.0, (0.35 - at).max(0.35));
        }
    }
    Body::SAME
}

fn crop_circle(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(c) = Crop::of(s, p) else { return };
    let seed = p.sn * 43;
    c.field(fx, b, seed);
    c.straw(fx, s, b, seed);
    let at = s.mid(p.who);
    let next = writes(s, p, &c, b + 0.12);
    let lean = ((next.0 - writes(s, p, &c, b).0) / 60.0).clamp(-0.3, 0.3);
    let on = there(b, -3.2, -0.75, 0.15);
    let bare = there(b, -1.35, 0.95, 0.05);
    let look = Look {
        out: spring(seg(b, -4.0, -3.5)) * (1.0 - eo(seg(b, 1.6, 2.0))),
        lean,
        open: on,
        bare,
        ..Look::default()
    };
    saucer(fx, at, look, b);
    if on > 0.0 {
        light(fx, at, lean, c.over(b), 66.0, c.pen_at(b).2, on, b);
    }
    if bare > 0.0 {
        c.mallets(fx, saucer::roots(at, lean), b);
    }
    for (i, (t, eye)) in c.eyes().into_iter().enumerate() {
        if b >= t {
            let (age, seed) = ((b - t) * s.beat, u64::from(seed) + i as u64);
            fx.star(up((eye.0, eye.1 + 24.0), 10.0), 58.0, [255.0, 230.0, 130.0], age, seed);
            fx.shock(eye, 84.0, seg(age, 0.0, 0.35), [255.0, 226.0, 140.0]);
            fx.chips(up(eye, 14.0), None, age, 0.7, 9, 330.0, [255.0, 214.0, 84.0], seed + 7);
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        let nose = s.foot(c.pen);
        fx.blow(
            up(nose, MID + 30.0),
            None,
            [255.0, 246.0, 214.0],
            1.2,
            age,
            u64::from(seed) + 3,
        );
        for (i, &v) in c.under.iter().enumerate() {
            fx.star(s.top(v), 40.0, GOLD, age, u64::from(seed) + 20 + i as u64);
        }
    }
}

// ---- MOTHERSHIP

/// How high it floats in its own small hull while the big one is there.
fn floats(b: f64) -> f64 {
    (30.0 + 5.0 * wave(0.5 * b)) * soft(seg(b, -4.0, -3.4)) * (1.0 - soft(seg(b, 1.1, 1.7)))
}

fn rides(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(c) = Cut::of(s, p) else { return Body::SAME };
    let friend = !p.blows.iter().any(|h| h.who == who);
    let own = if who == p.who { Body::up(floats(b)) } else { Body::SAME };
    if c.on.contains(&who) {
        return own.and(c.rides(b, friend));
    }
    own
}

fn mothership(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(c) = Cut::of(s, p) else { return };
    let seed = p.sn * 47;
    let look = Look {
        out: spring(seg(b, -4.0, -3.5)) * (1.0 - eo(seg(b, 1.4, 1.8))),
        lean: 0.1 * wave(0.5 * b),
        ..Look::default()
    };
    // (its own hull stands upright, also while the piece it stands on turns)
    let me = s.mid(p.who);
    let me = if c.on.contains(&p.who) { c.goes(me, b) } else { me };
    fx.apart_from_stage(|fx| saucer(fx, me, look, b));
    // its aerials call the big one
    for t in [-4.0, -3.5, -3.0] {
        if let Some(u) = after(b, t, 0.8) {
            fx.ring3(
                moved(me, (0.0, 0.0, 120.0 + 90.0 * u)),
                26.0 + 60.0 * u,
                13.0 * (1.0 - u),
                MINT,
                1.0 - u,
            );
        }
    }
    c.draws(fx, s, b, seed);
    if b >= 0.0 {
        for (i, h) in p.blows.iter().enumerate() {
            let seed = u64::from(seed) + 60 + i as u64;
            fx.blow(
                up(s.foot(h.who), 22.0),
                None,
                [255.0, 236.0, 190.0],
                1.5,
                b * s.beat,
                seed,
            );
            dizzy(fx, s.top(h.who), 0.8 * b, there(b, 0.9, 2.4, 0.3), GOLD);
        }
    }
}
