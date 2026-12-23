//! The waves: the specials that roll over the whole stage from the mover to the far edge and strike one after the other.
//! They travel alike ([`Wave`]), and each is the thing its name says: a curtain of light, a rank of marching bells, a wall of
//! fire, a river. Two of them run right across the stage in their mover's row and the ones beside it, an elephant on heaving
//! planks and a drum roll; and one is a waterspout that runs at a single fighter. Which one is told by the name of the special
//! that fired ([`super::powers::Fired`]), so a copy of it looks like the one it copied.

use bf_core::dmath;

use super::air::{Air, Band, Finish, Form, P3, Part, What};
use super::cue::{Dir, Ways as _};
use super::fx::{DUST, Fx, MID, Place, Tool, WHITE, angle, bump, dist, ei, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::lines::{fire, room};
use super::pen::{INK, hex, mix};
use super::powers::{Play, Scene, Strike};
use super::skin::{Laid, Skin};
use super::sweeps::{Tones, file, surge, tones};
use crate::bold::px::rnd;
use crate::camera::V3;

/// How long before its strike a wave rises.
const LEAD: f64 = 0.55;
/// How long a wave takes from the first one it hits to the far end of the stage, in beats.
const ROLLS: f64 = 0.83;

/// How long a wave takes over one square, in beats, when the first one it hits stands `first` squares from its mover and the
/// last square it rolls over is the `end`-th.
pub(super) fn rolls(end: f64, first: f64) -> f64 {
    ROLLS / (end.max(1.0) - first + 0.7).max(1.0)
}

/// A wave at one moment: where its front is and how high it stands.
struct Wave {
    /// Its front's distance from the mover, floor units, along the stage's side it runs beside.
    gone: f64,
    /// The far edge's distance from the mover, that of the edge behind the mover, and how far behind the mover it starts.
    far: f64,
    back: f64,
    start: f64,
    /// How wide it is across the way, and where that starts.
    side: f64,
    from: f64,
    /// The stage's own two edges across the way, and how far to the side it goes as it goes on: as far as forward, or not at
    /// all.
    over: (f64, f64),
    drift: f64,
    /// The mover's place along the way, the way's sign and whether it goes toward the camera or away from it.
    mine: f64,
    sign: f64,
    across: bool,
    /// Whether it goes away from the camera.
    away: bool,
    /// How much of its height stands, 0 to 1.
    rise: f64,
    /// Seconds after the strike, how long it then rolls to the far edge, and the picture's time.
    age: f64,
    run: f64,
    t: f64,
    /// The way it goes, as an angle and a step over the floor.
    ang: f64,
    way: (f64, f64),
    /// The mover's lane (its place across the way, from 0 to `side`), and those of everyone who stands before it at the
    /// strike.
    lane: f64,
    lanes: Vec<f64>,
}

impl Wave {
    fn new(scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) -> Wave {
        // (over the whole stage it goes straight, also when it finds nobody)
        let d = match p.facing {
            d if !p.row.is_empty() || !d.slant() => d,
            d if d.dc() > 0 => Dir::E,
            _ => Dir::W,
        };
        let across = d.dc() == 0;
        let g = scene.geo;
        let (wide, deep) = ((g.x0, g.x1()), (g.y0, g.front()));
        let (along, over) = if across { (deep, wide) } else { (wide, deep) };
        let sign = f64::from(if across { d.dr() } else { d.dc() });
        let drift = if d.slant() { f64::from(d.dr()) } else { 0.0 };
        let me = scene.at(s.from);
        let (mine, lane) = if across { (me.1, me.0) } else { me };
        let on = |q: (f64, f64)| ((if across { q.1 } else { q.0 }) - mine) * sign;
        // (where it stands across the way when the wave gets there)
        let beside = |q: (f64, f64)| (if across { q.0 } else { q.1 }) - drift * on(q);
        let (ahead, behind) = if sign > 0.0 {
            (along.1 - mine, mine - along.0)
        } else {
            (mine - along.0, along.1 - mine)
        };
        // the whole stage, or the squares of its rows
        const HALF: f64 = Geo::SQ / 2.0;
        let (mut far, mut start, mut band) = (ahead.max(1.0), 0.0, over);
        if !p.row.is_empty() {
            let row = || p.row.iter().map(|&q| scene.at(q));
            let most = |a: f64, b: f64| a.max(b);
            far = row().map(on).fold(0.0, most) + HALF;
            start = row().map(|q| -on(q)).fold(0.0, most) + HALF;
            band = (
                row().map(beside).fold(lane, f64::min) - HALF,
                row().map(beside).fold(lane, f64::max) + HALF,
            );
        }
        // as it strikes, its foot is at the first one it moves; going away from the camera it has just rolled over that one,
        // so it does not hide it
        let away = across && sign < 0.0;
        let first = (p.strikes.iter().flat_map(|s| &s.hits))
            .map(|h| on(scene.at(h.at)))
            .fold(f64::INFINITY, f64::min);
        let first = if first.is_finite() { first } else { 0.5 * far };
        // (somebody it hits stands behind the mover: it comes from the edge there)
        if p.row.is_empty() && first < 0.0 {
            start = behind;
        }
        let meet = (first + if away { 70.0 } else { -72.0 }).clamp(10.0 - start, far.max(20.0));
        let stop = if away { far - 26.0 } else { far + 30.0 };
        // (as fast as the hits it brings come one after the other)
        let square = p.beat * rolls(far / Geo::SQ - 0.5, first / Geo::SQ);
        let run = ((stop - meet) / Geo::SQ * square).clamp(0.2, 0.56);
        let gone = if age < 0.0 {
            let rises = if start > 0.0 { 20.0 - start } else { 74.0 };
            lerp(rises.min(meet), meet, dmath::pow(seg(age, -LEAD, 0.0), 1.3))
        } else {
            lerp(meet, stop, seg(age, 0.0, run))
        };
        Wave {
            gone,
            far,
            back: behind,
            start,
            side: band.1 - band.0,
            from: band.0,
            over,
            drift,
            mine,
            sign,
            across,
            away,
            // up out of the boards, and down over the edge
            rise: eo(seg(age, -LEAD, -0.2)) * (1.0 - ei(seg(age, run - 0.06, run + 0.16))),
            age,
            run,
            t,
            ang: scene.ang(d),
            way: if across { (0.0, sign) } else { (sign, 0.0) },
            lane: lane - band.0,
            lanes: (0..scene.colors.len())
                .filter(|&f| f != p.who)
                .filter_map(|f| scene.fighters.ball3(f, s.t))
                .map(|(at, _)| (at.0, at.1))
                .filter(|&q| on(q) > -start)
                .map(|q| beside(q) - band.0)
                .collect(),
        }
    }

    /// The same one rolling back again from the far edge to where it came from, once it is there.
    fn again(&self) -> Option<Wave> {
        const BACK: f64 = 0.5;
        let u = seg(self.age, self.run, self.run + BACK);
        (u > 0.0 && u < 1.0).then(|| Wave {
            gone: lerp(-self.far, self.start, u),
            far: self.start,
            back: self.far,
            start: self.far,
            sign: -self.sign,
            drift: -self.drift,
            away: self.across && self.sign > 0.0,
            rise: 0.75 * bump(u).sqrt(),
            ang: self.ang + dmath::PI,
            way: (-self.way.0, -self.way.1),
            lanes: self.lanes.clone(),
            ..*self
        })
    }

    /// Where lane `lane` runs when the wave is `f` along the way: no farther to the side than the stage goes.
    fn beside(&self, f: f64, lane: f64) -> f64 {
        let l = self.from + lane + self.drift * f;
        l.clamp(self.over.0.min(self.from), self.over.1.max(self.from + self.side))
    }

    /// Whether that lane is still on the stage there.
    fn inside(&self, f: f64, lane: f64) -> bool {
        let l = self.from + lane + self.drift * f;
        self.drift == 0.0 || (self.over.0..self.over.1).contains(&l)
    }

    /// The floor point `f` along the way from the mover, `lane` across it.
    fn point(&self, f: f64, lane: f64) -> (f64, f64) {
        let (q, lane) = (self.mine + self.sign * f, self.beside(f, lane));
        if self.across { (lane, q) } else { (q, lane) }
    }

    /// Two corners across from each other of a box over `f0..f1` along the way and `a..b` across it, square to the stage.
    fn corners(&self, (f0, f1): (f64, f64), (a, b): (f64, f64)) -> [(f64, f64); 2] {
        let f = (f0 + f1) / 2.0;
        [(f0, a), (f1, b)].map(|(at, lane)| {
            let (q, lane) = (self.mine + self.sign * at, self.beside(f, lane));
            if self.across { (lane, q) } else { (q, lane) }
        })
    }

    /// The corners of the boards from `f0` to `f1` along the way and `a` to `b` across it.
    fn quad(&self, f0: f64, f1: f64, a: f64, b: f64) -> [(f64, f64); 4] {
        [
            self.point(f0, a),
            self.point(f1, a),
            self.point(f1, b),
            self.point(f0, b),
        ]
    }

    /// How high a thing `h` high may stand: lower at the LED wall's foot, where it would hide the wall.
    fn tall(&self, h: f64) -> f64 {
        h * self.rise * if self.away { 0.8 } else { 1.0 }
    }

    /// What is left of what it leaves on the boards.
    fn left(&self) -> f64 {
        1.0 - seg(self.age, self.run + 0.08, self.run + 0.88)
    }

    /// `n` lanes over the whole width, the middle of each.
    fn rank(&self, n: u64) -> impl Iterator<Item = (u64, f64)> + use<> {
        let side = self.side;
        (0..n).map(move |i| (i, side * (i as f64 + 0.5) / n as f64))
    }

    /// The lane out of `n` farthest from the mover and everyone before it: the same all the way.
    fn free(&self, n: u64) -> f64 {
        let near = |l: f64| {
            (self.lanes.iter().chain([&self.lane]))
                .map(|q| (q - l).abs())
                .fold(f64::MAX, f64::min)
        };
        (self.rank(n).map(|(_, l)| l))
            .max_by(|a, b| near(*a).total_cmp(&near(*b)))
            .unwrap_or(self.lane)
    }
}

/// How far past the square `at` the front of the wave of `p` is, `age` after its strike `s`: below 0 it has yet to get there.
#[cfg(test)]
pub(super) fn past(scene: &Scene, p: &Play, s: &Strike, at: bf_dive::stage::Sq, age: f64) -> f64 {
    let w = Wave::new(scene, p, s, age, s.t + age);
    let q = scene.at(at);
    w.gone - (if w.across { q.1 } else { q.0 } - w.mine) * w.sign
}

/// Draws the wave named `name`; the mover's own colour is `own`.
#[allow(clippy::too_many_arguments)]
pub(super) fn wave(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, name: &str, own: V3, age: f64, t: f64) {
    if !(-LEAD..1.5).contains(&age) {
        return;
    }
    let w = &Wave::new(scene, p, s, age, t);
    let first = fx.out.air.len();
    match name {
        "PICCOLO" => curtain(fx, w),
        "COMPANY FRONT" => company(fx, w),
        "FLASHOVER" => flashover(fx, w),
        "STADIUM ECHO" => echo(fx, w, own),
        "ILL WIND" => gale(fx, w, own),
        "RIVER OF TUONELA" => river(fx, w),
        "BAG BURST" => bag_burst(fx, w),
        "SCREECH" => screech(fx, w, own),
        "THE ELEPHANT" => elephant(fx, w),
        "47 STRINGS" => harp(fx, w),
        "UKE-NADO" => nado(fx, scene, s, own, age, t),
        "BIG STRUM" => strum(fx, w),
        "DRUM ROLL" => drum_roll(fx, w),
        "WHITE NOISE" => noise(fx, w, own),
        _ => water(fx, w, &tones(own), 120.0),
    }
    // (it passes over everyone: whose side each is on still shows)
    for a in &mut fx.out.air[first..] {
        if let What::Body(parts) = &mut a.what {
            a.what = What::Passing(std::mem::take(parts));
        }
    }
}

// ---- what several of them share

/// The boards a wave has passed: darkened toward `col`, with streaks of `light` running after it.
fn wake(fx: &mut Fx, w: &Wave, col: V3, light: V3, k: f64) {
    let (dry, shown) = (w.left(), w.gone.min(w.far));
    if shown <= -w.start {
        return;
    }
    fx.floor().poly(
        &w.quad(-w.start, shown, 0.0, w.side),
        mix(INK, col, 0.25),
        0.42 * dry * k,
    );
    for i in 0..22u64 {
        let at = w.side * (i as f64 + rnd(51, i)) / 22.0;
        let (f1, long) = (
            lerp(-w.start, shown, 0.35 + 0.65 * rnd(53, i)),
            50.0 + 130.0 * rnd(57, i),
        );
        let half = 1.5 + 3.0 * rnd(59, i);
        fx.light().poly(
            &w.quad((f1 - long).max(-w.start), f1, at - half, at + half),
            if i % 3 == 0 { mix(light, WHITE, 0.4) } else { light },
            0.5 * dry * dry * k,
        );
    }
}

/// The light a wave throws on the boards before it and on who stands there.
fn before(fx: &mut Fx, w: &Wave, col: V3, k: f64) {
    if w.rise <= 0.03 {
        return;
    }
    for (long, a) in [(95.0, 0.10), (48.0, 0.16)] {
        fx.light().poly(
            &w.quad(w.gone, (w.gone + long).min(w.far), 0.0, w.side),
            col,
            a * w.rise * k,
        );
    }
    // (two wide ones: each light is worked out for the whole picture, and is most of what a wave costs)
    for (_, l) in w.rank(2) {
        fx.lit(up(w.point(w.gone + 60.0, l), 120.0), col, 1.35 * w.rise * k, 200.0);
    }
}

/// Dust rolling before a wave's foot, `size` big.
fn dust(fx: &mut Fx, w: &Wave, size: f64, n: u64, col: V3) {
    for (i, l) in w.rank(n) {
        let u = (w.t * 3.0 + rnd(67, i)).fract();
        if !w.inside(w.gone, l) {
            continue;
        }
        let q = w.point(w.gone + 30.0 + 34.0 * u, l + 20.0 * (rnd(68, i) - 0.5));
        fx.puff(up(q, 8.0 + 8.0 * u), size * w.rise, col, 0.1 + 0.85 * u, 400 + i);
    }
}

/// It breaks at the edge: sparks of `col` over it, and puffs.
fn breaks(fx: &mut Fx, w: &Wave, col: V3) {
    let since = w.age - (w.run - 0.08);
    if since <= 0.0 {
        return;
    }
    for (i, l) in w.rank(7) {
        if !w.inside(w.far, l) {
            continue;
        }
        let q = up(w.point(w.far - if w.away { 20.0 } else { 0.0 }, l), 40.0);
        let way = if w.away { w.ang + dmath::PI } else { w.ang };
        fx.embers(q, way, since, 0.6, 5, 380.0, col, 500 + i);
        fx.puff(q, 46.0, mix(DUST, col, 0.35), seg(since, 0.0, 0.56), 520 + i);
    }
}

/// A sheet standing in the wave: `n` stretches over the whole width, each cut of it `across` points; `at(i, j)` says how
/// far along the way, which lane and how high, `col(i, j)` a pane's colour (not finite: left open).
fn sheet(
    fx: &mut Fx,
    w: &Wave,
    (n, across): (usize, usize),
    at: impl Fn(usize, usize) -> P3,
    col: impl Fn(usize, usize) -> V3,
    a: f64,
) {
    let pts: Vec<P3> = (0..=n)
        .flat_map(|i| (0..across).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (f, l, h) = at(i, j);
            up(w.point(f, l), h.max(0.5))
        })
        .collect();
    let cols: Vec<V3> = (0..n)
        .flat_map(|i| (0..across - 1).map(move |j| (i, j)))
        .map(|(i, j)| col(i, j))
        .collect();
    let foot = pts[0].1;
    let skin = Skin {
        pts: pts.into(),
        across,
        cols: cols.into(),
        a,
        fade: 1.0,
        laid: Laid::default(),
    };
    if w.across {
        // (all of it is as near)
        fx.air((w.from + w.side / 2.0, foot, 0.0), What::Skin(skin, 0, n));
    } else {
        file(fx, &skin, 2);
    }
}

