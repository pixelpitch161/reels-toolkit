//! HOLD STILL, drawn: the shot at the fruit that hits the enemy. The hop with the spike first, the bow that opens, the note's
//! half beat of nothing, the arrow in the ball, the ropes or the run round the ring, and how it makes out that nothing has
//! happened (nobody speaks in this fight: the hat says it). And what the fight has all the time: the bow and the arrow on its back, the hat, the fruit and the board that counts them.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::act::{Act, Ball, Fruit, Hands, Hat, Pose, Scene};
use super::kit::{
    ARROW, Arrow, Bow, EDGE, PALE, Put, STD, STEEL, STRUNG, Tip, angle, dirp, lerp_a, quiver, sprite, twang,
};
use super::pen::{
    INK, P2, RING, W2, WHITE, arc, deep, dist, dust_ring, lerp, lerp_p, line, oval, pop, put, px, rnd, round, shadow,
    spring, ss, star, text_w,
};

/// What it does with its hat when it has hit the enemy again, shot by shot. It never says a word.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Manner {
    /// It pulls the hat down over its face.
    Hides,
    /// It looks the other way and whistles.
    Whistles,
    /// It lifts the hat: so sorry.
    Lifts,
}

const MANNERS: [Manner; 3] = [Manner::Hides, Manner::Whistles, Manner::Lifts];
/// Seconds from the hit until it does it (the hat has come down from its jump by then).
const MINDS: f64 = 0.3;

/// The figures on its board, and the noise of a bite: the upper and the lower half of a letter.
pub(super) const SAID: [V3; 2] = [[255.0, 244.0, 214.0], [255.0, 204.0, 142.0]];

/// The four fruits: the sprite, how far over its foot its middle is, its radius for the arrow's sake (pixels).
const FRUIT: [(&str, f64, f64); 4] = [
    ("APPLE_45", 21.0, 23.0),
    ("PINEAPPLE_38", 26.0, 22.0),
    ("WATERMELON_84", 32.0, 38.0),
    ("CHERRY_20", 9.0, 11.0),
];

/// The arrow is in the enemy.
#[derive(Clone, Copy, Debug)]
struct Thunk {
    t: f64,
    way: f64,
    there: f64,
    nailed: bool,
}

/// The arrow comes out again.
#[derive(Clone, Copy, Debug)]
struct Pop {
    t: f64,
    at: W2,
    nailed: bool,
    lands: f64,
}

/// It hit nobody: where the fruit hangs, the way of the arrow, where that sticks, whether in the ropes.
#[derive(Clone, Copy, Debug)]
struct Miss {
    t: f64,
    hang: W2,
    way: f64,
    at: W2,
    wall: bool,
}

/// It went up: when, when it is down again, on whom; its shadow; whether it hit.
#[derive(Clone, Copy, Debug)]
struct Up {
    t: f64,
    land: f64,
    own: bool,
    shadow: Option<(f64, W2)>,
    down: Option<(f64, W2, bool)>,
}

/// One shot.
#[derive(Clone, Debug, Default)]
struct Shot {
    /// It lands from its hop, the note stops, the arrow is there.
    t0: f64,
    hush: f64,
    hit: f64,
    to: W2,
    fruit: i64,
    blind: bool,
    /// The how manieth it is that hit the enemy.
    count: usize,
    loose: Option<f64>,
    thunk: Option<Thunk>,
    nail: Option<(f64, W2)>,
    ticks: Vec<f64>,
    caught: Option<f64>,
    pop: Option<Pop>,
    miss: Option<Miss>,
    heaves: Vec<f64>,
    up: Option<Up>,
    off: Option<f64>,
    beat: f64,
}

impl Shot {
    fn begins(&self) -> f64 {
        self.t0 - 0.5 * self.beat
    }

    /// When its arrow is on its back again.
    fn ends(&self) -> f64 {
        if let Some(t) = self.off {
            return t;
        }
        if let Some(p) = &self.pop {
            return p.lands;
        }
        if let Some(&t) = self.heaves.get(2) {
            return t + 0.75 * self.beat;
        }
        match &self.up {
            Some(u) if u.own => u.land + 1.0 * self.beat,
            _ => f64::MAX,
        }
    }

    /// When the arrow leaves the bow.
    fn gone(&self) -> f64 {
        self.loose.or(self.up.map(|u| u.t)).unwrap_or(f64::MAX)
    }
}

/// Two knocks with the wood: when, where they land, whether they do.
#[derive(Clone, Copy, Debug)]
struct Wood {
    t0: f64,
    knocks: [Option<(f64, W2, bool)>; 2],
}

/// A fruit thrown to the enemy's head: when, when it is there, which one, which one was there before.
#[derive(Clone, Copy, Debug)]
struct Toss {
    t: f64,
    there: f64,
    kind: i64,
    before: Option<i64>,
}

/// The standard attack, and what it has with it.
#[derive(Clone, Debug, Default)]
pub(super) struct Shots {
    shots: Vec<Shot>,
    woods: Vec<Wood>,
    tosses: Vec<Toss>,
    /// The board: when it is turned, to what (fruit hit, arrows shot).
    board: Vec<(f64, i64, i64)>,
    /// From when to when BULLSEYE!'s big board is up: the small one is away then.
    big: Option<(f64, f64)>,
    /// Its specials, from when to when: the words and the wood are theirs.
    specials: Vec<(f64, f64)>,
    beat: f64,
    side: usize,
    cherries: usize,
    /// When its last try was over: from then on the fruit is a cherry.
    cherry: Option<f64>,
    ko: f64,
}

// Its layers.
const DUST: u32 = 0;
const SPIKE: u32 = 1;
const FALLS: u32 = 2;
const STUCK: u32 = 3;

/// How long the bow is on its back.
const SMALL: f64 = 96.0 / 180.0;

impl Shots {
    fn last(&mut self) -> Option<&mut Shot> {
        self.shots.last_mut()
    }

    /// The shot that is on at `t`.
    fn shot(&self, t: f64) -> Option<&Shot> {
        let i = self.shots.partition_point(|s| s.begins() <= t).checked_sub(1)?;
        Some(&self.shots[i]).filter(|s| t < s.ends())
    }

    /// The shot begun last, over or not.
    fn shot_before(&self, t: f64) -> Option<&Shot> {
        let i = self.shots.partition_point(|s| s.begins() <= t).checked_sub(1)?;
        Some(&self.shots[i])
    }

    fn wood(&self, t: f64) -> Option<&Wood> {
        let b = self.beat;
        self.woods
            .iter()
            .rev()
            .find(|w| (w.t0 - 0.5 * b..w.t0 + 1.4 * b).contains(&t))
    }

    fn special(&self, t: f64) -> bool {
        self.specials.iter().any(|&(a, z)| (a..z).contains(&t))
    }

    /// Which fruit the enemy has on its head at `t`.
    pub(super) fn kind(&self, t: f64) -> i64 {
        self.tosses.iter().rev().find(|f| f.there <= t).map_or(0, |f| f.kind)
    }

