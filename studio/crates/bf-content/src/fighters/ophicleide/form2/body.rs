//! The snake's body: a smooth tube along a path, with its keys, its shadow, the collar that grips the ball, and whatever it has
//! swallowed.
//!
//! A path is a list of [`Node`]s, TAIL first, HEAD last, so that whatever is nearer the head lies on top where the body crosses
//! itself. The tube is painted in cross slices 0.3 px apart; a second layer remembers which piece of body owns each pixel, which
//! settles crossings, the shadow the upper loop throws on the lower one, and which keys are hidden.

use bf_core::dmath as dm;

use super::canvas::{BARK, BLUE, BRASS, CREAM, Canvas, HUSK, K, Pt, Rgb, STONE, WHITE, whole};

/// The way between two cross slices, in pixels.
const STEP: f64 = 0.3;
/// Pieces of body closer than this along its length count as the same piece.
const NEAR: f64 = 45.0;
/// Where the light comes from: the upper left, and from us.
const LIGHT: (f64, f64, f64) = (-0.420, -0.721, 0.551);
/// The amounts of light at which the next step of the ramp begins.
const THRESH: [f64; 5] = [-0.35, 0.02, 0.36, 0.62, 0.86];
/// How far apart two keys are at least, how much of the body has none, and where the first one is, in pixels from the ball.
const KEY_ROOM: f64 = 27.0;
const NO_KEYS: f64 = 12.0;
pub(super) const FIRST_KEY: f64 = 20.0;

/// One point of a path: its place on the floor on the screen, its height in pixels (drawn at `y - z`), half the body's thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Node {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
}

impl Node {
    pub const fn new(x: f64, y: f64, z: f64, r: f64) -> Node {
        Node { x, y, z, r }
    }

    fn four(&self) -> [f64; 4] {
        [self.x, self.y, self.z, self.r]
    }
}

/// What it is made of. `Cream` is brass lying on its back; `Husk` is the empty skin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Skin {
    #[default]
    Brass,
    Blue,
    Stone,
    Husk,
    Cream,
    Bark,
}

impl Skin {
    /// Its eight steps from the deepest shadow to the light.
    pub fn ramp(self) -> &'static [Rgb; 8] {
        match self {
            Skin::Brass | Skin::Cream => &BRASS,
            Skin::Blue => &BLUE,
            Skin::Stone => &STONE,
            Skin::Husk => &HUSK,
            Skin::Bark => &BARK,
        }
    }

    /// Its outline.
    pub fn edge(self) -> Rgb {
        match self {
            Skin::Brass | Skin::Cream | Skin::Bark => K,
            _ => self.ramp()[0],
        }
    }
}

/// Something in the body: a hump round the place `at` (pixels from the ball), `more` px thicker, `half` px long to either side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lump {
    pub at: f64,
    pub more: f64,
    pub half: f64,
}

impl Lump {
    /// The hump that runs from the ball to the head before the crack.
    pub const fn hump(at: f64) -> Lump {
        Lump {
            at,
            more: 4.0,
            half: 14.0,
        }
    }

    /// The winner's cup on its way down.
    pub const fn cup(at: f64) -> Lump {
        Lump {
            at,
            more: 10.0,
            half: 30.0,
        }
    }
}

/// How a tube is painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paint<'a> {
    pub skin: Skin,
    /// The way between two keys; a dark saddle sits half way.
    pub band: f64,
    /// Where the first key is.
    pub first: f64,
    pub scales: bool,
    /// Cream plates up.
    pub belly_up: bool,
    pub lumps: &'a [Lump],
    /// The parts of it (from, to: pixels from the ball) that go behind the rest: they are painted first.
    pub behind: &'a [(f64, f64)],
}

impl Default for Paint<'_> {
    fn default() -> Self {
        Paint {
            skin: Skin::Brass,
            band: 31.0,
            first: FIRST_KEY,
            scales: true,
            belly_up: false,
            lumps: &[],
            behind: &[],
        }
    }
}

/// A key cup: shut, just clapped (it shines for five frames), or open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Key {
    #[default]
    Shut,
    Lit,
    Open,
}

