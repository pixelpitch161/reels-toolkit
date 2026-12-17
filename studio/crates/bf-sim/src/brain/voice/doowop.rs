//! VOICE's level 2 special, DOO-WOP (the owner's pick BV7, a variation on SO12 backing singers): it hops onto a
//! mark and three backing singers, small Voices rimmed in cyan, gold and pink, slide in behind it. From the next
//! beat, on every half beat for six beats, one of them sings a word that flies at the enemy like a bullet, DOO and
//! WOP in turn, the singers taking turns so the stream never stops ([`SHOTS`] in all). Then the three sing SH-BOOM!
//! together: the big word flies from the middle singer and knocks the enemy back on the eighth beat. The singers
//! slide off and the karaoke goes on.
//!
//! The words home in on the enemy and hit when they reach it, unless something holds it. The singers stand in a
//! shallow arc behind the Voice on the screen ([`SPOTS`]: the middle one far enough back to show over its head, the
//! others to its sides), so the mark is the nearest spot to where it stands that leaves them room inside the ropes,
//! and not on top of the enemy. Caught in a hop when it starts (the big jump of a line), it lands first. While they
//! sing it stands, but hops out of the way of an enemy that comes too near; each word holds the enemy off a little.
//!
//! Events: `vd_start` (its theme, when the hop to the mark starts, when the singers are in place, the beat, how far
//! from the middle the singers may stand);
//! `vd_shot` (which word, which singer, the word: 0 DOO, 1 WOP, 2 SH-BOOM!, from x, y, when it arrives); `vd_hit`
//! (which word, x, y, which singer, 1 for SH-BOOM!, 1 if it hurt); `vd_end`. Its hop onto the mark is a `vk_hop`
//! (from word -1 to word -1). Hits: `doo` (a word), `shboom` (the big one).

use bf_core::event::Value;

use super::super::{clamp, unit};
use super::{D, U, fv, iv};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "DOO-WOP";
/// Where the three singers stand round the Voice, across the screen ([`U`]) and toward the camera ([`D`]).
pub const SPOTS: [(f64, f64); 3] = [(-1.35, -1.0), (0.0, -2.0), (1.35, -1.0)];
/// A singer's radius on the floor (they are small Voices).
pub const SINGER_R: f64 = 0.42;
/// Beats from the start to when the singers are in place (the hop onto the mark).
pub const IN: f64 = 1.0;
/// Words fired before SH-BOOM!, beats between two, beats a word flies.
pub const SHOTS: usize = 13;
pub const EVERY: f64 = 0.5;
pub const FLY: f64 = 0.64;
/// Beats from the singers in place to when SH-BOOM! flies, and to when it lands.
pub const BOOM_GO: f64 = 6.4;
pub const BOOM_AT: f64 = 7.0;
/// Beats from the singers in place to the end (the karaoke may go on from the next beat).
const END: f64 = 7.5;
/// Damage: a word, and SH-BOOM!; their knocks (each word holds the enemy off a little, SH-BOOM! sends it flying).
const DMG_SHOT: f64 = 1.5;
const DMG_BOOM: f64 = 10.0;
const KNOCK_SHOT: f64 = 0.3;
const KNOCK_BOOM: f64 = 1.5;
/// How near the enemy its mark may be, centre to centre.
const CLEAR: f64 = 1.5;
/// The hop onto the mark: its lift for no way at all, and per unit of way (most [`HOP_MAX`]).
const HOP_0: f64 = 0.45;
const HOP_PER: f64 = 0.3;
const HOP_MAX: f64 = 1.5;
/// While they sing, it hops out of the enemy's way when it comes this near (centre to centre): this far, in this
/// many beats, at most once in [`DODGE_EVERY`] beats.
const DODGE_R: f64 = 1.4;
const DODGE_WAY: f64 = 1.8;
const DODGE_BEATS: f64 = 0.5;
const DODGE_EVERY: f64 = 2.0;
const DODGE_LIFT: f64 = 0.6;
/// Knocked this far out of where the singers have room behind it, it hops back onto a mark (as soon as it may dodge
/// again).
const ASTRAY: f64 = 0.3;

/// A word on its way.
#[derive(Clone, Copy, Debug)]
struct Flight {
    /// Which word (the last is SH-BOOM!), which singer sang it.
    n: usize,
    i: usize,
    /// When it reaches the enemy.
    arrive: f64,
}

