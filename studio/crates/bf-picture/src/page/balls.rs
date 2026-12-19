//! The balls on the page (design 5.1, 5.5, 6.2): each a glass ball the kit draws ([`glass`]: Boxing's ball with the
//! fighter's instrument in it) at its radius through the zoom, never under [`FLOOR_R`] pixels round (a wide view still
//! shows its instrument; ruling R66), floating over the page with its shadow under it ([`super::lit`]); the target
//! ring closing in on the aim, a cream ring of light with four ticks and a glow ([`ring`]); a pop (the ball's ring
//! shatters in eight shards over half a beat as a quarter rest inks in at its spot, [`pops`]; from then the rest stands
//! there in the cover's relief, [`super::relief`]); and what happened to a ball besides damage, while it lasts. The
//! kit's glass wears the ball's turn and two of its states: it glows while it shoots, from its aim to an eighth after
//! its one ([`shooting`]), and lights the page round it then ([`shooters`]); it is tinted ice blue while it is frozen,
//! until its skipped turn; and it sinks into the page while it is weakened, until it has shot. The rest are drawn on
//! it ([`marks`]): a dome while it is shielded, until a hit breaks it (its shards fly); the charge left on it, until it
//! goes off; and a sharp rising where it got HP back.

use bf_barfight::page::BALL_R;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side};
use bf_core::dmath;

use super::lit::{Emitter, HB, lifted};
use super::looks::{self, Glyph, INK_COL, PAPER_COL, Pose, WHITE_HOT, capsule, light_ring};
use super::{Draw, ring_of};
use crate::bold::{pale, px};
use crate::boxlook::{Ball, View};
use crate::camera::V3;
use crate::config::{W, ease, lerp};
use crate::img::{Img, Rgb8};
use crate::raster::Glow;

/// The least radius a ball is drawn at on the screen, in pixels (ruling R66): a view wide enough to show a ball smaller
/// still draws it this big, so its instrument reads. The engine's ball stays [`BALL_R`] whatever the view.
pub(crate) const FLOOR_R: f64 = 14.0;
/// A frozen ball's tint over its glass and rim, a multiplier a channel: ice blue.
const FROST: [f64; 3] = [0.78, 0.92, 1.15];
/// How far a weakened ball sinks into the page (Boxing's `sink`: drawn smaller and darker).
const SINK: f64 = 0.35;
/// A dome's shine.
const SHINE: V3 = [255.0, 252.0, 244.0];
/// How far the target ring starts out, past its closed size, as a share of it.
const RING_OPEN: f64 = 1.4;
/// A shooting ball's light on the page (look spike 2's): its reach (page units) and its strength, a share of its side's
/// colour over 255.
const SHOOTER: (f64, f64) = (50.0, 0.22);

/// What a ball is while a state lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// Frozen: it skips its next turn.
    Frozen,
    /// Under a dome.
    Shield,
    /// Damage is left on it, sitting on it as this glyph in that side's colour.
    Pending(Glyph, Side),
    /// Its next shot is weaker.
    Weakened,
}

/// A state of a ball from `t0` until `t1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    ball: usize,
    what: State,
    t0: f64,
    t1: f64,
}

/// The balls' lives as the record tells them: when each popped, and its states.
pub(crate) struct Lives {
    /// When each ball popped, if it did.
    pops: Vec<Option<f64>>,
    spans: Vec<Span>,
    /// When a dome broke, and on which ball.
    breaks: Vec<(f64, usize)>,
    /// When a ball got HP back, and which.
    heals: Vec<(f64, usize)>,
}