    /// The top of the enemy's glass, where the fruit stands.
    pub(super) fn head(s: &Scene<'_>) -> P2 {
        let e = s.foe_px();
        (e.0, e.1 - s.ball_r(s.foe) + 1.0)
    }

    /// The middle of the fruit on the enemy's head: what it aims at.
    pub(super) fn target(&self, s: &Scene<'_>) -> P2 {
        let h = Shots::head(s);
        (h.0, h.1 - FRUIT[self.kind(s.t).clamp(0, 3) as usize].1)
    }

    /// The angle from its ball to the fruit at another time: where the bow points when it has let go.
    fn aim(&self, s: &Scene<'_>, t: f64, kind: i64) -> f64 {
        let (me, foe) = (s.was(s.k, t), s.was(1 - s.k, t));
        let (c, e) = (px(s.cam(), me, R), px(s.cam(), foe, R));
        let f = &FRUIT[kind.clamp(0, 3) as usize];
        angle(c, (e.0, e.1 - s.ball_r(foe) + 1.0 - f.1))
    }

    /// Which way it faces across the picture, from -1 (left) to 1 (right), without a jump as it turns.
    pub(super) fn facing(s: &Scene<'_>) -> f64 {
        let w = super::pen::dirv(s.pose.th);
        ((w[0] - w[1]) * 2.0).clamp(-1.0, 1.0)
    }

    /// The bow and the arrow crossed on its back, and the hat.
    pub(super) fn walk(s: &Scene<'_>) -> Hands {
        let c = s.me_px();
        let f = Shots::facing(s);
        let v = s.speed(s.k);
        let nod = 0.05 * dmath::sin(PI * s.t / s.beat);
        let up = -PI / 2.0 - 0.62 * f + nod;
        let mut bow = Bow::laid(&STD, (c.0 - 5.0 * f, c.1 - 5.0), up, f > 0.0);
        bow.k = SMALL;
        // the arrow the other way, its feathers up
        let a = PI / 2.0 - 0.75 * f + nod;
        let d = dirp(a);
        let arrow = Arrow::new((c.0 + d.0 * 40.0, c.1 + d.1 * 40.0), a, 88.0);
        Hands {
            bow: Some((bow, false)),
            arrow: Some((arrow, false)),
            hat: Some(Hat {
                at: (c.0, c.1 - s.ball_r(s.me) + 2.0),
                th: (0.0009 * v.0).clamp(-0.25, 0.25) + 0.04 * dmath::sin(TAU * s.t / s.beat),
                left: f < 0.0,
                // (its second arrow is gone when the fruit has become a cherry)
                feather: s.pose.fruit != 3,
                k: (1.0, 1.0),
            }),
        }
    }

    /// How open the bow is at `t`, for a shot that has not gone.
    fn open(sh: &Shot, t: f64) -> f64 {
        if t < sh.t0 {
            return STRUNG * ss(sh.begins(), sh.t0, t);
        }
        // fast at first, slow at the end, and dead still in the hush
        let u = ((t - sh.t0) / (sh.hush - sh.t0).max(1e-6)).clamp(0.0, 1.0);
        let v = 1.0 - u;
        STRUNG + (1.0 - STRUNG) * (1.0 - v * v * v)
    }

    /// What it holds while it shoots.
    fn shoot(&self, s: &Scene<'_>, sh: &Shot) -> Hands {
        let (t, b) = (s.t, sh.beat);
        let back = Shots::walk(s);
        let c = s.me_px();
        let gone = sh.gone();
        let mut h = back;
        let kind = sh.fruit.clamp(0, 3) as usize;
        let len = |c: P2, target: P2| {
            (dist(c, target) - FRUIT[kind].2 + 25.0)
                .min([128.0, 140.0, 152.0, 128.0][kind])
                .max(64.0)
        };
        // the bow
        let aim = if t < gone {
            angle(c, self.target(s))
        } else {
            self.aim(s, gone, sh.fruit)
        };
        let out = ss(sh.begins(), sh.t0 - 0.12 * b, t) * (1.0 - ss(gone + 0.55 * b, gone + 0.85 * b, t));
        let open = if t < gone {
            Shots::open(sh, t)
        } else {
            lerp(1.0, STRUNG, ((t - gone) / 0.066).min(1.0)) * (0.2 + 0.8 * out)
        };
        if let (true, Some((on_back, _))) = (out > 0.0, back.bow) {
            let mut bow = Bow::held(&STD, c, lerp_a(on_back.alpha, aim, out), open, 48.0 * out, 7.0 * out);
            bow.grip = lerp_p(on_back.grip, bow.grip, out);
            bow.k = lerp(SMALL, 1.0, if t < gone { pop(out) } else { out });
            // (it keeps the end that was down, down)
            bow.wob = twang(t - gone, 14.0);
            h.bow = Some((bow, false));
        }
        let sway = 0.06 * dirp(aim).0;
        if let Some(hat) = &mut h.hat {
            hat.left = dirp(aim).0 < 0.0;
            hat.th = sway * out;
            // it jumps with the shot
            let jump = (t - gone) / 0.32;
            if (0.0..1.0).contains(&jump) {
                hat.at.1 -= 11.0 * dmath::sin(PI * jump);
                hat.th -= 0.35 * dirp(aim).0 * dmath::sin(PI * jump);
            }
            self.mind(s, sh, hat);
        }
        h.arrow = self.arrow(s, sh, &h, aim, len(c, self.target(s)), out);
        h
    }

    /// Where its one arrow is in this shot.
    fn arrow(&self, s: &Scene<'_>, sh: &Shot, h: &Hands, aim: f64, len: f64, out: f64) -> Option<(Arrow, bool)> {
        let (t, b) = (s.t, sh.beat);
        let c = s.me_px();
        let bow = h.bow.map(|b| b.0)?;
        let on_back = Shots::walk(s).arrow;
        if t < sh.gone() {
            if t < sh.t0 - 0.2 * b {
                return on_back;
            }
            let u = ss(sh.t0 - 0.2 * b, sh.t0, t);
            return Some((Arrow::from(bow.nock(), aim, lerp(70.0, len, u)), true));
        }
        if let Some(u) = &sh.up
            && sh.thunk.is_none()
            && let Some(a) = self.fallen(s, sh, u)
        {
            return a;
        }
        if let Some(p) = &sh.pop
            && t >= p.t
        {
            // held up high: it is its arrow
            let u = ((t - p.t) / (p.lands - p.t).max(1e-6)).clamp(0.0, 1.0);
            let from = angle_of(s, p.at, s.me);
            let a = lerp_a(from + PI, -PI / 2.0, ss(0.0, 0.35, u));
            let at = (c.0 + 20.0 * dirp(aim).0.signum() * (1.0 - ss(0.75, 1.0, u)), c.1 - 14.0);
            let d = dirp(a);
            return Some((Arrow::new((at.0 + d.0 * 62.0, at.1 + d.1 * 62.0), a, 104.0), true));
        }
        if let Some(m) = &sh.miss
            && t >= m.t
        {
            return self.missed(s, sh, m, aim);
        }
        let Some(k) = &sh.thunk else {
            return on_back.filter(|_| out <= 0.0);
        };
        if t < k.t {
            // in the air: along the line to the fruit, and at the end of it down into the ball
            let from = Arrow::from(self.nock_at(s, sh), aim, len);
            let u = ((t - sh.gone()) / (k.t - sh.gone()).max(1e-6)).clamp(0.0, 1.0);
            let e = s.foe_px();
            let into = angle(c, e);
            let d = dirp(into);
            let goal = (e.0 - d.0 * 8.0, e.1 - d.1 * 8.0);
            let mut a = from;
            a.tip = lerp_p(from.tip, goal, u);
            a.tip.1 -= 14.0 * dmath::sin(PI * u);
            a.alpha = lerp_a(aim, into, ss(0.35, 1.0, u));
            a.len = len * if u < 0.5 { 1.3 } else { 1.0 };
            return Some((a, true));
        }
        Some((self.stuck(s, sh, k.t, k.nailed), true))
    }