/// A DOO-WOP under way.
#[derive(Clone, Debug, Default)]
pub struct Doo {
    /// When the hop onto the mark starts (it may land first), and when the singers are in place.
    t_go: f64,
    t0: f64,
    /// The hop onto the mark (or out of the enemy's way): from, to, when it leaves and when it lands; the first is
    /// taken once it is on its feet.
    hop: Option<(V2, V2, f64, f64)>,
    hopped: bool,
    /// When it last hopped out of the enemy's way.
    t_dodge: f64,
    /// Words fired so far (SH-BOOM! last), and those on their way.
    fired: usize,
    flying: Vec<Flight>,
}

/// Where the singers may stand: inside the ropes by a little more than their radius.
fn singer_lim(f: &Fight) -> f64 {
    f.rules.a - SINGER_R - 0.08
}

/// Where the three singers stand round the Voice at `p`, held inside the ropes (`lim` from the middle).
pub fn spots(p: V2, lim: f64) -> [V2; 3] {
    SPOTS.map(|(ou, od)| {
        let q = geom::add(p, geom::add(geom::scale(U, ou), geom::scale(D, od)));
        [clamp(q[0], -lim, lim), clamp(q[1], -lim, lim)]
    })
}

/// The singers' spots of fighter `k` now.
fn spots_now(f: &Fight, k: usize) -> [V2; 3] {
    spots(f.balls[k].p, singer_lim(f))
}

/// Where the Voice may stand while they sing: the singers have room inside the ropes. Low and high corners.
fn room(f: &Fight, k: usize) -> (V2, V2) {
    room_in(f.rules.a, radius(f, k))
}

/// [`room`] in a ring `a` from the middle to the ropes, for a Voice of radius `r`.
fn room_in(a: f64, r: f64) -> (V2, V2) {
    let lim = a - r - 0.05;
    let back = a - SINGER_R - 0.08;
    let (mut lo, mut hi) = ([-lim, -lim], [lim, lim]);
    for (ou, od) in SPOTS {
        let off = geom::add(geom::scale(U, ou), geom::scale(D, od));
        for ax in 0..2 {
            lo[ax] = lo[ax].max(-back - off[ax]);
            hi[ax] = hi[ax].min(back - off[ax]);
        }
    }
    (lo, hi)
}

/// The mark: the nearest spot to where it stands that leaves the singers room inside the ropes, kept off the enemy.
fn mark(f: &Fight, k: usize) -> V2 {
    let (lo, hi) = room(f, k);
    let keep = |q: V2| [clamp(q[0], lo[0], hi[0]), clamp(q[1], lo[1], hi[1])];
    let mut m = keep(f.balls[k].p);
    let foe = f.balls[1 - k].p;
    let gap = geom::sub(m, foe);
    let d = geom::norm(gap);
    if d < CLEAR {
        let away = if d > 1e-6 { geom::div(gap, d) } else { D };
        m = keep(geom::add(foe, geom::scale(away, CLEAR)));
    }
    m
}

/// Starts it. The karaoke rests: the words not yet sung go out, quietly. Standing, or just taken off for the next
/// word, it hops onto its mark now; caught in the big jump, it lands first.
pub fn start(f: &mut Fight, k: usize) {
    super::ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    // caught in a hop along its line that left before now: it lands on the next word on its beat, and stays there
    let lands = f.brain.voice[k].line.as_ref().and_then(|l| {
        let i = l.lit.iter().rposition(Option::is_some)?;
        let due = l.t0 + super::AT.get(i + 1)? * beat;
        let left = l.lit[i]?;
        (f.balls[k].air && !l.broken && left < t - 1e-9 && due > t - 1e-9).then_some(due)
    });
    let t_go = lands.unwrap_or_else(|| {
        super::rest(f, k);
        t
    });
    let t0 = t_go + IN * beat;
    let theme = f.brain.voice[k].doo_theme;
    f.brain.voice[k].doo = Some(Doo {
        t_go,
        t0,
        t_dodge: f64::NEG_INFINITY,
        ..Doo::default()
    });
    let lim = singer_lim(f);
    f.ev(
        "vd_start",
        k as i64,
        vec![iv(theme), fv(t_go), fv(t0), fv(beat), fv(lim)],
    );
}

