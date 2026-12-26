//! GLOCKENSPIEL's victory: at the end of the figures of Munich's town-hall clock a small golden rooster comes out over
//! them, flaps and crows three times. Here a little clock house rises out of a slot in the floor behind the ball that won,
//! its hands jump to twelve, its two doors swing open, and a clockwork rooster of brass plates rides out on its arm. It
//! crows on the beat three times ([`crows`]), and its ball bows each time; then it rides back in, the doors fall shut and
//! the house sinks.
//!
//! It is drawn from the K.O.'s time alone. All its times are the video's own ([`FrameCtx::t`]), not the effects' clock.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::lighting::Lights;
use bf_picture::look::{FrameCtx, Pic};
use bf_picture::post;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::steel::{
    BRASS, BRASS_LIGHT, INK, P2, Pen, STRIPE_BLUE, STRIPE_WHITE, W2, WHITE, cast, lit, mix, on_screen, ramp, scale,
    spring, ss, times, ud, world,
};

// ------------------------------------------------------------------ when

/// Seconds from the K.O. to its first crow at the least: by then the ball has walked to the middle.
const WALK: f64 = 2.7;
/// Seconds before the first crow: the slot opens in the floor, the house rises, the doors open, the rooster comes out.
const SPLIT: f64 = 1.2;
const RISE: f64 = 1.05;
const OPEN: f64 = 0.64;
const COME: f64 = 0.42;
/// Seconds after the last crow: the rooster goes in, the doors shut, the house sinks, it is gone.
const LEAVE: f64 = 0.52;
const SHUT: f64 = 0.76;
const SINK: f64 = 1.08;
const GONE: f64 = 1.54;
/// A crow shows on the picture nearest to its time.
const HALF_FRAME: f64 = 1.0 / 60.0;
/// How long one beat of its wing takes.
const FLAP: f64 = 0.2;

/// The three times it crows, in the video's seconds, when GLOCKENSPIEL has won with a K.O. at `t_ko`: its picture opens
/// its beak and its ball bows exactly then, and its sound plays them. `beat` is the length of a beat (`grid.beat`; beats
/// are counted from the video's start), `t_glide` the time the fighters leave for their corners (`grid.t_glide`), by
/// which the rooster is back in.
///
/// The first crow is on beat 1 or 3 of a bar and the others two beats apart. After a late K.O. they are one beat apart,
/// then they may start on any beat; `None` when there is no time left for them (it does not come out then).
pub fn crows(t_ko: f64, beat: f64, t_glide: f64) -> Option<[f64; 3]> {
    [(2.0, 2.0), (2.0, 1.0), (1.0, 1.0)].iter().find_map(|&(grid, gap)| {
        let first = ((t_ko + WALK) / (grid * beat) - 1e-6).ceil() * grid * beat;
        let all = [0.0, 1.0, 2.0].map(|i| first + i * gap * beat);
        (all[2] + GONE <= t_glide).then_some(all)
    })
}

// ------------------------------------------------------------------ what

/// The house: how far behind the ring's middle it stands, and its sizes on the screen in pixels.
const BACK: f64 = 1.06;
const HOUSE: f64 = 68.0;
const DOOR_HALF: f64 = 15.0;
const SILL: f64 = 9.0;
const HEAD: f64 = 40.0;
/// The slot it comes out of, half its width and its depth in ring units.
const SLOT: (f64, f64) = (0.88, 0.22);

const STONE: V3 = [214.0, 220.0, 234.0];
const STONE_DARK: V3 = [138.0, 148.0, 178.0];
const TILE: V3 = [0.0, 112.0, 168.0];
const TILE_DARK: V3 = [0.0, 70.0, 118.0];
const TILE_LIGHT: V3 = [44.0, 166.0, 212.0];
const INSIDE: V3 = [30.0, 20.0, 48.0];
/// The rooster's gold, light to dark, and the red enamel of its comb.
const GOLD: V3 = [248.0, 196.0, 64.0];
const GOLD_LIGHT: V3 = [255.0, 236.0, 150.0];
const GOLD_DARK: V3 = [196.0, 124.0, 32.0];
const GOLD_DEEP: V3 = [134.0, 74.0, 26.0];
const TAIL: V3 = [160.0, 92.0, 28.0];
const BEAK: V3 = [240.0, 146.0, 44.0];
const BEAK_DARK: V3 = [178.0, 84.0, 28.0];
const RED: V3 = [222.0, 36.0, 48.0];
const RED_DARK: V3 = [146.0, 18.0, 44.0];

