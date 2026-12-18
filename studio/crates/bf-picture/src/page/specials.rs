//! Each special's own sight on the page (design 5.6, Appendix B), the marks specials leave, and the banner that names
//! a special as it fires.
//!
//! - Marks stay to the end of the match (SV2), each by its special's form: a burn where shots scorched the page (two,
//!   three and many shots, a beam, a wave, every ball, a fan), a crack where something heavy landed (a crash, a giant),
//!   a ring of ink for the rest. They lie on the page as on paper, bitten notes and all; cover written over one later
//!   hides it.
//! - The sights: a beam is a thick line from the shooter to its head; a wave a band sweeping the enemy side, reaching
//!   each ball on its hit; a big ring rings going out where it lands; a crash a marked spot through the aim bar, then a
//!   drop and its splash; every ball a drop on each ball; a freeze ice bursting off the balls it froze; a cover a fog
//!   rolling over the wall it writes; a lights-out the page going dark round the edges, slowly in and slowly out, never
//!   a flash. A giant's, a fan's and a swarm's shots, a chain's links, a trap's and a shield's are their shots' and
//!   their balls' ([`super::shots`], [`super::balls`]).
//! - The banner names the special through its aim bar: a light plate with the words in ink and the fighter's colour
//!   on its outer edge, on its side's edge of the safe zone under the top bar, fading in and out over an eighth.

use bf_barfight::kit::{Form, Trick};
use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::world::StatusKind;
use bf_barfight::{Mark, Play, Side, Turn};
use bf_core::dmath;
use bf_core::rng::Generator;

use super::looks::{self, ICE, INK_COL, Pose};
use super::shots::{Settled, form_of, trick_of};
use super::{Draw, INK, balls, lengths, point_along, way_flown};
use crate::bold::{pale, px};
use crate::camera::V3;
use crate::config::{H, SAFE, W, ease, ss};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// A burn's scorch.
pub(crate) const SCORCH: V3 = [125.0, 88.0, 56.0];
/// A cover's fog.
const FOG: V3 = [218.0, 222.0, 232.0];
/// What a lights-out darkens the page toward.
const NIGHT: V3 = [12.0, 10.0, 20.0];
/// The banner's plate.
const PLATE: [u8; 3] = [252, 249, 241];
/// Where the banner's top stands, under the top bar and its beat dots.
const BANNER_Y: i32 = 172;
/// The widest the banner's words may run, in pixels.
const BANNER_ROOM: usize = 280;
/// The banner's room round its words, and the width of its colour edge, in pixels.
const BANNER_PAD: (i32, i32) = (10, 8);
const BANNER_EDGE: i32 = 5;

/// How a special's mark looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MarkKind {
    Burn,
    Crack,
    InkRing,
}

impl MarkKind {
    /// The mark a special of the form `form` leaves.
    fn of(form: Option<Form>) -> MarkKind {
        match form {
            Some(
                Form::TwoShots
                | Form::ThreeShots
                | Form::ManyShots
                | Form::Beam
                | Form::Wave
                | Form::EveryBall
                | Form::Fan,
            ) => MarkKind::Burn,
            Some(Form::Crash | Form::Giant) => MarkKind::Crack,
            _ => MarkKind::InkRing,
        }
    }
}

/// The marks specials left on the page by the picture's time, each coming in over an eighth, on the page as its steps
/// left it (`page`): a mark lies on the page as over paper, on bitten notes as on whole ones, and cover a later turn
/// wrote over it hides it ([`Settled::shows`]).
pub(crate) fn marks(img: &mut Rgb8, d: &Draw, page: &Settled) {
    let (m, p) = (d.m(), d.p);
    let eighth = d.bar() / 8.0;
    for (k, turn) in m.turns.iter().enumerate().take_while(|(_, turn)| turn.t_aim <= p) {
        let kind = MarkKind::of(form_of(turn));
        let mut under = Under { img, page, turn: k };
        for (j, mk) in turn.marks.iter().enumerate().filter(|(_, mk)| mk.t <= p) {
            let mut rng = Generator::from_seq(&[m.seed, 0x3A2C, u64::from(turn.n), j as u64]);
            mark(&mut under, d, mk, kind, &mut rng, ease((p - mk.t) / eighth));
        }
    }
}