/// A block standing on the boards over `f0..f1` along the way and `l0..l1` across it, from `h0` up to `h1`: its top, its
/// front and what `on` puts on them; `nearer` sorts it that much nearer the camera (given the block's corners: x0, x1, y0, y1).
#[allow(clippy::too_many_arguments)]
fn block(
    fx: &mut Fx,
    w: &Wave,
    (f0, f1): (f64, f64),
    (l0, l1): (f64, f64),
    (h0, h1): (f64, f64),
    nearer: f64,
    top: V3,
    front: V3,
    on: impl Fn((f64, f64, f64, f64), &mut Vec<Part>),
) {
    let [a, b] = w.corners((f0, f1), (l0, l1));
    let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    // (nothing leaps out of a gap)
    if x1 - x0 < 2.0 || y1 - y0 < 2.0 || !fx.over_boards(((x0 + x1) / 2.0, (y0 + y1) / 2.0)) {
        return;
    }
    let mut parts = vec![
        part(
            [(x0, y1, h0), (x1, y1, h0), (x1, y1, h1), (x0, y1, h1)].into(),
            front,
            Finish::Plain,
        ),
        part(
            [(x0, y0, h1), (x1, y0, h1), (x1, y1, h1), (x0, y1, h1)].into(),
            top,
            Finish::Plain,
        ),
    ];
    on((x0, x1, y0, y1), &mut parts);
    fx.out.air.push(Air {
        at: ((x0 + x1) / 2.0, (y0 + y1) / 2.0 + nearer, h0),
        what: What::Body(parts),
    });
}

fn part(pts: Vec<P3>, col: V3, finish: Finish) -> Part {
    Part {
        form: Form::Poly(pts),
        col,
        finish,
    }
}

/// Whether a thing over `f0..f1` and `l0..l1` would stand in a ball.
fn in_ball(fx: &Fx, w: &Wave, f: (f64, f64), l: (f64, f64)) -> bool {
    let [a, b] = w.corners(f, l);
    let (x, y) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (hx, hy) = ((a.0 - b.0).abs() / 2.0, (a.1 - b.1).abs() / 2.0);
    (fx.clear.iter()).any(|&((bx, by), r)| (bx - x).abs() < hx + 0.75 * r && (by - y).abs() < hy + 0.6 * r)
}

/// The place of a thing that goes with the wave, its page's right the way it goes, seen from its side; toward the
/// camera or away from it, it faces the camera.
fn facing(w: &Wave, at: P3, roll: f64) -> (Place, f64) {
    let flip = if !w.across && w.sign < 0.0 { -1.0 } else { 1.0 };
    (Place::facing(at, roll * flip), flip)
}

// ---- PICCOLO

/// The shrillest note: a curtain of white-gold light, a rank of fine tall shafts with hard bright edges, high notes thrown
/// off it.
fn curtain(fx: &mut Fx, w: &Wave) {
    let gold = hex(0xffc834);
    wake(fx, w, gold, gold, 0.8);
    if w.rise <= 0.03 {
        return;
    }
    before(fx, w, hex(0xffe08a), 1.0);
    // shaft by shaft, close together in slow folds: gold at its rim, white hot in its middle, each of its own height
    // and never still
    let flick = (w.t * 24.0) as u64;
    let high = w.tall(196.0);
    let lean = 0.0;
    let layers = [
        (1.0, 1.0, hex(0xf0a030)),
        (0.78, 0.94, hex(0xffcf5c)),
        (0.58, 0.88, hex(0xffeeb4)),
        (0.34, 0.80, hex(0xfffdf4)),
    ];
    let shafts: Vec<(P3, f64, f64)> = (w.rank((w.side / 21.0).round() as u64))
        .map(|(i, l)| {
            let v = i as f64;
            let fold = 15.0 * dmath::sin(0.62 * v - 7.0 * w.t);
            // (tall ones and short ones by turns, in long swells)
            let tall =
                0.62 + 0.20 * dmath::sin(0.8 * v + 6.0 * w.t) + 0.20 * rnd(65, i) * (v % 2.0) + 0.08 * rnd(flick, i);
            (
                up(w.point(w.gone + fold, l), 1.0),
                high * tall,
                14.5 * (0.4 + 0.6 * w.rise),
            )
        })
        .collect();
    let shaft = |tool: &mut Tool, x: f64, tall: f64, r: f64, col: V3| {
        // (its foot swells where it stands on the boards)
        let pts = [
            (-1.25, -0.02),
            (-0.9, 0.08),
            (-0.78, 0.48),
            (0.0, 1.0),
            (0.78, 0.48),
            (0.9, 0.08),
            (1.25, -0.02),
        ];
        tool.slab(&pts.map(|(u, h)| (x + u * r, h * tall)), col).flat();
    };
    if w.across {
        // (as near one as the other: one curtain in one outline)
        let mid = up(w.point(w.gone, w.side / 2.0), 1.0);
        for half in shafts.chunks(shafts.len().div_ceil(2)) {
            let mut tool = Tool::new(Place::facing(mid, 0.0));
            for (k, h, col) in layers {
                for &(at, tall, r) in half {
                    shaft(&mut tool, at.0 - mid.0, tall * h, r * k, col);
                }
            }
            fx.tool(tool);
        }
    } else {
        for &(at, tall, r) in &shafts {
            let mut tool = Tool::new(Place::facing(at, 0.0));
            for (k, h, col) in layers {
                shaft(&mut tool, 0.0, tall * h, 1.35 * r * k, col);
            }
            fx.tool(tool);
        }
    }
    // the line it burns in the boards
    fx.light().poly(
        &w.quad((w.gone - 9.0).max(0.0), w.gone + 9.0, 0.0, w.side),
        WHITE,
        0.7 * w.rise,
    );
    for (_, l) in w.rank(6) {
        fx.glow(up(w.point(w.gone, l), 0.7 * high), 90.0, hex(0xffe48c), 0.26 * w.rise);
    }
    // high notes shoot off its hem
    for i in 0..9u64 {
        let v = (w.t * 1.9 + rnd(61, i)).fract();
        let l = w.side * (i as f64 + rnd(62, i)) / 9.0;
        let q = w.point(w.gone + lean + 24.0 + 110.0 * v, l);
        let h = high * (0.72 + 0.22 * rnd(63, i)) + 34.0 * bump(v) - 26.0 * v;
        fx.note(
            up(q, h.max(10.0)),
            24.0 * w.rise * (1.0 - 0.5 * v * v),
            if i % 2 == 0 { WHITE } else { hex(0xffd44a) },
            0.35 * dmath::sin(w.t * 9.0 + i as f64),
        );
    }
    breaks(fx, w, hex(0xffe48c));
}

