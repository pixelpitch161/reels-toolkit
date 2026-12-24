//! GRANDMA'S TURN: a loop pulls the enemy up to a beam, where a piñata belongs. Somebody pulls the rope, and the Marimba's
//! biggest swing goes under it. So Grandma shuffles in, slippers first, hands over her bag, takes the mallet, and waits until
//! nothing moves but the red light of the Dad's camera. Then BONK, with no wind-up at all.
//!
//! A loop that comes up empty costs the enemy one of her slippers. Who she is and what she holds is in [`GrandmasTurn::she`];
//! she goes on shuffling out when the turn is over.

mod beam;
mod she;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::A;

use super::act::{Act, Ball, Foe, GRANDMAS_TURN, Holder, Pose, Poses, Scene};
use super::blows::{self, Blow, Hits};
use super::can::{On, Paper, Seen};
use super::gear::{Held, hop};
use super::kit::{P2, W2, arc, lerp, lerp_p, lerp2, pop, spring, ss};
use super::marks;
use super::props::Mallet;
use super::standard::{Flights, last, right};

/// Seconds the picture holds the BONK before the enemy goes round.
const HOLD: f64 = 0.12;
/// How high the engine hangs the enemy, how far under the beam that is (pixels), and what a ring unit is on the picture
/// across and up.
const HANGS: f64 = 1.2;
const ROPE: f64 = 62.0;
const ACROSS: f64 = 37.0;
const UP: f64 = 21.5;
/// How far the mallet's head is from her hand while it is on her shoulder (pixels; she looks to the right).
const SHOULDER: P2 = (-37.0, -43.0);
/// Where she stands beside the hanging enemy, and where the Marimba waits behind her: across the picture and toward the
/// camera. (The fight has both a little closer; so there is air between the three, and all of her is to be seen.)
const HERS: P2 = (1.38, 0.78);
const ITS: P2 = (2.62, 1.0);
/// Pixels of one of her steps.
const STEP: f64 = 7.0;

/// One of her visits: everything in it with the time at which it happens.
#[derive(Clone, Copy, Debug)]
struct Visit {
    t0: f64,
    ends: f64,
    lock: Option<(f64, W2, f64)>,
    /// The loop closes: when, whether on the enemy, where it hangs then, and where it closed.
    pull: Option<(f64, bool, W2, W2)>,
    whiff: Option<f64>,
    /// She comes in: when, from where, to where, when she is there.
    comes: Option<(f64, W2, W2, f64)>,
    bag: Option<f64>,
    take: Option<f64>,
    turns: Option<f64>,
    bonk: Option<(f64, W2)>,
    snap: Option<(f64, f64)>,
    one: Option<f64>,
    goes: Option<(f64, W2, W2, f64)>,
    shoe: Option<f64>,
    throw: Option<f64>,
    slap: Option<(f64, W2)>,
}

/// The second special of one fight, as often as it comes.
#[derive(Clone, Debug, Default)]
pub(super) struct GrandmasTurn {
    visits: Vec<Visit>,
    /// The slipper: when, where, how high.
    slipper: Vec<(f64, W2, f64)>,
    hits: Hits,
    flights: Flights,
    beat: f64,
    t_ko: f64,
    k: usize,
}

impl Visit {
    /// 1 if Grandma stands to the left of the enemy, -1 if to the right.
    fn side(&self) -> f64 {
        match (self.comes, self.pull) {
            (Some((_, _, to, _)), Some((_, _, hangs, _))) => -right([to[0] - hangs[0], to[1] - hangs[1]]),
            (_, Some((_, _, hangs, _))) if hangs[0] - hangs[1] < -1e-9 => -1.0,
            _ => 1.0,
        }
    }

    /// Where the enemy hangs from, as far as it is known.
    fn hangs(&self) -> W2 {
        match (self.pull, self.lock) {
            (Some(p), _) => p.2,
            (_, Some((_, at, _))) => [0.4 * at[0] - 0.3, 0.4 * at[1] - 0.3],
            _ => [-0.3, -0.3],
        }
    }

    /// A place beside the hanging enemy.
    fn beside(&self, p: P2) -> W2 {
        const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
        let (h, a, d) = (self.hangs(), S2 * self.side() * p.0, S2 * p.1);
        [(h[0] - a + d).clamp(-2.8, 2.8), (h[1] + a + d).clamp(-2.8, 2.8)]
    }

    /// Her way in: when, from where, to where, when she is there.
    fn way_in(&self) -> Option<(f64, W2, W2, f64)> {
        let (t0, door, _, t1) = self.comes?;
        let to = self.beside(HERS);
        let door = if door[0] < door[1] {
            [door[0], to[1]]
        } else {
            [to[0], door[1]]
        };
        Some((t0, door, to, t1))
    }

