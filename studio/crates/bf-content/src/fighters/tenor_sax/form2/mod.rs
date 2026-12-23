//! TENOR SAX's second form: THE GOOSE (its rework of Dec 23, 2026, `docs/studio/2026-12-23-tenor-sax-rework-design.md`).
//! The horn that honks is a goose: the glass ball is its body, and it takes things off the screen and hits you with
//! them.
//!
//! `goose.rs` draws the goose itself, `flock.rs` its flock and its children, `loot.rs` the solid things it carries, all
//! with the brushes of `ink.rs`. What it does is worked out once, in `track.rs`, from the fight's events; `things.rs` are
//! the things it leaves lying about, swings and breaks, `kids.rs` MY KIDS!, `bread.rs` DO NOT FEED, `board.rs` what it takes off
//! the score board and out of the words. `sheets.rs` (tests) writes the pictures to check the drawings by.

use std::sync::Arc;

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::bold::HitSize;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::look::{DrawnBall, FrameCtx, Look, Payload, Phase, Spark};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL as R, to_world};
use bf_picture::ui::{DrawLog, HudPart, HudSide};

mod board;
mod bread;
mod flock;
mod goose;
mod ink;
mod kids;
mod loot;
mod scene;
#[cfg(test)]
mod sheets;
mod things;
mod track;

use goose::{Foot, P2, Part, Pose, carry, feather};
use ink::{add, len, lerp, mul, smooth, sub};
use loot::{BAR_LEN, Thing, gum};
use scene::{Prop, depth, scale, screen};
use track::{Aim, GOLD, Held, Sample, Way};

use crate::fighters::sarrusophone::canvas::{Canvas, Rgb};
use crate::fighters::sarrusophone::track::way;

/// Everything worked out once from the fight.
#[derive(Debug)]
struct Show {
    track: track::Track,
    things: things::Things,
    kids: kids::Kids,
    feed: bread::Feed,
    board: board::Board,
    /// The enemy's colour.
    col: Rgb,
}

/// The goose's look: [`super::look::TenorSaxLook`] hands every hook to it in a fight that gives the Tenor its second form.
#[derive(Clone, Debug)]
pub struct GooseLook {
    /// Its side.
    k: usize,
    show: Arc<Show>,
}

/// The goose as this frame draws it: kept from one hook to the next.
struct Now {
    /// Its layers, with their depths: what is behind the glass, what is in front of it, the neck and the head with
    /// what it holds.
    behind: Prop,
    front: Prop,
    head: Prop,
    /// The depth of its ball.
    ball: f64,
    /// The neck is out of the ring: over the ropes, the board and the words.
    out: bool,
}

/// A layer of the goose as a painter item.
#[derive(Clone, Copy, Debug)]
enum Layer {
    Behind,
    Front,
    Head,
}

/// How far the grip of the beak is from the middle of the skull in this pose, frame px.
fn reach(pose: &Pose) -> P2 {
    let mut q = pose.clone();
    q.head = (0.0, 0.0);
    sub(q.beak().0, q.c)
}

/// The goose on the VS card: on the left it has room to the right of its ball, under its name; on the right over it.
fn title_pose(side: usize, c: P2, s: f64) -> Pose {
    let mut pose = Pose {
        c,
        s,
        gape: 1.0,
        brow: 1.0,
        dirt: 0.25,
        ..Pose::default()
    };
    if side == 0 {
        pose.head = (48.0, -17.0);
        pose.root = (13.0, -19.0);
        pose.gaze = -0.05;
        pose.bend = 0.9;
    } else {
        pose.head = (0.0, -56.0);
        pose.gaze = std::f64::consts::PI + 0.1;
        pose.bend = 1.0;
        pose.yaw = std::f64::consts::PI - pose.yaw;
        pose.root.0 = -pose.root.0;
        pose.tail = -pose.tail;
        for f in &mut pose.feet {
            f.at.0 = -f.at.0;
            f.yaw = std::f64::consts::PI - f.yaw;
        }
    }
    pose
}

