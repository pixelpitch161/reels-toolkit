//! What a show is told: its turn as the record has it ([`Strike`]), and what a ball wears ([`Worn`]). Every point and
//! length is in balls, every time is seen from the one: a show never looks at the record itself.

use std::sync::Arc;

use bf_barfight::kit::Level;
use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::shot::Trace;
use bf_barfight::world::StatusKind;
use bf_barfight::{Hit as Landed, HitKind, Match, Play, Turn, flight};

use super::fx::Struck;
use super::geom::{P, angle, dist, polar, seg};
use crate::camera::V3;
use crate::page::balls::a_glass;
use crate::page::lit::lifted;
use crate::page::{Draw, Leaves, lengths, point_along, ring_of, way_flown};

/// A ball standing on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    /// Which ball of the match.
    pub ball: usize,
    /// Its middle.
    pub at: P,
    /// Whether it stands under a dome already as the turn begins: a special that gives domes gives this one none, and
    /// shows it lock again instead.
    pub domed: bool,
}

/// What a shot lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// A ball: its hit is one of [`Strike::blows`].
    Ball,
    /// The dome of a ball, which takes it whole and breaks.
    Dome,
    /// A note, which it is stopped by and bites: only in a record of the old rules, today no note stops a shot.
    Note,
    /// The bare page: nothing stopped it.
    Page,
}

/// One thing the shooter's shot sends flying, from the ball it leaves to where it lands: a burst has one an eighth, a
/// chain one a jump, a split one a piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    /// Which it is, from 0.
    pub i: usize,
    /// Whether it leaves from a hit (a chain's jump, a split's piece) and not from the shooter.
    pub from_hit: bool,
    /// Seconds since it left (negative before).
    pub gone: f64,
    /// Seconds since it landed (negative before).
    pub age: f64,
    /// How far through its flight it is: 0 until it leaves, 1 from its landing on.
    pub u: f64,
    /// Where its head is: at its start until it leaves, past its landing where it flies on.
    pub head: P,
    /// Which way its head flies.
    pub way: f64,
    /// How long its way is up to where it lands, in balls.
    pub len: f64,
    /// What it lands on: on a note or a dome the same thing strikes, smaller.
    pub on: On,
    /// How far along its way its head is, in balls.
    flown: f64,
    pts: Arc<[P]>,
    along: Arc<[f64]>,
}

impl Shot {
    /// Whether it is in the air now.
    pub fn flies(&self) -> bool {
        self.gone >= 0.0 && self.age < 0.0
    }

    /// Its whole way, on past where it lands to where it ends.
    pub fn line(&self) -> &[P] {
        &self.pts
    }

    /// Where its way ends (a beam's far edge of the page).
    pub fn end(&self) -> P {
        self.pts.last().copied().unwrap_or(self.head)
    }

    /// The point `u` of the way from its start (0) to where it lands (1), and the angle the way runs at there. For a
    /// flight at another pace than the even one [`Shot::head`] has: `at(ei(shot.u))` starts slow and rushes in.
    pub fn at(&self, u: f64) -> (P, f64) {
        self.point(u.clamp(0.0, 1.0) * self.len)
    }

    /// The last `long` balls of its way behind its head, oldest first: what a trail is drawn along. Empty before it
    /// leaves.
    pub fn tail(&self, long: f64) -> Vec<P> {
        if self.gone <= 0.0 {
            return Vec::new();
        }
        self.stretch(self.flown - long, self.flown)
    }

    /// [`Shot::tail`] behind the point `u` of its way to its landing.
    pub fn tail_at(&self, u: f64, long: f64) -> Vec<P> {
        let s = u.clamp(0.0, 1.0) * self.len;
        self.stretch(s - long, s)
    }

    fn point(&self, s: f64) -> (P, f64) {
        let total = self.along.last().copied().unwrap_or(0.0);
        let at = |s: f64| along_way(&self.pts, &self.along, s.clamp(0.0, total));
        let (p, q) = (at(s - 0.1), at(s + 0.1));
        let way = if dist(p, q) > 1e-9 { angle(p, q) } else { self.way };
        (at(s), way)
    }

    fn stretch(&self, from: f64, to: f64) -> Vec<P> {
        let from = from.max(0.0);
        if to <= from {
            return Vec::new();
        }
        let mut out = vec![along_way(&self.pts, &self.along, from)];
        out.extend(
            (self.pts.iter().zip(self.along.iter()))
                .filter(|&(_, &s)| s > from && s < to)
                .map(|(&p, _)| p),
        );
        out.push(along_way(&self.pts, &self.along, to));
        out
    }
}

