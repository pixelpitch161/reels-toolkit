//! The end. It has won: it strikes a pose for the photograph, and the Dad, who has had everything on the head in this fight,
//! lowers his camera for the first time. Now it is THE DAD'S TURN. It has lost: its own ball bursts into sweets, the children
//! are on them, Grandma takes one, and the bandana sails down over the winner's eyes. (The win's people are in `turn.rs`.)
//!
//! When everything happens is in `when.rs`, for the sound too.

use std::f64::consts::FRAC_PI_4;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Eyes, Pose, Poses, Scene, Thing};
use super::can::{On, Paper, Seen};
use super::gear::{self, Held, hop};
use super::heap::{self, beside};
use super::kids::{Kid, MANY, rim};
use super::kit::{P2, W2, deep, lerp, lerp2, pop, rnd, spring, ss};
use super::marks::{self, Paperburst};
use super::props::{Bandana, Mallet};
use super::sprites::{Lay, sprite, sweet};
use super::turn::DadsTurn;
use crate::fighters::marimba::when::When;

/// How many sweets are in a Marimba.
const SWEETS: usize = 64;
/// How many of the children stay with the winner.
const STAY: usize = 9;

/// The end of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Finale {
    when: Option<When>,
    won: bool,
    /// Where the loser was, and where each child is that is in the ring already.
    at: W2,
    from: Vec<Kid>,
    turn: DadsTurn,
    /// Its first word in this fight: the camera's jolts of the end are asked with it.
    first: f64,
}

/// What it draws, by number: from `KID` on the children, from `AIR` on the sweets that are in the air.
const GRANDMA: u32 = 0;
const MALLET: u32 = 1;
const CLOTH: u32 = 2;
const CLOTH_BACK: u32 = 3;
const PAPER: u32 = 4;
const KID: u32 = 100;
const AIR: u32 = 1000;

