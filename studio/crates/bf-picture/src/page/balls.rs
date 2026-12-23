//! The balls on the page (design 5.1, 5.5, 6.2): each a glass ball the kit draws ([`glass`]: Boxing's ball with the
//! fighter's instrument in it) at its radius through the zoom, never under [`FLOOR_R`] pixels round (a wide view still
//! shows its instrument; ruling R66), floating over the page with its shadow under it ([`super::lit`]); the target ring
//! closing in on the aim, a cream ring of light with four ticks and a glow ([`ring`]); a pop (a quarter rest inks in at
//! the ball's spot over half a beat, [`pops`], and from then stands there in the cover's relief, [`super::relief`]; the
//! ball's glass is [`super::shatter`]'s); and what happened to a ball besides damage, while it lasts. The kit's glass
//! wears the ball's turn and two of its states ([`glass`]): it glows while it shoots, from its aim to an eighth after
//! its one ([`shooting`]), as dim as a lights-out has the room ([`super::lit::lamp`]), and lights the page round it
//! then ([`shooters`]); it is tinted ice blue while it is frozen, until its skipped turn; and it sinks into the page
//! while it is weakened (drawn smaller and darker, under the floor even, ruling R76), until it has shot; each state
//! coming in over an eighth and going out over the eighth after it ends. The rest are drawn over it ([`states`]), solid
//! things as Boxing draws its own (crisp, lit from up on the left, with a dark edge so they read on glass and paper
//! alike) and light: a dome of glass while it is shielded, until a hit breaks it and its pieces fly; ice over its glass
//! and crystals of it round its rim while it is frozen; the charge left on it, its glyph standing on the ball and lit,
//! pulsing on the beat, until it goes off; and a ring going out and a sharp rising where it got HP back.

use bf_barfight::page::BALL_R;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side};
use bf_core::dmath;

use super::lit::{Emitter, HB, World, glass_lamp, hash2, lamp, lifted, vnoise};
use super::looks::{
    self, CRYSTAL, Glyph, ICE, INK_COL, Pose, WHITE_HOT, blend, capsule, light_posed, light_ring, shine,
};
use super::strike::Struck;
use super::{Draw, ring_of, specials};
use crate::bold::px;
use crate::boxlook::{Ball, View};
use crate::camera::V3;
use crate::config::{W, ease, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::raster::Glow;

/// The least radius a ball is drawn at on the screen, in pixels (ruling R66): a view wide enough to show a ball smaller
/// still draws it this big, so its instrument reads. The engine's ball stays [`BALL_R`] whatever the view.
pub(crate) const FLOOR_R: f64 = 14.0;
/// A frozen ball's tint over its glass and rim, a multiplier a channel: ice blue.
pub(crate) const FROST: [f64; 3] = [0.78, 0.92, 1.15];
/// How far a weakened ball sinks into the page (Boxing's `sink`: drawn smaller and darker), and how much of its radius
/// the kit takes off a ball sunk whole (Boxing's too).
pub(crate) const SINK: f64 = 0.35;
const SHRINK: f64 = 0.35;
/// How far out a dome stands round its ball, in the ball's drawn radii, and how deep the hoop it is drawn up by looks
/// next to its width ([`dome`]).
pub(crate) const DOME: f64 = 1.25;
const HOOP: f64 = 0.28;
/// The sheet of ice over a frozen ball's glass ([`frost`]).
const SHEET: V3 = [214.0, 238.0, 252.0];
/// A cluster of ice crystals on a frozen ball's rim, the biggest last (over the others): how far round from the
/// cluster's middle each stands (radians), how long it is next to the biggest and half its width at its foot (radii).
const CLUSTER: [(f64, f64, f64); 3] = [(-0.30, 0.55, 0.10), (0.32, 0.42, 0.09), (0.0, 1.0, 0.13)];
/// How far the target ring starts out, past its closed size, as a share of it.
const RING_OPEN: f64 = 1.4;
/// A shooting ball's light on the page (look spike 2's): its reach (page units) and its strength, a share of its side's
/// colour over 255.
const SHOOTER: (f64, f64) = (50.0, 0.22);
/// How much of the kit's glow a ball wears as it shoots ([`glass`]), and on the line-up card as its note sounds. The kit
/// glows as Boxing does, for a dark ring: over a lit page all of it would bleach a gold, a cream or a white side's glass
/// and take the instrument in it along (the TRUMPET's would keep a third of its contrast).
pub(crate) const GLOW: f64 = 0.45;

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

impl Span {
    /// How much of the state shows at the picture time `p`: coming in over the eighth (`eighth` long) from its start
    /// and going out over the eighth after its end, eased each way; none before it or from an eighth after it.
    fn shown(&self, p: f64, eighth: f64) -> f64 {
        if p < self.t0 || p >= self.t1 + eighth {
            return 0.0;
        }
        ease((p - self.t0) / eighth).min(ease((self.t1 + eighth - p) / eighth))
    }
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
                    StatusKind::ShieldGone => close(&mut spans, b, State::Shield, t),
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
                    StatusKind::Healed(_) | StatusKind::Returned(_) => heals.push((t, b)),
                    StatusKind::Shell => {}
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
/// drawn at (pixels, [`drawn_r`]); and how far a show lifts it off the page (in its radii: its shadow leaves it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageBall {
    pub ball: usize,
    pub side: Side,
    pub at: (f64, f64),
    pub r: f64,
    pub lift: f64,
}

/// Every ball standing on the page at the frame's picture time, in ball order: on the page ([`super::cards::on_page`]:
/// landed from the line-up card, not yet flown back to it) and not popped. The one list the balls, their shadows
/// ([`super::lit::World`]), and the sights read.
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
            lift: 0.0,
        })
        .collect()
}