// ---- COMPANY FRONT

/// A marching band's front in step: a rank of sousaphones side by side, boots stamping dust under them.
fn company(fx: &mut Fx, w: &Wave) {
    let brass = hex(0xf0b030);
    wake(fx, w, hex(0x6a3a20), hex(0xffb84a), 0.55);
    // the prints of their boots
    let n = (w.side / 100.0).round() as u64;
    if w.rise <= 0.03 {
        return;
    }
    before(fx, w, hex(0xffcf70), 0.8);
    let step = w.t * 5.0;
    let beat = step.fract();
    let left = (step as u64).is_multiple_of(2);
    let hop = 13.0 * bump(beat);
    let k = 1.12 * (0.35 + 0.65 * w.rise);
    for (i, l) in w.rank(n) {
        let foot = w.point(w.gone, l);
        // (it comes up out of the boards)
        let at = up(foot, 2.0);
        let (place, flip) = facing(w, at, 0.0);
        let mut one = Tool::new(place);
        let p = |x: f64, y: f64| (x * k * flip, y * k * (0.3 + 0.7 * w.rise));
        // the boots, one down, one up
        for (j, side) in [-1.0, 1.0].into_iter().enumerate() {
            let lift = if (j == 0) == left { 17.0 * bump(beat) } else { 0.0 };
            let (x, toe) = if w.across {
                (15.0 * side, 5.0 * side)
            } else {
                (12.0 * side + 0.8 * lift * side, 15.0)
            };
            one.rod(p(x, lift + 8.0), p(0.7 * x, 38.0 + 0.4 * hop), 7.5 * k, hex(0xf2ecff))
                .taper(
                    &[p(x, lift + 5.0), p(x + toe, lift + 3.0)],
                    8.0 * k,
                    6.5 * k,
                    hex(0x2c2440),
                );
        }
        // the coat, its belt and its buttons
        let body = |x: f64, y: f64| p(x, y + hop);
        one.slab(
            &[body(-19.0, 32.0), body(19.0, 32.0), body(23.0, 74.0), body(-23.0, 74.0)],
            hex(0xd8283c),
        );
        for x in [-1.0, 1.0] {
            one.slab(
                &[
                    body(17.0 * x, 72.0),
                    body(23.0 * x, 72.0),
                    body(-12.0 * x, 34.0),
                    body(-18.0 * x, 34.0),
                ],
                hex(0xf4eeff),
            );
        }
        one.dot(body(0.0, 53.0), 4.6 * k, hex(0xffd23c));
        // the coil round it
        let coil: Vec<(f64, f64)> = (0..=14)
            .map(|q| {
                let a = -2.5 + f64::from(q) * 0.36;
                body(32.0 * dmath::cos(a), 55.0 + 27.0 * dmath::sin(a))
            })
            .collect();
        one.taper(&coil, 6.0 * k, 8.5 * k, brass).metal();
        // the bell over it, tossed a little from side to side in step
        let toss = 5.0 * if left { 1.0 } else { -1.0 } * bump(beat);
        let (bx, by, rx, ry) = if w.across {
            (toss, 112.0, 43.0, 39.0)
        } else {
            (17.0, 110.0, 25.0, 43.0)
        };
        one.taper(
            &[body(-24.0, 74.0), body(-12.0, 98.0), body(bx, by)],
            8.5 * k,
            17.0 * k,
            brass,
        )
        .metal();
        one.oval(body(bx, by), rx * k, ry * k, brass).metal();
        one.oval(body(bx + 1.5, by), 0.84 * rx * k, 0.84 * ry * k, hex(0xffdf7a));
        if w.away {
            // from behind: its back and the neck that runs into it
            one.oval(body(bx, by), 0.62 * rx * k, 0.62 * ry * k, brass).metal();
            one.oval(body(bx, by - 4.0), 0.28 * rx * k, 0.32 * ry * k, hex(0xb87818));
        } else {
            one.oval(body(bx + 2.0, by), 0.66 * rx * k, 0.66 * ry * k, hex(0xc07c1c));
            one.oval(body(bx + 3.0, by - 1.0), 0.42 * rx * k, 0.44 * ry * k, hex(0x3a1c18));
        }
        fx.tool(one);
        fx.glow(up(foot, 100.0 * k), 56.0, hex(0xffc850), 0.16 * w.rise);
        // each stamp: dust and a dent of light in the boards
        let which = if left { 1.0 } else { -1.0 };
        let stamp = if w.across {
            w.point(w.gone, l + 16.0 * which)
        } else {
            foot
        };
        fx.dust(stamp, 58.0, 0.1 + 0.85 * beat, 70 + i + 10 * (step as u64 % 5));
        fx.light().ring(
            stamp,
            26.0 + 40.0 * beat,
            5.0 * (1.0 - beat),
            hex(0xffd890),
            0.7 * (1.0 - beat),
        );
    }
    breaks(fx, w, hex(0xffd070));
}

// ---- FLASHOVER

/// A wall of fire two flames deep, smoke rolling over it, the boards scorched and glowing after it.
fn flashover(fx: &mut Fx, w: &Wave) {
    let (red, gold) = (hex(0xff5a14), hex(0xffc83a));
    let (left, shown) = (w.left(), w.gone.min(w.far));
    fx.floor()
        .poly(&w.quad(0.0, shown, 0.0, w.side), hex(0x140a10), 0.42 * left);
    for i in 0..16u64 {
        let f = w.far * (i as f64 + 0.5) / 16.0;
        if f < shown {
            fx.scorch(w.point(f, w.side * rnd(71, i)), 62.0, left, 80 + i);
        }
    }
    // it smoulders in veins behind the fire
    for i in 0..26u64 {
        let l = w.side * (i as f64 + rnd(73, i)) / 26.0;
        let f = shown * (0.3 + 0.7 * rnd(74, i));
        let cool = left * left * (0.6 + 0.4 * dmath::sin(w.t * 12.0 + i as f64));
        fx.light().line(
            w.point((f - 34.0).max(0.0), l),
            w.point(f, l + 26.0 * (rnd(75, i) - 0.5)),
            3.0 + 3.0 * rnd(76, i),
            if i % 3 == 0 { gold } else { red },
            0.85 * cool,
        );
    }
    if w.rise > 0.03 {
        before(fx, w, mix(red, gold, 0.4), 1.3);
        let n = (w.side / 58.0).round() as u64;
        for row in 0..2u64 {
            for (i, l) in w.rank(n) {
                let seed = 100 * row + i;
                let l = l + if row == 0 { 29.0 } else { 0.0 };
                let f = w.gone - 42.0 * (1.0 - row as f64) + 16.0 * (rnd(77, seed) - 0.5);
                let q = w.point(f, l.min(w.side));
                let h = w.tall(if row == 0 { 175.0 } else { 118.0 }) * (0.74 + 0.42 * rnd(78, seed));
                let lean = if w.across { 0.0 } else { -0.32 * w.sign };
                fire(fx, up(q, 2.0), 84.0, h, lean, (red, gold), w.t, seed);
                if row == 1 && i % 2 == 0 {
                    fx.glow(up(q, 0.5 * h), 76.0, mix(red, gold, 0.35), 0.4 * w.rise);
                }
            }
        }
        // smoke rolls up off the tips
        for (i, l) in w.rank(9) {
            let u = (w.t * 1.3 + rnd(79, i)).fract();
            let q = w.point(w.gone - 50.0 - 60.0 * u, l + 30.0 * (rnd(80, i) - 0.5));
            let grey = mix(hex(0x3c3040), hex(0x6a5a68), rnd(81, i));
            fx.puff(
                up(q, w.tall(128.0) + 34.0 * u),
                44.0 * w.rise,
                grey,
                0.12 + 0.8 * u,
                300 + i,
            );
        }
        for (i, l) in w.rank(5) {
            let u = (w.t * 2.0 + rnd(82, i)).fract();
            fx.embers(
                up(w.point(w.gone, l), 70.0),
                w.ang,
                0.5 * u,
                0.55,
                5,
                300.0,
                gold,
                320 + i,
            );
        }
    }
    breaks(fx, w, gold);
}

// ---- STADIUM ECHO

