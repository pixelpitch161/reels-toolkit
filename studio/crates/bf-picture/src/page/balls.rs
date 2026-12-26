//! The balls on the page (the better version, r02 3.3): each a glass with its side's drink in it, which is its HP, and
//! its instrument; it stands on a square mat with a gauge at its foot that runs dry with the drink.
//!
//! - [`Lives`] is what the record says of every ball: the blows it took ([`Took`]), the HP it got back, when it popped,
//!   the states it was in ([`Span`]), the domes and the ice that burst ([`Burst`]), and where it is: a ball that is
//!   knocked to another place slides there ([`Slid`]). How full its glass is at a time is [`level`]; what the shot in the
//!   air will take of it is pale already ([`forecast`]).
//! - Which balls stand on the page and how big they are drawn is [`on_page`]'s and [`drawn_r`]'s; how each stands in a
//!   frame, moved by what happens to it, [`super::pose`]'s; what is drawn of it [`super::glass`]'s ([`draw`]), its mat
//!   [`super::mat`]'s ([`mats`]), what it wears [`super::strike::signs`]', what it loses [`super::strike::litter`]'s and
//!   [`super::spill`]'s.
//! - A ball that shoots lights the page round it ([`shooters`]), as dim as a lights-out has the room.

use bf_barfight::page::BALL_R;
use bf_barfight::world::{self, StatusKind};
use bf_barfight::{HitKind, Match, Side};

use super::Draw;
use super::glass::{self, Drink, Glass};
use super::lit::{Emitter, HB, World, glass_lamp, lamp, lifted};
use super::mat::{self, Band, Mat};
use super::pose::Stance;
use super::spares;
use super::strike::{Size, driven, size_of};
use crate::config::{ease, lerp, ss};
use crate::img::Img;

/// A shooting ball's light on the page (look spike 2's): its reach (page units) and its strength, a share of its side's
/// colour over 255.
const SHOOTER: (f64, f64) = (50.0, 0.22);

/// The rest sign of a ball that popped: how long after it is written (beats), how long it grows (seconds) and from how
/// big.
const REST: (f64, f64, f64) = (0.5, 0.12, 0.3);
/// From when to when its mat sinks into the dark, in beats after the pop.
pub(super) const DARKENS: (f64, f64) = (1.75, 3.75);

/// How near two sides' colours may be (their distance in CIE L*a*b*) before side B's mats have dashed frames: closer ones are
/// taken for one side at a glance.
const ALIKE: f64 = 25.0;

/// What a ball is while a state lasts ([`super::strike::signs`] draws it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Frozen: it skips its next turn.
    Frozen,
    /// Under a dome.
    Shield,
    /// Damage of that side's shot is left on it, to go off later.
    Pending(Side),
    /// Its next shot is weaker.
    Weakened,
}

/// A state of a ball from `t0` until `t1`, given it by the turn `turn` (its place in the match).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    pub ball: usize,
    pub what: State,
    pub t0: f64,
    pub t1: f64,
    pub turn: usize,
}

impl Span {
    /// How much of the state shows at the picture time `p`: coming in over the eighth (`eighth` long) from its start
    /// and going out over the eighth after its end, eased each way; none before it or from an eighth after it.
    pub(crate) fn shown(&self, p: f64, eighth: f64) -> f64 {
        if p < self.t0 || p >= self.t1 + eighth {
            return 0.0;
        }
        ease((p - self.t0) / eighth).min(ease((self.t1 + eighth - p) / eighth))
    }
}

/// A blow a ball took, as its life remembers it: what the drink, the gauge, the cracks and the stain go by. Its times
/// are the video's (which are the picture's too, but for the standstill on the one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Took {
    /// When it landed, and how long the picture stands still on it (the turn's first blow; 0 for the later ones): the
    /// ball is let go then.
    pub t: f64,
    pub held: f64,
    /// The way it drove the ball, and whether it came from above.
    pub way: f64,
    pub above: bool,
    /// How big it was to the ball (a special's never small).
    pub size: Size,
    /// How full the glass was before it and after it, 0 to 1.
    pub from: f64,
    pub to: f64,
    /// Whether it popped the ball, whether that was the match's last pop, and whether a dome took it whole.
    pub popped: bool,
    pub last: bool,
    pub shielded: bool,
    /// How many of the ball's glasses it broke, where the ball goes on in the next ([`spares`]); and whether it knocks the
    /// ball to another place of the page ([`Slid`]).
    pub broke: usize,
    pub knocked: bool,
    /// Where the ball was as it landed, a page point.
    pub at: (f64, f64),
    /// The turn it came in.
    pub turn: usize,
    /// Its own number, for what chance decides.
    pub seed: u64,
}

