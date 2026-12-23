//! OPHICLEIDE's second form in the picture: THE MOST FAMOUS SNAKE IN THE WORLD. A brass snake with keys for spots, and the
//! fighter's ball for a rattle on the end of its tail. What it does when is read once from the fight's events (`form2/show.rs`);
//! `form2/actor.rs` works out how it lies and what its face does at every moment, `form2/spine.rs` the shapes it lies in;
//! `form2/body.rs` and `form2/head.rs` draw it. Its specials have a file each: `form2/fruit.rs` (FORBIDDEN FRUIT), `form2/game.rs`
//! (SNAKE), `form2/gorgon.rs` (BAD HAIR DAY); `form2/ends.rs` is how it wins and loses. Here is where all of that is this frame,
//! and what is in front of what.

use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Payload, Phase};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{A, R_BALL as R, to_world};

mod actor;
mod board;
mod body;
mod canvas;
mod ends;
mod fruit;
mod game;
mod gorgon;
mod head;
mod medusa;
mod props;
mod show;
mod spine;

use actor::{Body, Play, Still, px, scale};
use body::{Key, Lump, Node, Paint, Tube};
use canvas::{Canvas, Pt, Rgb, whole};
use head::Head;
use show::{Show, What};
use spine::{P2, apart, go};

/// A ball with its health ring (pixels).
const RINGED: f64 = 32.0;
/// How much light the shadow of its body leaves, percent.
const SHADE: u32 = 62;
/// How much thinner it is at the ball, from the rim on, and how thick it is then (pixels).
const THIN: [f64; 4] = [5.6, 7.2, 8.4, 9.4];
const THICK: f64 = 10.0;

/// What it hands the painter.
enum Item {
    /// Everything that lies on the floor, and the snake behind both balls.
    Under,
    /// What of it is in front of that ball, and what the ball wears.
    Before(usize),
}

/// The second form's look.
#[derive(Clone, Debug)]
pub(super) struct Second {
    k: usize,
    still: Still,
    show: Show,
    play: Play,
}

/// From the still picture to the one the camera makes now.
#[derive(Clone, Copy, Debug)]
struct Moved {
    from: P2,
    to: P2,
    right: P2,
    down: P2,
}

impl Moved {
    fn new(still: &Still, cam: &Cam) -> Moved {
        let (o, a, b) = ([0.0, 0.0], [A, -A], [A, A]);
        let (s, r, d) = (still.floor(o), still.floor(a), still.floor(b));
        let (s2, r2, d2) = (px(cam, o, 0.0), px(cam, a, 0.0), px(cam, b, 0.0));
        let (w, h) = (r.0 - s.0, d.1 - s.1);
        Moved {
            from: s,
            to: s2,
            right: ((r2.0 - s2.0) / w, (r2.1 - s2.1) / w),
            down: ((d2.0 - s2.0) / h, (d2.1 - s2.1) / h),
        }
    }

    fn at(&self, x: f64, y: f64) -> P2 {
        let (a, b) = (x - self.from.0, y - self.from.1);
        (
            self.to.0 + a * self.right.0 + b * self.down.0,
            self.to.1 + a * self.right.1 + b * self.down.1,
        )
    }
}

/// One frame of it, kept from one hook to the next.
struct Now {
    /// Everything of the snake that is seen behind the balls, and its shadow.
    snake: Canvas,
    shadow: Canvas,
    /// The pixels of it that are in front of either ball.
    before: [Vec<(usize, Rgb)>; 2],
}

