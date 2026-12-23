//! HARP's second form in the picture: THE HARP SEAL. A grown harp seal balances the harp's ball on its nose. What it does when is
//! worked out once from the fight's events (`form2/show.rs`), how it moves is `form2/acts.rs` and how it is drawn `form2/seal.rs`;
//! `form2/letter.rs` (SEALED) and `form2/orca.rs` (ORCA-STRA) draw the ring itself. Here is where all of that is this frame, and
//! who is in front of whom.
//!
//! The harp's place in the fight is the point of the floor under the seal's nose. The picture lifts its ball from there to
//! wherever the act has it: the ball never lies on the floor.

use bf_core::dmath as dm;
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::ropes::RopeEv;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{A, R_BALL as R, to_world};

mod acts;
mod canvas;
mod letter;
mod orca;
pub(super) mod panel;
mod seal;
mod show;

use canvas::{Canvas, P2, Rgb, mix};
use letter::{Floor, Letter};
use orca::Orca;
use show::{Show, W2, Word, across, aside, dist, go};

/// A ball's radius in pixels where the seal is drawn at its own size.
const RP: f64 = 21.6;
/// A ball with its health ring.
const RINGED: f64 = 31.0;
const INK: Rgb = [22, 18, 30];
/// How high a ball is lifted at most (ring units).
const HIGHEST: f64 = 2.8;

/// The fields in which the picture's state of its ball carries the seal's own place from [`Seal::state`] to the drawing.
const AT: [&str; 2] = ["hp_x", "hp_z"];

/// What it hands the painter.
enum Item {
    /// Everything that lies on the floor: ice, folded canvas, its trail, its shadow; and the orca behind the balls.
    Floor,
    Body,
    /// Fish in the air, over its ball.
    Fish,
    /// The orca before the balls, the star of a slap.
    Front,
}

/// One frame of it, kept from one hook to the next.
struct Now {
    /// The floor under its nose on the picture, and its scale.
    at: P2,
    s: f64,
    act: acts::Act,
    body: Canvas,
    depth: f64,
    /// The orca and the letter as far as they stand before everything.
    front: Option<Canvas>,
    air: Option<Canvas>,
}

/// The second form's look.
#[derive(Clone, Debug)]
pub(super) struct Second {
    k: usize,
    show: Show,
}

/// Where a point of the ring is on the picture.
fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// The seal's scale at `q`.
fn scale(cam: &Cam, q: W2) -> f64 {
    R * cam.f / cam.depth(&[to_world(q[0], q[1], R)])[0] / RP
}

/// Where the canvas lies on the picture.
fn floor(cam: &Cam) -> Floor {
    // (a little over the ropes' feet)
    let a = A + 0.13;
    let mid = px(cam, [0.0, 0.0], 0.0);
    let right = px(cam, aside([0.0, 0.0], 1.0, 0.0), 0.0);
    Floor {
        left: px(cam, [-a, a], 0.0),
        right: px(cam, [a, -a], 0.0),
        bottom: px(cam, [a, a], 0.0),
        top: px(cam, [-a, -a], 0.0),
        mid,
        unit: right.0 - mid.0,
    }
}

/// Where the last stand's heap of fish is, from the seal's `spot`, at scale 1.
fn heap(cam: &Cam, spot: W2, side: f64) -> P2 {
    let at = px(cam, spot, 0.0);
    let o = Orca {
        u: 0.0,
        floor: floor(cam),
        spot: at,
        side,
        heap: 0,
        hole: None,
        has: false,
        look: side,
        way: side,
        gone: 0.0,
    };
    let (h, s) = (o.heap_at(), scale(cam, spot));
    ((h.0 - at.0) / s, (h.1 - at.1) / s)
}

