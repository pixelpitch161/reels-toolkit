//! How every ball stands in a frame ([`Stance`], one [`stance`] a ball): the one sum that all that is drawn of a ball
//! reads, its glass, its shadow, its mat's band, what it wears, the rings round it, how it breaks. Nobody on the page
//! stands still like a counter (the better version, r02 3.6): a ball breathes on the beat, leans back to shoot, lets go
//! and kicks back, flinches before a blow, is knocked by it, starts when a mate is hit, hops when its side has landed
//! one, and hops when it is called to shoot next. A ball never leaves its place in the game: whatever moves it springs
//! back within a beat.
//!
//! What a fighter's show and the shared blow do to a ball comes in through [`Struck::pose`] and adds up with it; a show
//! that moves its shooter itself has it to itself.

use bf_barfight::world::StatusKind;
use bf_barfight::{Play, Turn, flight};
use bf_core::dmath;

use super::balls::{self, PageBall, Took, drawn_r};
use super::spares;
use super::strike::geom::{P, PI, TAU, angle, bump, len, rnd};
use super::strike::signs::GOING;
use super::strike::{MID, Pose, Struck, grow};
use super::{Draw, Leaves};
use crate::config::ss;

/// How a ball stands: where it is next to its place and how its glass and its drink are. Lengths are in balls (1 is the
/// radius the balls are drawn with).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stance {
    /// How far it stands from its place, how far it is off the page, and its size, a share of its own.
    pub off: P,
    pub lift: f64,
    pub size: f64,
    /// Pressed (below 0) or stretched (above 0) along the angle `way`, as a share.
    pub squash: f64,
    pub way: f64,
    /// How far its instrument is turned, radians.
    pub turn: f64,
    /// How far its drink's surface leans, how high its waves go and how many bubbles are in it.
    pub tilt: f64,
    pub wave: f64,
    pub bubbles: f64,
    /// How white a blow has it, 0 to 1.
    pub white: f64,
    /// How white its mat's band is: the ball is called.
    pub lit: f64,
}

impl Stance {
    /// As it stands when nothing happens to it.
    pub(crate) const REST: Stance = Stance {
        off: (0.0, 0.0),
        lift: 0.0,
        size: 1.0,
        squash: 0.0,
        way: 0.0,
        turn: 0.0,
        tilt: 0.0,
        wave: 0.6,
        bubbles: 3.0,
        white: 0.0,
        lit: 0.0,
    };

    /// How long its glass is along the angle [`Stance::way`] and across it, shares of its radius: what is pressed one way
    /// bulges the other.
    pub(crate) fn sides(&self) -> (f64, f64) {
        (
            (1.0 + self.squash).clamp(0.5, 1.6),
            (1.0 - 0.55 * self.squash).clamp(0.6, 1.4),
        )
    }

    /// `k` balls farther along the angle `way`.
    fn go(&mut self, way: f64, k: f64) {
        self.off.0 += k * dmath::cos(way);
        self.off.1 += k * dmath::sin(way);
    }

    /// `k` balls up: toward the lens, and a little up the page, so it reads as a hop from above too.
    fn hop(&mut self, k: f64) {
        self.off.1 -= 0.7 * k;
        self.lift += 0.6 * k;
    }

    /// Pressed or stretched by `k` along `way`: the stronger of two counts.
    fn press(&mut self, way: f64, k: f64) {
        if k.abs() > self.squash.abs() {
            (self.squash, self.way) = (k, way);
        }
    }

    /// The pose `p` of a show or of the shared blow on it.
    fn add(&mut self, p: &Pose) {
        self.off = (self.off.0 + p.off.0, self.off.1 + p.off.1);
        self.lift += p.lift;
        self.size *= p.size;
        self.press(p.way, p.squash);
        self.turn += p.roll.to_radians();
        self.white = self.white.max(p.white);
    }
}