/// One great crescent of sound over the width, bowed the way it goes (`back` below 0: the other way), its middle at `f`
/// and `h` over the boards, `thick` in its belly: a hot arc with a thin one in its wake, burning on the boards under it.
fn crescent(fx: &mut Fx, w: &Wave, f: f64, h: f64, thick: f64, back: f64, col: V3) {
    const N: usize = 30;
    let at = |i: usize, behind: f64| {
        let v = i as f64 / N as f64 * 2.0 - 1.0;
        (
            v,
            w.point(f - back * (behind + 105.0 * v * v), w.side * (0.5 + 0.5 * v)),
        )
    };
    let full = |v: f64| (1.0 - v * v).max(0.0).sqrt();
    let mut pen = fx.light();
    for i in 0..N {
        pen.line(
            at(i, 0.0).1,
            at(i + 1, 0.0).1,
            20.0 * full(at(i, 0.0).0) + 3.0,
            col,
            0.5,
        );
    }
    for (behind, k, core) in [(2.1 * thick, 0.36, 0.0), (0.0, 1.0, 0.36)] {
        let pts: Vec<(P3, f64)> = (0..=N)
            .map(|i| {
                let (v, q) = at(i, behind);
                (up(q, h), k * thick * full(v) + 0.5)
            })
            .collect();
        fx.band(
            Band {
                pts: pts.into(),
                col,
                core,
                ink: true,
                a: 1.0,
            },
            2,
        );
    }
}

/// Three great crescents of sound, one behind the other, each fainter; their echo comes back off the edge.
fn echo(fx: &mut Fx, w: &Wave, col: V3) {
    let hot = mix(col, hex(0xff5a1c), 0.65);
    let t = tones(hot);
    wake(fx, w, hot, hot, 0.8);
    if w.rise > 0.03 {
        before(fx, w, hot, 1.0);
        for i in 0..3 {
            let k = f64::from(i);
            let f = w.gone + 10.0 - 92.0 * k * seg(w.age, -LEAD, -0.05).max(0.2);
            if i > 0 && f < -60.0 {
                continue;
            }
            // each throbs as it goes, fainter than the one before it
            let throb = 1.0 + 0.16 * dmath::sin(w.t * 38.0 - 2.0 * k);
            let c = [hot, mix(hot, hex(0x8a2a50), 0.45), mix(hot, hex(0x4a2468), 0.78)][i as usize];
            crescent(fx, w, f, 14.0 + w.tall(50.0), (19.0 - 4.5 * k) * throb * w.rise, 1.0, c);
        }
        for (_, l) in w.rank(5) {
            fx.glow(up(w.point(w.gone, l), 60.0), 80.0, hot, 0.25 * w.rise);
        }
        dust(fx, w, 20.0, 8, DUST);
    }
    // the echo: smaller, back over the boards, fading
    let back = seg(w.age, w.run, w.run + 0.78);
    for i in 0..3 {
        let on = back - 0.14 * f64::from(i);
        if on > 0.0 && back < 1.0 {
            let c = mix(hot, hex(0x6a3aa8), 0.35 + 0.2 * f64::from(i));
            crescent(fx, w, w.far - (w.far - 20.0) * on, 40.0, 13.0 * (1.0 - back), -1.0, c);
        }
    }
    breaks(fx, w, t.light);
}

// ---- ILL WIND

/// A gale: long solid gusts that curl over at their front, leaves and dust torn along with them.
fn gale(fx: &mut Fx, w: &Wave, col: V3) {
    let t = tones(mix(col, WHITE, 0.25));
    wake(fx, w, col, col, 0.7);
    if w.rise > 0.03 {
        before(fx, w, col, 0.8);
        let n = (w.side / 88.0).round() as u64;
        for (i, l) in w.rank(n) {
            let ahead = 60.0 * (rnd(91, i) - 0.6);
            let f = w.gone + ahead;
            let long = (170.0 + 120.0 * rnd(92, i)).min(f + 40.0).max(120.0);
            let h0 = 36.0 + 46.0 * rnd(93, i);
            let size = (28.0 + 12.0 * rnd(94, i)) * w.rise;
            let turn = if w.across && l > w.side / 2.0 {
                -1.0
            } else if w.across {
                1.0
            } else {
                w.sign
            };
            // the stem, waving, then the curl: a spiral winding in over itself
            let mut pts: Vec<(P3, f64)> = Vec::new();
            for j in 0..12 {
                let u = f64::from(j) / 12.0;
                let bob = 9.0 * dmath::sin(u * 7.0 - 11.0 * w.t + i as f64);
                pts.push((
                    up(
                        w.point(f - long * (1.0 - u), l + if w.across { bob } else { 0.0 }),
                        h0 + bob,
                    ),
                    lerp(2.0, 12.0, u) * w.rise,
                ));
            }
            let end = up(w.point(f, l), h0);
            let page = Place::facing((end.0, end.1, h0 + size), 0.0);
            for j in 0..=20 {
                let u = f64::from(j) / 20.0;
                let a = -dmath::PI / 2.0 + u * 7.6;
                let r = size * (1.0 - 0.80 * u);
                pts.push((
                    page.point((turn * r * dmath::cos(a), r * dmath::sin(a))),
                    lerp(12.0, 3.5, u) * w.rise,
                ));
            }
            for (k, c, core, ink) in [(1.0, t.col, 0.0, true), (0.55, t.hot, 0.0, true)] {
                fx.band(
                    Band {
                        pts: pts.iter().map(|&(p, r)| (p, r * k)).collect::<Vec<_>>().into(),
                        col: c,
                        core,
                        ink: ink && k == 1.0,
                        a: 1.0,
                    },
                    4,
                );
            }
        }
        // leaves, tumbling
        for i in 0..18u64 {
            let v = (w.t * (1.1 + 0.6 * rnd(95, i)) + rnd(96, i)).fract();
            let q = w.point(w.gone - 150.0 + 260.0 * v, w.side * rnd(97, i));
            let h = 24.0 + 90.0 * rnd(98, i) + 22.0 * dmath::sin(w.t * 9.0 + i as f64);
            let mut leaf = Tool::new(Place::facing(up(q, h * w.rise), w.t * 8.0 + i as f64));
            let k = 1.0 + 0.5 * rnd(99, i);
            let c = [hex(0xd8742a), hex(0x8aa83a), hex(0xc8a02c)][i as usize % 3];
            leaf.slab(
                &[
                    (-10.0 * k, 0.0),
                    (-2.0 * k, 5.5 * k),
                    (9.0 * k, 0.0),
                    (-2.0 * k, -5.5 * k),
                ],
                c,
            )
            .rod((-15.0 * k, 0.0), (5.0 * k, 0.0), 0.8, mix(c, INK, 0.5));
            fx.tool(leaf);
        }
        dust(fx, w, 30.0, 11, DUST);
    }
    breaks(fx, w, t.light);
}

// ---- water: RIVER OF TUONELA, UKE-NADO and any wave without a name here

/// A wave of water in the tones `t`, `h` high, over the whole width.
fn water(fx: &mut Fx, w: &Wave, t: &Tones, h: f64) {
    wake(fx, w, t.col, t.col, 1.0);
    if w.rise <= 0.03 {
        return;
    }
    before(fx, w, t.col, 0.8);
    let n = (w.side / 10.0).round() as usize;
    let path: Vec<_> = (0..=n)
        .map(|i| {
            let v = i as f64 / n as f64;
            let bend = 9.0 * dmath::sin(v * 7.0 + 3.0 * w.t) + 4.0 * dmath::sin(v * 19.0 - 5.0 * w.t);
            (w.point(w.gone + bend, lerp(-4.0, w.side + 4.0, v)), w.way)
        })
        .collect();
    let (deep, over) = match (w.across, w.away) {
        (true, true) => (0.6, 0.45),
        (true, false) => (0.8, 0.34),
        _ => (0.55, 1.0),
    };
    let skin = surge(&path, w.tall(h), w.rise.max(0.3) * deep, over, t, w.t, 1.0);
    if w.across {
        let at = w.point(w.gone - if w.away { 40.0 } else { 0.0 }, w.side / 2.0);
        fx.air(up(at, 0.0), What::Skin(skin, 0, n));
    } else {
        file(fx, &skin, 3);
    }
    for (i, l) in w.rank(12) {
        let v = (w.t * 2.6 + rnd(61, i)).fract();
        let q = w.point(w.gone + 24.0 + 60.0 * v, l);
        let high = w.tall(h) * (0.95 + 0.35 * bump(v)) - 60.0 * v * v;
        fx.puff(up(q, high.max(4.0)), 22.0 * w.rise, t.hot, 0.15 + 0.8 * v, 200 + i);
    }
}

/// The dark river: black-violet water with a silver crest, a white swan riding it, mist over it.
fn river(fx: &mut Fx, w: &Wave) {
    let t = Tones {
        deep: hex(0x120c26),
        shade: hex(0x241a48),
        col: hex(0x3a2c70),
        light: hex(0x8c86c4),
        hot: hex(0xe4e6fa),
    };
    water(fx, w, &t, 96.0);
    if w.rise > 0.03 {
        let bob = 5.0 * dmath::sin(w.t * 6.0);
        let l = w.free(5).clamp(70.0, w.side - 70.0);
        let on = w.point(
            w.gone
                + if !w.across {
                    -26.0
                } else if w.away {
                    -4.0
                } else {
                    12.0
                },
            l,
        );
        let (place, flip) = facing(w, up(on, w.tall(80.0) + bob), 0.10 * dmath::sin(w.t * 5.0));
        swan(fx, place, flip, 1.25 * w.rise);
        for (i, l) in w.rank(8) {
            let u = (w.t * 0.9 + rnd(84, i)).fract();
            let q = w.point(w.gone - 40.0 - 120.0 * u, l);
            fx.puff(
                up(q, 16.0 + 24.0 * u),
                52.0 * w.rise,
                hex(0x9a90c0),
                0.25 + 0.7 * u,
                340 + i,
            );
        }
    }
    breaks(fx, w, t.light);
}

/// A swan on the water, its beak toward the page's right (`flip` below 0: its left), `k` times its size.
fn swan(fx: &mut Fx, place: Place, flip: f64, k: f64) {
    let white = hex(0xf6f4ff);
    let p = |x: f64, y: f64| (x * k * flip, y * k);
    let mut s = Tool::new(place);
    // tail, breast, neck, head
    s.slab(&[p(-46.0, 24.0), p(-30.0, 4.0), p(-14.0, 18.0)], white);
    s.oval(p(0.0, 10.0), 36.0 * k, 19.0 * k, white);
    s.taper(
        &[
            p(22.0, 12.0),
            p(38.0, 26.0),
            p(32.0, 46.0),
            p(24.0, 60.0),
            p(30.0, 74.0),
            p(40.0, 74.0),
        ],
        10.0 * k,
        6.0 * k,
        white,
    );
    s.oval(p(41.0, 74.0), 9.0 * k, 7.5 * k, white);
    s.slab(&[p(48.0, 78.0), p(63.0, 69.0), p(47.0, 69.0)], hex(0xff9030));
    s.oval(p(47.0, 75.5), 3.0 * k, 3.0 * k, hex(0x181020));
    // the wing, raised a little, in three feathers
    for (i, (y, long)) in [(30.0, 40.0), (21.0, 34.0), (12.0, 27.0)].into_iter().enumerate() {
        let c = mix(white, hex(0xa8a4d4), 0.25 * i as f64);
        s.slab(
            &[
                p(17.0, 12.0),
                p(4.0, y - 2.0),
                p(-long, y + 9.0),
                p(-0.5 * long, y - 9.0),
            ],
            c,
        );
    }
    fx.tool(s);
}

