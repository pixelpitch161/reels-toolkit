//! BASS TROMBONE's look: its ball, which turns to marble while its stones stand, and the hooks that draw its moves
//! (`row.rs`, `skyline.rs`, `wreath.rs`, `monument.rs`, `laugh.rs`) from the fight's events.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::roster::FighterCfg;
use bf_picture::camera::V3;
use bf_picture::config;
use bf_picture::fx::particles::Emit;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Fx, Look, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL, to_world};

use super::finale::End;
use super::laugh::{self, GROUND};
use super::monument;
use super::portrait::Portrait;
use super::row::{self, Door, Row, Stone};
use super::skyline::Skyline;
use super::stone::{self, Block, DARK, LIT, MID, W2, mix, part, ramp, veins};
use super::vfx;
use super::words::{clear_of, plaque, plaque_size, say};
use super::wreath;

/// Seconds after the K.O. that all its stone goes back into the ground.
const REST: f64 = 0.9;

/// Its own instrument on its own gravestone: its dark shade, so that it reads on the marble.
const BURIED: V3 = [92.0, 128.0, 148.0];
/// The low special's name.
const LAST_LAUGH: &str = "LAST LAUGH!";

/// BASS TROMBONE's look.
#[derive(Debug, Default)]
pub struct BassTromboneLook {
    /// Its side.
    k: usize,
    /// Its rows of gravestones.
    rows: Vec<Row>,
    /// The slabs that shot up at its door.
    doors: Vec<Door>,
    /// Its wreaths.
    wreaths: Vec<wreath::Run>,
    /// Its monuments, and the drums that were shot out of them.
    towers: Vec<monument::Run>,
    drums: Vec<monument::Loose>,
    /// The gravestones outside the far ropes, and the giant they wake.
    skyline: Skyline,
    laughs: Vec<laugh::Run>,
    /// When a drum of its own ran into it, and where.
    pardons: Vec<(f64, W2)>,
    /// The enemy, as it is carved, and the fighter itself on its own gravestone.
    portrait: OnceLock<Portrait>,
    own: OnceLock<Portrait>,
    /// How the fight ends.
    end: Option<End>,
}

/// What a painter item of its is.
enum Item {
    /// A stone of a row.
    Stone(Stone, bool),
    /// A wreath, a tower, a drum on the loose, by number.
    Wreath(usize),
    Tower(usize),
    Drum(usize),
    /// The giant's arm.
    Arm(laugh::Giant),
    /// The gravestone at the fight's end.
    Last(Stone),
}

/// Across the screen, left to right, on the floor.
const U: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];

/// A colour bright enough to be read on stone.
fn readable(c: V3) -> V3 {
    let top = c[0].max(c[1]).max(c[2]).max(1.0);
    let k = (205.0 / top).max(1.0);
    let c = c.map(|v| (v * k + 0.0).min(255.0));
    let grey = (c[0] + c[1] + c[2]) / 3.0;
    if top < 60.0 { mix(c, [grey; 3], 0.2) } else { c }
}

impl BassTromboneLook {
    fn foe(&self, p: &PictureCtx) -> V3 {
        readable(p.col[1 - self.k])
    }

    fn portrait(&self, p: &PictureCtx) -> &Portrait {
        self.portrait.get_or_init(|| Portrait::of(p, 1 - self.k))
    }

    /// When its stones go back into the ground at the fight's end.
    fn t_end(&self, p: &PictureCtx) -> f64 {
        p.t_ko + REST
    }