/// A cross slice of the body: how far from the ball, where on the screen, half its thickness, the direction towards the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slice {
    pub arc: f64,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Slice {
    /// The pixel `a` px towards the head and `b` px to the right of that way.
    fn beside(&self, a: f64, b: f64) -> Pt {
        (
            whole(self.x + self.tx * a - self.ty * b),
            whole(self.y + self.ty * a + self.tx * b),
        )
    }
}

/// A path cut into even slices, the ball's end first. Never empty.
#[derive(Clone, Debug)]
pub(super) struct Slices(pub Vec<Slice>);

impl Slices {
    /// The body's length on the screen.
    pub fn length(&self) -> f64 {
        self.last().arc
    }

    /// The slice `arc` px from the ball.
    pub fn at(&self, arc: f64) -> Slice {
        let i = whole(arc / STEP).max(0) as usize;
        self.0.get(i).copied().unwrap_or_else(|| self.last())
    }

    fn last(&self) -> Slice {
        self.0.last().copied().unwrap_or(Slice {
            arc: 0.0,
            x: 0.0,
            y: 0.0,
            r: 1.0,
            tx: 1.0,
            ty: 0.0,
        })
    }

    /// Where the head's neck joint goes, and the direction the neck arrives in.
    pub fn head(&self) -> (Pt, (f64, f64)) {
        let s = self.last();
        ((whole(s.x), whole(s.y)), (s.tx, s.ty))
    }
}

/// A smooth curve through all nodes (Catmull-Rom), `n` points from node to node.
fn spline(p: &[Node], n: usize) -> Vec<[f64; 4]> {
    let k = p.len();
    if k < 2 {
        return p.iter().map(Node::four).collect();
    }
    let beyond = |a: &Node, b: &Node| -> [f64; 4] {
        let (a, b) = (a.four(), b.four());
        std::array::from_fn(|i| 2.0 * a[i] - b[i])
    };
    let mut q = Vec::with_capacity(k + 2);
    q.push(beyond(&p[0], &p[1]));
    q.extend(p.iter().map(Node::four));
    q.push(beyond(&p[k - 1], &p[k - 2]));
    let mut out = Vec::with_capacity((k - 1) * n + 1);
    for w in q.windows(4) {
        let (a, b, c, d) = (w[0], w[1], w[2], w[3]);
        for j in 0..n {
            let t = j as f64 / n as f64;
            out.push(std::array::from_fn(|i| {
                0.5 * (2.0 * b[i]
                    + (c[i] - a[i]) * t
                    + (2.0 * a[i] - 5.0 * b[i] + 4.0 * c[i] - d[i]) * t * t
                    + (3.0 * b[i] - a[i] - 3.0 * c[i] + d[i]) * t * t * t)
            }));
        }
    }
    out.push(p[k - 1].four());
    out
}

