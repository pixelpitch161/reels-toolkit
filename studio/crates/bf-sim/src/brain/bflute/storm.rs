//! BASS FLUTE's low-HP special, ONE DROP, once a fight: one drop of rain falls on it, slowly, all the way down: the first
//! water that has ever touched it. It looks up, and taps its tip on the floor once. The crowd's umbrellas open, wave
//! after wave, the sky goes dark, and eight of them come down shoulder to shoulder as one wall across the ring, which
//! sweeps the enemy into the ropes, hops over it, sweeps it back across into the ropes on the other side, and closes
//! round it in the middle. Eight furled spokes, nothing moves, not a sound; then all eight burst open at once. After
//! that the sun is out: the floor is dry, and the flute's canopy is new, all eight panels loaded.
//!
//! The wall runs parallel to the ropes along one axis of the ring (`ax`), first toward `way` on it ([`line`]), wide enough
//! that nobody gets round it. It pushes what it meets (`Ball::held`, dazed) unless a move of the enemy's own has it out
//! of reach. The flute marches behind it, in a lane beside the enemy, and stands outside when it closes; while all this
//! runs it takes only [`GUARD`] of a hit and nothing moves it. Its two slams never knock out: the bloom does.
//!
//! Events: `bf_low` (x, y, the beat); `bf_plip` (x, y); `bf_tap` (x, y); `bf_sky`; `bf_wall` (the axis, the way, where the
//! line stands on it, the ring's limit, the flute's lane, the enemy's x, y); `bf_slam` (0 or 1, x, y, 1 when it had it);
//! `bf_over`; `bf_curl` (the middle x, y, where the flute will stand x, y); `bf_spokes` (x, y); `bf_hush`; `bf_bloom`
//! (x, y, 1 when it hit); `bf_down` (x, y); `bf_low_end`. Hits: `wall`, `bloom`.

use bf_core::event::Value;

use super::super::clamp;
use super::{DAZE, EARLY, PANELS, TUNE, driven, ease, free, fv, inside, iv, leaves_standing, mix, release, throw};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Beats from its start: everybody looks up at the drop, it lands, the tap, the crowd opens, the wall lands, it
/// starts, the first ropes, it is over the enemy, the other ropes, it has closed round the enemy, silence, the bloom,
/// the enemy is down, and it is over.
pub const LOOK: f64 = 1.0;
pub const PLIP: f64 = 2.5;
pub const TAP: f64 = 3.0;
pub const SKY: f64 = 4.0;
pub const WALL: f64 = 5.0;
pub const PUSH: f64 = 6.0;
pub const ROPE1: f64 = 7.0;
pub const OVER: f64 = 7.5;
pub const ROPE2: f64 = 8.0;
pub const SPOKES: f64 = 9.0;
pub const HUSH: f64 = 10.0;
pub const BLOOM: f64 = 11.0;
pub const DOWN: f64 = 11.7;
pub const END: f64 = 12.0;
/// How much of a hit lands on the flute meanwhile.
pub(crate) const GUARD: f64 = 0.3;
/// The wall's cloth, from its line to the centre of what it pushes; and how far behind it the flute marches.
pub const CLOTH: f64 = 0.85;
pub const BEHIND: f64 = 0.95;
/// How far past the enemy, at the ropes, it lands when it hops over.
pub const PAST: f64 = 0.35;
/// How far to the side of the enemy the flute's lane is.
const LANE: f64 = 1.5;
/// How far off the middle it closes, at most.
const MIDDLE: f64 = 0.7;
/// How near the middle the enemy must be for the bloom to have it.
const NEAR: f64 = 1.6;
/// Damage: a slam, and the bloom.
const DMG_SLAM: f64 = 3.5 * TUNE;
const DMG_BLOOM: f64 = 11.0 * TUNE;