/// How far a shooter leans back from the shot, in balls, how flat it is pressed and how far its instrument leans
/// (radians) by the time it lets go; and how far it is thrown back then.
const LEAN: (f64, f64, f64) = (0.19, 0.12, 0.30);
const KICK: f64 = 0.27;
/// How high a side hops that has landed one: the ball that shot, its second smaller hop, its mates.
const CHEER: (f64, f64, f64) = (0.35, 0.19, 0.23);
/// How long a hop takes, seconds.
const HOP_S: f64 = 0.32;
/// How far the struck ball's mates start.
const START: f64 = 0.19;
/// A ball that a note has saved from the shot meant for it (in a record of the old rules) hops: so long after, seconds,
/// so high, for so long.
const PHEW: (f64, f64, f64) = (0.20, 0.25, 0.26);
/// How long before a blow a ball stands still, seconds, how long it takes to come to rest after it, and how far it
/// draws back from it just before.
const STILL: (f64, f64) = (0.12, 0.7);
const FLINCH: (f64, f64) = (0.058, 0.05);

/// A hop `h` high begun `t` seconds ago that takes `long` seconds.
fn hop(t: f64, h: f64, long: f64) -> f64 {
    if (0.0..long).contains(&t) {
        h * bump(t / long)
    } else {
        0.0
    }
}

/// A swing begun `t` seconds ago that dies out in about `life` seconds, `period` seconds a swing: 1 at its start.
fn swing(t: f64, life: f64, period: f64) -> f64 {
    if t < 0.0 {
        0.0
    } else {
        dmath::exp(-t / life) * dmath::cos(TAU * t / period)
    }
}

/// Every ball standing on the page in the frame `d`, which the video has at its time `now`, in ball order, and how it
/// stands, the shows' poses in `struck` on it.
pub(crate) fn stand(d: &Draw, now: f64, struck: &Struck) -> (Vec<PageBall>, Vec<Stance>) {
    let u = drawn_r(d.z()) / d.z();
    (balls::on_page(d, now).into_iter())
        .map(|b| {
            let s = stance(d, now, struck, b.ball);
            let at = (b.at.0 + s.off.0 * u, b.at.1 + s.off.1 * u);
            let r = b.r * s.size.clamp(0.1, 3.0) * grow(MID + s.lift);
            let lift = s.lift.max(0.0);
            (PageBall { at, r, lift, ..b }, s)
        })
        .unzip()
}

/// How the ball `ball` stands in the frame `d`, which the video has at its time `now`.
pub(crate) fn stance(d: &Draw, now: f64, struck: &Struck, ball: usize) -> Stance {
    let m = d.m();
    let beat = d.bar() / 4.0;
    let mut s = Stance::REST;
    let took = d.pic.scene.lives.took(ball);
    // how far it breathes: not at all while it is hit
    let calm = (took.iter())
        .map(|b| {
            let t = now - b.t;
            if t < 0.0 {
                1.0 - ss(-2.0 * STILL.0, -STILL.0, t)
            } else {
                ss(0.45, STILL.1 + 0.3, t)
            }
        })
        .fold(1.0, f64::min);
    let frozen = balls::frozen(d, ball);
    let breath = calm * (1.0 - frozen);
    let phase = TAU * rnd(m.seed ^ 0x6272, ball as u64);
    let on = PI * now / beat + phase;
    s.off.1 -= 0.035 * breath * dmath::cos(on);
    s.turn += 0.06 * breath * dmath::sin(on);
    // what the shows do to it, and the blow
    let shown = struck.pose(ball);
    let own = shown.map_or(0.0, |p| moved(&p));
    for (k, turn) in m.turns.iter().enumerate() {
        if now < turn.t_aim - 1.2 * beat {
            break;
        }
        if now > turn.t_end + 1.5 * beat || matches!(turn.play, Play::Over) {
            continue;
        }
        if turn.ball == Some(ball) && !matches!(turn.play, Play::Lost) {
            shoots(&mut s, d, k, now, 1.0 - own);
        }
        after(&mut s, d, turn, ball, now);
    }
    for b in took {
        slop(&mut s, b, now);
    }
    if let Some(p) = shown {
        s.add(&p);
    }
    spares::steps_in(&mut s, d, ball, now);
    slides(&mut s, d, ball, now);
    let level = d.pic.scene.lives.drink(ball, now).0;
    if level > 0.0 && level <= GOING {
        // (it is about to go: it trembles)
        s.off.0 += 0.05 * (1.0 - frozen) * dmath::sin(TAU * 9.0 * now);
    }
    if balls::cheers(d, ball, now).is_some() {
        toasts(&mut s, d, ball, now);
    }
    let weak = balls::weakened(d, ball);
    s.size *= 1.0 - 0.06 * weak;
    s.off.1 += 0.07 * weak;
    s.turn += 0.42 * weak;
    s.wave *= (1.0 - frozen) * (1.0 - 0.5 * weak);
    s.tilt *= 1.0 - frozen;
    s.bubbles *= 1.0 - 0.7 * weak.max(frozen);
    s
}