/// The rooster and its house, when the fighter wins.
#[derive(Clone, Debug, Default)]
pub(super) struct Rooster {
    /// When it crows; nothing when it does not come.
    crows: Option<[f64; 3]>,
    beat: f64,
}

/// How the rooster stands at one moment.
#[derive(Clone, Copy, Debug, Default)]
struct Pose {
    /// 0 in the house to 1 out on its arm (a little past it on the way).
    out: f64,
    /// 0 at rest to 1 crowing at the top of its voice; below 0 it crouches for it.
    crow: f64,
    /// How far its wing is lifted, 0 folded to 1 up.
    wing: f64,
    /// The clockwork's tremble in its voice, in pixels.
    shake: f64,
}

impl Rooster {
    /// Works out when it crows, for the fighter `k`.
    pub fn read(p: &PictureCtx, k: usize) -> Rooster {
        let g = &p.show.grid;
        Rooster {
            crows: if p.win == k {
                crows(p.t_ko, g.beat, g.t_glide)
            } else {
                None
            },
            beat: g.beat,
        }
    }

    /// From when to when there is anything of it to see.
    pub fn stay(&self) -> Option<(f64, f64)> {
        self.crows.map(|c| (c[0] - SPLIT, c[2] + GONE))
    }

    /// Whether it is there at `t`.
    pub fn on(&self, t: f64) -> bool {
        self.stay().is_some_and(|(a, b)| (a..b).contains(&t))
    }

    /// Where the house stands on the floor.
    fn spot() -> W2 {
        ud(0.0, -BACK)
    }

