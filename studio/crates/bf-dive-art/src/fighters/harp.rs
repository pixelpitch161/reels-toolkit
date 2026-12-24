//! Harp, the harp seal: A round, vain seal with a glass ball on its nose: it does circus tricks, and everything that comes out of its ice bites.

use super::prelude::*;
use super::sousaphone::facets::{Cut, Pose};
use letter::{PAPER, WAX, letter, splat};
use orca::{crown, fin, foam, orca, tail};
use seal::{Face, Pup, Seal, fish, hand};

mod letter;

mod orca;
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
        Slot::Lv3 => sealed(fx, s, p, b),
        Slot::Low => orca_stra(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => thrown_up(s, p, b, who),
        Slot::Lv2 if who == p.who => Body::up(calls(s, p, b).lifts),
        Slot::Lv3 => folded(s, p, b, who),
        Slot::Low => tossed(s, p, b, who),
        _ => Body::SAME,
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "ice" => icy(fx, s, it, b),
        "pup" => pup(fx, s, it, b),
        "letter" => posted(fx, s, it, b),
        "water" => water(fx, s, it, b),
        _ => {}
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "ice" => slipping(it, b, who),
        "pup" => stroking(s, it, b, who),
        "letter" if it.came.who.contains(&who) => in_the_letter(s, it, b, who),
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

/// Which way the pup looks from the side as it hangs on whoever is `who` at second `t`: not over the Harp, if there is room on
/// the other side.
fn bites_from(s: &Scene, it: &Stay, who: usize, t: f64) -> f64 {
    let (foot, harp) = (s.foot_at(who, t), s.foot_at(it.by, t));
    let to = angle(s.at(it.came.sq[0]), foot);
    if dmath::cos(to).abs() > 0.3 {
        return from_the_side(to);
    }
    let room = |way: &f64| {
        let p = polar(foot, way + dmath::PI, 84.0);
        s.geo.holds(p) && dist(p, harp) > 60.0
    };
    [0.2, dmath::PI - 0.2].into_iter().find(room).unwrap_or(0.2)
}

/// How long before it bites its face changes, and how often it is stroked in a beat.
const BAD: f64 = 0.6;
const STROKES: f64 = 2.0;

/// How near the hand of whoever comes to stroke the pup is to its head: 0 held out on the way, 1 on it. None while nobody
/// means to.
fn strokes(s: &Scene, it: &Stay, b: f64) -> Option<f64> {
    let t = it.last("charmed", b)?;
    let who = *t.who.first()?;
    let ends = bite(it).map_or(t.b + 2.0, |b| b.0) - 0.16;
    if b < t.b + 0.2 || b > ends {
        return None;
    }
    let far = dist(s.at(it.came.sq[0]), s.foot(who));
    Some(1.0 - seg(far, 150.0, 210.0))
}

/// How much the ball of `who` stands before the pup on `q`, 0 to 1.
fn covered(s: &Scene, q: (f64, f64), who: usize) -> f64 {
    let foot = s.foot(who);
    seg(foot.1 - q.1, 40.0, 80.0) * (1.0 - seg((foot.0 - q.0).abs(), 40.0, 90.0))
}

/// The hand of whoever strokes the pup: it is held out from afar, goes over its head to and fro, and starts back as the pup
/// shows its teeth.
fn stroked(fx: &mut Fx, s: &Scene, it: &Stay, b: f64, pose: &Pose, pup: &Pup) {
    let (Some(near), Some(t)) = (strokes(s, it, b), it.last("charmed", b)) else {
        return;
    };
    let Some(&who) = t.who.first() else { return };
    let ends = bite(it).map_or(t.b + 2.0, |b| b.0);
    let shies = eo(seg(b, ends - BAD, ends - BAD + 0.15));
    let (mid, crown) = (s.mid(who), pup.crown(pose));
    // (its arm comes out on the side where the pup is, or if that is before it, on the one that the pup doesn't look to)
    let dx = crown.0 - t.sq.first().map_or(mid.0, |&q| s.at(q).0);
    let side = if dx.abs() > 40.0 {
        dx.signum()
    } else {
        -pup.looks(pose).signum()
    };
    let goes = wave(STROKES * b);
    let strokes = moved(crown, (12.0 * goes, 0.0, 3.0 * goes.abs()));
    let way = angle((mid.0, mid.1), (crown.0, crown.1));
    let out = polar((mid.0, mid.1), way, 74.0);
    let held = up(out, mid.2 + 14.0 + 8.0 * wave(2.0 * b));
    let at = between(held, strokes, eo(near));
    let at = between(at, moved(mid, (32.0 * side, 0.0, 54.0)), shies);
    let from = moved(mid, (30.0 * side, 8.0, 4.0));
    let elbow = moved(between(from, at, 0.5), (34.0 * side, 0.0, 30.0));
    let size = eo(seg(b, t.b + 0.2, t.b + 0.5)) * (1.0 - seg(b, ends - 0.24, ends - 0.16));
    hand(fx, from, elbow, at, 0.2 * goes * near - 0.2 * side, size);
}

/// The pup at beat `b`: how it lies and what face it makes.
fn pup_now(s: &Scene, it: &Stay, b: f64) -> (Pose, Pup) {
    let q = s.at(it.came.sq[0]);
    // (it keeps its face to the viewer, and turns it to whoever comes)
    let rest = dmath::PI / 2.0 + if it.id.is_multiple_of(2) { 0.5 } else { -0.5 };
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
    let ends = bite(it).map_or(since + 2.0, |b| b.0);
    let side = bites_from(s, it, who, s.t + (ends - b) * s.beat);
    let way = turned(rest, side, 0.3 * eo(seg(b, since, since + 0.5)));
    let Some((t, _)) = bite(it) else {
        let glad = Pup {
            face: Face::Glad,
            ..calm
        };
        return (sits(way), if b > since + 0.9 && b < ends { glad } else { calm });
    };
    let bad = eo(seg(b, t - BAD, t - BAD + 0.2));
    let face = match () {
        _ if bad > 0.0 => Face::Bad,
        _ if strokes(s, it, b).is_some_and(|k| k > 0.9) => Face::Glad,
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
            nose: calm.nose + 0.5 * bad - 0.3 * crouch,
            tail: calm.tail + 0.5 * bad,
            flap: bad,
        };
        let way = turned(way, dmath::PI / 2.0, 0.5 * bad);
        let pressed = match strokes(s, it, b) {
            Some(k) if face == Face::Glad => 0.09 * k * (0.5 + 0.5 * wave(STROKES * b)),
            _ => 0.0,
        };
        // (behind a ball it rears up, to be seen over it)
        let rears = 44.0 * covered(s, q, who) * bad;
        let pose = sits(way).sized(lerp(1.0, SWELLS, spring(bad))).raised(rears);
        return (pose.pressed(1.0 - pressed), pup);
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
        stroked(fx, s, it, b, &pose, &pup);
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
            // (they go up beside its face, not over it)
            let from = moved(s.top(who), (-66.0 * covered(s, q, who), 0.0, 0.0));
            hearts(fx, from, b, (t.b, ends), 19.0, it.id + who as u32);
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

// ---- SEALED

/// When the four flaps fold over: the back one, both sides, and the front one.
const FOLDS: [(f64, &[usize]); 3] = [(-3.0, &[3]), (-2.0, &[0, 2]), (-1.0, &[1])];
/// How long a flap is, and how far it goes over before it is pressed down.
const FLAP: f64 = 93.0;
const LEANS: f64 = 1.98;
/// When the seal jumps, and when it hops off the letter again.
const LEAPS: f64 = -0.85;
const OFF: f64 = 0.22;

/// The envelope that is folded in this move: on which square, and round whom.
fn envelope(s: &Scene, p: &Played) -> Option<((f64, f64), usize)> {
    let t = p.told("envelope")?;
    Some((s.at(*t.sq.first()?), *t.who.first()?))
}

/// The seal at beat `b`: with its ball until it jumps, on the wax on the big beat, and into its ice beside it.
fn flops(s: &Scene, p: &Played, b: f64, on: (f64, f64)) -> Host {
    let to = angle(s.at(p.at), on);
    let (calm, out) = calm(p, b.min(0.0), 9.0);
    if b < LEAPS {
        let k = eo(seg(b, LEAPS - 0.35, LEAPS - 0.05));
        let crouches = Seal {
            rise: calm.rise - 0.35 * k,
            nose: calm.nose - 0.3 * k,
            ..calm
        };
        return Host::new(s, p, looks(s, p, b, on), crouches, out);
    }
    let from = Host::new(s, p, looks(s, p, LEAPS, on), calm, 1.0);
    let o = from.pose.at((0.0, 0.0, 0.0));
    let flat = Seal {
        rise: 0.05,
        nose: 0.35,
        tail: 0.55,
        arms: 1.0,
        ..Seal::SLIDES
    };
    let side = if dmath::cos(to).abs() < 0.3 {
        from_the_side(to)
    } else {
        to
    };
    if b < 0.0 {
        // (a high leap, all its flippers out)
        let u = seg(b, LEAPS, 0.0);
        let throw = Throw::new(up((o.0, o.1), 0.0), up(on, 46.0), 170.0).in_view(s, 60.0);
        let way = turned(looks(s, p, LEAPS, on), side, eo(u));
        let pose = Pose::new(throw.at(u), way, SIZE).nosed(lerp(0.75, -0.12, u));
        return Host {
            pose,
            seal: from.seal.to(flat, eo(seg(u, 0.0, 0.3))),
            ..from
        };
    }
    // (it lies there pressed flat for a moment, hops off, and is gone through the ice)
    let ground = beside(s, on, to + dmath::PI);
    let hop = seg(b, OFF - 0.12, OFF + 0.3);
    let dives = ei(seg(b, OFF + 0.3, OFF + 0.72));
    let pressed = 1.0 - 0.45 * (1.0 - spring(seg(b, 0.0, 0.34)));
    let at = Throw::new(up(on, 24.0), up(ground, 0.0), 46.0).at(hop);
    let way = turned(side, angle(on, ground), eo(hop));
    Host {
        pose: Pose::new(at, way, SIZE)
            .pressed(pressed)
            .raised(-150.0 * dives)
            .nosed(-1.1 * dives),
        seal: flat.to(
            Seal {
                glad: true,
                ..Seal::SLIDES
            },
            hop,
        ),
        out: 1.0 - dives,
        ..from
    }
}

/// A place on the floor beside `q`, toward `way` if there is one.
fn beside(s: &Scene, q: (f64, f64), way: f64) -> (f64, f64) {
    let ways = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, dmath::PI];
    let all = ways.iter().map(|w| polar(q, way + w, 118.0));
    all.clone().find(|&p| s.geo.holds(p)).unwrap_or(q)
}

/// One flap of the envelope round `on`, a piece of the floor beside it, `by` folded over; or paper, where there is no floor.
fn flap(fx: &mut Fx, s: &Scene, on: (f64, f64), i: usize, by: f64) {
    let way = i as f64 * dmath::PI / 2.0;
    let edge = polar(on, way, Geo::SQ / 2.0);
    let side = |d: f64| polar(edge, way + dmath::PI / 2.0, d);
    let (a, z, tip) = (side(-49.0), side(49.0), polar(edge, way, FLAP));
    if s.geo.holds(polar(edge, way, 20.0)) {
        let there = 1.0 - seg(by, 0.0, 0.05);
        if there < 1.0 {
            let mut pen = fx.floor();
            pen.poly(&[a, z, tip], INK, 1.0);
            let inner = [a, z, tip].map(|p| along(p, polar(edge, way, 0.33 * FLAP), 0.12));
            pen.poly(&inner, [72.0, 52.0, 58.0], 1.0);
        }
        Plate::cut(s, &[a, z, tip])
            .hinged(up(edge, 0.0), way, by)
            .thick(7.0)
            .lined(PAPER.1)
            .draw(fx);
    } else if by > 0.02 {
        let pose = Pose::new(up(edge, 0.0), way, 1.0).nosed(by);
        let mut cut = Cut::new();
        cut.part(5.0)
            .sheet(&pose, &[(0.0, -49.0, 0.0), (FLAP, 0.0, 0.0), (0.0, 49.0, 0.0)], PAPER);
        cut.draw(fx, pose.at((0.4 * FLAP, 0.0, 0.0)), None);
    }
}

fn sealed(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((on, _)) = envelope(s, p) else { return };
    let (foot, seed) = (s.foot(p.who), p.sn);
    surfaces(fx, s, s.at(p.from), b, COMES, seed);
    // the floor folds over the enemy, flap by flap
    if b < 0.0 {
        let pressed = ei(seg(b, -0.1, 0.0));
        for (at, flaps) in FOLDS.into_iter().filter(|f| b > f.0 - 0.05) {
            let over = spring(seg(b, at - 0.05, at + 0.75));
            for &i in flaps {
                flap(fx, s, on, i, lerp(LEANS * over, 3.0, pressed));
            }
        }
    }
    for (at, flaps) in FOLDS {
        let Some(u) = after(b, at + 0.3, 0.6) else { continue };
        for &i in flaps {
            let edge = polar(on, i as f64 * dmath::PI / 2.0, 50.0);
            fx.dust(edge, 56.0, u, u64::from(seed) + i as u64);
        }
    }
    // a blob of wax falls on its tip
    let blob = seg(b, -0.62, -0.3);
    if blob > 0.0 && b < 0.0 {
        let (h, big) = (
            lerp(230.0, 86.0, ei(blob)),
            if blob < 1.0 { 0.7 } else { spring(seg(b, -0.3, -0.05)) },
        );
        let mut t = Tool::sized(Place::facing((on.0, on.1 + 6.0, h + 6.0), 0.0), big);
        t.oval((0.0, 0.0), 24.0, lerp(30.0, 15.0, seg(b, -0.34, -0.26)), WAX[1]);
        t.oval((-7.0, 4.0), 8.0, 5.0, WAX[2]).flat();
        fx.tool(t);
    }
    // the seal
    let host = flops(s, p, b, on);
    let o = host.pose.at((0.0, 0.0, 0.0));
    if b < LEAPS {
        host.draw(fx, foot);
    } else {
        if b >= 0.0 {
            hole(
                fx,
                s,
                beside(s, on, angle(s.at(p.at), on) + dmath::PI),
                50.0,
                there(b, OFF, OFF + 1.1, 0.2),
                seed + 4,
            );
        }
        host.seal.draw(fx, &host.pose, moved(o, (0.0, 40.0, 40.0)), Some(0.0));
    }
    if let Some(u) = after(b, OFF + 0.45, 0.7) {
        let at = beside(s, on, angle(s.at(p.at), on) + dmath::PI);
        fx.splash(up(at, 6.0), u * 0.7 * s.beat, 0.45, 11, 260.0, ICE, u64::from(seed) + 5);
    }
    if let Some(u) = after(b, LEAPS, 0.5) {
        fx.dust(foot, 60.0, u, u64::from(seed) + 6);
    }
    // SPLAT
    if let Some(u) = after(b, 0.0, 1.0) {
        let (at, age) = (up(on, 30.0), b * s.beat);
        fx.blow(behind(at, 18.0), None, WAX[1], 1.5, age, seed.into());
        fx.splash(at, age, 0.6, 18, 400.0, WAX[1], u64::from(seed) + 7);
        let wax = lerp(0.8, 1.0, spring(seg(b, 0.0, 0.2))) * (1.0 - ei(seg(b, 0.22, 0.42)));
        splat(
            fx,
            up(on, 20.0),
            128.0 * wax,
            seed,
            moved(up(on, 0.0), (0.0, 26.0, 26.0)),
        );
        fx.shock(on, 140.0, seg(u, 0.0, 0.5), WAX[2]);
        if p.told("letter").is_none() && u < 0.5 {
            // (whoever was in it is out of the fight, and out of it)
            scraps(fx, up(on, 40.0), 2.0 * u, seed);
        }
    }
}

/// Scraps of paper that burst out of `at`.
fn scraps(fx: &mut Fx, at: P3, u: f64, seed: u32) {
    for i in 0..11u32 {
        let d = |k: u64| dice(seed + 31 * i, k);
        let a = (f64::from(i) + d(1)) * dmath::TAU / 11.0;
        let far = eo(u) * (70.0 + 90.0 * d(2));
        let h = at.2 + (90.0 + 70.0 * d(3)) * eo(u) - 190.0 * u * u;
        let p = up(polar((at.0, at.1), a, far), h.max(6.0));
        let size = 1.0 - ei(seg(u, 0.6, 1.0));
        let place = Place::facing(p, 5.0 * u * (d(4) - 0.5) + 6.0 * d(5)).turned(0.8 * wave(1.5 * u + d(6)));
        let mut t = Tool::sized(place, size.max(0.01));
        let (w, h) = (15.0 + 9.0 * d(7), 11.0 + 5.0 * d(8));
        t.slab(
            &[(-w, -h), (w, -0.7 * h), (0.8 * w, h), (0.1 * w, 0.6 * h), (-0.9 * w, h)],
            PAPER.0,
        )
        .flat();
        fx.tool(t);
    }
}

/// Whoever is in it gets tucked in, and its ball drops off the nose of the seal that jumps.
fn folded(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((on, foe)) = envelope(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        if b < LEAPS {
            return Body::up(flops(s, p, b, on).lifts);
        }
        let high = flops(s, p, LEAPS - 1e-6, on).lifts;
        let (down, again) = (seg(b, LEAPS, LEAPS + 0.42), seg(b, LEAPS + 0.42, LEAPS + 0.8));
        return Body::up(high * (1.0 - down * down) + 22.0 * bump(again));
    }
    if who != foe || b >= 0.0 {
        return Body::SAME;
    }
    let tucked = eo(seg(b, -2.0, -0.8));
    Body {
        by: (3.0 * wave(3.0 * b) * seg(b, -3.0, -2.6), 0.0, 0.0),
        roll: 10.0 * wave(1.5 * b) * seg(b, -3.0, -2.6),
        scale: lerp(1.0, 0.74, tucked),
        bar: 1.0 - seg(b, -1.0, -0.7),
        ring: 1.0 - tucked,
        ..Body::SAME
    }
}

/// When the letter flies off and is out of the picture, and when it comes back and is there. (There is little time if the one
/// in it is the next to play.)
fn post(it: &Stay) -> [f64; 4] {
    if it.goes < 2.2 {
        [0.26, 0.6, it.goes - 0.44, it.goes - 0.12]
    } else {
        [0.5, 1.15, it.goes - 1.1, it.goes - 0.35]
    }
}

/// How it lies in the air at beat `b`. None while it is out of the picture.
fn flies(s: &Scene, it: &Stay, b: f64) -> Option<Pose> {
    let [off, gone, back, there] = post(it);
    let (from, to) = (s.at(it.came.sq[0]), lands(s, it));
    let middle = 0.5 * (s.geo.x0 + s.geo.x1());
    let out = |x: f64| {
        if x < middle {
            s.geo.x0 - 330.0
        } else {
            s.geo.x1() + 330.0
        }
    };
    // (its page toward the viewer)
    let shown = |at: P3, k: f64, roll: f64| Pose::new(at, 0.0, 1.0).rolled(0.785 * k).turned(roll);
    if b < off {
        let shakes = seg(b, off - 0.15, off) * wave(6.0 * b);
        return Some(shown(up(from, 0.0), 0.0, 0.06 * shakes));
    }
    if b < gone {
        let u = seg(b, off, gone);
        let at = (lerp(from.0, out(from.0), ei(ei(u))), from.1 - 30.0 * u, 110.0 * eo(u));
        let lean = if out(from.0) < middle { 0.5 } else { -0.5 };
        return Some(shown(at, eo(seg(u, 0.0, 0.4)), lean * eo(u)));
    }
    if b <= back || b >= it.goes {
        return None;
    }
    let (comes, shakes) = (eo(seg(b, back, there)), seg(b, there, it.goes));
    let stops = hovers(s, to);
    let at = (
        lerp(out(to.0), stops.0, comes) + 6.0 * shakes * wave(5.0 * b),
        stops.1,
        stops.2 + 60.0 * (1.0 - comes),
    );
    Some(shown(at, 1.0, 0.35 * (1.0 - comes) + 0.12 * shakes * wave(4.0 * b)))
}

/// Where it falls out.
fn lands(s: &Scene, it: &Stay) -> (f64, f64) {
    let fell = it.all("falls").next().and_then(|t| t.sq.first());
    s.at(*fell.unwrap_or(&it.came.sq[1]))
}

/// Where the letter stops over `to`: as high as there is room for, and all of it in the picture.
fn hovers(s: &Scene, to: (f64, f64)) -> P3 {
    let high = 124.0_f64.min(headroom(s, up(to, 0.0)) - 40.0).max(40.0);
    (to.0.clamp(s.geo.x0 + 76.0, s.geo.x1() - 76.0), to.1, high)
}

fn posted(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let [off, gone, back, there] = post(it);
    let to = lands(s, it);
    if let Some(pose) = flies(s, it, b) {
        let o = pose.at((0.0, 0.0, 0.0));
        letter(
            fx,
            &pose,
            0.75 + 0.25 * wave(2.0 * b).abs(),
            b > gone,
            moved(o, (0.0, 16.0, 16.0)),
        );
        let fast = seg(b, off + 0.1, off + 0.2) * (1.0 - seg(b, 0.5 * (back + there), there));
        if fast > 0.0 {
            let toward = if b < gone { it.came.sq[0] } else { it.came.sq[1] };
            let away = if (b < gone) == (o.0 < s.at(toward).0) {
                dmath::PI
            } else {
                0.0
            };
            fx.streaks(o, away, 190.0, 80.0, SNOW, 0.7 * fast);
        }
    }
    // the place it comes down on
    let near = seg(b, back, there) * (1.0 - seg(b, it.goes, it.goes + 0.3));
    if near > 0.0 {
        fx.floor().ring(to, 46.0 * near, 6.0, PAPER.0, 0.9);
    }
    if let Some(u) = after(b, it.goes, 1.0) {
        // it tears open
        let at = hovers(s, to);
        scraps(fx, at, u, it.id);
        fx.star(at, 86.0, PAPER.0, u * s.beat, it.id.into());
        if let Some(v) = after(b, it.goes + 0.34, 0.6) {
            fx.dust(to, 74.0, v, u64::from(it.id) + 1);
            fx.shock(to, 90.0, v, SNOW);
        }
    }
}

/// Whoever is in the letter: not to be seen, and then it falls out of it.
fn in_the_letter(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if b < it.goes {
        return Body::HIDDEN;
    }
    let u = seg(b, it.goes, it.goes + 0.34);
    let (from, now) = (hovers(s, lands(s, it)), s.foot(who));
    let k = 1.0 - u;
    Body {
        by: (
            k * (from.0 - now.0),
            k * (from.1 - now.1),
            (from.2 - MID).max(0.0) * (1.0 - u * u),
        ),
        roll: 200.0 * k * k,
        ..Body::SAME
    }
}

// ---- ORCA-STRA

/// When the fin starts its round, and when it goes under.
const ROUND: (f64, f64) = (-3.1, -0.3);
/// How big the orca is, how far out of the floor its nose is at the most, and how wide its hole is.
const ORCA: f64 = 0.95;
const STANDS: f64 = 205.0;
const BURST: f64 = 80.0;
/// When it starts to come up, when it tosses whoever is on its nose, and when it is under again.
const RISES: f64 = -0.12;
const TOSS: f64 = 0.42;
const UNDER: f64 = 1.0;
/// When the seal has given it a fish, and when they are all gone.
const PAYS: [f64; 3] = [-2.55, -1.75, -0.95];
const PAID: f64 = 1.7;

/// Round whom it comes up, and who that is.
fn victim(s: &Scene, p: &Played) -> Option<((f64, f64), usize)> {
    let t = p.told("orca")?;
    Some((s.at(*t.sq.first()?), *t.who.first()?))
}

/// The ring it saws round `mid`, three squares by three with round corners: the point `u` of the way along it, and the way
/// there. It starts at its left side.
fn sawn(mid: (f64, f64), u: f64) -> ((f64, f64), f64) {
    const HALF: f64 = 138.0;
    const R: f64 = 84.0;
    let (line, arc) = (2.0 * (HALF - R), R * dmath::PI / 2.0);
    let go = (4.0 * u + 0.5 * line / (line + arc)).rem_euclid(4.0);
    let (side, left) = (go.floor(), (go - go.floor()) * (line + arc));
    let way = (side - 1.0) * dmath::PI / 2.0;
    let (d, r) = ((dmath::cos(way), dmath::sin(way)), (-dmath::sin(way), dmath::cos(way)));
    let from = |a: f64, b: f64| (mid.0 + a * d.0 + b * r.0, mid.1 + a * d.1 + b * r.1);
    if left < line {
        return (from(left + R - HALF, -HALF), way);
    }
    let a = (left - line) / R;
    let p = from(HALF - R + R * dmath::sin(a), R - HALF - R * dmath::cos(a));
    (p, way + a)
}

/// The orca out of its hole round `mid` at beat `b`: its nose up and its side to the viewer, bent over to the side that it
/// tosses `foe` to. And the middle of a ball on its nose.
fn breach(s: &Scene, p: &Played, mid: (f64, f64), foe: usize, b: f64) -> (Pose, P3) {
    /// How far it leans away from the viewer, so that one sees how long it is.
    const BACK: f64 = 0.45;
    // (where there is little room under the ribbon it lies over more, and less of it is out)
    let room = seg(headroom(s, up(mid, 0.0)), 120.0, 300.0);
    let to = s.foot_at(foe, p.one + 1.3 * s.beat).0 - mid.0;
    let side = if to.abs() > 30.0 {
        to
    } else {
        0.5 * (s.geo.x0 + s.geo.x1()) - mid.0
    };
    let side = if side < 0.0 { -1.0 } else { 1.0 };
    let rises = eo(seg(b, RISES, 0.08));
    let sinks = ei(seg(b, TOSS + 0.12, UNDER));
    let throws = 0.34 * (bump(seg(b, TOSS - 0.06, TOSS + 0.3)) - 0.6 * bump(seg(b, TOSS - 0.26, TOSS)));
    let lean = lerp(0.8, 0.46, room) * lerp(0.3, 1.0, rises) + 0.03 * wave(b) + throws + 0.45 * sinks;
    let out = lerp(0.72, 1.0, room) * STANDS * (rises - sinks) - 90.0 * (1.0 - rises + sinks);
    let way = if side < 0.0 { dmath::PI } else { 0.0 };
    let pose = Pose::new((0.0, 0.0, 0.0), way, ORCA)
        .nosed(dmath::PI / 2.0 - lean)
        .turned(-BACK * side)
        .rolled(-0.28 * side);
    let nose = pose.way(orca::NOSE);
    let long = (nose.0 * nose.0 + nose.1 * nose.1 + nose.2 * nose.2).sqrt();
    let tip = |d: f64| (nose.0 / long * d, nose.1 / long * d, nose.2 / long * d);
    let pose = pose.placed(moved(up(mid, 0.0), tip(out - long)));
    (pose, moved(up(mid, 0.0), tip(out + MID - 6.0)))
}

/// The seal that pays for it.
fn pays(s: &Scene, p: &Played, b: f64, mid: (f64, f64)) -> Host {
    let at = s.at(p.at);
    let way = turned(looks(s, p, b, mid), from_the_side(angle(at, mid)), seg(b, -1.5, -1.15));
    let (calm, out) = calm(p, b, PAID);
    let gives = PAYS
        .iter()
        .map(|&t| there(b, t - 0.45, t - 0.1, 0.1))
        .fold(0.0, f64::max);
    let cheers = there(b, 0.05, 1.1, 0.15);
    let seal = Seal {
        mouth: gives.max(cheers),
        arms: lerp(calm.arms, 1.4 + 0.6 * wave(2.0 * b), cheers),
        glad: b > 0.5,
        ..calm
    };
    Host::new(s, p, way, seal, out)
}

fn orca_stra(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((mid, foe)) = victim(s, p) else { return };
    let (foot, seed) = (s.foot(p.who), p.sn);
    // the light goes cold
    let cold = there(b, -3.5, 1.7, 0.6);
    fx.lamps().fill([26.0, 78.0, 160.0], 0.8 * cold);
    let (x, y) = (s.geo.x0, s.geo.front() - s.geo.depth());
    fx.floor().rect(x, y, s.geo.x1() - x, s.geo.depth(), DEEP, 0.42 * cold);
    // the seal, and its fish
    surfaces(fx, s, s.at(p.from), b, COMES, seed);
    hole(
        fx,
        s,
        foot,
        54.0,
        there(b, PAID - TAKES - 0.2, PAID + 0.3, 0.2),
        seed + 1,
    );
    let host = pays(s, p, b, mid);
    host.draw(fx, foot);
    let heap = plate(s, s.at(p.at), mid);
    let head = if heap.0 < mid.0 { 1.0 } else { -1.0 };
    for (i, &t) in PAYS.iter().enumerate() {
        let n = i as f64;
        let lies = (heap.0 + 9.0 * (n - 1.0), heap.1 + 34.0 * (n - 1.0), 13.0);
        let (goes, lands) = (UNDER + 0.05 + 0.12 * n, t + 0.3);
        if b < t || b > goes + 0.4 {
            continue;
        }
        // (thrown there, side by side, and at last off they go after the orca)
        let still = (head, 0.12 * (n - 1.0), 0.0);
        let from = pays(s, p, t, mid);
        let throw = Throw::new(from.seal.mouth(&from.pose), lies, 46.0);
        let leaps = Throw::new(lies, up(mid, -10.0), 70.0);
        let (u, v) = (seg(b, t, lands), seg(b, goes, goes + 0.4));
        let flops = 11.0 * hop((b + 0.2 * n).rem_euclid(1.0), 0.0, 0.3);
        let (at, dir) = match () {
            _ if u < 1.0 => (throw.at(u), throw.way(u)),
            _ if v > 0.0 => (leaps.at(v), leaps.way(v)),
            _ => (moved(lies, (0.0, 0.0, flops)), still),
        };
        fish(fx, at, dir, 1.1 * (1.0 - 0.5 * ei(v)), wave(2.0 * b + 0.3 * n), 12.0);
    }
    // the fin saws its ring
    let run = seg(b, ROUND.0, ROUND.1);
    let fades = 1.0 - seg(b, 0.1, 0.8);
    if run > 0.0 && fades > 0.0 {
        const N: usize = 44;
        let on = |u: f64| Some(sawn(mid, u).0).filter(|&p| s.geo.holds(p));
        let cut: Vec<_> = (0..N)
            .map(|i| (i as f64 / N as f64, (i + 1) as f64 / N as f64))
            .take_while(|e| e.0 < run)
            .filter_map(|(a, z)| Some((on(a)?, on(z.min(run))?)))
            .collect();
        let mut pen = fx.floor();
        for (wide, col, a) in [(17.0, INK, 0.75), (11.0, SNOW, 1.0), (4.0, FROZEN, 1.0)] {
            for &(p, q) in &cut {
                pen.line(p, q, wide * fades, col, a * fades);
            }
        }
    }
    for i in 0..13u32 {
        let t = lerp(ROUND.0, ROUND.1, f64::from(i) / 13.0);
        let (Some(u), at) = (after(b, t, 0.7), sawn(mid, f64::from(i) / 13.0)) else {
            continue;
        };
        if s.geo.holds(at.0) {
            let out = angle(mid, at.0);
            fx.chips(
                up(at.0, 4.0),
                Some(out),
                u * 0.7 * s.beat,
                0.5,
                4,
                210.0,
                SNOW,
                u64::from(seed * 13 + i),
            );
        }
    }
    if b < ROUND.1 + 0.25 {
        let near = (0..=8)
            .filter(|&i| s.geo.holds(sawn(mid, run + 0.008 * (f64::from(i) - 4.0)).0))
            .count();
        let under = ei(seg(b, ROUND.1 - 0.05, ROUND.1 + 0.25)).max(1.0 - eo(seg(b, ROUND.0 - 0.3, ROUND.0 + 0.1)));
        let k = (near as f64 / 9.0) * (1.0 - under);
        let (at, way) = sawn(mid, run);
        if k > 0.02 {
            // (it always shows some of its side: from behind it is only a stick)
            let side = lerp(1.0, -1.0, seg(run, 0.46, 0.54)) * dmath::cos(way).abs().max(0.6);
            let way = dmath::atan2(dmath::sin(way), side);
            let pose = Pose::new(up(at, -128.0 * (1.0 - k)), way + 0.12 * wave(1.5 * b), 0.98);
            fin(fx, &pose, up(at, 0.0), Some(0.0));
            for side in [-1.0, 1.0] {
                let back = polar(polar(at, way + dmath::PI, 62.0), way + side * dmath::PI / 2.0, 26.0);
                fx.floor().line(polar(at, way, 34.0), back, 7.0 * k, SNOW, 0.9);
            }
        }
    }
    // up it comes
    if p.told("water").is_none() {
        hole(fx, s, mid, BURST, there(b, RISES, 1.9, 0.12), seed + 2);
    }
    if b > RISES && b < UNDER {
        let (pose, _) = breach(s, p, mid, foe, b);
        // (it grins, and shows its teeth as it tosses)
        let jaw = 0.4 * seg(b, -0.05, 0.05) + 0.6 * there(b, TOSS - 0.1, 0.95, 0.1);
        orca(
            fx,
            &pose,
            jaw,
            0.25 + 0.3 * wave(1.5 * b),
            moved(up(mid, 0.0), (0.0, 14.0, 14.0)),
            Some(0.0),
        );
        foam(fx, mid, 56.0, there(b, RISES - 0.04, UNDER + 0.1, 0.08), b, seed);
    }
    crown(
        fx,
        s,
        mid,
        BURST + 6.0,
        eo(seg(b, -0.06, 0.1)) * (1.0 - ei(seg(b, 0.5, 0.95))),
        seed,
    );
    if let Some(u) = after(b, 0.0, 1.0) {
        let age = b * s.beat;
        fx.blow(behind(up(mid, 80.0), 40.0), None, ICE, 2.2, age, seed.into());
        fx.splash(up(mid, 14.0), age, 0.8, 26, 560.0, ICE, u64::from(seed) + 3);
        fx.chips(up(mid, 14.0), None, age, 0.8, 16, 480.0, SNOW, u64::from(seed) + 4);
        fx.shock(mid, 190.0, seg(u, 0.0, 0.55), SNOW);
        fx.flash(up(mid, 60.0), ICE, 1.0, 260.0, age);
    }
    if let Some(u) = after(b, UNDER - 0.15, 0.7) {
        fx.splash(
            up(mid, 8.0),
            u * 0.7 * s.beat,
            0.55,
            15,
            320.0,
            ICE,
            u64::from(seed) + 5,
        );
    }
    // its tail says goodbye
    let bye = there(b, UNDER + 0.02, UNDER + 0.8, 0.22);
    if bye > 0.0 {
        let pose = Pose::new(up(mid, -118.0 * (1.0 - eo(bye))), dmath::PI / 2.0, 0.86);
        tail(
            fx,
            &pose,
            0.45 + 0.35 * wave(1.6 * (b - UNDER)),
            moved(up(mid, 0.0), (0.0, 6.0, 6.0)),
            Some(0.0),
        );
    }
}

/// Where the seal lays its fish down for the orca, near the ring round `mid`: before the ball at `me` rather than behind it.
fn plate(s: &Scene, me: (f64, f64), mid: (f64, f64)) -> (f64, f64) {
    let to = angle(mid, me);
    let all = [0.0, 0.55, -0.55, 1.1, -1.1, 1.7, -1.7].map(|w| polar(mid, to + w, 184.0));
    let free = |p: &&(f64, f64)| {
        let corners = [(-26.0, -46.0), (26.0, -46.0), (-26.0, 46.0), (26.0, 46.0)];
        corners.iter().all(|c| s.geo.holds((p.0 + c.0, p.1 + c.1))) && dist(**p, me) > 92.0
    };
    let first = all.iter().filter(free).max_by(|a, b| a.1.total_cmp(&b.1));
    first.copied().unwrap_or(beside(s, me, to))
}

/// Its ball on the seal's nose; whoever is in the ring shivers, and is on the orca's nose until that tosses it.
fn tossed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((mid, foe)) = victim(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        return Body::up(pays(s, p, b, mid).lifts);
    }
    if who != foe {
        return Body::SAME;
    }
    if b < RISES {
        let cold = seg(b, -2.6, -0.6) * (1.0 - seg(b, RISES - 0.1, RISES));
        return Body {
            by: (3.4 * cold * wave(7.0 * b), 0.0, 0.0),
            ..Body::SAME
        };
    }
    let (now, k) = (s.mid(who), 1.0 - ei(seg(b, TOSS, TOSS + 0.34)));
    let on = breach(s, p, mid, who, b).1;
    Body {
        by: (k * (on.0 - now.0), k * (on.1 - now.1), k * (on.2.max(MID) - now.2)),
        roll: 16.0 * wave(1.6 * b) * k + 360.0 * eo(seg(b, TOSS, 1.1)),
        ..Body::SAME
    }
}

