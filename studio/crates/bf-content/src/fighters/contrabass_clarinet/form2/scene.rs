//! The picture of a frame, layer by layer, from far to near:
//!
//! 1. on the floor and behind it (`Item::Floor`): the fog with whatever looks out of it, foam, shadows, the tow rope, the fog's pale
//!    puffs over the rope's end;
//! 2. BIGGER BOAT's ship, once it stands before the fog, behind both balls;
//! 3. in the painter's own order with the balls: the mine, its column of water, the tug's far half and its near half;
//! 4. smoke, stars and the falling anchor, before everything in the ring;
//! 5. the kraken's arms, over the ropes ([`Second::over`]).

use bf_core::dmath as dm;
use bf_picture::camera::Cam;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Payload};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::canvas::{Canvas, P2};
use super::fog::{self, Bank};
use super::kraken::{self, Pupil};
use super::mine::{self, Mine};
use super::show::{self, W2, go, jolt, spot};
use super::tug::Drawn;
use super::{AT, Boat, GIVES_UP, POST, POST_TOP, RP, STRAINS, Second, depth, mix, px, rope, scale, ship, water};

/// A ball with its health ring, in pixels at scale 1.
const RINGED: f64 = 31.0;
/// How long the wake is (seconds), and how often it is looked up.
const WAKE: f64 = 0.95;
const EVERY: f64 = 0.04;
/// Seconds between two puffs of smoke, and how long one lasts.
const CHUG: f64 = 0.2;
const SMOKE: f64 = 0.95;
/// The size of the ship where it waits behind the post, and how far over the post's top the foot of its stem is there (the fog
/// hides it).
const MOORED: f64 = 0.37;
const BERTH: f64 = 13.0;
/// How high an enemy is (ring units) when it throws no shadow of its own any more but the small one drawn here.
pub(super) const ALOFT: f64 = 0.45;

/// What the tug hands the painter.
enum Item {
    Floor,
    Ship,
    Column,
    Mine,
    Back,
    Front,
    Air,
}

/// One frame of it, kept from one hook to the next.
pub(super) struct Now {
    boat: Option<(Boat, Drawn)>,
    /// How deep the tug, the enemy and the ship are painted.
    deep: f64,
    foe_deep: f64,
    rope: Canvas,
    arms: Option<Arms>,
    anchor: Option<Canvas>,
}

/// The kraken's arms this frame.
struct Arms {
    /// Up in the air, or on whoever they have hit: over everything.
    free: Canvas,
    /// Flat on the floor, and where: whoever stands before them hides them.
    lying: Canvas,
    line: f64,
    /// The arm that holds the enemy: the part behind the ball, the part before it.
    behind: Canvas,
    before: Canvas,
}

/// The ship this frame: the stem's foot, its scale, whether it is out of the fog.
struct Ship {
    at: P2,
    k: f64,
    bow: ship::Bow,
    out: bool,
}

fn lay(arr: &mut Img<f32>, a: f64, g: impl Fn(&mut Canvas)) {
    let mut c = Canvas::screen();
    g(&mut c);
    c.lay(arr, a);
}

/// Lays `c` on the picture where `on` says so.
fn lay_where(c: &Canvas, arr: &mut Img<f32>, on: impl Fn(f64, f64) -> bool) {
    c.each(|x, y, col| {
        if x >= 0
            && y >= 0
            && (x as usize) < arr.w
            && (y as usize) < arr.h
            && on(f64::from(x) + 0.5, f64::from(y) + 0.5)
        {
            for (v, s) in arr.px_mut(x as usize, y as usize).iter_mut().zip(col) {
                *v = f32::from(s);
            }
        }
    });
}

fn far(a: P2, b: P2) -> f64 {
    dm::hypot(a.0 - b.0, a.1 - b.1)
}

impl Second {
    pub(super) fn now<'a>(&self, p: &PictureCtx, f: &'a FrameCtx<'_>) -> Option<&'a Now> {
        f.memo[self.k]
            .get_or_init(|| Box::new(self.make(p, f)))
            .downcast_ref::<Option<Now>>()?
            .as_ref()
    }