/// The balls `standing` as the frame's shows pose them ([`super::strike::Pose`]): moved, lifted and scaled. (Their
/// squash, roll and white are the glass's, [`glass`], and [`super::strike::on_balls`].)
pub(crate) fn posed(mut standing: Vec<PageBall>, struck: &Struck) -> Vec<PageBall> {
    if struck.poses.is_empty() {
        return standing;
    }
    for b in &mut standing {
        if let Some(pose) = struck.pose(b.ball) {
            b.at = (b.at.0 + pose.off.0 * struck.u, b.at.1 + pose.off.1 * struck.u);
            b.r *= pose.size.clamp(0.1, 3.0) * super::strike::grow(super::strike::MID + pose.lift);
            b.lift = pose.lift.max(0.0);
        }
    }
    standing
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

/// The kit's glass ball for each ball standing on the page of the world `w` (`standing`, [`on_page`], in its order)
/// through the kit's view `view`: in its side's art, its middle [`HB`] over its page point, as big as the page draws it
/// ([`drawn_r`]); glowing ([`GLOW`]) while it shoots, from its turn's aim to an eighth after its one (in and out over a
/// sixteenth), as dim as a lights-out has the room ([`World::dim`]: the kit files the glass's glow in its own post
/// chain, so it is dimmed here); tinted [`FROST`] while it is frozen and sunk [`SINK`] into the page while it is
/// weakened (shrunk by 0.35 of that, so under the floor even, ruling R76), each coming in over the eighth from its
/// status and going out over the eighth after the status that ends it ([`Span::shown`]). It casts no shadow of the
/// kit's (the lit page casts its own, close under it), and its instrument turns with its place as Boxing's does.
pub(crate) fn glass(w: &World, standing: &[PageBall], view: &View) -> Vec<Ball> {
    let (d, room) = (w.d, lamp(w.dim));
    (standing.iter())
        .map(|b| {
            let (x, y) = b.at;
            let glow = GLOW * shooting(d, b.ball) * room;
            let pose = w.struck.pose(b.ball);
            let squash = pose.filter(|p| p.squash != 0.0).map(|p| squashed(p.squash, p.way));
            // (the kit squashes a ball about its bottom: it is set as much lower as keeps its middle in place)
            let y = squash.map_or(y, |(_, sy)| y - b.r / d.z() * (1.0 - sy));
            let (frozen, weak) = (wears(d, b.ball, State::Frozen), wears(d, b.ball, State::Weakened));
            Ball {
                scale: b.r / (BALL_R * view.px_per_unit(x, y, HB)),
                glow: pose.map_or(glow, |p| glow.max(p.glow * room)),
                roll: pose.map_or(0.0, |p| p.roll),
                squash,
                sink: SINK * weak,
                tint: (frozen > 0.0).then(|| FROST.map(|c| lerp(1.0, c, frozen))),
                shadow: false,
                contact: false,
                ..Ball::new(b.side.index(), (x, y, HB))
            }
        })
        .collect()
}

/// How much as wide and as high as itself a ball is that is stretched by `k` of its size along the angle `way` (squashed
/// for `k` under 0) and as much thinner across it: the kit squashes only across and down the screen, so a slanted one is
/// shared out between the two.
fn squashed(k: f64, way: f64) -> (f64, f64) {
    let (c, s) = (dmath::cos(way), dmath::sin(way));
    let (on, across) = (1.0 + k, 1.0 - 0.6 * k);
    let along = |c2: f64| (on * c2 + across * (1.0 - c2)).clamp(0.4, 1.8);
    (along(c * c), along(s * s))
}

/// How much of the state `what` the ball `ball` is in at the picture's time, 0 to 1 ([`Span::shown`]).
fn wears(d: &Draw, ball: usize, what: State) -> f64 {
    (d.pic.scene.lives.spans.iter())
        .filter(|sp| sp.ball == ball && sp.what == what)
        .map(|sp| sp.shown(d.p, d.bar() / 8.0))
        .fold(0.0, f64::max)
}

/// The radius the kit draws the glass of the ball `b` at, standing on the page (pixels): its own, less what it loses as
/// it sinks while it is weakened ([`glass`]).
pub(crate) fn glass_r(d: &Draw, b: &PageBall) -> f64 {
    b.r * (1.0 - SHRINK * SINK * wears(d, b.ball, State::Weakened))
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
/// units (look spike 2's), as much of it as the ball glows, as dim as a lights-out has the room (`dim`, [`World::dim`];
/// as its glass's glow, [`glass`]). At its own strength: [`super::lit::World::new`] makes it as strong as the mood's
/// `glow_k`. (The glow round the ball is the kit's, Boxing's.)
pub(crate) fn shooters(d: &Draw, standing: &[PageBall], dim: f64, emitters: &mut Vec<Emitter>) {
    let room = lamp(dim);
    for b in standing {
        let g = shooting(d, b.ball) * room;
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
/// stands on the page, [`super::cards::on_page`]), its rest inks in over half a beat; from then the relief stands the
/// rest, as big as the page makes it. (Its glass is [`super::shatter`]'s.)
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
        }
    }
}

/// A quarter rest inking in at a popped ball's spot `c` (its radius `r` on the screen), in ink at strength `a`.
fn rest(img: &mut Rgb8, c: (f64, f64), r: f64, a: f64) {
    looks::draw_glyph(img, Glyph::Rest, Pose::at(c, 0.8 * r), INK_COL, a);
}

/// What the balls `standing` on the page of the world `w` wear over the kit's glass at the picture's time, drawn over
/// `arr`: while a ball is shielded, its glass dome ([`dome`]), until a hit breaks it, then the dome's shards flying for
/// an eighth ([`dome_shards`]); while it is frozen, the ice on it ([`frost`]); while damage is left on it, the charge
/// ([`charge`]), until it goes off; and for a beat after it gets HP back a ring going out and a sharp rising
/// ([`sharp`]). Each state comes in over the eighth from its status and goes out over the eighth after it ends
/// ([`Span::shown`]), but a dome, which stands whole from its status (its special's sight has put it up by then,
/// [`super::specials::sights`]) and which its shards end. (Its glass wears its frost tint and its sink, [`glass`]; what
/// is drawn here fits the glass as it is drawn, smaller while it is sunk.) What is solid of it is as lit in a
/// lights-out as the balls are ([`glass_lamp`]); its light shines on.
pub(crate) fn states(arr: &mut Img<f32>, w: &World, standing: &[PageBall]) {
    let (d, room) = (w.d, glass_lamp(w.dim));
    let (p, bar) = (d.p, d.bar());
    let eighth = bar / 8.0;
    let lives = &d.pic.scene.lives;
    for b in standing {
        let c = d.at(b.at.0, b.at.1);
        let r = glass_r(d, b);
        let col = lifted(d.color(b.side));
        let old = |t0: f64| !w.struck.wears(b.ball, t0);
        for sp in lives.spans.iter().filter(|sp| sp.ball == b.ball && old(sp.t0)) {
            let g = match sp.what {
                State::Shield if sp.t0 <= p && p < sp.t1 => 1.0,
                State::Shield => 0.0,
                _ => sp.shown(p, eighth),
            };
            if g <= 0.0 {
                continue;
            }
            match sp.what {
                // the glass wears it
                State::Weakened => {}
                State::Frozen => frost(arr, c, r, g, room, d.m().seed ^ b.ball as u64),
                State::Shield => dome(arr, c, r, col, 1.0, room),
                State::Pending(glyph, by) => {
                    let pose = Pose {
                        turn: 0.2 * dmath::sin((p - sp.t0) / bar * dmath::TAU),
                        ..Pose::at((c.0 + 0.6 * r, c.1 - 0.6 * r), 0.6 * r)
                    };
                    let turns = (p - sp.t0) / (2.0 * bar);
                    let beat = specials::pulse(d);
                    charge(arr, (c, r), turns, glyph, pose, lifted(d.color(by)), g, room, beat);
                }
            }
        }
        // (a dome a show draws breaks as the show has it)
        let shown = |t: f64| {
            lives
                .spans
                .iter()
                .any(|sp| sp.ball == b.ball && sp.t1 == t && !old(sp.t0))
        };
        for &(t, _) in lives.breaks.iter().filter(|&&(t, i)| i == b.ball && !shown(t)) {
            let u = (p - t) / eighth;
            if (0.0..1.0).contains(&u) {
                dome_shards(arr, c, DOME * r, col, room, u, d.m().seed ^ b.ball as u64);
            }
        }
        for &(t, _) in lives.heals.iter().filter(|&&(t, i)| i == b.ball && old(t)) {
            let u = (p - t) / (bar / 4.0);
            if (0.0..1.0).contains(&u) {
                light_ring(
                    arr,
                    c,
                    r * (1.0 + 0.8 * u),
                    (0.1 * r).max(1.0),
                    glassy(col),
                    0.8 * (1.0 - u),
                );
                sharp(
                    arr,
                    (c.0 + 0.75 * r, c.1 - 0.75 * r - 0.6 * r * u),
                    0.45 * r,
                    glassy(col),
                    1.0 - u,
                );
            }
        }
    }
}

/// A side's colour `col` as glass's light: made pale.
pub(crate) fn glassy(col: V3) -> V3 {
    col.map(|v| v * 0.45 + 140.0)
}

/// Light along the arc round `c` at the radius `rad` from the angle `a0` to `a1` (radians clockwise from the right):
/// its chords about 6 pixels long (off the arc by a third of a pixel at most from a radius of 15 up), capsules `w`
/// pixels round in `col` at strength `k`.
pub(crate) fn light_arc(arr: &mut Img<f32>, c: (f64, f64), rad: f64, (a0, a1): (f64, f64), w: f64, col: V3, k: f64) {
    let n = ((a1 - a0).abs() * rad / 6.0).ceil().clamp(1.0, 48.0) as u32;
    let at = |a: f64| (c.0 + rad * dmath::cos(a), c.1 + rad * dmath::sin(a));
    for q in 0..n {
        let (f0, f1) = (f64::from(q) / f64::from(n), f64::from(q + 1) / f64::from(n));
        capsule(arr, at(a0 + (a1 - a0) * f0), at(a0 + (a1 - a0) * f1), w, col, k);
    }
}

/// A glass dome over a ball `r` pixels round at the screen point `c`, drawn as Boxing draws its glass and seen through:
/// the glass, in the side's colour `col`, clear over the ball and thick toward the dome's rim at [`DOME`] radii, lit
/// from up on the left, darker at its foot; a dark edge just outside the rim, so it reads on the paper; the rim in
/// light, the colour made pale ([`glassy`]), brightest toward the lamp; and inside it a highlight, a crescent of white
/// up on the left and a fainter one across from it. The glass is as lit as `room` says. It stands as far up as `up`
/// says, from nothing at 0 to whole at 1 (a shield's sight, [`super::specials::sights`], puts it up): from the ball's
/// foot to a hoop of light round the ball, the edge it is drawn up by, bright before the ball and faint behind it.
pub(crate) fn dome(arr: &mut Img<f32>, c: (f64, f64), r: f64, col: V3, up: f64, room: f64) {
    if up <= 0.0 {
        return;
    }
    let rad = DOME * r;
    let glass = col.map(|v| (0.8 * v + 0.2 * 255.0) * room);
    let (rim, high) = ((0.05 * r).max(0.9), (0.07 * r).max(1.0));
    let reach = rad + 3.0 * rim + 1.0;
    // the hoop: how far below the middle it is, and half as wide and as deep as it looks
    let edge = reach * (1.0 - 2.0 * up);
    let wide = (rad * rad - edge * edge).max(0.0).sqrt();
    let deep = HOOP * wide;
    looks::around(arr, c, reach, |px, (dx, dy), d| {
        // the glass stands up to the hoop's near half
        let bow = deep * (1.0 - (dx / wide.max(1e-9)) * (dx / wide.max(1e-9))).max(0.0).sqrt();
        let g = if up < 1.0 {
            (dy - edge - bow + 0.5).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if g <= 0.0 {
            return;
        }
        let (u, out) = ((d / rad).min(1.0), d - rad);
        let lit = (0.5 - 0.35 * dx / rad - 0.6 * dy / rad).clamp(0.0, 1.0);
        let thick = 0.65 * (0.12 + 0.88 * u * u * u * u * u) * (0.5 - out).clamp(0.0, 1.0);
        blend(px, glass.map(|v| v * (0.5 + 0.5 * lit)), thick * g);
        blend(px, INK_COL, 0.55 * (1.0 - (out - 1.0).abs() / 1.1).max(0.0) * g);
        // how much the point lies toward the light from the middle, -1 to 1
        let way = if d > 0.0 { (-0.6 * dx - 0.8 * dy) / d } else { 0.0 };
        let (to, off) = (way.max(0.0), (-way).max(0.0));
        let k = 0.95 * (0.5 + 0.5 * to + 0.25 * off * off);
        let across = (out + 0.4) / rim;
        shine(px, glassy(col), k * dmath::exp(-across * across) * g);
        let across = (d - 0.87 * rad) / high;
        let k = ((way - 0.7) / 0.3).max(0.0) + 0.35 * ((-way - 0.89) / 0.11).max(0.0);
        shine(px, WHITE_HOT, k * dmath::exp(-across * across) * g);
    });
    if deep > 0.5 {
        let (c, w) = ((c.0, c.1 + edge), 2.0 * rim);
        looks::around(arr, c, wide + 3.0 * w, |px, (dx, dy), _| {
            // how far the pixel is from the hoop, an ellipse: near it, its equation over how steeply that rises
            let (u, v) = (dx / wide, dy / deep);
            let steep = 2.0 * dmath::hypot(u / wide, v / deep);
            let off = (u * u + v * v - 1.0) / steep.max(1e-9);
            let k = if dy >= 0.0 { 0.8 } else { 0.25 };
            shine(px, glassy(col), k * dmath::exp(-(off / w) * (off / w)));
            shine(px, WHITE_HOT, k * dmath::exp(-(off / (0.35 * w)) * (off / (0.35 * w))));
        });
    }
}

/// A dome `rad` pixels round at `c` broken (its own way, by `seed`): eight pieces of its glass flying out and turning
/// as `u` runs from 0 to 1, fading. Each is a curved piece of the dome's rim, no two alike, drawn as the dome is
/// ([`dome`]): the side's colour `col` made pale and seen through, as lit as `room` says, with a dark edge, and light
/// along the side that was the rim.
fn dome_shards(arr: &mut Img<f32>, c: (f64, f64), rad: f64, col: V3, room: f64, u: f64, seed: u64) {
    let (glass, k) = (glassy(col).map(|v| v * room), 1.0 - u);
    let gone = u * (2.0 - u);
    let piece = dmath::TAU / 8.0;
    for q in 0..8_i64 {
        let h = |j: i64| hash2(q, j, seed);
        let mid = (q as f64 + 0.5 + 0.3 * (h(0) - 0.5)) * piece;
        let half = (0.34 + 0.14 * h(1)) * piece;
        let (out, turn) = (rad * (0.7 + 0.7 * h(2)) * gone, 2.6 * (h(3) - 0.5) * gone);
        // a point of the dome, `a` round it from the piece's middle and `rho` of the way out, once the piece has flown
        let (sin, cos) = (dmath::sin(mid), dmath::cos(mid));
        let (st, ct) = (dmath::sin(turn), dmath::cos(turn));
        let at = |a: f64, rho: f64| {
            let (x, y) = (rho * dmath::cos(a) - 0.85, rho * dmath::sin(a));
            let (x, y) = ((x * ct - y * st + 0.85) * rad + out, (x * st + y * ct) * rad);
            (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
        };
        let rim = [at(-half, 1.0), at(0.0, 1.0), at(half, 1.0)];
        let shape = [
            rim[0],
            rim[1],
            rim[2],
            at(0.5 * half, 0.62 + 0.15 * h(4)),
            at(-0.6 * half, 0.72 + 0.1 * h(5)),
        ];
        let edge = [shape[0], shape[1], shape[2], shape[3], shape[4], shape[0]];
        px::polyline(arr, &edge, 1.8, INK_COL, 0.7 * k);
        px::poly(arr, &shape, glass, 0.75 * k);
        for (p, q) in [(rim[0], rim[1]), (rim[1], rim[2])] {
            capsule(arr, p, q, 0.6, WHITE_HOT, 0.8 * k);
        }
    }
}

/// The ice on a frozen ball `r` pixels round at `c`, as much of it as `g`, its own by `seed`, as lit as `room` says: a
/// sheet of ice over the glass, thin in the middle, where the fighter still shows, and thick and uneven toward the rim;
/// needles of frost growing over it in from the rim, barbed; three clusters of crystals ([`looks::crystal`]) standing
/// out of the rim, which grow as the ice comes; and the rim in ice light.
fn frost(arr: &mut Img<f32>, c: (f64, f64), r: f64, g: f64, room: f64, seed: u64) {
    let sheet = SHEET.map(|v| v * room);
    let white = CRYSTAL[0].map(|v| v * room);
    let cell = 0.16 * r;
    looks::around(arr, c, r + 0.5, |px, (dx, dy), d| {
        let n = vnoise(dx / cell + 64.0, dy / cell + 64.0, seed);
        let thick = 0.1 + 0.62 * ss(0.4, 1.0, d / r + 0.5 * (n - 0.5));
        blend(px, sheet, thick * (r + 0.5 - d).min(1.0) * g);
    });
    for q in 0..6 {
        let a = (q as f64 + 0.5 * hash2(q, 0, seed)) * dmath::TAU / 6.0 + 0.3;
        let long = 0.42 * (0.7 + 0.5 * hash2(q, 1, seed));
        let (cos, sin) = (dmath::cos(a), dmath::sin(a));
        // a point `rho` radii out toward the needle, `off` to its side
        let at = |rho: f64, off: f64| (c.0 + (cos * rho - sin * off) * r, c.1 + (sin * rho + cos * off) * r);
        looks::streak(arr, (at(1.0, 0.0), at(1.0 - long, 0.0)), 0.035 * r, 0.4, white, 0.8 * g);
        for f in [0.35, 0.65] {
            let (rho, barb) = (1.0 - long * f, 0.5 * long * (1.0 - f) + 0.06);
            for side in [-1.0, 1.0] {
                let barb = (at(rho, 0.0), at(rho - 0.6 * barb, side * barb));
                looks::streak(arr, barb, 0.025 * r, 0.4, white, 0.65 * g);
            }
        }
    }
    light_ring(arr, c, r, (0.06 * r).max(0.8), ICE, 0.35 * g);
    for q in 0..3 {
        let a0 = (q as f64 + 0.35 * hash2(q, 2, seed)) * dmath::TAU / 3.0 + 0.8;
        for (j, (off, long, half)) in CLUSTER.into_iter().enumerate() {
            let a = a0 + off;
            // the outer ones lean away
            let lean = a + 0.35 * off;
            let foot = (c.0 + 0.93 * r * dmath::cos(a), c.1 + 0.93 * r * dmath::sin(a));
            let long = (0.07 + 0.46 * long * (0.85 + 0.3 * hash2(q, 3 + j as i64, seed))) * r * g;
            let way = (dmath::cos(lean), dmath::sin(lean));
            looks::crystal(arr, foot, way, (long, half * r), room, (3.0 * g).min(1.0));
        }
    }
}

/// The charge left on a ball (its middle and its radius on the screen, `ball`), as much of it as `g`: eight ticks of
/// light in the colour `col` of the side that left it, turning round the ball (`turns` of a turn so far); and the thing
/// left on it, its `glyph` posed as `pose` says, solid in the colour with an ink edge, so it reads on the glass and the
/// paper alike, as lit as `room` says, and glowing, its light pulsing on the beat (`beat`, 0 to 1: how far up its pulse
/// is).
#[allow(clippy::too_many_arguments)] // a charge's own numbers
fn charge(
    arr: &mut Img<f32>,
    (c, r): ((f64, f64), f64),
    turns: f64,
    glyph: Glyph,
    pose: Pose,
    col: V3,
    g: f64,
    room: f64,
    beat: f64,
) {
    let rad = r + 4.0;
    for q in 0..8 {
        let a = f64::from(q) * dmath::TAU / 8.0 + turns * dmath::TAU;
        light_arc(
            arr,
            c,
            rad,
            (a, a + 0.35),
            (0.05 * r).max(0.7),
            col,
            (0.4 + 0.3 * beat) * g,
        );
    }
    looks::draw_glyph(arr, glyph, pose, col.map(|v| v * room), g);
    light_posed(arr, glyph, pose, col, (0.15 + 0.7 * beat) * g);
}

/// A sharp sign (raised: HP back) about `c`, `k` pixels from its middle to its top, in light: the colour `col` with a
/// white-hot core, at strength `a`.
fn sharp(arr: &mut Img<f32>, c: (f64, f64), k: f64, col: V3, a: f64) {
    let at = |x: f64, y: f64| (c.0 + x * k, c.1 + y * k);
    let w = (0.12 * k).max(0.7);
    for (p, q) in [
        (at(-0.3, -1.0), at(-0.3, 1.0)),
        (at(0.3, -1.1), at(0.3, 0.9)),
        (at(-0.8, -0.25), at(0.8, -0.5)),
        (at(-0.8, 0.45), at(0.8, 0.2)),
    ] {
        capsule(arr, p, q, w, col, 0.8 * a);
        capsule(arr, p, q, 0.4 * w, WHITE_HOT, 0.8 * a);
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