    /// How far the Marimba has stepped aside for her (0 to 1).
    fn aside(&self, t: f64, beat: f64) -> f64 {
        let (Some(t1), true) = (self.whiff, self.pull.is_some_and(|p| p.1)) else {
            return 0.0;
        };
        let back = self.snap.map_or(0.0, |x| ss(x.0 + 0.1 * beat, x.0 + 0.95 * beat, t));
        ss(t1 + 0.2 * beat, t1 + 1.2 * beat, t) * (1.0 - back)
    }
}

impl GrandmasTurn {
    /// The visit that is on at `t`, or whose Grandma is still on her way out.
    fn visit(&self, t: f64) -> Option<&Visit> {
        last(&self.visits, t, |v| v.t0).filter(|v| t < v.ends.max(v.goes.map_or(0.0, |g| g.3)) + 0.7)
    }

    // ------------------------------------------------------------ the bodies

    fn own(&self, v: &Visit, t: f64, at: W2, q: Ball) -> Ball {
        let beat = self.beat.max(0.1);
        let mut b = q;
        let k = v.aside(t, beat);
        if k > 0.0 {
            b.at = Some(lerp2(at, v.beside(ITS), k));
        }
        // (it holds its breath while she waits)
        let still =
            v.turns.map_or(0.0, |t1| ss(t1, t1 + 0.3, t)) * (1.0 - v.bonk.map_or(0.0, |b| ss(b.0, b.0 + 0.1, t)));
        let mut press = 0.028 * dmath::cos(TAU * t / beat) * (1.0 - still) + 0.09 * still;
        let whiff = v.whiff.unwrap_or(v.t0 + 2.0 * beat);
        if t < whiff && v.pull.is_some() {
            // its biggest swing of the fight
            let w = ss(whiff - beat, whiff - 0.13, t);
            let falls = ss(whiff - 0.1, whiff, t);
            press += lerp(0.27 * w, -0.24, falls);
            b.turn += 0.045 * w * (1.0 - falls) * dmath::sin(TAU * 11.0 * t) - 0.24 * w * (1.0 - falls) * v.side();
            b.lift += 0.3 * hop(0.5 * falls);
        } else if v.whiff.is_some() {
            // there is nothing there: it goes round after its own swing, and reels
            let age = t - whiff;
            let u = (age / 0.42).clamp(0.0, 1.0);
            b.turn += v.side() * TAU * (1.0 - (1.0 - u) * (1.0 - u));
            b.lift += 0.3 * hop(0.5 + 1.2 * age);
            press += 0.2 * spring(age - 0.42, 4.0, 6.0);
            if age > 0.42 {
                b.turn += 0.3 * dmath::sin(TAU * 1.4 * (age - 0.42)) * (1.0 - ss(0.42, 1.3, age));
            }
        }
        for t1 in [v.bag.map(|t| t + 0.72 * beat), v.snap.map(|s| s.1)]
            .into_iter()
            .flatten()
        {
            // it gets something to hold
            press += 0.15 * spring(t - t1, 4.5, 8.0);
        }
        if let Some(t1) = v.take {
            press += 0.13 * ss(t1 - 0.12, t1, t) * (1.0 - ss(t1, t1 + 0.05, t)) - 0.13 * spring(t - t1, 3.5, 8.0);
        }
        if let Some((t1, _)) = v.bonk {
            // the BONK goes through the floor
            let age = t - t1;
            b.lift += 0.5 * hop((age - 0.03) / 0.3);
            press += 0.2 * spring(age - 0.33, 4.5, 8.0);
        }
        b.press(press)
    }