/// The O of K.O. round its neck: its back half, then (`front`) the half before the neck.
fn oh(cv: &mut Canvas, at: P2, s: f64, front: bool) {
    let p = |a: f64, r: f64| add(at, (dmath::cos(a) * 13.5 * r * s, -dmath::sin(a) * 6.8 * r * s));
    let half = |k: f64, y: f64, col: Rgb, cv: &mut Canvas| {
        let from = if front { -std::f64::consts::PI } else { 0.0 };
        for i in 0..=22 {
            let a = from + std::f64::consts::PI * f64::from(i) / 22.0;
            cv.disc(add(p(a, 1.0), (0.0, y)), k * s, col);
        }
    };
    half(4.4, 1.5, ink::OUT, cv);
    half(3.3, 1.8, [176, 112, 40], cv);
    half(3.1, 0.0, GOLD, cv);
    half(1.2, -1.2, [255, 244, 196], cv);
}

/// The smear's radii round the goose, px at size 1.
fn smear_r(q: &track::Smear) -> (f64, f64) {
    let long = q.thing.size().0;
    (46.0 + 0.5 * long, 58.0 + long)
}

impl GooseLook {
    /// The goose of side `k`, if that fighter is a TENOR SAX in its second form. (EUPHONIUM copies a look for its own ball: no
    /// goose round that.)
    pub fn of(p: &PictureCtx, k: usize) -> Option<GooseLook> {
        let on = p.cfg[k].name == "TENOR SAX" && p.rec.form(k) >= 2 && scene::mine(p, k, "tn_f").next().is_some();
        on.then(|| {
            let col = p.col[1 - k].map(|v| v.clamp(0.0, 255.0) as u8);
            let track = track::Track::new(p, k, col);
            let board = board::Board::read(p, k, col);
            GooseLook {
                k,
                show: Arc::new(Show {
                    things: things::Things::read(p, k, &track, &board, col),
                    kids: kids::Kids::read(p, k),
                    feed: bread::Feed::read(p, k, &track),
                    track,
                    board,
                    col,
                }),
            }
        })
    }

    /// The goose of this frame, drawn the first time it is asked for.
    fn now<'a>(&self, p: &PictureCtx, f: &'a FrameCtx<'_>) -> Option<&'a Now> {
        f.memo[self.k]
            .get_or_init(|| Box::new(self.make(p, f)))
            .downcast_ref::<Option<Now>>()?
            .as_ref()
    }

    /// Its pose with the frame's camera: where it stands, its feet on the floor, its head where it is drawn to.
    fn pose(&self, p: &PictureCtx, f: &FrameCtx<'_>, st: &BallState, m: &Sample) -> Pose {
        let cam = f.cam;
        let w = to_world(st.p[0], st.p[1], R + st.lift);
        let c = cam.wp(&[w])[0];
        let s = R * cam.f / cam.depth(&[w])[0] / 27.0 * st.scale;
        let mut pose = m.pose.clone();
        (pose.c, pose.s) = (c, s);
        let (cy, sy) = (dmath::cos(pose.yaw), dmath::sin(pose.yaw));
        pose.feet = std::array::from_fn(|i| {
            let foot = m.feet[i];
            if st.lift > 0.12 {
                // off its feet: they run on in the air
                let a = f.t * 26.0 + std::f64::consts::PI * i as f64;
                return Foot {
                    at: (8.0 * dmath::cos(a) * cy.signum(), 34.0),
                    lift: 4.0 + 4.0 * dmath::sin(a),
                    slap: 0.0,
                    yaw: pose.yaw,
                };
            }
            let q = sub(screen(cam, foot.at, 0.0), c);
            let on = mul(q, 1.0 / s);
            // sitting, they stick out ahead
            let up = [(13.0 * cy - 7.0 * sy.abs(), 25.0), (17.0 * cy + 7.0 * sy.abs(), 31.0)][i];
            Foot {
                at: (lerp(on.0, up.0, m.sit), lerp(on.1, up.1, m.sit)),
                lift: foot.lift.max(5.0 * m.sit),
                slap: foot.slap,
                yaw: lerp(pose.yaw, pose.yaw + 0.8 * cy, m.sit),
            }
        });
        if let Some((aim, w)) = m.aim {
            let foe = &f.fs[1 - self.k];
            let to = match aim {
                Aim::Floor(q, half) => {
                    let e = screen(cam, q, 0.08);
                    (e.0 - half * s * (1.0 - 2.0 * m.side), e.1)
                }
                Aim::Rim(out) => {
                    let h = to_world(foe.p[0], foe.p[1], R + foe.lift);
                    let e = cam.wp(&[h])[0];
                    let d = sub(c, e);
                    let u = mul(d, 1.0 / len(d).max(1.0));
                    add(e, mul(u, 26.0 * scale(cam, foe.p, R) * foe.scale + out * s))
                }
                _ => self.spot(p, f, aim).unwrap_or(c),
            };
            let there = mul(sub(sub(to, c), reach(&pose)), 1.0 / s);
            pose.head = (lerp(pose.head.0, there.0, w), lerp(pose.head.1, there.1, w));
        }
        pose
    }