    /// The rows whose stones or grave may show at `t`.
    fn now(&self, t: f64) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(move |r| r.shows(t))
    }

    /// How much of it is marble at `t`, 0 to 1.
    fn marble(&self, t: f64) -> f64 {
        let rows = self.now(t).map(|r| r.marble(t));
        let laughs = self.laughs.iter().map(|r| r.marble(t));
        let last = self.end.iter().map(|e| e.marble(t));
        rows.chain(laughs).chain(last).fold(0.0, f64::max)
    }

    /// How much of the enemy is marble at `t`.
    fn statue(&self, t: f64) -> f64 {
        self.towers.iter().map(|r| r.statue(t)).fold(0.0, f64::max)
    }

    /// A plaque with `what` on it from `when.0`, `when.1` seconds long, near the point `c` of the picture but off the balls,
    /// wherever they go meanwhile.
    fn sign(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>, what: &str, when: (f64, f64), c: (f64, f64)) {
        let u = f.t - when.0;
        if !(0.0..when.1).contains(&u) {
            return;
        }
        let balls: Vec<(f64, f64)> = (0..10)
            .map(|i| {
                let q = p
                    .run
                    .p(p.sim_i(when.0 + 0.2 * when.1 * f64::from(i / 2)), (i % 2) as usize);
                vfx::at(f.cam, q[0], q[1], R_BALL).s
            })
            .collect();
        let at = clear_of(c, plaque_size(what, 2), &balls, 26.0);
        plaque(arr, what, at, 2, shown(u, when.1));
    }

    fn foe_at(&self, p: &PictureCtx, t: f64) -> W2 {
        p.run.p(p.sim_i(t), 1 - self.k)
    }
}

impl Look for BassTromboneLook {
    /// Its own panel on the VS card ([`crate::fighters::shared::panels::bass_trombone`]).
    fn title_pattern(&self, base: &mut bf_picture::img::RgbF) {
        crate::fighters::shared::panels::bass_trombone(base);
    }

    /// On the bold card its gravestones fall like dominoes and get up again (24 pictures, 1.6 s round).
    fn title_pattern_frames(&self) -> usize {
        24
    }

    fn title_pattern_frame(
        &self,
        base: &mut bf_picture::img::RgbF,
        _card: &bf_picture::title::layout::Layout,
        i: usize,
        n: usize,
    ) {
        crate::fighters::shared::panels::bass_trombone_falling(base, i, n);
    }

    fn setup(&mut self, p: &PictureCtx, k: usize) {
        self.setup_as(p, k, &p.cfg[k]);
    }

    fn setup_as(&mut self, p: &PictureCtx, k: usize, _cfg: &FighterCfg) {
        self.k = k;
        let beat = p.show.grid.beat;
        let mine = p
            .rec
            .events
            .iter()
            .filter(|e| e.kind.starts_with("gs_") && e.who() == Some(k));
        for e in mine {
            row::read(&mut self.rows, e, beat);
            if e.kind == "gs_door" {
                self.doors.push(Door::read(e));
            }
            wreath::read(&mut self.wreaths, e);
            monument::read(&mut self.towers, &mut self.drums, e);
            self.skyline.read(e);
            laugh::read(&mut self.laughs, e);
            if e.kind == "gs_drum" && e.i(8) == 3 {
                self.pardons.push((e.t, p.run.p(p.sim_i(e.t), k)));
            }
        }
        self.end = Some(End::of(p, k));
        // the hand was the last hit: the giant stays until the victory's takes over
        if let (Some(r), Some(end)) = (self.laughs.last_mut(), &mut self.end) {
            if p.win == k && r.slammed().is_some_and(|s| s.0 >= p.t_ko - 0.05) {
                r.stay = end.stays();
            }
        }
        for r in &mut self.rows {
            r.slide(p, k);
        }
        for r in &mut self.wreaths {
            r.slide(p, k);
        }
    }

    /// It does not shatter: it is buried ([`super::finale`]).
    fn shatters(&self) -> bool {
        false
    }

    /// Its shatter parts, which nothing draws: chips of its marble.
    fn shards(&self) -> Vec<String> {
        vec!["chip".to_string(); 12]
    }

    /// Its HP number is not drawn while it is in its grave.
    fn hides_hp(&self, _p: &PictureCtx, kk: usize, t: f64) -> bool {
        kk == self.k && self.end.as_ref().is_some_and(|e| e.buried(t))
    }