impl Took {
    /// Whether the glass the ball stood in bursts: it pops, or goes on in the next one.
    pub(crate) fn bursts(&self) -> bool {
        self.popped || self.broke > 0
    }
}

/// A ball that a blow knocked to another place of the page, with the mat it stands on: it slides there as a glass does that
/// somebody has given a push along a bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slid {
    /// When the blow lets it go, and when it comes to rest: a beat after the blow, as a chord's note rings.
    pub t: f64,
    pub until: f64,
    /// From where to where, page points.
    pub from: (f64, f64),
    pub to: (f64, f64),
}

impl Slid {
    /// How far along its way it is at the video's time `now`, 0 to 1: fast at first, and slower as evenly as what slides.
    pub(crate) fn gone(&self, now: f64) -> f64 {
        let left = 1.0 - ((now - self.t) / (self.until - self.t)).clamp(0.0, 1.0);
        1.0 - left * left
    }

    /// When it has come the share `k` of its way.
    pub(crate) fn when(&self, k: f64) -> f64 {
        lerp(self.t, self.until, 1.0 - (1.0 - k.clamp(0.0, 1.0)).sqrt())
    }

    /// Where it is when it has come the share `k` of its way.
    pub(crate) fn at(&self, k: f64) -> (f64, f64) {
        (lerp(self.from.0, self.to.0, k), lerp(self.from.1, self.to.1, k))
    }

    /// Which way it slides over the page: 1 to the right, -1 to the left.
    pub(crate) fn side(&self) -> f64 {
        if self.to.0 >= self.from.0 { 1.0 } else { -1.0 }
    }
}

/// HP a ball got back: when, and how full its glass was before it and after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Healed {
    pub t: f64,
    pub from: f64,
    pub to: f64,
}

/// How long the drink takes to sink after a blow has let the ball go, from when and how long the slice it lost stays to
/// be seen (seconds after that), and how long a heal takes to pour in.
const SINKS: f64 = 0.24;
const SLICE: (f64, f64) = (0.20, 0.42);
pub(crate) const POURS: f64 = 0.5;

/// The balls' lives as the record tells them: when each popped, what it took and got back, and its states.
pub(crate) struct Lives {
    /// When each ball was out of the match, in order: from its pop until a rewind brought it back, or for good.
    out: Vec<Vec<(f64, f64)>>,
    /// The blows each ball took, and the HP it got back, in the order they came.
    took: Vec<Vec<Took>>,
    healed: Vec<Vec<Healed>>,
    spans: Vec<Span>,
    /// Where each ball stood at the start, and where it was knocked, in order.
    start: Vec<(f64, f64)>,
    slid: Vec<Vec<Slid>>,
    /// How many balls a side the match began with.
    a_side: u8,
    /// The domes and the blocks of ice that burst.
    burst: Vec<Burst>,
    /// What flew on from a ball that was hit to the next.
    flung: Vec<Flung>,
}

/// What flies on from one ball to another with no shot of its own to draw: what was left of a popped ball's drink, or the
/// shot a dome threw back at its shooter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flung {
    pub from: usize,
    pub to: usize,
    /// When it lands.
    pub t: f64,
    /// Whether it is a shot thrown back.
    pub back: bool,
    pub seed: u64,
}

/// A dome or a block of ice that bursts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Burst {
    /// Over which ball, and when it flies apart: a dome as the blow it took lets the ball go.
    pub ball: usize,
    pub t: f64,
    /// Which way the blow that broke it drove the ball, if one did.
    pub way: Option<f64>,
    /// Whether it is ice, and which turn gave it.
    pub ice: bool,
    pub turn: usize,
    /// Its own number, for what chance decides.
    pub seed: u64,
}