impl Lives {
    /// The balls' lives in the match `m`: each state from its status until the status that ends it (a thaw, a broken
    /// dome, a recovery; damage left on a ball until it goes off), or the ball's pop, or the end.
    pub(crate) fn new(m: &Match) -> Lives {
        let mut pops = vec![None; m.balls.len()];
        let (mut spans, mut breaks, mut heals) = (Vec::<Span>::new(), Vec::new(), Vec::new());
        let close = |spans: &mut Vec<Span>, ball: usize, what: State, t: f64| {
            if let Some(sp) = (spans.iter_mut().rev()).find(|sp| sp.ball == ball && sp.what == what && sp.t1 > t) {
                sp.t1 = t;
            }
        };
        for (k, turn) in m.turns.iter().enumerate() {
            for h in turn.hits.iter().filter(|h| h.popped) {
                pops[h.ball].get_or_insert(h.t);
            }
            let open = |what: State, ball: usize, t: f64| Span {
                ball,
                what,
                t0: t,
                t1: f64::INFINITY,
            };
            for st in &turn.status {
                let (b, t) = (st.ball, st.t);
                match st.what {
                    StatusKind::Frozen => spans.push(open(State::Frozen, b, t)),
                    StatusKind::Thawed => close(&mut spans, b, State::Frozen, t),
                    StatusKind::Shield => spans.push(open(State::Shield, b, t)),
                    StatusKind::ShieldBroken => {
                        close(&mut spans, b, State::Shield, t);
                        breaks.push((t, b));
                    }
                    StatusKind::Weakened => spans.push(open(State::Weakened, b, t)),
                    StatusKind::Recovered => close(&mut spans, b, State::Weakened, t),
                    StatusKind::Pending => {
                        // it goes off at a later turn's aim, as a hit of this turn's shot on the ball
                        let off = (m.turns[k + 1..].iter().flat_map(|later| &later.hits))
                            .find(|h| h.ball == b && h.from_turn == turn.n)
                            .map_or(f64::INFINITY, |h| h.t);
                        let what = State::Pending(pending_glyph(m, &turn.play, turn.side), turn.side);
                        spans.push(Span {
                            t1: off,
                            ..open(what, b, t)
                        });
                    }
                    StatusKind::Healed(_) => heals.push((t, b)),
                }
            }
        }
        for sp in &mut spans {
            if let Some(t) = pops[sp.ball] {
                sp.t1 = sp.t1.min(t);
            }
        }
        Lives {
            pops,
            spans,
            breaks,
            heals,
        }
    }

    /// When the ball popped, if it did.
    pub(crate) fn popped(&self, ball: usize) -> Option<f64> {
        self.pops.get(ball).copied().flatten()
    }
}

/// The radius a ball is drawn at on the screen through a view at the zoom `z`, in pixels: the engine's ball through the
/// zoom ([`BALL_R`] times `z`), never under [`FLOOR_R`].
pub(crate) fn drawn_r(z: f64) -> f64 {
    (BALL_R * z).max(FLOOR_R)
}

/// A ball standing on the page in a frame ([`on_page`]): which ball, its side, its page point and the radius it is
/// drawn at (pixels, [`drawn_r`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageBall {
    pub ball: usize,
    pub side: Side,
    pub at: (f64, f64),
    pub r: f64,
}

/// Every ball standing on the page at the frame's picture time, in ball order: on the page ([`super::cards::on_page`]:
/// landed from the line-up card, not yet flown back to it) and not popped. The one list the balls, their shadows
/// ([`super::lit::World`]), the sights and the mini-map read.
pub(crate) fn on_page(d: &Draw) -> Vec<PageBall> {
    let (p, r) = (d.p, drawn_r(d.z()));
    let lives = &d.pic.scene.lives;
    (d.m().balls.iter().enumerate())
        .filter(|&(i, _)| super::cards::on_page(d.pic, i, p) && lives.popped(i).is_none_or(|t| p < t))
        .map(|(i, b)| PageBall {
            ball: i,
            side: b.side,
            at: (b.x, b.y),
            r,
        })
        .collect()
}

/// What sits on a ball damage was left on: a trap's own thing where its words name one, else the shot's glyph (a sticky
/// shot's plunger, anchor, lacquer).
fn pending_glyph(m: &Match, play: &Play, side: Side) -> Glyph {
    let own = looks::shot_look(&m.names[side.index()]).glyph;
    match play {
        Play::Special { name, .. } => looks::trap_glyph(name).unwrap_or(own),
        _ => own,
    }
}

/// Stamps the RGBA sprite `s` with its middle pixel on the screen point `c`, mixing by its alpha times `k` (1: as it
/// is).
pub(crate) fn stamp(img: &mut Rgb8, s: &Img<u8>, c: (f64, f64), k: f64) {
    if !(c.0.is_finite() && c.1.is_finite()) || c.0.abs() > 1e6 || c.1.abs() > 1e6 {
        return;
    }
    let half = (s.w / 2) as i64;
    let (x0, y0) = (c.0.floor() as i64 - half, c.1.floor() as i64 - half);
    for sy in 0..s.h {
        let y = y0 + sy as i64;
        if y < 0 || y >= img.h as i64 {
            continue;
        }
        for sx in 0..s.w {
            let x = x0 + sx as i64;
            let src = s.px(sx, sy);
            if x < 0 || x >= W as i64 || src[3] == 0 {
                continue;
            }
            let a = if k >= 1.0 {
                u32::from(src[3])
            } else {
                (f64::from(src[3]) * k.max(0.0)).round() as u32
            };
            let dst = img.px_mut(x as usize, y as usize);
            for (d, &v) in dst.iter_mut().zip(&src[..3]) {
                *d = ((u32::from(v) * a + u32::from(*d) * (255 - a) + 127) / 255) as u8;
            }
        }
    }
}