/// Puts a ball's middle on the pixel `to`: moves its place to the side and lifts it. What lies higher than [`HIGHEST`] is moved
/// up the picture instead, or it would swell as it comes near the camera.
fn put(st: &mut BallState, cam: &Cam, to: P2) {
    for i in 0..8 {
        let high = i > 3 && st.lift >= HIGHEST;
        let at = |x: f64, h: f64| {
            let (d, h) = if high { (-h, 0.0) } else { (0.0, h) };
            px(cam, aside(st.p, x, d), R + st.lift + h)
        };
        let (from, side, up) = (at(0.0, 0.0), at(0.1, 0.0), at(0.0, 0.1));
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let h = 0.1 * dy / (up.1 - from.1);
        let x = 0.1 * (dx - (up.0 - from.0) * h / 0.1) / (side.0 - from.0);
        st.p = aside(st.p, x, if high { -h } else { 0.0 });
        if !high {
            st.lift = (st.lift + h).min(HIGHEST);
        }
        if dx.abs() + dy.abs() < 0.05 {
            break;
        }
    }
}

/// Straight letters in gold with a dark edge, their middle at `c`.
fn label(cv: &mut Canvas, s: &str, c: P2) {
    const SC: i32 = 2;
    let n = s.chars().count() as i32;
    let (x0, y0) = (
        c.0.round() as i32 - (6 * n - 1) * SC / 2,
        c.1.round() as i32 - 7 * SC / 2,
    );
    for (grow, edge) in [(2, true), (0, false)] {
        for (i, ch) in (0..).zip(s.chars()) {
            for (gy, row) in (0..).zip(font::glyph(ch).into_iter().flatten()) {
                for (gx, _) in (0..).zip(row.iter()).filter(|(_, on)| **on) {
                    let (x, y) = (x0 + (6 * i + gx) * SC, y0 + gy * SC);
                    let col = mix([255, 236, 140], [246, 176, 40], f64::from(gy) / 6.0);
                    for dy in -grow..SC + grow {
                        for dx in -grow..SC + grow {
                            cv.put(x + dx, y + dy, if edge { INK } else { col });
                        }
                    }
                }
            }
        }
    }
}

/// A word round `c`, `sc` pixels a dot of the font.
fn word(cv: &mut Canvas, s: &str, c: P2, sc: i32, top: Rgb, low: Rgb) {
    let n = s.chars().count() as i32;
    let (w, h) = ((6 * n - 1) * sc, 7 * sc);
    let c = (
        c.0.clamp(0.5 * f64::from(w) + 8.0, 352.0 - 0.5 * f64::from(w)),
        c.1.clamp(100.0, H as f64 - 40.0),
    );
    let (x0, y0) = (c.0 - 0.5 * f64::from(w), c.1 - 0.5 * f64::from(h));
    let mut dots = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = font::glyph(ch) else { continue };
        let hop = if i % 2 == 0 { -0.5 } else { 0.5 };
        for (gy, row) in g.iter().enumerate() {
            for gx in (0..row.len()).filter(|&gx| row[gx]) {
                let lean = (3.0 - gy as f64) * 0.18 * f64::from(sc);
                dots.push((
                    (x0 + f64::from((i as i32 * 6 + gx as i32) * sc) + lean).round() as i32,
                    (y0 + f64::from(gy as i32 * sc) + hop * f64::from(sc)).round() as i32,
                    gy,
                ));
            }
        }
    }
    let grow = 2 + sc / 4;
    for &(x, y, _) in &dots {
        for dy in -grow..sc + grow {
            for dx in -grow..sc + grow {
                cv.put(x + dx, y + dy, INK);
            }
        }
    }
    for &(x, y, gy) in &dots {
        for dy in 0..sc {
            for dx in 0..sc {
                cv.put(x + dx, y + dy, mix(top, low, gy as f64 / 6.0));
            }
        }
    }
}