fn along_way(pts: &[P], along: &[f64], s: f64) -> P {
    let k = along.partition_point(|&a| a <= s);
    match (k.checked_sub(1).map(|i| (pts[i], along[i])), pts.get(k)) {
        (Some((p, a)), Some(&q)) if along[k] > a => {
            let u = (s - a) / (along[k] - a);
            (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u)
        }
        (Some((p, _)), _) => p,
        (None, _) => pts.first().copied().unwrap_or((0.0, 0.0)),
    }
}

/// How big a blow is, by how much of a whole ball's HP it takes: people tell three sizes apart, not a hundred.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    /// Under 15 %: one of several, a scratch.
    Small,
    /// Up to 35 %: a plain shot's.
    Middle,
    /// More, or one that pops the ball.
    Big,
}

/// A hit on a ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// Which it is among its turn's, from 0, and how many there are.
    pub i: usize,
    pub of: usize,
    /// The ball it hits, and that ball's middle.
    pub ball: usize,
    pub at: P,
    /// The point of the ball's rim it lands on (its middle, for one that comes from above).
    pub rim: P,
    /// The way it drives the ball.
    pub way: f64,
    /// Whether it comes from above (nothing flew at the ball over the page).
    pub above: bool,
    /// Seconds since it landed (negative before): it stands at 0 while the picture stands still on the one.
    pub age: f64,
    /// The same on the video's clock, which runs on while the picture stands still.
    pub now: f64,
    /// How long the picture stands still on it, seconds: a sixteenth for what lands on the one, 0 for what comes later.
    /// The ball is pressed that long and let go then: `now - held` is how long ago that was.
    pub held: f64,
    /// Which eighth of the hit bar it lands on, from 0.
    pub slot: usize,
    /// How hard it hits next to a plain shot: about 0.5 to 1.6.
    pub force: f64,
    /// How big a blow it is to the ball: what the shared hit's size goes by. A special's is never small; the last of
    /// three or more in a turn is a size up.
    pub size: Size,
    /// The struck ball's own colour: what is chipped off it.
    pub glass: V3,
    /// Whether it hits a ball of the shooter's own side: what it draws is red.
    pub friendly: bool,
    /// Whether the ball is gone from here with it, and its glass flies: it pops, or it is knocked to another place of the
    /// page ([`Blow::knocked`]). And whether that is the match's last pop.
    pub popped: bool,
    pub last: bool,
    /// Whether it knocks the ball away, mat and all: with one or two balls a side each has more than one glass, and one
    /// whose glass a turn has burst goes on in the next one at another place, a beat after the turn's last blow on it. To
    /// a show that is a ball that is gone ([`Blow::popped`]); the page draws the way it goes.
    pub knocked: bool,
    /// Whether the glass it hits bursts and the ball goes on in the next one. What its glass does is drawn by the page.
    pub shell: bool,
    /// Whether a dome took it whole, and broke.
    pub shielded: bool,
    /// Why the ball was hit: the shot itself, its blast, a jump, what flew on from a popped ball, a chord's note.
    pub kind: HitKind,
}

impl Blow {
    /// Whether it has landed.
    pub fn landed(&self) -> bool {
        self.age >= 0.0
    }

    /// Whether the glass it hits bursts: the ball pops, or goes on in its next one.
    pub fn bursts(&self) -> bool {
        self.shell || self.popped && !self.knocked
    }
}

/// A place a special marks on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: P,
    /// Its radius.
    pub r: f64,
    /// Seconds since it was marked (negative before).
    pub age: f64,
}

/// What a ball is given besides damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wear {
    /// A dome that takes the next hit whole.
    Shield,
    /// It is frozen and skips its next turn.
    Frozen,
    /// Its next shot is weaker.
    Weak,
    /// Damage left on it that goes off at the next turn's aim.
    Left,
    /// It got HP back (it wears nothing after).
    Healed,
}

/// Something the turn gives a ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Given {
    pub ball: usize,
    pub at: P,
    pub what: Wear,
    /// Seconds since it was given (negative before: a wind-up can already build it).
    pub age: f64,
    /// Seconds since it ended ([`Worn::ended`]): none before, so that what its end leaves on the page can be marked.
    pub ended: Option<f64>,
}

/// A wall the turn writes on the page (it rises out of the paper by itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub at: P,
    /// About how far it reaches from its middle.
    pub r: f64,
    /// Seconds since it was written (negative before).
    pub age: f64,
}