    /// How hard it crows at `t`: 1 on each crow and while it holds, below 0 as it crouches for it.
    fn crow(&self, t: f64) -> f64 {
        let Some(c) = self.crows else { return 0.0 };
        let gap = c[1] - c[0];
        let hold = (0.46 * gap).min(0.34);
        c.iter()
            .map(|&at| {
                let u = t - at;
                if u < -0.2 || u > hold + 0.3 {
                    0.0
                } else if u < -HALF_FRAME {
                    -ss(-0.2, -0.04, u)
                } else if u < hold {
                    1.0 + 0.16 * (1.0 - ramp(0.0, 0.12, u)) * f64::from(u > -0.01)
                } else {
                    (1.0 - ss(0.0, 0.1, u - hold)) - 0.18 * dmath::sin(PI * ramp(0.1, 0.3, u - hold))
                }
            })
            .fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a })
    }

    /// The ball bows as it crows: how low, 0 to 1 (a little below 0 it draws itself up for it).
    fn bow(&self, t: f64) -> f64 {
        self.crow(t).clamp(-0.4, 1.1)
    }

    /// The winner's own ball while it is out.
    pub fn state(&self, st: &mut BallState, t: f64) {
        if self.on(t) {
            let b = self.bow(t);
            st.sx = Some(1.0 + 0.12 * b);
            st.sy = Some(1.0 - 0.17 * b);
        }
    }

    /// How far the instrument in the ball tips forward as it bows, in whole steps of degrees.
    pub fn nod(&self, t: f64) -> f64 {
        if self.on(t) {
            (4.0 * self.bow(t)).round() * 4.0
        } else {
            0.0
        }
    }

    /// Its gold throws a little light on the ball and the floor when it crows.
    pub fn light(&self, l: &mut Lights, t: f64) {
        let k = self.crow(t);
        if k > 0.05 {
            l.point(world(ud(0.1, -0.3), 1.6), GOLD.map(|c| c / 255.0 * 0.45 * k), 1.2);
        }
    }

    /// How far the house is out of the floor, 0 to 1.
    fn risen(&self, t: f64) -> f64 {
        let Some(c) = self.crows else { return 0.0 };
        if t < c[0] {
            spring((t - c[0] + RISE) / 0.34, 0.07)
        } else {
            1.0 - ss(SINK, GONE - 0.14, t - c[2])
        }
    }

    /// How wide the slot in the floor is open: right open while the house moves, shut round its foot while it stands.
    fn slot(&self, t: f64) -> f64 {
        let Some(c) = self.crows else { return 0.0 };
        let (a, b) = (t - c[0], t - c[2]);
        let wide = ss(-SPLIT, 0.02 - RISE, a) * (1.0 - ss(GONE - 0.14, GONE - 0.02, b));
        let stands = ss(0.3 - RISE, 0.42 - RISE, a) * (1.0 - ss(SINK - 0.14, SINK - 0.02, b));
        wide - 0.75 * stands
    }

    /// How far its doors stand open, 0 to 1: they swing past it, and shut with a bounce.
    fn open(&self, t: f64) -> f64 {
        let Some(c) = self.crows else { return 0.0 };
        if t < c[0] {
            spring((t - c[0] + OPEN) / 0.22, 0.1)
        } else {
            let u = (t - c[2] - SHUT) / 0.2;
            (1.0 - u.clamp(0.0, 1.0) * u.clamp(0.0, 1.0)) + 0.12 * dmath::sin(PI * ramp(1.0, 1.7, u))
        }
    }

    /// The rooster at `t`.
    fn pose(&self, t: f64) -> Pose {
        let Some(c) = self.crows else {
            return Pose::default();
        };
        let out = if t < c[0] {
            spring((t - c[0] + COME) / 0.24, 0.16)
        } else {
            1.0 - ss(0.0, 0.3, t - c[2] - LEAVE)
        };
        let crow = self.crow(t);
        // it beats its wing as it crows: right up on the crow, down and up again
        let since = c
            .iter()
            .map(|&at| t - at)
            .filter(|&u| u >= -HALF_FRAME)
            .fold(f64::INFINITY, f64::min);
        let flap = if since < 2.0 * FLAP {
            0.5 + 0.5 * dmath::cos(TAU * since / FLAP)
        } else {
            0.0
        };
        let shake = if crow > 0.9 {
            if (t * 30.0).round() as i64 % 2 == 0 { 0.7 } else { -0.7 }
        } else {
            0.0
        };
        Pose {
            out,
            crow,
            wing: crow.max(0.0) * (0.2 + 0.9 * flap) - 0.1 * (-crow).max(0.0),
            shake,
        }
    }

    /// The house's shadow on the canvas.
    pub fn shadow(&self, spot: V3, t: f64) -> Vec<(f64, f64)> {
        let high = 1.7 * self.risen(t);
        let q = |u: f64, y: f64| world(ud(u, -BACK), y);
        cast(
            &[
                q(-0.72, 0.0),
                q(0.72, 0.0),
                q(0.8, high),
                q(0.0, 1.4 * high),
                q(-0.8, high),
            ],
            spot,
        )
    }

    /// Lays all of it on the graded picture, behind its own ball (`ball`: its middle and its two half widths): there the
    /// broken glass of the K.O., which the ring draws over everything that stands in it, lies behind the house.
    pub fn after(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Pic, ball: (P2, P2)) {
        if !self.on(f.t) {
            return;
        }
        let mut fr = Frame::new(INK);
        self.draw(p, f, &mut fr);
        let foot = on_screen(f.cam, Rooster::spot(), 0.0);
        let (x0, y0) = ((foot.0 - 60.0).max(0.0) as usize, (foot.1 - 110.0).max(0.0) as usize);
        let (x1, y1) = ((foot.0 + 60.0) as usize, (foot.1 + 20.0) as usize);
        let (x1, y1) = (x1.min(fr.pil.w), y1.min(fr.pil.h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let mut cut: Img<f64> = Img::new(x1 - x0, y1 - y0, 3);
        for y in y0..y1 {
            for x in x0..x1 {
                for (d, &v) in cut.px_mut(x - x0, y - y0).iter_mut().zip(fr.pil.px(x, y)) {
                    *d = f64::from(v);
                }
            }
        }
        // graded as the ring under it is
        let cut = post::grade(&cut, 0.18, 1.18, 0.0, 1.0);
        let tint = p.venue.as_ref().map_or([1.0; 3], |v| v.pal.tint);
        let ((bx, by), (rx, ry)) = ball;
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = ((x as f64 + 0.5 - bx) / rx, (y as f64 + 0.5 - by) / ry);
                if fr.dep.px(x, y)[0] < 1.0 && dx * dx + dy * dy > 1.0 {
                    let c = cut.px(x - x0, y - y0);
                    img.mix(x as i32, y as i32, times([c[0], c[1], c[2]], tint), 1.0);
                }
            }
        }
    }

    /// Draws the slot, the house, the rooster and its voice.
    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame) {
        let t = f.t;
        let Some(c) = self.crows else { return };
        let mut pen = Pen { fr, clip: None, z: 0.0 };
        let up = self.risen(t);
        let foot = slot(&mut pen, f.cam, self.slot(t));
        if up <= 0.02 {
            return;
        }
        let light = lit(p, f, [0.0, 0.5, 0.87], world(Rooster::spot(), 0.8)).map(|k| k.clamp(0.84, 1.02));
        // everything of the house is under the slot's near edge until it is out
        let under = foot.1 + 1.0;
        let left = foot.0 - 60.0;
        pen.clip = Some(vec![
            (left, 0.0),
            (left + 120.0, 0.0),
            (left + 120.0, under),
            (left, under),
        ]);
        let low = (1.0 - up) * (HOUSE + 6.0);
        let mut d = Sheet {
            pen,
            o: (foot.0.round(), (foot.1 + low).round()),
            size: (1.0, 1.0),
            light,
        };
        let pose = self.pose(t);
        house_back(&mut d, t / self.beat);
        if pose.out > 0.0 && pose.out < 0.5 {
            let clip = d.pen.clip.replace(d.quad(-DOOR_HALF, SILL, DOOR_HALF, HEAD));
            rooster(&mut d, pose);
            d.pen.clip = clip;
        }
        house_front(&mut d, hands((t - c[0]) / self.beat));
        doors(&mut d, self.open(t));
        d.pen.clip = None;
        if pose.out >= 0.5 {
            let mouth = rooster(&mut d, pose);
            for at in c {
                voice(&mut d, mouth, t - at);
            }
        }
    }
}

