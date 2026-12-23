//! The standard attack's blows: the clip in the spin, the pokes, the pats, the WHACK and everything it can hit, the four
//! mallets, and what each leaves behind it: the spiky star, paper, dust, a dent, a rope that swings.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::scene::{A, POST_H, ROPE_SIDES, ROPE_Y};

use super::act::Scene;
use super::can::{Can, Paper, step};
use super::gear::{DOWN, Held, corner, grip};
use super::kit::{P2, W2, deep, dist, lerp, lerp_p, pop, spring, ss};
use super::marks::{self, Paperburst};
use super::props::Mallet;
use super::standard::{between, last, right, toward};

/// What a whack hits, in `mb_whack`.
pub(super) const FLOOR: i64 = 0;
pub(super) const ENEMY: i64 = 1;
pub(super) const BURST: i64 = 2;
pub(super) const POST: i64 = 3;
pub(super) const DAD: i64 = 4;
pub(super) const ROPE: i64 = 5;
/// The enemy from above.
pub(super) const ABOVE: i64 = 6;
pub(super) const BACKSWING: i64 = 7;
pub(super) const BACKHAND: i64 = 8;
/// One of the four mallets.
pub(super) const FOUR: i64 = 9;
pub(super) const OPEN_EYES: i64 = 10;
pub(super) const OFF_ROPE: i64 = 11;
pub(super) const SLIDER: i64 = 12;

/// The other turns' blows (these are not in `mb_whack`): the bandana that wraps the enemy, the stick that springs back into
/// its face, the mallet on the back of its own head, Grandma's, the post's, the slipper's, the corner's.
pub(super) const WRAP: i64 = 20;
pub(super) const OWN_FACE: i64 = 21;
pub(super) const OWN_HEAD: i64 = 22;
pub(super) const GRANDMA: i64 = 23;
pub(super) const POSTS: i64 = 24;
pub(super) const SLIPPER: i64 = 25;
pub(super) const CORNER: i64 = 26;

/// Whether it is a full whack on the enemy.
pub(super) fn on_enemy(what: i64) -> bool {
    matches!(
        what,
        ENEMY
            | BURST
            | BACKHAND
            | OPEN_EYES
            | OFF_ROPE
            | SLIDER
            | OWN_FACE
            | OWN_HEAD
            | POSTS
            | GRANDMA
            | SLIPPER
            | CORNER
    )
}

/// One blow: when, where, on what, along which way.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blow {
    pub(super) t: f64,
    pub(super) at: W2,
    pub(super) what: i64,
    pub(super) way: W2,
}

/// A small one: a clip, a poke that found something, a pat.
#[derive(Clone, Copy, Debug)]
struct Tap {
    t: f64,
    at: W2,
    /// How big its star is (pixels); 0 for a puff on the floor.
    r: f64,
}

/// Seconds a rope swings after it was hit.
const SWINGS: f64 = 1.1;
/// Seconds a twang takes along a rope.
const TWANG: f64 = 0.42;

/// All of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Hits {
    pub(super) whacks: Vec<Blow>,
    taps: Vec<Tap>,
    /// When the enemy bursts, and from which size on the head grows.
    bursts: Vec<f64>,
    /// When the enemy is dented, and how deep.
    dents: Vec<(f64, f64)>,
    slams: Vec<(f64, W2)>,
    boings: Vec<(f64, i64)>,
    papers: Vec<Paperburst>,
    /// The bars with four mallets: from, to, when each strikes.
    fours: Vec<(f64, f64, [f64; 4])>,
}