    fn make(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Now> {
        let st = &f.fs[self.k];
        let q = [*st.extra.get(AT[0])?, *st.extra.get(AT[1])?];
        let boat = self.boat(p, f.cam, f.t, q);
        // (folded up it hangs on its rope all the same)
        let packet = super::folded(st).then(|| px(f.cam, st.p, R + st.lift));
        let foe = &f.fs[1 - self.k];
        let foe_h = foe.paint_h.unwrap_or(R + foe.lift);
        let foe_deep = f.cam.depth(&[bf_picture::scene::to_world(foe.p[0], foe.p[1], foe_h)])[0] - foe.air_bias;
        Some(Now {
            deep: depth(f.cam, boat.map_or(q, |b| b.at)),
            foe_deep,
            rope: self.tow(f, boat.as_ref(), packet),
            arms: self.arms(f),
            anchor: self.anchor(f),
            boat: boat.filter(|_| packet.is_none()).map(|b| (b, b.tug.draw())),
        })
    }

    /// Where the tug was at the video's time `t`.
    fn was(&self, p: &PictureCtx, cam: &Cam, t: f64) -> Option<Boat> {
        let s = &self.show;
        let at = if (s.t_fight..s.t_hs).contains(&t) {
            Second::fight(p, self.k, t)
        } else {
            let st = p.fighter(self.k, t);
            [*st.extra.get(AT[0])?, *st.extra.get(AT[1])?]
        };
        self.boat(p, cam, t, at)
    }

    pub(in super::super) fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = vec![(f64::MAX, Box::new(Item::Floor))];
        let r = self.show.run(f.t);
        let Some(n) = self.now(p, f) else { return out };
        if self.ship(f.cam, f.t).is_some_and(|s| s.out) {
            out.push((n.deep.max(n.foe_deep) + 0.2, Box::new(Item::Ship)));
        }
        if let Some((b, _)) = self.show.column(r) {
            let own = depth(f.cam, b.1);
            let rider = match b.2 {
                1 => n.deep,
                2 => n.foe_deep,
                3 => n.deep.max(n.foe_deep),
                _ => own,
            };
            out.push((own.max(rider) + 0.06, Box::new(Item::Column)));
        }
        if let Some((q, _, _)) = self.show.mines.iter().rev().find_map(|m| m.at(r)) {
            out.push((depth(f.cam, q), Box::new(Item::Mine)));
        }
        if n.boat.as_ref().is_some_and(|b| !b.0.in_fog) {
            out.push((n.deep + 0.03, Box::new(Item::Back)));
            out.push((n.deep - 0.03, Box::new(Item::Front)));
        }
        out.push((f64::MIN, Box::new(Item::Air)));
        out
    }