/// A ball that slides to where a blow knocked it: how far its drink leans back and its instrument with it, radians, while it
/// is fast; how far they swing on as it stops, for how long, and how long a swing takes, seconds.
const SLIDES: (f64, f64) = (0.55, 0.32);
const STOPS: (f64, f64, f64, f64) = (0.62, 0.34, 0.20, 0.36);

/// A ball on its way to where a blow knocked it: its drink piles up behind it, and slops on as it stops.
fn slides(s: &mut Stance, d: &Draw, ball: usize, now: f64) {
    let Some(slid) = d.pic.scene.lives.slid(ball, now) else {
        return;
    };
    let (side, t) = (slid.side(), now - slid.until);
    if t < 0.0 {
        let fast = 1.0 - ss(slid.t, slid.until, now);
        s.tilt -= side * SLIDES.0 * fast;
        s.turn -= side * SLIDES.1 * fast;
        s.wave += 2.0 * fast;
    } else {
        s.tilt += side * STOPS.0 * swing(t, STOPS.2, STOPS.3);
        s.turn += side * STOPS.1 * swing(t, STOPS.2, STOPS.3);
        s.wave += 2.4 * dmath::exp(-t / 0.3);
    }
}

/// A winner's hop: how much of a beat it is in the air, how much bigger it is drawn there, how far it lifts (balls), and
/// how far its instrument swings (radians).
const TOAST: (f64, f64, f64, f64) = (0.70, 0.13, 0.68, 0.26);
/// How far two winners lean together at the most, balls.
pub(crate) const LEANS: f64 = 0.75;

/// A winner on the beat: it hops toward the lens and lands flat, its instrument swinging the other way each time; two or
/// three of them lean together on every second beat and touch glasses.
fn toasts(s: &mut Stance, d: &Draw, ball: usize, now: f64) {
    let beats = now / (d.bar() / 4.0);
    let (n, u) = (beats.floor(), beats.rem_euclid(1.0));
    let (m, lives) = (d.m(), &d.pic.scene.lives);
    let me = lives.place(ball, now);
    let mates: Vec<(f64, f64)> = (m.balls.iter().enumerate())
        .filter(|&(i, b)| i != ball && b.side == m.balls[ball].side && lives.stands(i, d.p))
        .map(|(i, _)| lives.place(i, now))
        .map(|at| (len(at.0 - me.0, at.1 - me.1), angle(me, at)))
        .collect();
    if n.rem_euclid(2.0) >= 1.0 && (1..=2).contains(&mates.len()) {
        if let Some(&(far, way)) = mates.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
            let r = drawn_r(d.z()) / d.z();
            // (until the rims meet, in the middle of the beat)
            s.go(way, (0.5 * far / r - 1.0).clamp(0.0, LEANS) * bump(u));
            let right = dmath::cos(way) * bump(u);
            s.turn += 0.25 * right;
            s.tilt -= 0.5 * right;
            s.wave += 2.0 * bump(u);
        }
        return;
    }
    let up = bump(u / TOAST.0);
    s.size *= 1.0 + TOAST.1 * up;
    s.lift += TOAST.2 * up;
    s.off.1 -= 0.12 * up;
    s.turn += TOAST.3 * up * if n.rem_euclid(4.0) < 2.0 { 1.0 } else { -1.0 };
    s.press(PI / 2.0, -0.10 * bump((u - TOAST.0) / (1.0 - TOAST.0)));
    s.wave += 2.2 * (1.0 - up);
    s.bubbles += 6.0;
}