impl Second {
    /// The snake of side `k`.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Second {
        let still = Still::new();
        let show = Show::read(p, k);
        let play = Play::new(p, k, &still, &show);
        Second { k, still, show, play }
    }

    // ------------------------------------------------------------------------------------------------ the balls

    pub(super) fn state(&self, p: &PictureCtx, kk: usize, st: &mut BallState, t: f64, phase: Phase) {
        if kk != self.k {
            if phase == Phase::Fight {
                let told = self.show.told(t.min(p.t_ko));
                if told.foe != 0 {
                    st.lift = st.lift.max(told.foe_z);
                }
            }
            return;
        }
        match phase {
            Phase::Fight => {
                // the rattle
                if let (What::Whips(i), _) = self.show.what(t) {
                    let b = &self.show.bars[i];
                    let x = (t - b.t0) / self.show.beat;
                    if actor::rattles(b, x) && t < p.t_ko {
                        let to = if (t * 30.0) as i64 % 2 == 0 { 0.035 } else { -0.035 };
                        st.p = [st.p[0] + to, st.p[1] - to];
                    }
                }
            }
            Phase::Tail => {
                if kk == p.lose {
                    st.shattered = false;
                    st.vis = true;
                    st.scale = 1.0;
                    if t < p.show.grid.t_glide {
                        st.glow = 0.0;
                    }
                    st.p = ends::ball(p, &self.still, self.k, kk, t);
                }
                st.lift = st.lift.max(ends::hop(p, self.k, t));
            }
            Phase::Rev => {}
        }
    }

    pub(super) fn shadeless(&self, _kk: usize, _st: &BallState) -> bool {
        false
    }

    // ------------------------------------------------------------------------------------------------ the frame

    fn now<'a>(&self, p: &PictureCtx, f: &'a FrameCtx<'_>) -> Option<&'a Now> {
        f.memo[self.k]
            .get_or_init(|| Box::new(self.make(p, f)))
            .downcast_ref::<Option<Now>>()?
            .as_ref()
    }

    /// The snake at `t` as the camera sees it now, moved along with its ball if somebody has moved that.
    fn nodes(&self, p: &PictureCtx, f: &FrameCtx<'_>, body: &Body) -> Vec<Node> {
        let m = Moved::new(&self.still, f.cam);
        let st = &f.fs[self.k];
        let t = if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t };
        // (before the fight, and wherever another look has put it)
        let known = if f.t < p.show.grid.t_fight {
            ends::ball(p, &self.still, self.k, self.k, p.show.grid.t_fight)
        } else {
            ends::ball(p, &self.still, self.k, self.k, t)
        };
        let known = self.still.floor(known);
        let known = m.at(known.0, known.1);
        let real = px(f.cam, st.p, 0.0);
        let (dx, dy) = (real.0 - known.0, real.1 - known.1);
        let up = real.1 - px(f.cam, st.p, st.lift).1;
        let s = scale(f.cam, st.p);
        let mut arc = 0.0;
        let mut last: Option<P2> = None;
        body.p
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let (x, y) = m.at(q[0], q[1]);
                let seen = (x, y - q[2]);
                if let Some(l) = last {
                    arc += apart(l, seen);
                }
                last = Some(seen);
                let z = q[2].max(up + q[2].min(20.0) - 0.8 * arc);
                let z = if i == 0 { q[2] + up } else { z };
                Node::new(x + dx, y + dy, z, THIN.get(i).copied().unwrap_or(THICK) * s)
            })
            .collect()
    }

    fn head(&self, body: &Body) -> Head {
        let f = &body.face;
        Head {
            pose: body.pose,
            jaw: f.jaw,
            lid: f.lid,
            pupil: f.pupil,
            terror: f.terror,
            lips: f.lips,
            brow: f.brow,
            tongue: f.tongue,
            ..Head::default()
        }
    }

    /// Paints the body along `path`.
    fn paint(c: &mut Canvas, path: &[Node], body: &Body) -> Tube {
        let long = body::length(path);
        let keys: Vec<Key> = (0..body.keys)
            .map(|i| {
                if body.open >> i & 1 == 1 {
                    Key::Open
                } else if body.lit >> i & 1 == 1 {
                    Key::Lit
                } else {
                    Key::Shut
                }
            })
            .collect();
        let mut lumps = Vec::new();
        if let Some(u) = body.hump {
            lumps.push(Lump::hump(20.0 + (long - 34.0) * u));
        }
        if let Some(u) = body.cup {
            lumps.push(Lump::cup(34.0 + (long - 70.0) * (1.0 - u)));
        }
        let (_, band) = body::fit_keys(long, body.keys);
        body::snake(
            c,
            path,
            &keys,
            &Paint {
                lumps: &lumps,
                belly_up: body.belly,
                band,
                ..Paint::default()
            },
        )
    }

    fn make(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Now> {
        let st = &f.fs[self.k];
        let body = self.play.at(if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t });
        if !st.vis || st.shattered || st.scale < 0.6 || body.hidden {
            return None;
        }
        let path = self.nodes(p, f, body);
        let mut snake = Canvas::screen();
        let mut shadow = Canvas::screen();
        let m = Moved::new(&self.still, f.cam);
        body::shadow(&mut shadow, &path, 4.0, 6.0, SHADE, |x, y| self.on_floor(&m, x, y));
        let head = self.head(body);
        let at = |t: &Tube| t.slices.head().0;
        let mut front = Canvas::screen();
        let tube;
        if body.holds {
            // the far side of the jaws, the enemy, the near side
            let joint = body::slices(&path).head().0;
            head::head_back(&mut snake, joint, &head);
            tube = Second::paint(&mut snake, &path, body);
            head::head_front(&mut front, at(&tube), &head);
        } else {
            tube = Second::paint(&mut snake, &path, body);
            if body.flat {
                head::flat_head(&mut front, at(&tube), body::Skin::Brass);
            } else {
                head::head(&mut front, at(&tube), &head);
            }
        }
        let before = [0, 1].map(|kk| self.before(f, kk, body, &path, &tube, &snake, &front));
        snake.stamp(&front);
        Some(Now { snake, shadow, before })
    }

    /// Whether a pixel shows the floor of the ring, or what is round it as far as a shadow falls.
    fn on_floor(&self, m: &Moved, x: i32, y: i32) -> bool {
        let (mid, half) = (self.still.mid, self.still.half);
        let c = m.at(mid.0, mid.1);
        ((f64::from(x) - c.0) / half.0).abs() + ((f64::from(y) - c.1) / half.1).abs() < 1.06
    }

    /// The pixels of the snake that are nearer to us than ball `kk`: by the row of the floor they are over.
    #[allow(clippy::too_many_arguments)] // all of one frame
    fn before(
        &self,
        f: &FrameCtx<'_>,
        kk: usize,
        body: &Body,
        path: &[Node],
        tube: &Tube,
        snake: &Canvas,
        front: &Canvas,
    ) -> Vec<(usize, Rgb)> {
        let st = &f.fs[kk];
        if !st.vis || st.shattered {
            return Vec::new();
        }
        let (row, mid) = (px(f.cam, st.p, 0.0).1, px(f.cam, st.p, R + st.lift));
        // how far along the body each of its points is, and the row it is over
        let mut arcs = Vec::with_capacity(path.len());
        let mut arc = 0.0;
        for (i, n) in path.iter().enumerate() {
            if i > 0 {
                let l = path[i - 1];
                arc += apart((l.x, l.y - l.z), (n.x, n.y - n.z));
            }
            arcs.push((arc, n.y));
        }
        let whole_arc = tube.length().max(1.0) / arc.max(1.0);
        let row_at = |a: f64| {
            let a = a / whole_arc;
            let i = arcs.partition_point(|q| q.0 < a).clamp(1, arcs.len() - 1);
            let ((a0, y0), (a1, y1)) = (arcs[i - 1], arcs[i]);
            y0 + (y1 - y0) * ((a - a0) / (a1 - a0).max(1e-6)).clamp(0.0, 1.0)
        };
        let joint = path.last().map_or(0.0, |n| n.y);
        let head_first = kk != self.k && body.holds || joint > row + 0.5;
        let r = (RINGED * scale(f.cam, st.p) * st.scale) as i32 + 1;
        let (cx, cy) = (whole(mid.0), whole(mid.1));
        let mut out = Vec::new();
        for (dx, dy) in (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))) {
            let (x, y) = (cx + dx, cy + dy);
            if dx * dx + dy * dy > r * r || x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                continue;
            }
            let i = y as usize * W + x as usize;
            if let Some(c) = front.get(x, y) {
                if head_first {
                    out.push((i, c));
                    continue;
                }
            }
            if let Some(c) = snake.get(x, y)
                && tube.arc(x, y).is_some_and(|a| row_at(a) > row + 0.5)
            {
                out.push((i, c));
            }
        }
        out
    }

    pub(super) fn items(&self, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = vec![(f64::MAX, Box::new(Item::Under))];
        for (kk, st) in f.fs.iter().enumerate() {
            let w = to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift));
            let deep = f.cam.depth(&[w])[0] - st.air_bias;
            out.push((deep - 1e-4, Box::new(Item::Before(kk))));
        }
        out
    }

    pub(super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let pic = &mut fr.pil.data;
        match item {
            Item::Under => {
                let mut c = Canvas::screen();
                self.on_the_floor(p, f, &mut c);
                c.lay(pic, W);
                if let Some(n) = self.now(p, f) {
                    n.shadow.lay(pic, W);
                    n.snake.lay(pic, W);
                }
            }
            Item::Before(kk) => {
                if let Some(n) = self.now(p, f) {
                    for &(i, c) in &n.before[*kk] {
                        pic[3 * i..3 * i + 3].copy_from_slice(&c);
                    }
                }
            }
        }
    }

    /// What lies on the floor under the snake: its empty skins, the cup.
    fn on_the_floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, c: &mut Canvas) {
        let m = Moved::new(&self.still, f.cam);
        for q in &self.show.skins {
            let v = (f.t.min(p.t_ko) - q.t) / self.show.beat;
            let left = 1.0 - go(v, 2.5, 3.5);
            if v < 0.0 || left <= 0.0 {
                continue;
            }
            let was = self.play.at(q.t - 0.02);
            let path: Vec<Node> = was
                .p
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let (x, y) = m.at(n[0], n[1]);
                    // (nothing holds it up any more)
                    let z = n[2] * (1.0 - go(v, 0.0, 0.35));
                    Node::new(x, y, z, THIN.get(i).copied().unwrap_or(THICK))
                })
                .collect();
            let mut skin = head::empty_skin(&path, was.keys, was.pose);
            skin.fade((left * 100.0) as u32, 100);
            c.stamp(&skin);
        }
        if self.k == p.win && f.t >= p.t_ko {
            let mid = self.still.ball([0.0, 0.0], 0.0).mid();
            let at = m.at(mid.0, mid.1);
            ends::cup(c, p, at, f.t);
        }
    }

    /// Over the ropes.
    pub(super) fn over(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, _arr: &mut Img<f32>) {}

    /// The pixels where it stands before a health ring.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        self.now(p, f).map_or_else(Vec::new, |n| {
            n.before.iter().flatten().map(|q| q.0).collect()
        })
    }

    // ------------------------------------------------------------------------------------------------ camera and ropes

    pub(super) fn shake(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        Some(match e.kind.as_str() {
            "op_bite" if e.i(5) != 0 => 0.6,
            "op_crack" => 1.7,
            "op_miss" if e.i(5) != 0 => 1.0,
            "op_back" if e.i(5) != 0 => 0.7,
            "opa_bolt" => 2.8,
            "opb_bite" => 1.4,
            "opb_pop" => 2.6,
            "opc_ours" => 2.8,
            _ => return None,
        })
    }

    pub(super) fn rope(&self, e: &Event) -> Option<f64> {
        if e.who() != Some(self.k) {
            return None;
        }
        match e.kind.as_str() {
            "op_miss" if e.i(5) != 0 => Some(1.0),
            "op_spin" => Some(0.6),
            _ => None,
        }
    }
}

/// What a joint of the picture is called when it is only a pixel.
#[allow(dead_code)]
type Pixel = Pt;