    /// Where the F of FIGHT! is on the screen, the near end of the enemy's health bar, the O of K.O.
    fn spot(&self, p: &PictureCtx, f: &FrameCtx<'_>, aim: Aim) -> Option<P2> {
        let board = &self.show.board;
        match aim {
            Aim::Fight => board.f_spot(p, f).map(|q| q.0),
            Aim::Bar => Some(board.bar_spot()),
            _ => board.o_spot(p),
        }
    }

    fn make(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Now> {
        let st = &f.fs[self.k];
        if st.shattered || !st.vis || st.scale < 0.2 {
            return None;
        }
        let m = self.show.track.at(f.t)?;
        let cam = f.cam;
        let pose = self.pose(p, f, st, m);
        let (c, s) = (pose.c, pose.s);
        let ball = cam.depth(&[to_world(st.p[0], st.p[1], R)])[0] - st.air_bias;
        let foe = &f.fs[1 - self.k];
        let theirs = depth(cam, foe.p, R + foe.lift) - foe.air_bias;
        let body = |part: Part| {
            let mut cv = Canvas::round(c, 80, 75);
            pose.draw(&mut cv, part);
            cv
        };
        // the neck, the head and what it holds are one layer
        let far = |v: f64| (v.abs() * s) as i32 + 40;
        let more = m.held.map_or(0.0, |h| len(h.thing.size()) * h.s.max(1.0) * 1.3);
        let more = more.max(m.smear.as_ref().map_or(0.0, |q| smear_r(q).1));
        let mut cv = Canvas::round(
            c,
            (far(pose.head.0) + (more * s) as i32).min(2 * W as i32),
            (far(pose.head.1) + (more * s) as i32).min(2 * H as i32),
        );
        if let Some(q) = &m.smear {
            self.smear(&mut cv, &pose, q);
        }
        let neck = add(
            c,
            mul(
                (
                    lerp(pose.root.0, pose.head.0, 0.38),
                    lerp(pose.root.1, pose.head.1, 0.38),
                ),
                s,
            ),
        );
        if m.ring > 0.0 && m.aim.is_none() {
            oh(&mut cv, neck, s * m.ring, false);
        }
        pose.draw(&mut cv, Part::Neck);
        if m.ring > 0.0 && m.aim.is_none() {
            oh(&mut cv, neck, s * m.ring, true);
        }
        if let Some(g) = &m.gum {
            let e = cam.wp(&[to_world(foe.p[0], foe.p[1], R + foe.lift)])[0];
            let b = pose.beak().0;
            let u = sub(b, e);
            let u = mul(u, 1.0 / len(u).max(1.0));
            let rim = add(e, mul(u, 24.0 * scale(cam, foe.p, R) * foe.scale));
            gum(&mut cv, add(b, mul(u, -5.0 * s)), rim, g.sag * s, g.thin, self.show.col);
        }
        pose.draw(&mut cv, Part::HeadUnder);
        if let Some(h) = &m.held {
            self.loot(p, f, &mut cv, &pose, m, h);
            pose.draw(&mut cv, Part::HeadOver);
        }
        if m.ring > 0.0 && m.aim.is_some() {
            // on its way down in the beak
            let b = add(pose.beak().0, (0.0, 6.0 * s));
            oh(&mut cv, b, s, false);
            oh(&mut cv, b, s, true);
        }
        for &(t0, loud) in &self.show.track.honks {
            let u = (f.t - t0) / 0.30;
            if (0.0..1.0).contains(&u) {
                let (b, g) = pose.beak();
                things::rings(&mut cv, b, g, u, loud, s);
            }
        }
        // where that layer is among the balls
        let near = ball - 0.03;
        let z = match (m.out, m.aim) {
            (Some(a), _) => {
                let w = way(a);
                depth(cam, [st.p[0] + 1.2 * w[0], st.p[1] + 1.2 * w[1]], R)
            }
            (_, Some((Aim::Rim(_), _))) => near.min(theirs - 0.03),
            (_, Some((Aim::Floor(q, _), w))) => lerp(near, near.min(depth(cam, q, 0.0) - 0.05), w),
            _ => near,
        };
        let out = matches!(m.aim, Some((Aim::Fight | Aim::Bar | Aim::Oh, w)) if w > 0.02)
            || m.held.is_some_and(|h| matches!(h.way, Way::Turned(_)));
        Some(Now {
            behind: Prop::new(body(Part::Behind), ball + 0.02),
            front: Prop::new(body(Part::Front), ball - 0.01),
            head: Prop::new(cv, z),
            ball,
            out,
        })
    }

    /// What it holds.
    fn loot(&self, p: &PictureCtx, f: &FrameCtx<'_>, cv: &mut Canvas, pose: &Pose, m: &Sample, h: &Held) {
        let (beak, gaze) = pose.beak();
        let mut s = pose.s * h.s;
        if let Some((cell, u)) = self.show.board.shrinking(p, f) {
            s = lerp(cell / 3.0, s, u);
        }
        match h.way {
            // a bar is the same whichever way up it is: it always has it by the near end
            Way::Beak if matches!(h.thing, Thing::Bar { .. }) => {
                let grip = h.thing.handle(beak, gaze, s, 0.0);
                h.thing.draw(cv, grip, gaze, s, h.squash);
            }
            Way::Beak => {
                let ang = carry(gaze, m.side);
                // out on the floor's circle it is as much shorter as the floor is flatter
                let short = m.out.map_or(1.0, |a| {
                    let d = (dmath::cos(a), 0.62 * dmath::sin(a));
                    lerp(1.0, len(d), 0.5)
                });
                let mut grip = h.thing.handle(beak, ang, s, m.side);
                if let Thing::Number { .. } = h.thing {
                    // by the tip of the beak, or its last digit is not read
                    grip = sub(grip, mul((dmath::cos(ang), -dmath::sin(ang)), 4.0 * m.side * s));
                }
                h.thing.draw(cv, grip, ang, s, h.squash * short);
            }
            Way::Turned(ang) => h.thing.draw(cv, beak, ang, s, h.squash),
            Way::Shared => {
                let foe = &f.fs[1 - self.k];
                let e = f.cam.wp(&[to_world(foe.p[0], foe.p[1], R + foe.lift)])[0];
                let v = sub(e, beak);
                let rim = (len(v) - 21.0 * s).max(1.0) / len(v).max(1.0);
                let v = mul(v, rim);
                let mut thing = h.thing;
                if let Thing::Bar { stretch, .. } = &mut thing {
                    *stretch = ((len(v) / s + 24.0) / BAR_LEN).clamp(0.6, 1.8);
                }
                thing.draw(cv, beak, dmath::atan2(-v.1, v.0), s, 1.0);
            }
        }
    }

    /// The smear behind a swing.
    fn smear(&self, cv: &mut Canvas, pose: &Pose, q: &track::Smear) {
        let r = smear_r(q);
        let c = add(pose.c, (0.0, -22.0 * pose.s));
        let ink = ink::Ink::new(0.0);
        // a short one is thin too, and it thins out as it goes
        let wide = (r.1 - r.0) * smooth(0.25, 1.5, (q.to - q.from).abs()) * lerp(0.35, 1.0, q.a);
        if wide < 5.0 {
            return;
        }
        let mut band = |a: f64, b: f64, tail: f64, col: Rgb, out: Option<Rgb>| {
            let at = |u: f64, v: f64| {
                let w = wide * u.sqrt();
                // its front is round
                let lead = (0.25 / (q.to - q.from).abs()).min(0.2) * (4.0 * v * (1.0 - v));
                let a = lerp(q.from, q.to, u * (1.0 + lead));
                let d = r.1 - w * (1.0 - v);
                add(c, mul((dmath::cos(a), -0.6 * dmath::sin(a)), d * pose.s))
            };
            let along = |i: i32| lerp(tail, 1.0, f64::from(i) / 24.0);
            let mut p: Vec<P2> = (0..=24).map(|i| at(along(i), b)).collect();
            p.extend((1..5).map(|i| at(1.0, lerp(b, a, f64::from(i) / 5.0))));
            p.extend((0..=24).rev().map(|i| at(along(i), a)));
            ink::flat(cv, &p, col, out);
        };
        let col = match q.thing {
            Thing::Number { rim, .. } | Thing::Letter { rim, .. } => rim,
            _ => self.show.col,
        };
        // (a grey streak in a white smear is none: then its own orange)
        let grey = col.iter().max().unwrap_or(&0) - col.iter().min().unwrap_or(&0) < 40;
        let col = if grey { [255, 158, 66] } else { col };
        band(0.0, 1.0, 0.0, ink.white[0], Some(ink.out));
        band(0.0, 0.40, 0.1, ink.white[1], None);
        band(0.60, 0.86, 0.15, col, None);
    }

    /// The part of the goose that is out of the ring, laid on the finished picture `img`: over the ropes, the score board and
    /// the words.
    fn over_board(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Img<u8>) {
        let Some(now) = self.now(p, f).filter(|n| n.out) else {
            return;
        };
        let cv = &now.head.cv;
        for y in cv.y0.max(0)..(cv.y0 + cv.h).min(H as i32) {
            for x in cv.x0.max(0)..(cv.x0 + cv.w).min(W as i32) {
                if let Some(c) = cv.get(x, y) {
                    img.px_mut(x as usize, y as usize).copy_from_slice(&c);
                }
            }
        }
    }
}

impl Look for GooseLook {
    /// Its VS card's panel: webbed prints over crossed-out bread.
    fn title_pattern(&self, base: &mut RgbF) {
        crate::fighters::shared::panels::goose(base);
    }