/// A turn, as its show is told it. It is called for every frame from the turn's aim (`b` = -4) through the one (`b` =
/// 0) to half a beat past the turn's end ([`super::LAST`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
    /// The video's time, seconds: for what moves all the time, also while the picture stands still (a flame's
    /// flicker, a tremble).
    pub t: f64,
    /// Seconds since the one (negative before). The picture stands still at 0 for a sixteenth: four frames show
    /// exactly this moment. Then it runs at twice its pace for a sixteenth and has caught up by the next eighth.
    pub age: f64,
    /// Seconds since the one on the video's clock, which runs on while the picture stands still: for what plays through
    /// the standstill.
    pub now: f64,
    /// Beats since the one: -4 at the aim, -1 a beat before the hit, 0 on it, 4 at the turn's end. An eighth is 0.5.
    pub b: f64,
    /// How long a beat is, seconds (about 0.35 to 0.65).
    pub beat: f64,
    /// This turn's own number, for what chance decides: the same in every frame, another in every turn.
    pub seed: u64,
    /// Which time it is that its side fires this same attack (the ordinary one, or the special of this level): 0 the first
    /// time, then 1 and 2 (2 and 1 in every second match), 3 ...: what an attack that is another one every time picks by
    /// (`s.nth % 3`).
    pub nth: usize,
    /// How long the picture stands still on the one, seconds: a sixteenth, or 0 for a turn in which nothing lands.
    pub held: f64,
    /// Which special it is; none for the ordinary attack. For a special that fires the enemy's last one back it is the
    /// level it copied, whose act draws it.
    pub level: Option<Level>,
    /// The ball that shoots, the side it is on (0 or 1), and its middle.
    pub who: usize,
    pub side: usize,
    pub me: P,
    /// Its side's colour, bright enough to be light, and its dark one.
    pub col: V3,
    pub dark: V3,
    /// The ball it aims at: none where it picks its own (a wave, every ball, a swarm).
    pub aim: Option<P>,
    /// Where it goes: its aim, else the middle of what it hits, else straight ahead of the shooter.
    pub to: P,
    /// The way its shot leaves the shooter: where a wind-up looks.
    pub way: f64,
    /// How far its blast reaches round where it lands (an area blast's ring, a big ring's, a crash's), in balls; 0 for
    /// one that has none.
    pub reach: f64,
    /// What flies (none for what comes from above).
    pub shots: Vec<Shot>,
    /// Its hits, in the order they land.
    pub blows: Vec<Blow>,
    /// The places it marks on the page (a special's).
    pub marks: Vec<Spot>,
    /// What it gives to balls (domes, ice, a charge left).
    pub given: Vec<Given>,
    /// The walls it writes.
    pub walls: Vec<Wall>,
    /// The balls standing as it lands: the other side's, and its own (itself among them).
    pub foes: Vec<Stand>,
    pub mates: Vec<Stand>,
    /// How big the page is, in balls.
    pub page: P,
}

impl Strike {
    /// How far through the beats from `b0` to `b1` it is, 0 to 1 (0 on the one, -4 at the aim).
    pub fn on(&self, b0: f64, b1: f64) -> f64 {
        seg(self.b, b0, b1)
    }

    /// Seconds since the beat `b` (negative before it).
    pub fn since(&self, b: f64) -> f64 {
        self.age - b * self.beat
    }

    /// Seconds since the eighth `slot` of the hit bar (0 is the one).
    pub fn since_eighth(&self, slot: usize) -> f64 {
        self.age - slot as f64 * self.beat / 2.0
    }

    /// Which way its side strikes across the page: 1 for the side on the left (to the right), -1 for the other. What is
    /// not turned by an angle is mirrored by it.
    pub fn dir(&self) -> f64 {
        if self.side == 0 { 1.0 } else { -1.0 }
    }

    /// Where the front of a wave is now in the page's row `y` (its x): it runs over the page at `speed` balls a beat
    /// (about 7), bent so that it meets every ball it hits itself on that ball's own hit (what a blow of it leads to
    /// comes later: the drink that flies on, a chord's note, the shot a dome throws back). Go through the rows for its
    /// whole line. From behind the shooter to past the far edge takes it about four beats.
    pub fn front(&self, y: f64, speed: f64) -> f64 {
        // how far ahead of a straight front it runs in each ball's row, the nearer rows counting most
        let (mut sum, mut all) = (0.0, 0.0);
        for b in self.blows.iter().filter(|b| b.kind == HitKind::Own) {
            let lead = b.at.0 * self.dir() - speed * 0.5 * b.slot as f64;
            let k = 1.0 / ((b.at.1 - y) * (b.at.1 - y) + 0.02);
            (sum, all) = (sum + k * lead, all + k);
        }
        let lead = if all > 0.0 { sum / all } else { self.to.0 * self.dir() };
        self.dir() * (lead + speed * self.b)
    }