/// Even steps along the drawn curve.
pub(super) fn slices(p: &[Node]) -> Slices {
    let c = spline(p, 24);
    let mut out: Vec<Slice> = Vec::with_capacity(1200);
    let (mut arc, mut need) = (0.0, 0.0);
    for s in c.windows(2) {
        let ([x0, y0, z0, r0], [x1, y1, z1, r1]) = (s[0], s[1]);
        let (y0, y1) = (y0 - z0, y1 - z1);
        let long = dm::py_hypot(x1 - x0, y1 - y0);
        while need <= arc + long && long > 0.0 {
            let t = (need - arc) / long;
            out.push(Slice {
                arc: need,
                x: x0 + (x1 - x0) * t,
                y: y0 + (y1 - y0) * t,
                r: r0 + (r1 - r0) * t,
                tx: 1.0,
                ty: 0.0,
            });
            need += STEP;
        }
        arc += long;
    }
    if out.is_empty() {
        let [x, y, z, r] = c.first().copied().unwrap_or_default();
        return Slices(vec![Slice {
            arc: 0.0,
            x,
            y: y - z,
            r,
            tx: 1.0,
            ty: 0.0,
        }]);
    }
    for i in 0..out.len() {
        // the direction from the neighbours two slices away
        let (a, b) = (out[i.saturating_sub(2)], out[(i + 2).min(out.len() - 1)]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let q = (dx * dx + dy * dy).sqrt();
        if q > 0.0 {
            (out[i].tx, out[i].ty) = (dx / q, dy / q);
        }
    }
    Slices(out)
}

/// The length of a path on the screen, in pixels.
pub(super) fn length(p: &[Node]) -> f64 {
    slices(p).length()
}

/// How many of `earned` keys show on a body `length` px long, and the way between them: never closer than 27 px, or they look like
/// beads. The rest are hidden behind the ball, and come out as it stretches.
pub(super) fn fit_keys(length: f64, earned: usize) -> (usize, f64) {
    let n = earned.min(((length - NO_KEYS) / KEY_ROOM).max(0.0) as usize);
    (n, (length - FIRST_KEY - 8.0) / (n as f64 - 0.4).max(1.0))
}

/// One hard shadow for the whole body on the floor: every pixel under it is darkened once, `num` percent of it stay (58 is right).
/// `on` says where there is floor. (`dx`, `dy`) is how far the shadow of something on the floor lies off (4, 6).
pub(super) fn shadow(c: &mut Canvas, p: &[Node], dx: f64, dy: f64, num: u32, on: impl Fn(i32, i32) -> bool) {
    let mut done = Canvas::new(c.x0, c.y0, c.w, c.h);
    for [x, y, z, r] in spline(p, 12) {
        let (cx, cy, most) = (whole(x + dx + z / 2.0), whole(y + dy + z / 4.0), r as i32);
        for j in -most..=most {
            let row = r * r - f64::from(j * j) * 1.38;
            for i in (-most..=most).filter(|&i| f64::from(i * i) <= row) {
                let at = (cx + i, cy + j);
                if done.amount(at.0, at.1) == 0 {
                    done.px(at.0, at.1, K);
                    if on(at.0, at.1) {
                        c.dim(at.0, at.1, num, 100);
                    }
                }
            }
        }
    }
}

/// Which piece of the body each pixel shows: how far from the ball it is, 0 none, below 0 a piece in the shadow of a later one.
#[derive(Clone, Debug)]
struct Owner {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    v: Vec<f32>,
}

impl Owner {
    fn round(s: &[Slice]) -> Owner {
        let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for s in s {
            let m = s.r as i32 + 7;
            let (x, y) = (whole(s.x), whole(s.y));
            b = [b[0].min(x - m), b[1].min(y - m), b[2].max(x + m), b[3].max(y + m)];
        }
        let (w, h) = (b[2] - b[0] + 1, b[3] - b[1] + 1);
        Owner {
            x0: b[0],
            y0: b[1],
            w,
            h,
            v: vec![0.0; (w * h) as usize],
        }
    }

    #[inline]
    fn at(&mut self, x: i32, y: i32) -> Option<&mut f32> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && i < self.w && j < self.h).then(|| &mut self.v[(j * self.w + i) as usize])
    }

    fn get(&self, x: i32, y: i32) -> f64 {
        let (i, j) = (x - self.x0, y - self.y0);
        if i >= 0 && j >= 0 && i < self.w && j < self.h {
            f64::from(self.v[(j * self.w + i) as usize])
        } else {
            0.0
        }
    }
}

/// A painted body: its slices (thickness with every lump), and who owns which pixel.
#[derive(Clone, Debug)]
pub(super) struct Tube {
    pub slices: Slices,
    own: Owner,
    skin: Skin,
}

/// How far `v` is from the middle between two whole numbers.
#[inline]
fn off_half(v: f64) -> f64 {
    (v - v.floor() - 0.5).abs()
}