    /// Feathers, for its K.O.
    fn shards(&self) -> Vec<String> {
        std::iter::repeat_n("feather".to_string(), 22).collect()
    }

    /// And the goose is there already: its neck out between the words, hissing at the enemy.
    fn title_worn(&self, side: usize, r: f64) -> Option<[Img<u8>; 2]> {
        let half = (3.0 * r).ceil() as i32;
        let layer = |parts: &[Part]| {
            let c = (f64::from(half), f64::from(half));
            let pose = title_pose(side, c, r / 27.0);
            let mut cv = Canvas::round(c, half, half);
            for &part in parts {
                pose.draw(&mut cv, part);
            }
            let n = 2 * half + 1;
            let mut img = Img::<u8>::new(n as usize, n as usize, 4);
            for y in 0..n {
                for x in 0..n {
                    if let Some([r, g, b]) = cv.get(x, y) {
                        img.px_mut(x as usize, y as usize).copy_from_slice(&[r, g, b, 255]);
                    }
                }
            }
            img
        };
        Some([
            layer(&[Part::Behind]),
            layer(&[Part::Front, Part::Neck, Part::HeadUnder]),
        ])
    }

    fn sprite_k(&self) -> f64 {
        0.86
    }

    fn spark_big(&self) -> &[&str] {
        &["ram", "snap", "bar"]
    }