/// A waterspout that leaps up beside the mover and runs at whom it strikes, winding from side to side; there it whirls the
/// other one round and sinks (from then on it wanders about by itself: [`super::props`]).
fn nado(fx: &mut Fx, scene: &Scene, s: &Strike, col: V3, age: f64, t: f64) {
    if age > 0.7 {
        return;
    }
    let tone = tones(mix(col, hex(0x2090f0), 0.35));
    let me = scene.at(s.from);
    let to = s.hits.first().map_or(me, |h| scene.at(h.at));
    let ang = angle(me, to);
    // it stands between the two at first, and at its target as it strikes, behind it
    let u = dmath::pow(seg(age, -0.46, 0.0), 1.4);
    let far = dist(me, to);
    let swing = 26.0 * dmath::sin(9.0 * u) * bump(u);
    let at = |u: f64| {
        let q = polar(me, ang, lerp(62.0_f64.min(far), far, u));
        polar(q, ang + dmath::PI / 2.0, swing)
    };
    let q = at(u);
    let q = (q.0, q.1 - 14.0 * u);
    let rise = eo(seg(age, -LEAD, -0.24)) * (1.0 - ei(seg(age, 0.18, 0.55)));
    // the wet way it has come
    for i in 0..9 {
        let v = f64::from(i) / 8.0;
        if v < u {
            let left = 1.0 - seg(age, 0.0, 0.7);
            let way = at(v);
            fx.floor()
                .disc(way, 30.0 + 8.0 * rnd(83, i as u64), tone.deep, 0.5 * left);
            fx.light().ring(
                way,
                24.0 + 20.0 * (u - v),
                3.0,
                tone.light,
                0.5 * left * (1.0 - 0.6 * (u - v)),
            );
        }
    }
    if rise > 0.03 {
        funnel(fx, q, 196.0 * rise, rise, t, 0, &tone);
    }
    // as it gets there: a crown of water thrown up all round, and a ring over the boards
    fx.shock(to, 170.0, seg(age, -0.02, 0.45), tone.light);
    fx.splash(up(to, 30.0), age, 0.7, 16, 420.0, tone.light, 87);
    fx.flash(up(to, 90.0), tone.col, 1.2, 130.0, age);
    if (0.0..0.4).contains(&age) {
        let r = 74.0 + 40.0 * eo(seg(age, 0.0, 0.4));
        let a = t * 15.0;
        for k in 0..2 {
            let a = a + dmath::PI * f64::from(k);
            fx.blade(
                up(to, 46.0),
                r,
                a,
                a + 2.2,
                15.0,
                WHITE,
                0.9 * (1.0 - seg(age, 0.12, 0.4)),
            );
        }
    }
}

/// A waterspout `high` standing at `q`, the `i`-th beside others.
fn funnel(fx: &mut Fx, q: (f64, f64), high: f64, rise: f64, t: f64, i: u64, tone: &Tones) {
    const RINGS: u32 = 11;
    let mut funnel = Tool::new(Place::facing(up(q, 0.0), 0.0));
    for j in 0..RINGS {
        let u = f64::from(j) / f64::from(RINGS - 1);
        let r = (15.0 + 50.0 * u * u.sqrt() + 7.0 * (1.0 - u) * (1.0 - u)) * rise;
        // it whips from side to side, more the higher
        let x = (6.0 + 14.0 * u) * dmath::sin(t * 9.0 + i as f64 * 2.0 - 4.5 * u);
        let c = [tone.col, tone.light, tone.shade, tone.hot][((j + (t * 16.0) as u32) % 4) as usize];
        funnel.oval((x, 8.0 + high * u), r, 0.36 * r + 4.0, c);
        if j + 1 == RINGS {
            funnel.oval((x, 10.0 + high), 0.66 * r, 0.22 * r, tone.deep);
        }
    }
    fx.tool(funnel);
    // the streaks that wind round it
    for j in 0..3 {
        let u0 = (t * 1.7 + f64::from(j) / 3.0).fract();
        let a = t * 14.0 + 2.1 * f64::from(j);
        let r = 30.0 + 52.0 * u0;
        fx.blade(
            up(q, 14.0 + high * u0),
            r * rise,
            a,
            a + 2.4,
            9.0,
            WHITE,
            0.9 * bump(u0),
        );
    }
    for j in 0..7u64 {
        let a = j as f64 * dmath::TAU / 7.0 + 5.0 * t;
        let u = (t * 2.3 + rnd(85, 10 * i + j)).fract();
        let f = polar(q, a, 34.0 + 30.0 * u);
        fx.puff(
            up(f, 10.0 + 34.0 * bump(u)),
            24.0 * rise,
            tone.hot,
            0.1 + 0.8 * u,
            360 + 10 * i + j,
        );
    }
    fx.glow(up(q, 0.7 * high), 80.0, tone.col, 0.25 * rise);
}

// ---- BAG BURST

/// The bag bursts: a fat roll of cloud blown out over the stage, tartan scraps flying in it.
fn bag_burst(fx: &mut Fx, w: &Wave) {
    wake(fx, w, hex(0x9a8cb4), hex(0xd8d0ec), 0.55);
    if w.rise > 0.03 {
        before(fx, w, hex(0xf0e4ff), 0.7);
        let cloud = [hex(0xe6dcf6), hex(0xc4b6dc), hex(0x9c8cbe)];
        let n = (w.side / 62.0).round() as u64;
        for row in 0..2u64 {
            for (i, l) in w.rank(n) {
                let seed = 20 * row + i;
                let v = l / w.side * 2.0 - 1.0;
                // bowed like the ring it is, rolling over itself
                let f = w.gone - 58.0 * v * v - 44.0 * (1.0 - row as f64);
                let roll = w.t * 7.0 * if w.sign > 0.0 { 1.0 } else { -1.0 } + rnd(86, seed) * 6.0;
                let r = (34.0 + 10.0 * rnd(87, seed)) * w.rise * if row == 0 { 1.15 } else { 1.0 };
                let h = r * 0.8 + if row == 0 { w.tall(44.0) } else { 0.0 };
                let mut lump = Tool::new(Place::facing(up(w.point(f, l), h), 0.0));
                lump.dot((0.0, 0.0), r, cloud[2 - row as usize]);
                for j in 0..4 {
                    let a = roll + f64::from(j) * dmath::TAU / 4.0;
                    let c = cloud[usize::from(dmath::sin(a) < 0.1)];
                    lump.dot((0.62 * r * dmath::cos(a), 0.55 * r * dmath::sin(a)), 0.58 * r, c);
                }
                lump.dot((-0.15 * r, 0.42 * r), 0.42 * r, hex(0xf4eeff));
                fx.tool(lump);
            }
        }
        // the bag's tartan, in rags
        for i in 0..8u64 {
            let v = (w.t * 1.5 + rnd(88, i)).fract();
            let q = w.point(w.gone - 60.0 + 130.0 * v, w.side * (i as f64 + rnd(89, i)) / 8.0);
            let h = w.tall(66.0) + 60.0 * bump(v) + 20.0 * rnd(90, i);
            rag(
                fx,
                Place::facing(up(q, h), w.t * 3.0 + 1.7 * i as f64),
                (0.9 + 0.35 * rnd(91, i)) * w.rise,
                w.t * 14.0 + i as f64,
            );
        }
        dust(fx, w, 28.0, 9, hex(0xe6dcf4));
    }
    breaks(fx, w, hex(0xe8dcff));
}

/// A rag of tartan, `k` times its size, waving.
fn rag(fx: &mut Fx, place: Place, k: f64, wave: f64) {
    let (red, green, navy, gold) = (hex(0xd8202e), hex(0x145038), hex(0x101c3c), hex(0xffd860));
    let mut r = Tool::new(place);
    let p = |x: f64, y: f64| (x * k, y * k);
    // a strip of cloth waving, its ends torn; the plaid's bands wave with it
    let mid = |x: f64| 4.5 * dmath::sin(x / 10.0 + wave);
    let strip = |x0: f64, x1: f64, y0: f64, y1: f64| -> Vec<(f64, f64)> {
        let at = |j: u32| lerp(x0, x1, f64::from(j) / 6.0);
        (0..=6)
            .map(|j| p(at(j), y0 + mid(at(j))))
            .chain((0..=6).rev().map(|j| p(at(j), y1 + mid(at(j)))))
            .collect()
    };
    let mut cloth = strip(-32.0, 32.0, -13.0, 13.0);
    cloth.insert(7, p(26.0, mid(26.0)));
    cloth.push(p(-39.0, 4.0 + mid(-32.0)));
    r.slab(&cloth, red);
    for (x, half, c) in [
        (-18.0, 4.5, green),
        (6.0, 4.5, green),
        (-6.0, 1.0, gold),
        (18.0, 1.0, gold),
    ] {
        r.slab(&strip(x - half, x + half, -13.0, 13.0), c).flat();
    }
    r.slab(&strip(-31.0, 26.0, -5.5, 1.5), navy).flat();
    r.slab(&strip(-31.0, 26.0, 6.0, 7.8), gold).flat();
    fx.tool(r);
}

// ---- SCREECH

