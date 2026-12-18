//! VOICE's level 3 special, WORD STEPS (the owner's pick DR4, a variation on VH6 do re mi): it sings up the scale,
//! DO RE MI FA SO LA TI, one note a beat, and each note raises a karaoke word block in front of the enemy, each a
//! step higher than the last, so the enemy is pushed up a stair of words, a hop a beat, and each landing hurts a
//! little. The high DO! raises the big gold block on top; half a beat after the enemy lands on it, every block
//! bursts into flying letters and the enemy falls through to the floor, which hurts and knocks it away.
//!
//! The stair is a straight row of blocks ([`BLOCKS`], [`STEP`] apart, the big one a little further) running across
//! the screen from where the enemy stands ([`U`] or back along it), or away from the camera or toward it when that
//! fits better, kept inside the ropes and off the Voice ([`layout`]). The engine holds the enemy (`Ball::held`: the
//! fight does not move it and nothing clashes with it) and carries it from block to block, dazed, starting no
//! attack of its own; how high it stands is the picture's, from the blocks' heights ([`height`]). The Voice stays
//! where it is and sings; its karaoke rests (a hop under way lands first). It starts only with the enemy free (not
//! in a move of its own that drives it) and not during DOO-WOP; a start that has to wait waits up to [`WAIT`]
//! beats. Anything that takes hold of either fighter while it runs (the Voice stunned, held or smashed; the enemy
//! grabbed, rewinding, off on a move of its own) breaks it: the enemy is let go where it is.
//!
//! Events: `vw_start` (when the enemy's first hop leaves, the first note, the beat, the stair's way x, y, where the
//! enemy stood x, y, then each block's x, y); `vw_note` (which note, on its beat: the block rises and the Voice
//! sings it); `vw_land` (which block, x, y, 1 if it hurt); `vw_burst`; `vw_drop` (x, y, 1 if it hurt); `vw_break`;
//! `vw_end`. Hits: `wordstep` (a landing), `worddrop` (the fall).

use bf_core::event::Value;

use super::super::clamp;
use super::{D, U, fv, iv};
use crate::fight::{Fight, rewinding, stunned};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "WORD STEPS";
/// The notes it sings, one a block; the last is the big one.
pub const NOTES: [&str; BLOCKS] = ["DO", "RE", "MI", "FA", "SO", "LA", "TI", "DO!"];
/// Blocks in the stair.
pub const BLOCKS: usize = 8;
/// Beats from the start (the enemy's first hop leaves) to the first note.
pub const IN: f64 = 1.0;
/// Beats after a note's beat that the enemy lands on its block.
pub const ON: f64 = 0.25;
/// Beats from the first note to the burst, and to the enemy hitting the floor.
pub const BURST: f64 = 7.75;
pub const DROP: f64 = 8.45;
/// The blocks along the stair: centre to centre, and the big one's gap.
pub const STEP: f64 = 0.55;
pub const STEP_BIG: f64 = 0.62;
/// How much higher each block stands than the last (the first stands this high).
pub const RISE: f64 = 0.3;
/// Damage: a landing, and the fall; the fall's knock.
const DMG_STEP: f64 = 1.4;
const DMG_DROP: f64 = 12.0;
const KNOCK_DROP: f64 = 1.2;
/// Beats a start may wait for the enemy to be free and DOO-WOP to end.
pub const WAIT: f64 = 8.0;
/// Seconds of daze the enemy is given each step it is carried (so it ends just after it is let go).
const DAZE: f64 = 0.05;
/// How near the Voice a block may stand, centre to centre, if the stair can help it.
const CLEAR: f64 = 1.3;

/// How high block `i` stands.
pub fn height(i: usize) -> f64 {
    RISE * (i + 1) as f64
}

/// How far block `i` stands along the stair from the first.
fn along(i: usize) -> f64 {
    if i + 1 < BLOCKS {
        STEP * i as f64
    } else {
        STEP * (BLOCKS - 2) as f64 + STEP_BIG
    }
}

/// A WORD STEPS under way.
#[derive(Clone, Debug)]
pub struct Steps {
    /// When the enemy's first hop leaves, and the first note.
    t_go: f64,
    t0: f64,
    /// Where the enemy stood, and the blocks.
    from: V2,
    at: [V2; BLOCKS],
    /// Notes sung, landings made, whether the blocks have burst.
    sung: usize,
    landed: usize,
    burst: bool,
}