/// How long ago the winners' rims met, seconds, on the beats they lean together.
pub(crate) fn clinks(d: &Draw, now: f64) -> Option<f64> {
    let beat = d.bar() / 4.0;
    let beats = now / beat;
    let t = (beats.rem_euclid(1.0) - 0.5) * beat;
    (beats.floor().rem_euclid(2.0) >= 1.0 && t >= 0.0).then_some(t)
}

/// How much a show itself moves a ball by the pose `p`, 0 to 1: so much less of its own lean and kick it has.
fn moved(p: &Pose) -> f64 {
    let off = len(p.off.0, p.off.1) / 0.12;
    (off + p.squash.abs() / 0.10 + p.lift.abs() / 0.2 + (p.size - 1.0).abs() / 0.1 + p.roll.abs() / 10.0).min(1.0)
}

/// The video's time the shot of the turn `k` leaves its shooter: a flight's beats before the one; for one with nothing
/// that flies, a beat before it.
pub(crate) fn lets_go(d: &Draw, k: usize) -> f64 {
    let turn = &d.m().turns[k];
    let beat = d.bar() / 4.0;
    let flies = (turn.traces.first().zip(d.pic.scene.ways[k].first()))
        .filter(|(tr, way)| matches!(way, Leaves::Shooter) && tr.path.pts.len() > 1)
        .map(|(tr, _)| {
            let slot = tr.contacts.first().map_or(0, |c| c.1);
            f64::from(slot) * 0.5 - flight::beats(tr.flight)
        });
    (turn.t_one + flies.unwrap_or(-1.0) * beat).max(turn.t_aim + 0.5 * beat)
}

/// The angle the shot of the turn `k` leaves its shooter at.
pub(crate) fn shot_way(d: &Draw, k: usize) -> f64 {
    let m = d.m();
    let turn = &m.turns[k];
    let Some([x, y]) = turn.ball.map(|b| m.place(b, turn.t_one)) else {
        return 0.0;
    };
    let pts = turn.traces.first().map_or(&[][..], |tr| &tr.path.pts);
    if let Some((p, q)) = pts.first().zip(pts.iter().find(|q| {
        let p = pts[0];
        len(q[0] - p[0], q[1] - p[1]) > 4.0
    })) {
        return angle((p[0], p[1]), (q[0], q[1]));
    }
    match &turn.aim {
        Some(aim) if len(aim.x - x, aim.y - y) > 1.0 => angle((x, y), (aim.x, aim.y)),
        _ if turn.side.index() == 0 => 0.0,
        _ => PI,
    }
}

/// The ball that shoots in the turn `k`: it leans back from the shot, its drink piled up behind it, lets go, is thrown
/// back and swings to rest; `k_own` of it, where its show does not move it itself.
fn shoots(s: &mut Stance, d: &Draw, k: usize, now: f64, k_own: f64) {
    let turn = &d.m().turns[k];
    let go = lets_go(d, k);
    let way = shot_way(d, k);
    // (which way its drink runs on the screen)
    let side = if dmath::cos(way) >= 0.0 { 1.0 } else { -1.0 };
    if now >= turn.t_aim && now < go {
        let long = (go - turn.t_aim).max(0.1);
        let w = ss(0.0, 0.85 * long, now - turn.t_aim) * k_own;
        s.go(way, -LEAN.0 * w);
        s.press(way, -LEAN.1 * w);
        s.turn -= side * LEAN.2 * w;
        s.tilt += side * 0.42 * w;
        s.wave += 0.9 * w;
        s.bubbles += 7.0 * w;
        s.lit = s.lit.max(0.45 * ss(0.0, 0.2, now - turn.t_aim));
    } else if now >= go {
        let t = now - go;
        let f = swing(t, 0.13, 0.42) * k_own;
        s.go(way, -KICK * f);
        s.press(way, 0.13 * f);
        s.turn += side * 0.32 * swing(t, 0.22, 0.36) * k_own;
        s.tilt -= side * 0.5 * swing(t, 0.25, 0.34);
        s.wave += 2.0 * dmath::exp(-t / 0.3);
        s.lit = s.lit.max(0.45 * (1.0 - ss(0.0, 0.25, t)));
    }
}