    fn state(&self, _p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase, _gl: f64) {
        if phase != Phase::Fight {
            if kk == self.k
                && let Some(end) = &self.end
            {
                end.falls(st, t);
            }
            return;
        }
        if kk != self.k {
            // the statue on its monument
            if let Some((y, off)) = self.towers.iter().filter_map(|r| r.height(t)).next() {
                st.lift = st.lift.max(y);
                st.air_bias = st.air_bias.max(0.25);
                st.p = [st.p[0] + off * U[0], st.p[1] + off * U[1]];
            }
            // flat under the hand
            if let Some((sx, sy)) = self.laughs.iter().find_map(|r| r.squash(t)) {
                (st.sx, st.sy) = (Some(sx), Some(sy));
                // (this small a ball has no HP ring and no number, which would lie on the hand)
                st.scale = st.scale.min(0.945);
            }
            // it laughs at the giant
            if let Some(u) = self.laughs.iter().find_map(|r| r.laughs(t)) {
                st.lift = st
                    .lift
                    .max(0.16 * dmath::sin(u * 6.0 * dmath::PI).abs() * (1.0 - 0.6 * u));
            }
            return;
        }
        // it leans on the pebble as it taps it
        for (at, way) in self.now(t).filter_map(Row::tapped) {
            let u = part(at - 0.1, at, t) * (1.0 - part(at, at + 0.16, t));
            st.p = [st.p[0] + 0.16 * u * way[0], st.p[1] + 0.16 * u * way[1]];
        }
        // and hops to it as the stones come up
        let hop = self.now(t).map(|r| r.hop(t)).fold(0.0, f64::max);
        st.lift = st.lift.max(hop);
    }