/// Whether a DOO-WOP of fighter `k` is under way: the karaoke waits.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.voice[k].doo.is_some()
}

/// It steps up: the hop onto its mark (a little hop in place when it stands on it), unless something holds it.
fn hop(f: &mut Fight, k: usize, d: &mut Doo) {
    d.hopped = true;
    if super::held(f, k) {
        return;
    }
    let beat = f.rules.beat;
    let to = mark(f, k);
    let land = d.t0.max(f.t + 0.5 * beat);
    let way = geom::norm(geom::sub(to, f.balls[k].p));
    let lift = (HOP_0 + HOP_PER * way).min(HOP_MAX);
    hop_to(f, k, d, to, land, lift);
}

/// A hop from where it stands to `to`, landing at `land`, `lift` high at the top.
fn hop_to(f: &mut Fight, k: usize, d: &mut Doo, to: V2, land: f64, lift: f64) {
    let t = f.t;
    let from = f.balls[k].p;
    let secs = (land - t).max(1e-3);
    let b = &mut f.balls[k];
    b.air = true;
    b.v = geom::div(geom::sub(to, from), secs);
    d.hop = Some((from, to, t, land));
    f.ev("vk_hop", k as i64, vec![iv(-1), iv(-1), fv(land), fv(lift)]);
}

/// While they sing: the enemy has come too near, so it hops out of the way (away from it, or to a side when the
/// ropes are behind it), as far as the singers' room lets it; or it has been knocked out of that room (against the
/// ropes behind it, where the singers would crowd it), so it hops back onto a mark. At most once in [`DODGE_EVERY`]
/// beats, and only on its feet.
fn dodge(f: &mut Fight, k: usize, d: &mut Doo) {
    let (t, beat) = (f.t, f.rules.beat);
    if t < d.t_dodge + DODGE_EVERY * beat || super::held(f, k) || f.balls[k].boost > super::STEADY {
        return;
    }
    let me = f.balls[k].p;
    let foe = f.balls[1 - k].p;
    let gap = geom::sub(me, foe);
    let dist = geom::norm(gap);
    let (lo, hi) = room(f, k);
    if dist > DODGE_R {
        let out = (0..2)
            .map(|ax| (lo[ax] - me[ax]).max(me[ax] - hi[ax]))
            .fold(0.0, f64::max);
        if out > ASTRAY {
            d.t_dodge = t;
            let to = mark(f, k);
            hop_to(f, k, d, to, t + DODGE_BEATS * beat, DODGE_LIFT);
        }
        return;
    }
    let keep = |q: V2| [clamp(q[0], lo[0], hi[0]), clamp(q[1], lo[1], hi[1])];
    let away = if dist > 1e-6 { geom::div(gap, dist) } else { D };
    let side = [-away[1], away[0]];
    let best = [away, side, geom::scale(side, -1.0)]
        .into_iter()
        .map(|u| keep(geom::add(me, geom::scale(u, DODGE_WAY))))
        .max_by(|a, b| {
            let da = geom::norm(geom::sub(*a, foe));
            let db = geom::norm(geom::sub(*b, foe));
            da.total_cmp(&db)
        })
        .unwrap_or(me);
    if geom::norm(geom::sub(best, foe)) < dist + 0.3 {
        return;
    }
    d.t_dodge = t;
    hop_to(f, k, d, best, t + DODGE_BEATS * beat, DODGE_LIFT);
}

/// Fires word `n` (SH-BOOM! is the last): from its singer's spot, at the enemy.
fn fire(f: &mut Fight, k: usize, d: &mut Doo, n: usize) {
    let beat = f.rules.beat;
    let big = n == SHOTS;
    let i = if big { 1 } else { n % 3 };
    let word = if big { 2 } else { (n % 2) as i64 };
    let fly = if big { BOOM_AT - BOOM_GO } else { FLY };
    let at = spots_now(f, k)[i];
    let arrive = f.t + fly * beat;
    d.flying.push(Flight { n, i, arrive });
    let data = vec![iv(n as i64), iv(i as i64), iv(word), fv(at[0]), fv(at[1]), fv(arrive)];
    f.ev("vd_shot", k as i64, data);
}