/// Paints a body.
pub(super) fn tube(c: &mut Canvas, p: &[Node], how: &Paint<'_>) -> Tube {
    let mut s = slices(p);
    for l in how.lumps {
        for s in &mut s.0 {
            let q = ((s.arc - l.at).abs() / l.half).min(1.0);
            s.r += l.more * (1.0 - q * q) * (1.0 - q * q);
        }
    }
    let mut own = Owner::round(&s.0);
    let (ramp, edge) = (how.skin.ramp(), how.skin.edge());
    let look = Look::new(how);
    let behind = |s: &Slice| how.behind.iter().any(|q| s.arc >= q.0 && s.arc < q.1);
    let fan = fanned(&s.0);
    let far = fan.iter().filter(|s| behind(s));
    for s in far.chain(fan.iter().filter(|s| !behind(s))) {
        cast(c, &mut own, s);
        for u in [-s.r - 1.3, -s.r - 0.8, -s.r - 0.3, s.r + 0.3, s.r + 0.8, s.r + 1.3] {
            // the outline: never over a piece of body that is less than NEAR away
            let (x, y) = s.beside(0.0, u);
            if let Some(o) = own.at(x, y)
                && (*o <= 0.0 || (s.arc - f64::from(*o)).abs() >= NEAR)
            {
                *o = 0.0;
                c.px(x, y, edge);
            }
        }
        look.slice(s, ramp, |x, y, col| {
            c.px(x, y, col);
            if let Some(o) = own.at(x, y) {
                *o = (s.arc + 0.01) as f32;
            }
        });
    }
    Tube {
        slices: s,
        own,
        skin: how.skin,
    }
}

/// The slices with more of them where the body turns so sharply that its outer edge would have gaps.
fn fanned(s: &[Slice]) -> Vec<Slice> {
    let mut out = Vec::with_capacity(s.len() + s.len() / 2);
    for (i, b) in s.iter().enumerate() {
        if let Some(a) = i.checked_sub(1).map(|i| &s[i]) {
            let turn = (a.tx * b.ty - a.ty * b.tx)
                .abs()
                .max(if a.tx * b.tx + a.ty * b.ty < 0.0 { 1.0 } else { 0.0 });
            let n = ((turn * b.r / 0.6) as usize).min(24);
            for j in 1..=n {
                let u = j as f64 / (n + 1) as f64;
                let mix = |p: f64, q: f64| p + (q - p) * u;
                let (tx, ty) = (mix(a.tx, b.tx), mix(a.ty, b.ty));
                let q = (tx * tx + ty * ty).sqrt();
                if q > 0.05 {
                    out.push(Slice {
                        arc: mix(a.arc, b.arc),
                        x: mix(a.x, b.x),
                        y: mix(a.y, b.y),
                        r: mix(a.r, b.r),
                        tx: tx / q,
                        ty: ty / q,
                    });
                }
            }
        }
        out.push(*b);
    }
    out
}

/// The shadow a slice throws on an older part of the body, on its low side only.
fn cast(c: &mut Canvas, own: &mut Owner, s: &Slice) {
    if s.tx.abs() <= 0.25 {
        return;
    }
    let low = if s.tx > 0.0 { 1.0 } else { -1.0 };
    for i in 0..=6 {
        let (x, y) = s.beside(0.0, (s.r + 1.5 + 0.5 * f64::from(i)) * low);
        if let Some(o) = own.at(x, y)
            && *o > 0.0
            && (s.arc - f64::from(*o)).abs() >= NEAR
        {
            *o = -1.0;
            c.dim(x, y, 1, 2);
        }
    }
}

/// The pattern of a skin, worked out once for a whole body.
struct Look {
    band: f64,
    first: f64,
    scales: bool,
    belly_up: bool,
    plain: bool,
}

impl Look {
    fn new(how: &Paint<'_>) -> Look {
        Look {
            band: how.band.max(1.0),
            first: how.first,
            scales: how.scales && how.skin != Skin::Husk,
            belly_up: how.belly_up || how.skin == Skin::Cream,
            plain: how.skin == Skin::Bark,
        }
    }