impl Hits {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "mb_whack" => self.whack(Blow {
                t: e.t,
                at: [e.f(3), e.f(4)],
                what: e.i(5),
                way: [e.f(6), e.f(7)],
            }),
            "mb_clip" => {
                self.dents.push((e.t, 0.26));
                self.tap(e.t, [e.f(3), e.f(4)], if e.i(6) == 1 { 26.0 } else { 21.0 });
            }
            "mb_poke" => {
                let r = match e.i(6) {
                    0 => 0.0,
                    1 => {
                        self.dents.push((e.t, 0.12));
                        14.0
                    }
                    _ => 12.0,
                };
                self.tap(e.t, [e.f(4), e.f(5)], r);
            }
            "mb_pat" => {
                self.dents.push((e.t, 0.17));
                self.tap(e.t, [e.f(4), e.f(5)], 11.0);
            }
            // (the mallet flies by the Dad: nobody has whacked him)
            "mb_dad" if matches!(e.i(6), 1 | 2) => self.tap(e.t, [e.f(4), e.f(5)], 25.0),
            "mb_burst" => self.bursts.push(e.t),
            "mb_slam" => {
                self.dents.push((e.t, 0.3));
                self.slams.push((e.t, [e.f(3), e.f(4)]));
            }
            "mb_boing" => {
                self.boings.push((e.t, e.i(3)));
                if e.i(6) == 1 {
                    self.dents.push((e.t + 0.5 * TWANG, 0.2));
                }
            }
            "mb_bar" if e.i(4) == 2 => self.fours.push((e.f(5), f64::MAX, [f64::MAX; 4])),
            _ => {}
        }
    }

    /// One blow and all that it leaves.
    pub(super) fn whack(&mut self, b: Blow) {
        let (dent, n, fast) = match b.what {
            BURST => (0.62, 54, 5.2),
            OWN_HEAD => (0.66, 34, 3.6),
            GRANDMA => (0.8, 70, 5.4),
            WRAP => (0.24, 0, 0.0),
            w if on_enemy(w) => (0.46, 14, 2.6),
            ABOVE => (0.2, 9, 1.8),
            BACKSWING => (0.3, 6, 1.6),
            FOUR => (0.22, 5, 1.6),
            POST => (0.0, 8, 1.8),
            _ => (0.0, 0, 0.0),
        };
        if dent > 0.0 {
            self.dents.push((b.t, dent));
        }
        if n > 0 {
            self.papers.push(Paperburst {
                t: b.t,
                at: b.at,
                h: if b.what == POST { POST_H } else { 0.9 },
                way: toward(&b),
                n,
                fast,
                seed: 1000 + 37 * self.whacks.len() as u64,
            });
        }
        self.whacks.push(b);
    }

    /// The post `which` is hit at `t`, and hums.
    pub(super) fn boings(&mut self, t: f64, which: i64) {
        self.boings.push((t, which));
    }

    fn tap(&mut self, t: f64, at: W2, r: f64) {
        self.taps.push(Tap { t, at, r });
    }

    /// After the last event: whose strikes are whose.
    pub(super) fn finish(&mut self) {
        self.dents.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.fours.sort_by(|a, b| a.0.total_cmp(&b.0));
        for i in 0..self.fours.len() {
            let from = self.fours[i].0;
            let until = self.fours.get(i + 1).map_or(from + 4.0, |n| n.0).min(from + 4.0);
            let mut n = 0;
            for b in self
                .whacks
                .iter()
                .filter(|b| b.what == FOUR && b.t >= from - 0.1 && b.t < until)
            {
                if n < 4 {
                    self.fours[i].2[n] = b.t;
                    n += 1;
                }
            }
            // (none of them landed: the arms go down again after a moment)
            self.fours[i].1 = if n > 0 {
                self.fours[i].2[n - 1] + 0.3
            } else {
                from + 1.0
            };
        }
    }

    /// How deep the enemy is dented at `t`.
    pub(super) fn dent(&self, t: f64) -> f64 {
        let i = self.dents.partition_point(|d| d.0 <= t + 1e-9);
        self.dents[i.saturating_sub(3)..i]
            .iter()
            .map(|d| d.1 * spring(t - d.0, 4.6, 7.5))
            .sum()
    }

    /// How much wider the wool is pressed at `t`.
    pub(super) fn flat(&self, t: f64) -> f64 {
        let big = last(&self.whacks, t, |b| b.t).map_or(0.0, |b| {
            let k = if b.what == FLOOR || b.what == ROPE { 0.14 } else { 0.2 };
            // (held for two frames: that is the blow)
            let age = t - b.t;
            k * if age < 0.07 { 1.0 } else { spring(age - 0.07, 5.0, 11.0) }
        });
        let small = last(&self.taps, t, |b| b.t).map_or(0.0, |b| 0.1 * spring(t - b.t, 6.0, 14.0));
        big + small
    }

    /// The head is a size bigger after a burst: how far it is from its new size at `t`, as a factor.
    pub(super) fn proud(&self, t: f64) -> f64 {
        let Some(n) = self.bursts.partition_point(|b| *b <= t + 1e-9).checked_sub(1) else {
            return 1.0;
        };
        let age = t - self.bursts[n];
        if n > 1 || age > 0.6 {
            return 1.0;
        }
        // (the fight has the new size at once)
        lerp(0.89, 1.0, pop(((age - 0.12) / 0.34).clamp(0.0, 1.0))) + 0.06 * dmath::sin(PI * ss(0.12, 0.46, age))
    }

    // ------------------------------------------------------------ stars

    /// Whether there is a star at `t`.
    pub(super) fn star(&self, t: f64) -> bool {
        let on = |t0: f64| (0.0..0.42).contains(&(t - t0));
        self.whacks.iter().any(|b| on(b.t)) || self.taps.iter().any(|b| on(b.t))
    }

    /// How deep the stars lie: before both balls; a whack's right behind the wool, so that this is always seen whole. The
    /// enemy flies out of a burst's.
    pub(super) fn star_depth(&self, s: &Scene<'_>) -> f64 {
        let near = s.depth(0).min(s.depth(1)) - 0.045;
        if self
            .whacks
            .iter()
            .any(|b| b.what == GRANDMA && (0.0..0.6).contains(&(s.t - b.t)))
        {
            // (it goes round and round the beam: nothing may hide that)
            return s.depth(1 - s.k) + 0.04;
        }
        match last(&self.whacks, s.t, |b| b.t) {
            Some(b) if s.t < b.t + marks::STAR + 0.1 && b.what != FOUR => {
                if b.what == BURST && s.t > b.t + 0.1 {
                    return s.depth(1 - s.k) + 0.02;
                }
                if b.what == OWN_HEAD {
                    // (its face is to be seen: that is where the joke is)
                    return s.depth(1 - s.k) + 0.02;
                }
                let wool = Held::new(s).z + 0.003;
                if on_enemy(b.what) || b.what == ABOVE {
                    wool.min(s.depth(1 - s.k) - 0.03)
                } else {
                    wool
                }
            }
            _ => near,
        }
    }

    /// Where a blow is on the picture: where the wool met what it hit.
    fn spot(s: &Scene<'_>, b: &Blow) -> P2 {
        let q = s.poses.at(b.t);
        let head = s.px(q.head, q.head_z);
        let at = match b.what {
            POST => s.px(b.at, 0.8 * POST_H),
            OWN_HEAD => return back_of_head(s, b.t, 20.0),
            DAD => s.px(b.at, 0.9),
            SLIPPER | CORNER => return s.px(b.at, DOWN),
            GRANDMA => return s.px(b.at, DOWN + q.foe_z),
            FLOOR => s.px(b.at, 0.1),
            _ => s.px(s.was(1 - s.k, b.t), DOWN + q.foe_z),
        };
        between(head, at, 0.45)
    }

    pub(super) fn draw_stars(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for (i, b) in self.whacks.iter().enumerate() {
            let age = s.t - b.t;
            if !(0.0..0.42).contains(&age) {
                continue;
            }
            let c = Self::spot(s, b);
            let sd = 300 + 9 * i as u64;
            let r = match b.what {
                BURST => 62.0,
                OWN_HEAD => 50.0,
                GRANDMA => 66.0,
                SLIPPER => 44.0,
                WRAP => 22.0,
                OWN_FACE => 30.0,
                w if on_enemy(w) => 38.0,
                ABOVE | POST => 32.0,
                DAD | BACKSWING => 28.0,
                FOUR => 20.0,
                // (the floor and the ropes have no star: nothing was hit)
                _ => 0.0,
            };
            if r > 30.0 {
                marks::rays(
                    on,
                    c,
                    0.9 * r,
                    2.1 * r + 14.0,
                    if r > 50.0 { 18 } else { 11 },
                    age / 0.3,
                    sd,
                );
            }
            if matches!(b.what, BURST | GRANDMA) {
                // a second one opens out of the first
                marks::impact(on, c, 1.25 * r, (age - 0.09).min(age), sd + 1);
            }
            if r > 0.0 {
                marks::impact(on, c, r, age, sd);
            }
        }
        for (i, b) in self.taps.iter().enumerate() {
            if b.r > 0.0 && (0.0..marks::STAR).contains(&(s.t - b.t)) {
                let q = s.poses.at(b.t);
                let c = between(s.px(q.head, q.head_z), s.px(b.at, 0.7), 0.4);
                marks::impact(on, c, b.r, 1.25 * (s.t - b.t), 700 + i as u64);
            }
        }
    }

    // ------------------------------------------------------------ floor and paper

    pub(super) fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let cam = s.cam();
        for (i, b) in self.whacks.iter().enumerate() {
            let age = s.t - b.t;
            if !(0.0..0.8).contains(&age) {
                continue;
            }
            let (n, far, wave) = match b.what {
                FLOOR => (14, 1.35, 1.6),
                BURST => (20, 2.3, 3.0),
                OWN_HEAD => (16, 1.7, 2.2),
                GRANDMA => (20, 2.1, 3.2),
                ABOVE => (12, 1.3, 1.3),
                w if on_enemy(w) => (11, 1.3, 1.5),
                _ => (0, 0.0, 0.0),
            };
            if n == 0 {
                continue;
            }
            // the canvas jumps: a ring runs out over it
            let u = age / 0.3;
            if u < 1.0 {
                let r = wave * (1.0 - (1.0 - u) * (1.0 - u)) + 0.3;
                marks::dashes(on, cam, b.at, r, 1, 1.0, 3.2 * (1.0 - u), 0.0, b'W');
            }
            marks::dust(on, cam, b.at, age, 0.6, n, far, 800 + 31 * i as u64);
        }
        for (i, b) in self.taps.iter().enumerate() {
            if b.r == 0.0 {
                // nothing there: it pats the canvas
                marks::dust(on, cam, b.at, s.t - b.t, 0.32, 5, 0.5, 500 + i as u64);
                let u = (s.t - b.t) / 0.22;
                if (0.0..1.0).contains(&u) {
                    marks::dashes(on, cam, b.at, 0.25 + 0.4 * u, 1, 1.0, 2.0 * (1.0 - u), 0.0, b'c');
                }
            }
        }
        for (i, b) in self.slams.iter().enumerate() {
            marks::dust(on, cam, b.1, s.t - b.0, 0.55, 12, 1.2, 900 + 13 * i as u64);
        }
    }

    /// Whether there is paper in the air or on the floor.
    pub(super) fn paper(&self, t: f64) -> bool {
        self.papers.iter().any(|p| p.on(t))
    }

    pub(super) fn draw_paper(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for p in self.papers.iter().filter(|p| p.on(s.t)) {
            p.draw(on, s.cam(), s.t);
        }
    }

    // ------------------------------------------------------------ four mallets

    /// The bar with the four mallets that is on at `t`.
    pub(super) fn four(&self, t: f64) -> Option<&(f64, f64, [f64; 4])> {
        last(&self.fours, t, |f| f.0).filter(|f| t < f.1 + 0.2)
    }

    /// Two mallets in each hand, like a marimbist: they strike one after the other, from the left to the right.
    pub(super) fn draw_four(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(&(from, to, at)) = self.four(s.t) else {
            return;
        };
        let (c, r) = s.ball(s.k);
        let (foe, _) = s.ball(1 - s.k);
        // they open like a fan, and close again
        let open = pop(((s.t - from) / 0.22).clamp(0.0, 1.0)) * (1.0 - ss(to, to + 0.2, s.t));
        if open < 0.05 {
            return;
        }
        let order: [usize; 4] = if foe.0 >= c.0 { [0, 1, 2, 3] } else { [3, 2, 1, 0] };
        let mut all: Vec<(f64, Mallet)> = Vec::new();
        for (n, &i) in order.iter().enumerate() {
            let side = i as f64 - 1.5;
            let sway = 0.06 * dmath::sin(TAU * s.t / s.beat + i as f64);
            let a = -PI / 2.0 + (0.55 * side + sway) * open;
            let rest = step(c, a, 58.0 * open);
            let age = s.t - at[n];
            // back a little, down on the enemy, and up again
            let (out, hit) = if age < 0.0 {
                (12.0 * ss(-0.24, -0.09, age), ss(-0.08, 0.0, age))
            } else {
                (0.0, 1.0 - pop(((age - 0.05) / 0.2).clamp(0.0, 1.0)))
            };
            let up = step(rest, a, out);
            let on_foe = (foe.0 + 7.0 * side, foe.1 - 17.0);
            let head = lerp_p(up, on_foe, hit);
            let flat = 1.0
                + if (0.0..0.4).contains(&age) {
                    0.18 * spring(age, 5.0, 10.0)
                } else {
                    0.0
                };
            let hand = grip((c.0 + 6.0 * side, c.1 + 2.0), 0.8 * r, head);
            let m = Mallet {
                flat,
                stick: 4.0,
                grip: 0.46,
                ..Mallet::new(hand, head, 10.5 * open.min(1.0))
            };
            all.push((hit, m));
        }
        // whoever strikes lies on top
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, m) in all {
            let mut paper: Can = m.paper();
            m.draw(&mut paper);
            paper.outline();
            paper.lay(on);
        }
    }

    // ------------------------------------------------------------ posts and ropes

    pub(super) fn boing(&self, t: f64) -> bool {
        self.boings.iter().any(|b| (0.0..0.6).contains(&(t - b.0)))
    }

    /// The post trembles: arcs to both sides of it.
    pub(super) fn draw_boings(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for &(t0, which) in self.boings.iter().filter(|b| (0.0..0.6).contains(&(s.t - b.0))) {
            let age = s.t - t0;
            let u = age / 0.6;
            let c = s.px(corner(which), 0.62 * POST_H);
            let mut pts = Vec::new();
            for side in [-1.0, 1.0] {
                for i in 0..3 {
                    let far = 11.0 + 7.0 * f64::from(i) + 3.0 * dmath::sin(TAU * 9.0 * age + f64::from(i));
                    let long = (15.0 - 3.0 * f64::from(i)) * (1.0 - u);
                    let n = long.round() as i64;
                    for j in -n..=n {
                        let v = j as f64 / long.max(1.0);
                        pts.push((
                            (c.0 + side * (far - 4.0 * v * v)).round() as i64,
                            (c.1 + j as f64).round() as i64,
                        ));
                    }
                }
            }
            marks::trace(on, &mut pts, b'y');
        }
    }

    /// A star runs from the post down each of its ropes.
    pub(super) fn draw_twangs(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        for &(t0, which) in self.boings.iter().filter(|b| (0.0..TWANG).contains(&(s.t - b.0))) {
            let v = (s.t - t0) / TWANG;
            if v < 1.0 {
                for (side, to_end) in ropes_at(which) {
                    let (a, b) = ROPE_SIDES[side];
                    let along = if to_end { v } else { 1.0 - v };
                    let (a, b) = (bf_picture::scene::CORNERS[a], bf_picture::scene::CORNERS[b]);
                    let q = [lerp(a[0], b[0], along), lerp(a[1], b[1], along)];
                    let p = s.px(q, ROPE_Y[2]);
                    marks::impact(on, p, 11.0, 0.03 + 0.1 * v, 40 + (30.0 * v) as u64);
                }
            }
        }
    }

    /// How far a rope gives outward: where the wool sinks into it, and where a twang runs along it.
    pub(super) fn give(&self, side: usize, y: f64, t: f64, u: f64) -> f64 {
        let mut out = 0.0;
        for b in self
            .whacks
            .iter()
            .filter(|b| b.what == ROPE && (-0.06..SWINGS).contains(&(t - b.t)))
        {
            let Some((s, uc)) = rope_of(b.at) else { continue };
            if s != side {
                continue;
            }
            let age = t - b.t;
            // it takes the head in, holds it, and throws it back
            let k = if age < 0.12 {
                ss(-0.06, 0.05, age)
            } else {
                spring(age - 0.12, 3.6, 4.0)
            };
            let q = (u - uc) / 0.17;
            out += 0.62 * k * dmath::exp(-q * q) * (1.0 - 0.45 * (y - ROPE_Y[1]).abs());
        }
        for &(t0, which) in self.boings.iter().filter(|b| (0.0..SWINGS).contains(&(t - b.0))) {
            for (s, to_end) in ropes_at(which) {
                if s != side {
                    continue;
                }
                let along = if to_end { u } else { 1.0 - u };
                let age = t - t0;
                let q = (along - age / TWANG) / 0.13;
                out += 0.34 * dmath::exp(-q * q);
                // the whole rope hums behind it
                if along < age / TWANG {
                    out += 0.09 * dmath::sin(PI * u) * dmath::exp(-4.0 * age) * dmath::sin(TAU * 7.0 * age);
                }
            }
        }
        out
    }
}