    fn enemy(&self, v: &Visit, t: f64, foe: W2, pose: &Pose, q: Ball) -> Ball {
        let mut b = q;
        let (turn, flat) = self.flights.at(t);
        let mut press = self.hits.dent(t) + flat;
        b.turn += turn;
        let side = v.side();
        match (pose.foe, v.pull) {
            (Foe::Hangs, Some((t1, _, hangs, _))) => {
                let age = t - t1;
                // it is jerked off its feet, and hangs a little askew, like the real thing
                press -= 0.3 * spring(age, 3.2, 6.0);
                // while she waits, it does not even swing: nothing moves
                let still = v.turns.map_or(0.0, |t1| ss(t1, t1 + 0.9 * self.beat, t));
                let foe = lerp2(foe, hangs, still);
                b.at = Some(foe);
                let out = ((foe[0] - hangs[0]) - (foe[1] - hangs[1])) * std::f64::consts::FRAC_1_SQRT_2;
                b.turn += -out * ACROSS / ROPE * 0.8 + 0.3 * spring(age, 2.6, 3.0);
                if let Some(t2) = v.whiff {
                    // up it goes
                    press -= 0.24 * spring(t - t2 + 0.05, 3.4, 5.0);
                    b.turn += 0.25 * spring(t - t2 - 0.02, 2.0, 3.0) * f64::from(u8::from(t > t2));
                }
                b.near = b.near.max(0.2);
            }
            (Foe::RoundTheBeam, _) => {
                let (Some((t1, _)), Some(p)) = (v.bonk, v.pull) else {
                    return b.press(press);
                };
                // it stands still for a moment under the mallet, and then it goes round, and round again
                let until = v.snap.map_or(t1 + self.beat, |s| s.0);
                let u = ((t - t1 - HOLD) / (until - t1 - HOLD).max(0.05)).clamp(0.0, 1.0);
                let a = 2.0 * TAU * (u + 0.12 * dmath::sin(PI * u));
                let far = 1.0 - 0.16 * dmath::sin(PI * u);
                let x = side * dmath::sin(a) * far * ROPE / ACROSS * std::f64::consts::FRAC_1_SQRT_2;
                b.at = Some([p.2[0] + x, p.2[1] - x]);
                b.lift = HANGS + (1.0 - dmath::cos(a)) * far * ROPE / UP;
                b.turn += -side * a;
                press -= 0.14 * ss(0.0, 0.1, u) * (1.0 - ss(0.9, 1.0, u));
                b.near = 1.5;
            }
            _ => {}
        }
        b.press(press)
    }
}

/// What it draws in the ring, by number.
const BEAM: u32 = 0;
const CORD: u32 = 1;
const HER: u32 = 2;
const BAG: u32 = 3;
const SHOE: u32 = 4;
const STARS: u32 = 5;
const PAPER: u32 = 6;
const POSTS: u32 = 7;
const TWANGS: u32 = 8;
const WAY: u32 = 9;