    /// Where the first of its hits lands, or the note that takes its shot stands, else where it goes: what a blast is
    /// drawn round.
    pub fn spot(&self) -> P {
        (self.marks.first().map(|m| m.at))
            .or(self.blows.first().map(|b| b.at))
            .or(self.shots.first().filter(|s| s.on == On::Note).map(|s| s.at(1.0).0))
            .unwrap_or(self.to)
    }
}

/// A state of a ball that a show draws for as long as it lasts.
#[derive(Clone, Debug, PartialEq)]
pub struct Worn {
    /// What it wears.
    pub what: Wear,
    /// Which special of the show gave it; none for the ordinary attack.
    pub level: Option<Level>,
    /// Which time it was that its side fired that attack ([`Strike::nth`] of the turn that gave it).
    pub nth: usize,
    /// The ball and its middle.
    pub ball: usize,
    pub at: P,
    /// The ball's own colour, as [`Blow::glass`] has it: for what turns the ball itself into something.
    pub glass: V3,
    /// Seconds since it was given it.
    pub age: f64,
    /// Seconds since it ended (a dome broken, a charge gone off, ice thawed, the ball popped): none while it lasts.
    pub ended: Option<f64>,
    /// The way the blow that ended it drove (a dome's), if one did.
    pub blow: Option<f64>,
    /// Seconds until it ends, where the record says when; none once it ended, or for one that lasts to the end.
    pub left: Option<f64>,
    /// The middles of the balls that stood when it was given, and how big the page is: where there is room beside it.
    pub balls: Vec<P>,
    pub page: P,
    /// The video's time, a beat's length, and beats since the turn's one.
    pub t: f64,
    pub beat: f64,
    pub b: f64,
    pub seed: u64,
    /// The colour of the side that gave it.
    pub col: V3,
    pub dark: V3,
    /// That side: 0 on the left, which looks right, or 1 on the right.
    pub side: usize,
}

/// A ball and all it has kept of a show's attacks so far ([`super::Act::keeps`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    /// The ball, and its middle as it stands in this frame, moved by whatever moves it.
    pub ball: usize,
    pub at: P,
    /// How far it is off the page, how big it is (1 a plain ball at rest), and how far it is rolled (radians).
    pub lift: f64,
    pub size: f64,
    pub roll: f64,
    /// How far it is squashed (below 0) or stretched along the angle `way`, as in [`super::Pose`].
    pub squash: f64,
    pub way: f64,
    /// What hit it, the first one first: the level of each of the show's attacks that did (none for its ordinary one) and
    /// how many seconds ago. An attack that hits it several times counts once.
    pub had: Vec<(Option<Level>, f64)>,
    /// Seconds since it popped: none while it stands.
    pub gone: Option<f64>,
    /// The video's time, a beat's length, and a number of its own.
    pub t: f64,
    pub beat: f64,
    pub seed: u64,
    /// The side it is on: 0 on the left, which looks right, or 1 on the right.
    pub side: usize,
}

/// The ball `ball` and what it keeps, `had`, in the frame `d`, which the video has at `now`, the shows' poses in `struck`
/// on it; `None` while it is not on the page.
pub(super) fn kept(
    d: &Draw,
    now: f64,
    struck: &Struck,
    ball: usize,
    had: Vec<(Option<Level>, f64)>,
    u: f64,
) -> Option<Kept> {
    if had.is_empty() || !crate::page::cards::on_page(d.pic, d.p) {
        return None;
    }
    let m = d.m();
    let (x, y) = d.pic.scene.lives.place(ball, now);
    let s = crate::page::pose::stance(d, now, struck, ball);
    let gone = d
        .pic
        .scene
        .lives
        .popped(ball, d.p)
        .map(|t| d.p - t)
        .filter(|&s| s >= 0.0);
    let s = if gone.is_some() {
        crate::page::pose::Stance::REST
    } else {
        s
    };
    Some(Kept {
        ball,
        at: (x / u + s.off.0, y / u + s.off.1),
        lift: s.lift.max(0.0),
        size: s.size * crate::page::spares::size(d.pic.scene.lives.spare(ball, now)),
        roll: s.turn,
        squash: s.squash,
        way: s.way,
        had,
        gone,
        t: now,
        beat: d.bar() / 4.0,
        seed: (m.seed ^ (0x6b70 + 977 * ball as u64)) & 0xFFFF_FFFF,
        side: m.balls[ball].side.index(),
    })
}

/// How long after a state ended its show still draws it, seconds.
pub(super) const ENDS_S: f64 = 1.2;

/// The page units of a ball's radius as the frame `d` draws it.
pub(super) fn unit(d: &Draw) -> f64 {
    crate::page::balls::drawn_r(d.z()) / d.z()
}