    pub(in super::super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let Some(n) = self.now(p, f) else { return };
        let mut arr = fr.array();
        let r = self.show.run(f.t);
        match item {
            Item::Floor => self.floor(p, f, n, &mut arr),
            Item::Ship => {
                if let Some(s) = self.ship(f.cam, f.t) {
                    lay(&mut arr, 1.0, |c| ship::bow(c, s.at.0, s.at.1, s.k, &s.bow));
                }
            }
            Item::Column => {
                if let Some((b, u)) = self.show.column(r) {
                    lay(&mut arr, 1.0, |c| {
                        mine::column(c, px(f.cam, b.1, 0.0), u, scale(f.cam, b.1))
                    });
                }
            }
            Item::Mine => lay(&mut arr, 1.0, |c| self.buoy(f, r, c)),
            Item::Back => {
                if let Some((b, d)) = &n.boat {
                    d.back.lay(&mut arr, 1.0);
                    if dm::sin(b.tug.th + std::f64::consts::FRAC_PI_4) < 0.0 {
                        // its stern is nearer to us than the ball: the rope goes back over it
                        lay_where(&n.rope, &mut arr, |x, y| {
                            d.back.get(x.floor() as i32, y.floor() as i32).is_some()
                        });
                    }
                }
            }
            Item::Front => {
                if let Some((_, d)) = &n.boat {
                    d.front.lay(&mut arr, 1.0);
                }
            }
            Item::Air => self.air(p, f, n, &mut arr),
        }
        for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
            *b = *a as u8;
        }
    }

    // ------------------------------------------------------------------------------------------------ floor and fog

    /// The small bank hangs behind the Main Event's health signs; as it grows it comes round them, from the post outward.
    pub(in super::super) fn before_signs(&self, f: &FrameCtx<'_>) -> ((f64, f64), f64) {
        let round = (self.show.wide(f.t) / 0.55).min(1.0);
        (px(f.cam, POST, POST_TOP), 240.0 * round)
    }

    fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, n: &Now, arr: &mut Img<f32>) {
        let (s, cam) = (&self.show, f.cam);
        let r = s.run(f.t);
        let post = px(cam, POST, POST_TOP);
        let (mut back, mut front) = (Canvas::screen(), Canvas::screen());
        let wide = s.wide(f.t);
        let bank = Bank {
            wide,
            // (the winner's name is written over it)
            dark: if s.won {
                0.35 + 0.6 * go(f.t, s.t_hs, s.horn)
            } else {
                0.35
            } * wide,
            bulge: if f.t < s.t_hs { s.bulge(r) } else { self.dragged(f.t) },
            t: f.t,
            lights: s.lights(f.t),
        };
        fog::bank(&mut back, &mut front, post, &bank);
        if let Some(rise) = s.head(r) {
            self.head(f, r, rise, post, &mut back);
        }
        if let Some(v) = self.ship(cam, f.t).filter(|v| !v.out) {
            ship::bow(&mut back, v.at.0, v.at.1, v.k, &v.bow);
        }
        if let Some((b, d)) = &n.boat
            && b.in_fog
        {
            back.stamp(&d.back);
            back.stamp(&d.front);
        }
        back.lay(arr, 1.0);
        self.shadows(p, f, n, arr);
        lay(arr, 1.0, |c| self.foam(p, f, n, c));
        n.rope.lay(arr, 1.0);
        front.lay(arr, 1.0);
    }

    /// The fog's middle bulges as the lost tug is pulled into it.
    fn dragged(&self, t: f64) -> f64 {
        let s = &self.show;
        if s.won {
            0.0
        } else {
            jolt(t, s.t_hs + show::LEFT_BEHIND - 0.2, 0.4).max(0.5 * jolt(t, s.t_hs, 0.4))
        }
    }

    /// The kraken's head: bored, until somebody toots at it.
    fn head(&self, f: &FrameCtx<'_>, r: f64, rise: f64, post: P2, cv: &mut Canvas) {
        let beat = self.show.beat;
        let Some((m, x, _)) = self.show.kraken_at(r) else {
            return;
        };
        let foe = &f.fs[1 - self.k];
        let b = px(f.cam, foe.p, R + foe.lift);
        let look = (
            ((b.0 - post.0) / 110.0).clamp(-1.0, 1.0),
            ((b.1 - post.1 - 40.0) / 160.0).clamp(-0.4, 1.0),
        );
        if m.horn.is_some_and(|t| r >= t) {
            // the whole head jumps
            let jump = m.horn.map_or(0.0, |t| jolt(r, t, 0.3));
            kraken::head(cv, post, (rise + 0.08 * jump).min(1.1), 0.0, Pupil::Round(0.75), look);
            return;
        }
        // it blinks slowly, once in a while, and looks closer at what it has caught
        let blink = jolt(x, 5.6, 0.4).max(jolt(x, 7.45, 0.35));
        let closer = m
            .slams
            .last()
            .map_or(0.0, |q| go(r, q.0 + 0.35 * beat, q.0 + 0.9 * beat));
        let lids = (0.48 - 0.30 * closer + 0.6 * blink.sqrt()).min(1.0);
        kraken::head(cv, post, rise, lids, Pupil::Bar(1.0), look);
    }

    /// What lies in the shade: under the tug, under who is up in the air, and where an arm is about to come down.
    fn shadows(&self, p: &PictureCtx, f: &FrameCtx<'_>, n: &Now, arr: &mut Img<f32>) {
        let (s, cam) = (&self.show, f.cam);
        let r = s.run(f.t);
        if let Some((m, _, _)) = s.kraken_at(r) {
            for (t, tip, side) in &m.slaps {
                let a = go(r, t - 1.0 * s.beat, t - 0.4 * s.beat) * (1.0 - go(r, t + 0.7 * s.beat, t + 1.1 * s.beat));
                if a > 0.02 {
                    lay(arr, 0.45 * a, |c| {
                        c.poly(&kraken::strip(*side, px(cam, *tip, 0.0), 20.0), [6, 10, 20])
                    });
                }
            }
        }
        if let Some((b, _)) = &n.boat
            && !b.in_fog
        {
            let high = (b.tug.lift / 6.0).clamp(0.0, 1.0);
            let flat = super::Tug {
                at: px(cam, b.at, 0.0),
                ..b.tug
            };
            lay(arr, 0.5 - 0.3 * high, |c| c.poly(&flat.foot(), [4, 8, 16]));
        }
        let foe = &f.fs[1 - self.k];
        if f.in_fight && foe.lift > ALOFT {
            let q = Second::fight(p, 1 - self.k, f.t);
            let k = scale(cam, q) / (1.0 + 0.12 * foe.lift);
            lay(arr, 0.35, |c| c.ellipse(px(cam, q, 0.0), 20.0 * k, 11.0 * k, [0; 3]));
        }
        for (q, high, _) in s.mines.iter().filter_map(|m| m.at(r)) {
            let k = scale(cam, q) / (1.0 + 0.3 * high);
            lay(arr, 0.42, |c| c.ellipse(px(cam, q, 0.0), 27.0 * k, 14.0 * k, [0; 3]));
        }
    }

    /// Foam: the wake, the water before the bow, crowns where something came down.
    fn foam(&self, p: &PictureCtx, f: &FrameCtx<'_>, n: &Now, cv: &mut Canvas) {
        let (s, cam) = (&self.show, f.cam);
        let r = s.run(f.t);
        let Some((b, d)) = &n.boat else { return };
        // (while the picture is frozen the wake is too)
        let t = if (s.t_ko..s.t_hs).contains(&f.t) { s.t_ko } else { f.t };
        let mut path: Vec<(P2, f64, f64)> = vec![];
        let mut last: Option<P2> = None;
        for i in 0..=(WAKE / EVERY) as usize {
            let ti = t - EVERY * i as f64;
            if t >= s.t_hs && ti < s.t_hs || ti < s.t_fight && t >= s.t_fight {
                break;
            }
            let Some(q) = self.was(p, cam, ti).filter(|q| !q.in_fog) else {
                break;
            };
            let c = px(cam, q.at, 0.0);
            let fast = last.map_or(0.0, |l| far(l, c) / EVERY / 150.0);
            last = Some(c);
            path.push((c, ti, fast));
        }
        if let Some(second) = path.get(1).map(|q| q.2)
            && let Some(first) = path.first_mut()
        {
            first.2 = second;
        }
        for q in &mut path {
            q.1 = (t - q.1) / WAKE;
            q.2 = q.2.min(1.0);
        }
        // where it turned back sharply its old wake is churned away
        let step = |a: usize, b: usize| (path[a].0.0 - path[b].0.0, path[a].0.1 - path[b].0.1);
        let turned = (4..path.len().saturating_sub(4)).find(|&i| {
            let (a, b) = (step(i - 4, i), step(i, i + 4));
            let (la, lb) = (dm::hypot(a.0, a.1), dm::hypot(b.0, b.1));
            la > 3.0 && lb > 3.0 && a.0 * b.0 + a.1 * b.1 < 0.25 * la * lb
        });
        path.truncate(turned.unwrap_or(path.len()));
        // (one that hardly moves leaves no wake: only crumbs of one)
        let long: f64 = path.windows(2).map(|w| far(w[0].0, w[1].0)).sum();
        let strong = go(long, 52.0, 90.0);
        for q in &mut path {
            q.2 *= strong;
        }
        if !b.in_fog && b.tug.lift < 1.0 {
            water::wake(cv, &path, b.tug.s);
            let v = if f.in_fight { s.pose(r).v / 5.0 } else { 0.0 };
            water::bow_wave(cv, b.tug.at, b.tug.th, b.tug.s, v);
        }
        for l in s.loops.iter().filter(|l| r >= l.t0 && r < l.gone + 0.10) {
            let mid = match l.lies {
                Some((t1, to)) => show::between(l.at, to, go(r, l.t0, t1)),
                None => l.at,
            };
            let k = scale(cam, mid);
            let grows = go(r, l.t0, l.t0 + 0.3 * s.beat);
            let snaps = ((r - l.gone) / 0.08).clamp(0.0, 1.0);
            rope::lay_loop(
                cv,
                d.stern,
                px(cam, mid, 0.0),
                k * (14.0 + 24.0 * grows),
                px(cam, POST, POST_TOP),
                snaps,
            );
        }
        let mut crown = |t0: f64, q: W2, big: f64, len: f64| {
            let u = (r - t0) / len;
            if (0.0..1.0).contains(&u) {
                mine::crown(cv, px(cam, q, 0.0), u, big * scale(cam, q));
            }
        };
        for m in &s.krakens {
            m.slaps.iter().for_each(|q| crown(q.0, q.1, 1.3, 0.45));
            m.slams.iter().for_each(|q| crown(q.0, q.1, 1.6, 0.5));
        }
        for q in s.liners.iter().filter_map(|m| m.anchor) {
            crown(q.0, q.1, 1.7, 0.5);
        }
        for q in s.snaps.iter().filter(|q| q.2) {
            crown(q.0, q.1, 1.0, 0.35);
        }
    }

    /// The rope from the tug's stern over the post into the fog. While it lies round somebody's feet it is on the floor instead.
    /// `tied`: where it is tied, if that is not the stern.
    fn tow(&self, f: &FrameCtx<'_>, boat: Option<&Boat>, tied: Option<P2>) -> Canvas {
        let s = &self.show;
        let mut cv = Canvas::screen();
        let Some(b) = boat.filter(|b| !b.in_fog) else { return cv };
        let r = s.run(f.t);
        if s.loops.iter().any(|l| r >= l.t0 && r < l.gone + 0.10) {
            return cv;
        }
        let slack = if (s.t_fight..s.t_hs).contains(&f.t) {
            s.pose(r).slack
        } else if s.won || f.t < s.t_fight || f.t >= s.t_glide {
            0.6
        } else {
            0.6 * (1.0 - go(f.t, s.t_hs, s.t_hs + super::TIGHT + 0.05))
        };
        let stern_first = dm::sin(b.tug.th + std::f64::consts::FRAC_PI_4) < 0.0;
        let sag = if stern_first { 10.0 } else { 30.0 } * slack;
        let bulge = s
            .twangs
            .iter()
            .filter(|q| q.1)
            .map(|q| (r - q.0) / 0.35)
            .find(|u| (0.0..1.0).contains(u));
        let post = px(f.cam, POST, POST_TOP);
        let stern = tied.unwrap_or_else(|| b.tug.places().stern);
        rope::tow(&mut cv, stern, post, sag, 1.0 - 6.0 * slack, bulge, f.t);
        cv
    }

    // ------------------------------------------------------------------------------------------------ the ship

    fn ship(&self, cam: &Cam, t: f64) -> Option<Ship> {
        let s = &self.show;
        let r = s.run(t);
        let post = px(cam, POST, POST_TOP);
        let (off, k0) = ship::far(post);
        let berth = (post.0, post.1 - BERTH);
        let mut bow = ship::Bow {
            t,
            ..ship::Bow::default()
        };
        let (mut at, mut k, mut out) = if let Some((m, stem)) = s.liner_at(r) {
            let (d, v) = stem.depth(r, s.beat);
            let foot = px(cam, spot(stem.across, d), 0.0);
            let there = (mix(off, foot, go(v, 0.0, 0.55)), k0 + (ship::FULL - k0) * v);
            let b = go((r - m.end) / s.beat, 0.25, show::BACKS_OFF);
            let push = m.pushes.iter().map(|q| jolt(r, *q, 0.5)).fold(0.0, f64::max);
            bow.foam = ((0.35 + 0.35 * go(v, 0.1, 0.5) * (1.0 - go(v, 0.9, 1.0)) + 0.6 * push) * (1.0 - b)).min(1.0);
            if let Some((ta, _, side)) = m.anchor {
                let eye = self.eye(r, ta);
                if side < 0.0 {
                    bow.left = eye;
                } else {
                    bow.right = eye;
                }
            }
            let k = there.1 + (MOORED - there.1) * b;
            (mix(there.0, berth, b), k, b < 0.85 && k >= 0.28)
        } else if s.won && t >= s.t_hs {
            let u = go(t, s.t_hs + 0.05, s.horn);
            (mix(off, berth, u), k0 + (MOORED - k0) * u, false)
        } else {
            return None;
        };
        if s.won && t >= s.horn && t < s.horn + 4.0 * s.beat {
            // the horn shakes the whole ship
            let a = 0.12 * dm::sin(47.0 * t);
            (bow.left, bow.right) = (ship::Eye::Anchor(a), ship::Eye::Anchor(-a));
            at.0 += 0.8 * dm::sin(70.0 * t);
        }
        let away = if s.won {
            go(t, s.t_glide, s.t_glide + 0.7 * (s.t_rev - s.t_glide))
        } else if t >= s.t_hs {
            go(t, s.t_hs + GIVES_UP, s.t_hs + show::LEFT_BEHIND)
        } else {
            0.0
        };
        if away >= 1.0 {
            return None;
        }
        at = mix(at, off, away);
        k += (k0 - k) * away;
        out &= away < 0.2;
        Some(Ship { at, k, bow, out })
    }

    /// The eye whose anchor comes down at `ta`: it rattles, it is empty, it winks until the anchor is up again.
    fn eye(&self, r: f64, ta: f64) -> ship::Eye {
        let x = (r - ta) / self.show.beat;
        if x < -1.0 {
            ship::Eye::Anchor(0.0)
        } else if x < -FALLS {
            ship::Eye::Anchor(0.22 * dm::sin(60.0 * r))
        } else if x < 0.2 {
            ship::Eye::Hole
        } else if x < UP_AGAIN {
            ship::Eye::Shut(((x - 0.2) / 0.25).min(1.0))
        } else {
            ship::Eye::Anchor(0.3 * jolt(x, UP_AGAIN, 0.6) * dm::sin(40.0 * r))
        }
    }

    /// The anchor on its way down, on whom it fell, and up again.
    fn anchor(&self, f: &FrameCtx<'_>) -> Option<Canvas> {
        let s = &self.show;
        let r = s.run(f.t);
        let (ta, q, side) = s.liners.iter().filter_map(|m| m.anchor).find(|a| {
            let x = (r - a.0) / s.beat;
            (-FALLS..UP_AGAIN).contains(&x)
        })?;
        let v = self.ship(f.cam, f.t)?;
        let x = (r - ta) / s.beat;
        let hole = ship::eye_at(v.at.0, v.at.1, v.k, side);
        let k = scale(f.cam, q);
        let low = {
            let c = px(f.cam, q, R);
            (c.0, c.1 - 26.0 * k)
        };
        let (at, big) = if x < 0.0 {
            let u = 1.0 + x / FALLS;
            (mix(hole, low, u * u), 1.14 * v.k + (GIANT * k - 1.14 * v.k) * u)
        } else {
            let u = go(x, 1.0, UP_AGAIN);
            // it bounces a little
            let hop = 7.0 * (jolt(x, 0.0, 0.3) - jolt(x, 0.0, 0.1)).max(0.0);
            let c = mix(low, hole, u);
            ((c.0, c.1 - hop), GIANT * k + (1.14 * v.k - GIANT * k) * u)
        };
        let mut cv = Canvas::screen();
        rope::chain(&mut cv, hole, (at.0, at.1 - 20.0 * big), 9.0);
        ship::anchor(&mut cv, at, big, 0.05 * dm::sin(9.0 * x));
        Some(cv)
    }

    // ------------------------------------------------------------------------------------------------ the mine

    /// OH BUOY: the jolly buoy, and what it was.
    fn buoy(&self, f: &FrameCtx<'_>, r: f64, cv: &mut Canvas) {
        let Some((m, (q, high, way))) = self.show.mines.iter().rev().find_map(|m| m.at(r).map(|a| (m, a))) else {
            return;
        };
        let s = scale(f.cam, q);
        let foot = px(f.cam, q, high);
        let open = m.opens();
        if open.is_none_or(|o| r < o.0) {
            // it hangs on the rope at first and grows as it comes
            let near = go(r, m.enters(), m.enters() + 0.6 * self.show.beat);
            let at = (foot.0, foot.1 - 23.0 * s);
            mine::buoy(
                cv,
                at,
                s * (0.45 + 0.55 * near),
                0.20 * dm::sin(5.5 * r),
                dm::sin(8.0 * r),
            );
            return;
        }
        let since = open.map_or(9.0, |o| r - o.0);
        let (lit, when) = m.lamp(r);
        let blink = if lit >= 3 {
            0.5 + 0.5 * dm::sin((14.0 + 10.0 * (lit - 2) as f64) * r)
        } else {
            jolt(r, when, 0.3)
        };
        let o = Mine {
            s,
            spin: way / 0.75,
            lit: lit.clamp(0, 4) as u8,
            blink,
            bent: m.touches.iter().filter(|q| q.0 <= r).count().min(8) as u8,
            horns: (since / 0.12).min(1.0) * (1.0 + 0.2 * jolt(since, 0.1, 0.3)),
        };
        // the last one trembles before it goes
        let shake = if lit >= 4 { 1.5 * dm::sin(90.0 * r) } else { 0.0 };
        mine::mine(cv, (foot.0 + shake, foot.1 - 25.0 * s), &o);
    }

    /// The two halves of its shell on their way out of the picture.
    fn halves(&self, f: &FrameCtx<'_>, r: f64, cv: &mut Canvas) {
        for (t0, q) in self.show.mines.iter().filter_map(|m| m.opens()) {
            let u = (r - t0) / 0.75;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let (c, s) = (px(f.cam, q, 0.0), scale(f.cam, q));
            for (side, up, top) in [(-1.0, 105.0, true), (1.0, 62.0, false)] {
                let at = (
                    c.0 + side * s * (8.0 + 95.0 * u),
                    c.1 - s * (24.0 + 4.0 * up * u * (1.0 - 0.78 * u)),
                );
                mine::cap(cv, at, s, side * 6.0 * u, top);
            }
        }
    }

    // ------------------------------------------------------------------------------------------------ smoke and stars

    fn air(&self, p: &PictureCtx, f: &FrameCtx<'_>, n: &Now, arr: &mut Img<f32>) {
        let (s, cam) = (&self.show, f.cam);
        let r = s.run(f.t);
        let mut cv = Canvas::screen();
        self.smoke(p, f, &mut cv);
        self.puffs(p, f, &mut cv);
        self.halves(f, r, &mut cv);
        if let Some(a) = &n.anchor {
            cv.stamp(a);
        }
        let mut star = |t0: f64, at: P2, big: f64, len: f64| {
            let u = (r - t0) / len;
            if (0.0..1.0).contains(&u) {
                mine::star(&mut cv, at, u, big, &mine::HIT);
            }
        };
        let mid = |q: W2| px(cam, q, R);
        for q in s.bomps.iter().filter(|q| q.2) {
            star(q.0, mid(q.1), 0.75, 0.2);
        }
        for q in s.snaps.iter().filter(|q| q.2) {
            star(q.0, px(cam, q.1, 0.1), 0.8, 0.2);
        }
        for m in &s.mines {
            m.touches
                .iter()
                .for_each(|q| star(q.0, mid(q.1), if q.2 == 3 { 0.7 } else { 0.45 }, 0.16));
        }
        for m in &s.krakens {
            m.slams.iter().for_each(|q| star(q.0, mid(q.1), 1.15, 0.24));
        }
        for m in &s.liners {
            m.tink.iter().for_each(|q| star(q.0, mid(q.1), 0.3, 0.16));
            m.boop.iter().for_each(|q| star(q.0, mid(q.1), 0.4, 0.18));
            m.anchor.iter().for_each(|q| star(q.0, mid(q.1), 1.5, 0.26));
        }
        cv.lay(arr, 1.0);
    }

    /// What its motor gives off: white when it goes ahead, black when it strains.
    fn smoke(&self, p: &PictureCtx, f: &FrameCtx<'_>, cv: &mut Canvas) {
        let s = &self.show;
        let last = (f.t / CHUG).floor();
        for j in (0..=(SMOKE / CHUG) as usize).rev() {
            let tb = (last - j as f64) * CHUG;
            if tb < 0.0 || (s.t_ko..s.t_hs).contains(&tb) {
                continue;
            }
            let (size, black) = if (s.t_fight..s.t_ko).contains(&tb) {
                let q = s.pose(tb);
                let heaves = (8..=10).contains(&q.mode)
                    && s.jerks
                        .iter()
                        .any(|h| h.1 >= 1.0 && (h.0 - 0.1..h.0 + 0.35).contains(&tb));
                let v = q.v.abs() / 5.0;
                (if heaves { 7.5 } else { 2.4 + 3.4 * v.min(1.0) }, heaves || q.v < -0.4)
            } else if !s.won && tb >= s.t_hs && tb < s.t_glide {
                let u = tb - s.t_hs;
                if !(STRAINS..GIVES_UP).contains(&u) {
                    continue;
                }
                (8.5, true)
            } else {
                (2.6, false)
            };
            let Some(b) = self.was(p, f.cam, tb).filter(|b| !b.in_fog) else {
                continue;
            };
            let c = b.tug.places().funnel;
            let u = (f.t - tb) / SMOKE;
            let sway = 3.0 * dm::sin(2.0 * tb * 7.0 + 3.0 * u);
            water::smoke(cv, (c.0 + sway * u, c.1 - 3.0 - 24.0 * u), size * b.tug.s, u, black);
        }
    }

    /// One puff a toot; they hang there to be counted until it goes.
    fn puffs(&self, p: &PictureCtx, f: &FrameCtx<'_>, cv: &mut Canvas) {
        let s = &self.show;
        let r = s.run(f.t);
        for (t0, i, gone) in &s.toots {
            let age = r - t0;
            if !(0.0..4.0).contains(&age) || r > gone + 0.35 || f.t >= s.t_hs + 0.4 {
                continue;
            }
            let Some(b) = self.was(p, f.cam, *t0) else { continue };
            let c = b.tug.places().funnel;
            let i = *i as f64;
            let u = if r < *gone {
                (0.6 * age).min(0.68)
            } else {
                0.70 + 0.30 * (r - gone) / 0.35
            };
            let rise = 13.0 * (1.0 - dm::exp(-3.0 * age)) + 2.0 * age;
            let at = ((c.0 + 17.0 * i - 8.0).clamp(12.0, 348.0), c.1 - 5.0 - rise - 5.0 * i);
            water::puff(cv, at, 9.5 * b.tug.s, u);
        }
        for (i, t0) in s.calls.iter().enumerate() {
            let u = (f.t - t0) / 1.1;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let post = px(f.cam, POST, POST_TOP);
            let (at, size) = match self.was(p, f.cam, *t0).filter(|b| !b.in_fog) {
                Some(b) => (b.tug.places().funnel, 8.0 * b.tug.s),
                // out of the fog, further and further off
                None => ((post.0 + 4.0, post.1 - 78.0), 6.5 - 1.8 * i as f64),
            };
            water::puff(cv, (at.0, at.1 - 6.0 - 16.0 * u), size, u);
        }
    }

    // ------------------------------------------------------------------------------------------------ the arms

    fn arms(&self, f: &FrameCtx<'_>) -> Option<Arms> {
        let s = &self.show;
        let r = s.run(f.t);
        let beat = s.beat;
        let (m, _, _) = s.kraken_at(r)?;
        let mut a = Arms {
            free: Canvas::screen(),
            lying: Canvas::screen(),
            line: 0.0,
            behind: Canvas::screen(),
            before: Canvas::screen(),
        };
        for (t, tip, side) in &m.slaps {
            if !(t - 1.0 * beat..t + 1.35 * beat).contains(&r) {
                continue;
            }
            // it rises beside the ring, stands, falls, lies there, and slides back over the ropes
            let to = px(f.cam, *tip, 0.0);
            let u = ((r - t) / (0.24 * beat) + 1.0).clamp(0.0, 1.0);
            let off = 190.0 * (1.0 - go(r, t - 1.0 * beat, t - 0.45 * beat))
                + 260.0 * go(r, t + 0.65 * beat, t + 1.35 * beat);
            let sway = if u <= 0.0 { 3.0 * dm::sin(9.0 * r) } else { 0.0 };
            let path: Vec<P2> = kraken::slapped(*side, to, u)
                .into_iter()
                .map(|q| (q.0 + side * off + sway, q.1))
                .collect();
            let cv = if u >= 1.0 { &mut a.lying } else { &mut a.free };
            kraken::arm(cv, &path, 20.0, 7.0, -side);
            a.line = a.line.max(to.1);
        }
        if let Some((t, at, got)) = m.grab {
            let foe = &f.fs[1 - self.k];
            let ball = px(f.cam, foe.p, R + foe.lift);
            let first = px(f.cam, at, R);
            let side = if first.0 < 180.0 { -1.0 } else { 1.0 };
            let from = (
                if side < 0.0 { -14.0 } else { 374.0 },
                (first.1 + 120.0).clamp(330.0, 430.0),
            );
            let hides = (from.0 + side * 90.0, from.1 - 60.0);
            let lets_go = if got { m.lets_go(beat) } else { t + 0.3 * beat };
            let there = go(r, t - 0.8 * beat, t) * (1.0 - go(r, lets_go, lets_go + 0.9 * beat));
            // (after it has let go it goes home from where it was)
            let held = if (t..lets_go).contains(&r) && got {
                ball
            } else {
                m.fling.map_or(first, |(tf, q)| {
                    let c = px(f.cam, q, R);
                    (
                        c.0,
                        c.1 - s.pose(tf - 0.04).foe_z * (px(f.cam, q, 0.0).1 - px(f.cam, q, 1.0).1),
                    )
                })
            };
            if there > 0.01 {
                let c = mix(hides, if r < t && got { ball } else { held }, there);
                kraken::hold(&mut a.behind, &mut a.before, c, from);
            }
        }
        Some(a)
    }

    /// Over the ropes: the kraken's arms.
    pub(in super::super) fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let Some(n) = self.now(p, f) else { return };
        let Some(a) = &n.arms else { return };
        let balls = self.balls(f);
        // a lying arm is hidden by whoever stands nearer to us, tug and all
        let own = n.boat.as_ref().filter(|b| b.0.tug.at.1 > a.line - 4.0).map(|b| &b.1);
        lay_where(&a.lying, arr, |x, y| {
            let at = (x.floor() as i32, y.floor() as i32);
            let hull = own.is_some_and(|d| d.back.get(at.0, at.1).is_some() || d.front.get(at.0, at.1).is_some());
            let ball = balls
                .iter()
                .flatten()
                .any(|(c, r)| c.1 + r > a.line + 6.0 && far(*c, (x, y)) < *r);
            !hull && !ball
        });
        a.free.lay(arr, 1.0);
        let held = balls[1 - self.k];
        lay_where(&a.behind, arr, |x, y| held.is_none_or(|(c, r)| far(c, (x, y)) >= r));
        a.before.lay(arr, 1.0);
    }

    /// Both balls on the picture: middle and radius.
    fn balls(&self, f: &FrameCtx<'_>) -> [Option<(P2, f64)>; 2] {
        [0, 1].map(|k| {
            let st = &f.fs[k];
            let h = R + st.lift;
            let deep = f.cam.depth(&[bf_picture::scene::to_world(st.p[0], st.p[1], h)])[0];
            (st.vis && !st.shattered).then(|| (px(f.cam, st.p, h), R * f.cam.f / deep * st.scale))
        })
    }

    /// The pixels where it stands before a health ring.
    pub(super) fn covers(&self, n: &Now, f: &FrameCtx<'_>) -> Vec<usize> {
        let mut out = Vec::new();
        let balls = self.balls(f);
        let ringed = |k: usize, x: i32, y: i32| {
            balls[k].is_some_and(|(c, r)| far(c, (f64::from(x), f64::from(y))) < r / RP * RINGED)
        };
        let (own, foe) = (self.k, 1 - self.k);
        let mut add = |c: &Canvas, not: Option<usize>| {
            c.each(|x, y, _| {
                if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H && not.is_none_or(|k| !ringed(k, x, y)) {
                    out.push(y as usize * W + x as usize);
                }
            });
        };
        if let Some((b, d)) = &n.boat
            && !b.in_fog
        {
            if n.deep < n.foe_deep {
                add(&d.back, Some(own));
            }
            // its near half lies before its own ring too: the ball sits in the boat
            add(&d.front, if n.deep < n.foe_deep { None } else { Some(foe) });
        }
        if let Some(a) = &n.arms {
            add(&a.free, None);
            add(&a.before, None);
        }
        if let Some(a) = &n.anchor {
            add(a, None);
        }
        // of two balls the nearer one covers the other's ring too
        if let (Some(a), Some(b)) = (balls[own], balls[foe]) {
            let ((top, rt), (low, rl)) = if n.deep < n.foe_deep { (a, b) } else { (b, a) };
            let i = rt.ceil() as i32;
            for (dx, dy) in (-i..=i).flat_map(|y| (-i..=i).map(move |x| (x, y))) {
                let (x, y) = (top.0.round() as i32 + dx, top.1.round() as i32 + dy);
                let q = (f64::from(x), f64::from(y));
                if far(top, q) < rt + 1.0
                    && (rl + 1.0..rl + 10.0).contains(&far(low, q))
                    && x >= 0
                    && y >= 0
                    && (x as usize) < W
                    && (y as usize) < H
                {
                    out.push(y as usize * W + x as usize);
                }
            }
        }
        out
    }
}

/// How long the anchor falls, and when it is up again (beats); and how big it is when it lands.
const FALLS: f64 = 0.42;
const UP_AGAIN: f64 = 1.7;
const GIANT: f64 = 1.9;