    fn shake(&self, _p: &PictureCtx, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "gs_fall" if e.i(9) != 0 => Some(0.7),
            "gs_fall" => Some(0.3),
            "gs_door" => Some(0.35),
            "gs_small" => Some(0.25),
            "gs_clonk" if e.i(5) != 0 => Some(0.45),
            "gs_bump" => Some(0.12),
            "gs_second" => Some(0.5),
            "gs_clap" => Some(0.8),
            "gs_mon" => Some(0.15),
            "gs_shot" => Some(0.4),
            "gs_last" => Some(0.6),
            "gs_splat" => Some(1.0),
            "gs_rock" => Some(0.8),
            "gs_slam" => Some(1.6),
            _ => None,
        }
    }

    fn fx_event(&self, p: &PictureCtx, fx: &mut Fx, e: &Event) {
        if e.who() != Some(self.k) {
            return;
        }
        let stone = || Some(vec![LIT, MID, [104.0, 140.0, 148.0]]);
        match e.kind.as_str() {
            "gs_lock" => {
                if let Some(r) = self.rows.iter().find(|r| r.locked(e.t)) {
                    for (t, at, w) in r.sprouts() {
                        let up = Emit {
                            n: Some(3 + (3.0 * w) as i64),
                            col: stone(),
                            ..Emit::default()
                        };
                        fx.pa.emit(p.fx_clock(t), to_world(at[0], at[1], 0.05), "chips", &up);
                    }
                }
            }
            "gs_door" => {
                let up = Emit {
                    n: Some(8),
                    col: stone(),
                    ..Emit::default()
                };
                fx.pa.emit(p.fx_clock(e.t), to_world(e.f(3), e.f(4), 0.1), "chips", &up);
            }
            "gs_fall" => {
                let (foot, way) = ([e.f(3), e.f(4)], [e.f(5), e.f(6)]);
                let (w, h, hit) = (e.f(7), e.f(8), e.i(9) != 0);
                let side = [-way[1], way[0]];
                // dust out from under its edges, and chips off its head
                for i in 0..7 {
                    let u = f64::from(i) / 6.0 * 2.0 - 1.0;
                    for (a, b, out) in [
                        (h, u * 0.5 * w, way),
                        (0.5 * h + 0.5 * h * u, 0.5 * w * u.signum(), side),
                    ] {
                        let at = [foot[0] + way[0] * a + side[0] * b, foot[1] + way[1] * a + side[1] * b];
                        let s = if out == side { u.signum() } else { 1.0 };
                        let puff = Emit {
                            n: Some(if hit { 2 } else { 1 }),
                            dir: stone::way3([out[0] * s, out[1] * s]),
                            ..Emit::default()
                        };
                        fx.pa
                            .emit(p.fx_clock(e.t), to_world(at[0], at[1], 0.08), "puffs", &puff);
                    }
                }
                if hit {
                    let at = [foot[0] + way[0] * h, foot[1] + way[1] * h];
                    let chips = Emit {
                        n: Some(16),
                        dir: v3_up(stone::way3(way)),
                        col: stone(),
                        ..Emit::default()
                    };
                    fx.pa
                        .emit(p.fx_clock(e.t), to_world(at[0], at[1], 0.2), "chips", &chips);
                }
            }
            _ => {}
        }
    }

    fn fx_setup(&self, p: &PictureCtx, fx: &mut Fx) {
        let mut ring = |t: f64, at: W2, r: f64, n: usize, hard: f64, only: Option<f64>| {
            if t > p.t_ko + 0.05 && t < p.t_hs {
                return;
            }
            for i in 0..n {
                let d = match only {
                    // (an angle in the world: across and toward the camera)
                    Some(a) => {
                        let a = a + 0.5 * (i as f64 / n as f64 - 0.5);
                        let (x, z) = (dmath::cos(a), dmath::sin(a));
                        [(x + z) * U[0], (z - x) * U[0]]
                    }
                    None => monument::around(i, n),
                };
                let puff = Emit {
                    n: Some(if hard > 0.9 { 2 } else { 1 }),
                    dir: stone::way3(d),
                    scale: 0.7 + 0.4 * hard,
                    ..Emit::default()
                };
                let q = to_world(at[0] + d[0] * r, at[1] + d[1] * r, 0.06);
                fx.pa.emit(p.fx_clock(t), q, "puffs", &puff);
            }
            let chips = Emit {
                n: Some((7.0 * hard * hard) as i64),
                col: Some(vec![LIT, MID, [104.0, 140.0, 148.0]]),
                ..Emit::default()
            };
            fx.pa.emit(p.fx_clock(t), to_world(at[0], at[1], 0.15), "chips", &chips);
        };
        for r in &self.wreaths {
            for (t, at, hard, only) in r.thumps() {
                ring(t, at, wreath::OUT, if only.is_some() { 3 } else { 12 }, hard, only);
            }
        }
        for r in &self.towers {
            for (t, at, hard) in r.thumps() {
                ring(t, at, monument::OUT, 9, hard, None);
            }
        }
        for r in &self.laughs {
            if let Some((t, at, _)) = r.slammed() {
                ring(t, at, 1.5, 22, 1.8, None);
                ring(t + 0.04, at, 0.9, 12, 1.4, None);
            }
        }
        for (t, at) in self.skyline.sprouts() {
            ring(t, at, 0.1, 2, 0.4, None);
        }
        if let Some(end) = &self.end {
            let (t, at) = end.thump();
            ring(t, at, 0.95, 16, 1.2, None);
        }
        for (t, at) in self.drums.iter().filter_map(monument::Loose::crumbles) {
            ring(t, at, 0.3, 6, 0.8, None);
        }
    }

    fn shadows_free(&self, p: &PictureCtx, f: &FrameCtx<'_>, spot: V3) -> Vec<Vec<(f64, f64)>> {
        let (t, end) = (f.t, self.t_end(p));
        let mut out: Vec<Vec<(f64, f64)>> = self
            .now(t)
            .flat_map(|r| r.stones(t, end))
            .chain(self.doors.iter().filter_map(|d| d.stone(t, end)))
            .filter(|s| s.flat < 0.97)
            .map(|s| s.solid(None).shadow(spot))
            .collect();
        let mut all = |b: Block<'_>| out.extend(b.solids.iter().map(|s| s.shadow(spot)));
        for r in self.towers.iter().filter(|r| r.shows(t, end)) {
            all(r.block(t, LIT, end));
        }
        for d in self.drums.iter().filter(|d| d.shows(t, end)) {
            if let Some((b, _)) = d.block(t, end) {
                all(b);
            }
        }
        for r in self.wreaths.iter().filter(|r| r.shows(t)) {
            if let Some((b, _, y)) = r.block(t, self.foe_at(p, t), LIT, end) {
                if y < 1.2 {
                    all(b);
                }
            }
        }
        out
    }

    fn canvas_paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        for r in self.now(c.t) {
            r.paint(col, c, self.foe(p), self.t_end(p));
        }
        for r in &self.towers {
            r.paint(col, c, self.foe(p), self.t_end(p));
        }
        for r in &self.wreaths {
            r.paint(col, c, self.foe(p), self.t_end(p));
        }
        for r in &self.laughs {
            r.paint(col, c, self.foe_at(p, c.t), self.foe(p), self.t_end(p));
        }
        if let Some(end) = &self.end {
            end.paint(col, c, p.col[self.k], self.foe(p));
        }
    }

    fn bold_banner_wait(&self, _p: &PictureCtx, name: &str) -> f64 {
        match self.laughs.last() {
            Some(r) if name == LAST_LAUGH => r.wait(),
            _ => 0.0,
        }
    }

    fn glows(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, _drawn: &[DrawnBall]) {
        let end = self.t_end(p);
        for r in self.laughs.iter().filter(|r| r.shows(f.t, end)) {
            let k = r.flare(f.t);
            if k > 0.0 {
                for s in f.cam.wp(&r.giant(f.t, self.foe_at(p, f.t), end).eye_spots()) {
                    fr.glow(s.0, s.1, 9.0, self.foe(p), 0.6 * k);
                }
            }
        }
    }

    fn canvas_after(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let dim = self
            .laughs
            .iter()
            .map(|r| r.dim(c.t, self.t_end(p)))
            .fold(0.0, f64::max);
        if dim > 0.0 {
            let k = [1.0 - 0.52 * dim, 1.0 - 0.44 * dim, 1.0 - 0.34 * dim];
            for v in ic.iter_mut() {
                *v = std::array::from_fn(|ch| v[ch] * k[ch]);
            }
        }
    }

    fn canvas_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (t, end, foe) = (f.t, self.t_end(p), self.foe(p));
        let last = self.end.as_ref().and_then(|e| e.giant(t));
        let laughs = self.laughs.iter().filter(|r| r.shows(t, end));
        for g in laughs.map(|r| r.giant(t, self.foe_at(p, t), end)).chain(last) {
            if let Some(cut) = g.body(foe).cut(f.cam) {
                cut.behind(arr, f.cam, 1.0, GROUND);
            }
        }
        if let Some(cut) = self.skyline.block(t, foe, end).cut(f.cam) {
            cut.behind(arr, f.cam, 1.0, 0.0);
        }
    }

    fn items_free(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = Vec::new();
        for r in self.now(f.t) {
            for s in r.stones(f.t, self.t_end(p)) {
                let carved = s.big && r.carved();
                out.push((s.depth(f.cam), Box::new(Item::Stone(s, carved))));
            }
        }
        let end = self.t_end(p);
        for s in self.doors.iter().filter_map(|d| d.stone(f.t, end)) {
            out.push((s.depth(f.cam), Box::new(Item::Stone(s, false))));
        }
        for (i, r) in self.towers.iter().enumerate().filter(|(_, r)| r.shows(f.t, end)) {
            out.push((r.depth(f.cam, f.t), Box::new(Item::Tower(i))));
        }
        for (i, d) in self.drums.iter().enumerate().filter(|(_, d)| d.shows(f.t, end)) {
            if let Some((at, _)) = d.speed(f.t.min(end)) {
                out.push((d.depth(f.cam, at), Box::new(Item::Drum(i))));
            }
        }
        for r in self.laughs.iter().filter(|r| r.shows(f.t, end)) {
            let g = r.giant(f.t, self.foe_at(p, f.t), end);
            out.push((g.arm_depth(f.cam), Box::new(Item::Arm(g))));
        }
        if let Some(end) = &self.end {
            if let Some(g) = end.giant(f.t) {
                out.push((g.arm_depth(f.cam), Box::new(Item::Arm(g))));
            }
            if let Some(s) = end.stone(f.t) {
                out.push((s.depth(f.cam), Box::new(Item::Last(s))));
            }
        }
        for (i, r) in self.wreaths.iter().enumerate() {
            if r.shows(f.t) && !r.on_front_post(f.t) {
                if let Some((_, at, y)) = r.block(f.t, self.foe_at(p, f.t), LIT, end) {
                    out.push((r.depth(f.cam, at, y), Box::new(Item::Wreath(i))));
                }
            }
        }
        out
    }

    fn draw_item(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let (foe, end) = (self.foe(p), self.t_end(p));
        let block = match payload.downcast_ref::<Item>() {
            Some(Item::Stone(s, carved)) => {
                let pic = carved.then(|| (self.portrait(p), foe));
                let mut b = Block::new();
                b.add(s.solid(pic));
                b
            }
            Some(&Item::Tower(i)) => self.towers[i].block(f.t, foe, end),
            Some(&Item::Drum(i)) => match self.drums[i].block(f.t, end) {
                Some((b, _)) => b,
                None => return,
            },
            Some(&Item::Wreath(i)) => match self.wreaths[i].block(f.t, self.foe_at(p, f.t), foe, end) {
                Some((b, _, _)) => b,
                None => return,
            },
            Some(Item::Arm(g)) => g.arm(),
            Some(Item::Last(s)) => {
                let pic = if p.win == self.k {
                    (self.portrait(p), foe)
                } else {
                    (self.own.get_or_init(|| Portrait::of(p, self.k)), BURIED)
                };
                let mut b = Block::new();
                b.add(s.solid(Some(pic)));
                b
            }
            None => return,
        };
        if let Some(cut) = block.cut(f.cam) {
            match payload.downcast_ref::<Item>() {
                Some(Item::Arm(g)) if g.presses => cut.onto_frame(fr),
                _ => cut.into_frame(fr),
            }
        }
    }

    fn over_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        // a wreath on the near corner's post hangs in front of it
        for r in self.wreaths.iter().filter(|r| r.on_front_post(f.t)) {
            if let Some((b, _, _)) = r.block(f.t, self.foe_at(p, f.t), self.foe(p), self.t_end(p)) {
                if let Some(cut) = b.cut(f.cam) {
                    cut.over(arr, depth);
                }
            }
        }
        // the banner makes way for the K.O.: if the hand was the last hit, the move says its name itself
        if let Some((t, _, _)) = self.laughs.iter().find_map(laugh::Run::slammed) {
            let u = f.t - t;
            if t >= p.t_ko - 0.05 && (0.0..1.5).contains(&u) {
                plaque(arr, LAST_LAUGH, (180.0, 414.0), 3, shown(u, 1.5));
            }
        }
        if let Some(u) = self.laughs.iter().find_map(|r| r.laughs(f.t)) {
            let at = self.foe_at(p, f.t);
            for (i, from) in [(0.0, 0.0), (1.0, 0.32)] {
                let v = u - from;
                if (0.0..0.68).contains(&v) {
                    let s = vfx::at(f.cam, at[0], at[1], 1.75 + 0.5 * v).s;
                    say(
                        arr,
                        "HA",
                        (s.0 - 14.0 + 28.0 * i, s.1 - 4.0 * i),
                        2,
                        self.foe(p),
                        1.0 - part(0.5, 0.68, v),
                    );
                }
            }
        }
        if let Some(end) = &self.end {
            end.words(arr, f.cam, f.t);
        }
        for (t, at, what) in self.wreaths.iter().filter_map(wreath::Run::caught) {
            self.sign(
                p,
                f,
                arr,
                what,
                (t, 1.4),
                vfx::at(f.cam, at[0] + 1.6, at[1] + 1.6, 0.0).s,
            );
        }
        for d in &self.doors {
            let (at, h) = d.at();
            self.sign(
                p,
                f,
                arr,
                "NOT YET.",
                (d.t, 1.0),
                vfx::at(f.cam, at[0], at[1], h + 1.3).s,
            );
        }
        for &(t, at) in self.pardons.iter().filter(|x| (0.0..0.9).contains(&(f.t - x.0))) {
            let u = f.t - t;
            let s = vfx::at(f.cam, at[0], at[1], 1.6 + 0.25 * part(0.0, 0.2, u)).s;
            say(arr, "PARDON.", s, 2, LIT, 1.0 - part(0.65, 0.9, u));
        }
    }

    /// Marble: veins and stone over its glass, its instrument left as a carving in it.
    #[allow(clippy::too_many_arguments)]
    fn ball_after_sprite(
        &self,
        _p: &PictureCtx,
        kk: usize,
        _st: &BallState,
        t: f64,
        arr: &mut Img<f32>,
        s: (f64, f64),
        rp: f64,
    ) {
        let m = if kk == self.k { self.marble(t) } else { self.statue(t) };
        if m <= 0.0 {
            return;
        }
        marble_ball(arr, s, rp, m);
    }
}