/// How long the picture stands still on the one of `turn`, seconds, in bars of `bar`.
fn stop(turn: &Turn, bar: f64) -> f64 {
    if crate::page::camera::lands(turn) {
        bar / 16.0
    } else {
        0.0
    }
}

/// The turn `k` of the frame `d`, which the video has at `now`, drawn by the act of the level `level`, in balls of `u`
/// page units; `None` for a turn nobody shot in.
pub(super) fn strike(d: &Draw, now: f64, k: usize, level: Option<Level>, u: f64) -> Option<Strike> {
    let m = d.m();
    let turn = &m.turns[k];
    let who = turn.ball?;
    if matches!(turn.play, Play::Lost | Play::Over) {
        return None;
    }
    let to_p = |x: f64, y: f64| (x / u, y / u);
    // (where each stands as the turn's shot lands)
    let ball = |i: usize| {
        let [x, y] = m.place(i, turn.t_one);
        to_p(x, y)
    };
    let beat = d.bar() / 4.0;
    let age = beat * waits(turn, (d.p - turn.t_one) / beat);
    let side = turn.side.index();
    let me = ball(who);
    let shots = shots_of(d, k, u);
    let marks: Vec<Spot> = (turn.marks.iter())
        .map(|mk| Spot {
            at: to_p(mk.x, mk.y),
            r: mk.r / u,
            age: d.p - mk.t,
        })
        .collect();
    let aim = turn.aim.as_ref().map(|a| to_p(a.x, a.y));
    let mine: Vec<&Landed> = turn.hits.iter().filter(|h| h.from_turn == turn.n).collect();
    let blows = blows_of(d, now, turn, &mine, u);
    let ahead = if side == 0 { 6.0 } else { -6.0 };
    let middle = |pts: Vec<P>| {
        let n = pts.len() as f64;
        (n > 0.0).then(|| {
            let sum = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
            (sum.0 / n, sum.1 / n)
        })
    };
    let to = aim
        .or_else(|| middle(blows.iter().map(|b| b.at).collect()))
        .unwrap_or((me.0 + ahead, me.1));
    let way = (shots.first().filter(|s| !s.from_hit).map(|s| s.at(0.02).1))
        .unwrap_or_else(|| if dist(me, to) > 1e-6 { angle(me, to) } else { 0.0 });
    let standing = |mine: bool| -> Vec<Stand> {
        (m.balls.iter().enumerate())
            .filter(|(i, b)| {
                (b.side == turn.side) == mine && d.pic.scene.lives.popped(*i, d.p).is_none_or(|t| t >= turn.t_one)
            })
            .map(|(i, _)| Stand {
                ball: i,
                at: ball(i),
                domed: d.pic.scene.lives.domed(i, turn.t_aim),
            })
            .collect()
    };
    let ring = ring_of(m, turn).map_or(0.0, |r| r[2]);
    let plain = turn.aim.as_ref().map_or(0.0, |a| a.ring);
    Some(Strike {
        t: now,
        age,
        now: now - turn.t_one,
        b: age / beat,
        beat,
        seed: m.seed.wrapping_mul(0x9E37_79B9).wrapping_add(u64::from(turn.n) * 7919) & 0xFFFF_FFFF,
        nth: nth(m, k),
        held: stop(turn, d.bar()),
        level,
        who,
        side,
        me,
        col: lifted(d.color(turn.side)),
        dark: d.pic.art.darks[side].map(f64::from),
        aim,
        to,
        way,
        reach: if ring > plain { ring / u } else { 0.0 },
        shots,
        blows,
        marks,
        given: (turn.status.iter())
            .filter_map(|st| {
                let what = wear(st.what)?;
                let (x, y) = d.pic.scene.lives.place(st.ball, now);
                Some(Given {
                    ball: st.ball,
                    at: to_p(x, y),
                    what,
                    age: d.p - st.t,
                    ended: (ends(m, k, st.ball, what, st.t))
                        .map(|(t, _)| d.p - t)
                        .filter(|&s| s >= 0.0),
                })
            })
            .collect(),
        walls: (turn.writes.iter())
            .map(|w| Wall {
                at: to_p(w.piece.x, w.piece.y),
                r: crate::page::paper::reach(&w.piece) / u,
                age: d.p - w.t,
            })
            .collect(),
        foes: standing(false),
        mates: standing(true),
        page: (PAGE_W / u, PAGE_H / u),
    })
}

/// The beat `b` of the turn `turn` as its act is told it. Where something that an earlier turn left on a ball goes off as
/// this one aims, that has the first half beat to itself: the act waits, and has caught up a beat after its aim.
fn waits(turn: &Turn, b: f64) -> f64 {
    let (aim, half) = (-4.0, 0.5);
    if b >= aim + 2.0 * half || crate::page::camera::gone_off(turn).is_empty() {
        b
    } else {
        aim + 2.0 * (b - aim - half).max(0.0)
    }
}