/// What the turn `turn` does to the ball `ball` besides hitting it: the ball it aims at gets nervous; once the blows
/// have landed the bar answers, a beat for each: on the second beat the struck side's mates start and the side that
/// landed them hops, on the third the struck ball shakes itself, on the fourth the next shooter is called and hops.
fn after(s: &mut Stance, d: &Draw, turn: &Turn, ball: usize, now: f64) {
    let m = d.m();
    let beat = d.bar() / 4.0;
    let me = &m.balls[ball];
    if turn.aim.as_ref().is_some_and(|a| a.ball == ball) && now < turn.t_one {
        let near = ss(turn.t_one - beat, turn.t_one, now);
        s.wave += 1.2 * near;
        s.off.0 += 0.03 * near * dmath::sin(TAU * now * 11.0);
    }
    // a note took the shot that was meant for it, and it breathes out
    if turn.aim.as_ref().is_some_and(|a| a.ball == ball)
        && now >= turn.t_one
        && !turn.bites.is_empty()
        && !turn.hits.iter().any(|h| h.ball == ball)
    {
        s.hop(hop(now - turn.t_one - PHEW.0, PHEW.1, PHEW.2));
    }
    // called to shoot next: a hop on the last beat before its aim, its band pale
    if turn.ball == Some(ball) && !matches!(turn.play, Play::Lost) && now < turn.t_aim && turn.n > 1 {
        let t = now - (turn.t_aim - beat);
        s.hop(hop(t, 0.27, 0.28));
        s.lit = s.lit.max(0.55 * ss(0.0, 0.08, t));
    }
    let blows: Vec<_> = (turn.hits.iter())
        .filter(|h| h.from_turn == turn.n && !h.shielded)
        .collect();
    let Some(last) = blows.iter().map(|h| h.t).reduce(f64::max) else {
        return;
    };
    // the beats that are free once the last blow has landed
    let slot = |n: f64| turn.t_one + n * beat;
    let free = |n: f64| slot(n) >= last + 0.6 * beat && now >= slot(n);
    let answer = if free(1.0) {
        Some(slot(1.0))
    } else {
        free(2.0).then(|| slot(2.0))
    };
    let hit = |i: usize| blows.iter().any(|h| h.ball == i);
    let shakes = shakes(turn, ball, beat);
    if let Some(t) = answer.map(|t| now - t) {
        let good = blows.iter().any(|h| !h.friendly);
        if good && me.side == turn.side && !hit(ball) {
            if turn.ball == Some(ball) {
                s.hop(hop(t, CHEER.0, 0.34) + hop(t - 0.34, CHEER.1, 0.28));
                s.turn += 0.24 * bump((t / 0.68).clamp(0.0, 1.0)) * dmath::cos(PI * t / 0.34);
            } else {
                let late = 0.06 * rnd(m.seed ^ 0x686F, ball as u64);
                s.hop(hop(t - late, CHEER.2, HOP_S));
                s.turn += 0.18 * swing((t - late).max(0.0), 0.2, 0.68) * ss(0.0, 0.06, t - late);
            }
        }
        // a mate of a struck ball starts toward it
        let struck = (blows.iter().map(|h| h.ball)).find(|&b| m.balls[b].side == me.side && b != ball);
        if let Some(b) = struck.filter(|_| !hit(ball)) {
            let [me, at] = [ball, b].map(|i| d.pic.scene.lives.place(i, now));
            let way = angle(me, at);
            let side = if at.0 > me.0 { 1.0 } else { -1.0 };
            let f = swing(t, 0.14, 0.38) * ss(0.0, 0.03, t);
            s.go(way, START * f);
            s.tilt += side * 0.40 * f;
            s.turn += side * 0.22 * f;
            s.wave += 2.4 * dmath::exp(-t / 0.3);
        }
    }
    if let Some(t) = shakes.map(|from| now - from).filter(|&t| t >= 0.0) {
        s.off.0 += 0.1 * dmath::exp(-t / 0.14) * dmath::sin(TAU * t / 0.11);
        s.turn += 0.46 * swing(t, 0.20, 0.20) * ss(0.0, 0.05, t);
        s.wave += 2.6 * dmath::exp(-t / 0.3);
    }
    // the shake of a ball that skips its turn, on the beat it would have shot
    if turn
        .status
        .iter()
        .any(|st| st.ball == ball && matches!(st.what, StatusKind::Thawed))
    {
        let t = now - turn.t_one;
        s.off.0 += 0.12 * dmath::exp(-t.max(0.0) / 0.25) * dmath::sin(TAU * t / 0.22) * ss(0.0, 0.03, t);
    }
}