/// The stair: its way and its blocks, for an enemy at `foe` and the Voice at `me`, every block's centre inside
/// `lim` of the middle. Across the screen either way first, then away from the camera, then toward it; the stair
/// starts as near the enemy as fits (the first hop carries it there), and a stair that keeps off the Voice wins over
/// one that does not. (Away from the camera or toward it, the blocks stand one behind another on the screen and
/// hide each other's words, so across is worth a longer first hop.)
pub fn layout(foe: V2, me: V2, lim: f64) -> (V2, [V2; BLOCKS]) {
    let len = along(BLOCKS - 1);
    let ways = [
        (U, 0.0),
        (geom::scale(U, -1.0), 0.0),
        (geom::scale(D, -1.0), 1.5),
        (D, 2.0),
    ];
    let mut best: Option<(f64, V2, [V2; BLOCKS])> = None;
    for (way, rank) in ways {
        // the starts that keep the whole stair inside
        let (mut lo, mut hi) = ([0.0; 2], [0.0; 2]);
        for ax in 0..2 {
            let run = way[ax] * len;
            (lo[ax], hi[ax]) = (-lim - run.min(0.0), lim - run.max(0.0));
        }
        if lo[0] > hi[0] || lo[1] > hi[1] {
            continue;
        }
        // tried from the enemy's spot and shifted along the way and across it, kept inside: the nearest wins
        let side = [-way[1], way[0]];
        for a in 0..=16 {
            for c in 0..=16 {
                let (sa, sc) = (0.25 * f64::from(a) - 3.5, 0.25 * f64::from(c) - 2.0);
                let q = geom::add(foe, geom::add(geom::scale(way, sa), geom::scale(side, sc)));
                let start = [clamp(q[0], lo[0], hi[0]), clamp(q[1], lo[1], hi[1])];
                let at: [V2; BLOCKS] = std::array::from_fn(|i| geom::add(start, geom::scale(way, along(i))));
                let crowds = at.iter().any(|q| geom::norm(geom::sub(*q, me)) < CLEAR);
                let cost = geom::norm(geom::sub(start, foe)) + rank + if crowds { 5.0 } else { 0.0 };
                if best.as_ref().is_none_or(|b| cost < b.0 - 1e-12) {
                    best = Some((cost, way, at));
                }
            }
        }
    }
    // (a ring too small for any stair: it stands them all where the enemy is)
    best.map_or((U, [foe; BLOCKS]), |(_, way, at)| (way, at))
}

/// Whether something besides a hold drives fighter `o` now: grabbed or pinned, in a hop, a step, a strut, a dive or
/// a flight of its own, anchored, smashed or rewinding.
fn driven(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.grabbed
        || b.pinned
        || b.air
        || b.walking
        || b.smashed > 0.0
        || b.anc.is_some()
        || b.swan.is_some()
        || b.strut.is_some()
        || b.dive.is_some()
        || rewinding(f, o)
}

/// Whether nothing else drives fighter `o` now: not held either.
fn free(f: &Fight, o: usize) -> bool {
    !f.balls[o].held && !driven(f, o)
}

/// Whether a WORD STEPS of fighter `k` is under way.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.voice[k].steps.is_some()
}

/// Whether fighter `k` may start one now.
fn may(f: &Fight, k: usize) -> bool {
    f.winner.is_none()
        && !on(f, k)
        && !super::doowop::on(f, k)
        && !super::quake::on(f, k)
        && !super::held(f, k)
        && !stunned(f, k)
        && free(f, 1 - k)
}

/// The roster fires it: it starts now, or waits (up to [`WAIT`] beats) for the enemy to be free and DOO-WOP to end.
pub fn fire(f: &mut Fight, k: usize) {
    if may(f, k) {
        start(f, k);
    } else if !on(f, k) {
        f.brain.voice[k].steps_wait = Some(f.t);
    }
}

/// Starts it: the stair is laid, the enemy is taken hold of and its first hop leaves; the karaoke rests (a hop
/// under way lands first, as for DOO-WOP).
fn start(f: &mut Fight, k: usize) {
    super::ready(f, k);
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.voice[k].steps_wait = None;
    if !f.balls[k].air {
        super::rest(f, k);
    }
    let lim = f.rules.a - crate::fight::radius(f, o) - 0.05;
    let from = f.balls[o].p;
    let (way, at) = layout(from, f.balls[k].p, lim);
    let ball = &mut f.balls[o];
    ball.held = true;
    ball.v = geom::scale(way, 1e-3);
    let t0 = t + IN * beat;
    f.brain.voice[k].steps = Some(Steps {
        t_go: t,
        t0,
        from,
        at,
        sung: 0,
        landed: 0,
        burst: false,
    });
    let mut data = vec![
        fv(t),
        fv(t0),
        fv(beat),
        fv(way[0]),
        fv(way[1]),
        fv(from[0]),
        fv(from[1]),
    ];
    for q in at {
        data.push(fv(q[0]));
        data.push(fv(q[1]));
    }
    f.ev("vw_start", k as i64, data);
}

/// Lets the enemy go: the fight moves it again, at the shared speed along `way`.
fn release(f: &mut Fight, o: usize, way: V2) {
    let v = f.rules.v;
    let b = &mut f.balls[o];
    b.held = false;
    let n = geom::norm(way);
    b.v = if n > 1e-9 {
        geom::scale(way, v / n)
    } else {
        geom::scale(U, v)
    };
}