/// The kit's glass ball for each ball standing on the page (`standing`, [`on_page`], in its order) through the kit's
/// view `view`: in its side's art, its middle [`HB`] over its page point, as big as the page draws it ([`drawn_r`]);
/// glowing while it shoots, from its turn's aim to an eighth after its one (in and out over a sixteenth); tinted
/// [`FROST`] while it is frozen and sunk [`SINK`] into the page while it is weakened (each coming in over an eighth,
/// as the states drawn on it do). It casts no shadow of the kit's (the lit page casts its own, close under it), and its
/// instrument turns with its place as Boxing's does.
pub(crate) fn glass(d: &Draw, standing: &[PageBall], view: &View) -> Vec<Ball> {
    let p = d.p;
    let eighth = d.bar() / 8.0;
    let lives = &d.pic.scene.lives;
    (standing.iter())
        .map(|b| {
            let (x, y) = b.at;
            let glow = shooting(d, b.ball);
            let state = |what: State| {
                (lives.spans.iter())
                    .filter(|sp| sp.ball == b.ball && sp.what == what && sp.t0 <= p && p < sp.t1)
                    .map(|sp| ease((p - sp.t0) / eighth))
                    .fold(0.0, f64::max)
            };
            let (frozen, weak) = (state(State::Frozen), state(State::Weakened));
            Ball {
                scale: b.r / (BALL_R * view.px_per_unit(x, y, HB)),
                glow,
                sink: SINK * weak,
                tint: (frozen > 0.0).then(|| FROST.map(|c| lerp(1.0, c, frozen))),
                shadow: false,
                contact: false,
                ..Ball::new(b.side.index(), (x, y, HB))
            }
        })
        .collect()
}

/// How much the ball `ball` glows as it shoots at the picture's time, 0 to 1: from its turn's aim to an eighth after
/// its one, coming in and going out over a sixteenth. The kit's glass wears it ([`glass`]), and the page's light round
/// the ball follows it ([`shooters`]).
pub(crate) fn shooting(d: &Draw, ball: usize) -> f64 {
    let (p, bar) = (d.p, d.bar());
    let (eighth, s16) = (bar / 8.0, bar / 16.0);
    (d.m().turns.iter())
        .filter(|turn| turn.ball == Some(ball))
        .map(|turn| {
            let (t0, t1) = (turn.t_aim, turn.t_one + eighth);
            if (t0..t1).contains(&p) {
                ease((p - t0) / s16).min(ease((t1 - p) / s16))
            } else {
                0.0
            }
        })
        .fold(0.0, f64::max)
}

/// The shooters' light on the page, added to `emitters`: each ball standing on the page (`standing`) while it shoots
/// ([`shooting`]), a light [`HB`] over its page point, its side's colour ([`lifted`]) over 255 times 0.22, reaching 50
/// units (look spike 2's), as much of it as the ball glows. At its own strength: [`super::lit::World::new`] makes it as
/// strong as the mood's `glow_k`. (The glow round the ball is the kit's, Boxing's.)
pub(crate) fn shooters(d: &Draw, standing: &[PageBall], emitters: &mut Vec<Emitter>) {
    for b in standing {
        let g = shooting(d, b.ball);
        if g > 0.0 {
            let col = lifted(d.color(b.side));
            emitters.push(Emitter {
                at: [b.at.0, b.at.1, HB],
                rgb: col.map(|c| c / 255.0 * SHOOTER.1 * g),
                r: SHOOTER.0,
            });
        }
    }
}