/// The hole that is left: dark water, and a small fin that goes round in it.
fn water(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let at = s.at(it.came.sq[0]);
    let (out, wide) = (it.out(b, 0.8), lerp(BURST, 38.0, eo(seg(b, 1.6, 2.1))));
    let k = eo(seg(b, -0.02, 0.08)) * (1.0 - ei(out));
    hole(fx, s, at, wide, k, it.id + 6);
    if b < 2.1 || k < 0.05 {
        return;
    }
    // (rings on it, one a beat)
    let u = b.rem_euclid(1.0);
    fx.floor().ring(at, 30.0 * u, 3.5 * (1.0 - u), ICE, 0.7 * k * (1.0 - u));
    // (it swims there to and fro, and goes under where it turns)
    let u = (0.25 * b).rem_euclid(1.0);
    let (go, way) = if u < 0.5 {
        (2.0 * u, 0.0)
    } else {
        (2.0 - 2.0 * u, dmath::PI)
    };
    let foot = (at.0 + lerp(-17.0, 17.0, go), at.1 + if way == 0.0 { 5.0 } else { -5.0 });
    let turns = eo(seg(go, 0.0, 0.18)) * (1.0 - ei(seg(go, 0.82, 1.0)));
    let up_there = turns * eo(seg(b, 2.1, 2.6)) * (1.0 - seg(out, 0.0, 0.4));
    let pose = Pose::new(up(foot, -46.0 * (1.0 - up_there)), way, 0.36);
    if up_there > 0.02 {
        fin(fx, &pose, up(foot, 0.0), Some(0.0));
    }
}