    /// The nock as the bow was drawn when it let go.
    fn nock_at(&self, s: &Scene<'_>, sh: &Shot) -> P2 {
        let c = px(s.cam(), s.was(s.k, sh.gone()), R);
        Bow::held(&STD, c, self.aim(s, sh.gone(), sh.fruit), 1.0, 48.0, 7.0).nock()
    }

    /// The arrow in the enemy: the way the fight says, and it hums.
    fn stuck(&self, s: &Scene<'_>, sh: &Shot, since: f64, nailed: bool) -> Arrow {
        let t = s.t;
        let e = s.foe_px();
        let way = s.angle_px(s.foe, s.pose.way);
        let c = s.me_px();
        // when the Cello hangs on it, it points from one to the other
        let a = match sh.caught {
            Some(z) if t >= z - 0.1 => lerp_a(way, angle(c, e), ss(z - 0.1, z, t)),
            _ => way,
        };
        let d = dirp(a);
        let mut arrow = Arrow::new((e.0 - d.0 * 9.0, e.1 - d.1 * 9.0), a, 88.0);
        arrow.head = Tip::In;
        arrow.bend = quiver(t - since, nailed);
        for &tick in &sh.ticks {
            arrow.bend += 0.7 * quiver(t - tick, false);
        }
        arrow
    }

    /// The arrow that hit nobody.
    fn missed(&self, s: &Scene<'_>, sh: &Shot, m: &Miss, aim: f64) -> Option<(Arrow, bool)> {
        let (t, c) = (s.t, s.me_px());
        if let Some(&out) = sh.heaves.get(2)
            && t >= out
        {
            let d = dirp(-PI / 2.0);
            let side = 20.0 * dirp(aim).0.signum();
            return Some((
                Arrow::new((c.0 + side + d.0 * 62.0, c.1 - 14.0 + d.1 * 62.0), -PI / 2.0, 104.0),
                true,
            ));
        }
        let goal = px(s.cam(), m.at, if m.wall { 1.15 * R } else { 0.03 });
        let way = s.angle_px(m.at, m.way);
        // in the floor it leans, its feathers toward the bow it came from
        let a = if m.wall { way } else { lerp_a(way, PI / 2.0, 0.38) };
        let u = ((t - m.t) / 0.09).clamp(0.0, 1.0);
        if u < 1.0 && sh.up.is_none() {
            let from = Arrow::from(self.nock_at(s, sh), aim, ARROW);
            let mut arrow = from;
            arrow.tip = lerp_p(lerp_p(from.tip, goal, 0.6), goal, u);
            arrow.alpha = lerp_a(aim, a, u);
            return Some((arrow, true));
        }
        let mut arrow = Arrow::new(goal, if sh.up.is_some() { PI / 2.0 } else { a }, 92.0);
        arrow.head = Tip::In;
        arrow.bend = quiver(t - m.t - 0.09, false);
        for &h in &sh.heaves {
            arrow.bend += quiver(t - h, false);
        }
        Some((arrow, m.wall))
    }

    /// The arrow that went straight up: `Some(None)`, it is out of the picture.
    fn fallen(&self, s: &Scene<'_>, sh: &Shot, u: &Up) -> Option<Option<(Arrow, bool)>> {
        let t = s.t;
        if t < u.land {
            let q = (t - u.t) / 0.22;
            if q < 1.0 {
                let c = s.me_px();
                let y = c.1 - 60.0 - 520.0 * q * q;
                return Some(Some((Arrow::new((c.0, y), -PI / 2.0, 1.3 * ARROW), true)));
            }
            let Some((_, at)) = u.shadow else {
                return Some(None);
            };
            let q = 1.0 - (u.land - t) / 0.12;
            if q < 0.0 {
                return Some(None);
            }
            let g = if u.own { self.hat_top(s) } else { px(s.cam(), at, R) };
            return Some(Some((
                Arrow::new((g.0, g.1 - 420.0 * (1.0 - q)), PI / 2.0, 1.3 * ARROW),
                true,
            )));
        }
        let (_, _, hit) = u.down?;
        if u.own {
            let g = if hit {
                self.hat_top(s)
            } else {
                px(s.cam(), u.down?.1, 0.03)
            };
            let mut a = Arrow::new((g.0, g.1 + if hit { 16.0 } else { 0.0 }), PI / 2.0, 84.0);
            a.head = Tip::In;
            a.bend = quiver(t - u.land, false);
            return Some(Some((a, true)));
        }
        if hit && sh.pop.is_none_or(|p| t < p.t) {
            // it stands in the enemy's glass; then the Cello has it by the feathers
            let mut a = self.stuck(s, sh, u.land, false);
            let v = ss(u.land + 0.12, u.land + 0.5, t);
            let e = s.foe_px();
            a.alpha = lerp_a(PI / 2.0, a.alpha, v);
            let d = dirp(a.alpha);
            a.tip = (e.0 - d.0 * 9.0, e.1 - d.1 * 9.0);
            return Some(Some((a, true)));
        }
        None
    }

    fn hat_top(&self, s: &Scene<'_>) -> P2 {
        let c = s.me_px();
        (c.0, c.1 - s.ball_r(s.me) - 22.0)
    }