impl Act for GrandmasTurn {
    fn read(&mut self, e: &Event) {
        if e.kind == "mbb_start" {
            self.visits.push(Visit {
                t0: e.t,
                ends: f64::MAX,
                lock: None,
                pull: None,
                whiff: None,
                comes: None,
                bag: None,
                take: None,
                turns: None,
                bonk: None,
                snap: None,
                one: None,
                goes: None,
                shoe: None,
                throw: None,
                slap: None,
            });
            return;
        }
        let Some(v) = self.visits.last_mut() else { return };
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        let blow = |what: i64, at: W2, way: W2| Blow { t: e.t, at, what, way };
        match e.kind.as_str() {
            "mbb_lock" => v.lock = Some((e.t, at(3), e.f(5))),
            "mbb_caught" => v.pull = Some((e.t, true, at(3), at(6))),
            "mbb_empty" => v.pull = Some((e.t, false, at(3), at(6))),
            "mbb_whiff" => v.whiff = Some(e.t),
            "mbb_in" => v.comes = Some((e.t, at(3), at(5), e.f(7))),
            "mbb_bag" => v.bag = Some(e.t),
            "mbb_take" => v.take = Some(e.t),
            "mbb_shoulder" => v.turns = Some(e.t),
            "mbb_bonk" => {
                let (at, k) = (v.hangs(), v.side());
                v.bonk = Some((e.t, at));
                self.hits.whack(blow(blows::GRANDMA, at, [k, -k]));
            }
            "mbb_round" if e.i(3) == 1 => {
                self.hits.whack(blow(blows::WRAP, v.hangs(), [0.0, 0.0]));
            }
            "mbb_snap" => v.snap = Some((e.t, e.f(7))),
            "mbb_crash" => {
                let q = at(3);
                self.hits.whack(blow(blows::CORNER, q, [-q[0], -q[1]]));
                self.hits.boings(e.t, if q[0] > q[1] { 1 } else { 3 });
            }
            "mbb_one" => v.one = Some(e.t),
            "mbb_out" => v.goes = Some((e.t, at(3), at(5), e.f(7))),
            "mbb_shoe" => v.shoe = Some(e.t),
            "mbb_throw" => v.throw = Some(e.t),
            "mbb_fly" => self.slipper.push((e.t, at(3), e.f(5))),
            "mbb_slap" => {
                v.slap = Some((e.t, at(3)));
                self.hits.whack(blow(blows::SLIPPER, at(3), [0.0, 0.0]));
            }
            "mbb_end" => v.ends = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        (self.beat, self.t_ko, self.k) = (p.show.grid.beat, p.t_ko, k);
        for i in 1..self.visits.len() {
            let next = self.visits[i].t0;
            self.visits[i - 1].ends = self.visits[i - 1].ends.min(next);
        }
        self.hits.finish();
        self.flights = Flights::of(p, k, poses);
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose, q: Ball) -> Option<Ball> {
        let v = self.visit(t).filter(|_| pose.mode == GRANDMAS_TURN)?;
        Some(if own {
            self.own(v, t, super::act::was(p, self.k, t), q)
        } else {
            self.enemy(v, t, super::act::was(p, 1 - self.k, t), pose, q)
        })
    }

    fn mallet(&self, s: &Scene<'_>, q: Held) -> Option<Option<Held>> {
        let v = self
            .visit(s.t)
            .filter(|_| s.pose.mode == GRANDMAS_TURN && s.f.t < s.p.t_hs)?;
        let mut q = q;
        q.m.flat = 1.0 + self.hits.flat(s.t);
        if let Some(whiff) = v.whiff.or(v.pull.map(|p| p.0 + s.beat))
            && s.t < whiff
            && v.pull.is_some()
        {
            let k = ss(whiff - s.beat, whiff - 0.15, s.t) * (1.0 - ss(whiff - 0.12, whiff - 0.06, s.t));
            q.m.head.0 += 2.2 * k * dmath::sin(TAU * 11.0 * s.t + 1.0);
            q.m.flat *= 1.0 - 0.16 * ss(whiff - 0.1, whiff - 0.04, s.t);
        }
        let (c, r) = s.ball(s.k);
        let aside = v.aside(s.t, s.beat);
        // it lets its mallet hang, on the side where Grandma does not come from
        let hangs = (c.0 - v.side() * 41.0, c.1 + 15.0);
        if s.pose.holder == Holder::Marimba && aside > 0.0 {
            // (it has stepped aside, and its mallet with it)
            let (a, b) = (s.px(s.was(s.k, s.t), 0.0), s.px(s.f.fs[s.k].p, 0.0));
            q.m.head = (q.m.head.0 + b.0 - a.0, q.m.head.1 + b.1 - a.1);
            if v.snap.is_none_or(|x| s.t < x.0) {
                q.m.head = lerp_p(q.m.head, hangs, aside);
            }
            q.m.hand = super::gear::grip(c, r, q.m.head);
        }
        if let Some((t2, lands)) = v.snap.filter(|x| s.t >= x.0 && s.t < x.1)
            && let Some((hand, head, _)) = self.holds(s, v)
        {
            // back into the hand it came from
            let k = ss(t2, lands, s.t);
            let to = (c.0 + v.side() * 30.0, c.1 - 44.0);
            q.m.head = arc(head, to, 16.0, k);
            q.m.hand = arc(hand, super::gear::grip(c, r, to), 6.0, k);
            return Some(Some(q));
        }
        if s.pose.holder == Holder::Grandma
            && let Some((hand, head, hits)) = self.holds(s, v)
        {
            // (out of the Marimba's hand into hers)
            let k = v.take.map_or(1.0, |t1| ss(t1, t1 + 0.45 * s.beat, s.t));
            let from = Mallet::new(super::gear::grip(c, r, hangs), hangs, q.m.r);
            q.m.head = arc(from.head, head, 26.0, k);
            q.m.hand = arc(from.hand, hand, 14.0, k);
            q.m.stick = 5.0;
            let her = self.her_depth(s).unwrap_or(q.z);
            q.z = if hits {
                (s.depth(1 - s.k) - 0.06).min(her - 0.02)
            } else {
                her + 0.02
            };
        }
        Some(Some(q))
    }

    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        self.hits.floor(s, on);
        let Some(v) = self.visit(s.t) else { return };
        if let Some(q) = self
            .she(s, v)
            .map(|x| x.at)
            .filter(|q| q[0] > -A + 0.4 && q[1] > -A + 0.4)
        {
            marks::shade(on, s.cam(), q, 0.36, 0.4);
        }
        if let Some((_, _, Some(q))) = self.shoe(s, v) {
            marks::shade(on, s.cam(), q, 0.22, 0.4);
        }
        // where the loop will close, for whoever is in it
        if let Some((t1, at, t2)) = v.lock.filter(|l| s.t >= l.0 && s.t < l.2 + 0.05) {
            let u = ((s.t - t1) / 0.14).clamp(0.0, 1.0);
            let r = lerp(1.25, 1.02, pop(u)) - 0.3 * ss(t2 - 0.08, t2, s.t);
            marks::dashes(on, s.cam(), at, r, 9, lerp(0.55, 1.0, u), 3.0, 0.0, b'y');
        } else if v.lock.is_none_or(|l| s.t < l.0) && v.pull.is_none_or(|p| s.t < p.0) && s.t < v.ends {
            let at = self.loop_at(s, v);
            let k = pop(((s.t - v.t0) / 0.16).clamp(0.0, 1.0));
            marks::shade(on, s.cam(), at, 0.95 * k, 0.3);
            marks::dashes(on, s.cam(), at, 1.25 * k, 9, 0.55, 2.0, 2.4 * s.t, b'c');
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        if self.hits.star(s.t) {
            out.push((self.hits.star_depth(s), STARS));
        }
        if self.hits.paper(s.t) {
            out.push((f64::MIN, PAPER));
        }
        if self.hits.boing(s.t) {
            out.push((self.hits.star_depth(s) + 0.001, POSTS));
            out.push((f64::MIN, TWANGS));
        }
        let Some(v) = self.visit(s.t) else { return out };
        let foe = s.depth(1 - s.k);
        if s.t < v.clears() + 0.32 && s.f.t < s.p.t_hs + 0.3 {
            // (the enemy goes round it: over it at the top)
            out.push((self.beam_depth(s), BEAM));
            out.push((self.beam_depth(s) - 0.001, CORD));
        }
        if s.pose.foe == Foe::RoundTheBeam {
            out.push((foe + 0.03, WAY));
        }
        if let Some(z) = self.her_depth(s) {
            out.push((z, HER));
        }
        if self.bag(s, v).is_some() {
            out.push((s.depth(s.k) - 0.03, BAG));
        }
        if self.shoe(s, v).is_some() {
            out.push((foe - 0.1, SHOE));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let foe = s.depth(1 - s.k);
        let mut on = On { fr, z: f64::MIN };
        match layer {
            BEAM => {
                on.z = self.beam_depth(s);
                self.draw_beam(s, &mut on);
            }
            CORD => {
                on.z = self.beam_depth(s) - 0.001;
                self.draw_rope(s, &mut on);
            }
            WAY => {
                on.z = foe + 0.03;
                self.draw_way(s, &mut on);
            }
            HER => {
                on.z = self.her_depth(s).unwrap_or(f64::MIN);
                self.draw_her(s, &mut on);
            }
            BAG => {
                on.z = s.depth(s.k) - 0.03;
                self.draw_bag(s, &mut on);
            }
            SHOE => {
                on.z = foe - 0.1;
                self.draw_shoe(s, &mut on);
            }
            STARS => {
                on.z = self.hits.star_depth(s);
                self.hits.draw_stars(s, &mut on);
            }
            PAPER => self.hits.draw_paper(s, &mut on),
            POSTS => {
                on.z = self.hits.star_depth(s) + 0.001;
                self.hits.draw_boings(s, &mut on);
            }
            TWANGS => self.hits.draw_twangs(s, &mut on),
            _ => {}
        }
    }

    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {
        on.z = self.hits.star_depth(s);
        self.hits.draw_stars(s, on);
        let Some(v) = self.visit(s.t) else { return };
        if s.t < v.clears() + 0.32 && s.f.t < s.p.t_hs + 0.3 {
            on.z = self.beam_depth(s);
            self.draw_beam(s, on);
            on.z = self.beam_depth(s) - 0.001;
            self.draw_rope(s, on);
        }
        if let Some(z) = self.her_depth(s) {
            on.z = z;
            self.draw_her(s, on);
        }
        on.z = s.depth(s.k) - 0.03;
        self.draw_bag(s, on);
        on.z = s.depth(1 - s.k) - 0.1;
        self.draw_shoe(s, on);
    }

    /// Her way out is a little longer than the turn, and longer than the fight.
    fn lasts(&self) -> f64 {
        3.4
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mbb_caught" => Some(1.0),
            "mbb_whiff" => Some(0.9),
            "mbb_bonk" => Some(6.0),
            "mbb_round" if e.i(3) == 1 => Some(1.2),
            "mbb_snap" => Some(0.8),
            "mbb_crash" => Some(3.0),
            "mbb_slap" => Some(3.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mbb_bonk" => Some(0.9),
            "mbb_crash" => Some(1.3),
            _ => None,
        }
    }

    fn give(&self, side: usize, y: f64, t: f64, u: f64) -> f64 {
        self.hits.give(side, y, t, u)
    }
}
