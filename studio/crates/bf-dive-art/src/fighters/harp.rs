//! Harp, the harp seal: A round, vain seal with a glass ball on its nose: it does circus tricks, and everything that comes out of its ice bites.

use super::prelude::*;
use super::sousaphone::facets::Pose;
use seal::{Face, Pup, Seal, fish};

#[allow(dead_code)]
mod orca;
#[allow(dead_code)]
mod seal;

pub static ART: Art = Art { play, stay, body, held };

const ICE: V3 = [178.0, 220.0, 250.0];
const SNOW: V3 = [246.0, 251.0, 255.0];
const DEEP: V3 = [24.0, 44.0, 84.0];
/// Ice on the floor (the lamps make everything there brighter).
const FROZEN: V3 = [88.0, 146.0, 206.0];
const PINK: V3 = [255.0, 96.0, 158.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => glissando(fx, s, p, b),
        Slot::Lv2 => harp_seal(fx, s, p, b),
        Slot::Lv3 => {}
        Slot::Low => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => thrown_up(s, p, b, who),
        Slot::Lv2 if who == p.who => Body::up(calls(s, p, b).lifts),
        _ => Body::SAME,
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "ice" => icy(fx, s, it, b),
        "pup" => pup(fx, s, it, b),
        _ => {}
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "ice" => slipping(it, b, who),
        "pup" => stroking(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- The seal under its ball

/// How big the seal is where there is room for the ball on its nose.
const SIZE: f64 = 0.95;
/// When it comes up through its ice, and how many beats that and going down again take.
const COMES: f64 = -3.95;
const TAKES: f64 = 0.5;

/// The seal, holding itself like this, at `foot`, looking `way`, `out` of the way out of its hole: so that its ball is right
/// over `foot`.
struct Host {
    pose: Pose,
    seal: Seal,
    out: f64,
    /// How high the ball is over the boards.
    lifts: f64,
}

/// How high the ball is on its nose, and how high before it when the seal lies flat.
const LIFTS: (f64, f64) = (113.0, 13.0);

impl Host {
    fn new(s: &Scene, p: &Played, way: f64, seal: Seal, out: f64) -> Host {
        let foot = s.foot(p.who);
        let low = low(s, p, foot);
        // (it comes nose first)
        let seal = Seal {
            rise: seal.rise * (1.0 - low),
            nose: lerp(seal.nose, seal.nose - 0.98, low) - 0.9 * (1.0 - out),
            ..seal
        };
        let up_there = lerp(dmath::PI / 2.0, 0.18, low);
        let (ahead, above) = (MID * dmath::cos(up_there), MID * (dmath::sin(up_there) - 1.0));
        let lies = |at: P3| Pose::new(at, way, SIZE).nosed(1.15 * (1.0 - out));
        let tip = seal.tip(&lies((0.0, 0.0, 0.0)));
        let high = lerp(-4.0, seal.tip(&Pose::new((0.0, 0.0, 0.0), way, SIZE)).2, out);
        let o = polar((foot.0 - tip.0, foot.1 - tip.1), way + dmath::PI, ahead);
        Host {
            pose: lies(up(o, high - tip.2)),
            seal,
            out,
            lifts: (high + above - 4.0).max(0.0) * seg(out, 0.0, 0.3),
        }
    }

    /// Draws it with the hole it comes out of.
    fn draw(&self, fx: &mut Fx, foot: (f64, f64)) {
        if self.out <= 0.0 {
            return;
        }
        let tip = self.seal.tip(&self.pose);
        let sorted = up((foot.0, foot.1 - 4.0), tip.2.min(20.0));
        self.seal.draw(fx, &self.pose, sorted, Some(0.0));
    }
}

/// A round hole in the ice, `k` open: dark water with a broken white rim.
fn hole(fx: &mut Fx, s: &Scene, at: (f64, f64), r: f64, k: f64, seed: u32) {
    if k < 0.03 || !s.geo.holds(at) {
        return;
    }
    let rag = |r: f64, much: f64, n: u64| -> Vec<(f64, f64)> {
        let corner = |i: u64| {
            let a = i as f64 * dmath::TAU / 14.0;
            polar(at, a, k * (r + much * (2.0 * dice(seed, n + i) - 1.0)))
        };
        (0..14).map(corner).collect()
    };
    let mut pen = fx.floor();
    pen.poly(&rag(r + 13.0, 5.0, 20), INK, 0.9);
    pen.poly(&rag(r + 9.0, 5.0, 20), SNOW, 1.0);
    pen.poly(&rag(r, 3.0, 50), mix(ICE, DEEP, 0.35), 1.0);
    pen.poly(&rag(r - 5.0, 3.0, 50), DEEP, 1.0);
    let w = polar(at, -2.2, 0.55 * k * r);
    pen.ellipse(w, 0.26 * k * r, 0.1 * k * r, mix(DEEP, ICE, 0.6), 0.9);
}

/// The same way, but shown from the side: with the ball on its nose its face is only seen in profile.
fn from_the_side(way: f64) -> f64 {
    if dmath::cos(way) > -0.05 { 0.2 } else { dmath::PI - 0.2 }
}

/// How low it has to hold the ball at `foot`: 0 up on its nose, 1 before it. (In the back row the ribbon with the name would
/// hide it.)
fn low(s: &Scene, p: &Played, foot: (f64, f64)) -> f64 {
    let ribbon = if p.slot == Slot::Ability { 46.0 } else { 0.0 };
    let room = headroom(s, up(foot, 0.0)) + ribbon - 2.0 * MID - 4.0;
    seg(LIFTS.0 - room, 0.0, LIFTS.0 - LIFTS.1)
}

/// Which way it looks at beat `b`: along its steps, and at last to `to`.
fn looks(s: &Scene, p: &Played, b: f64, to: (f64, f64)) -> f64 {
    // (its tail stays in the picture)
    let fits = |w: f64, at: (f64, f64)| {
        let long = lerp(110.0, 190.0, low(s, p, at));
        let tail = at.0 - long * dmath::cos(w);
        if tail < s.geo.x0 - 75.0 || tail > s.geo.x1() + 75.0 {
            dmath::PI - w
        } else {
            w
        }
    };
    let (mut at, mut way, mut done) = (s.at(p.from), None, -4.0);
    for &((b0, b1), q) in &p.steps {
        let next = s.at(q);
        let w = angle(at, next);
        let w = fits(turned(w, from_the_side(w), 0.6), at);
        way = Some(way.map_or(w, |v| turned(v, w, seg(b, b0 - 0.2, b0 + 0.15))));
        (at, done) = (next, b1);
    }
    let at = s.at(p.at);
    let w = angle(at, to);
    let waits = fits(from_the_side(w), at);
    let way = way.map_or(waits, |v| turned(v, waits, eo(seg(b, done, done + 0.4))));
    turned(way, fits(w, at), eo(seg(b, -1.5, -1.15)))
}

/// How the seal holds itself at beat `b` as it carries its ball: it comes up through its ice, trots along under it, and is
/// gone again at `goes`. And how far out of its hole it is.
fn calm(p: &Played, b: f64, goes: f64) -> (Seal, f64) {
    let out = eo(seg(b, COMES, COMES + TAKES)) * (1.0 - ei(seg(b, goes - TAKES, goes)));
    let trot = p
        .steps
        .iter()
        .map(|&((b0, b1), _)| bump(seg(b, b0, b1)))
        .fold(0.0, f64::max);
    let seal = Seal {
        rise: 1.0 - 0.3 * trot,
        nose: Seal::CARRIES.nose + 0.05 * wave(b),
        look: 0.1 * wave(0.5 * b),
        tail: 0.12 + 0.3 * trot + 0.1 * wave(b + 0.25).max(0.0),
        arms: 0.85 - 0.5 * trot,
        ..Seal::CARRIES
    };
    (seal, out)
}

/// The splash as it comes up at beat `at`, and the hole it leaves for a while.
fn surfaces(fx: &mut Fx, s: &Scene, foot: (f64, f64), b: f64, at: f64, seed: u32) {
    hole(fx, s, foot, 54.0, there(b, at - 0.05, at + 0.85, 0.2), seed);
    if let Some(u) = after(b, at + 0.1, 0.7) {
        fx.splash(up(foot, 6.0), u * 0.7 * s.beat, 0.5, 12, 260.0, ICE, seed.into());
    }
}

// ---- Glissando

/// How long the ball is in the air, and how high it flies.
const FLIES: (f64, f64) = (-1.0, 1.0);
const HIGH: f64 = 300.0;
/// How far from its middle its tail hits.
const TAIL: f64 = 117.0;
/// When it has gone home after it.
const HOME: f64 = 2.4;

/// Its way: from where, along which squares, and whom it slaps.
struct Slide {
    me: (f64, f64),
    foe: usize,
    on: (f64, f64),
    way: f64,
}

impl Slide {
    fn of(s: &Scene, p: &Played) -> Option<Slide> {
        let t = p.told("slides")?;
        let (&from, &to, &foe) = (t.sq.first()?, t.sq.last()?, t.who.first()?);
        let (me, on) = (s.at(from), s.at(to));
        Some(Slide {
            me,
            foe,
            on,
            way: angle(me, on),
        })
    }

    /// The seal at beat `b`.
    fn host(&self, s: &Scene, p: &Played, b: f64) -> Host {
        let (calm, out) = calm(p, b, HOME);
        if b < FLIES.0 {
            // (a nod, and up with it)
            let k = seg(b, -1.32, -1.1) * (1.0 - seg(b, -1.1, -1.0));
            let nods = Seal {
                nose: calm.nose - 0.35 * k,
                rise: calm.rise - 0.25 * k,
                ..calm
            };
            return Host::new(s, p, looks(s, p, b, self.on), nods, out);
        }
        let hits = polar(self.on, self.way + dmath::PI, TAIL);
        if b < 0.18 {
            let from = looks(s, p, FLIES.0, self.on);
            let off = Host::new(s, p, from, calm, out);
            let (go, o) = (seg(b, -0.95, -0.2), off.pose.at((0.0, 0.0, 0.0)));
            let way = turned(from, self.way, eo(seg(b, -1.0, -0.7)));
            let turn = ei(seg(b, -0.34, 0.0));
            let whips = Seal {
                rise: 0.25 * turn,
                nose: 0.1,
                look: -0.5 * bump(turn),
                tail: 0.25 + 0.6 * turn,
                arms: 0.9 * turn,
                ..Seal::SLIDES
            };
            let at = along((o.0, o.1), hits, lerp(go, ei(go), 0.5));
            return Host {
                pose: Pose::new(up(at, 0.0), way + dmath::PI * turn, SIZE),
                seal: off.seal.to(whips, eo(seg(b, -1.0, -0.8))),
                ..off
            };
        }
        // home again on its belly, and up under the ball: that presses it down as it lands; it claps, and swallows its fish
        let shows = eo(seg(b, 1.05, 1.4));
        let claps = 1.45 + 0.55 * wave(2.0 * b);
        let sits = Seal {
            rise: calm.rise - 0.22 * bump(seg(b, 1.0, 1.25)),
            arms: lerp(calm.arms, claps, shows * (1.0 - seg(b, 1.85, 2.0))),
            mouth: there(b, 1.2, 1.64, 0.14),
            glad: b > 1.6,
            ..calm
        };
        let way = turned(self.way + dmath::PI, self.shown(), shows);
        let home = Host::new(s, p, way, sits, out);
        let go = seg(b, 0.18, 0.85);
        let slide = Seal {
            tail: lerp(0.85, 0.2, go),
            ..Seal::SLIDES
        };
        let up_again = eo(seg(b, 0.6, 0.95));
        if up_again < 1.0 {
            let o = home.pose.at((0.0, 0.0, 0.0));
            return Host {
                pose: home.pose.placed(up(along(hits, (o.0, o.1), eo(go)), 0.0)),
                seal: slide.to(home.seal, up_again),
                ..home
            };
        }
        home
    }

    /// Which way it looks as it shows off.
    fn shown(&self) -> f64 {
        from_the_side(self.way + dmath::PI)
    }
}

fn glissando(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(slide) = Slide::of(s, p) else { return };
    let (host, seed) = (slide.host(s, p, b), p.sn);
    let foot = s.foot(p.who);
    surfaces(fx, s, s.at(p.from), b, COMES, seed);
    if b > HOME - 1.0 {
        hole(
            fx,
            s,
            foot,
            54.0,
            there(b, HOME - TAKES - 0.2, HOME + 0.3, 0.2),
            seed + 1,
        );
    }
    let o = host.pose.at((0.0, 0.0, 0.0));
    // its track, as far as it has slid
    if (-1.0..0.0).contains(&b) {
        let run = (o.0 - slide.me.0) * dmath::cos(slide.way) + (o.1 - slide.me.1) * dmath::sin(slide.way);
        let last = seg(b, -0.3, 0.0);
        strip(
            fx,
            &[slide.me, slide.on],
            lerp(seg(b, -1.0, -0.6) * (run + 40.0), 1000.0, ei(last)),
            1.0,
            b,
            seed,
        );
    }
    host.draw(
        fx,
        if (FLIES.0..FLIES.1).contains(&b) {
            (o.0, o.1)
        } else {
            foot
        },
    );
    // snow behind it as it shoots along
    for i in 0..9u32 {
        let at = -0.9 + 0.09 * f64::from(i);
        let Some(u) = after(b, at, 0.55) else { continue };
        let was = slide.host(s, p, at).pose.at((-60.0, 0.0, 0.0));
        let side = if i % 2 == 0 { 24.0 } else { -24.0 };
        let q = polar((was.0, was.1), slide.way + dmath::PI / 2.0, side);
        fx.puff(up(q, 12.0), 22.0, SNOW, u, u64::from(seed + i));
    }
    // up it goes
    let nose = s.mid(p.who);
    if let Some(u) = after(b, FLIES.0, 0.5) {
        fx.shock(foot, 80.0, u, ICE);
        for x in [-26.0, 0.0, 26.0] {
            let low = up((foot.0 + x, foot.1), 60.0 + 130.0 * u);
            fx.trail(
                &[low, up((foot.0 + x, foot.1), (nose.2 - 40.0).max(61.0))],
                9.0,
                SNOW,
                0.7 * (1.0 - u),
            );
        }
    }
    // SMACK
    let age = b * s.beat;
    if let Some(u) = after(b, 0.0, 1.0) {
        let (at, way) = s.side(slide.foe, slide.me);
        fx.star(at, 96.0, SNOW, age, seed.into());
        fx.blow(at, Some(way), ICE, 1.6, age, seed.into());
        fx.chips(at, Some(way), age, 0.6, 12, 380.0, SNOW, u64::from(seed) + 4);
        fx.shock(slide.on, 110.0, seg(u, 0.0, 0.5), SNOW);
    }
    // back on its nose, and a fish for it
    if let Some(u) = after(b, FLIES.1, 0.6) {
        fx.star(
            up((nose.0, nose.1), nose.2 - MID),
            34.0,
            GOLD,
            u * 0.6 * s.beat,
            u64::from(seed) + 9,
        );
    }
    if let Some(u) = after(b, 1.0, 0.55) {
        let mouth = host.seal.mouth(&host.pose);
        let from = up(polar((mouth.0, mouth.1 + 30.0), slide.shown(), 210.0), 30.0);
        let throw = Throw::new(from, mouth, 50.0);
        let size = 1.4 * (1.0 - 0.5 * seg(u, 0.88, 1.0));
        fish(fx, throw.at(u), throw.way(u), size, wave(3.0 * u), 60.0);
    }
    if let Some(u) = after(b, 1.55, 0.5) {
        let mouth = moved(host.seal.mouth(&host.pose), (0.0, 40.0, 40.0));
        fx.star(mouth, 30.0, GOLD, u * 0.5 * s.beat, u64::from(seed) + 12);
        fx.splash(mouth, u * 0.5 * s.beat, 0.4, 8, 190.0, ICE, u64::from(seed) + 11);
    }
}

/// The ball on its nose, high up, and on its nose again.
fn thrown_up(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(slide) = Slide::of(s, p).filter(|_| who == p.who) else {
        return Body::SAME;
    };
    let u = seg(b, FLIES.0, FLIES.1);
    let high = if u > 0.0 && u < 1.0 {
        let (a, z) = (slide.host(s, p, FLIES.0 - 1e-6).lifts, slide.host(s, p, FLIES.1).lifts);
        lerp(a, z, u) + 4.0 * HIGH * u * (1.0 - u)
    } else {
        slide.host(s, p, b).lifts
    };
    Body {
        turn: 720.0 * u,
        ..Body::up(high)
    }
}

/// The track of ice along `line`, `run` far at most and `k` there: snow at its ragged sides, light that wanders over it.
fn strip(fx: &mut Fx, line: &[(f64, f64)], run: f64, k: f64, b: f64, seed: u32) {
    let (Some(&a), Some(&z)) = (line.first(), line.last()) else {
        return;
    };
    let (way, all) = (angle(a, z), dist(a, z));
    let (from, to) = (50.0, run.min(all + 44.0));
    if to - from < 8.0 || k <= 0.0 {
        return;
    }
    let at = |x: f64, y: f64| polar(polar(a, way, x), way + dmath::PI / 2.0, y);
    let n = ((to - from) / 24.0).ceil() as usize;
    let edge = |half: f64, rough: f64, seed_at: u64| -> Vec<(f64, f64)> {
        let side = |s: f64, i: usize| {
            let x = lerp(from, to, i as f64 / n as f64);
            let d = dice(seed, seed_at + 2 * i as u64 + u64::from(s > 0.0));
            at(x, s * k * (half + rough * (2.0 * d - 1.0)))
        };
        let there = (0..=n).map(|i| side(1.0, i));
        there.chain((0..=n).rev().map(|i| side(-1.0, i))).collect()
    };
    let mut pen = fx.floor();
    pen.poly(&edge(50.0, 5.0, 10), mix(DEEP, INK, 0.4), 0.7 * k);
    pen.poly(&edge(45.0, 5.0, 10), SNOW, k);
    pen.poly(&edge(35.0, 3.5, 90), mix(FROZEN, DEEP, 0.35), k);
    pen.poly(&edge(30.0, 4.0, 170), FROZEN, k);
    // (its shine)
    for i in 0..(2 * n) {
        let x = from + 12.0 * i as f64 + 8.0 * dice(seed, 300 + i as u64);
        let wide = 5.0 + 5.0 * dice(seed, 400 + i as u64);
        if i % 3 == 2 || x + 24.0 > to {
            continue;
        }
        let y = 30.0 * dice(seed, 500 + i as u64) - 24.0;
        let pts = [
            at(x, y),
            at(x + wide, y),
            at(x + wide + 12.0, y + 18.0),
            at(x + 12.0, y + 18.0),
        ];
        pen.poly(&pts, mix(FROZEN, SNOW, 0.45), 0.9 * k);
    }
    let x = from + (0.35 * b).rem_euclid(1.0) * (to - from);
    let mut pen = fx.light();
    pen.line(at(x, -26.0), at((x + 16.0).min(to), 26.0), 8.0, SNOW, 0.5 * k);
}

fn icy(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let line: Vec<_> = it.came.sq.iter().map(|&q| s.at(q)).collect();
    let out = it.out(b, 1.0);
    strip(fx, &line, 1000.0, 1.0 - ei(out), b, it.id);
    // whoever comes onto it slides on, snow flies up behind
    for t in it.all("slips") {
        let (&[from, to], Some(&who)) = (&t.sq[..], t.who.first()) else {
            continue;
        };
        let (from, to) = (s.at(from), s.at(to));
        let takes = 0.22 * dist(from, to) / Geo::SQ;
        let Some(u) = after(b, t.b, takes + 0.7) else { continue };
        let (way, now) = (angle(from, to), (b - t.b) / takes);
        if now < 1.0 {
            fx.streaks(s.mid(who), way, 120.0, 60.0, SNOW, 0.8);
        }
        for i in 0..6u32 {
            let k = f64::from(i) / 6.0;
            let Some(v) = after(b, t.b + k * takes, 0.6) else {
                continue;
            };
            let q = polar(
                along(from, to, k),
                way + dmath::PI / 2.0,
                if i % 2 == 0 { 22.0 } else { -22.0 },
            );
            fx.puff(up(q, 10.0), 20.0, SNOW, v, u64::from(it.id * 7 + i));
        }
        let _ = u;
    }
}

/// Whoever slips on it waves its arms, if it had some.
fn slipping(it: &Stay, b: f64, who: usize) -> Body {
    let mine = it.all("slips").rfind(|t| t.b <= b && t.who.contains(&who));
    let Some(u) = mine.and_then(|t| after(b, t.b, 0.8)) else {
        return Body::SAME;
    };
    Body {
        roll: 26.0 * wave(2.0 * u) * (1.0 - u),
        ..Body::SAME
    }
}

// ---- HARP SEAL

/// How big the pup swells to bite.
const SWELLS: f64 = 1.45;
/// When the seal goes home after it has called its pup.
const CALLED: f64 = 1.5;

/// The seal that calls its pup out of the ice: it claps on every beat, and shouts on the big one.
fn calls(s: &Scene, p: &Played, b: f64) -> Host {
    let to = p
        .told("pup")
        .and_then(|t| t.sq.first())
        .map_or(s.at(p.at), |&q| s.at(q));
    let way = from_the_side(angle(s.at(p.at), to));
    let way = turned(looks(s, p, b, to), way, seg(b, -1.5, -1.15));
    let (calm, out) = calm(p, b, CALLED);
    let still = p.steps.last().map_or(-3.4, |s| s.0.1);
    let claps = there(b, still, 0.9, 0.2) * (0.5 + 0.5 * wave(b + 0.25));
    let seal = Seal {
        arms: lerp(calm.arms, 2.0, claps),
        mouth: there(b, -0.15, 0.45, 0.15),
        glad: b > 0.5,
        ..calm
    };
    Host::new(s, p, way, seal, out)
}

fn harp_seal(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&q) = p.told("pup").and_then(|t| t.sq.first()) else {
        return;
    };
    let (at, foot, seed) = (s.at(q), s.foot(p.who), p.sn);
    surfaces(fx, s, s.at(p.from), b, COMES, seed);
    hole(
        fx,
        s,
        foot,
        54.0,
        there(b, CALLED - TAKES - 0.2, CALLED + 0.3, 0.2),
        seed + 1,
    );
    calls(s, p, b).draw(fx, foot);
    // the ice cracks, something looks out, and is gone again
    let cracks = if p.steps.is_empty() { -2.0 } else { -1.3 };
    hole(
        fx,
        s,
        at,
        46.0,
        seg(b, cracks, cracks + 0.3) * (1.0 - seg(b, 0.1, 0.4)),
        seed + 2,
    );
    if let Some(u) = after(b, cracks, 0.8) {
        fx.chips(
            up(at, 6.0),
            None,
            u * 0.8 * s.beat,
            0.5,
            9,
            230.0,
            SNOW,
            u64::from(seed) + 3,
        );
        fx.shock(at, 74.0, seg(u, 0.0, 0.6), SNOW);
    }
    let peeks = there(b, cracks + 0.4, -0.2, 0.2);
    if b < 0.0 && peeks > 0.0 {
        let look = 0.55 * wave(1.1 * (b - cracks - 0.4));
        let head = Pup {
            look,
            nose: 0.55,
            ..Pup::SITS
        };
        let pose = Pose::new((at.0, at.1 - 16.0, lerp(-74.0, -26.0, eo(peeks))), dmath::PI / 2.0, 1.0);
        head.draw(fx, &pose, up(at, 0.0), Some(0.0));
        fx.floor().ring(at, 40.0 + 8.0 * peeks, 5.0, ICE, 0.7);
    }
    // plop
    if let Some(u) = after(b, 0.0, 1.0) {
        fx.splash(up(at, 8.0), u * s.beat, 0.45, 11, 330.0, ICE, seed.into());
        fx.star(behind(up(at, 34.0), 24.0), 78.0, PINK, u * s.beat, u64::from(seed) + 6);
        fx.shock(at, 110.0, seg(u, 0.0, 0.5), SNOW);
    }
}

/// A pink heart, `r` wide each way.
fn heart(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 3.0 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), r / 11.0);
    let half = [
        (0.0, -11.0),
        (10.0, 0.0),
        (11.0, 5.0),
        (8.6, 9.0),
        (4.4, 9.4),
        (0.0, 5.6),
    ];
    t.slab(&half, col).flat();
    t.slab(&half.map(|(x, y)| (-x, y)), col).flat();
    t.slab(
        &[(-7.6, 3.2), (-5.0, 7.0), (-2.6, 6.4), (-5.0, 2.0)],
        [255.0, 206.0, 226.0],
    )
    .flat();
    fx.tool(t);
}