impl Lives {
    /// The balls' lives in the match `m`: each state from its status until the status that ends it (a thaw, a broken
    /// dome, a recovery; damage left on a ball until it goes off), or the ball's pop, or the end.
    pub(crate) fn new(m: &Match) -> Lives {
        let mut out = vec![Vec::<(f64, f64)>::new(); m.balls.len()];
        let (mut spans, mut broken) = (Vec::<Span>::new(), Vec::new());
        let close = |spans: &mut Vec<Span>, ball: usize, what: State, t: f64| {
            if let Some(sp) = (spans.iter_mut().rev()).find(|sp| sp.ball == ball && sp.what == what && sp.t1 > t) {
                sp.t1 = t;
            }
        };
        for (k, turn) in m.turns.iter().enumerate() {
            for h in turn.hits.iter().filter(|h| h.popped) {
                out[h.ball].push((h.t, f64::INFINITY));
            }
            let open = |what: State, ball: usize, t: f64| Span {
                ball,
                what,
                t0: t,
                t1: f64::INFINITY,
                turn: k,
            };
            for st in &turn.status {
                let (b, t) = (st.ball, st.t);
                match st.what {
                    StatusKind::Frozen => spans.push(open(State::Frozen, b, t)),
                    StatusKind::Thawed => close(&mut spans, b, State::Frozen, t),
                    StatusKind::Shield => spans.push(open(State::Shield, b, t)),
                    StatusKind::ShieldBroken => {
                        close(&mut spans, b, State::Shield, t);
                        broken.push((t, b));
                    }
                    StatusKind::ShieldGone => close(&mut spans, b, State::Shield, t),
                    StatusKind::Weakened => spans.push(open(State::Weakened, b, t)),
                    StatusKind::Recovered => close(&mut spans, b, State::Weakened, t),
                    StatusKind::Pending => {
                        // it goes off at a later turn's aim, as a hit of this turn's shot on the ball
                        let off = (m.turns[k + 1..].iter().flat_map(|later| &later.hits))
                            .find(|h| h.ball == b && h.from_turn == turn.n)
                            .map_or(f64::INFINITY, |h| h.t);
                        spans.push(Span {
                            t1: off,
                            ..open(State::Pending(turn.side), b, t)
                        });
                    }
                    StatusKind::Returned(_) => {
                        if let Some(gone) = out[b].last_mut() {
                            gone.1 = t;
                        }
                    }
                    StatusKind::Healed(_) | StatusKind::Shell => {}
                }
            }
        }
        for sp in &mut spans {
            if let Some(&(t, _)) = out[sp.ball].iter().find(|gone| gone.0 >= sp.t0) {
                sp.t1 = sp.t1.min(t);
            }
        }
        let (took, healed) = hp_told(m);
        let burst = (spans.iter().enumerate())
            .filter_map(|(i, sp)| {
                let ice = sp.what == State::Frozen && sp.t1.is_finite();
                if !(ice || sp.what == State::Shield && broken.contains(&(sp.t1, sp.ball))) {
                    return None;
                }
                let blow = took[sp.ball].iter().find(|b| b.t == sp.t1);
                Some(Burst {
                    ball: sp.ball,
                    t: sp.t1 + blow.map_or(0.0, |b| b.held),
                    way: blow.filter(|b| !b.above).map(|b| b.way),
                    ice,
                    turn: sp.turn,
                    seed: m.seed ^ (i as u64 * 7919 + 31),
                })
            })
            .collect();
        let flung = (m.turns.iter().flat_map(|t| &t.hits).enumerate())
            .filter_map(|(i, h)| {
                let (from, back) = match h.kind {
                    HitKind::FlyOn(popped) => (popped, false),
                    HitKind::ThrownBack => (h.by, true),
                    _ => return None,
                };
                Some(Flung {
                    from,
                    to: h.ball,
                    t: h.t,
                    back,
                    seed: m.seed ^ (i as u64 * 6151 + 17),
                })
            })
            .collect();
        let slid = took.iter().enumerate().map(|(i, took)| slides(m, i, took)).collect();
        Lives {
            out,
            took,
            healed,
            spans,
            start: m.balls.iter().map(|b| (b.x, b.y)).collect(),
            slid,
            a_side: a_side(m),
            burst,
            flung,
        }
    }

    /// The blows the ball `ball` took in the match, in order.
    pub(crate) fn took(&self, ball: usize) -> &[Took] {
        self.took.get(ball).map_or(&[], Vec::as_slice)
    }

    /// The blows that marked the glass the ball `ball` has at the video's time `now`, in order: a ball that was brought
    /// back into the match has a new one, and one that goes on in its next glass.
    pub(crate) fn marks(&self, ball: usize, now: f64) -> &[Took] {
        let took = self.took(ball);
        let back = (self.out.get(ball).into_iter().flatten())
            .map(|&(_, back)| back)
            .filter(|&back| back <= now)
            .fold(f64::NEG_INFINITY, f64::max);
        let burst = (took.iter().rposition(|b| b.broke > 0 && b.t + b.held <= now)).map_or(0, |i| i + 1);
        &took[took.partition_point(|b| b.t < back).max(burst)..]
    }

    /// How many glasses the ball `ball` has in hand at the video's time `now`, besides the one it stands in.
    pub(crate) fn spare(&self, ball: usize, now: f64) -> usize {
        let broke: usize = (self.took(ball).iter())
            .take_while(|b| b.t + b.held <= now)
            .map(|b| b.broke)
            .sum();
        self.ends().len().saturating_sub(broke)
    }