    fn spark_flash(&self) -> &[&str] {
        &["ram", "snap"]
    }

    fn flash_hits(&self) -> &[&str] {
        &["ram", "snap", "bar"]
    }

    fn fringe_hits(&self) -> &[&str] {
        &["ram", "snap"]
    }

    fn quiet_hits(&self) -> &[&str] {
        &["peck", "crumb"]
    }

    fn spark(&self, p: &PictureCtx, e: &Event) -> Spark {
        let (n, speed, life) = match e.s(7) {
            "ram" | "snap" => (22, 3.8, 0.34),
            "bar" => (16, 3.2, 0.30),
            "whack" => (10 + (e.f(4) * 1.2).min(8.0) as usize, 2.7, 0.24),
            "pop" => (6, 1.9, 0.20),
            _ => (3, 1.2, 0.14),
        };
        (p.col[1 - self.k].map(|c| c * 0.6 + 100.0), n, speed, life)
    }

    fn hit_glow(&self, _p: &PictureCtx, e: &Event) -> Option<(f64, f64)> {
        match e.s(7) {
            "ram" | "snap" => Some((64.0, 0.55)),
            "bar" => Some((52.0, 0.42)),
            "whack" => Some((44.0, 0.34)),
            _ => None,
        }
    }

    fn bold_hit_size(&self, _p: &PictureCtx, e: &Event, by_damage: HitSize) -> Option<HitSize> {
        Some(match e.s(7) {
            "ram" | "snap" => HitSize::Heavy,
            "bar" | "whack" => by_damage.max(HitSize::Solid),
            "pop" => HitSize::Solid,
            _ => HitSize::Tap,
        })
    }