    /// The wood of the bow: it has it by the frog and knocks with the tip.
    fn knock(&self, s: &Scene<'_>, w: &Wood) -> Hands {
        let (t, b) = (s.t, self.beat);
        let mut h = Shots::walk(s);
        let c = s.me_px();
        let e = s.foe_px();
        let to = angle(c, e);
        let side = if dirp(to).0 >= 0.0 { -1.0 } else { 1.0 };
        let u = (t - w.t0) / b;
        // up over its shoulder, down, up again, down, home
        let raise = |u: f64| 1.0 - (1.0 - u) * (1.0 - u);
        let off = if u < -0.12 {
            1.75 * raise(((u + 0.5) / 0.38).clamp(0.0, 1.0))
        } else if u < 0.0 {
            1.75 * (1.0 - ((u + 0.12) / 0.12) * ((u + 0.12) / 0.12))
        } else if u < 0.36 {
            1.2 * raise((u / 0.3).min(1.0))
        } else if u < 0.5 {
            1.2 * (1.0 - ((u - 0.36) / 0.14) * ((u - 0.36) / 0.14))
        } else {
            1.6 * ss(0.62, 1.2, u)
        };
        let way = to + side * off;
        let long = lerp(SMALL, 0.8, ss(-0.5, -0.2, u) * (1.0 - ss(0.9, 1.3, u)));
        let d = dirp(way);
        let far = 12.0 + 90.0 * long;
        let mut bow = Bow::laid(&STD, (c.0 + d.0 * far, c.1 + d.1 * far), way, side > 0.0);
        bow.k = long;
        if let Some((home, _)) = h.bow {
            let back = ss(0.95, 1.35, u);
            bow.grip = lerp_p(bow.grip, home.grip, back);
            if back >= 1.0 {
                return h;
            }
        }
        h.bow = Some((bow, true));
        h
    }

    /// Where the fruit is on the enemy's head, leaning the way it is carried.
    pub(super) fn sits(&self, s: &Scene<'_>, kind: i64) -> Fruit {
        let at = Shots::head(s);
        let v = s.speed(1 - s.k);
        let far = if kind == 2 { 0.6 } else { 1.0 };
        Fruit {
            kind,
            at,
            th: far * (-0.0011 * v.0).clamp(-0.4, 0.4),
            k: (1.0, 1.0),
            over: None,
        }
    }

    /// Where the board stands: outside the ring, under the ropes of its own side, where nobody fights.
    fn board_at(s: &Scene<'_>) -> P2 {
        let corner: W2 = if s.k == 0 { [-A, A] } else { [A, -A] };
        let c = px(s.cam(), corner, 0.0);
        (c.0 + if s.k == 0 { 38.0 } else { -38.0 }, c.1 + 76.0)
    }

    /// The board that counts: fruit hit, of arrows shot.
    fn draw_board(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(i) = self.board.partition_point(|b| b.0 <= s.t).checked_sub(1) else {
            return;
        };
        if self.big.is_some_and(|(a, z)| (a..z).contains(&s.t)) {
            return;
        }
        let (at, hits, tries) = self.board[i];
        let age = s.t - at;
        let c = Shots::board_at(s);
        let says = format!("{hits}/{tries}");
        let w = text_w(&says, 3) as f64 / 2.0 + 6.0;
        // it turns over with every shot
        let flip = if i == 0 {
            pop(age / 0.3)
        } else {
            dmath::cos(PI * (1.0 - (age / 0.22).min(1.0))).abs().max(0.12)
        };
        let hh = 15.0 * flip;
        // its two legs
        for x in [-0.55 * w, 0.55 * w] {
            for (wide, col) in [(5.0, EDGE), (2.4, PALE)] {
                line(arr, (c.0 + x, c.1), (c.0 + 1.25 * x, c.1 + 27.0), wide, col, 1.0);
            }
        }
        let was = (age < 0.11 && i > 0).then(|| self.board[i - 1]);
        for (g, col) in [(4.0, EDGE), (3.0, PALE), (1.0, EDGE), (0.0, [58.0, 34.0, 40.0])] {
            for y in (c.1 - hh - g).round() as i64..(c.1 + hh + g).round() as i64 {
                for x in (c.0 - w - g).round() as i64..(c.0 + w + g).round() as i64 {
                    put(arr, x, y, col, 1.0);
                }
            }
        }
        if flip > 0.5 {
            let says = was.map_or(says, |b| format!("{}/{}", b.1, b.2));
            chalk(arr, &says, c, 3, flip);
        }
    }

    /// The crosshair: always on the fruit, and it never holds still. `k`: how strong it is.
    fn draw_cross(arr: &mut Img<f32>, at: P2, r: f64, shake: f64, t: f64, k: f64) {
        let n = (30.0 * t).floor() as u64;
        let c = (
            at.0 + shake * (2.0 * rnd(9100 + n, 1) - 1.0),
            at.1 + shake * (2.0 * rnd(9100 + n, 2) - 1.0),
        );
        for (w, col) in [(3.4, EDGE), (1.5, [255.0, 58.0, 58.0])] {
            let m = 40;
            for i in 0..m {
                let (a, b) = (TAU * f64::from(i) / f64::from(m), TAU * f64::from(i + 1) / f64::from(m));
                let (p, q) = (dirp(a), dirp(b));
                line(
                    arr,
                    (c.0 + r * p.0, c.1 + r * p.1),
                    (c.0 + r * q.0, c.1 + r * q.1),
                    w,
                    col,
                    k,
                );
            }
            for i in 0..4 {
                let d = dirp(f64::from(i) * PI / 2.0);
                line(
                    arr,
                    (c.0 + (r - 5.0) * d.0, c.1 + (r - 5.0) * d.1),
                    (c.0 + (r + 6.0) * d.0, c.1 + (r + 6.0) * d.1),
                    w,
                    col,
                    k,
                );
            }
        }
    }

    /// What it does after this shot, and for how long already (from 0 to 1).
    fn manner(&self, sh: &Shot, t: f64) -> Option<(Manner, f64)> {
        let k = sh.thunk.as_ref()?;
        let u = (t - k.t - MINDS) / (2.0 * sh.beat);
        (0.0..1.0).contains(&u).then(|| (MANNERS[sh.count % MANNERS.len()], u))
    }

    /// The hat after the shot: how it makes out that nothing has happened, or the fright when it has hit nobody at all.
    fn mind(&self, s: &Scene<'_>, sh: &Shot, hat: &mut Hat) {
        let side = if hat.left { -1.0 } else { 1.0 };
        if let Some((what, u)) = self.manner(sh, s.t) {
            let on = ss(0.0, 0.13, u) * (1.0 - ss(0.84, 1.0, u));
            match what {
                Manner::Hides => {
                    hat.at.1 += 17.0 * on;
                    hat.th += side * 0.1 * on;
                    hat.k = (1.0 + 0.14 * on, 1.0 + 0.06 * on);
                }
                Manner::Whistles => {
                    if on > 0.5 {
                        hat.left = !hat.left;
                    }
                    hat.at.0 -= side * 3.0 * on;
                    hat.th -= side * (0.26 + 0.07 * dmath::sin(TAU * 3.0 * u)) * on;
                }
                Manner::Lifts => lift(hat, side, u),
            }
        }
        if let Some(m) = &sh.miss {
            let u = (s.t - m.t - 0.35) / 0.5;
            if (0.0..1.0).contains(&u) {
                hat.at.1 -= 34.0 * dmath::sin(PI * u);
                hat.th += side * TAU * u;
            }
        }
    }