/// A child that comes in at the end: from where it is, or over its own rope, to `to` (from `t0` to `t1`).
pub(super) fn arrives(from: &[Kid], who: usize, to: W2, t0: f64, t1: f64, t: f64) -> Option<Kid> {
    if let Some(a) = from
        .iter()
        .find(|a| a.who == who)
        .filter(|a| !a.outside() && a.h > -0.1)
    {
        let u = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
        let run = Kid::runs(who, a.at, to, u, t, false);
        return Some(Kid {
            h: run.h + a.h * (1.0 - ss(0.0, 0.3, u)),
            ..run
        });
    }
    if t < t0 {
        return None;
    }
    let side = (0..4)
        .min_by(|a, b| {
            let d = |s: &usize| {
                let q = rim(*s, to[usize::from(s.is_multiple_of(2))], 3.0);
                dmath::hypot(q[0] - to[0], q[1] - to[1])
            };
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0);
    let a = to[usize::from(side % 2 == 0)] + 1.6 * (rnd(1300 + who as u64, 1) - 0.5);
    let over = lerp(t0, t1, 0.62);
    if t < over {
        return Some(Kid::comes(who, side, a, (t - t0) / (over - t0)));
    }
    let u = (t - over) / (t1 - over);
    let land = Kid::comes(who, side, a, 1.0).at;
    Some(Kid::runs(who, land, to, u.min(1.0), t, false))
}

impl Finale {
    /// The children that the K.O. finds in the ring.
    pub(super) fn finds(&mut self, all: Vec<Kid>) {
        self.turn.finds(&all);
        self.from = all;
    }

    /// The win's clock and people, once the fight is over.
    fn turn(&self) -> Option<&DadsTurn> {
        self.won.then_some(&self.turn)
    }

    /// The end's own time: nothing before the K.O.'s freeze is over, nothing when all is put away.
    fn on(&self, s: &Scene<'_>) -> Option<(&When, f64)> {
        let w = self.when.as_ref()?;
        (s.f.t >= w.t_hs && s.f.t < w.away).then_some((w, s.f.t))
    }

    /// What of the pose the end changes: the Marimba shows us its face; and when the blow has shifted the bandana, its eyes.
    pub(super) fn poses(&self, q: &mut Pose, t: f64) {
        let Some(w) = self.when.filter(|w| self.won && t >= w.t_hs && t < w.away) else {
            return;
        };
        let u = ss(w.t_hs, w.t_hs + 0.4, t);
        q.look += bf_core::py::wrap_pi(FRAC_PI_4 - q.look) * u;
        q.eyes = if t >= w.bonk { Eyes::Headband } else { Eyes::Blind };
    }

    /// How the winner's ball is drawn after the K.O.: what the end does to it.
    pub(super) fn body(&self, p: &PictureCtx, kk: usize, t: f64, at: W2) -> Option<Ball> {
        let w = self.when.filter(|w| t >= w.t_hs && t < w.away + 0.4)?;
        if kk != p.win {
            return None;
        }
        if self.won {
            return Some(self.turn.body(&w, at, p.p_ko[kk], t));
        }
        let age = t - w.blinds();
        if age < 0.0 {
            return None;
        }
        // (a red cloth over its eyes: it starts, and feels about)
        Some(Ball {
            turn: 0.0,
            ..Ball::up(0.12 * hop(age / 0.2)).press(0.2 * spring(age - 0.02, 4.0, 5.0))
        })
    }

    /// How far the winner's ball has turned by it.
    pub(super) fn turned(&self, p: &PictureCtx, kk: usize, t: f64) -> f64 {
        self.body(p, kk, t, [0.0; 2]).map_or(0.0, |b| b.turn)
    }

    /// The photograph, over the finished picture.
    pub(super) fn photo(&self, s: &Scene<'_>, img: &mut Img<u8>) {
        if let (Some(turn), Some((w, t))) = (self.turn(), self.on(s)) {
            turn.photo(w, s, img, t);
        }
    }

    // ------------------------------------------------------------ it was the piñata

    /// Sweet `i` that was in it: where it comes to lie, when, and when a child has it.
    fn sweet(&self, w: &When, i: usize) -> (W2, f64, f64) {
        let sd = 6000 + 9 * i as u64;
        let a = TAU * rnd(sd, 1);
        let r = 0.5 + 2.7 * rnd(sd, 2);
        let q = [self.at[0] + r * dmath::cos(a), self.at[1] + r * dmath::sin(a)];
        let hold = |v: f64| v.clamp(-2.65, 2.65);
        let lies = w.lands() + 0.35 * (rnd(sd, 3) - 0.6);
        let gone = if i == 0 {
            w.takes_one()
        } else {
            lerp(w.dives() + 0.1, w.takes_one() + 0.5, rnd(sd, 4))
        };
        ([hold(q[0]), hold(q[1])], lies, gone)
    }

    /// The one that Grandma takes: it lies to the left of the ring's middle.
    fn one(&self) -> W2 {
        beside([0.0; 2], -1.55, 0.55)
    }

    fn sweets(&self, s: &Scene<'_>, w: &When, t: f64, air: bool, on: &mut dyn Paper) {
        for i in 0..SWEETS {
            let (mut to, lies, gone) = self.sweet(w, i);
            if i == 0 {
                to = self.one();
            }
            let sd = 6000 + 9 * i as u64;
            let which = (rnd(sd, 5) * 10.0) as i64;
            if t < lies {
                if air {
                    let v = ((t - w.t_hs) / (lies - w.t_hs)).clamp(0.0, 1.0);
                    let high = 1.6 + 2.6 * rnd(sd, 6);
                    let q = lerp2(self.at, to, v);
                    heap::lay(
                        s,
                        on,
                        which,
                        q,
                        R * (1.0 - v) + 4.0 * high * v * (1.0 - v),
                        1.0,
                        8.0 * v + 6.0 * rnd(sd, 7),
                    );
                }
                continue;
            }
            let v = (t - gone) / 0.18;
            if v >= 1.0 {
                continue;
            }
            if v >= 0.0 {
                if air {
                    heap::lay(s, on, which, to, 1.0 * v, 1.0 - ss(0.4, 1.0, v), 3.0 * v);
                }
                continue;
            }
            if !air {
                // (one small bounce, and it lies)
                let h = 0.3 * hop((t - lies) / 0.16);
                let c = s.px(to, h);
                marks::shade(on, s.cam(), to, 0.24, 0.35);
                sweet(which).draw(
                    on,
                    (c.0, c.1 - 4.0),
                    &Lay {
                        th: 0.5 * (rnd(sd, 8) - 0.5),
                        edge: true,
                        ..Lay::default()
                    },
                );
            }
        }
    }

    /// The children after a loss: they dive on it all, and most of them go home with their arms full.
    fn divers(&self, s: &Scene<'_>, w: &When, t: f64) -> Vec<Kid> {
        (0..MANY - 8)
            .filter_map(|who| {
                let sd = 6700 + 11 * who as u64;
                let (q, ..) = self.sweet(w, 1 + who);
                // (not where the winner comes to stand)
                let far = dmath::hypot(q[0], q[1]).max(0.01);
                let q = if far < 1.5 {
                    [q[0] * 1.5 / far, q[1] * 1.5 / far]
                } else {
                    q
                };
                let t0 = w.t_hs + 0.22 + 0.4 * rnd(sd, 1);
                let there = w.dives() + 0.42 * rnd(sd, 2);
                let leaves = w.takes_one() + 0.9 * rnd(sd, 3);
                if t < there {
                    let to = Kid::scuffles(who, q, 0.7, there).at;
                    return arrives(&self.from, who, to, t0, there, t);
                }
                if t < leaves {
                    return Some(Kid::scuffles(who, q, 0.7, t));
                }
                let was = Kid::scuffles(who, q, 0.7, leaves).at;
                if who < STAY {
                    // these stay, and hop round whoever has won
                    let a = TAU * (who as f64 + 0.5) / STAY as f64;
                    let to = beside([0.0; 2], 2.35 * dmath::cos(a), 1.75 * dmath::sin(a));
                    let u = ((t - leaves) / 0.5).min(1.0);
                    if u < 1.0 {
                        return Some(Kid::runs(who, was, to, u, t, true));
                    }
                    let left = dmath::cos(a) > 0.0;
                    return Some(cheers(who, to, left, t, s.beat));
                }
                let side = who % 4;
                let along = 5.0 * (rnd(sd, 4) - 0.5);
                let u = (t - leaves) / 0.55;
                if u < 1.0 {
                    return Some(Kid::runs(who, was, rim(side, along, 2.35), u, t, true));
                }
                let v = (t - leaves - 0.55) / 0.36;
                (v < 1.0).then(|| Kid::goes(who, side, along, v))
            })
            .collect()
    }

    /// Grandma after a loss: she walks in as if there were nobody else, takes one sweet, and puts it into her handbag.
    fn grandma(&self, s: &Scene<'_>, w: &When, t: f64, on: &mut dyn Paper) {
        let stands = beside(self.one(), -0.42, -0.1);
        let door = rim(0, stands[1] + 0.4, 3.75);
        let (t0, there) = (w.t_hs + 0.45, w.takes_one() - 0.32);
        let goes = w.takes_one() + 0.75;
        let gone = goes + 1.5;
        if t < t0 || t > gone {
            return;
        }
        let step = if (t * 6.0).rem_euclid(2.0) < 1.0 {
            "walk0"
        } else {
            "walk1"
        };
        let bob = 0.05 * hop((t * 6.0).fract());
        let (q, h, name, left) = if t < there {
            let u = (t - t0) / (there - t0);
            (lerp2(door, stands, u), bob + 1.5 * hop(u / 0.4), step, false)
        } else if t < w.takes_one() - 0.16 {
            (stands, 0.0, "walk0", false)
        } else if t < w.takes_one() + 0.2 {
            (stands, 0.0, "bend", false)
        } else if t < goes {
            (stands, 0.0, "bag", false)
        } else {
            let u = (t - goes) / (gone - goes);
            (lerp2(stands, door, u), bob + 1.5 * hop((u - 0.6) / 0.4), step, true)
        };
        let c = s.px(q, h);
        let me = sprite(&format!("grandma_{name}"));
        let lay = Lay::facing(left);
        me.draw(on, c, &lay);
        if name.starts_with("walk") {
            sprite("handbag").draw(on, me.hand_at(c, left), &lay);
        }
    }

    /// The bandana after a loss: up with the burst, and then down like a leaf, over the winner's eyes. Where it is, how it
    /// is tilted, and how fast it goes (`None` when it is on).
    fn sails(&self, s: &Scene<'_>, w: &When, t: f64) -> Option<Bandana> {
        let win = 1 - s.k;
        if t >= w.blinds() {
            return None;
        }
        let (c, r) = s.ball(win);
        let on = (c.0, c.1 - 11.0 * r / gear::DRAWN);
        let place = |t: f64| -> P2 {
            let up = ((t - w.t_hs) / 0.6).clamp(0.0, 1.0);
            let top = s.px(self.at, 0.8 + 5.2 * (1.0 - (1.0 - up) * (1.0 - up)));
            let u = ((t - w.t_hs - 0.6) / (w.blinds() - w.t_hs - 0.6)).clamp(0.0, 1.0);
            let sway = 46.0 * dmath::sin(TAU * 1.5 * u) * (1.0 - u) * ss(0.0, 0.15, u);
            // (at each turn it hangs in the air for a moment, as a leaf does)
            let v = u - 0.05 * dmath::sin(TAU * 3.0 * u);
            (lerp(top.0, on.0, ss(0.0, 1.0, u)) + sway, lerp(top.1, on.1, v))
        };
        let (a, b) = (place(t - 0.04), place(t));
        let v = ((b.0 - a.0) / 0.04, (b.1 - a.1) / 0.04);
        let fast = |v: f64| (v / 260.0).clamp(-1.0, 1.0);
        Some(Bandana {
            at: b,
            w: 52.0,
            h: 15.0,
            v: (fast(v.0), fast(v.1)),
            wave: 13.0 * t,
            tilt: 0.5 * fast(v.0),
            eyes: false,
            ..Bandana::on(b, 0.5 * PI)
        })
    }

    /// The bandana on the winner.
    fn worn(&self, s: &Scene<'_>, w: &When, t: f64) -> Option<Bandana> {
        let win = 1 - s.k;
        if t < w.blinds() || !s.seen(win) {
            return None;
        }
        // (it looks about: where has everybody gone?)
        let look = ((t - w.blinds()) / (4.0 * s.beat)).floor() as i64 % 2 == 0;
        let face = 0.5 * PI + if look { 0.5 } else { -0.5 };
        let b = gear::bandana(s, win, face, false);
        let k = pop((t - w.blinds()) / 0.2 + 0.5) * (1.0 - ss(w.away - 0.25, w.away - 0.02, t));
        (k > 0.1).then_some(Bandana {
            h: b.h * k,
            w: b.w * lerp(0.85, 1.0, k),
            tail: b.tail * k,
            ..b
        })
    }

    /// Its mallet: nobody holds it any more.
    fn fallen(&self, s: &Scene<'_>, w: &When, t: f64) -> (Mallet, f64) {
        let to = beside([0.0; 2], 1.7, 1.15);
        let v = ((t - w.t_hs) / 0.7).clamp(0.0, 1.0);
        let q = lerp2(self.at, to, v);
        let after = t - w.t_hs - 0.7;
        let h = 0.35
            + 0.6 * (1.0 - v)
            + 4.0 * 2.2 * v * (1.0 - v)
            + 0.4 * hop(after / 0.22)
            + 0.12 * hop((after - 0.22) / 0.13);
        let th = -0.45 + TAU * 1.5 * (1.0 - v) + 0.12 * spring(after, 4.0, 7.0);
        let head = s.px(q, h);
        let k = 1.0 - ss(w.away - 0.25, w.away, t);
        let hand = (
            head.0 + 56.0 * k * dmath::cos(th),
            head.1 + 56.0 * k * dmath::sin(th).max(-1.0) * 0.8,
        );
        (Mallet::new(hand, head, 18.0 * k), deep(s.cam(), q, h))
    }

    fn burst(&self, w: &When) -> Paperburst {
        Paperburst {
            t: w.t_hs,
            at: self.at,
            h: 0.8,
            way: [0.0; 2],
            n: 110,
            fast: 3.0,
            seed: 640,
        }
    }

    /// All the children that are to be seen.
    fn children(&self, s: &Scene<'_>) -> Vec<Kid> {
        let Some((w, t)) = self.on(s) else {
            return Vec::new();
        };
        let all = match self.turn() {
            Some(turn) => turn.children(w, t),
            None => self.divers(s, w, t),
        };
        let k = 1.0 - ss(w.away - 0.22, w.away - 0.02, t);
        all.into_iter()
            .map(|c| Kid {
                k: (c.k.0 * k, c.k.1 * k),
                ..c
            })
            .collect()
    }
}

/// A child that hops for joy, on its own beats, its arms in the air.
pub(super) fn cheers(who: usize, at: W2, left: bool, t: f64, beat: f64) -> Kid {
    let late = 0.5 * (who % 2) as f64 + 0.12 * rnd(1400 + who as u64, 1);
    let u = (t / beat + late).rem_euclid(1.0);
    let up = hop(u / 0.6);
    Kid {
        h: 0.42 * up,
        k: (1.0 - 0.06 * up, 1.0 + 0.08 * up - 0.1 * hop((u - 0.6) / 0.3)),
        ..Kid::stands(who, at, if u < 0.62 { "up" } else { "stand" }, left)
    }
}

impl Act for Finale {
    fn read(&mut self, _: &Event) {}

    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        let w = When::new(&p.show.grid, p.t_hs);
        self.won = p.win == k;
        self.at = p.p_ko[p.lose];
        self.when = Some(w);
        self.first = poses.all().first().map_or(0.0, |q| q.t);
        self.turn.finish(p.show.grid.beat, poses.at(p.t_ko).dad);
    }

    fn takes(&self, s: &Scene<'_>, what: Thing) -> bool {
        if what == Thing::Dad {
            // (at his own place he comes up again when everything is put away)
            return self.won && self.when.is_some_and(|w| s.f.t >= w.t_hs && s.f.t < w.away + 0.3);
        }
        let Some((w, t)) = self.on(s) else {
            return false;
        };
        match what {
            Thing::Mallet => self.won && t >= w.offers() - 0.02,
            _ => false,
        }
    }

    fn mallet(&self, s: &Scene<'_>, q: Held) -> Option<Option<Held>> {
        // (it has it back when the video begins again)
        let w = self.when.filter(|w| self.won && s.f.t >= w.away)?;
        Some(Some(Held {
            k: q.k * pop((s.f.t - w.away) / 0.3),
            ..q
        }))
    }

    fn eyes(&self, s: &Scene<'_>) -> Option<&'static str> {
        (self.won && self.on(s).is_some_and(|(w, t)| t >= w.bonk)).then_some("dizzy")
    }

    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some((w, t)) = self.on(s) else {
            return;
        };
        let all = self.children(s);
        match self.turn() {
            Some(turn) => turn.floor(w, s, t, on),
            None => {
                self.sweets(s, w, t, false, on);
                marks::dust(on, s.cam(), self.at, t - w.t_hs, 0.6, 16, 2.2, 650);
            }
        }
        for c in &all {
            c.shade(s, on);
        }
        for c in all.iter().filter(|c| c.outside()) {
            c.draw(s.p, s.cam(), on);
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some((w, t)) = self.on(s) else {
            return Vec::new();
        };
        let mut all: Vec<(f64, u32)> = self
            .children(s)
            .iter()
            .filter(|c| !c.outside())
            .map(|c| (c.deep(s.cam()), KID + c.who as u32))
            .collect();
        if let Some(turn) = self.turn() {
            all.extend(turn.layers(w, s, t));
            return all;
        }
        let win = s.depth(1 - s.k);
        all.push((f64::MIN, PAPER));
        all.push((deep(s.cam(), beside(self.one(), -0.42, -0.1), 0.3), GRANDMA));
        all.push((self.fallen(s, w, t).1, MALLET));
        if t >= w.blinds() {
            all.push((win + 0.01, CLOTH_BACK));
            all.push((win - 0.01, CLOTH));
        } else {
            all.push((win.min(deep(s.cam(), self.at, 1.0)) - 2.0, CLOTH));
        }
        if t < w.takes_one() + 0.8 {
            all.push((win - 1.0, AIR));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let Some((w, t)) = self.on(s) else {
            return;
        };
        if (KID..AIR).contains(&layer) {
            if let Some(c) = self.children(s).iter().find(|c| c.who as u32 == layer - KID) {
                let z = c.deep(s.cam());
                c.draw(s.p, s.cam(), &mut On { fr, z });
            }
            return;
        }
        if let Some(turn) = self.turn() {
            turn.draw(w, s, t, layer, fr);
            return;
        }
        let on = &mut On { fr, z: f64::MAX };
        match layer {
            GRANDMA => self.grandma(s, w, t, on),
            MALLET => {
                let (m, z) = self.fallen(s, w, t);
                on.z = z;
                if m.r > 1.0 {
                    let mut paper = m.paper();
                    m.draw(&mut paper);
                    paper.outline();
                    paper.lay(on);
                }
            }
            CLOTH | CLOTH_BACK => {
                let Some(b) = self.sails(s, w, t).or_else(|| self.worn(s, w, t)) else {
                    return;
                };
                let mut paper = b.paper();
                if layer == CLOTH {
                    b.front(&mut paper);
                } else {
                    b.behind(&mut paper);
                }
                paper.outline();
                paper.lay(on);
            }
            PAPER => {
                self.burst(w).draw(on, s.cam(), t);
                let c = s.px(self.at, R);
                marks::rays(on, c, 26.0, 104.0, 13, (t - w.t_hs) / 0.36, 660);
                marks::impact(on, c, 50.0, t - w.t_hs, 670);
            }
            AIR => self.sweets(s, w, t, true, on),
            _ => {}
        }
    }

    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {
        // (the winner of a lost fight still has its health ring for a moment)
        for c in self.children(s) {
            on.z = c.deep(s.cam());
            c.draw(s.p, s.cam(), on);
        }
    }

    fn lasts(&self) -> f64 {
        self.when.map_or(0.0, |w| w.away - w.t_hs + 0.4)
    }

    fn shakes(&self, e: &Event) -> Vec<(f64, f64)> {
        match self.when.filter(|_| e.kind == "mb_pose" && e.t == self.first) {
            Some(w) if self.won => vec![(w.bonk, 3.6)],
            Some(w) => vec![(w.t_hs, 3.0)],
            None => Vec::new(),
        }
    }
}