/// The floor's colour as it is lit: the middle one of many places of it, so that a shadow or a mark does not count.
fn lit(arr: &Img<f32>, f: &Floor) -> Rgb {
    let mut v: [Vec<f32>; 3] = Default::default();
    for i in -6..=6 {
        for j in -6..=6 {
            let (x, y) = (f.mid.0 + 11.0 * f64::from(i), f.mid.1 + 9.0 * f64::from(j));
            if f.out(x, y) < 0.75 && x >= 0.0 && y >= 0.0 && x < W as f64 && y < H as f64 {
                let q = arr.px(x as usize, y as usize);
                (0..3).for_each(|c| v[c].push(q[c]));
            }
        }
    }
    v.map(|mut a| {
        a.sort_by(f32::total_cmp);
        a.get(a.len() / 2).copied().unwrap_or(128.0).clamp(0.0, 255.0) as u8
    })
}

impl Second {
    /// The seal of side `k`, if this fight was fought in its form.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Option<Second> {
        Show::read(p, k).map(|show| Second { k, show })
    }

    fn fight(p: &PictureCtx, k: usize, t: f64) -> W2 {
        p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), k)
    }

    /// The clock of what lies in the ring.
    fn place(&self, p: &PictureCtx, t: f64, at: W2) -> W2 {
        self.show.place(t, at, |t| Second::fight(p, self.k, t))
    }

    fn letter(&self, cam: &Cam, t: f64, paint: Rgb) -> Option<Letter> {
        let (l, u, gone) = self.show.letter(t)?;
        let l = Letter {
            u,
            floor: floor(cam),
            paint,
            inside: l.shut.filter(|s| t >= s.0).map(|s| px(cam, s.1, R)),
            gone: 0.0,
        };
        Some(if gone > 0.0 { l.finish(gone) } else { l })
    }

    fn orca(&self, cam: &Cam, t: f64) -> Option<Orca> {
        let (b, u, gone) = self.show.orca(t)?;
        let o = Orca {
            u,
            floor: floor(cam),
            spot: px(cam, b.spot, 0.0),
            side: b.side,
            heap: self.show.on_heap(b, u),
            hole: b.hole.map(|h| px(cam, h.0, 0.0)),
            has: b.has,
            look: b.look,
            way: b.tail.map_or(b.look, |q| {
                if across([q.1[0] - q.0[0], q.1[1] - q.0[1]]).0 < 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }),
            gone: 0.0,
        };
        Some(if gone > 0.0 { o.finish(gone) } else { o })
    }

    // ------------------------------------------------------------------------------------------------ the balls

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        let cam = p.camera(t);
        if kk != self.k {
            if phase == Phase::Fight {
                self.enemy(p, &cam, st, t.min(p.t_ko));
            }
            return;
        }
        let at = self.place(p, t, st.p);
        st.extra.insert(AT[0].into(), at[0]);
        st.extra.insert(AT[1].into(), at[1]);
        if self.show.bereft_at(t) {
            return;
        }
        let act = self.show.act(t);
        let Some(b) = act.ball else { return };
        let (o, s) = (px(&cam, at, 0.0), scale(&cam, at));
        st.p = at;
        st.lift = 0.0;
        put(st, &cam, (o.0 + s * b.0, o.1 + s * b.1));
        // over the seal, whatever that is over
        let foe = Second::fight(p, 1 - self.k, t);
        st.paint_h = Some(R);
        st.air_bias = cam.depth(&[to_world(st.p[0], st.p[1], R)])[0] - self.depth(&cam, at, foe, t) + 0.03;
    }

    /// How deep the seal is painted: as the part of it nearest to the enemy.
    fn depth(&self, cam: &Cam, at: W2, foe: W2, t: f64) -> f64 {
        let q = match self.show.yaw(t) {
            Some(y) => {
                let (x, d) = (dm::cos(y), -dm::sin(y));
                let (fx, fd) = across([at[0] - foe[0], at[1] - foe[1]]);
                let back = (fx * x + fd * d).clamp(0.0, 2.2);
                aside(at, -x * back, -d * back)
            }
            None => at,
        };
        cam.depth(&[to_world(q[0], q[1], R)])[0]
    }

    /// The enemy's ball, where this form has it.
    fn enemy(&self, p: &PictureCtx, cam: &Cam, st: &mut BallState, t: f64) {
        let q = self.show.pose(t);
        match q.foe {
            1 => st.lift = st.lift.max(q.foe_z),
            2 | 3 => {
                // in the strings it lies where they are drawn; that wears off as it flies
                if let Some(m) = self.show.strings(t) {
                    let me = Second::fight(p, self.k, t);
                    let (o, s) = (px(cam, me, 0.0), scale(cam, me));
                    let side = if m.0 < 0.0 { -1.0 } else { 1.0 };
                    let sits = aside(me, 0.45 * side, 0.0);
                    let near = 1.0 - go(dist(st.p, sits), 0.25, 1.6);
                    let from = px(cam, st.p, R);
                    let to = (o.0 + s * m.0, o.1 + s * m.1);
                    put(
                        st,
                        cam,
                        (from.0 + (to.0 - from.0) * near, from.1 + (to.1 - from.1) * near),
                    );
                    st.paint_h = Some(R);
                }
            }
            5 | 6 => {
                if let Some((_, u, _)) = self.show.letter(t)
                    && u > 5.45
                {
                    st.vis = false;
                }
            }
            7..=9 => {
                let Some((b, u, _)) = self.show.orca(t) else { return };
                let Some(o) = self.orca(cam, t) else { return };
                let to = match b.tail {
                    Some((_, end, t0, t1)) if t >= t0 => {
                        let (a, b) = (o.slap_at(), px(cam, end, R));
                        let v = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
                        let v = 1.0 - (1.0 - v) * (1.0 - v);
                        (a.0 + (b.0 - a.0) * v, a.1 + (b.1 - a.1) * v)
                    }
                    _ => {
                        // onto the bulge first
                        let v = b.hole.map_or(1.0, |h| go(t, h.1, h.1 + 0.4 * self.show.beat));
                        let (a, n) = (px(cam, st.p, R), o.nose());
                        if u < 10.0 {
                            (a.0 + (n.0 - a.0) * v, a.1 + (n.1 - a.1) * v)
                        } else {
                            n
                        }
                    }
                };
                let deep = cam.depth(&[to_world(st.p[0], st.p[1], R)])[0];
                put(st, cam, to);
                st.paint_h = Some(R);
                st.air_bias = cam.depth(&[to_world(st.p[0], st.p[1], R)])[0] - deep + 0.4;
            }
            _ => {}
        }
    }

    pub(super) fn hides_hp(&self, kk: usize, t: f64) -> bool {
        kk != self.k && matches!(self.show.pose(t).foe, 5 | 6) && self.show.letter(t).is_some_and(|l| l.1 > 5.45)
    }

    // ------------------------------------------------------------------------------------------------ the frame

    fn now<'a>(&self, f: &'a FrameCtx<'_>) -> Option<&'a Now> {
        f.memo[self.k]
            .get_or_init(|| Box::new(self.make(f)))
            .downcast_ref::<Option<Now>>()?
            .as_ref()
    }

    fn make(&self, f: &FrameCtx<'_>) -> Option<Now> {
        let st = &f.fs[self.k];
        let q = [*st.extra.get(AT[0])?, *st.extra.get(AT[1])?];
        if !self.show.there(f.t) {
            return None;
        }
        let (at, s) = (px(f.cam, q, 0.0), scale(f.cam, q));
        let act = self.show.act(f.t);
        let mut body = Canvas::round((at.0, at.1 - 40.0), 170, 190);
        act.draw(&mut body, at, s);
        let foe = f.fs[1 - self.k].p;
        let screen = |on: bool, g: &dyn Fn(&mut Canvas)| {
            on.then(|| {
                let mut c = Canvas::screen();
                g(&mut c);
                c
            })
        };
        let (o, l) = (self.orca(f.cam, f.t), self.letter(f.cam, f.t, [128; 3]));
        Some(Now {
            at,
            s,
            body,
            depth: self.depth(f.cam, q, foe, f.t),
            act,
            front: screen(o.is_some(), &|c| {
                if let Some(o) = &o {
                    o.front(c);
                }
            }),
            air: screen(l.is_some(), &|c| {
                if let Some(l) = &l {
                    l.air(c);
                }
            }),
        })
    }

    pub(super) fn items(&self, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = vec![(f64::MAX, Box::new(Item::Floor))];
        if let Some(n) = self.now(f) {
            out.push((n.depth, Box::new(Item::Body)));
            out.push((n.depth - 0.04, Box::new(Item::Fish)));
        }
        out.push((f64::MIN, Box::new(Item::Front)));
        out
    }

    pub(super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let mut arr = fr.array();
        let drew = match item {
            Item::Floor => self.on_floor(p, f, &mut arr),
            Item::Body => self.now(f).is_some_and(|n| {
                if let Some((yaw, long, round)) = self.show.whips(f.t) {
                    let mut c = Canvas::round((n.at.0, n.at.1), 120, 90);
                    seal::arcs(&mut c, n.at, yaw, round, long, n.s);
                    c.lay(&mut arr, 0.9);
                }
                n.body.lay(&mut arr, 1.0);
                true
            }),
            Item::Fish => self.fish(f, &mut arr),
            Item::Front => self.in_front(f, &mut arr),
        };
        if drew {
            for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
                *b = *a as u8;
            }
        }
    }

    /// Ice, canvas, trail, shadows, and the orca behind the balls.
    fn on_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) -> bool {
        let cam = f.cam;
        let mut drew = false;
        let lay = |g: &dyn Fn(&mut Canvas), a: f64, arr: &mut Img<f32>| {
            let mut c = Canvas::screen();
            g(&mut c);
            c.lay(arr, a);
        };
        let paint = lit(arr, &floor(cam));
        let (o, l) = (self.orca(cam, f.t), self.letter(cam, f.t, paint));
        if o.is_none() && l.is_none() {
            self.trail(p, f, arr);
        }
        if let Some(l) = &l {
            lay(&|c| l.under(c), 1.0, arr);
            lay(&|c| l.flaps(c), 1.0, arr);
            drew = true;
        }
        if let Some(o) = &o {
            lay(&|c| o.ice(c), 1.0, arr);
            drew = true;
        }
        if drew {
            // what has been laid over the floor has covered the balls' own shadows
            for (k, st) in f.fs.iter().enumerate().filter(|(_, s)| s.vis && !s.shattered) {
                if k == self.k || st.lift > 2.5 {
                    continue;
                }
                let (c, s) = (px(cam, st.p, 0.0), scale(cam, st.p) / (1.0 + 0.4 * st.lift));
                lay(&|cv| cv.ellipse(c, 20.0 * s, 11.0 * s, [0; 3]), 0.35, arr);
            }
        }
        self.rain(p, f, arr);
        if let Some(n) = self.now(f) {
            lay(&|c| n.act.shadow(c, n.at, n.s), 0.4, arr);
        }
        if let Some(o) = &o {
            lay(&|c| o.back(c), 1.0, arr);
        }
        true
    }

    /// Beats since the wax stamp has come down (it has won), and how much of that show is left.
    fn praised(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> (f64, f64) {
        (
            (f.t - self.show.approved) / self.show.beat,
            1.0 - go(f.t, p.show.grid.t_glide, p.show.grid.t_glide + 0.5),
        )
    }

    /// It has won: fish rain and lie about.
    fn rain(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (v, left) = self.praised(p, f);
        if v < 0.0 || left <= 0.0 {
            return;
        }
        let g = floor(f.cam);
        let mut cv = Canvas::screen();
        for i in 0..14_usize {
            let r = |k: u32| letter::dice(i + 3, k);
            let fell = v - 0.8 - 0.55 * i as f64;
            if fell < 0.0 {
                continue;
            }
            // round the wax, not on it
            let a = std::f64::consts::TAU * r(1);
            let q = g.within((g.mid.0 + 118.0 * dm::cos(a), g.mid.1 + 14.0 + 96.0 * dm::sin(a)), 0.82);
            let drop = (1.0 - fell / 0.8).max(0.0);
            let way = 6.0 * r(2) + 5.0 * drop;
            seal::fish(&mut cv, (q.0, q.1 - 300.0 * drop * (2.0 - drop) * 0.7), way, 17.0, 99.0);
        }
        cv.lay(arr, left);
    }

    /// The wax and its words, stamped on the whole ring, ropes and all.
    fn stamp(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (v, left) = self.praised(p, f);
        if v < 0.0 || left <= 0.0 {
            return;
        }
        let g = floor(f.cam);
        let c = (g.mid.0, g.mid.1 + 73.0);
        let mut cv = Canvas::screen();
        let big = if v < 0.18 { 1.5 - 2.6 * v } else { 1.0 };
        letter::print(&mut cv, c, big);
        if v > 0.12 {
            label(&mut cv, "SEAL OF", (c.0, c.1 - 38.0));
            label(&mut cv, "APPROVAL", (c.0, c.1 + 41.0));
        }
        cv.lay(arr, left);
    }

    /// The strips of ice its belly has left.
    fn trail(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let beat = self.show.beat;
        let t = if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t };
        let mut c = Canvas::screen();
        for &(a, b) in self.show.slides.iter().filter(|s| t > s.0 && t < s.1 + 8.0 * beat) {
            let end = b.min(t);
            let n = ((end - a) * 24.0).ceil().max(1.0) as usize;
            let path: Vec<(P2, f64)> = (0..=n)
                .map(|i| {
                    let ti = a + (end - a) * i as f64 / n as f64;
                    let q = if ti > p.t_ko {
                        p.fighter(self.k, ti).extra.get(AT[0]).map_or([0.0, 0.0], |_| {
                            let st = p.fighter(self.k, ti);
                            [st.extra[AT[0]], st.extra[AT[1]]]
                        })
                    } else {
                        Second::fight(p, self.k, ti)
                    };
                    (px(f.cam, q, 0.0), (t - ti) / beat)
                })
                .collect();
            seal::strip(&mut c, &path, scale(f.cam, [0.0, 0.0]));
        }
        c.lay(arr, 0.85);
    }

    /// The fish on their way from the stands.
    fn fish(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>) -> bool {
        let Some(n) = self.now(f) else { return false };
        let mut c = Canvas::screen();
        let mut any = false;
        for (i, m) in self.show.meals.iter().enumerate() {
            if !(m.t0..m.t1).contains(&f.t) {
                continue;
            }
            let v = (f.t - m.t0) / (m.t1 - m.t0);
            let mouth = n.act.places();
            let front = if mouth.way.0 < 0.0 { -1.0 } else { 1.0 };
            // out of the crowd over the far ropes, on the side it looks to
            let from = (
                (n.at.0 + front * (95.0 + 23.0 * (i % 3) as f64)).clamp(24.0, 336.0),
                118.0 + 9.0 * (i % 2) as f64,
            );
            let from = ((from.0 - n.at.0) / n.s, (from.1 - n.at.1) / n.s);
            let yaw = if front < 0.0 { std::f64::consts::PI } else { 0.0 };
            let q = acts::thrown(from, mouth.mouth, yaw, v, 26.0, 18.0);
            seal::fish(
                &mut c,
                (n.at.0 + n.s * q.at.0, n.at.1 + n.s * q.at.1),
                q.way,
                n.s * q.long,
                n.s * q.cut,
            );
            any = true;
        }
        c.lay(arr, 1.0);
        any
    }

    fn in_front(&self, f: &FrameCtx<'_>, arr: &mut Img<f32>) -> bool {
        let mut drew = false;
        if let Some(c) = self.now(f).and_then(|n| n.front.as_ref()) {
            c.lay(arr, 1.0);
            drew = true;
        }
        let mut c = Canvas::screen();
        for (t0, q) in &self.show.stars {
            let u = (f.t - t0) / 0.2;
            if (0.0..1.0).contains(&u) {
                seal::star(&mut c, px(f.cam, *q, R), u, 1.25);
                drew = true;
            }
        }
        c.lay(arr, 1.0);
        drew
    }

    /// Over the ropes: the letter in flight, and the words.
    pub(super) fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        if let Some(c) = self.now(f).and_then(|n| n.air.as_ref()) {
            c.lay(arr, 1.0);
        }
        if f.t >= p.t_hs {
            self.stamp(p, f, arr);
            return;
        }
        let mut cv = Canvas::screen();
        for w in &self.show.says {
            let v = (f.t.min(p.t_ko) - w.t) / self.show.beat;
            let (s, sc, top, low, life): (_, _, Rgb, Rgb, _) = match w.what {
                Word::Arf => ("ARF!", 2, [255, 252, 236], [250, 214, 130], 0.9),
                Word::Hic => ("HIC!", 3, [240, 250, 255], [120, 196, 246], 0.9),
                Word::Twang => ("TWANG!", 3, [255, 236, 130], [246, 140, 30], 0.8),
                Word::Splat => ("SPLAT!", 4, [255, 236, 120], [246, 150, 24], 1.2),
            };
            if !(0.0..life).contains(&v) {
                continue;
            }
            let c = px(f.cam, w.at, 0.0);
            let big = if v < 0.1 { sc + 1 } else { sc };
            word(
                &mut cv,
                s,
                (c.0, c.1 + 34.0 + 6.0 * f64::from(sc) - 5.0 * v),
                big,
                top,
                low,
            );
        }
        cv.lay(arr, 1.0);
    }

    /// The pixels where it stands before a health ring.
    pub(super) fn before_rings(&self, f: &FrameCtx<'_>) -> Vec<usize> {
        let mut out = Vec::new();
        let Some(n) = self.now(f) else { return out };
        let ball = |k: usize| {
            let st = &f.fs[k];
            (st.vis && !st.shattered).then(|| px(f.cam, st.p, R + st.lift))
        };
        let (mine, foe) = (ball(self.k), ball(1 - self.k));
        let in_ring = |c: Option<P2>, x: i32, y: i32| {
            c.is_some_and(|c| dm::hypot(f64::from(x) - c.0, f64::from(y) - c.1) < RINGED)
        };
        let mut add = |c: &Canvas, not: Option<P2>| {
            c.each(|x, y, _| {
                if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H && !in_ring(not, x, y) {
                    out.push(y as usize * W + x as usize);
                }
            });
        };
        let theirs = &f.fs[1 - self.k];
        let deep = f.cam.depth(&[to_world(
            theirs.p[0],
            theirs.p[1],
            theirs.paint_h.unwrap_or(R + theirs.lift),
        )])[0]
            - theirs.air_bias;
        if n.depth < deep {
            add(&n.body, mine);
        }
        if let Some(c) = &n.front {
            add(c, foe);
        }
        if let Some(c) = &n.air {
            add(c, None);
        }
        if let (Some(a), Some(b)) = (mine, foe) {
            // of two balls the nearer one covers the other's ring too
            let own = &f.fs[self.k];
            let near = f
                .cam
                .depth(&[to_world(own.p[0], own.p[1], own.paint_h.unwrap_or(R + own.lift))])[0]
                - own.air_bias;
            let (top, low) = if near < deep { (a, b) } else { (b, a) };
            let r =
                |st: &BallState| R * f.cam.f / f.cam.depth(&[to_world(st.p[0], st.p[1], R + st.lift)])[0] * st.scale;
            let (rt, rl) = if near < deep {
                (r(own), r(theirs))
            } else {
                (r(theirs), r(own))
            };
            let i = rt.ceil() as i32;
            for (dx, dy) in (-i..=i).flat_map(|y| (-i..=i).map(move |x| (x, y))) {
                let (x, y) = (top.0.round() as i32 + dx, top.1.round() as i32 + dy);
                let d = |c: P2| dm::hypot(f64::from(x) - c.0, f64::from(y) - c.1);
                if d(top) < rt + 1.0
                    && (rl + 1.0..rl + 10.0).contains(&d(low))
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

    /// Whether ball `kk` throws no shadow of its own: what is balanced or carried high up would throw it far off, a dark disc
    /// that belongs to nobody. The seal's lies under it.
    pub(super) fn shadeless(&self, kk: usize, st: &BallState) -> bool {
        if kk == self.k {
            st.extra.contains_key(AT[0]) && st.lift > 0.5
        } else {
            st.lift > 1.2
        }
    }

    // ------------------------------------------------------------------------------------------------ camera and ropes

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Some(match e.kind.as_str() {
            "hp_slap" if e.i(7) == 0 => 0.4,
            "hp_slap" => {
                if e.i(8) == 0 {
                    0.9
                } else {
                    1.2
                }
            }
            "hpb_twang" => 0.8,
            "hpb_post" if e.i(3) == 2 => 1.8,
            "hpb_post" => 1.0,
            "hpc_splat" => 2.0,
            "hpc_burst" => 2.2,
            "hpd_breach" => 2.8,
            "hpd_tail" => 2.4,
            _ => return None,
        })
    }

    /// The jolts that come some beats after the event that tells of them.
    pub(super) fn shake_more(&self, e: &Event) -> Vec<(f64, f64)> {
        if e.who() != Some(self.k) {
            return Vec::new();
        }
        let at = |x: f64| e.f(3) + x * self.show.beat;
        match e.kind.as_str() {
            "hpc_start" => [(1.0, 0.6), (2.4, 0.4), (3.4, 0.4), (4.4, 0.4), (5.4, 0.7), (8.5, 0.9)]
                .iter()
                .filter(|q| {
                    self.show
                        .letters
                        .iter()
                        .any(|l| (l.t0 - e.f(3)).abs() < 1e-6 && at(q.0) < l.end)
                })
                .map(|q| (at(q.0), q.1))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "hpb_post" | "hpc_burst" | "hpd_tail" => Some(1.0),
            "hpd_breach" => Some(0.8),
            _ => None,
        }
    }

    /// All four ropes shoot the letter off.
    pub(super) fn rope_events(&self) -> Vec<RopeEv> {
        let beat = self.show.beat;
        self.show
            .letters
            .iter()
            .filter(|l| l.end > l.t0 + 8.5 * beat)
            .flat_map(|l| {
                let t = l.t0 + 8.5 * beat;
                [[0.0, A], [A, 0.0], [0.0, -A], [-A, 0.0]]
                    .into_iter()
                    .enumerate()
                    .map(move |(side, q)| RopeEv {
                        t,
                        side,
                        x: q[0],
                        z: q[1],
                        spd: 4.0,
                    })
            })
            .collect()
    }

    // ------------------------------------------------------------------------------------------------ its end

    pub(super) fn shard(arr: &mut Img<f32>, cam: &Cam, pos: V3, rot: f64, size: f64) {
        let c = cam.wp(&[to_world(pos[0], pos[2], pos[1])])[0];
        let mut cv = Canvas::round(c, 20, 20);
        seal::fish(&mut cv, c, rot, (12.0 + 30.0 * size).min(17.0), 99.0);
        cv.lay(arr, 1.0);
    }
}