/// Where the clock's hands stand (turns from twelve), `beats` from the first crow: they jump a step nearer on each
/// beat, and stand at twelve as the rooster comes out.
fn hands(beats: f64) -> f64 {
    let left = (-beats).max(0.0);
    let jump = ramp(0.0, 0.2, left.ceil() - left);
    -(left.ceil() - jump).min(5.0) / 12.0
}

/// The slot in the floor it comes out of, `open` 0 to 1; gives the middle of its near edge on the screen.
fn slot(pen: &mut Pen<'_>, cam: &Cam, open: f64) -> P2 {
    let at = |u: f64, d: f64| on_screen(cam, ud(u, d - BACK), 0.0);
    let (w, d) = (SLOT.0, SLOT.1 * open.max(0.05));
    let ((x0, y0), (x1, y1)) = (at(-w, -d), at(w, d));
    let (x0, y0, x1, y1) = (x0.round(), y0.round(), x1.round(), y1.round());
    let q = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    pen.path(&q, true, 3.0, INK, 1.0);
    pen.poly(&q, INSIDE, 1.0);
    pen.line(q[3], q[2], 1.0, STONE_DARK, 1.0);
    at(0.0, SLOT.1)
}

// ------------------------------------------------------------------ the drawing board

/// A drawing in pixels, `x` to the right and `y` up from the middle of the house's foot, laid on the picture.
struct Sheet<'a> {
    pen: Pen<'a>,
    /// Where its origin is on the screen, and how much it is stretched.
    o: P2,
    size: (f64, f64),
    /// The arena's light on it.
    light: V3,
}