    /// Paints one slice from edge to edge, a pixel every half.
    fn slice(&self, s: &Slice, ramp: &[Rgb; 8], mut put: impl FnMut(i32, i32, Rgb)) {
        let (nx, ny) = (-s.ty, s.tx);
        let low = if ny > 0.0 { 1.0 } else { -1.0 };
        let along = (s.arc - self.first + self.band / 2.0) / self.band;
        let edge = off_half(along); // 0 under a key, 0.5 on the saddle
        let n = (s.r * 2.0) as i32;
        for k in -n..=n {
            let u = f64::from(k) / 2.0;
            let v = u / s.r;
            if !(-1.0..=1.0).contains(&v) {
                continue;
            }
            let lum = v * nx * LIGHT.0 + v * ny * LIGHT.1 + (1.0 - v * v).sqrt() * LIGHT.2;
            let lev = 1 + THRESH.iter().filter(|&&t| lum >= t).count() as i32;
            let (steps, lev) = if self.belly_up && v.abs() < 0.74 {
                (&CREAM, plate(s.arc, v, lev))
            } else if self.belly_up || self.plain {
                (ramp, lev)
            } else if v * low > 0.70 && v * low * ny.abs() > 0.5 {
                (ramp, if (s.arc / 3.2) as i32 % 2 == 1 { 5 } else { 3 }) // belly ticks on the low rim
            } else if edge > 0.37 + 0.10 * v.abs() {
                (ramp, (lev - 2).max(1))
            } else if self.scales && (3..=5).contains(&lev) && v.abs() < 0.8 && net(s.arc, u) {
                (ramp, lev - 1)
            } else {
                (ramp, lev)
            };
            put(whole(s.x + nx * u), whole(s.y + ny * u), steps[lev as usize]);
        }
    }
}

/// The lines of the scale net, 5 px wide.
fn net(arc: f64, u: f64) -> bool {
    off_half(arc / 5.0 + u / 5.0) < 0.11 || off_half(arc / 5.0 - u / 5.0) < 0.11
}

/// The cream plates of the belly: a dark edge every 7 px, a darker flank on every fourth.
fn plate(arc: f64, v: f64, lev: i32) -> i32 {
    let lev = (lev + 1).min(7);
    let nth = (arc / 7.0).floor();
    if arc - nth * 7.0 < 1.3 {
        (lev - 3).max(1)
    } else if nth as i32 % 4 == 0 && v.abs() > 0.22 {
        (lev - 2).max(1)
    } else {
        lev
    }
}

impl Tube {
    /// The body's length on the screen.
    pub fn length(&self) -> f64 {
        self.slices.length()
    }

    /// Whether a pixel shows (or outlines) a piece of the body that is less than `arc` px from its beginning.
    pub fn before(&self, x: i32, y: i32, arc: f64) -> bool {
        let here = |i, j| Some(self.own.get(x + i, y + j)).filter(|a| *a > 0.0);
        let beside = (-2..=2)
            .flat_map(|j| (-2..=2).map(move |i| (i, j)))
            .filter_map(|(i, j)| here(i, j));
        here(0, 0).or_else(|| beside.reduce(f64::min)).is_some_and(|a| a < arc)
    }

    /// How far from its beginning the piece of the body is that a pixel shows or outlines.
    pub fn arc(&self, x: i32, y: i32) -> Option<f64> {
        let here = self.own.get(x, y).abs();
        if here > 0.0 {
            return Some(here);
        }
        let mut best = 0.0_f64;
        for j in -2..=2 {
            for i in -2..=2 {
                best = best.max(self.own.get(x + i, y + j).abs());
            }
        }
        (best > 0.0).then_some(best)
    }

    /// The middle of key `i`, if no later loop covers it.
    fn key_place(&self, i: usize, first: f64, band: f64) -> Option<Slice> {
        let s = self.slices.at(first + i as f64 * band);
        let seen = (self.own.get(whole(s.x), whole(s.y)) - s.arc).abs() <= 3.0;
        seen.then_some(s)
    }
}

/// The key cups along the back, the one next to the ball first; one under a later loop is not drawn.
pub(super) fn keys(c: &mut Canvas, t: &Tube, first: f64, band: f64, state: &[Key]) {
    for (i, k) in state.iter().enumerate() {
        if let Some(s) = t.key_place(i, first, band) {
            let r = if s.r > 7.0 { 5 } else { 4 };
            key(c, (whole(s.x), whole(s.y)), r, *k, (s.tx, s.ty), t.skin);
        }
    }
}