/// Word `w` reaches the enemy: it hurts unless something holds them; SH-BOOM! knocks them back.
fn arrive(f: &mut Fight, k: usize, w: Flight) {
    let o = 1 - k;
    let big = w.n == SHOTS;
    let from = spots_now(f, k)[w.i];
    let foe = f.balls[o].p;
    let way = geom::sub(foe, from);
    let away = if geom::norm(way) > 1e-6 { unit(way) } else { D };
    let at = geom::sub(foe, geom::scale(away, radius(f, o)));
    let dmg_x = f.brain.voice[k].dmg_x;
    let mut hurt = false;
    if !f.balls[o].held {
        let (dmg, kind) = if big { (DMG_BOOM, "shboom") } else { (DMG_SHOT, "doo") };
        hurt = f.damage(k, o, dmg * dmg_x, kind, at, 0);
        if hurt {
            f.knock(o, away, if big { KNOCK_BOOM } else { KNOCK_SHOT });
        }
    }
    let data = vec![
        iv(w.n as i64),
        fv(at[0]),
        fv(at[1]),
        iv(w.i as i64),
        iv(i64::from(big)),
        iv(i64::from(hurt)),
    ];
    f.ev("vd_hit", k as i64, data);
}

/// Its step: the hop onto the mark once it is on its feet, the words on their half beats, SH-BOOM!, the end.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut d) = f.brain.voice[k].doo.take() else {
        return;
    };
    let (t, beat) = (f.t, f.rules.beat);
    if !d.hopped && t + 1e-9 >= d.t_go && !f.balls[k].air {
        hop(f, k, &mut d);
    }
    // on its way to the mark (a knock that throws it off lands it where it is)
    if let Some((a, b, off, land)) = d.hop {
        if !f.balls[k].air {
            d.hop = None;
        } else if t + 1e-9 >= land {
            let ball = &mut f.balls[k];
            ball.p = b;
            ball.air = false;
            ball.v = geom::scale(U, 1e-3);
            d.hop = None;
        } else {
            let u = clamp((t - off) / (land - off).max(1e-6), 0.0, 1.0);
            f.balls[k].p = geom::add(a, geom::scale(geom::sub(b, a), u));
        }
    }
    if d.hopped
        && d.hop.is_none()
        && t + 1e-9 >= d.t0
        && t + (DODGE_BEATS + 0.25) * beat < d.t0 + END * beat
        && !f.balls[k].air
    {
        dodge(f, k, &mut d);
    }
    while d.fired <= SHOTS {
        let due = if d.fired == SHOTS {
            BOOM_GO
        } else {
            EVERY * d.fired as f64
        };
        if t + 1e-9 < d.t0 + due * beat {
            break;
        }
        let n = d.fired;
        d.fired += 1;
        fire(f, k, &mut d, n);
    }
    let (now, later): (Vec<Flight>, Vec<Flight>) = d.flying.iter().partition(|w| t + 1e-9 >= w.arrive);
    d.flying = later;
    for w in now {
        arrive(f, k, w);
    }
    if t + 1e-9 >= d.t0 + END * beat && d.flying.is_empty() && d.hop.is_none() {
        f.ev("vd_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.voice[k].doo = Some(d);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anywhere the Voice may stand while they sing, its singers stand inside the ropes just as [`SPOTS`] has them
    /// (none held in by the ropes, so none crowds it), and that room is most of the ring.
    #[test]
    fn the_singers_fit_wherever_it_may_stand() {
        let (a, r) = (3.0, 0.6);
        let (lo, hi) = room_in(a, r);
        assert!(hi[0] - lo[0] > 2.5 && hi[1] - lo[1] > 2.5, "room {lo:?} to {hi:?}");
        let lim = a - SINGER_R - 0.08;
        for i in 0..=10 {
            for j in 0..=10 {
                let p = [
                    lo[0] + (hi[0] - lo[0]) * f64::from(i) / 10.0,
                    lo[1] + (hi[1] - lo[1]) * f64::from(j) / 10.0,
                ];
                for (q, (ou, od)) in spots(p, lim).iter().zip(SPOTS) {
                    let free = geom::add(p, geom::add(geom::scale(U, ou), geom::scale(D, od)));
                    assert!(geom::norm(geom::sub(*q, free)) < 1e-9, "at {p:?}");
                }
            }
        }
    }
}