/// The burst of a bite.
const BITTEN: V3 = [255.0, 66.0, 84.0];

/// Hearts that rise from `from` between the beats `a` and `z`, one every third of a beat.
fn hearts(fx: &mut Fx, from: P3, b: f64, (a, z): (f64, f64), size: f64, seed: u32) {
    let first = ((b - a - 1.0) / 0.34).ceil().max(0.0) as u32;
    for i in first..first + 4 {
        let born = a + 0.34 * f64::from(i);
        if born > z {
            break;
        }
        let Some(u) = after(b, born, 1.0) else { continue };
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let sways = side * (14.0 + 16.0 * dice(seed, u64::from(i))) + 7.0 * wave(u + 0.1 * f64::from(i));
        let at = moved(from, (sways, 0.0, 8.0 + 66.0 * u));
        heart(
            fx,
            at,
            size * spring(seg(u, 0.0, 0.35)) * (1.0 - ei(seg(u, 0.75, 1.0))),
            0.02 * sways,
            PINK,
        );
    }
}

/// Whom it bites, and when.
fn bite(it: &Stay) -> Option<(f64, usize)> {
    let t = it.all("bites").next()?;
    Some((t.b, *t.who.first()?))
}

/// The pup at beat `b`: how it lies and what face it makes.
fn pup_now(s: &Scene, it: &Stay, b: f64) -> (Pose, Pup) {
    let q = s.at(it.came.sq[0]);
    // (it keeps its face to the viewer, and turns it to whoever comes)
    let rest = dmath::PI / 2.0 + if it.id % 2 == 0 { 0.5 } else { -0.5 };
    let comes = it.last("charmed", b).and_then(|t| Some((t.b, *t.who.first()?)));
    let breath = 0.5 + 0.5 * wave(b);
    let calm = Pup {
        look: 0.35 * wave(0.25 * b),
        nose: Pup::SITS.nose + 0.06 * breath,
        tail: 0.2 + 0.3 * wave(0.5 * b).max(0.0),
        flap: if b < 0.5 { 1.0 - 2.0 * b } else { 0.0 },
        ..Pup::SITS
    };
    let sits = |way: f64| Pose::new(up(q, 5.0 * breath * seg(b, 0.5, 1.0)), way, 1.0);
    let Some((since, who)) = comes else {
        return (sits(rest), calm);
    };
    let side = from_the_side(angle(q, s.foot(who)));
    let way = turned(rest, side, 0.3 * eo(seg(b, since, since + 0.5)));
    let Some((t, _)) = bite(it) else {
        let glad = Pup {
            face: Face::Glad,
            ..calm
        };
        return (sits(way), if b > since + 0.9 && b < it.goes { glad } else { calm });
    };
    let bad = eo(seg(b, t - 0.68, t - 0.46));
    let face = match () {
        _ if bad > 0.0 => Face::Bad,
        _ if b > since + 0.8 => Face::Glad,
        _ => Face::Sweet,
    };
    let leaps = 0.16;
    if b < t - leaps {
        // (all at once its eyes are narrow, and its mouth is full of teeth)
        let crouch = eo(seg(b, t - 0.32, t - leaps));
        let pup = Pup {
            face,
            jaw: bad,
            look: calm.look * (1.0 - bad),
            nose: calm.nose + 0.34 * bad - 0.2 * crouch,
            tail: calm.tail + 0.5 * bad,
            flap: bad,
        };
        let way = turned(way, dmath::PI / 2.0, 0.5 * bad);
        return (sits(way).sized(lerp(1.0, SWELLS, spring(bad))), pup);
    }
    // it jumps at the ball, and hangs on by its teeth
    let (foot, mid) = (s.foot(who), s.mid(who));
    let shakes = wave(2.0 * (b - t));
    let hangs = Pup {
        face: Face::Bad,
        jaw: lerp(1.0, 0.5, seg(b, t - 0.02, t + 0.1)),
        look: 0.0,
        nose: 0.1,
        tail: 0.55 + 0.45 * shakes,
        flap: 0.5 + 0.5 * wave(3.0 * b),
    };
    let to_us = if dmath::cos(side) > 0.0 { 0.3 } else { -0.3 };
    let own = Pose::new((0.0, 0.0, 0.0), side + to_us, SWELLS).nosed(0.4 + 0.24 * shakes);
    let teeth = hangs.teeth(&own);
    let hold = up(polar(foot, side + dmath::PI - 3.0 * to_us, 40.0), mid.2 + 4.0);
    let there = (hold.0 - teeth.0, hold.1 - teeth.1, hold.2 - teeth.2);
    if b < it.goes {
        let throw = Throw::new(up(q, 0.0), there, 18.0);
        return (own.placed(throw.at(seg(b, t - leaps, t))), hangs);
    }
    // very pleased with itself it lets go and slides home
    let u = seg(b, it.goes, it.goes + 0.45);
    let pose = Pose::new(
        Throw::new(there, up(q, 0.0), 26.0).at(eo(u)),
        turned(side, rest, u),
        lerp(SWELLS, 1.0, u),
    );
    let pleased = Pup {
        face: Face::Glad,
        tail: 0.5,
        ..Pup::SITS
    };
    (pose, pleased)
}

