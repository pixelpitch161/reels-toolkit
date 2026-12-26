//! OPHICLEIDE's second form in the picture: THE MOST FAMOUS SNAKE IN THE WORLD. A brass snake with keys for spots, and the
//! fighter's ball for a rattle on the end of its tail. What it does when is read once from the fight's events (`form2/show.rs`);
//! `form2/actor.rs` works out how it lies and what its face does at every moment, `form2/spine.rs` the shapes it lies in;
//! `form2/body.rs` and `form2/head.rs` draw it. Its specials have a file each: `form2/fruit.rs` (FORBIDDEN FRUIT), `form2/game.rs`
//! (SNAKE), `form2/gorgon.rs` (BAD HAIR DAY); `form2/ends.rs` is how it wins and loses. Here is where all of that is this frame,
//! and what is in front of what.

use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{FrameCtx, Payload, Phase, Spark};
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
pub(super) mod poster;
mod props;
mod show;
mod spine;
mod stage;

use actor::{Body, Play, Still, px, scale};
use body::{Key, Lump, Node, Paint, Tube};
use canvas::{Canvas, Rgb, whole};
use head::Head;
use show::{Show, What};
use spine::{P2, apart, go};
use stage::{Set, Shot};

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
    /// What is over everything in the ring.
    Front,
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

    /// How far from the middle of the ring a pixel of the floor is: 1 at the ropes.
    fn out(&self, still: &Still, x: i32, y: i32) -> f64 {
        let c = self.at(still.mid.0, still.mid.1);
        ((f64::from(x) - c.0) / still.half.0).abs() + ((f64::from(y) - c.1) / still.half.1).abs()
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
    /// What lies on the floor, and the shadow of the snake.
    floor: Canvas,
    /// The snake and what stands in the ring, as far as they are seen behind the balls.
    back: Canvas,
    /// The pixels of all that that are in front of either ball.
    before: [Vec<(usize, Rgb)>; 2],
    /// What is over everything.
    front: Canvas,
    /// How much of the enemy is stone, and how many cracks that has.
    stone: Option<(f64, usize)>,
    /// What is behind the ring.
    behind: Option<Canvas>,
}

/// The snake painted, and the row of the floor each of its pixels is over.
struct Painted {
    /// The body; and what of the head is before what it has in its jaws.
    snake: Canvas,
    head: Canvas,
    tube: Tube,
    /// How far along the body each of its points is (pixels), and its row.
    rows: Vec<(f64, f64)>,
    joint: f64,
    holds: bool,
}

/// The row of the floor the body is over, `a` px from the ball.
fn row_at(rows: &[(f64, f64)], a: f64) -> f64 {
    let i = rows.partition_point(|q| q.0 < a).clamp(1, rows.len() - 1);
    let ((a0, y0), (a1, y1)) = (rows[i - 1], rows[i]);
    y0 + (y1 - y0) * ((a - a0) / (a1 - a0).max(1e-6)).clamp(0.0, 1.0)
}