    /// The scarf it shoots its sixth arrow with.
    fn draw_scarf(&self, s: &Scene<'_>, sh: &Shot, arr: &mut Img<f32>) {
        let on = ss(sh.begins(), sh.t0 - 0.1 * sh.beat, s.t)
            * (1.0 - ss(sh.gone() + 0.9 * sh.beat, sh.gone() + 1.1 * sh.beat, s.t));
        if on <= 0.0 {
            return;
        }
        let c = s.me_px();
        let r = s.ball_r(s.me) + 2.0;
        let y0 = c.1 - 9.0;
        for y in -5..=5_i64 {
            let yy = y0 + y as f64;
            let half = (r * r - (yy - c.1) * (yy - c.1)).max(0.0).sqrt() * on;
            for x in (c.0 - half) as i64..=(c.0 + half) as i64 {
                let col = if y.abs() == 5 {
                    EDGE
                } else if y < -1 {
                    [250.0, 96.0, 96.0]
                } else {
                    [206.0, 40.0, 60.0]
                };
                put(arr, x, yy as i64, col, 1.0);
            }
        }
        // its two ends fly behind it
        let back = if Shots::facing(s) > 0.0 { -1.0 } else { 1.0 };
        for i in 0..2 {
            let a = 0.35 + 0.5 * f64::from(i) + 0.25 * dmath::sin(9.0 * s.t + 2.0 * f64::from(i));
            let p = (c.0 + back * r, y0);
            let q = (p.0 + back * 17.0 * dmath::cos(a) * on, p.1 + 17.0 * dmath::sin(a) * on);
            line(arr, p, q, 6.0, EDGE, 1.0);
            line(arr, p, q, 3.6, [226.0, 58.0, 70.0], 1.0);
        }
    }
}

/// Figures on the dark of a board, without an edge: `sc` pixels to a dot, `flip` how far the board is turned. (A nought is
/// written as an O: the font's has a stroke through it, and next to the board's own stroke nobody could read it.)
fn chalk(arr: &mut Img<f32>, says: &str, c: P2, sc: i64, flip: f64) {
    let x0 = (c.0 - text_w(says, sc) as f64 / 2.0).round() as i64;
    for (n, ch) in says.chars().enumerate() {
        let Some(g) = super::pen::letter(if ch == '0' { 'O' } else { ch }) else {
            continue;
        };
        for (gy, row) in g.iter().enumerate() {
            let y = |v: usize| (c.1 + (v as f64 - 3.5) * sc as f64 * flip).round() as i64;
            for (gx, _) in row.iter().enumerate().filter(|(_, on)| **on) {
                let x = x0 + (6 * n + gx) as i64 * sc;
                for yy in y(gy)..y(gy + 1) {
                    for xx in x..x + sc {
                        put(arr, xx, yy, SAID[usize::from(gy >= 3)], 1.0);
                    }
                }
            }
        }
    }
}

/// The angle on the picture from ring place `a` to ring place `b`.
fn angle_of(s: &Scene<'_>, a: W2, b: W2) -> f64 {
    angle(px(s.cam(), a, R), px(s.cam(), b, R))
}