/// One under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Storm {
    t0: f64,
    /// Where the flute stood.
    me: V2,
    /// The wall: its axis, its way, where it lands on it; how far a centre may go on either axis; the flute's lane.
    ax: usize,
    way: f64,
    s0: f64,
    lim: f64,
    lane: f64,
    /// Where the enemy was when it began to close, the middle it closes on, where the flute goes.
    foe: V2,
    mid: V2,
    out: V2,
    /// Whether it has the enemy, and the marks handled.
    has: bool,
    done: usize,
}

/// Its marks, in order.
const MARKS: [(f64, &str); 13] = [
    (PLIP, "bf_plip"),
    (TAP, "bf_tap"),
    (SKY, "bf_sky"),
    (WALL, "bf_wall"),
    (ROPE1, "bf_slam"),
    (OVER, "bf_over"),
    (ROPE2, "bf_slam"),
    (ROPE2, "bf_curl"),
    (SPOKES, "bf_spokes"),
    (HUSH, "bf_hush"),
    (BLOOM, "bf_bloom"),
    (DOWN, "bf_down"),
    (END - EARLY, "bf_low_end"),
];

/// Where the wall's line is on its axis `into` beats from the start, along its way (`s0`: where it lands).
pub fn line(into: f64, s0: f64, lim: f64) -> f64 {
    let end = lim - CLOTH;
    let u = |a: f64, b: f64| clamp((into - a) / (b - a), 0.0, 1.0);
    // slow to start, fastest into the ropes
    let run = |u: f64| u * u * (1.6 - 0.6 * u);
    if into < ROPE1 {
        s0 + (end - s0) * run(u(PUSH, ROPE1))
    } else if into < OVER {
        end + (lim + PAST - end) * u(ROPE1, OVER)
    } else {
        lim + PAST - (lim + PAST + end) * run(u(OVER, ROPE2))
    }
}

/// Starts it: the drop is on its way.
pub fn start(f: &mut Fight, k: usize) {
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, 1 - k);
    f.balls[k].held = true;
    f.balls[k].boost = 0.0;
    let s = &mut f.brain.bflute[k];
    s.open = false;
    s.aiming = false;
    s.lane = None;
    s.storm = Some(Storm {
        t0: f.t,
        me,
        ax: 0,
        way: 1.0,
        s0: 0.0,
        lim,
        lane: 0.0,
        foe: me,
        mid: me,
        out: me,
        has: false,
        done: 0,
    });
    let beat = f.rules.beat;
    f.ev("bf_low", k as i64, vec![fv(me[0]), fv(me[1]), fv(beat)]);
}

/// A point on the wall's axis at `s` along its way and `c` across it.
fn at(s: &Storm, along: f64, across: f64) -> V2 {
    let mut p = [0.0; 2];
    p[s.ax] = s.way * along;
    p[1 - s.ax] = across;
    p
}

/// The wall lands: along the axis and the way that give it the longest run at the enemy from the flute's side of it.
fn land(f: &Fight, k: usize, s: &mut Storm) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let mut best: Option<f64> = None;
    for ax in 0..2 {
        for way in [1.0, -1.0] {
            let (a, b) = (way * me[ax], way * foe[ax]);
            // in front of the flute, but never past the enemy or so far back that the flute has no room behind it
            let s0 = clamp(a + BEHIND, BEHIND - s.lim, (b - CLOTH - 0.1).max(BEHIND - s.lim));
            // a long run, and the flute near its place already
            let moves = (a - (s0 - BEHIND)).abs();
            let short = if b < s0 + CLOTH { 9.0 } else { 0.0 };
            let cost = moves + short - 0.4 * (s.lim - b);
            if best.is_none_or(|c| cost < c) {
                best = Some(cost);
                (s.ax, s.way, s.s0) = (ax, way, s0);
            }
        }
    }
    // its lane beside the enemy, on the side where it is, if there is room
    let (c, e) = (me[1 - s.ax], foe[1 - s.ax]);
    let side = if c >= e { 1.0 } else { -1.0 };
    let lane = e + side * LANE;
    s.lane = clamp(if lane.abs() <= s.lim { lane } else { e - side * LANE }, -s.lim, s.lim);
}