impl Sheet<'_> {
    fn to(&self, p: P2) -> P2 {
        (self.o.0 + p.0 * self.size.0, self.o.1 - p.1 * self.size.1)
    }

    fn all(&self, pts: &[P2]) -> Vec<P2> {
        pts.iter().map(|&p| self.to(p)).collect()
    }

    fn quad(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<P2> {
        self.all(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
    }

    /// A flat shape; [`Sheet::inked`] with a dark edge.
    fn flat(&mut self, pts: &[P2], col: V3) {
        let (q, c) = (self.all(pts), times(col, self.light));
        self.pen.poly(&q, c, 1.0);
    }

    fn inked(&mut self, pts: &[P2], col: V3) {
        let (q, c) = (self.all(pts), times(col, self.light));
        self.pen.inked(&q, c);
    }

    fn boxed(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: V3) {
        self.inked(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col);
    }

    fn fill(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: V3) {
        self.flat(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col);
    }

    fn line(&mut self, a: P2, b: P2, w: f64, col: V3) {
        let (a, b, c) = (self.to(a), self.to(b), times(col, self.light));
        self.pen.line(a, b, w, c, 1.0);
    }

    fn disc(&mut self, c: P2, r: f64, col: V3) {
        let (q, k) = (self.to(c), times(col, self.light));
        self.pen.oval(q, r, r, k, 1.0);
    }

    fn ink_disc(&mut self, c: P2, r: f64, col: V3) {
        let q = self.to(c);
        self.pen.oval(q, r + 1.3, r + 1.3, INK, 1.0);
        self.disc(c, r, col);
    }
}

/// `p` turned by `a` round `c` (anticlockwise, `y` up), `k` times as far along the way up.
fn turn(p: P2, c: P2, a: f64, k: f64) -> P2 {
    let (x, y) = (p.0 - c.0, (p.1 - c.1) * k);
    let (s, co) = (dmath::sin(a), dmath::cos(a));
    (c.0 + x * co - y * s, c.1 + x * s + y * co)
}

// ------------------------------------------------------------------ the house

/// The dark inside of the house, with a brass wheel of its clockwork turning a tooth on every half beat.
fn house_back(d: &mut Sheet<'_>, beats: f64) {
    d.boxed(-DOOR_HALF - 1.0, SILL - 1.0, DOOR_HALF + 1.0, HEAD + 1.0, INSIDE);
    let half = beats * 2.0;
    let turned = (half.floor() + ss(0.0, 0.35, half - half.floor())) * TAU / 20.0;
    for (c, r, way) in [((-5.0, 27.0), 9.5, 1.0), ((9.5, 17.0), 6.0, -1.6)] {
        let teeth: Vec<P2> = (0..40)
            .map(|i| {
                let a = TAU * f64::from(i) / 40.0 + way * turned;
                let q = if i % 4 < 2 { r } else { r - 2.2 };
                (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a))
            })
            .collect();
        d.flat(&teeth, scale(GOLD_DEEP, 0.8));
        d.disc(c, r - 4.0, INSIDE);
        d.disc(c, 1.6, GOLD_DEEP);
    }
}

/// The house round the opening: a stone foot, two painted pillars, a brass lintel and a blue gable with the clock.
fn house_front(d: &mut Sheet<'_>, clock: f64) {
    // the foot
    d.boxed(-29.0, -8.0, 29.0, 6.0, STONE);
    d.fill(-29.0, -8.0, 29.0, 2.0, STONE_DARK);
    d.boxed(-31.0, 6.0, 31.0, 8.0, WHITE);
    // the pillars, painted with blue lozenges
    for s in [-1.0, 1.0] {
        let (a, b) = (DOOR_HALF * s, 26.0 * s);
        let (x0, x1) = (a.min(b), a.max(b));
        d.boxed(x0, SILL, x1, HEAD, STRIPE_WHITE);
        let mid = (x0 + x1) / 2.0;
        for i in 0..3 {
            let y = SILL + 5.2 + 10.3 * f64::from(i);
            d.flat(
                &[(mid, y - 5.0), (mid + 4.6, y), (mid, y + 5.0), (mid - 4.6, y)],
                STRIPE_BLUE,
            );
        }
        d.fill(x1 - 1.2, SILL, x1, HEAD, STONE_DARK);
    }
    // the gable, in rows of tiles
    let eave = HEAD + 4.0;
    let tip = (0.0, HOUSE - 2.0);
    d.inked(&[(-32.0, eave), (32.0, eave), tip], TILE);
    for row in 0..4 {
        let y = eave + 5.5 * f64::from(row);
        let half = 32.0 * (tip.1 - y) / (tip.1 - eave);
        d.fill(-half + 1.0, y, half - 1.0, y + 1.0, TILE_DARK);
    }
    d.line((-31.0, eave + 1.0), tip, 2.2, TILE_LIGHT);
    d.line((31.0, eave + 1.0), tip, 2.2, TILE_DARK);
    d.boxed(-33.0, HEAD, 33.0, HEAD + 3.0, BRASS);
    d.fill(-33.0, HEAD + 2.0, 33.0, HEAD + 3.0, BRASS_LIGHT);
    // the clock
    let c = (0.0, HEAD + 11.0);
    d.ink_disc(c, 6.6, BRASS);
    d.disc(c, 5.4, WHITE);
    for (len, turns, w) in [(4.6, clock, 1.4), (3.0, clock / 12.0, 1.6)] {
        let a = TAU * (0.25 - turns);
        d.line(c, (c.0 + len * dmath::cos(a), c.1 + len * dmath::sin(a)), w, INK);
    }
    d.ink_disc((0.0, HOUSE), 2.4, BRASS);
    d.disc((-0.8, HOUSE + 0.8), 0.9, BRASS_LIGHT);
}