    /// Where each glass of a ball but its last is empty, shares of its HP.
    pub(crate) fn ends(&self) -> &'static [f64] {
        world::glass_ends(self.a_side)
    }

    /// The last way the ball `ball` was knocked by the video's time `now`, if it was.
    pub(crate) fn slid(&self, ball: usize, now: f64) -> Option<&Slid> {
        self.slid.get(ball)?.iter().rfind(|s| s.t <= now)
    }

    /// All the ways the ball `ball` is knocked in the match, in order.
    pub(crate) fn slides(&self, ball: usize) -> &[Slid] {
        self.slid.get(ball).map_or(&[], Vec::as_slice)
    }

    /// Where the ball `ball` is on the page at the video's time `now`: where the match put it, where it was knocked, or on
    /// its way there.
    pub(crate) fn place(&self, ball: usize, now: f64) -> (f64, f64) {
        self.slid(ball, now).map_or(self.start[ball], |s| s.at(s.gone(now)))
    }

    /// How long ago the last glass of the ball `ball` burst that it went on from in the next one, seconds at the video's
    /// time `now`, if one has.
    pub(crate) fn shed(&self, ball: usize, now: f64) -> Option<f64> {
        (self.took(ball).iter().rev())
            .filter(|b| b.broke > 0)
            .map(|b| now - b.t - b.held)
            .find(|&t| t >= 0.0)
    }

    /// How full the glass is that the ball `ball` stands in at the video's time `now`, and how full the slice it is just
    /// losing still shows it, 0 to 1 each: its share of the ball's HP ([`Lives::level`]), all of them for a ball that has
    /// no other glass.
    pub(crate) fn drink(&self, ball: usize, now: f64) -> (f64, f64) {
        let (level, old) = self.level(ball, now);
        // (one that was brought back with less HP than its spares hold stands in its last)
        let above = self.ends().iter().filter(|&&end| level > end + 1e-9).count();
        let [empty, full] = world::glass(self.a_side, self.spare(ball, now).min(above));
        let of = |share: f64| ((share - empty) / (full - empty)).clamp(0.0, 1.0);
        (of(level), of(old))
    }

    /// When the ball `ball` got HP back, in order.
    pub(crate) fn healed(&self, ball: usize) -> &[Healed] {
        self.healed.get(ball).map_or(&[], Vec::as_slice)
    }

    /// The states the ball `ball` is in through the match, in the order they came.
    pub(crate) fn spans(&self, ball: usize) -> impl Iterator<Item = &Span> {
        self.spans.iter().filter(move |sp| sp.ball == ball)
    }

    /// The domes and the blocks of ice that burst.
    pub(crate) fn burst(&self) -> &[Burst] {
        &self.burst
    }

    /// What flew on from a ball that was hit to the next.
    pub(crate) fn flung(&self) -> &[Flung] {
        &self.flung
    }

    /// How full the ball `ball`'s glass is at the video's time `now` and how full the slice it is just losing still
    /// shows it, 0 to 1 each: the drink sinks once a blow has let the ball go, the slice closes a moment later, and HP
    /// it gets back is poured in.
    pub(crate) fn level(&self, ball: usize, now: f64) -> (f64, f64) {
        let (mut level, mut old) = (1.0, 1.0);
        for b in self.took(ball) {
            let free = now - b.t - b.held;
            level -= (b.from - b.to) * ss(0.0, SINKS, free);
            old -= (b.from - b.to) * ss(SLICE.0, SLICE.1, free);
        }
        for h in self.healed(ball) {
            let k = (h.to - h.from) * ss(0.0, POURS, now - h.t);
            (level, old) = (level + k, old + k);
        }
        (level.clamp(0.0, 1.0), old.clamp(0.0, 1.0))
    }

    /// When the ball popped, where it is out of the match at the time `now`.
    pub(crate) fn popped(&self, ball: usize, now: f64) -> Option<f64> {
        (self.out.get(ball)?.iter())
            .find(|&&(t, back)| t <= now && now < back)
            .map(|&(t, _)| t)
    }

    /// Whether the ball `ball` is under a dome at the picture's time `p`.
    pub(crate) fn domed(&self, ball: usize, p: f64) -> bool {
        (self.spans.iter()).any(|sp| sp.ball == ball && sp.what == State::Shield && sp.t0 < p && p < sp.t1)
    }

    /// Whether the ball still stands at the picture's time `p`: until it pops, and through the standstill of the blow
    /// that pops it, which holds the picture at that very time: it is cracked through then, and bursts as it is let go.
    pub(crate) fn stands(&self, ball: usize, p: f64) -> bool {
        let held = |t: f64| (self.took(ball).iter()).any(|b| b.popped && b.t == t && b.held > 0.0);
        self.popped(ball, p).is_none_or(|t| p <= t && held(t))
    }
}