/// Whether what the turn `k` left on balls goes off as the next turn aims.
pub(super) fn leaves_a_blow(m: &Match, k: usize) -> bool {
    let n = m.turns[k].n;
    (m.turns.get(k + 1)).is_some_and(|next| next.hits.iter().any(|h| h.from_turn == n && h.t < next.t_one))
}

/// Which time it is that the side that shoots in the turn `k` fires this attack (the ordinary one, or its special of the
/// same level), for an attack that is another one every time: 0 the first time; then, in every second match the other
/// way round, 1 and 2; then 3 ... Hardly any match has a third time: so each of three endings is seen in some matches.
pub fn nth(m: &Match, k: usize) -> usize {
    let n = times_before(m, k);
    let round = n - n % 3;
    if n > round && (m.seed ^ (m.turns[k].side.index() as u64)) & 1 == 1 {
        round + 3 - n % 3
    } else {
        n
    }
}

/// How many times the side that shoots in the turn `k` has fired the same attack before it: the ordinary one, or its special
/// of the same level.
fn times_before(m: &Match, k: usize) -> usize {
    let what = |j: usize| m.fired(j).map(|f| f.special.level);
    let shot = |turn: &Turn| turn.ball.is_some() && !matches!(turn.play, Play::Lost | Play::Over);
    (m.turns[..k].iter().enumerate())
        .filter(|(j, turn)| turn.side == m.turns[k].side && shot(turn) && what(*j) == what(k))
        .count()
}

/// What a status gives, if it gives something.
fn wear(what: StatusKind) -> Option<Wear> {
    Some(match what {
        StatusKind::Shield => Wear::Shield,
        StatusKind::Frozen => Wear::Frozen,
        StatusKind::Weakened => Wear::Weak,
        StatusKind::Pending => Wear::Left,
        StatusKind::Healed(_) => Wear::Healed,
        StatusKind::Returned(_) => Wear::Healed,
        StatusKind::Thawed
        | StatusKind::ShieldBroken
        | StatusKind::ShieldGone
        | StatusKind::Recovered
        | StatusKind::Shell => return None,
    })
}

/// The angle at which the hit `h` of the turn `turn`'s shot drives its ball, and whether it comes from above: nothing
/// flew at the ball over the page. What lands with a blast is driven out from its middle; a chord's note comes out of
/// the glass itself.
pub(crate) fn driven(m: &Match, turn: &Turn, h: &Landed) -> (f64, bool) {
    let place = |ball: usize, t: f64| {
        let [x, y] = m.place(ball, t);
        (x, y)
    };
    let (at, on) = (place(h.ball, h.t), (h.x, h.y));
    if matches!(h.kind, HitKind::Chord(_)) {
        return (angle(on, at), true);
    }
    if dist(on, at) >= 3.0 {
        return (angle(on, at), false);
    }
    let blast = (turn.marks.iter().filter(|mk| mk.r > 30.0))
        .map(|mk| (mk.x, mk.y))
        .next();
    let me = turn.ball.map(|i| place(i, turn.t_one));
    let from = (blast.filter(|&c| dist(c, at) > 0.5)).or(me.filter(|&c| dist(c, at) > 1e-6));
    (from.map_or(0.0, |c| angle(c, at)), true)
}

/// How big the hit `h` of the turn `turn`'s shot is to a glass of `all` HP: by the share of it that it takes, and a size
/// up for the last of three or more. A special's is never small, and one that knocks its ball away (`knocks`) is big.
pub(crate) fn size_of(turn: &Turn, h: &Landed, all: f64, knocks: bool) -> Size {
    let share = match h.damage / all.max(1.0) {
        _ if h.popped || knocks => Size::Big,
        share if share < 0.15 => Size::Small,
        share if share < 0.35 => Size::Middle,
        _ => Size::Big,
    };
    let own = || turn.hits.iter().filter(|o| o.from_turn == turn.n);
    let last = own().count() >= 3 && own().next_back().is_some_and(|o| std::ptr::eq(o, h));
    match (share, last || matches!(turn.play, Play::Special { .. })) {
        (Size::Small, true) => Size::Middle,
        (Size::Middle, true) if last => Size::Big,
        (share, _) => share,
    }
}