/// When the ball `ball` shakes itself after the blows of the turn `turn`, in beats of `beat` seconds: on the third beat
/// of the bar, where the last of them has landed by then.
fn shakes(turn: &Turn, ball: usize, beat: f64) -> Option<f64> {
    let blows = || (turn.hits.iter()).filter(|h| h.from_turn == turn.n && !h.shielded);
    let last = blows().map(|h| h.t).fold(f64::NEG_INFINITY, f64::max);
    let from = turn.t_one + 2.0 * beat;
    (blows().any(|h| h.ball == ball) && from >= last + 0.6 * beat).then_some(from)
}

/// How long ago the ball `ball` began to shake itself at the video's time `now`, seconds, and after which turn's blows,
/// if it has just done so.
pub(crate) fn shaken(d: &Draw, ball: usize, now: f64) -> Option<(f64, usize)> {
    let beat = d.bar() / 4.0;
    (d.m().turns.iter().enumerate())
        .filter(|(_, turn)| (turn.t_one..turn.t_end + beat).contains(&now))
        .find_map(|(k, turn)| {
            let t = now - shakes(turn, ball, beat)?;
            (0.0..beat).contains(&t).then_some((t, k))
        })
}

/// What the blow `b` does to a glass's drink at the video's time `now`: it shivers while the picture stands still, then
/// slops to and fro. And just before it the ball draws back a little.
fn slop(s: &mut Stance, b: &Took, now: f64) {
    let dt = now - b.t;
    if dt < 0.0 {
        let near = ss(-0.22, -0.06, dt);
        s.go(b.way, FLINCH.0 * near);
        s.press(b.way, -FLINCH.1 * near);
        return;
    }
    if b.shielded {
        s.wave += 1.2 * dmath::exp(-dt / 0.3);
        return;
    }
    let hard = [0.55, 1.0, 1.25][b.size as usize];
    let side = if dmath::cos(b.way) >= 0.0 { 1.0 } else { -1.0 };
    if dt < b.held {
        let odd = (dt * 30.0) as i64 % 2 == 1;
        s.tilt += if odd { 0.10 } else { -0.10 };
        s.wave = s.wave.max(2.2);
    } else {
        let t = dt - b.held;
        s.tilt -= side * 0.62 * hard * swing(t, 0.22, 0.34);
        s.wave = s.wave.max(3.0 * hard * dmath::exp(-t / 0.30));
        s.bubbles += 5.0 * dmath::exp(-t / 0.6);
    }
}