/// A saw-toothed wall of sound, white hot at its teeth, shivering.
fn screech(fx: &mut Fx, w: &Wave, col: V3) {
    let t = tones(mix(col, hex(0x8a20ff), 0.55));
    wake(fx, w, col, col, 0.9);
    if w.rise > 0.03 {
        before(fx, w, col, 1.1);
        let teeth = (w.side / 62.0).round() as usize;
        let n = 2 * teeth;
        let flick = (w.t * 30.0) as u64;
        let bite = if w.across { 34.0 } else { 52.0 };
        for (row, (back, k)) in [(46.0, 1.0), (0.0, 0.74)].into_iter().enumerate() {
            const HS: [f64; 6] = [0.0, 0.26, 0.56, 0.78, 0.92, 1.0];
            sheet(
                fx,
                w,
                (n, HS.len()),
                |i, j| {
                    let s = 40 * row as u64 + i as u64;
                    let tip = i % 2 == 1;
                    let shiver = 9.0 * (rnd(flick + 3, s) - 0.5);
                    let high = w.tall(156.0) * k * if tip { 0.88 + 0.3 * rnd(33, s) } else { 0.42 };
                    let f = w.gone - back + shiver + if tip { bite * (0.35 + 0.65 * HS[j]) } else { -0.3 * bite };
                    let l = w.side * i as f64 / n as f64 + if j == 5 { shiver } else { 0.0 };
                    (f, l, high * HS[j])
                },
                |i, j| {
                    let lit = i % 2 == row % 2;
                    match j {
                        4 => WHITE,
                        3 if lit => t.hot,
                        3 => t.light,
                        2 if lit => t.light,
                        2 => t.col,
                        1 if lit => t.col,
                        0 if lit => t.shade,
                        1 => t.shade,
                        _ => t.deep,
                    }
                },
                1.0,
            );
        }
        for (i, l) in w.rank(6) {
            fx.glow(up(w.point(w.gone, l), w.tall(120.0)), 80.0, col, 0.3 * w.rise);
            // it cracks the air before it
            let r = |k: u64| rnd(flick / 2 + 7 * i, k);
            let clear = |q: &(f64, f64)| ((if w.across { q.0 } else { q.1 }) - l).abs() > 85.0;
            if r(1) > 0.3 && fx.clear.iter().all(|(q, _)| clear(q)) {
                let from = w.point(w.gone + 40.0, l);
                let to = w.point(w.gone + 110.0, l + 60.0 * (r(2) - 0.5));
                fx.bolt(
                    &[up(from, 60.0), up(to, 24.0 + 40.0 * r(3))],
                    8.0,
                    t.light,
                    1.0,
                    flick / 2 + i,
                );
            }
        }
    }
    breaks(fx, w, t.light);
}

// ---- the boards themselves: THE ELEPHANT, DRUM ROLL

/// The stage's planks thrown up as the front passes: `lift` says how high (floor units) those so far behind the front
/// are. `edge` is the light on them, `hot` how much their fronts burn in it.
fn planks(fx: &mut Fx, w: &Wave, lift: impl Fn(f64) -> f64, edge: V3, hot: f64) {
    const DEEP: f64 = 30.0;
    const LONG: f64 = 100.0;
    let wood = [hex(0x9a6a9c), hex(0x86588e), hex(0xa8769e), hex(0x7a5088)];
    let back = (100.0_f64).min(w.back).max(w.start);
    let rows = ((w.far + back) / DEEP).ceil() as u64;
    let lanes = (w.side / LONG).round() as u64 * 2;
    for r in 0..rows {
        let (f0, f1) = (r as f64 * DEEP - back, ((r + 1) as f64 * DEEP - back).min(w.far));
        if lift(w.gone - f0).max(lift(w.gone - f1)) < 4.0 {
            continue;
        }
        let mut i = 0;
        while i <= lanes {
            // (laid with their joints apart; one a ball stands on is broken in two)
            let shift = if r % 2 == 0 { 50.0 } else { 0.0 };
            let ends = |i: u64, long: f64| {
                let l = i as f64 * LONG / 2.0 - shift;
                (l.max(0.0), (l + long).min(w.side))
            };
            let whole = ends(i, LONG);
            let halved = i % 2 == 1 || in_ball(fx, w, (f0, f1), whole);
            let (l0, l1) = if halved { ends(i, LONG / 2.0) } else { whole };
            i += if halved { 1 } else { 2 };
            let seed = 16 * r + i;
            let f = (f0 + f1) / 2.0 + 16.0 * (rnd(35, seed) - 0.5);
            let h = lift(w.gone - f) * (0.86 + 0.28 * rnd(36, seed));
            if h < 5.0 || l1 - l0 < 20.0 || in_ball(fx, w, (f0, f1), (l0, l1)) {
                continue;
            }
            let h = h.min(room(fx, w.point(f, (l0 + l1) / 2.0), h).max(5.0));
            let c = wood[(seed % 4) as usize];
            let c = mix(c, edge, (0.35 + 0.35 * hot) * (h / 90.0).min(1.0));
            // the hole it left shows dark under it
            let [p, q] = w.corners((f0, f1), (l0, l1));
            fx.floor().poly(
                &[p, (q.0, p.1), q, (p.0, q.1)],
                hex(0x0c0814),
                0.85 * (h / 20.0).min(1.0),
            );
            let grain = mix(c, INK, 0.4);
            let thick = (h - 15.0).max(0.0);
            block(
                fx,
                w,
                (f0, f1),
                (l0 + 1.0, l1 - 1.0),
                (thick, h),
                0.0,
                c,
                mix(mix(c, INK, 0.45), edge, hot),
                |(x0, x1, y0, y1), parts| {
                    // its grain, and a nail at either end
                    let (xm, ym) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                    let line = if w.across {
                        vec![
                            (x0 + 14.0, ym, h),
                            (xm + 18.0, ym, h),
                            (xm + 18.0, ym + 2.5, h),
                            (x0 + 14.0, ym + 2.5, h),
                        ]
                    } else {
                        vec![
                            (xm, y0 + 14.0, h),
                            (xm + 2.5, y0 + 14.0, h),
                            (xm + 2.5, y1 - 26.0, h),
                            (xm, y1 - 26.0, h),
                        ]
                    };
                    parts.push(part(line, grain, Finish::Flat));
                    for (x, y) in if w.across {
                        [(x0 + 7.0, ym), (x1 - 7.0, ym)]
                    } else {
                        [(xm, y0 + 7.0), (xm, y1 - 7.0)]
                    } {
                        parts.push(Part {
                            form: Form::Dot((x, y, h), 2.4),
                            col: hex(0xe8dcf4),
                            finish: Finish::Flat,
                        });
                    }
                },
            );
        }
    }
}

/// Heavy: the boards heave up in one rolling hump, plank by plank, and slam back down.
fn elephant(fx: &mut Fx, w: &Wave) {
    let warm = hex(0xffb070);
    wake(fx, w, hex(0x3a2030), warm, 0.45);
    if w.rise > 0.03 {
        before(fx, w, warm, 0.7);
        let high = w.tall(112.0);
        planks(fx, w, |back| high * hump((back - 24.0) / 175.0), warm, 0.0);
        // (as many as its rows are wide)
        let n = |most: u64| (most * (w.side / Geo::SQ).round() as u64 / 6).clamp(4, most);
        dust(fx, w, 34.0, n(11), DUST);
        beast(fx, w, w.free((w.side / Geo::SQ).round().max(1.0) as u64), high);
        // they slam down behind it
        for (i, l) in w.rank(n(8)) {
            let u = (w.t * 2.7 + rnd(37, i)).fract();
            let f = w.gone - 175.0 - 20.0 * u;
            if f > 20.0 - w.start && w.inside(f, l) {
                fx.puff(up(w.point(f, l), 8.0 + 26.0 * u), 36.0, DUST, 0.1 + 0.85 * u, 420 + i);
                fx.chips(
                    up(w.point(f, l), 6.0),
                    None,
                    0.4 * u,
                    0.5,
                    2,
                    230.0,
                    hex(0xc090a8),
                    440 + i,
                );
            }
        }
    }
    breaks(fx, w, warm);
}

/// The elephant itself, charging on the hump's crest `high` up in lane `l`: from its side, from before or from behind.
fn beast(fx: &mut Fx, w: &Wave, l: f64, high: f64) {
    let (hide, dark, pale) = (hex(0x8f93b4), hex(0x6c6f94), hex(0xb4b8d4));
    let (ivory, pink) = (hex(0xfff6dc), hex(0xd89ab0));
    let step = w.t * 5.0;
    let trot = 5.0 * bump(step.fract());
    let (place, flip) = facing(
        w,
        up(
            w.point(w.gone + if w.across { 8.0 } else { -36.0 }, l),
            0.55 * high + trot,
        ),
        0.05 * dmath::sin(step * dmath::PI),
    );
    // (it grows out of the boards, and goes over the edge as big as it is)
    let k = 1.1 * if w.age > 0.0 { 0.7 + 0.3 * w.rise } else { w.rise };
    if w.rise < 0.25 && w.age > 0.0 {
        return;
    }
    let p = |x: f64, y: f64| (x * k * flip, y * k);
    let flap = 5.0 * dmath::sin(w.t * 13.0);
    let mut e = Tool::new(place);
    if w.across {
        // four square: legs, body, ears, head
        for (side, lift) in [(-1.0, bump(step.fract())), (1.0, bump((step + 0.5).fract()))] {
            e.rod(p(26.0 * side, 6.0 + 9.0 * lift), p(25.0 * side, 40.0), 13.5 * k, dark);
        }
        e.oval(p(0.0, 56.0), 46.0 * k, 38.0 * k, hide);
        if w.away {
            e.taper(&[p(0.0, 74.0), p(7.0, 52.0), p(3.0, 34.0)], 4.0 * k, 2.5 * k, dark);
            e.dot(p(3.0, 32.0), 5.0 * k, INK);
        }
        for side in [-1.0, 1.0] {
            let x = 47.0 * side;
            e.oval(p(x, 88.0 + 0.4 * flap), (27.0 + 0.6 * flap) * k, 33.0 * k, dark);
            if !w.away {
                e.oval(p(x, 87.0 + 0.4 * flap), (18.0 + 0.6 * flap) * k, 23.0 * k, pink);
            }
        }
        e.oval(p(0.0, 92.0), 31.0 * k, 32.0 * k, if w.away { hide } else { pale });
        if !w.away {
            for side in [-1.0, 1.0] {
                e.taper(
                    &[p(17.0 * side, 74.0), p(26.0 * side, 58.0), p(33.0 * side, 60.0)],
                    6.0 * k,
                    2.5 * k,
                    ivory,
                );
                e.dot(p(14.0 * side, 97.0), 4.2 * k, INK);
            }
            let sway = 7.0 * dmath::sin(w.t * 9.0);
            e.taper(
                &[p(0.0, 86.0), p(0.3 * sway, 64.0), p(sway, 42.0), p(1.9 * sway, 27.0)],
                12.0 * k,
                7.0 * k,
                hide,
            );
        }
    } else {
        for (i, x) in [-40.0, -20.0, 14.0, 32.0].into_iter().enumerate() {
            let go = step * dmath::PI + [0.0, 3.1, 3.1, 0.0][i];
            let (dx, lift) = (11.0 * dmath::sin(go), 9.0 * dmath::cos(go).max(0.0));
            let c = if i % 2 == 0 { dark } else { hide };
            e.rod(p(x + dx, 6.0 + lift), p(x, 42.0), 11.0 * k, c);
        }
        e.taper(
            &[p(-58.0, 72.0), p(-70.0, 56.0), p(-72.0, 40.0)],
            4.0 * k,
            2.5 * k,
            dark,
        );
        e.oval(p(-6.0, 66.0), 56.0 * k, 37.0 * k, hide);
        e.oval(p(52.0, 86.0), 29.0 * k, 29.0 * k, pale);
        // its trunk up, trumpeting
        let sway = 6.0 * dmath::sin(w.t * 11.0);
        e.taper(
            &[
                p(72.0, 82.0),
                p(92.0, 74.0),
                p(106.0, 88.0 + sway),
                p(108.0, 112.0 + sway),
            ],
            11.0 * k,
            6.5 * k,
            pale,
        );
        e.taper(&[p(66.0, 68.0), p(84.0, 58.0), p(98.0, 63.0)], 6.0 * k, 2.5 * k, ivory);
        e.oval(p(30.0, 84.0), (23.0 + flap) * k, 32.0 * k, dark);
        e.oval(p(31.0, 83.0), (14.0 + flap) * k, 22.0 * k, pink);
        e.dot(p(61.0, 93.0), 4.2 * k, INK);
    }
    fx.tool(e);
}