/// `r` pixels up the back of the enemy's head at `t`: the side the Marimba does not see.
pub(super) fn back_of_head(s: &Scene<'_>, t: f64, r: f64) -> P2 {
    let q = s.poses.at(t);
    let c = s.px(s.was(1 - s.k, t), DOWN + q.foe_z);
    let me = s.px(s.was(s.k, t), DOWN);
    let l = dist(c, me).max(1.0);
    (c.0 + (c.0 - me.0) / l * r, c.1 + (c.1 - me.1) / l * r - 6.0)
}

/// The two ropes that end at corner `which`, and whether each begins there (or ends there).
fn ropes_at(which: i64) -> [(usize, bool); 2] {
    // (sides: left to near, near to right, right to top, top to left)
    match which.rem_euclid(4) {
        0 => [(2, false), (3, true)],
        1 => [(1, false), (2, true)],
        2 => [(0, false), (1, true)],
        _ => [(3, false), (0, true)],
    }
}

/// The rope next to a place in the ring, and how far along it that is.
fn rope_of(q: W2) -> Option<(usize, f64)> {
    let u = |v: f64| ((v + A) / (2.0 * A)).clamp(0.0, 1.0);
    let (x, z) = (q[0], q[1]);
    if !(x.is_finite() && z.is_finite()) {
        return None;
    }
    Some(if x.abs() > z.abs() {
        if x > 0.0 { (1, 1.0 - u(z)) } else { (3, u(z)) }
    } else if z > 0.0 {
        (0, u(x))
    } else {
        (2, 1.0 - u(x))
    })
}