/// The balls popping at the picture's time, drawn on the page under the balls still standing: where one popped (and
/// stands on the page, [`super::cards::on_page`]), its ring's shards fly for half a beat as its rest inks in; from then
/// the relief stands the rest, as big as the page makes it.
pub(crate) fn pops(img: &mut Rgb8, d: &Draw) {
    let (m, p, z) = (d.m(), d.p, d.z());
    let lives = &d.pic.scene.lives;
    let half = d.bar() / 8.0;
    for (i, ball) in m.balls.iter().enumerate() {
        let Some(t) = lives
            .popped(i)
            .filter(|&t| p >= t && super::cards::on_page(d.pic, i, p))
        else {
            continue;
        };
        let u = (p - t) / half;
        if u < 1.0 {
            let c = d.at(ball.x, ball.y);
            rest(img, c, BALL_R * z, u);
            shards(img, c, drawn_r(z), d.color(ball.side), u);
        }
    }
}

/// A quarter rest inking in at a popped ball's spot `c` (its radius `r` on the screen), in ink at strength `a`.
fn rest(img: &mut Rgb8, c: (f64, f64), r: f64, a: f64) {
    looks::draw_glyph(img, Glyph::Rest, Pose::at(c, 0.8 * r), INK_COL, a);
}

/// A ring of radius `r` round `c` shattered: its eight shards flying out and turning as `u` runs from 0 to 1, in
/// `col` with an ink edge, fading.
fn shards(img: &mut Rgb8, c: (f64, f64), r: f64, col: V3, u: f64) {
    let w = (0.22 * r).max(2.0);
    let piece = dmath::TAU / 8.0;
    for k in 0..8 {
        let (a0, a1) = (f64::from(k) * piece + 0.08, f64::from(k + 1) * piece - 0.08);
        let mid = (a0 + a1) / 2.0;
        let turn = if k % 2 == 0 { 0.5 } else { -0.5 } * u;
        let out = 1.1 * r * u;
        let at = (c.0 + out * dmath::cos(mid), c.1 + out * dmath::sin(mid));
        looks::ink_arc(img, at, r - w / 2.0, w, a0 + turn, a1 + turn, col, 1.0 - u);
    }
}

/// What is drawn over the ball `i`'s glass at the picture's time, the ball at the screen point `c` (its radius `r` on
/// the screen): its dome while it is shielded, the charge left on it, its dome's shards as a hit breaks it, and a ring
/// and a sharp rising as it gets HP back. (Its glass wears its frost and its sink, [`glass`].)
pub(crate) fn marks(img: &mut Rgb8, d: &Draw, i: usize, c: (f64, f64), r: f64) {
    let (p, bar) = (d.p, d.bar());
    let eighth = bar / 8.0;
    let lives = &d.pic.scene.lives;
    let side = d.m().balls[i].side;
    let col = d.color(side);
    for sp in lives.spans.iter().filter(|sp| sp.ball == i && sp.t0 <= p && p < sp.t1) {
        let g = ease((p - sp.t0) / eighth);
        match sp.what {
            // the glass wears them
            State::Frozen | State::Weakened => {}
            State::Shield => {
                let dome = r * (1.0 + 0.32 * g);
                px::disc(img, c, dome, pale(col), 0.28);
                looks::ink_ring(img, c, dome, (0.08 * r).max(1.5), pale(col), 1.0);
                px::arc(img, c, dome * 0.8, (0.07 * r).max(1.0), 3.5, 4.5, SHINE, 0.8);
            }
            State::Pending(glyph, by) => {
                // the charge: a ring of ticks turning slowly round the ball, and the thing left sitting on it
                let turn = (p - sp.t0) / (2.0 * bar) * dmath::TAU;
                let ticks = d.color(by);
                for k in 0..8 {
                    let a = f64::from(k) * dmath::TAU / 8.0 + turn;
                    px::arc(img, c, r + 4.0, (0.08 * r).max(1.5), a, a + 0.35, ticks, g);
                }
                let wobble = 0.2 * dmath::sin((p - sp.t0) / bar * dmath::TAU);
                let pose = Pose {
                    turn: wobble,
                    ..Pose::at((c.0 + 0.6 * r, c.1 - 0.6 * r), 0.55 * r)
                };
                looks::draw_glyph(img, glyph, pose, ticks, g);
            }
        }
    }
    // a dome breaking: its shards
    for &(t, _) in lives.breaks.iter().filter(|&&(_, b)| b == i) {
        let u = (p - t) / eighth;
        if (0.0..1.0).contains(&u) {
            shards(img, c, r * 1.32, pale(col), u);
        }
    }
    // a heal: a ring going out and a sharp rising, over a beat
    for &(t, _) in lives.heals.iter().filter(|&&(_, b)| b == i) {
        let u = (p - t) / (bar / 4.0);
        if (0.0..1.0).contains(&u) {
            looks::ink_ring(img, c, r * (1.0 + 0.8 * u), (0.12 * r).max(2.0), pale(col), 1.0 - u);
            sharp(img, (c.0 + 0.75 * r, c.1 - 0.75 * r - 0.6 * r * u), 0.45 * r, 1.0 - u);
        }
    }
}