impl Act for Shots {
    fn read(&mut self, e: &Event) {
        let t = e.t;
        match e.kind.as_str() {
            "ce_plant" => self.shots.push(Shot {
                t0: e.f(3),
                to: [e.f(4), e.f(5)],
                fruit: e.i(7),
                hush: e.f(8),
                hit: e.f(9),
                blind: e.i(10) == 1,
                count: 0,
                ..Shot::default()
            }),
            "ce_lock" => {
                let hit = e.f(7);
                if let Some(s) = self.last() {
                    s.hush = t;
                    s.hit = hit;
                }
            }
            "ce_loose" => {
                let n = e.i(8);
                if let Some(s) = self.last() {
                    s.loose = Some(t);
                }
                self.board.push((t + 0.05, 0, n));
            }
            "ce_thunk" => {
                let cherry = e.i(12) == 3;
                let count = if cherry {
                    self.cherries += 1;
                    self.cherries - 1
                } else {
                    (e.i(11) - 1).max(0) as usize
                };
                let th = Thunk {
                    t,
                    way: dmath::atan2(e.f(6), e.f(5)),
                    there: e.f(9),
                    nailed: e.i(10) == 1,
                };
                if let Some(s) = self.last() {
                    s.thunk = Some(th);
                    s.count = count;
                }
            }
            "ce_nail" => {
                let at = [e.f(3), e.f(4)];
                if let Some(s) = self.last() {
                    s.nail = Some((t, at));
                }
            }
            "ce_tick" => {
                if let Some(s) = self.last() {
                    s.ticks.push(t);
                }
            }
            "ce_caught" => {
                if let Some(s) = self.last() {
                    s.caught = Some(t);
                }
            }
            "ce_pop" => {
                let p = Pop {
                    t,
                    at: [e.f(3), e.f(4)],
                    nailed: e.i(7) == 1,
                    lands: e.f(10),
                };
                if let Some(s) = self.last() {
                    s.pop = Some(p);
                }
            }
            "ce_miss" => {
                let m = Miss {
                    t,
                    hang: [e.f(3), e.f(4)],
                    way: dmath::atan2(e.f(6), e.f(5)),
                    at: [e.f(7), e.f(8)],
                    wall: e.i(9) == 1,
                };
                if let Some(s) = self.last() {
                    s.miss = Some(m);
                }
            }
            "ce_heave" => {
                if let Some(s) = self.last() {
                    s.heaves.push(t);
                }
            }
            "ce_up" => {
                let u = Up {
                    t,
                    land: e.f(5),
                    own: e.i(6) == 1,
                    shadow: None,
                    down: None,
                };
                // (an arrow that goes up is an arrow shot)
                self.board.push((t + 0.05, 0, self.board.last().map_or(0, |b| b.2) + 1));
                if let Some(s) = self.last() {
                    s.up = Some(u);
                }
            }
            "ce_shadow" => {
                let at = [e.f(3), e.f(4)];
                if let Some(u) = self.last().and_then(|s| s.up.as_mut()) {
                    u.shadow = Some((t, at));
                }
            }
            "ce_down" => {
                let d = (t, [e.f(3), e.f(4)], e.i(6) == 1);
                if let Some(u) = self.last().and_then(|s| s.up.as_mut()) {
                    u.down = Some(d);
                }
            }
            "ce_off" => {
                if let Some(s) = self.last()
                    && s.ends() > t
                {
                    s.off = Some(t);
                }
            }
            "ce_wood" => {
                let i = e.i(3).clamp(0, 1) as usize;
                let knock = Some((t, [e.f(4), e.f(5)], e.i(8) == 1));
                if i == 0 {
                    self.woods.push(Wood {
                        t0: t,
                        knocks: [knock, None],
                    });
                } else if let Some(w) = self.woods.last_mut() {
                    w.knocks[1] = knock;
                }
            }
            "cea_start" | "ceb_start" | "cec_start" => {
                // a special takes the arrow whatever became of the shot
                if let Some(s) = self.last()
                    && s.ends() > t
                {
                    s.off = Some(t);
                }
                self.specials.push((t, f64::MAX));
            }
            "cea_end" | "ceb_end" | "cec_end" => {
                if let Some(s) = self.specials.last_mut() {
                    s.1 = t;
                }
                if e.kind == "cec_end" {
                    self.cherry = Some(t);
                }
            }
            "cec_bull" => self.board.push((t, 1, self.board.last().map_or(0, |b| b.2) + 1)),
            _ => {}
        }
        // (after BULLSEYE! the one hit stays on the board)
        if let [.., a, b] = &mut self.board[..] {
            b.1 = b.1.max(a.1);
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        let g = &p.show.grid;
        self.beat = g.beat;
        self.side = k;
        self.ko = p.t_ko;
        for s in &mut self.shots {
            s.beat = g.beat;
        }
        self.board.insert(0, (g.t_fight + 0.3, 0, 0));
        // (the big board of BULLSEYE! turns over first)
        for i in 1..self.board.len() {
            if self.board[i].1 > self.board[i - 1].1 {
                let next = self.board.get(i + 1).map_or(f64::MAX, |n| n.0 - 0.01);
                let bull = self.board[i].0;
                self.board[i].0 = (bull + super::last::COUNTS * g.beat).min(next);
                self.big = Some((bull, bull + super::last::BIG * g.beat));
            }
        }
        // the fruit: the first before the bell, a bigger one before the shot that is aimed at it
        let b = g.beat;
        let mut on = Toss {
            t: g.t_fight - 2.1 * b,
            there: g.t_fight - 0.7 * b,
            kind: self.shots.first().map_or(0, |s| s.fruit),
            before: None,
        };
        self.tosses.push(on);
        // (the big apple has taken the fruit of before with it)
        let cherry = self.cherry.map(|t| Toss {
            t,
            there: t + 0.8 * b,
            kind: 3,
            before: None,
        });
        for s in &self.shots {
            if let Some(c) = cherry.filter(|c| on.kind != 3 && c.t <= s.t0) {
                on = c;
                self.tosses.push(on);
            }
            if s.fruit != on.kind {
                let there = s.t0 - 0.55 * b;
                on = Toss {
                    t: there - 0.8 * b,
                    there,
                    kind: s.fruit,
                    before: Some(on.kind),
                };
                self.tosses.push(on);
            }
        }
        self.tosses.extend(cherry.filter(|_| on.kind != 3));
        // the end has its own say on the board
        let (_, hits, tries) = self.board.last().copied().unwrap_or_default();
        self.board.extend(super::finale::board(p, k, hits, tries));
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let b = self.beat;
        if self.special(t) {
            return None;
        }
        if own {
            let mut ball = Ball::up(pose.me_z);
            if let Some(sh) = self.shot(t) {
                // it lands on its spike, and the shot throws it back
                let down = t - sh.t0;
                if (0.0..0.35).contains(&down) {
                    let q = 0.18 * spring(down, 4.0, 11.0);
                    ball = ball.squash(1.0 + q, 1.0 - q);
                }
                let gone = t - sh.gone();
                if (0.0..0.35).contains(&gone) {
                    let q = 0.13 * spring(gone, 5.0, 12.0);
                    ball = ball.squash(1.0 - q, 1.0 + q);
                }
                if let Some(u) = &sh.up
                    && let Some((d, _, true)) = u.down
                    && u.own
                    && t >= d
                {
                    let q = 0.3 * dmath::exp(-7.0 * (t - d));
                    ball = ball.squash(1.0 + 0.6 * q, 1.0 - q);
                }
            }
            return Some(ball);
        }
        let sh = self.shot(t)?;
        let mut ball = Ball::up(pose.foe_z);
        if let Some(k) = &sh.thunk
            && t >= k.t
        {
            let along = dirp(k.way - PI / 4.0).0.abs();
            // struck: flat against the arrow, and back into shape
            let q = 0.24 * spring(t - k.t, 5.0, 9.0) + sh.nail.map_or(0.0, |(n, _)| 0.3 * spring(t - n, 4.0, 7.0));
            let q = q * (2.0 * along - 1.0);
            ball = ball.squash(1.0 - q, 1.0 + q);
            if k.nailed && sh.pop.is_none_or(|p| t < p.t) && t > k.there {
                // it wriggles on the ropes
                let w = dmath::sin(TAU * 5.0 * (t - k.there));
                ball.off = [0.03 * w, -0.03 * w];
            }
        } else if t >= sh.hush && t < sh.hit {
            // it dares not move, and shakes
            let n = (30.0 * t).floor();
            let w = if n.rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
            ball.off = [0.022 * w, -0.022 * w];
        } else if t > sh.t0 && t < sh.hush {
            ball = ball.squash(1.0 + 0.02 * dmath::sin(40.0 * t), 1.0);
        }
        if let Some(p) = &sh.pop
            && t >= p.t
        {
            let q = 0.26 * spring(t - p.t, 4.0, 8.0);
            ball = ball.squash(1.0 - q, 1.0 + q);
        }
        let _ = b;
        Some(ball)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        if let Some(w) = self.wood(s.t)
            && self.shot(s.t).is_none_or(|sh| sh.begins() < w.t0 - 0.5 * self.beat)
        {
            return Some(self.knock(s, w));
        }
        Some(match self.shot(s.t) {
            Some(sh) => self.shoot(s, sh),
            None => Shots::walk(s),
        })
    }

    fn fruit(&self, s: &Scene<'_>) -> Option<Option<Fruit>> {
        let t = s.t;
        let i = self.tosses.iter().rposition(|f| f.t <= t)?;
        let f = &self.tosses[i];
        // on its way through the air
        if t < f.there {
            return Some(f.before.map(|kind| self.sits(s, kind)));
        }
        let mut fr = self.sits(s, f.kind);
        // it plops down, and hops with every blow
        let mut q = 0.4 * spring(t - f.there, 4.0, 9.0);
        if let Some(sh) = self.shot_before(t) {
            // (an arrow that comes down from the sky beside the enemy leaves the fruit where it is)
            if let Some(m) = &sh.miss
                && sh.up.is_none()
                && let Some(x) = self.left_hanging(s, m, fr)
            {
                return Some(Some(x));
            }
            for at in [sh.thunk.map(|k| k.t), sh.nail.map(|n| n.0), sh.pop.map(|p| p.t)]
                .into_iter()
                .flatten()
            {
                let age = t - at;
                if (0.0..0.34).contains(&age) {
                    let u = age / 0.34;
                    fr.at.1 -= 15.0 * 4.0 * u * (1.0 - u);
                    fr.th += 0.3 * dmath::sin(PI * u) * if rnd((at * 100.0) as u64, 3) < 0.5 { -1.0 } else { 1.0 };
                } else if (0.34..0.7).contains(&age) {
                    q += 0.22 * spring(age - 0.34, 4.5, 10.0);
                }
            }
            // it looks at the arrow, as far as a fruit can
            if t > sh.t0 && t < sh.gone() {
                fr.th += 0.05 * dmath::sin(26.0 * t);
            }
        }
        fr.k = (1.0 + 0.7 * q, 1.0 - q);
        Some(Some(fr))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.t;
        let mut v = Vec::new();
        if let Some(sh) = self.shot_before(t) {
            if (0.0..0.5).contains(&(t - sh.t0)) || sh.pop.is_some_and(|p| (0.0..0.5).contains(&(t - p.lands))) {
                v.push((f64::MAX, DUST));
            }
            if t >= sh.t0 && t < sh.gone().min(sh.ends()) + 0.2 {
                v.push((deep(s.cam(), s.me, R) + 0.03, SPIKE));
            }
            if sh.up.is_some_and(|u| u.shadow.is_some_and(|q| t >= q.0 && t < u.land)) {
                v.push((f64::MAX, FALLS));
            }
            if sh.miss.is_some_and(|m| !m.wall && t >= m.t) && self.shot(t).is_some() {
                v.push((f64::MAX, STUCK));
            }
        }
        v
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let t = s.t;
        let Some(sh) = self.shot_before(t) else {
            return;
        };
        match layer {
            DUST => {
                let seed = (sh.t0 * 60.0) as u64;
                dust_ring(arr, s.cam(), sh.to, t - sh.t0, 0.42, 9, 1.0, seed);
                if let Some(p) = &sh.pop {
                    dust_ring(arr, s.cam(), s.me, t - p.lands, 0.36, 7, 0.8, seed + 9);
                }
            }
            SPIKE => {
                // its endpin in the canvas
                let c = s.me_px();
                let y = c.1 + s.ball_r(s.me) + RING;
                let long = 12.0 * ss(sh.t0 - 0.05, sh.t0 + 0.04, t) * (1.0 - ss(sh.gone(), sh.gone() + 0.15, t));
                if long > 1.0 {
                    oval(arr, (c.0, y + long), 7.0, 2.6, INK, 0.45);
                    line(arr, (c.0, y - 3.0), (c.0, y + long), 5.0, EDGE, 1.0);
                    line(arr, (c.0, y - 3.0), (c.0, y + long - 1.0), 2.6, STEEL[0], 1.0);
                }
            }
            FALLS => {
                if let Some(u) = &sh.up
                    && let Some((from, at)) = u.shadow
                {
                    let q = ((t - from) / (u.land - from).max(1e-6)).clamp(0.0, 1.0);
                    let c = px(s.cam(), at, 0.0);
                    shadow(arr, c, lerp(6.0, 17.0, q), lerp(3.0, 8.0, q), 0.62);
                }
            }
            STUCK => {
                if let Some(m) = &sh.miss {
                    let c = px(s.cam(), m.at, 0.0);
                    oval(arr, c, 7.0, 3.0, INK, 0.5);
                }
            }
            _ => {}
        }
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let t = s.t;
        self.draw_board(s, arr);
        // a fruit on its way to the enemy's head, and the one it knocks off
        if let Some(i) = self.tosses.iter().rposition(|f| f.t <= t) {
            let f = &self.tosses[i];
            let long = f.there - f.t;
            if t < f.there && long > 0.0 {
                let u = (t - f.t) / long;
                let from = {
                    let c = s.me_px();
                    (c.0, c.1 - 30.0)
                };
                let at = arc(from, Shots::head(s), 60.0, u);
                draw_fruit(
                    arr,
                    &Fruit {
                        kind: f.kind,
                        at,
                        th: (1.0 - u) * -TAU,
                        k: (1.0, 1.0),
                        over: None,
                    },
                );
            }
            let age = t - f.there;
            if let Some(was) = f.before
                && (0.0..0.75).contains(&age)
            {
                let e = Shots::head(s);
                let way = if e.0 > 180.0 { -1.0 } else { 1.0 };
                let at = (e.0 + way * 90.0 * age, e.1 - 120.0 * age + 420.0 * age * age);
                draw_fruit(
                    arr,
                    &Fruit {
                        kind: was,
                        at,
                        th: way * 7.0 * age,
                        k: (1.0 - ss(0.5, 0.75, age), 1.0 - ss(0.5, 0.75, age)),
                        over: None,
                    },
                );
            }
        }
        if self.special(t) {
            return;
        }
        if let Some(w) = self.wood(t) {
            for k in w.knocks.iter().flatten().filter(|k| k.2) {
                let e = px(s.cam(), k.1, R);
                let c = px(s.cam(), s.was(s.k, k.0), R);
                let d = dirp(angle(e, c));
                let age = (t - k.0) / 0.16;
                if (0.0..1.0).contains(&age) {
                    star(
                        arr,
                        (e.0 + 20.0 * d.0, e.1 + 20.0 * d.1),
                        5.0,
                        22.0,
                        6,
                        age,
                        (k.0 * 97.0) as u64,
                        WHITE,
                    );
                }
            }
        }
        let Some(sh) = self.shot_before(t) else {
            return;
        };
        if sh.blind && self.shot(t).is_some() {
            self.draw_scarf(s, sh, arr);
        }
        // the crosshair, from the spike to the shot; it stays on the fruit a moment longer: that was the plan
        let since = (t - sh.gone()).max(0.0);
        if t >= sh.t0
            && since < 0.45
            && t < sh.ends().min(self.ko)
            && let Some(Some(f)) = self.fruit(s)
        {
            let u = ss(sh.t0, sh.hush, t);
            let (_, up, r) = FRUIT[sh.fruit.clamp(0, 3) as usize];
            Shots::draw_cross(
                arr,
                (f.at.0, f.at.1 - up),
                lerp(r + 22.0, 0.62 * r + 3.0, u),
                if since > 0.0 { 0.0 } else { lerp(5.0, 2.2, u) },
                t,
                if since > 0.0 {
                    0.75 - 0.75 * ss(0.2, 0.45, since)
                } else {
                    1.0
                },
            );
        }
        if let Some(k) = &sh.thunk {
            let e = px(s.cam(), s.was(1 - s.k, k.t), R);
            let age = (t - k.t) / 0.2;
            if (0.0..1.0).contains(&age) {
                star(arr, e, 14.0, 46.0, 9, age, (k.t * 91.0) as u64, [255.0, 236.0, 170.0]);
            }
            if let Some((n, at)) = sh.nail {
                let age = (t - n) / 0.24;
                if (0.0..1.0).contains(&age) {
                    star(arr, px(s.cam(), at, R), 20.0, 54.0, 8, age, (n * 89.0) as u64, WHITE);
                }
            }
            // away from the enemy: it sweats, or it whistles
            let c = s.me_px();
            let side = if c.0 < s.foe_px().0 { -1.0 } else { 1.0 };
            match self.manner(sh, t) {
                Some((Manner::Hides, _)) => {
                    for i in 0..3 {
                        sweat(arr, c, side, t - k.t - MINDS - 0.1 - 0.24 * f64::from(i));
                    }
                }
                Some((Manner::Whistles, _)) => {
                    for i in 0..3 {
                        tune(arr, c, side, t - k.t - MINDS - 0.08 - 0.21 * f64::from(i), i);
                    }
                }
                _ => {}
            }
        }
        if let Some(m) = &sh.miss {
            let c = s.me_px();
            for side in [-1.0, 1.0] {
                sweat(arr, c, side, t - m.t - 0.38);
            }
        }
        if let Some(p) = &sh.pop {
            let at = px(s.cam(), p.at, R);
            let age = (t - p.t) / 0.22;
            if (0.0..1.0).contains(&age) {
                star(
                    arr,
                    at,
                    12.0,
                    if p.nailed { 50.0 } else { 42.0 },
                    7,
                    age,
                    (p.t * 83.0) as u64,
                    [255.0, 220.0, 150.0],
                );
            }
        }
        if let Some(u) = &sh.up
            && let Some((d, _, true)) = u.down
            && u.own
        {
            // right through the hat
            let age = (t - d) / 0.24;
            if (0.0..1.0).contains(&age) {
                star(
                    arr,
                    self.hat_top(s),
                    12.0,
                    46.0,
                    8,
                    age,
                    (d * 79.0) as u64,
                    [255.0, 236.0, 170.0],
                );
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "ce_thunk" => Some(1.5),
            "ce_nail" => Some(1.7),
            "ce_pop" => Some(1.1),
            "ce_down" => Some(1.5),
            "ce_wood" if e.i(8) == 1 => Some(0.5),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "ce_nail" => Some(1.0),
            "ce_pop" if e.i(7) == 1 => Some(0.7),
            _ => None,
        }
    }
}

impl Shots {
    /// The fruit after a miss: it hangs where the head was, looks down, drops whole, bounces, and hops back on.
    fn left_hanging(&self, s: &Scene<'_>, m: &Miss, sits: Fruit) -> Option<Fruit> {
        let age = s.t - m.t;
        if !(0.0..1.25).contains(&age) {
            return None;
        }
        let c = px(s.cam(), m.hang, R);
        let foot = px(s.cam(), m.hang, 0.0);
        let hangs = (c.0, c.1 - s.ball_r(m.hang) + 1.0);
        let mut f = sits;
        f.th = 0.0;
        if age < 0.42 {
            f.at = (hangs.0, hangs.1 - 2.0);
            f.th = 0.12 * dmath::sin(38.0 * age);
            f.over = Some(foot.1 - hangs.1);
        } else if age < 0.62 {
            let u = (age - 0.42) / 0.2;
            f.at = lerp_p(hangs, foot, u * u);
            f.over = Some(foot.1 - f.at.1);
        } else if age < 0.86 {
            let u = (age - 0.62) / 0.24;
            f.at = arc(foot, foot, 14.0, u);
            f.k = (
                1.0 + 0.25 * spring(age - 0.62, 4.0, 12.0),
                1.0 - 0.3 * spring(age - 0.62, 4.0, 12.0),
            );
            f.over = Some(foot.1 - f.at.1);
        } else {
            let u = (age - 0.86) / 0.39;
            f.at = arc(foot, sits.at, 46.0, u);
            f.th = TAU * u;
        }
        Some(f)
    }
}

/// Draws the fruit, and its shadow when it is in the air by itself.
pub(super) fn draw_fruit(arr: &mut Img<f32>, f: &Fruit) {
    if let Some(up) = f.over {
        let k = 1.0 - 0.5 * (up / 70.0).clamp(0.0, 1.0);
        shadow(arr, (f.at.0, f.at.1 + up + 1.0), 18.0 * k, 7.0 * k, 0.4);
    }
    sprite(FRUIT[f.kind.clamp(0, 3) as usize].0).draw(
        arr,
        f.at,
        &Put {
            k: f.k,
            th: f.th,
            pale: true,
            ..Put::default()
        },
    );
}

/// Draws its hat.
pub(super) fn draw_hat(arr: &mut Img<f32>, h: &Hat) {
    sprite(if h.feather { "HAT" } else { "HAT_BARE" }).draw(
        arr,
        h.at,
        &Put {
            k: h.k,
            left: h.left,
            th: h.th,
            pale: true,
            ..Put::default()
        },
    );
}

/// It lifts its hat, `u` from 0 to 1: up, two little bows with it, and back on.
pub(super) fn lift(hat: &mut Hat, side: f64, u: f64) {
    let on = ss(0.0, 0.16, u) * (1.0 - ss(0.82, 1.0, u));
    hat.at.0 += side * 9.0 * on;
    hat.at.1 -= 21.0 * on;
    hat.th += side * (0.38 + 0.2 * dmath::sin(TAU * 2.0 * u)) * on;
}

/// A note it whistles, `age` seconds old, flying up from its ball at `c`; the second of three is a pair.
fn tune(arr: &mut Img<f32>, c: P2, side: f64, age: f64, i: i32) {
    if !(0.0..0.75).contains(&age) {
        return;
    }
    let k = pop(age / 0.12);
    let a = 1.0 - ss(0.55, 0.75, age);
    let at = (
        c.0 + side * (30.0 + 26.0 * age + 5.0 * dmath::sin(9.0 * age + 2.0 * f64::from(i))),
        c.1 - 6.0 - 74.0 * age,
    );
    let heads: &[f64] = if i == 1 { &[-6.0, 6.0] } else { &[0.0] };
    // a dark edge first, or it is lost on a bright floor
    for (w, col) in [(2.0, EDGE), (0.0, SAID[0])] {
        for &x in heads {
            let (hx, hy) = (at.0 + k * x, at.1);
            oval(arr, (hx, hy), 4.4 * k + w, 3.4 * k + w, col, a);
            line(
                arr,
                (hx + 3.4 * k, hy),
                (hx + 3.4 * k, hy - 15.0 * k),
                2.0 + 2.0 * w,
                col,
                a,
            );
        }
        let top = at.1 - 15.0 * k;
        if i == 1 {
            line(arr, (at.0 - 2.6 * k, top), (at.0 + 9.4 * k, top), 3.4 + 2.0 * w, col, a);
        } else {
            line(
                arr,
                (at.0 + 3.4 * k, top),
                (at.0 + 9.6 * k, top + 6.0 * k),
                2.6 + 2.0 * w,
                col,
                a,
            );
        }
    }
}

/// A drop of sweat flying off somebody at `c`: `age` seconds old.
pub(super) fn sweat(arr: &mut Img<f32>, c: P2, side: f64, age: f64) {
    if !(0.0..0.5).contains(&age) {
        return;
    }
    let at = (
        c.0 + side * (20.0 + 44.0 * age),
        c.1 - 20.0 - 60.0 * age + 210.0 * age * age,
    );
    round(at, 3.2, 4.2, |x, y, _| put(arr, x, y, EDGE, 0.9));
    round(at, 2.0, 3.0, |x, y, _| put(arr, x, y, [150.0, 220.0, 255.0], 1.0));
}