/// One key cup of radius `r`; open: a black hole, and the cup lifted on its lever. `way` is the direction towards the head.
pub(super) fn key(c: &mut Canvas, at: Pt, r: i32, state: Key, way: (f64, f64), skin: Skin) {
    let (ramp, (x, y)) = (skin.ramp(), at);
    if state == Key::Open {
        let s = if way.0 > 0.0 { 1.0 } else { -1.0 };
        let up = (x + whole(way.1 * s * 7.0), y + whole(-way.0 * s * 7.0) - 5);
        c.disc(x, y, r + 1, ramp[0]);
        c.disc(x, y, r - 1, [6, 4, 2]);
        let hinge = (whole(f64::from(x) - way.0 * 7.0), whole(f64::from(y) - way.1 * 7.0));
        c.line(hinge, up, ramp[0], 3);
        c.line(hinge, up, ramp[5], 1);
        c.disc(up.0, up.1, r + 1, ramp[0]);
        c.disc(up.0, up.1, r, ramp[5]);
        c.disc(
            up.0,
            up.1 + 1,
            r - 2,
            if skin == Skin::Stone { ramp[7] } else { [228, 216, 190] },
        );
        return;
    }
    let lit = state == Key::Lit;
    c.disc(x, y, r + 1, ramp[0]);
    c.disc(x, y, r, ramp[if lit { 7 } else { 5 }]);
    c.disc(x - 1, y - 1, r - 2, if lit { WHITE } else { ramp[6] });
    for (i, j) in [(-2, -2), (-1, -3), (-3, -1)] {
        c.px(x + i, y + j, ramp[7]);
    }
}

/// The band on the tail's tip, 16 x 6 px, that grips the rim of the ball. Draw it after the tube.
pub(super) fn collar(c: &mut Canvas, s: &Slices, skin: Skin) {
    let (ramp, s) = (skin.ramp(), s.at(0.0));
    c.mass(
        &[
            s.beside(-3.0, -8.0),
            s.beside(3.0, -8.0),
            s.beside(3.0, 8.0),
            s.beside(-3.0, 8.0),
        ],
        ramp[5],
        skin.edge(),
    );
    c.line(s.beside(-1.0, -7.0), s.beside(-1.0, 7.0), ramp[7], 1);
    c.line(s.beside(2.0, -7.0), s.beside(2.0, 7.0), ramp[3], 1);
}

/// The two handles of the swallowed cup that stretch the skin `arc` px from the ball. Draw them BEFORE the tube.
pub(super) fn handles(c: &mut Canvas, s: &Slices, arc: f64) {
    const LOOP: [(f64, f64); 6] = [
        (-7.0, -2.0),
        (-9.0, 9.0),
        (-5.0, 16.0),
        (5.0, 16.0),
        (9.0, 9.0),
        (7.0, -2.0),
    ];
    let s = s.at(arc);
    for side in [-1.0, 1.0] {
        let p = LOOP.map(|(a, b)| s.beside(a, side * (s.r + b)));
        c.path(&p, K, 7);
        c.path(&p, BRASS[4], 5);
        c.path(&p[1..5], BRASS[5], 2);
        c.path(&p[1..3], BRASS[6], 2);
    }
}

/// The whole body in one call, without its head: the swallowed cup's handles, the tube, as many of its keys as there is room for
/// (`state`: every key it has earned, the one next to the ball first), the collar.
pub(super) fn snake(c: &mut Canvas, p: &[Node], state: &[Key], how: &Paint<'_>) -> Tube {
    let s = slices(p);
    let (n, band) = fit_keys(s.length(), state.len());
    for l in how.lumps.iter().filter(|l| l.more >= 8.0) {
        handles(c, &s, l.at);
    }
    let t = tube(c, p, &Paint { band, ..*how });
    if !(how.belly_up || how.skin == Skin::Cream) {
        keys(c, &t, how.first, band, &state[state.len() - n..]);
    }
    collar(c, &t.slices, how.skin);
    t
}

/// How far the key `i` of `of` (from the ball) is from the ball on a body `length` px long: where the hump is when it claps.
pub(super) fn key_arc(length: f64, i: usize, of: usize) -> f64 {
    let (n, band) = fit_keys(length, of);
    FIRST_KEY + i.saturating_sub(of - n) as f64 * band
}