/// The hits `hits` of the turn `turn`'s shot.
fn blows_of(d: &Draw, now: f64, turn: &Turn, hits: &[&Landed], u: f64) -> Vec<Blow> {
    let m = d.m();
    let eighth = d.bar() / 8.0;
    (hits.iter().enumerate())
        .map(|(i, h)| {
            let at = m.place(h.ball, h.t);
            let at = (at[0] / u, at[1] / u);
            let (way, above) = driven(m, turn, h);
            let lives = &d.pic.scene.lives;
            let spare = lives.spare(h.ball, h.t - 1e-6);
            let took = || lives.took(h.ball).iter().filter(|b| b.t == h.t);
            let knocked = took().any(|b| b.knocked);
            Blow {
                i,
                of: hits.len(),
                ball: h.ball,
                at,
                rim: if above { at } else { polar(at, way, -1.0) },
                way,
                above,
                age: d.p - h.t,
                now: now - h.t,
                held: if (h.t - turn.t_one).abs() < 1e-6 {
                    stop(turn, d.bar())
                } else {
                    0.0
                },
                slot: ((h.t - turn.t_one) / eighth).round().max(0.0) as usize,
                force: (h.damage / 110.0).clamp(0.5, 1.6),
                size: size_of(turn, h, a_glass(m, h.ball, spare), knocked),
                glass: lifted(d.color(m.balls[h.ball].side)),
                friendly: h.friendly,
                popped: h.popped || knocked,
                last: h.popped && m.t_ko == Some(h.t),
                knocked,
                shell: took().any(|b| b.broke > 0),
                shielded: h.shielded,
                kind: h.kind,
            }
        })
        .collect()
}

/// The hits of the turn `k`'s shot that land in later turns: what it left on balls going off.
pub(super) fn late(d: &Draw, now: f64, k: usize, u: f64) -> Vec<Blow> {
    let m = d.m();
    let turn = &m.turns[k];
    let hits: Vec<&Landed> = (m.turns[k + 1..].iter().take(2))
        .flat_map(|later| later.hits.iter().filter(|h| h.from_turn == turn.n))
        .collect();
    blows_of(d, now, turn, &hits, u)
}

/// What flies in the turn `k`.
fn shots_of(d: &Draw, k: usize, u: f64) -> Vec<Shot> {
    let (m, bar) = (d.m(), d.bar());
    let turn = &m.turns[k];
    let eighth = bar / 8.0;
    let mut out = Vec::new();
    for (i, (trace, &leaves)) in turn.traces.iter().zip(&d.pic.scene.ways[k]).enumerate() {
        if trace.path.pts.len() < 2 {
            continue;
        }
        let far = lengths(&trace.path.pts);
        let total = far.last().copied().unwrap_or(0.0);
        let pts: Arc<[P]> = trace.path.pts.iter().map(|p| (p[0] / u, p[1] / u)).collect();
        let along: Arc<[f64]> = far.iter().map(|s| s / u).collect();
        // a burst's shots fly the one way an eighth apart
        let copies = if i == 0 && m.fires_attack(turn.index()) {
            d.pic.scene.looks[turn.side.index()].count.max(1)
        } else {
            1
        };
        let (left, landed, first) = times(trace, leaves, total, turn.t_one, bar);
        for c in 0..copies {
            let shift = f64::from(c) * eighth;
            let flown = way_flown(trace, &far, leaves, turn.t_one + shift, bar, d.p).unwrap_or(0.0);
            let (gone, age) = (d.p - left - shift, d.p - landed - shift);
            let at = |s: f64| point_along(&trace.path.pts, &far, s.clamp(0.0, total));
            let (p, q) = (at(flown - 2.0), at(flown + 2.0));
            let head = at(flown);
            out.push(Shot {
                i: out.len(),
                from_hit: matches!(leaves, Leaves::Hit { .. }),
                gone,
                age,
                u: seg(d.p, left + shift, landed + shift),
                head: (head[0] / u, head[1] / u),
                way: if p == q { 0.0 } else { angle((p[0], p[1]), (q[0], q[1])) },
                len: first / u,
                on: lands_on(turn, at(first), landed + shift),
                flown: flown / u,
                pts: Arc::clone(&pts),
                along: Arc::clone(&along),
            });
        }
    }
    out
}

/// What the shot of `turn` that lands at the page point `p` at the time `t` lands on.
fn lands_on(turn: &Turn, p: [f64; 2], t: f64) -> On {
    let near = |x: f64, y: f64, r: f64| dist((x, y), (p[0], p[1])) < r;
    let now = |at: f64| (at - t).abs() < 1e-6;
    let hit = (turn.hits.iter()).find(|h| h.from_turn == turn.n && now(h.t) && near(h.x, h.y, 6.0));
    match hit {
        Some(h) if h.shielded => On::Dome,
        Some(_) => On::Ball,
        None if turn.bites.iter().any(|b| now(b.t) && near(b.x, b.y, b.r + 6.0)) => On::Note,
        None => On::Page,
    }
}