    fn state(&self, _p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, _phase: Phase, _gl: f64) {
        let Some(m) = self.show.track.at(t) else { return };
        let sx = if kk == self.k {
            m.sx
        } else {
            m.gum.map_or(1.0, |g| 1.0 + 0.10 * g.thin)
        };
        if (sx - 1.0).abs() > 0.005 && !st.shattered {
            st.sx = Some(sx);
            st.sy = Some(2.0 - sx);
        }
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "tn_whack" if e.i(4) != 0 => Some(match (e.i(3), e.i(7)) {
                (3, _) => 1.8,
                (1, _) => 1.7,
                _ => 1.0 + (e.i(8) as f64 / 60.0).min(0.6),
            }),
            "tn_whack" => Some(0.4),
            "tn_ram" => Some(2.6),
            "tn_letgo" => Some(2.6),
            "tn_rip" => Some(1.6),
            "tn_bonk" => Some(1.0),
            "tn_pop" => Some(0.6),
            _ => None,
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if f.t >= p.show.grid.t_glide {
            return;
        }
        self.show.things.floor(p, f, &self.show.track, arr);
        self.show.kids.floor(p, f, arr);
        self.show.feed.floor(p, f, arr);
    }

    fn items_ball(&self, p: &PictureCtx, f: &FrameCtx<'_>, _st: &BallState) -> Vec<(f64, Payload)> {
        let Some(now) = self.now(p, f) else {
            return Vec::new();
        };
        let mut out: Vec<(f64, Payload)> = vec![
            (now.behind.z, Box::new(Layer::Behind)),
            (now.front.z, Box::new(Layer::Front)),
        ];
        if !now.out {
            out.push((now.head.z, Box::new(Layer::Head)));
        }
        out
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<Prop> = self.show.things.items(p, f, &self.show.track);
        out.extend(self.show.kids.items(p, f));
        out.extend(self.show.feed.items(p, f));
        out.into_iter().map(|q| (q.z, Box::new(q) as Payload)).collect()
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        if let Some(q) = payload.downcast_ref::<Prop>() {
            q.lay(fr);
        } else if let Some(layer) = payload.downcast_ref::<Layer>()
            && let Some(now) = self.now(p, f)
        {
            match layer {
                Layer::Behind => now.behind.lay(fr),
                Layer::Front => now.front.lay(fr),
                Layer::Head => now.head.lay(fr),
            }
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        if let Some(now) = self.now(p, f)
            && now.out
        {
            now.head.cv.lay_over(arr, 1.0);
        }
        if f.t < p.show.grid.t_glide {
            self.show.things.over(f, arr);
        }
        self.show.kids.over(p, f, arr);
        self.show.feed.over(p, f, arr);
    }

    fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let mut out = self.show.kids.before_rings(p, f, depth);
        out.extend(self.show.feed.before_rings(p, f, depth));
        let Some(now) = self.now(p, f) else {
            return out;
        };
        for q in [&now.front, &now.head] {
            if q.z >= now.ball && !now.out {
                continue;
            }
            // what something nearer covers is not in front
            out.extend(
                q.cv.covers()
                    .into_iter()
                    .filter(|&i| now.out || depth.px(i % W, i / W)[0] >= q.z as f32 - 1e-3),
            );
        }
        out
    }

    fn over_ui(&self, p: &PictureCtx, img: &mut Img<u8>, _log: &mut DrawLog, f: &FrameCtx<'_>, _drawn: &[DrawnBall]) {
        self.show.board.over(p, f, img);
        self.over_board(p, f, img);
    }

    fn word_gap(&self, _p: &PictureCtx, word: &str, t: f64) -> Option<usize> {
        self.show.board.word_gap(word, t)
    }

    fn foe_hud(&self, _p: &PictureCtx, img: &mut Img<u8>, part: HudPart, at: &HudSide<'_>, t: f64) -> bool {
        self.show.board.hud(img, part, at, t)
    }

    fn foe_bar_off(&self, _p: &PictureCtx, t: f64) -> bool {
        self.show.board.bar_off(t)
    }

    fn ends_number(&self, _p: &PictureCtx, t0: f64) -> Option<f64> {
        self.show.board.ends_number(t0)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shard(
        &self,
        _p: &PictureCtx,
        arr: &mut Img<f32>,
        cam: &Cam,
        _kind: &str,
        pos: V3,
        rot: f64,
        size: f64,
        _curl: f64,
    ) {
        let c = cam.wp(&[to_world(pos[0], pos[2], pos[1])])[0];
        let mut cv = Canvas::round(c, 24, 24);
        feather(&mut cv, c, rot, 1.2 * size / 0.1, [255, 253, 246]);
        cv.lay_over(arr, 1.0);
    }
}