/// The empty skin it leaves on the floor, without its head and still solid: pale, holes where the `n` keys were, a slack bag at the
/// end where the ball was. [`super::head::empty_skin`] puts the head on it and makes it see-through.
pub(super) fn husk(p: &[Node], n: usize) -> Canvas {
    let s = slices(p);
    let (n, band) = fit_keys(s.length(), n);
    let tail = s.at(0.0);
    let own = Owner::round(&s.0);
    let mut c = Canvas::new(own.x0 - 60, own.y0 - 60, own.w + 120, own.h + 120);
    bag(&mut c, (whole(tail.x - tail.tx * 21.0), whole(tail.y - tail.ty * 11.0)));
    let how = Paint {
        skin: Skin::Husk,
        band,
        ..Paint::default()
    };
    let t = tube(&mut c, p, &how);
    for i in 0..n {
        if let Some(s) = t.key_place(i, FIRST_KEY, band) {
            let ((x, y), r) = ((whole(s.x), whole(s.y)), if s.r > 7.0 { 5 } else { 4 });
            c.disc(x, y, r + 1, HUSK[1]);
            c.disc(x, y, r, HUSK[7]);
            hole(&mut c, x, y, r - 1);
        }
    }
    c
}

/// Cuts a round hole.
pub(super) fn hole(c: &mut Canvas, x: i32, y: i32, r: i32) {
    for j in -r..=r {
        for i in (-r..=r).filter(|i| i * i + j * j <= r * r) {
            c.clear(x + i, y + j);
        }
    }
}

/// The bag the ball was in, fallen in on itself: 54 px wide, 33 high, in folds.
fn bag(c: &mut Canvas, at: Pt) {
    const RIM: [Pt; 14] = [
        (-26, 4),
        (-25, -5),
        (-18, -12),
        (-8, -15),
        (4, -15),
        (15, -12),
        (23, -5),
        (26, 4),
        (20, 9),
        (22, 14),
        (10, 16),
        (0, 13),
        (-10, 17),
        (-20, 13),
    ];
    let to = |p: &[Pt]| p.iter().map(|q| (at.0 + q.0, at.1 + q.1)).collect::<Vec<Pt>>();
    c.mass(&to(&RIM), HUSK[3], HUSK[0]);
    c.poly(
        &to(&[
            (-23, 2),
            (-22, -5),
            (-16, -10),
            (-7, -13),
            (4, -13),
            (13, -10),
            (19, -4),
            (6, 0),
            (-10, 4),
        ]),
        HUSK[4],
    );
    c.poly(
        &to(&[(-19, -2), (-15, -8), (-7, -11), (1, -11), (-3, -6), (-12, -2)]),
        HUSK[6],
    );
    for fold in [
        &[(-22, 5), (-10, 8), (5, 3), (21, 0)][..],
        &[(-16, 11), (-3, 10), (9, 11), (18, 8)],
        &[(8, -12), (7, -7), (12, -4)],
    ] {
        c.path(&to(fold), HUSK[1], 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: [Node; 3] = [
        Node::new(20.0, 50.0, 0.0, 6.0),
        Node::new(80.0, 50.0, 0.0, 10.0),
        Node::new(140.0, 50.0, 0.0, 10.0),
    ];

    #[test]
    fn a_tube_covers_its_path_and_has_an_outline() {
        let mut c = Canvas::new(0, 0, 200, 100);
        let t = tube(&mut c, &LINE, &Paint::default());
        assert!((t.length() - 120.0).abs() < 1.0);
        for s in &t.slices.0 {
            assert!(c.get(whole(s.x), whole(s.y)).is_some_and(|p| p != K));
        }
        assert_eq!((c.get(100, 61), c.get(100, 64)), (Some(K), None));
    }

    #[test]
    fn keys_never_crowd() {
        assert_eq!(fit_keys(120.0, 11).0, 4);
        assert_eq!(fit_keys(309.5, 11).0, 11);
        assert_eq!(fit_keys(5.0, 4).0, 0);
        assert!(fit_keys(200.0, 11).1 >= 26.0);
    }
}