/// A sharp sign (raised: HP back) about `c`, `k` pixels from its middle to its top, in paper with an ink edge.
fn sharp(img: &mut Rgb8, c: (f64, f64), k: f64, a: f64) {
    let at = |x: f64, y: f64| (c.0 + x * k, c.1 + y * k);
    let w = (0.22 * k).max(1.0);
    for (p, q) in [
        (at(-0.3, -1.0), at(-0.3, 1.0)),
        (at(0.3, -1.1), at(0.3, 0.9)),
        (at(-0.8, -0.25), at(0.8, -0.5)),
        (at(-0.8, 0.45), at(0.8, 0.2)),
    ] {
        looks::ink_line(img, p, q, w, PAPER_COL, a);
    }
}

/// The turn `k`'s target ring at the picture's time, while it shows: its middle on the screen, its radius (pixels), how
/// far it has closed (0 to 1) and how much of it shows (0 to 1). As big as its shot's reach ([`ring_of`]), and as much
/// bigger as the floor draws a ball bigger than the zoom does ([`drawn_r`]), so it stays as far out round a drawn
/// ball; it closes in on the aim from 2.4 times its size through the aim bar, fading in over the first eighth, and
/// fades out over the eighth after the one.
fn ring_now(d: &Draw, k: usize) -> Option<((f64, f64), f64, f64, f64)> {
    let (m, p, z) = (d.m(), d.p, d.z());
    let turn = &m.turns[k];
    let [x, y, r] = ring_of(m, turn)?;
    let eighth = d.bar() / 8.0;
    let (t0, t1) = (turn.t_aim, turn.t_one);
    if p < t0 || p >= t1 + eighth {
        return None;
    }
    let u = ((p - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let a = ((p - t0) / eighth).min(1.0).min(1.0 - (p - t1).max(0.0) / eighth);
    let rad = (r * z + drawn_r(z) - BALL_R * z) * (1.0 + RING_OPEN * (1.0 - ease(u)));
    Some((d.at(x, y), rad, u, a))
}

/// The turn `k`'s target ring ([`ring_now`]) in light, added to `arr` (look spike 2's): a ring of light in the
/// shooter's colour ([`lifted`]) made cream, a thin white-hot ring in it, and four ticks round it in the colour made
/// paler, which turn an eighth of a turn as it closes.
pub(crate) fn ring(arr: &mut Img<f32>, d: &Draw, k: usize) {
    let Some((c, rad, u, a)) = ring_now(d, k) else {
        return;
    };
    let z = d.z();
    let col = lifted(d.color(d.m().turns[k].side));
    light_ring(arr, c, rad, (1.6 * z).max(1.1), col.map(|v| v * 0.55 + 40.0), 0.9 * a);
    light_ring(arr, c, rad, (0.6 * z).max(0.6), WHITE_HOT, 0.55 * a);
    for q in 0..4 {
        let ang = f64::from(q) * dmath::TAU / 4.0 + dmath::PI / 4.0 * u;
        let (cos, sin) = (dmath::cos(ang), dmath::sin(ang));
        let (r0, r1) = (rad + 3.0, rad + 3.0 + 7.0 * z);
        capsule(
            arr,
            (c.0 + cos * r0, c.1 + sin * r0),
            (c.0 + cos * r1, c.1 + sin * r1),
            (1.2 * z).max(0.8),
            col.map(|v| v * 0.6 + 60.0),
            0.8 * a,
        );
    }
}

/// The turn `k`'s target ring's glow, added to `glows` while it shows (look spike 2's): round its middle, 1.1 times
/// its radius, in the shooter's colour ([`lifted`]) at 0.1 of how much of it shows. At its own strength:
/// [`super::lit::World::new`] makes it as strong as the mood's `glow_k`.
pub(crate) fn ring_glow(d: &Draw, k: usize, glows: &mut Vec<Glow>) {
    if let Some((c, rad, _, a)) = ring_now(d, k) {
        glows.push(Glow {
            x: c.0,
            y: c.1,
            r: rad * 1.1,
            col: lifted(d.color(d.m().turns[k].side)),
            inten: 0.10 * a,
        });
    }
}