/// How many balls a side the match `m` began with.
fn a_side(m: &Match) -> u8 {
    (m.balls.len() / 2) as u8
}

/// How much HP the glass holds that the ball `ball` of the match `m` stands in with `spare` more in hand: what a blow's size
/// is measured by.
pub(crate) fn a_glass(m: &Match, ball: usize, spare: usize) -> f64 {
    let [empty, full] = world::glass(a_side(m), spare);
    m.balls[ball].hp0 * (full - empty)
}

/// The ways the ball `ball` of the match `m`, which took the blows `took`, was knocked over the page.
fn slides(m: &Match, ball: usize, took: &[Took]) -> Vec<Slid> {
    let mut from = (m.balls[ball].x, m.balls[ball].y);
    let mut out = Vec::new();
    for knock in m.turns.iter().flat_map(|turn| &turn.knocks).filter(|k| k.ball == ball) {
        let held = took.iter().find(|b| b.t == knock.t).map_or(0.0, |b| b.held);
        let to = (knock.x, knock.y);
        out.push(Slid {
            t: knock.t + held,
            until: knock.t + m.clock.bar / 4.0,
            from,
            to,
        });
        from = to;
    }
    out
}

/// The blows each ball of the match `m` took and the HP it got back, each list in time.
fn hp_told(m: &Match) -> (Vec<Vec<Took>>, Vec<Vec<Healed>>) {
    let n = m.balls.len();
    let (mut took, mut healed) = (vec![Vec::new(); n], vec![Vec::new(); n]);
    let mut hp: Vec<f64> = m.balls.iter().map(|b| b.hp0).collect();
    let stop = m.clock.bar / 16.0;
    for (k, turn) in m.turns.iter().enumerate() {
        // what the turn does to HP, in time
        let mut done: Vec<(f64, usize, Result<&bf_barfight::Hit, f64>)> = Vec::new();
        done.extend(turn.hits.iter().map(|h| (h.t, h.ball, Ok(h))));
        done.extend(turn.status.iter().filter_map(|st| match st.what {
            StatusKind::Healed(back) | StatusKind::Returned(back) => Some((st.t, st.ball, Err(back))),
            _ => None,
        }));
        done.sort_by(|a, b| a.0.total_cmp(&b.0));
        let shells_off = |ball: usize, t: f64| {
            let off = |st: &&bf_barfight::Status| st.what == StatusKind::Shell && st.ball == ball && st.t == t;
            turn.status.iter().filter(off).count()
        };
        for (t, ball, what) in done {
            let all = m.balls[ball].hp0.max(1.0);
            let from = (hp[ball] / all).clamp(0.0, 1.0);
            match what {
                Err(back) => {
                    hp[ball] = (hp[ball] + back).min(all);
                    let to = (hp[ball] / all).clamp(0.0, 1.0);
                    healed[ball].push(Healed { t, from, to });
                }
                Ok(h) => {
                    hp[ball] = if h.popped { 0.0 } else { (hp[ball] - h.damage).max(0.0) };
                    // (what a turn left on a ball goes off in a later one: it is still that turn's blow)
                    let of = (m.turns[..=k].iter().rev())
                        .find(|t| t.n == h.from_turn)
                        .unwrap_or(turn);
                    let (way, above) = driven(m, of, h);
                    let on_one = (h.t - turn.t_one).abs() < 1e-6 && super::camera::lands(turn);
                    let nth = took[ball].len() as u64;
                    // (of several blows at once the last one breaks the glass: the others' cracks are in the old one)
                    if let Some(b) = took[ball].last_mut().filter(|b: &&mut Took| b.t == t) {
                        (b.broke, b.knocked) = (0, false);
                    }
                    let broken: usize = took[ball].iter().map(|b| b.broke).sum();
                    let spare = world::glass_ends(a_side(m)).len().saturating_sub(broken);
                    let knocked = turn.knocks.iter().any(|k| k.ball == ball && k.t == t);
                    let [x, y] = m.place(ball, t);
                    took[ball].push(Took {
                        t,
                        held: if on_one { stop } else { 0.0 },
                        way,
                        above,
                        size: size_of(of, h, a_glass(m, ball, spare), knocked),
                        from,
                        to: (hp[ball] / all).clamp(0.0, 1.0),
                        popped: h.popped,
                        last: h.popped && Some(h.t) == m.t_ko,
                        shielded: h.shielded,
                        broke: shells_off(ball, t),
                        knocked,
                        at: (x, y),
                        turn: k,
                        seed: m.seed.wrapping_mul(0x9E37_79B9) ^ ((k as u64) << 20) ^ (ball as u64 * 97 + nth * 13),
                    });
                }
            }
        }
    }
    (took, healed)
}