/// Where the flute stands while the wall closes round `mid`: the place at the ropes nearest to it that is well outside.
fn outside(me: V2, mid: V2, lim: f64) -> V2 {
    let mut best: Option<(f64, V2)> = None;
    for i in 0..8 {
        let d = super::way(std::f64::consts::FRAC_PI_4 * f64::from(i));
        let q = inside(geom::add(mid, geom::scale(d, 9.0)), lim - 0.05);
        let room = geom::norm(geom::sub(q, mid));
        let cost = geom::norm(geom::sub(q, me)) + 3.0 * (2.7 - room).max(0.0);
        if best.is_none_or(|(c, _)| cost < c) {
            best = Some((cost, q));
        }
    }
    best.map_or(me, |(_, q)| q)
}

/// The fight is over, or it is: everything is let go.
pub fn over(f: &mut Fight, k: usize) {
    if let Some(s) = f.brain.bflute[k].storm.take() {
        let o = 1 - k;
        let to = geom::sub(f.balls[o].p, f.balls[k].p);
        if s.has {
            release(f, o, to);
        }
        release(f, k, geom::scale(to, -1.0));
        f.ev("bf_low_end", k as i64, Vec::<Value>::new());
    }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    if f.winner.is_some() {
        over(f, k);
        return;
    }
    let Some(mut s) = f.brain.bflute[k].storm.take() else {
        return;
    };
    let beat = f.rules.beat;
    let into = (f.t - s.t0) / beat + 1e-6;
    // the ropes can come in (or go out again) while it runs: the wall lands between the ropes there are, and never goes
    // past the ones there are now
    let ropes = f.rules.a - radius(f, o);
    s.lim = if into < WALL { ropes } else { s.lim.min(ropes) };
    f.balls[k].held = true;
    f.balls[k].boost = 0.0;
    while s.done < MARKS.len() && into >= MARKS[s.done].0 {
        let (when, what) = MARKS[s.done];
        s.done += 1;
        mark(f, k, &mut s, when, what);
    }
    // everybody looks up at the drop, the enemy too
    if (LOOK..TAP).contains(&into) && free(f, o) {
        let b = &mut f.balls[o];
        b.boost = 0.0;
        b.stun = b.stun.max(DAZE);
    }
    // the wall takes the enemy along from where it meets it
    if (PUSH..ROPE2).contains(&into) {
        let w = line(into, s.s0, s.lim);
        let p = f.balls[o].p;
        let along = s.way * p[s.ax];
        let met = if into < ROPE1 {
            w + CLOTH > along
        } else {
            into >= OVER && w - CLOTH < along
        };
        if !s.has && met && free(f, o) {
            s.has = true;
        }
        if s.has {
            let to = if into < ROPE1 {
                along.max(w + CLOTH)
            } else if into < OVER {
                s.lim
            } else {
                along.min(w - CLOTH)
            };
            f.balls[o].p = inside(at(&s, to, p[1 - s.ax]), s.lim);
        }
    } else if (ROPE2..BLOOM).contains(&into) {
        // it closes: the enemy is brought to the middle
        if !s.has && free(f, o) && geom::norm(geom::sub(f.balls[o].p, s.mid)) < 2.4 {
            s.has = true;
            s.foe = f.balls[o].p;
        }
        if s.has {
            f.balls[o].p = mix(s.foe, s.mid, ease((into - ROPE2) / (SPOKES - ROPE2)));
        }
    }
    if s.has {
        if driven(f, o) {
            // a move of its own took it away
            f.balls[o].held = false;
            s.has = false;
        } else {
            let b = &mut f.balls[o];
            b.held = true;
            b.boost = 0.0;
            b.v = geom::scale(super::U, 1e-3);
            b.stun = b.stun.max(DAZE);
        }
    }
    // the flute: still, then behind its wall, then outside
    if into >= WALL {
        let w = line(into.min(ROPE2), s.s0, s.lim);
        let behind = if into < ROPE1 {
            w - BEHIND
        } else {
            (w + BEHIND).min(s.lim)
        };
        let mut p = at(&s, behind, s.lane);
        if into < PUSH {
            p = mix(s.me, p, ease((into - WALL) / (PUSH - WALL)));
        } else if (ROPE1..OVER).contains(&into) {
            let end = line(ROPE1 - 1e-9, s.s0, s.lim) - BEHIND;
            p = mix(
                at(&s, end, s.lane),
                at(&s, s.lim, s.lane),
                ease((into - ROPE1) / (OVER - ROPE1)),
            );
        } else if into >= ROPE2 {
            p = mix(p, s.out, ease((into - ROPE2) / (SPOKES - ROPE2)));
        }
        f.balls[k].p = inside(p, s.lim);
    }
    if into >= END - EARLY {
        release(f, k, geom::sub(f.balls[o].p, f.balls[k].p));
        return;
    }
    f.brain.bflute[k].storm = Some(s);
}