/// A smooth hump over -0.5..0.5.
fn hump(u: f64) -> f64 {
    let c = dmath::cos(dmath::PI * u.clamp(-0.5, 0.5));
    c * c.max(0.0).sqrt()
}

/// One ridge of the boards rippling like a drum's skin, its crest `f` along the way and `high`: the boards run along it in
/// one piece from side to side, bent, light breaking out under its foot in `glow`. It sinks where a ball stands on it.
fn ripple(fx: &mut Fx, w: &Wave, f: f64, high: f64, glow: V3) {
    // across it: how far from its crest, 1 at its edge
    const CUT: [f64; 10] = [-1.0, -0.82, -0.62, -0.42, -0.2, 0.0, 0.2, 0.42, 0.7, 1.0];
    const HALF: f64 = 40.0;
    let n = (w.side / 20.0).round() as usize;
    let lane = |i: usize| w.side * i as f64 / n as f64;
    let tall: Vec<f64> = (0..=n)
        .map(|i| {
            let at = w.point(f, lane(i));
            let give = (fx.clear.iter())
                .map(|&((x, y), r)| {
                    let (dx, dy) = ((x - at.0) / (r + 34.0), (y - at.1) / (r + 34.0));
                    seg(dmath::hypot(dx, dy), 0.75, 1.5)
                })
                .fold(1.0, f64::min);
            // (never quite level: it runs along it)
            let run = 1.0 + 0.10 * dmath::sin(0.55 * i as f64 - 16.0 * w.t);
            high * run * (0.10 + 0.90 * give * give * (3.0 - 2.0 * give))
        })
        .collect();
    let rise = |j: usize| hump(0.5 * CUT[j]);
    let pts: Vec<Vec<f64>> = (0..=n)
        .map(|i| {
            (0..CUT.len())
                .map(|j| room(fx, w.point(f + HALF * CUT[j], lane(i)), tall[i] * rise(j)))
                .collect()
        })
        .collect();
    let wood = [hex(0x9c6890), hex(0x7a4a80)];
    sheet(
        fx,
        w,
        (n, CUT.len()),
        |i, j| (f + HALF * CUT[j], lane(i), pts[i][j]),
        |i, j| {
            // lit from above and a little from the front, by how it slopes there
            let up = (rise(j + 1) - rise(j)) * tall[i] / (HALF * (CUT[j + 1] - CUT[j]));
            let toward = if w.across { -up * w.sign } else { 0.0 };
            let lit = (0.89 + 0.35 * toward) / dmath::hypot(1.0, up);
            let c = wood[j % 2];
            if j == if w.across && w.sign < 0.0 { 4 } else { 5 } {
                hex(0xffe2b4)
            } else if j == 0 || j + 2 == CUT.len() {
                glow
            } else if lit > 0.75 {
                c
            } else if lit > 0.45 {
                mix(c, INK, 0.25)
            } else {
                mix(mix(c, INK, 0.55), glow, 0.18)
            }
        },
        1.0,
    );
}

/// Rolling shock rings: the boards ripple in three quick ridges, a pair of great sticks drumming on the first; and back
/// again.
fn drum_roll(fx: &mut Fx, w: &Wave) {
    roll(fx, w);
    if let Some(again) = &w.again() {
        roll(fx, again);
    }
}

/// One way of it.
fn roll(fx: &mut Fx, w: &Wave) {
    let glow = hex(0xff8a3c);
    wake(fx, w, hex(0x40202c), glow, 0.55);
    if w.rise > 0.03 {
        before(fx, w, glow, 0.9);
        let high = w.tall(84.0);
        for k in 0..3 {
            // light breaks out under each
            let f = w.gone - 4.0 - 104.0 * f64::from(k);
            if f > -w.start {
                fx.light().poly(
                    &w.quad(f - 36.0, (f + 36.0).min(w.far), 0.0, w.side),
                    glow,
                    0.55 * w.rise,
                );
            }
        }
        for k in 0..3 {
            let (f, high) = (w.gone - 4.0 - 104.0 * f64::from(k), high * (1.0 - 0.2 * f64::from(k)));
            if f > -w.start - 20.0 {
                ripple(fx, w, f.min(w.far), high, glow);
            }
        }
        for k in 0..3u64 {
            let f = w.gone - 54.0 - 104.0 * k as f64;
            for (i, l) in w.rank((w.side / Geo::SQ).round().clamp(3.0, 6.0) as u64) {
                let u = (w.t * 3.4 + rnd(38 + k, i)).fract();
                if f > 20.0 - w.start && w.inside(f, l) {
                    fx.puff(
                        up(w.point(f, l), 8.0 + 18.0 * u),
                        24.0,
                        DUST,
                        0.1 + 0.85 * u,
                        460 + 10 * k + i,
                    );
                }
            }
        }
        // the sticks, one after the other, eight to the beat
        let l = w.free((w.side / Geo::SQ).round().max(1.0) as u64);
        for (j, side) in [-1.0, 1.0].into_iter().enumerate() {
            let hit = (w.t * 7.0 + 0.5 * j as f64).fract();
            let lift = bump(hit);
            let tip = w.point(
                w.gone - if w.away { 60.0 } else { 6.0 },
                l + if w.across { 30.0 * side } else { 24.0 * side },
            );
            let at = up(tip, high + 10.0 + 44.0 * lift);
            let mut stick = Tool::new(Place::facing(at, 0.0));
            let a = if w.away { 0.25 } else { 0.7 } + 0.35 * lift;
            let end = (side * 120.0 * dmath::cos(a), 120.0 * dmath::sin(a));
            stick
                .taper(&[(0.0, 0.0), end], 5.0, 8.5, hex(0xf0c888))
                .oval((0.0, 0.0), 12.5, 10.0, hex(0xffe4b4));
            fx.tool(stick);
            fx.shock(tip, 95.0, hit, glow);
        }
    }
    breaks(fx, w, glow);
}

// ---- 47 STRINGS

/// A curtain of golden strings: a rank of great harps side by side over the whole stage, every string ringing.
fn harp(fx: &mut Fx, w: &Wave) {
    let gold = hex(0xf6bc34);
    wake(fx, w, gold, hex(0xffd866), 0.8);
    if w.rise > 0.03 {
        before(fx, w, hex(0xffdc80), 1.0);
        dust(fx, w, 18.0, 7, DUST);
        let high = w.tall(158.0);
        for i in 0..7u64 {
            let v = (w.t * 1.7 + rnd(40, i)).fract();
            let q = w.point(w.gone + 30.0 + 90.0 * v, w.side * (i as f64 + rnd(41, i)) / 7.0);
            fx.note(
                up(q, 0.6 * high + 40.0 * bump(v)),
                23.0 * w.rise * (1.0 - 0.6 * v * v),
                if i % 2 == 0 { hex(0xfff0b0) } else { gold },
                0.3 * dmath::sin(w.t * 8.0 + i as f64),
            );
        }
        for (i, l) in w.rank((w.side / 116.0).round() as u64) {
            harp_alone(fx, w, l, i, gold);
        }
    }
    breaks(fx, w, hex(0xffe08a));
}

/// One harp of the rank, in lane `l`, seen from its side: its pillar before, its strings ringing.
fn harp_alone(fx: &mut Fx, w: &Wave, l: f64, i: u64, gold: V3) {
    let tilt = 0.05 * dmath::sin(w.t * 9.0 + 1.3 * i as f64);
    let (place, flip) = facing(w, up(w.point(w.gone - 4.0, l), 6.0), tilt);
    let k = 1.25 * (0.2 + 0.8 * w.rise);
    let p = |x: f64, y: f64| (x * k * flip, y * k);
    // the neck sweeps down from the pillar's head and up to the shoulder; the sounding board runs from there to the foot
    let neck = |u: f64| (lerp(40.0, -46.0, u), 126.0 - 34.0 * bump(0.9 * u + 0.05) + 2.0 * u);
    let board = |u: f64| (lerp(36.0, -46.0, u), lerp(8.0, 98.0, u * (0.75 + 0.25 * u)));
    let mut h = Tool::new(place);
    for j in 1..10u64 {
        let u = j as f64 / 10.0;
        let (a, b) = (neck(u), board(u));
        let ring = 2.6 * dmath::sin(w.t * 50.0 + 2.1 * j as f64 + i as f64) * (1.0 - 0.6 * u);
        let col = match j {
            3 | 8 => hex(0xff5a4a),
            6 => hex(0x5a68d8),
            _ => hex(0xfff0a8),
        };
        let mid = ((a.0 + b.0) / 2.0 + ring, (a.1 + b.1) / 2.0);
        h.taper(&[p(a.0, a.1), p(mid.0, mid.1), p(b.0, b.1)], 1.5 * k, 1.5 * k, col)
            .flat();
    }
    let line = |f: &dyn Fn(f64) -> (f64, f64)| -> Vec<(f64, f64)> {
        (0..=10).map(|j| f(f64::from(j) / 10.0)).map(|q| p(q.0, q.1)).collect()
    };
    h.taper(&line(&board), 9.0 * k, 6.0 * k, hex(0xc87a22));
    h.taper(&line(&neck), 6.5 * k, 5.5 * k, gold).metal();
    h.rod(p(40.0, 6.0), p(41.0, 126.0), 6.0 * k, gold).metal();
    h.oval(p(41.0, 130.0), 10.0 * k, 8.0 * k, gold).metal();
    h.slab(
        &[p(20.0, -2.0), p(52.0, -2.0), p(48.0, 11.0), p(24.0, 11.0)],
        hex(0xd88a28),
    );
    fx.tool(h);
    fx.glow(up(w.point(w.gone, l), 70.0), 80.0, gold, 0.25 * w.rise);
}