/// How deep something at a place in the ring lies, for whoever puts it into the painter's list.
#[allow(dead_code)] // for the turns to come
pub(super) fn deep_at(s: &Scene<'_>, q: W2, h: f64) -> f64 {
    deep(s.cam(), q, h)
}

/// Which side of the picture a blow goes to.
#[allow(dead_code)]
pub(super) fn side_of(b: &Blow) -> f64 {
    right(b.way)
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value::{Float as F, Int as I};
    use bf_picture::scene::CORNERS;

    use super::super::act::tests::event;
    use super::*;

    #[test]
    fn the_ropes_of_a_corner_begin_and_end_there() {
        for which in 0..4 {
            for (side, begins) in ropes_at(which) {
                let (a, b) = ROPE_SIDES[side];
                assert_eq!(CORNERS[if begins { a } else { b }], corner(which));
            }
        }
        // (halfway along each side)
        for (side, &(a, b)) in ROPE_SIDES.iter().enumerate() {
            let q = [
                CORNERS[a][0] * 0.7 + CORNERS[b][0] * 0.3,
                CORNERS[a][1] * 0.7 + CORNERS[b][1] * 0.3,
            ];
            let (s, u) = rope_of(q).expect("a rope");
            assert!(s == side && (u - 0.3).abs() < 0.05, "{side}: {s} {u}");
        }
    }

    #[test]
    fn the_four_mallets_have_their_strikes() {
        let mut h = Hits::default();
        h.read(&event(9.9, "mb_bar", &[I(5), I(2), F(10.0), F(10.5), I(1), F(0.0)]));
        for i in 0..4 {
            let t = 10.4 + 0.4 * f64::from(i);
            h.read(&event(t, "mb_whack", &[F(0.0), F(1.0), I(FOUR), F(0.0), F(1.0)]));
        }
        h.finish();
        let f = h.four(10.2).expect("a fan");
        assert!((f.2[3] - 11.6).abs() < 1e-9 && (f.1 - 11.9).abs() < 1e-9);
        assert!(h.four(9.95).is_none() && h.four(12.2).is_none());
        // broken off before the first
        let mut h = Hits::default();
        h.read(&event(9.9, "mb_bar", &[I(5), I(2), F(10.0), F(10.5), I(1), F(0.0)]));
        h.finish();
        assert!(h.four(10.5).is_some() && h.four(11.5).is_none());
    }

    #[test]
    fn a_dent_is_deepest_at_the_blow_and_goes() {
        let mut h = Hits::default();
        h.read(&event(2.0, "mb_whack", &[F(0.0), F(1.0), I(ENEMY), F(0.0), F(1.0)]));
        h.finish();
        assert_eq!(h.dent(1.99), 0.0);
        assert!((h.dent(2.0) - 0.46).abs() < 1e-6 && h.dent(3.5).abs() < 0.01);
        assert!(h.flat(2.05) > 0.15 && h.flat(4.0).abs() < 0.01);
        assert!(h.star(2.1) && !h.star(2.6) && h.paper(2.5));
    }
}