/// How far a plaque that shows for `long` seconds is open `u` seconds after it came.
fn shown(u: f64, long: f64) -> f64 {
    part(-0.04, 0.09, u) * (1.0 - part(long - 0.1, long, u))
}

fn v3_up(way: V3) -> V3 {
    [way[0], way[1] + 1.1, way[2]]
}

/// Turns the ball at `s`, `rp` pixels round, to marble by `m`: what is in it stays as a relief.
fn marble_ball(arr: &mut Img<f32>, s: (f64, f64), rp: f64, m: f64) {
    let (x0, x1) = (
        (s.0 - rp).floor().max(0.0) as usize,
        (s.0 + rp).ceil().min(arr.w as f64) as usize,
    );
    let (y0, y1) = (
        (s.1 - rp).floor().max(0.0) as usize,
        (s.1 + rp).ceil().min(arr.h as f64) as usize,
    );
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = ((x as f64 + 0.5 - s.0) / rp, (y as f64 + 0.5 - s.1) / rp);
            let d2 = dx * dx + dy * dy;
            if d2 >= 1.0 {
                continue;
            }
            let nz = (1.0 - d2).sqrt();
            let px = arr.px_mut(x, y);
            let own = (f64::from(px[0]) * 0.3 + f64::from(px[1]) * 0.59 + f64::from(px[2]) * 0.11) / 255.0;
            let lit = (-0.38 * dx - 0.62 * dy + 0.62 * nz).max(0.0);
            let grain = veins([dx * 0.9, dy * 0.9, nz * 0.5], 5) * 1.3;
            let dither = config::bayer_full().px(x, y)[0] - 0.5;
            let v = 0.24 + 0.62 * lit + grain + 0.85 * (own - 0.7).min(0.1);
            let v = ((v * 9.0 + 0.9 * dither).round() / 9.0).clamp(0.08, 1.0);
            // the stone spreads up from the floor
            let here = part(-1.0, -0.6, dy + 2.0 * m - 1.6);
            let to = if v < 0.12 { DARK } else { ramp(v) };
            for ch in 0..3 {
                px[ch] = (f64::from(px[ch]) * (1.0 - here) + to[ch] * here) as f32;
            }
        }
    }
}