impl Painted {
    /// What there is of the snake at a pixel, and the row it is over.
    fn at(&self, x: i32, y: i32) -> Option<(Rgb, f64)> {
        if let Some(c) = self.head.get(x, y) {
            return Some((c, self.joint));
        }
        let c = self.snake.get(x, y)?;
        // (the lining of the mouth and the collar are nobody's)
        let row = self.tube.arc(x, y).map_or(0.0, |a| row_at(&self.rows, a));
        Some((c, row))
    }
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
        if let Some((to, seen)) = self.placed(p, t) {
            put(st, &self.still, to);
            st.vis = st.vis && seen;
        }
    }

    /// Where the picture has its ball when that is not where the fight has it, in the still picture; whether it is to be seen.
    fn placed(&self, p: &PictureCtx, t: f64) -> Option<(P2, bool)> {
        let at = if t < p.t_hs { t.min(p.t_ko) } else { t };
        let real = self.still.ball(ends::ball(p, &self.still, self.k, self.k, at), 0.0);
        gorgon::place(&self.still, &self.show, Second::clock(p, t), real.mid())
    }

    pub(super) fn shadeless(&self, kk: usize, st: &BallState) -> bool {
        // (over the ropes and on her brow there is no floor under it)
        kk == self.k && st.lift > 1.6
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
        let (mut dx, mut dy) = (real.0 - known.0, real.1 - known.1);
        let mut up = real.1 - px(f.cam, st.p, st.lift).1;
        if self.placed(p, f.t).is_some() {
            (dx, dy, up) = (0.0, 0.0, 0.0);
        }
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
                let z = if up > 0.0 {
                    q[2].max(up + q[2].min(20.0) - 0.8 * arc)
                } else {
                    q[2]
                };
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
    fn paint(c: &mut Canvas, path: &[Node], body: &Body, behind: &[(f64, f64)]) -> Tube {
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
                behind,
                ..Paint::default()
            },
        )
    }

    /// The fight's clock: it stands still from the K.O. on, until that has been seen.
    fn clock(p: &PictureCtx, t: f64) -> f64 {
        if t < p.t_hs {
            t.min(p.t_ko)
        } else {
            p.t_ko + (t - p.t_hs)
        }
    }

    fn make(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Option<Now> {
        if f.t < p.show.grid.t_fight - 2.0 {
            // (nobody is in the ring yet)
            return self.bare(p, f, None);
        }
        let set = self.dress(p, f);
        self.bare(p, f, Some(set))
    }

    /// What the specials put into the ring.
    fn dress(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Set {
        let mut set = Set::new();
        let m = Moved::new(&self.still, f.cam);
        let (me, foe) = (&f.fs[self.k], &f.fs[1 - self.k]);
        let mid = |st: &BallState| px(f.cam, st.p, R + st.lift);
        let body = self.play.at(if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t });
        let joint = body.p[body.p.len() - 1];
        let joint = m.at(joint[0], joint[1] - joint[2]);
        let shot = Shot {
            p,
            k: self.k,
            still: &self.still,
            show: &self.show,
            m: &m,
            body,
            t: Second::clock(p, f.t),
            me: mid(me),
            foe: mid(foe),
            foe_floor: px(f.cam, foe.p, 0.0),
            foe_size: scale(f.cam, foe.p) * foe.scale,
            joint,
        };
        for q in &self.show.apples {
            fruit::dress(&shot, q, &mut set);
        }
        for q in &self.show.games {
            game::dress(&shot, q, &mut set);
        }
        gorgon::night(&shot, &mut set.floor);
        for q in &self.show.hairs {
            let hers = gorgon::behind_ring(&shot, q);
            gorgon::dress(&shot, q, hers.as_ref(), &mut set);
            set.stone = gorgon::stone(&shot, q).or(set.stone);
            set.behind = hers.or(set.behind);
            let then = self
                .play
                .at((if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t }) - 0.5 * self.show.beat);
            gorgon::left_over(&shot, p, q, &self.head(then), then.belly, &mut set.floor, f.t);
        }
        if f.t >= p.show.grid.t_glide {
            // (the video winds back to its start, and there the enemy wears nothing)
            set.worn = Canvas::screen();
        }
        self.on_the_floor(p, f, &mut set.floor);
        set
    }

    /// The snake, and everything the specials have put into the ring (`set`), in front of one another.
    fn bare(&self, p: &PictureCtx, f: &FrameCtx<'_>, set: Option<Set>) -> Option<Now> {
        let mut set = set.unwrap_or_else(Set::new);
        let snake = self.painted(p, f, &set);
        if let Some(q) = &snake {
            set.floor.stamp(&q.1);
        }
        let snake = snake.map(|q| q.0);
        let (row, tall) = set.tall.map_or((f64::NEG_INFINITY, None), |(row, c)| (row, Some(c)));
        // the nearest thing at a pixel that is before the row `least`
        let top = |x: i32, y: i32, least: f64| -> Option<Rgb> {
            let a = snake.as_ref().and_then(|q| q.at(x, y)).filter(|q| q.1 > least);
            let b = tall.as_ref().filter(|_| row > least).and_then(|c| c.get(x, y));
            match (a, b) {
                (Some((c, r)), Some(b)) => Some(if r > row { c } else { b }),
                (Some((c, _)), None) => Some(c),
                (None, b) => b,
            }
        };
        let before = [0, 1].map(|kk| {
            let st = &f.fs[kk];
            if !st.vis || st.shattered {
                return Vec::new();
            }
            let (floor, mid) = (px(f.cam, st.p, 0.0).1, px(f.cam, st.p, R + st.lift));
            let jaws = snake.as_ref().filter(|q| q.holds && kk != self.k);
            let r = if kk == self.k { RINGED } else { 72.0 };
            let r = (r * scale(f.cam, st.p) * st.scale) as i32 + 1;
            let ring = (RINGED * scale(f.cam, st.p) * st.scale) as i32 + 1;
            let (cx, cy) = (whole(mid.0), whole(mid.1));
            let mut out = Vec::new();
            for (dx, dy) in (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))) {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                    continue;
                }
                let near = dx * dx + dy * dy <= ring * ring;
                let worn = if kk == self.k { None } else { set.worn.get(x, y) };
                let c = jaws
                    .and_then(|q| q.head.get(x, y))
                    .or_else(|| {
                        if near || worn.is_some() {
                            top(x, y, floor + 0.5)
                        } else {
                            None
                        }
                    })
                    .or(worn);
                if let Some(c) = c {
                    out.push((y as usize * W + x as usize, c));
                }
            }
            out
        });
        let mut back = match &snake {
            Some(q) => {
                let mut c = q.snake.clone();
                c.stamp(&q.head);
                c
            }
            None => Canvas::screen(),
        };
        if let Some(t) = &tall {
            t.each(|x, y, c, amount| {
                if amount == 255 && snake.as_ref().and_then(|q| q.at(x, y)).is_none_or(|q| q.1 <= row) {
                    back.px(x, y, c);
                }
            });
        }
        Some(Now {
            floor: set.floor,
            back,
            before,
            front: set.front,
            stone: set.stone,
            behind: set.behind,
        })
    }

    /// The snake alone, and its shadow.
    fn painted(&self, p: &PictureCtx, f: &FrameCtx<'_>, set: &Set) -> Option<(Painted, Canvas)> {
        let st = &f.fs[self.k];
        let body = self.play.at(if f.t < p.t_hs { f.t.min(p.t_ko) } else { f.t });
        // (a ball folded up by the Accordion is hardly there, and the snake is folded with it; but not round the tree)
        let folded = st.scale < 0.6 && set.tall.is_none();
        if !st.vis && !body.aloft || st.shattered || folded || body.hidden {
            return None;
        }
        let path = self.nodes(p, f, body);
        let mut snake = Canvas::screen();
        let mut head = Canvas::screen();
        let mut shadow = Canvas::screen();
        let m = Moved::new(&self.still, f.cam);
        if !body.aloft {
            body::shadow(&mut shadow, &path, 4.0, 6.0, SHADE, |x, y| {
                m.out(&self.still, x, y) < 1.06
            });
        }
        // how far along the body each of its points is, and the row it is over
        let mut rows = Vec::with_capacity(path.len());
        let mut arc = 0.0;
        for (i, n) in path.iter().enumerate() {
            if i > 0 {
                let l = path[i - 1];
                arc += apart((l.x, l.y - l.z), (n.x, n.y - n.z));
            }
            rows.push((arc, n.y));
        }
        let more = body::length(&path).max(1.0) / arc.max(1.0);
        rows.iter_mut().for_each(|q| q.0 *= more);
        // what goes behind something that stands there goes behind the rest of it too
        let mut behind: Vec<(f64, f64)> = Vec::new();
        if let Some((row, _)) = &set.tall {
            for w in rows.windows(2).filter(|w| 0.5 * (w[0].1 + w[1].1) < *row) {
                behind.push((w[0].0, w[1].0));
            }
        }
        let face = self.head(body);
        let at = |t: &Tube| t.slices.head().0;
        let tube;
        if body.holds {
            // the far side of the jaws, the enemy, the near side
            let joint = body::slices(&path).head().0;
            head::head_back(&mut snake, joint, &face);
            tube = Second::paint(&mut snake, &path, body, &behind);
            head::head_front(&mut head, at(&tube), &face);
        } else {
            tube = Second::paint(&mut snake, &path, body, &behind);
            if body.flat {
                head::flat_head(&mut head, at(&tube), body::Skin::Brass);
            } else {
                head::head(&mut head, at(&tube), &face);
            }
        }
        if gorgon::behind(&self.show, Second::clock(p, f.t)) {
            // the ropes and the ring hide it
            let (o, k) = (m.at(0.0, 0.0), (m.right.0, m.down.1));
            for c in [&mut snake, &mut head] {
                c.clear_where(|x, y, _| gorgon::under((f64::from(x) - o.0) / k.0, (f64::from(y) - o.1) / k.1));
            }
        }
        let joint = path.last().map_or(0.0, |n| n.y);
        let holds = body.holds;
        Some((
            Painted {
                snake,
                head,
                tube,
                rows,
                joint,
                holds,
            },
            shadow,
        ))
    }

    pub(super) fn items(&self, f: &FrameCtx<'_>) -> Vec<(f64, Payload)> {
        let mut out: Vec<(f64, Payload)> = vec![(f64::MAX, Box::new(Item::Under))];
        for (kk, st) in f.fs.iter().enumerate() {
            let w = to_world(st.p[0], st.p[1], st.paint_h.unwrap_or(R + st.lift));
            let deep = f.cam.depth(&[w])[0] - st.air_bias;
            out.push((deep - 1e-4, Box::new(Item::Before(kk))));
        }
        out.push((f64::MIN, Box::new(Item::Front)));
        out
    }

    pub(super) fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, payload: &Payload) {
        let Some(item) = payload.downcast_ref::<Item>() else {
            return;
        };
        let pic = &mut fr.pil.data;
        let Some(n) = self.now(p, f) else {
            return;
        };
        match item {
            Item::Under => {
                n.floor.lay(pic, W);
                n.back.lay(pic, W);
            }
            Item::Before(kk) => {
                if let Some(q) = n.stone.filter(|_| *kk != self.k) {
                    petrified(pic, f, *kk, q);
                }
                let dark = if *kk == self.k && *kk == p.lose {
                    ends::dark(p, f.t)
                } else {
                    0.0
                };
                if dark > 0.0 {
                    // its light goes out
                    let less = 1.0 - 0.62 * dark;
                    ball_pixels(f, *kk, 22.4, |x, y, _| {
                        let i = 3 * (y * W + x);
                        pic[i..i + 3].iter_mut().for_each(|v| *v = (f64::from(*v) * less) as u8);
                    });
                }
                for &(i, c) in &n.before[*kk] {
                    pic[3 * i..3 * i + 3].copy_from_slice(&c);
                }
            }
            Item::Front => n.front.lay(pic, W),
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

    // ------------------------------------------------------------------------------------------------ behind the ring

    pub(super) fn away(&self, p: &PictureCtx, t: f64) -> Option<f64> {
        gorgon::dark(&self.show, Second::clock(p, t)).filter(|_| t >= p.show.grid.t_fight && t < p.show.grid.t_rev)
    }

    pub(super) fn behind_ring(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let dark = self.away(p, f.t).unwrap_or(0.0);
        let less = (1.0 - 0.5 * dark) as f32;
        arr.data.iter_mut().for_each(|v| *v *= less);
        if let Some(c) = self.now(p, f).and_then(|n| n.behind.as_ref()) {
            c.lay_on(&mut arr.data, W, 1.0);
        }
    }

    /// The pixels where it stands before a health ring.
    pub(super) fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<usize> {
        self.now(p, f).map_or_else(Vec::new, |n| {
            let mut out: Vec<usize> = n.before.iter().flatten().map(|q| q.0).collect();
            if n.stone.is_some() {
                ball_pixels(f, 1 - self.k, STONED, |x, y, _| out.push(y * W + x));
            }
            n.front.each(|x, y, _, amount| {
                if amount > 127 && x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                    out.push(y as usize * W + x as usize);
                }
            });
            out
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

    /// What flies off where it hits, by the hit's own name.
    pub(super) fn spark(how: &str) -> Spark {
        const FANG: V3 = [255.0, 250.0, 226.0];
        const GOLD: V3 = [255.0, 224.0, 120.0];
        const GREEN: V3 = [150.0, 240.0, 110.0];
        const STONE: V3 = [206.0, 210.0, 214.0];
        match how {
            "bite" | "back" => (FANG, 7, 1.8, 0.16),
            "crack" | "rip" | "double" => (GOLD, 14, 3.2, 0.26),
            "spin" => (GOLD, 5, 2.0, 0.16),
            "bolt" => ([255.0, 255.0, 200.0], 22, 3.8, 0.34),
            "gulp" | "pop" => (GREEN, 14, 2.6, 0.28),
            "stone" | "hair" => (STONE, 6, 1.6, 0.2),
            "gorgon" => (STONE, 24, 3.4, 0.4),
            _ => (GOLD, 5, 1.6, 0.16),
        }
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

/// Puts a ball's middle on the place `to` of the still picture: moves it to the side and lifts it.
fn put(st: &mut BallState, still: &Still, to: P2) {
    let aside = |q: [f64; 2], x: f64| {
        [
            q[0] + x * std::f64::consts::FRAC_1_SQRT_2,
            q[1] - x * std::f64::consts::FRAC_1_SQRT_2,
        ]
    };
    for _ in 0..6 {
        let at = |x: f64, h: f64| still.at(aside(st.p, x), R + st.lift + h);
        let (from, side, up) = (at(0.0, 0.0), at(0.1, 0.0), at(0.0, 0.1));
        let h = 0.1 * (to.1 - from.1) / (up.1 - from.1);
        let x = 0.1 * (to.0 - from.0 - (up.0 - from.0) * h / 0.1) / (side.0 - from.0);
        st.p = aside(st.p, x);
        st.lift += h;
    }
}

/// How big a ball of stone is, its ring and all (pixels).
const STONED: f64 = 30.5;

/// Every pixel within `r` px of the middle of ball `kk`: its place, and how far from there it is (1 at `r`).
fn ball_pixels(f: &FrameCtx<'_>, kk: usize, r: f64, mut each: impl FnMut(usize, usize, (f64, f64))) {
    let st = &f.fs[kk];
    if !st.vis || st.shattered {
        return;
    }
    let mid = px(f.cam, st.p, R + st.lift);
    let r = r * scale(f.cam, st.p) * st.scale;
    for y in (mid.1 - r).floor() as i32..=(mid.1 + r).ceil() as i32 {
        for x in (mid.0 - r).floor() as i32..=(mid.0 + r).ceil() as i32 {
            let (a, b) = ((f64::from(x) - mid.0) / r, (f64::from(y) - mid.1) / r);
            if a * a + b * b <= 1.0 && x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
                each(x as usize, y as usize, (a, b));
            }
        }
    }
}

/// The enemy turns to stone from the floor up: `level` of it is, with `n` pairs of cracks.
fn petrified(pic: &mut [u8], f: &FrameCtx<'_>, kk: usize, (level, n): (f64, usize)) {
    use canvas::STONE;
    /// The cracks, from the rim inwards (parts of the radius).
    const CRACKS: [&[(f64, f64)]; 6] = [
        &[(0.62, -0.78), (0.42, -0.5), (0.5, -0.28), (0.2, -0.08)],
        &[(-0.98, -0.1), (-0.66, -0.04), (-0.5, 0.16), (-0.22, 0.12)],
        &[(0.96, 0.24), (0.62, 0.2), (0.48, 0.42), (0.16, 0.36)],
        &[(-0.5, -0.86), (-0.4, -0.56), (-0.14, -0.46), (-0.18, -0.2)],
        &[(-0.6, 0.8), (-0.4, 0.52), (-0.1, 0.56), (0.0, 0.3)],
        &[(0.2, -0.08), (-0.18, -0.2), (-0.22, 0.12), (0.0, 0.3), (0.16, 0.36)],
    ];
    ball_pixels(f, kk, STONED, |x, y, (a, b)| {
        let front = 1.0 - 2.0 * level + 0.09 * f64::from(((x * 7) % 5) as i32 - 2) / 2.0;
        if level < 1.0 && b < front {
            return;
        }
        let i = 3 * (y * W + x);
        let d = (a * a + b * b).sqrt();
        let light = -0.55 * a - 0.75 * b;
        let c = if d > 0.955 {
            STONE[0]
        } else if d > 0.76 {
            // its ring
            STONE[(3.6 + 2.6 * light).clamp(1.0, 6.0) as usize]
        } else if d > 0.72 {
            STONE[1]
        } else {
            let lum = (u32::from(pic[i]) * 3 + u32::from(pic[i + 1]) * 6 + u32::from(pic[i + 2])) / 10;
            let v = f64::from(lum) / 255.0 * 6.2 + 0.9 * light + 0.6;
            STONE[v.clamp(1.0, 7.0) as usize]
        };
        let c = if level < 1.0 && b < front + 0.09 { STONE[7] } else { c };
        pic[i..i + 3].copy_from_slice(&c);
    });
    let st = &f.fs[kk];
    let mid = px(f.cam, st.p, R + st.lift);
    let r = STONED * scale(f.cam, st.p) * st.scale;
    let mut c = Canvas::screen();
    for q in &CRACKS[..(n + usize::from(n > 4)).min(CRACKS.len())] {
        let p: Vec<_> = q
            .iter()
            .map(|&(a, b)| (whole(mid.0 + a * r), whole(mid.1 + b * r)))
            .collect();
        let lit: Vec<_> = p.iter().map(|&(x, y)| (x + 1, y + 1)).collect();
        c.path(&lit, STONE[6], 1);
        c.path(&p, STONE[0], 1);
    }
    c.lay(pic, W);
}