/// The screen frame as the marks of the turn `turn` draw on it: each pixel takes as much of a mark as shows there
/// ([`Settled::shows`]).
struct Under<'a, 'm> {
    img: &'a mut Rgb8,
    page: &'a Settled<'m>,
    turn: usize,
}

impl px::Surface for Under<'_, '_> {
    fn size(&self) -> (usize, usize) {
        px::Surface::size(&*self.img)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let k = self.page.shows(x, y, self.turn);
        if k > 0.0 {
            self.img.mix(x, y, col, a * k);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let k = self.page.shows(x, y, self.turn);
        if k > 0.0 {
            self.img.add(x, y, col, a * k);
        }
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        let s = self.page.shows(x, y, self.turn);
        if s > 0.0 {
            self.img.dim(x, y, 1.0 - (1.0 - k) * s);
        }
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        let s = self.page.shows(x, y, self.turn);
        if s > 0.0 {
            self.img.grey(x, y, k * s);
        }
    }
}

/// The mark `mk` at strength `a`, its shape from `rng`.
fn mark<S: px::Surface + ?Sized>(img: &mut S, d: &Draw, mk: &Mark, kind: MarkKind, rng: &mut Generator, a: f64) {
    let (c, z) = (d.at(mk.x, mk.y), d.z());
    let r = mk.r * z;
    match kind {
        MarkKind::Burn => {
            for (k, strength) in [(1.0, 0.3), (0.55, 0.3)] {
                let blot: Vec<(f64, f64)> = (0..14)
                    .map(|i| {
                        let th = f64::from(i) * dmath::TAU / 14.0;
                        let rr = r * k * (0.72 + 0.33 * rng.random());
                        (c.0 + rr * dmath::cos(th), c.1 + rr * dmath::sin(th))
                    })
                    .collect();
                px::poly(img, &blot, SCORCH, strength * a);
            }
        }
        MarkKind::Crack => {
            px::disc(img, c, 0.16 * r, INK_COL, a);
            for k in 0..5 {
                let base = f64::from(k) * dmath::TAU / 5.0 + 0.8 * rng.random();
                let mut line = vec![c];
                for i in 1..=3 {
                    let rr = r * f64::from(i) / 3.0 * (0.85 + 0.3 * rng.random());
                    let th = base + (rng.random() - 0.5) * 0.5;
                    line.push((c.0 + rr * dmath::cos(th), c.1 + rr * dmath::sin(th)));
                }
                px::polyline(img, &line, (1.4 * z).max(1.0), INK_COL, a);
            }
        }
        MarkKind::InkRing => {
            let a0 = rng.random() * dmath::TAU;
            let w = (0.1 * r).clamp(1.2, 3.0);
            px::arc(img, c, r, w, a0, a0 + 0.88 * dmath::TAU, INK_COL, 0.85 * a);
            px::arc(
                img,
                c,
                0.93 * r,
                (0.5 * w).max(1.0),
                a0 + 0.6,
                a0 + 0.6 + 0.45 * dmath::TAU,
                INK_COL,
                0.5 * a,
            );
        }
    }
}

/// The turn `k`'s special's own sight at the picture's time, by its form (for a copy, the form it fired back).
pub(crate) fn sights(img: &mut Rgb8, d: &Draw, k: usize) {
    let turn = &d.m().turns[k];
    let col = d.color(turn.side);
    match form_of(turn) {
        Some(Form::Beam) => beam(img, d, k, col),
        Some(Form::Wave) => wave(img, d, turn, col),
        Some(Form::EveryBall) => drops(img, d, turn, col),
        Some(Form::Crash) => crash(img, d, turn, col),
        Some(Form::BigRing) => rings(img, d, turn, col),
        Some(Form::Freeze) => ice(img, d, turn),
        Some(Form::Cover) => fog(img, d, turn),
        _ => {}
    }
}

/// A beam: a thick line from where it leaves to its head, in the fighter's colour with an ink edge and a pale core,
/// fading over the turn's last eighth.
fn beam(img: &mut Rgb8, d: &Draw, k: usize, col: V3) {
    let turn = &d.m().turns[k];
    let (Some(trace), Some(&leaves)) = (turn.traces.first(), d.pic.scene.ways[k].first()) else {
        return;
    };
    let pts = &trace.path.pts;
    let along = lengths(pts);
    let Some(s) = way_flown(trace, &along, leaves, turn.t_one, d.bar(), d.p) else {
        return;
    };
    let a = ((turn.t_end - d.p) / (d.bar() / 8.0)).clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    // a beam flies straight: from its first point to its head
    let [hx, hy] = point_along(pts, &along, s);
    let (p0, p1) = (d.at(pts[0][0], pts[0][1]), d.at(hx, hy));
    let w = (12.0 * d.z()).max(4.0);
    looks::ink_line(img, p0, p1, w, col, a);
    px::line(img, p0, p1, w * 0.35, pale(col), a);
    looks::ink_disc(img, p1, w * 0.75, pale(col), a);
}

/// Where a front keyed at (time, x) is at `t`: straight between its keys, at its first before them and its last after.
fn front_at(keys: &[(f64, f64)], t: f64) -> f64 {
    let k = keys.partition_point(|&(kt, _)| kt <= t);
    match (k.checked_sub(1).map(|j| keys[j]), keys.get(k)) {
        (Some((t0, x0)), Some(&(t1, x1))) => x0 + (x1 - x0) * (t - t0) / (t1 - t0),
        (Some((_, x)), None) => x,
        (None, Some(&(_, x))) => x,
        (None, None) => f64::NAN,
    }
}

/// Mixes `col` into the screen row `y` from the screen x `x0` to `x1`, at strength `a`.
fn run(img: &mut Rgb8, y: usize, x0: f64, x1: f64, col: V3, a: f64) {
    let (lo, hi) = (x0.min(x1), x0.max(x1));
    let (xa, xb) = ((lo - 0.5).ceil().max(0.0), (hi - 0.5).floor().min(W as f64 - 1.0));
    if x0.is_nan() || x1.is_nan() || xa > xb {
        return;
    }
    for x in xa as i32..=xb as i32 {
        px::Surface::mix(img, x, y as i32, col, a);
    }
}

/// A wave: a band sweeping the enemy side from the middle line, its front reaching each ball it hits on its hit and the
/// page's far edge two eighths after the last, its front an ink line with a pale foam, all a little wavy; it fades
/// over the eighth after.
fn wave(img: &mut Rgb8, d: &Draw, turn: &Turn, col: V3) {
    let eighth = d.bar() / 8.0;
    let dir = if turn.side == Side::A { 1.0 } else { -1.0 };
    let mut keys = vec![(turn.t_one - eighth, PAGE_W / 2.0)];
    for h in turn.hits.iter().filter(|h| h.t >= turn.t_one) {
        let &(t0, x0) = keys.last().expect("a key");
        if h.t > t0 {
            keys.push((h.t, if dir > 0.0 { h.x.max(x0) } else { h.x.min(x0) }));
        }
    }
    let end = keys.last().expect("a key").0 + 2.0 * eighth;
    keys.push((end, if dir > 0.0 { PAGE_W } else { 0.0 }));
    let p = d.p;
    if p < keys[0].0 || p >= end + eighth {
        return;
    }
    let front = front_at(&keys, p);
    let a = 1.0 - ((p - end) / eighth).clamp(0.0, 1.0);
    let (z, phase) = (d.z(), p / d.bar() * dmath::TAU);
    for y in 0..H {
        let (_, py) = super::camera::to_page(d.view, 0.5, y as f64 + 0.5);
        if !(0.0..PAGE_H).contains(&py) {
            continue;
        }
        let f = front + 7.0 * dmath::sin(dmath::TAU * py / 52.0 + phase);
        let (sf, _) = d.at(f, py);
        let (sb, _) = d.at(f - dir * 44.0, py);
        run(img, y, sb, sf, col, 0.25 * a);
        let foam = sf - dir * 2.0 * z.max(1.0);
        run(img, y, foam - dir * 2.0, foam, pale(col), a);
        run(img, y, sf - dir * 2.0 * z.max(1.0), sf, INK_COL, a);
    }
}

/// Every ball: on each ball it hits, the fighter's glyph dropping from above over the two eighths before its hit, its
/// shadow growing on the ball.
fn drops(img: &mut Rgb8, d: &Draw, turn: &Turn, col: V3) {
    let look = d.pic.scene.looks[turn.side.index()];
    let (eighth, z) = (d.bar() / 8.0, d.z());
    for h in turn.hits.iter().filter(|h| h.t >= turn.t_one) {
        let u = (d.p - (h.t - 2.0 * eighth)) / (2.0 * eighth);
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let fall = 160.0 * (1.0 - u * u);
        px::disc(img, d.at(h.x, h.y), (3.0 + 7.0 * u) * z, INK_COL, 0.3 * u);
        let pose = Pose::at(d.at(h.x, h.y - fall), look.size * 1.3 * z);
        looks::draw_glyph(img, look.glyph, pose, col, 1.0);
    }
}

/// A crash: its spot (the middle of its splash, else the aim) marked with a cross through the aim bar; the fighter's
/// glyph, big, dropping onto it over the two eighths before the one, its shadow growing; then two rings of splash
/// going out to the splash's reach.
fn crash(img: &mut Rgb8, d: &Draw, turn: &Turn, col: V3) {
    let splash = (turn.marks.iter())
        .max_by(|a, b| a.r.total_cmp(&b.r))
        .map(|mk| (mk.x, mk.y, mk.r));
    let Some((x, y, reach)) = splash.or(turn.aim.as_ref().map(|aim| (aim.x, aim.y, aim.ring))) else {
        return;
    };
    let (p, z, eighth) = (d.p, d.z(), d.bar() / 8.0);
    let c = d.at(x, y);
    if turn.t_aim <= p && p < turn.t_one {
        let (k, w) = (9.0 * z, (2.4 * z).max(1.5));
        let a = ((p - turn.t_aim) / eighth).min(1.0);
        looks::ink_line(img, (c.0 - k, c.1 - k), (c.0 + k, c.1 + k), w, col, a);
        looks::ink_line(img, (c.0 - k, c.1 + k), (c.0 + k, c.1 - k), w, col, a);
    }
    let u = (p - (turn.t_one - 2.0 * eighth)) / (2.0 * eighth);
    if (0.0..1.0).contains(&u) {
        let look = d.pic.scene.looks[turn.side.index()];
        px::disc(img, c, (6.0 + 18.0 * u) * z, INK_COL, 0.3 * u);
        let pose = Pose::at(d.at(x, y - 240.0 * (1.0 - u * u)), look.size * 2.2 * z);
        looks::draw_glyph(img, look.glyph, pose, col, 1.0);
    }
    for q in 0..2 {
        let u = (p - turn.t_one - f64::from(q) * eighth) / (2.0 * eighth);
        if (0.0..1.0).contains(&u) {
            let rad = reach * (0.2 + 0.8 * ease(u)) * z;
            looks::ink_ring(img, c, rad, (5.0 * z * (1.0 - u)).max(1.5), col, 1.0 - u);
        }
    }
}

/// A big ring: three rings going out from where it landed to the ring it leaves, an eighth apart, each over a beat,
/// thinning and fading as they go.
fn rings(img: &mut Rgb8, d: &Draw, turn: &Turn, col: V3) {
    let Some(mk) = (turn.marks.iter()).max_by(|a, b| a.r.total_cmp(&b.r)) else {
        return;
    };
    let (z, eighth, beat) = (d.z(), d.bar() / 8.0, d.bar() / 4.0);
    let c = d.at(mk.x, mk.y);
    for q in 0..3 {
        let u = (d.p - mk.t - f64::from(q) * eighth) / beat;
        if (0.0..1.0).contains(&u) {
            let rad = mk.r * (0.15 + 0.85 * ease(u)) * z;
            looks::ink_ring(img, c, rad, (5.0 * z * (1.0 - u)).max(1.5), col, 1.0 - u);
        }
    }
}

/// A freeze: ice bursting off each ball it froze (standing, [`balls::on_page`]), eight shards flying out from the ball
/// as it is drawn over an eighth from when it froze.
fn ice(img: &mut Rgb8, d: &Draw, turn: &Turn) {
    let eighth = d.bar() / 8.0;
    let standing = balls::on_page(d);
    for st in turn.status.iter().filter(|st| st.what == StatusKind::Frozen) {
        let u = (d.p - st.t) / eighth;
        let Some(b) = standing
            .iter()
            .find(|b| b.ball == st.ball)
            .filter(|_| (0.0..1.0).contains(&u))
        else {
            continue;
        };
        let (c, r) = (d.at(b.at.0, b.at.1), b.r);
        for q in 0..8 {
            let a = f64::from(q) * dmath::TAU / 8.0 + 0.2;
            let (cos, sin) = (dmath::cos(a), dmath::sin(a));
            let (out, k) = (r * (1.0 + 0.9 * u), 0.25 * r * (1.0 - u) + 1.0);
            let tip = (c.0 + cos * (out + 2.0 * k), c.1 + sin * (out + 2.0 * k));
            let shard = [
                tip,
                (c.0 + cos * out - sin * k, c.1 + sin * out + cos * k),
                (c.0 + cos * out + sin * k, c.1 + sin * out - cos * k),
            ];
            looks::ink_poly(img, &shard, ICE, 1.0 - u);
        }
    }
}

/// A cover: a fog rolling over each wall it writes, from the eighth before the one through half the bar, in and out.
fn fog(img: &mut Rgb8, d: &Draw, turn: &Turn) {
    let (p, z, eighth) = (d.p, d.z(), d.bar() / 8.0);
    let (t0, t1) = (turn.t_one - eighth, turn.t_one + d.bar() / 2.0);
    if p < t0 || p >= t1 {
        return;
    }
    let env = ease((p - t0) / eighth).min(1.0 - ease((p - (t1 - 2.0 * eighth)) / (2.0 * eighth)));
    let drift = (p - t0) / (t1 - t0);
    for (j, w) in turn.writes.iter().enumerate() {
        let mut rng = Generator::from_seq(&[d.m().seed, 0xF06, u64::from(turn.n), j as u64]);
        for _ in 0..7 {
            let (ox, oy) = ((rng.random() * 2.0 - 1.0) * 30.0, (rng.random() * 2.0 - 1.0) * 26.0);
            let (rr, way) = (12.0 + 12.0 * rng.random(), rng.random() * 2.0 - 1.0);
            let c = d.at(w.piece.x + ox + 14.0 * way * drift, w.piece.y + oy - 6.0 * drift);
            px::disc(img, c, rr * z, FOG, 0.5 * env);
        }
    }
}

/// A lights-out: the page goes dark round its edges (and a little all over) while it fires, coming in over the aim
/// bar's first three beats and going out over three beats from the hit bar's third, never a flash.
pub(crate) fn dark(img: &mut Rgb8, d: &Draw) {
    let (m, p, beat) = (d.m(), d.p, d.bar() / 4.0);
    let mut k: f64 = 0.0;
    for turn in d.turns().map(|i| &m.turns[i]) {
        if trick_of(m, turn) != Some(Trick::LightsOut) {
            continue;
        }
        let rise = ease((p - turn.t_aim) / (3.0 * beat));
        let fall = ease((p - (turn.t_one + 2.0 * beat)) / (3.0 * beat));
        k = k.max(rise * (1.0 - fall));
    }
    if k <= 0.0 {
        return;
    }
    let (cx, cy) = (f64::from(SAFE.0 + SAFE.2) / 2.0, f64::from(SAFE.1 + SAFE.3) / 2.0);
    for y in 0..H {
        let ny = (y as f64 + 0.5 - cy) / 300.0;
        for x in 0..W {
            let nx = (x as f64 + 0.5 - cx) / 200.0;
            let v = ss(0.15, 1.3, nx * nx + ny * ny);
            px::Surface::mix(img, x as i32, y as i32, NIGHT, k * (0.25 + 0.55 * v));
        }
    }
}

/// The banner's words: the special's name (its curly apostrophe as the font's) on one line, or split at a space into
/// two, at the biggest of three and two font pixels a pixel that fits the room.
fn words(name: &str) -> (Vec<String>, u32) {
    let name = &name.replace('\u{2019}', "'");
    let wide = |s: &str, scale: u32| (s.chars().count() * font::ADV as usize).saturating_sub(1) * scale as usize;
    for scale in [3, 2] {
        if wide(name, scale) <= BANNER_ROOM {
            return (vec![name.to_string()], scale);
        }
        let split = (name.char_indices())
            .filter(|&(_, c)| c == ' ')
            .map(|(i, _)| (&name[..i], &name[i + 1..]))
            .min_by_key(|(a, b)| wide(a, scale).max(wide(b, scale)));
        if let Some((a, b)) = split.filter(|(a, b)| wide(a, scale).max(wide(b, scale)) <= BANNER_ROOM) {
            return (vec![a.to_string(), b.to_string()], scale);
        }
    }
    (vec![name.to_string()], 2)
}

/// Fills the screen box from (`x0`, `y0`) to one short of (`x1`, `y1`) with `col` at strength `a`.
fn fill(img: &mut Rgb8, [x0, y0, x1, y1]: [i32; 4], col: V3, a: f64) {
    for y in y0.max(0)..y1.min(H as i32) {
        for x in x0.max(0)..x1.min(W as i32) {
            px::Surface::mix(img, x, y, col, a);
        }
    }
}

/// The side banner naming the special whose aim bar it is, logged as a panel and its words as a label on it, as the
/// boxing HUD logs the words on its panels (a caption is a line of its own, which the safe-zone check names wherever
/// it lies over a panel).
pub(crate) fn banner(img: &mut Rgb8, log: &mut DrawLog, d: &Draw) {
    let (m, p) = (d.m(), d.p);
    let Some(turn) = m.turns.iter().find(|turn| turn.t_aim <= p && p < turn.t_one) else {
        return;
    };
    let Play::Special { name, .. } = &turn.play else {
        return;
    };
    let eighth = d.bar() / 8.0;
    let a = ease((p - turn.t_aim) / eighth).min(ease((turn.t_one - p) / eighth));
    if a <= 0.0 {
        return;
    }
    let (lines, scale) = words(name);
    let masks: Vec<Img<u8>> = lines.iter().map(|line| font::text_mask(line, scale)).collect();
    let n = masks.len() as i32;
    let text_w = masks.iter().map(|mk| mk.w as i32).max().unwrap_or(1);
    let (line_h, gap) = (7 * scale as i32, 2 * scale as i32);
    let text_h = line_h * n + gap * (n - 1);
    let (pad_x, pad_y) = BANNER_PAD;
    let (w, h) = (text_w + 2 * pad_x + BANNER_EDGE, text_h + 2 * pad_y);
    let y0 = BANNER_Y;
    let (x0, edge, tx0) = match turn.side {
        Side::A => (SAFE.0, SAFE.0 + 1, SAFE.0 + BANNER_EDGE + pad_x),
        Side::B => (SAFE.2 - w, SAFE.2 - 1 - BANNER_EDGE, SAFE.2 - w + pad_x),
    };
    let col = d.color(turn.side);
    fill(img, [x0, y0, x0 + w, y0 + h], INK_COL, a);
    fill(img, [x0 + 1, y0 + 1, x0 + w - 1, y0 + h - 1], looks::col(PLATE), a);
    fill(img, [edge, y0 + 1, edge + BANNER_EDGE, y0 + h - 1], col, a);
    for (i, mk) in masks.iter().enumerate() {
        let x = tx0 + (text_w - mk.w as i32) / 2;
        let y = y0 + pad_y + i as i32 * (line_h + gap);
        font::stamp(img, mk, x, y, INK, None, false, a);
    }
    log.note(x0, y0, x0 + w, y0 + h, Kind::Panel, "special banner");
    log.note(tx0, y0 + pad_y, tx0 + text_w, y0 + pad_y + text_h, Kind::Label, name);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every special's name fits its banner inside the safe zone: on one line or two, at two or three font pixels a
    /// pixel.
    #[test]
    fn every_banner_fits() {
        for k in bf_barfight::kit::KITS.iter() {
            for sp in &k.specials {
                let (lines, scale) = words(sp.name);
                assert!(lines.len() <= 2 && scale >= 2, "{}", sp.name);
                let wide = lines.iter().map(|l| font::text_mask(l, scale).w).max().unwrap_or(0);
                assert!(wide <= BANNER_ROOM, "{}: {wide}", sp.name);
                let plate = wide as i32 + 2 * BANNER_PAD.0 + BANNER_EDGE;
                assert!(plate <= SAFE.2 - SAFE.0, "{}", sp.name);
            }
        }
    }
}