/// Where the enemy is carried at `t`: hopping from where it stood onto the first block, then from block to block,
/// leaving each as it lands on it and landing on the next just after the next note.
fn carried(s: &Steps, beat: f64, t: f64) -> V2 {
    let land = |i: usize| s.t0 + (i as f64 + ON) * beat;
    let ease = |u: f64| {
        let u = clamp(u, 0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    if t < land(0) {
        let u = (t - s.t_go) / (land(0) - s.t_go).max(1e-6);
        return geom::add(s.from, geom::scale(geom::sub(s.at[0], s.from), ease(u)));
    }
    for i in 0..BLOCKS - 1 {
        if t < land(i + 1) {
            let u = (t - land(i)) / beat;
            return geom::add(s.at[i], geom::scale(geom::sub(s.at[i + 1], s.at[i]), ease(u)));
        }
    }
    s.at[BLOCKS - 1]
}

/// Its step: a start that waited, the notes on their beats, the enemy carried up the stair and hurt as it lands,
/// the burst, the fall, the end; or the break, when something takes hold of either fighter.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if let Some(since) = f.brain.voice[k].steps_wait {
        if t > since + WAIT * beat || f.winner.is_some() {
            f.brain.voice[k].steps_wait = None;
        } else if may(f, k) {
            start(f, k);
        }
    }
    let Some(mut s) = f.brain.voice[k].steps.take() else {
        return;
    };
    // something has taken hold of one of them (or the fight is over): the enemy is let go where it is
    if f.winner.is_some() || super::held(f, k) || stunned(f, k) || driven(f, o) {
        release(f, o, geom::scale(U, 1.0));
        f.ev("vw_break", k as i64, Vec::<Value>::new());
        return;
    }
    while s.sung < BLOCKS && t + 1e-9 >= s.t0 + s.sung as f64 * beat {
        f.ev("vw_note", k as i64, vec![iv(s.sung as i64)]);
        s.sung += 1;
    }
    if t + 1e-9 < s.t0 + DROP * beat {
        let p = carried(&s, beat, t);
        let b = &mut f.balls[o];
        b.p = p;
        // dazed on the stair: it starts no attack of its own until it is let go
        b.stun = b.stun.max(DAZE);
    }
    let dmg_x = f.brain.voice[k].dmg_x;
    while s.landed < BLOCKS && t + 1e-9 >= s.t0 + (s.landed as f64 + ON) * beat {
        let i = s.landed;
        s.landed += 1;
        let q = s.at[i];
        f.balls[o].p = q;
        let hurt = f.damage(k, o, DMG_STEP * dmg_x, "wordstep", q, 0);
        f.ev(
            "vw_land",
            k as i64,
            vec![iv(i as i64), fv(q[0]), fv(q[1]), iv(i64::from(hurt))],
        );
        if f.winner.is_some() {
            release(f, o, geom::scale(U, 1.0));
            f.ev("vw_end", k as i64, Vec::<Value>::new());
            return;
        }
    }
    if !s.burst && t + 1e-9 >= s.t0 + BURST * beat {
        s.burst = true;
        f.ev("vw_burst", k as i64, Vec::<Value>::new());
    }
    if t + 1e-9 >= s.t0 + DROP * beat {
        let q = s.at[BLOCKS - 1];
        f.balls[o].p = q;
        let gap = geom::sub(q, f.balls[k].p);
        let away = if geom::norm(gap) > 1e-6 { gap } else { D };
        release(f, o, away);
        let hurt = f.damage(k, o, DMG_DROP * dmg_x, "worddrop", q, 0);
        if hurt {
            f.knock(o, away, KNOCK_DROP);
        }
        f.ev("vw_drop", k as i64, vec![fv(q[0]), fv(q[1]), iv(i64::from(hurt))]);
        f.ev("vw_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.voice[k].steps = Some(s);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever the enemy and the Voice stand in the ring, the stair's blocks stand inside the ropes, a step apart
    /// along one straight way, each higher than the last; and, with the Voice in the middle, off it.
    #[test]
    fn the_stair_fits_wherever_they_stand() {
        let lim = 3.0 - 0.6 - 0.05;
        let mut crowded = 0;
        for i in 0..=12 {
            for j in 0..=12 {
                let foe = [
                    -lim + 2.0 * lim * f64::from(i) / 12.0,
                    -lim + 2.0 * lim * f64::from(j) / 12.0,
                ];
                for me in [[0.0, 0.0], [-1.5, 1.0], [2.0, -2.0]] {
                    let (way, at) = layout(foe, me, lim);
                    for (n, q) in at.iter().enumerate() {
                        assert!(
                            q[0].abs() <= lim + 1e-9 && q[1].abs() <= lim + 1e-9,
                            "{foe:?}: block {n} {q:?}"
                        );
                        let off = geom::sub(*q, at[0]);
                        assert!(
                            (geom::dot(off, way) - along(n)).abs() < 1e-9,
                            "{foe:?}: block {n} off the way"
                        );
                    }
                    if at.iter().any(|q| geom::norm(geom::sub(*q, me)) < CLEAR) {
                        crowded += 1;
                    }
                }
            }
        }
        // the four ways, shifted along and across, always find room off the Voice in a full-size ring
        assert_eq!(crowded, 0, "{crowded} stairs crowd the Voice");
        assert!((1..BLOCKS).all(|i| height(i) > height(i - 1)));
    }
}