/// The two doors, `open` 0 shut to 1 swung right back.
fn doors(d: &mut Sheet<'_>, open: f64) {
    let a = 1.95 * open;
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    for side in [-1.0, 1.0] {
        let hinge = DOOR_HALF * side;
        // edge on, it still shows how thick it is
        let free = hinge - side * if c.abs() < 0.14 { 2.1 } else { DOOR_HALF * c };
        // the free edge swings toward the camera, so lower on the screen
        let low = 5.0 * s;
        let at = |u: f64, v: f64| -> P2 {
            let y = SILL + (HEAD - SILL) * v;
            (hinge + (free - hinge) * u, y - low * u)
        };
        let q = |u0: f64, v0: f64, u1: f64, v1: f64| [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
        if c > 0.0 {
            d.inked(&q(0.0, 0.0, 1.0, 1.0), STRIPE_BLUE);
            d.flat(&q(0.16, 0.08, 0.84, 0.92), BRASS);
            d.flat(&q(0.28, 0.13, 0.72, 0.87), TILE_DARK);
            d.disc(at(0.88, 0.45), 1.2, BRASS_LIGHT);
        } else {
            d.inked(&q(0.0, 0.0, 1.0, 1.0), TILE_DARK);
            d.flat(&q(0.3, 0.08, 0.8, 0.92), STRIPE_BLUE);
        }
    }
}

// ------------------------------------------------------------------ the rooster

/// The rooster, side on, looking to the right, on the plate its arm carries. Gives where its beak is on the screen.
fn rooster(d: &mut Sheet<'_>, pose: Pose) -> P2 {
    let k = pose.out;
    let near = ss(0.15, 0.9, k);
    let crouch = (-pose.crow).max(0.0);
    let crow = pose.crow.max(0.0);
    let (o, size, light) = (d.o, d.size, d.light);
    // out of the dark, nearer and so a little lower and bigger
    let grow = 0.8 + 0.2 * k;
    d.o = d.to((-1.0, SILL + 3.0 - 2.0 * k));
    d.light = light.map(|c| c * (0.12 + 0.88 * near));
    // the plate on its arm
    d.fill(-2.0, -1.0, 2.0, 3.0 * k, GOLD_DEEP);
    d.inked(&oval_pts((0.0, 0.0), 12.0 * grow, 3.0), GOLD_DARK);
    d.flat(&oval_pts((0.0, 0.8), 11.0 * grow, 2.0), GOLD);
    // its plate turns on the arm: end on in the doorway, side on when it is out
    let side_on = 0.42 + 0.58 * ss(0.45, 1.0, k);
    d.size = (
        side_on * grow * (1.0 + 0.1 * crouch - 0.05 * crow),
        grow * (1.0 - 0.14 * crouch + 0.07 * crow),
    );
    legs(d);
    tail(d, crow, crouch);
    body(d);
    wing(d, pose.wing);
    let mouth = neck(d, pose, crouch);
    (d.o, d.size, d.light) = (o, size, light);
    mouth
}

fn oval_pts(c: P2, rx: f64, ry: f64) -> Vec<P2> {
    (0..16)
        .map(|i| {
            let a = TAU * f64::from(i) / 16.0;
            (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
        })
        .collect()
}

fn legs(d: &mut Sheet<'_>) {
    for (x, y) in [(-2.5, 1.5), (3.0, 0.8)] {
        d.line((x, y), (x + 0.5, 11.0), 3.6, INK);
        d.line((x - 2.0, y), (x + 4.0, y), 2.8, INK);
        d.line((x, y), (x + 0.5, 11.0), 1.4, GOLD_DARK);
        d.line((x - 1.5, y), (x + 3.5, y), 1.2, GOLD);
    }
}

/// Four curved feathers on one rivet, each a little later and further than the one before.
fn tail(d: &mut Sheet<'_>, crow: f64, crouch: f64) {
    let root = (-7.0, 16.0);
    for (i, (len, a, col, edge)) in [
        (15.0, 2.95, TAIL, GOLD_DARK),
        (18.0, 2.55, GOLD_DARK, GOLD),
        (19.5, 2.15, TAIL, GOLD_DARK),
        (18.5, 1.75, GOLD_DARK, GOLD),
    ]
    .into_iter()
    .enumerate()
    {
        let a = a + 0.28 * crow * (1.0 - 0.2 * i as f64) - 0.22 * crouch;
        // a sickle: out along its way, bending over to the back
        let at = |u: f64, w: f64| -> P2 {
            let b = a + 1.05 * u * u;
            let r = len * u;
            let (x, y) = (
                root.0 + r * dmath::cos(a + 0.5 * (b - a)),
                root.1 + r * dmath::sin(a + 0.5 * (b - a)),
            );
            (x - w * dmath::sin(b), y + w * dmath::cos(b))
        };
        let wide = |u: f64| 2.7 * dmath::sin(PI * (0.12 + 0.88 * u)).max(0.0) + 0.3;
        let mut pts: Vec<P2> = (0..=6).map(|j| f64::from(j) / 6.0).map(|u| at(u, wide(u))).collect();
        pts.extend((0..=6).rev().map(|j| f64::from(j) / 6.0).map(|u| at(u, -wide(u))));
        d.inked(&pts, col);
        for j in 1..5 {
            d.line(
                at(f64::from(j) / 6.0, -0.9),
                at(f64::from(j + 1) / 6.0, -0.9),
                1.2,
                edge,
            );
        }
    }
}

fn body(d: &mut Sheet<'_>) {
    d.inked(
        &[
            (-10.0, 18.0),
            (-10.5, 14.0),
            (-7.0, 10.0),
            (-1.0, 8.0),
            (5.0, 9.0),
            (9.0, 13.0),
            (10.0, 18.0),
            (6.0, 22.0),
            (0.0, 20.0),
        ],
        GOLD,
    );
    d.flat(
        &[
            (-10.0, 14.0),
            (-7.0, 10.0),
            (-1.0, 8.0),
            (5.0, 9.0),
            (8.5, 12.5),
            (3.0, 11.5),
            (-4.0, 12.0),
        ],
        GOLD_DARK,
    );
    d.flat(&[(6.5, 20.0), (9.0, 17.5), (8.6, 14.5), (7.0, 16.0)], GOLD_LIGHT);
}

/// Neck and head: the neck stretches and leans back, the beak opens to the sky. Gives where its voice comes out, on the
/// screen.
fn neck(d: &mut Sheet<'_>, pose: Pose, crouch: f64) -> P2 {
    let crow = pose.crow.max(0.0);
    let base = (4.0, 17.0);
    let lean = -0.12 - 0.16 * crow - 0.5 * crouch;
    let long = 1.0 + 0.3 * crow - 0.22 * crouch;
    let n = |x: f64, y: f64| turn((x + pose.shake * (y - base.1) / 14.0, y), base, lean, long);
    // the hackle: a cape of feathers with a jagged hem
    d.inked(
        &[
            n(0.5, 31.0),
            n(-1.5, 25.0),
            n(-4.0, 18.5),
            n(-1.5, 19.5),
            n(0.0, 15.5),
            n(2.5, 18.0),
            n(5.0, 14.5),
            n(6.5, 18.0),
            n(9.5, 16.5),
            n(8.5, 24.0),
            n(7.5, 31.0),
        ],
        GOLD,
    );
    d.flat(
        &[n(6.0, 30.0), n(7.4, 30.0), n(8.4, 23.0), n(8.8, 18.5), n(6.4, 19.0)],
        GOLD_LIGHT,
    );
    d.flat(
        &[n(0.6, 30.0), n(-1.0, 25.0), n(-3.0, 19.8), n(-0.6, 20.8), n(1.6, 24.0)],
        GOLD_DARK,
    );
    // the head turns up with it
    let c = n(4.6, 31.5);
    let up = 0.42 * crow - 0.35 * crouch;
    let h = |x: f64, y: f64| turn((c.0 + x, c.1 + y), c, up, 1.0);
    d.inked(
        &[
            h(-4.0, 2.0),
            h(-5.4, 6.2),
            h(-2.6, 5.4),
            h(-1.6, 9.0),
            h(0.6, 6.0),
            h(2.8, 8.4),
            h(3.4, 4.6),
            h(5.2, 5.0),
            h(4.0, 1.6),
        ],
        RED,
    );
    d.flat(
        &[h(-3.6, 2.4), h(-4.2, 4.6), h(-2.0, 4.0), h(3.4, 3.4), h(3.4, 1.6)],
        RED_DARK,
    );
    // the wattle swings under it
    let w = turn(
        (c.0 + 2.2, c.1 - 5.0),
        (c.0 + 2.2, c.1 - 2.0),
        0.6 * crow - 0.3 * crouch,
        1.0,
    );
    d.ink_disc(w, 2.0, RED);
    d.ink_disc(c, 4.0, GOLD);
    d.disc((c.0 - 0.4, c.1 + 1.2), 2.4, GOLD_LIGHT);
    // the beak: two halves on one hinge
    let gape = 0.5 * crow;
    let hinge = (c.0 + 3.4, c.1 - 0.6);
    let b = |x: f64, y: f64, a: f64| turn(turn((hinge.0 + x, hinge.1 + y), hinge, a, 1.0), c, up, 1.0);
    let tips = (b(7.6, 0.4, 0.75 * gape), b(6.0, -0.8, -1.1 * gape));
    if gape > 0.1 {
        let back = |p: P2| (hinge.0 + 0.62 * (p.0 - hinge.0), hinge.1 + 0.62 * (p.1 - hinge.1));
        d.inked(&[b(-0.5, 0.0, 0.0), back(tips.0), back(tips.1)], RED);
    }
    d.inked(
        &[b(-0.4, 0.2, -1.1 * gape), tips.1, b(0.2, -2.6, -1.1 * gape)],
        BEAK_DARK,
    );
    d.inked(
        &[
            b(-0.6, 2.6, 0.75 * gape),
            b(4.0, 2.2, 0.75 * gape),
            tips.0,
            b(-0.4, 0.0, 0.75 * gape),
        ],
        BEAK,
    );
    let eye = h(0.2, 1.4);
    d.disc(eye, 1.5, INK);
    d.disc((eye.0 - 0.4, eye.1 + 0.5), 0.6, WHITE);
    d.to(((tips.0.0 + tips.1.0) / 2.0, (tips.0.1 + tips.1.1) / 2.0))
}

/// The wing: four long feathers on a rivet at the shoulder, folded along the body or fanned out behind it (`up` 0 to 1).
fn wing(d: &mut Sheet<'_>, up: f64) {
    let pin = (3.0, 16.5);
    for i in 0..4 {
        let j = f64::from(i);
        let a = PI + 0.3 - 0.13 * j - up * (0.15 + 0.27 * j);
        let len = 9.5 + 1.3 * j + 5.0 * up.max(0.0);
        let at = |u: f64, w: f64| -> P2 {
            let (c, s) = (dmath::cos(a), dmath::sin(a));
            (pin.0 + len * u * c - w * s, pin.1 + len * u * s + w * c)
        };
        let q = [
            at(0.0, 2.0),
            at(0.55, 2.5),
            at(0.92, 1.9),
            at(1.06, 0.0),
            at(0.92, -1.9),
            at(0.55, -2.5),
            at(0.0, -2.0),
        ];
        d.inked(&q, if i == 3 { GOLD_LIGHT } else { GOLD });
        d.line(at(0.2, 0.9), at(0.9, 0.9), 1.4, GOLD_DARK);
    }
    d.ink_disc(pin, 1.9, GOLD_LIGHT);
}

/// Its voice, `u` seconds after a crow: three thin gold crescents out of the beak at `from` (on the screen), one after the
/// other, each round the same point and further out than the last.
fn voice(d: &mut Sheet<'_>, from: P2, u: f64) {
    const LIFE: f64 = 0.4;
    const WAY: f64 = -0.5;
    for i in 0..3 {
        let late = 0.045 * f64::from(i);
        let v = (u - late) / (LIFE - late);
        if !(0.0..1.0).contains(&v) {
            continue;
        }
        let r = 4.0 + 5.5 * f64::from(i) + 6.0 * (1.0 - (1.0 - v) * (1.0 - v));
        // it closes from its two ends as it goes
        let (span, thick) = (0.85 * (1.0 - v * v * v), 2.6 - 1.2 * v);
        let edge = |w: f64, j: i32| -> P2 {
            let b = f64::from(j) / 10.0;
            let (q, a) = (r + w * (1.0 - b * b), WAY + span * b);
            (from.0 + q * dmath::cos(a), from.1 + q * dmath::sin(a))
        };
        let mut pts: Vec<P2> = (-10..=10).map(|j| edge(thick, j)).collect();
        pts.extend((-10..=10).rev().map(|j| edge(0.0, j)));
        d.pen.path(&pts, true, 2.6, INK, 1.0);
        d.pen.poly(&pts, mix(GOLD_LIGHT, GOLD, v), 1.0);
    }
}