fn pup(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let q = s.at(it.came.sq[0]);
    let (pose, pup) = pup_now(s, it, b);
    // out of the ice it comes, and home it goes
    let home = seg(b, it.goes + 0.5, it.goes + 0.95);
    hole(fx, s, q, 46.0, there(b, it.goes + 0.3, it.goes + 1.4, 0.2), it.id + 5);
    if let Some(u) = after(b, it.goes + 0.72, 0.7) {
        fx.splash(up(q, 6.0), u * 0.7 * s.beat, 0.5, 12, 260.0, ICE, it.id.into());
    }
    if home < 1.0 {
        let pops = if b < 0.4 {
            44.0 * bump(seg(b, 0.0, 0.4)) - 40.0 * (1.0 - seg(b, 0.0, 0.1))
        } else {
            0.0
        };
        let dives = pose.raised(pops - 96.0 * ei(home)).nosed(1.2 * ei(seg(home, 0.0, 0.6)));
        let o = pose.at((0.0, 0.0, 0.0));
        let near = if bite(it).is_some_and(|(t, _)| b > t - 0.2) {
            50.0
        } else {
            10.0
        };
        pup.draw(fx, &dives, moved(o, (0.0, near, near)), Some(0.0));
    }
    if b < it.goes - 0.4 && pup.face == Face::Sweet {
        // (sparkles round it)
        for i in 0..3u32 {
            let t = (0.45 * b + f64::from(i) / 3.0).rem_euclid(1.0);
            let n = (0.45 * b + f64::from(i) / 3.0).floor() as i64 as u64;
            let a = dmath::TAU * dice(it.id + i, n);
            let at = moved(up(q, 40.0), (62.0 * dmath::cos(a), 12.0, 40.0 * dmath::sin(a)));
            little_star(fx, at, 17.0 * bump(t), 0.6 * t, [255.0, 246.0, 200.0]);
        }
    }
    let bitten = bite(it);
    for t in it.all("charmed") {
        let Some(&who) = t.who.first() else { continue };
        let ends = bitten.map_or(t.b + 2.0, |b| b.0) - 0.45;
        if b >= t.b && b < ends + 1.0 && s.there(who) {
            hearts(fx, s.top(who), b, (t.b, ends), 19.0, it.id + who as u32);
        }
    }
    // CHOMP
    if let Some((t, who)) = bitten {
        let age = (b - t) * s.beat;
        if let Some(u) = after(b, t, 1.0) {
            let at = pup.teeth(&pose);
            fx.blow(
                moved(at, (0.0, 20.0, 20.0)),
                Some(angle(q, s.foot(who))),
                BITTEN,
                1.35,
                age,
                it.id.into(),
            );
            fx.chips(at, None, age, 0.55, 10, 300.0, SNOW, u64::from(it.id) + 3);
            fx.shock(s.foot(who), 96.0, seg(u, 0.0, 0.5), PINK);
        }
    }
}

/// Whoever strokes it rubs against it, and has it hanging on afterwards.
fn stroking(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(t) = it.last("charmed", b).filter(|t| t.who.contains(&who)) else {
        return Body::SAME;
    };
    let ends = bite(it).map_or(t.b + 2.0, |b| b.0);
    let (q, foot) = (s.at(it.came.sq[0]), s.foot(who));
    let near = seg(150.0 - dist(q, foot), 0.0, 12.0);
    let k = near * there(b, t.b + 0.9, ends - 0.05, 0.25);
    let (way, rubs) = (angle(foot, q), wave(1.5 * b));
    let to = polar((0.0, 0.0), way, k * (4.0 + 6.0 * rubs));
    // (it jerks as it is bitten, and shakes the thing about)
    let hangs = there(b, ends, it.goes.max(ends + 0.1), 0.08);
    Body {
        by: (to.0 + hangs * 7.0 * wave(4.0 * b), to.1, 0.0),
        roll: k * 11.0 * rubs + hangs * 13.0 * wave(2.0 * b),
        ..Body::SAME
    }
}