/// The radius a ball is drawn at on the screen through a view at the zoom `z`, in pixels: the engine's ball through the
/// zoom ([`BALL_R`] times `z`). The follow cam never shows one under 16 ([`super::camera`]).
pub(crate) fn drawn_r(z: f64) -> f64 {
    BALL_R * z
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

/// Every ball standing on the page at the frame's picture time, in ball order, each in its place: on the page
/// ([`super::cards::on_page`]: the match has begun) and not popped. Where they stand
/// in the frame, moved by what happens to them, is [`super::pose::stand`]'s.
pub(crate) fn on_page(d: &Draw, now: f64) -> Vec<PageBall> {
    let (p, r) = (d.p, drawn_r(d.z()));
    let lives = &d.pic.scene.lives;
    (d.m().balls.iter().enumerate())
        .filter(|&(i, _)| super::cards::on_page(d.pic, p) && lives.stands(i, p))
        .map(|(i, b)| PageBall {
            ball: i,
            side: b.side,
            at: lives.place(i, now),
            r: r * spares::size(lives.spare(i, now)),
            lift: 0.0,
        })
        .collect()
}

/// The balls standing on the page of the world `w`, drawn into `arr`: each a glass with its drink, its instrument in it
/// ([`glass::paint`]), as it stands ([`Stance`]).
pub(crate) fn draw(arr: &mut Img<f32>, w: &World) {
    let d = w.d;
    let lives = &d.pic.scene.lives;
    let room = glass_lamp(w.dim);
    spares::draw(arr, w);
    for (b, s) in w.balls.iter().zip(&w.stances) {
        let (level, old) = drink(d, b.ball, w.now);
        let holds = a_glass(d.m(), b.ball, lives.spare(b.ball, w.now));
        let (taken, maybe) = forecast(d, b.ball, w.now, level, holds);
        let cracks = glass::cracks(lives.marks(b.ball, w.now), w.now);
        let (along, across) = s.sides();
        glass::paint(
            arr,
            &Glass {
                at: d.at(b.at.0, b.at.1),
                r: b.r,
                col: glass::worn_colour(d.color(b.side)),
                instrument: &d.pic.scene.instruments[b.side.index()],
                drink: Drink {
                    old,
                    tilt: s.tilt,
                    wave: s.wave,
                    bubbles: s.bubbles.round() as u32,
                    taken,
                    maybe,
                    ..Drink::still(level)
                },
                way: s.way,
                along,
                across,
                turn: s.turn,
                size: if spares::empty(d, b.ball, w.now) { 0.0 } else { 1.0 },
                white: s.white,
                cracks: &cracks,
                faded: weakened(d, b.ball),
                frozen: frozen(d, b.ball),
                gold: gold(d, b.ball, w.now),
                room,
                t: w.now,
            },
        );
    }
}

/// The mats on the page of the frame `d`, which the video has at its time `now`, one for every ball of the match, also
/// for one that is gone, the balls standing on it, `standing`, as `stances` says.
pub(crate) fn mats(d: &Draw, now: f64, standing: &[PageBall], stances: &[Stance]) -> Vec<Mat> {
    let m = d.m();
    let lives = &d.pic.scene.lives;
    let cols = [Side::A, Side::B].map(|side| glass::worn_colour(d.color(side)));
    let alike = glass::apart(cols[0], cols[1]) < ALIKE;
    let beat = d.bar() / 4.0;
    // (a low ball's mat and what is left in its gauge flash on every beat)
    let flash = 0.9 * (1.0 - ss(0.05, 0.40, (now / beat).rem_euclid(1.0)));
    (m.balls.iter().enumerate())
        .map(|(i, b)| {
            let (level, old) = level(d, i, now);
            let (taken, maybe) = forecast(d, i, now, level, b.hp0);
            let lit = (standing.iter().zip(stances))
                .find(|(s, _)| s.ball == i)
                .map_or(0.0, |(_, s)| if low(d, i, now) { s.lit.max(flash) } else { s.lit });
            // (a mat whose ball is gone loses its colour)
            let gone = lives.popped(i, now).map_or(0.0, |t| ss(0.0, 0.5, now - t));
            Mat {
                at: lives.place(i, now),
                turn: mat::turned(d, i, now),
                col: cols[b.side.index()],
                dashed: alike && b.side == Side::B,
                band: Band {
                    level,
                    old,
                    lit,
                    faded: (0.9 * gone).max(weakened(d, i)),
                    gold: gold(d, i, now),
                    taken,
                    maybe,
                    ends: lives.ends(),
                },
                rest: lives.popped(i, now).map_or(0.0, |t| rest(now - t, beat)),
                sunk: (lives.popped(i, now)).map_or(0.0, |t| ss(DARKENS.0, DARKENS.1, (now - t) / beat)),
            }
        })
        .collect()
}

/// From how much drink down a ball is low.
const LOW: f64 = 0.20;

/// How much of its HP the ball `ball` has at the video's time `now`, and how much the slice it is just losing still shows
/// ([`Lives::level`]): what its mat's gauge tells; a winner's fills up again in a bar.
pub(crate) fn level(d: &Draw, ball: usize, now: f64) -> (f64, f64) {
    filled(d, ball, now, d.pic.scene.lives.level(ball, now))
}

/// The same of the glass it stands in ([`Lives::drink`]).
pub(crate) fn drink(d: &Draw, ball: usize, now: f64) -> (f64, f64) {
    filled(d, ball, now, d.pic.scene.lives.drink(ball, now))
}

/// The level and the slice `of` as a winner's fill up again.
fn filled(d: &Draw, ball: usize, now: f64, of: (f64, f64)) -> (f64, f64) {
    let full = cheers(d, ball, now).map_or(0.0, |t| ss(0.0, d.bar(), t));
    (of.0 + (1.0 - of.0) * full, of.1 + (1.0 - of.1) * full)
}

/// How long the ball `ball` has been cheering at the video's time `now`, seconds, if its side has won: from a beat after
/// the winners' headline lands, when the camera is with them.
pub(crate) fn cheers(d: &Draw, ball: usize, now: f64) -> Option<f64> {
    let m = d.m();
    let t = now - d.pic.screen.times.won? - d.bar() / 4.0;
    (t >= 0.0 && m.winner == Some(m.balls[ball].side) && d.pic.scene.lives.popped(ball, now).is_none()).then_some(t)
}

/// How far the ball `ball` has turned to the winners' gold, 0 to 1.
fn gold(d: &Draw, ball: usize, now: f64) -> f64 {
    cheers(d, ball, now).map_or(0.0, |t| ss(0.0, d.bar() / 8.0, t))
}

/// Whether the ball `ball` is low at the video's time `now` (a fifth of the drink in its last glass or less is left), and
/// nothing else is being said about it: nobody aims at it (the target's ring stands there) and no blow is landing on it.
pub(crate) fn low(d: &Draw, ball: usize, now: f64) -> bool {
    if d.pic.scene.lives.spare(ball, now) > 0 {
        return false;
    }
    let (level, old) = drink(d, ball, now);
    let aimed = (d.m().turns.iter())
        .any(|t| t.aim.as_ref().is_some_and(|a| a.ball == ball) && (t.t_aim..t.t_one + 0.6).contains(&now));
    level > 0.0 && level <= LOW && old - level < 0.01 && !aimed
}

/// What the shot aimed at the ball `ball` takes at the video's time `now`, shares of `all` HP (its glass's, or its own) of
/// which it has `level`: for sure, and besides that perhaps (r07 3.10: will it pop?). It is read off the drink and the mat
/// from the aim's second beat until the first blow lands; what may go blinks, there for the first half of every beat.
fn forecast(d: &Draw, ball: usize, now: f64, level: f64, all: f64) -> (f64, f64) {
    let (m, beat) = (d.m(), d.bar() / 4.0);
    let told = (m.turns.iter())
        .find(|t| t.aim.as_ref().is_some_and(|a| a.ball == ball) && (t.t_aim + beat..t.t_one).contains(&now))
        .and_then(|t| t.forecast);
    let Some([least, most]) = told else {
        return (0.0, 0.0);
    };
    let all = all.max(1.0);
    let (least, most) = ((least / all).min(level), (most / all).min(level));
    let there = (now / beat).rem_euclid(1.0) < 0.5;
    (least, if there { most - least } else { 0.0 })
}

/// How far a ball is frozen at the picture's time, and how far it is weakened, 0 to 1 each.
pub(crate) fn frozen(d: &Draw, ball: usize) -> f64 {
    wears(d, ball, State::Frozen)
}
pub(crate) fn weakened(d: &Draw, ball: usize) -> f64 {
    wears(d, ball, State::Weakened)
}

/// How much of the state `what` the ball `ball` is in at the picture's time, 0 to 1 ([`Span::shown`]).
fn wears(d: &Draw, ball: usize, what: State) -> f64 {
    (d.pic.scene.lives.spans.iter())
        .filter(|sp| sp.ball == ball && sp.what == what)
        .map(|sp| sp.shown(d.p, d.bar() / 8.0))
        .fold(0.0, f64::max)
}

/// How much the ball `ball` glows as it shoots at the picture's time, 0 to 1: from its turn's aim to an eighth after
/// its one, coming in and going out over a sixteenth. The page's light round the ball follows it ([`shooters`]).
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
/// units (look spike 2's), as much of it as the ball glows, as dim as a lights-out has the room (`dim`, [`World::dim`]).
/// At its own strength: [`super::lit::World::new`] makes it as strong as the mood's `glow_k`.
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

/// How big the rest sign on the mat of a ball is that popped `age` seconds ago, in beats of `beat` seconds, 0 to 1: it
/// is written half a beat after the pop, once the glass has flown.
fn rest(age: f64, beat: f64) -> f64 {
    let (from, grows, least) = REST;
    let u = (age - from * beat) / grows;
    if u <= 0.0 {
        0.0
    } else {
        lerp(least, 1.0, ss(0.0, 1.0, u))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bf_barfight::Status;

    use super::super::tests::{MATCHES, art, name, picture_of};
    use super::*;

    /// The drink is the HP and the gauge on the mat is the drink: as a turn ends, once its last blow has run out, every
    /// glass holds just what the record says its ball has left.
    #[test]
    fn a_glass_holds_its_balls_hp() {
        let mut seen = 0;
        for m in MATCHES.iter() {
            let lives = Lives::new(m);
            for turn in &m.turns {
                for (i, b) in m.balls.iter().enumerate() {
                    let last = (lives.took(i).iter().map(|b| b.t + b.held))
                        .chain(lives.healed(i).iter().map(|h| h.t))
                        .filter(|&t| t < turn.t_end)
                        .fold(0.0, f64::max);
                    if turn.t_end - last < POURS + SLICE.1 {
                        continue;
                    }
                    let (level, old) = lives.level(i, turn.t_end);
                    let left = turn.hp[i] / b.hp0;
                    assert!(
                        (level - left).abs() < 1e-6 && (old - left).abs() < 1e-6,
                        "{}, turn {}: ball {i} holds {level} and shows {old}, it has {left}",
                        name(m),
                        turn.n
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen > 1000, "{seen} glasses read");
    }

    /// What the shot in the air will take is never more than the glass holds, and is told on the mat as on the drink.
    #[test]
    fn a_forecast_is_no_more_than_the_drink() {
        let mut told = 0;
        for m in MATCHES.iter().step_by(6) {
            let pic = picture_of(Arc::new(m.clone()), art(30));
            for turn in m.turns.iter().filter(|t| t.aim.is_some()) {
                let p = turn.t_one - 0.3 * m.clock.bar / 4.0;
                let d = Draw {
                    pic: &pic,
                    p,
                    view: super::super::camera::WHOLE,
                };
                for mat in mats(&d, p, &[], &[]) {
                    let band = mat.band;
                    assert!(
                        band.taken >= 0.0 && band.maybe >= 0.0 && band.taken + band.maybe <= band.level + 1e-9,
                        "{}, turn {}: {band:?}",
                        name(m),
                        turn.n
                    );
                    told += usize::from(band.taken > 0.0);
                }
            }
        }
        assert!(told > 50, "{told} forecasts");
    }

    /// A ball that a rewind brings back stands again, in a glass without a crack, with something in it.
    #[test]
    fn a_ball_brought_back_has_a_new_glass() {
        // the sample's first ball that pops before the end, brought back two turns later with half its HP
        let (mut m, k, ball) = (MATCHES.iter())
            .find_map(|m| {
                let popped = |t: &bf_barfight::Turn| t.hits.iter().find(|h| h.popped).map(|h| h.ball);
                let (k, ball) = (m.turns.iter().enumerate()).find_map(|(k, t)| Some((k, popped(t)?)))?;
                (k + 2 < m.turns.len()).then(|| (m.clone(), k, ball))
            })
            .expect("a pop before the end");
        let (t, what) = (m.turns[k + 2].t_one, StatusKind::Returned(m.balls[ball].hp0 / 2.0));
        m.turns[k + 2].status.push(Status { t, ball, what });
        let lives = Lives::new(&m);
        assert!(!lives.stands(ball, t - 1e-3) && lives.stands(ball, t), "{}", name(&m));
        assert!(!lives.marks(ball, t - 1e-3).is_empty() && lives.marks(ball, t).is_empty());
        let level = lives.level(ball, t + POURS).0;
        assert!((level - 0.5).abs() < 1e-9, "{}: {level} full", name(&m));
    }
}