/// One of its marks is reached.
fn mark(f: &mut Fight, k: usize, s: &mut Storm, when: f64, what: &str) {
    let o = 1 - k;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let data = match what {
        "bf_plip" | "bf_tap" => vec![fv(me[0]), fv(me[1])],
        "bf_wall" => {
            land(f, k, s);
            vec![
                iv(s.ax as i64),
                fv(s.way),
                fv(s.s0),
                fv(s.lim),
                fv(s.lane),
                fv(foe[0]),
                fv(foe[1]),
            ]
        }
        "bf_slam" => {
            let second = when > ROPE1;
            let along = if second { -s.lim } else { s.lim };
            let p = if s.has {
                inside(at(s, along, foe[1 - s.ax]), s.lim)
            } else {
                foe
            };
            if s.has {
                f.balls[o].p = p;
            }
            vec![iv(i64::from(second)), fv(p[0]), fv(p[1]), iv(i64::from(s.has))]
        }
        "bf_curl" => {
            s.foe = foe;
            s.mid = inside(foe, MIDDLE);
            s.out = outside(me, s.mid, s.lim);
            vec![fv(s.mid[0]), fv(s.mid[1]), fv(s.out[0]), fv(s.out[1])]
        }
        "bf_spokes" => vec![fv(s.mid[0]), fv(s.mid[1])],
        "bf_down" => vec![fv(foe[0]), fv(foe[1])],
        "bf_bloom" => {
            let near = s.has || (geom::norm(geom::sub(foe, s.mid)) < NEAR && free(f, o));
            vec![fv(s.mid[0]), fv(s.mid[1]), iv(i64::from(near))]
        }
        _ => Vec::<Value>::new(),
    };
    f.ev(what, k as i64, data);
    match what {
        "bf_slam" if s.has && leaves_standing(f, k, DMG_SLAM) => {
            let p = f.balls[o].p;
            f.damage(k, o, DMG_SLAM, "wall", p, 0);
        }
        "bf_bloom" => {
            let near = s.has || (geom::norm(geom::sub(foe, s.mid)) < NEAR && free(f, o));
            if near {
                // (it goes straight up: the throw comes when it is down again)
                let flown = f.brain.pacing.t_flown[o];
                f.damage(k, o, DMG_BLOOM, "bloom", foe, 0);
                f.brain.pacing.t_flown[o] = flown;
                f.balls[o].boost = 0.0;
                s.has = true;
            }
        }
        "bf_down" if s.has => {
            s.has = false;
            let to = geom::sub(foe, me);
            release(f, o, to);
            throw(f, o, to, 1.0, 1.2);
        }
        "bf_low_end" => {
            let b = &mut f.brain.bflute[k];
            b.loaded = PANELS;
            b.wet = false;
        }
        _ => {}
    }
}