// ---- BIG STRUM

/// Six ropes of steel over the whole width, whipping one after the other as they roll, a great plectrum driving them.
fn strum(fx: &mut Fx, w: &Wave) {
    let bronze = hex(0xe89a48);
    wake(fx, w, bronze, hex(0xffcc80), 0.7);
    if w.rise > 0.03 {
        before(fx, w, hex(0xffd090), 0.9);
        const N: usize = 26;
        for i in 0..6u64 {
            let k = i as f64;
            let f = w.gone - 40.0 * k * seg(w.age, -LEAD, -0.1).max(0.25);
            // (never between the camera and the mover)
            let least = if w.away { 14.0 } else { 60.0 - w.back };
            if f < least && i > 0 {
                continue;
            }
            // the first is the thinnest; three plain, three wound
            let r = 4.6 + 1.3 * k;
            let col = if i < 3 { hex(0xb4c0d8) } else { hex(0xd8803c) };
            // struck one after the other: a whip runs along each, over a swing of the whole
            let at = (1.6 * w.t - 0.13 * k).rem_euclid(1.0);
            let pts: Vec<(P3, f64)> = (0..=N)
                .map(|j| {
                    let v = j as f64 / N as f64;
                    let held = bump(v);
                    let d = (v - at) / 0.13;
                    let whip = dmath::exp(-d * d);
                    let swing = dmath::sin(w.t * 34.0 - 1.1 * k) * held;
                    let h = 14.0 + w.tall(1.0) * (30.0 * held + 13.0 * swing + 72.0 * whip * held.sqrt());
                    (
                        up(
                            w.point(
                                f + (15.0 * swing + 30.0 * whip * held) * w.rise,
                                lerp(-6.0, w.side + 6.0, v),
                            ),
                            h,
                        ),
                        r,
                    )
                })
                .collect();
            fx.pipe(&pts, col, 0.22);
            // the winding of the thick ones
            if i >= 3 {
                for q in pts.windows(2).step_by(1) {
                    let m = |a: f64, b: f64| (a + b) / 2.0;
                    let (a, b) = (q[0].0, q[1].0);
                    let c = (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2));
                    let long = dmath::hypot(dmath::hypot(b.0 - a.0, b.1 - a.1), b.2 - a.2);
                    let l = Place::axis(c, (b.0 - a.0, b.1 - a.1, b.2 - a.2));
                    let mut turn = Tool::new(l);
                    for x in [-0.33, 0.0, 0.33] {
                        // (aslant, as wire is wound)
                        let x = x * long;
                        turn.slab(
                            &[(x - 2.6, -r), (x - 0.6, -r), (x + 2.6, r), (x + 0.6, r)],
                            hex(0x7a3c1c),
                        )
                        .flat();
                    }
                    fx.tool(turn);
                }
            }
            for (j, l) in [0.0, w.side].into_iter().enumerate() {
                fx.embers(
                    up(w.point(f, l), 20.0),
                    w.ang,
                    (w.t * 2.0 + 0.1 * k).fract() * 0.4,
                    0.4,
                    2,
                    200.0,
                    bronze,
                    600 + i * 2 + j as u64,
                );
            }
            fx.glow(pts[(at * N as f64) as usize].0, 60.0, col, 0.3 * w.rise);
        }
        // the plectrum
        let l = w.free(5).clamp(70.0, w.side - 70.0);
        let (place, flip) = facing(
            w,
            up(w.point(w.gone + 26.0, l), w.tall(82.0)),
            0.25 * dmath::sin(w.t * 12.0),
        );
        let mut pick = Tool::new(place);
        let shape = |k: f64| -> Vec<(f64, f64)> {
            [
                (0.0, -58.0),
                (22.0, -26.0),
                (43.0, 14.0),
                (40.0, 34.0),
                (22.0, 43.0),
                (-22.0, 43.0),
                (-40.0, 34.0),
                (-43.0, 14.0),
                (-22.0, -26.0),
            ]
            .map(|(x, y)| (x * k * flip * w.rise, y * k * w.rise))
            .to_vec()
        };
        pick.slab(&shape(1.0), hex(0xc85a24)).slab(&shape(0.72), hex(0xff9c40));
        fx.tool(pick);
        dust(fx, w, 20.0, 8, DUST);
    }
    breaks(fx, w, hex(0xffd090));
}

// ---- WHITE NOISE

/// A wall of static: a grid of blocks flickering grey, white and `col`, torn at its edges.
fn noise(fx: &mut Fx, w: &Wave, col: V3) {
    wake(fx, w, hex(0x8088a0), col, 0.8);
    // patches of it left on the boards
    let flick = (w.t * 15.0) as u64;
    let left = w.left();
    for i in 0..40u64 {
        let (f, l) = (w.far * rnd(43, i), w.side * rnd(44, i));
        if f < w.gone.min(w.far) - 20.0 && rnd(flick, i) < 0.8 * left {
            let c = [WHITE, hex(0x9098ac), col][(rnd(flick + 9, i) * 2.99) as usize];
            fx.light().poly(&w.quad(f, f + 24.0, l, l + 24.0), c, 0.5 * left);
        }
    }
    if w.rise > 0.03 {
        before(fx, w, mix(col, WHITE, 0.6), 1.0);
        const HIGH: usize = 7;
        let n = (w.side / 25.0).round() as usize;
        let cell = w.side / n as f64;
        let (lean, foot) = if w.across { (5.0, 0.0) } else { (12.0, -52.0) };
        let high = w.tall(170.0) / HIGH as f64;
        let on = |i: usize, j: usize| {
            // whole at its foot, torn toward its top
            let r = rnd(flick / 2 + 100, (i * 16 + j) as u64);
            j < 3 || r > 0.20 * (j - 2) as f64
        };
        let shade = |i: usize, j: usize| {
            let r = rnd(flick, (i * 16 + j) as u64);
            match (r * 10.0) as u32 {
                0 | 1 => WHITE,
                2 | 3 => hex(0xc4cad8),
                4 | 5 => hex(0x868ea4),
                6 => hex(0x4a5068),
                7 => hex(0x282a3c),
                8 => col,
                _ => mix(col, WHITE, 0.45),
            }
        };
        sheet(
            fx,
            w,
            (n, HIGH + 1),
            |i, j| {
                // whole rows slip sideways now and then
                let slip = if rnd(flick / 2, j as u64) > 0.72 { 14.0 } else { 0.0 };
                (w.gone + foot + lean * j as f64 + slip, cell * i as f64, high * j as f64)
            },
            |i, j| if on(i, j) { shade(i, j) } else { [f64::NAN; 3] },
            1.0,
        );
        // blocks torn off, thrown ahead
        for i in 0..14u64 {
            let v = (w.t * 2.2 + rnd(45, i)).fract();
            let q = w.point(w.gone + 34.0 + 100.0 * v, w.side * rnd(46, i));
            let h = w.tall(165.0) * (0.35 + 0.65 * rnd(47, i)) + 22.0 * bump(v) - 20.0 * v;
            let s = (12.0 - 6.0 * v) * w.rise;
            let mut bit = Tool::new(Place::facing(up(q, h.max(8.0)), 0.0));
            bit.slab(&[(-s, -s), (s, -s), (s, s), (-s, s)], shade(i as usize, 3));
            fx.tool(bit);
        }
        for (_, l) in w.rank(5) {
            fx.glow(
                up(w.point(w.gone, l), MID + 60.0),
                80.0,
                mix(col, WHITE, 0.4),
                0.2 * w.rise,
            );
        }
    }
    breaks(fx, w, mix(col, WHITE, 0.5));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::arts::{ARTS, Form as Kind};
    use crate::dive::geo::Geo;
    use crate::dive::sheet::Sheet;
    use bf_dive::kit::{Slot, kit};

    /// A wave over a stage of seven squares, going `way`, `age` after its strike.
    fn still(way: (bool, f64), age: f64) -> Wave {
        let (across, sign) = way;
        let step = if across { (0.0, sign) } else { (sign, 0.0) };
        Wave {
            gone: 220.0,
            far: 450.0,
            back: 250.0,
            start: 0.0,
            side: 700.0,
            from: 0.0,
            over: (0.0, 700.0),
            drift: 0.0,
            mine: if sign > 0.0 { 250.0 } else { 450.0 },
            sign,
            across,
            away: across && sign < 0.0,
            rise: 1.0,
            age,
            run: 0.42,
            t: 3.0,
            ang: dmath::atan2(step.1, step.0),
            way: step,
            lane: 350.0,
            lanes: vec![250.0],
        }
    }

    /// Every wave of every kit has a picture of its own here, by its name.
    #[test]
    fn every_wave_has_its_own_picture() {
        let named = include_str!("waves.rs");
        let mut seen = 0;
        for (art, slot) in ARTS.iter().flat_map(|a| Slot::ALL.map(|slot| (a, slot))) {
            if art.form(slot) == Some(Kind::Wave) {
                let name = kit(art.key).expect("its kit").mv(slot).name;
                assert!(named.contains(&format!("\"{name}\" => ")), "{name} has no arm");
                seen += 1;
            }
        }
        assert_eq!(seen, 14);
    }

    /// Planks never stand in a ball.
    #[test]
    fn what_leaps_out_of_the_boards_leaves_the_balls_room() {
        let geo = Geo::new(7);
        for way in [(true, 1.0), (true, -1.0), (false, 1.0), (false, -1.0)] {
            let w = still(way, 0.0);
            let ball = w.point(180.0, 350.0);
            for draw in [elephant, drum_roll] {
                let mut sheet = Sheet::black(&geo);
                let mut fx = Fx::new(&mut sheet, &geo, vec![(ball, Geo::BALL_R)]);
                draw(&mut fx, &w);
                let struck = fx.done();
                assert!(struck.air.len() > 10);
                for a in &struck.air {
                    let What::Body(parts) = &a.what else { continue };
                    // (a block: its front and its top)
                    let [Form::Poly(front), Form::Poly(top), ..] =
                        &parts.iter().map(|p| p.form.clone()).collect::<Vec<_>>()[..]
                    else {
                        continue;
                    };
                    if front.len() != 4 || top.len() != 4 {
                        continue;
                    }
                    let inside = top[0].0 < ball.0 && ball.0 < top[1].0 && top[0].1 < ball.1 && ball.1 < top[2].1;
                    assert!(!inside, "{way:?}: a block in the ball");
                }
            }
        }
    }
}