/// When what flies `trace` leaves and when it first lands, and how far along its way (`total` long) it lands, in a turn
/// whose one is at `one`.
fn times(trace: &Trace, leaves: Leaves, total: f64, one: f64, bar: f64) -> (f64, f64, f64) {
    let eighth = bar / 8.0;
    match leaves {
        Leaves::Hit { from, to } => (one + f64::from(from) * eighth, one + f64::from(to) * eighth, total),
        Leaves::Shooter => {
            let (share, slot) = trace.contacts.first().copied().unwrap_or((1.0, 0));
            let landed = one + f64::from(slot) * eighth;
            (landed - flight::beats(trace.flight) * bar / 4.0, landed, share * total)
        }
    }
}

/// What balls wear that the turn `k` gave them (by the show's special `level`, if by one), from when it was given to
/// [`ENDS_S`] after it ended, with when each was given it.
pub(super) fn worn(d: &Draw, now: f64, k: usize, level: Option<Level>, u: f64) -> Vec<(Worn, f64)> {
    let m = d.m();
    let turn = &m.turns[k];
    let (beat, side) = (d.bar() / 4.0, turn.side);
    (turn.status.iter())
        .filter(|st| st.t <= d.p)
        .filter_map(|st| {
            let what = wear(st.what).filter(|w| *w != Wear::Healed)?;
            let end = ends(m, k, st.ball, what, st.t);
            let ended = end.map(|(t, _)| d.p - t).filter(|&s| s >= 0.0);
            if ended.is_some_and(|s| s > ENDS_S) {
                return None;
            }
            let place = |ball: usize| {
                let (x, y) = d.pic.scene.lives.place(ball, now);
                (x / u, y / u)
            };
            let w = Worn {
                what,
                level,
                nth: nth(m, k),
                ball: st.ball,
                at: place(st.ball),
                glass: lifted(d.color(m.balls[st.ball].side)),
                age: d.p - st.t,
                ended,
                blow: end.and_then(|(_, way)| way),
                left: end.map(|(t, _)| t - d.p).filter(|&s| s > 0.0),
                balls: (m.balls.iter().enumerate())
                    .filter(|(i, _)| d.pic.scene.lives.popped(*i, d.p).is_none_or(|t| t >= turn.t_one))
                    .map(|(i, _)| place(i))
                    .collect(),
                page: (PAGE_W / u, PAGE_H / u),
                t: now,
                beat,
                b: (d.p - turn.t_one) / beat,
                seed: (m.seed ^ (u64::from(turn.n) * 131 + st.ball as u64)) & 0xFFFF_FFFF,
                col: lifted(d.color(side)),
                dark: d.pic.art.darks[side.index()].map(f64::from),
                side: side.index(),
            };
            Some((w, st.t))
        })
        .collect()
}

/// When what the ball `ball` was given at `t0` in the turn `k` ends, and the way the blow that ended it drove, if one
/// did.
pub(super) fn ends(m: &Match, k: usize, ball: usize, what: Wear, t0: f64) -> Option<(f64, Option<f64>)> {
    let over = |s: StatusKind| {
        matches!(
            (what, s),
            (Wear::Shield, StatusKind::ShieldBroken | StatusKind::ShieldGone)
                | (Wear::Frozen, StatusKind::Thawed)
                | (Wear::Weak, StatusKind::Recovered)
        )
    };
    let by_status = (m.turns[k..].iter().flat_map(|turn| &turn.status))
        .find(|st| st.ball == ball && st.t >= t0 && over(st.what))
        .map(|st| st.t);
    let hit = |pick: &dyn Fn(&Landed) -> bool| {
        (m.turns[k..].iter().flat_map(|turn| &turn.hits)).find(|h| h.ball == ball && h.t >= t0 && pick(h))
    };
    let way = |h: &Landed| {
        let [x, y] = m.place(h.ball, h.t);
        let (on, at) = ((h.x, h.y), (x, y));
        (dist(on, at) > 3.0).then(|| angle(on, at))
    };
    let n = m.turns[k].n;
    let end = match what {
        // (not the note of a chord that joins in on the same ball in the same turn)
        Wear::Left => hit(&|h| h.from_turn == n && h.kind == HitKind::GoesOff).map(|h| (h.t, way(h))),
        Wear::Shield => by_status.map(|t| (t, hit(&|h| h.shielded).and_then(way))),
        _ => by_status.map(|t| (t, None)),
    };
    let popped = hit(&|h| h.popped).map(|h| h.t);
    match (end, popped) {
        (Some((t, _)), Some(pop)) if pop < t => Some((pop, None)),
        (None, Some(pop)) => Some((pop, None)),
        (end, _) => end,
    }
}
