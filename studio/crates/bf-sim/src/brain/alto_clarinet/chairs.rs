//! ALTO CLARINET's level 2 special, MUSICAL CHAIRS: the ring's floor turns into a school gym's, with a taped circle and
//! two chairs back to back in the middle, and both fighters run round them, faster and faster, still fighting. One of
//! the chairs folds up and goes. ALTO!: the music stops, and there is one chair for two. Whoever is nearer to it gets
//! it:
//!
//! - **the enemy** dives for it, and as it sits down the clarinet whips the chair away: it hangs there for a beat over
//!   nothing, drops on the floor (WHUMP), and gets that very chair in the face (CLANG);
//! - **the clarinet** sits down first. The enemy stops in front of it and is booted off, and then gets the chair in
//!   the face as well (CLANG, thrown).
//!
//! The run is a current, not a hold: each step both balls are turned along the circle ([`LAP_R`]) and given its speed,
//! so everything they were doing goes on, and a knock or a move of their own still takes them. Who is nearer when the
//! music stops comes out of where they were and how fast each of them runs. An enemy that nothing can sit down then
//! (off on a move of its own) only gets the CLANG.
//!
//! Events: `ac_music` (when, the beat, the middle x, y, the way from the middle to the chair that stays x, y, which way
//! round 1 or -1); `ac_alto` (0 the enemy gets there first, 1 the clarinet does, 2 the enemy is out of it; the chair x,
//! y; the enemy x, y; the clarinet x, y); `ac_whip` (x, y); `ac_whump` (x, y, 1 if it hurt); `ac_boot` (x, y, way x, y,
//! 1 if it hurt); `ac_clang` (x, y, way x, y, 1 if it hurt, 1 if thrown); `ac_mend` (the floor is the ring's again; 1
//! if it was broken off). Hits: `whump`, `boot`, `clang`.

use super::{D, State, U, carry, driven, free, fv, grab, iv, let_go, lim_of, lost, room, send};
use crate::brain::{clamp, perp, unit};
use crate::fight::Fight;
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "MUSICAL CHAIRS";
/// Beats from the start: one chair goes, the music stops, whoever was nearer is at the chair, the boot or the drop on
/// the floor, the chair in the face, the end.
pub const GONE: f64 = 2.5;
pub const STOP: f64 = 3.5;
pub const GRAB: f64 = 4.0;
pub const LAND: f64 = 5.0;
pub const CLANG: f64 = 6.0;
pub const END: f64 = 7.0;
/// How far from the middle they run, and how far the chairs stand from it.
pub const LAP_R: f64 = 1.9;
pub const CHAIR_R: f64 = 0.45;
/// Units a second they run: at the start, when the music stops.
const RUN: [f64; 2] = [4.0, 9.0];
/// How near one may come behind the other, round the circle (radians), before it slows down.
const BEHIND: f64 = 1.7;
/// How far in front of the seated clarinet the enemy stops.
const FRONT: f64 = 1.25;
/// Damage: the drop on the floor, the boot, the chair in the face; and the speed boosts.
const DMG_WHUMP: f64 = 8.2;
const DMG_BOOT: f64 = 8.2;
const DMG_CLANG: f64 = 11.4;
const KNOCK_BOOT: f64 = 1.6;
const KNOCK_CLANG: f64 = 1.7;

/// Who got to the chair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Won {
    /// The enemy (so the chair goes).
    Enemy,
    /// The clarinet.
    Me,
    /// Nobody: the enemy is off on a move of its own.
    Nobody,
}

/// A MUSICAL CHAIRS under way.
#[derive(Clone, Debug)]
pub struct Chairs {
    t0: f64,
    /// The way from the middle to the chair that stays, and which way round they run.
    axis: V2,
    dir: f64,
    won: Option<Won>,
    /// Where the enemy and the clarinet stood when the music stopped.
    from: [V2; 2],
    /// Whether the clarinet sits on the chair (held by this special), and whether it holds the enemy.
    pub(super) sits: bool,
    holds: bool,
    whipped: bool,
    landed: bool,
    clanged: bool,
}

impl Chairs {
    /// Where the chair that stays stands.
    fn chair(&self) -> V2 {
        geom::scale(self.axis, CHAIR_R)
    }

    /// Whether it holds the enemy.
    #[cfg(test)]
    pub(super) fn has(&self) -> bool {
        self.holds
    }
}

/// Starts it: the floor changes and the music goes round. They run the way the clarinet is already going round the
/// middle; the chair that stays is the one across the screen from the other.
pub fn start(f: &mut Fight, k: usize) {
    let (p, v) = (f.balls[k].p, f.balls[k].v);
    let dir = if p[0] * v[1] - p[1] * v[0] >= 0.0 { 1.0 } else { -1.0 };
    let axis = if f.rng.random() < 0.5 { U } else { geom::scale(U, -1.0) };
    f.brain.altcl[k].chairs = Some(Chairs {
        t0: f.t,
        axis,
        dir,
        won: None,
        from: [[0.0; 2]; 2],
        sits: false,
        holds: false,
        whipped: false,
        landed: false,
        clanged: false,
    });
    let beat = f.rules.beat;
    let data = vec![fv(f.t), fv(beat), fv(0.0), fv(0.0), fv(axis[0]), fv(axis[1]), fv(dir)];
    f.ev("ac_music", k as i64, data);
}

/// Lets go of whoever it holds and turns the floor back; `broken` when it was cut short.
fn end(f: &mut Fight, k: usize, c: &Chairs, broken: bool) {
    let o = 1 - k;
    if c.holds && f.balls[o].held {
        let p = f.balls[o].p;
        let_go(f, o, geom::sub(p, f.balls[k].p), 0.0);
    }
    if c.sits && f.balls[k].held {
        let_go(f, k, D, 0.0);
    }
    f.ev("ac_mend", k as i64, vec![iv(i64::from(broken))]);
}

/// The current: turns ball `j` along the circle and gives it the run's speed (unless something else drives it).
fn run(f: &mut Fight, c: &Chairs, j: usize, u: f64) {
    if f.balls[j].held || driven(f, j) {
        return;
    }
    let (p, q) = (f.balls[j].p, f.balls[1 - j].p);
    let r = geom::norm(p);
    let out = if r > 1e-6 { unit(p) } else { D };
    let on = geom::scale(perp(out), c.dir);
    // how far ahead the other one is, round the way they run
    let a = |p: V2| bf_core::dmath::atan2(p[1], p[0]);
    let ahead = ((a(q) - a(p)) * c.dir).rem_euclid(bf_core::dmath::TAU);
    let slow = clamp(ahead / BEHIND, 0.35, 1.0);
    let legs = clamp(f.brain.minds[j].row.body().speed, 0.85, 1.15);
    let s = (RUN[0] + (RUN[1] - RUN[0]) * u) * slow * legs;
    let way = unit(geom::add(on, geom::scale(out, clamp((LAP_R - r) * 1.6, -1.2, 1.2))));
    let v = f.rules.v;
    let b = &mut f.balls[j];
    b.v = geom::scale(way, v);
    // (a hopper and a planted walker only slide by their boost)
    b.boost = if b.hopper || b.walker {
        s / v
    } else {
        (s / v - 1.0).max(0.46)
    };
}

/// The music stops: who is nearer to the chair, and what they do about it.
fn stop(f: &mut Fight, k: usize, c: &mut Chairs) {
    let o = 1 - k;
    let chair = c.chair();
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    c.from = [foe, me];
    let d = |p: V2| geom::norm(geom::sub(p, chair));
    let won = if !free(f, o) {
        Won::Nobody
    } else if d(foe) <= d(me) {
        Won::Enemy
    } else {
        Won::Me
    };
    if won != Won::Nobody {
        grab(f, o);
        c.holds = true;
    }
    if won == Won::Me {
        grab(f, k);
        c.sits = true;
    }
    c.won = Some(won);
    let data = vec![
        iv(match won {
            Won::Enemy => 0,
            Won::Me => 1,
            Won::Nobody => 2,
        }),
        fv(chair[0]),
        fv(chair[1]),
        fv(foe[0]),
        fv(foe[1]),
        fv(me[0]),
        fv(me[1]),
    ];
    f.ev("ac_alto", k as i64, data);
}

/// The side of the clarinet's chair the enemy stops on.
fn front(c: &Chairs) -> V2 {
    let q = geom::sub(c.from[0], c.chair());
    if geom::norm(q) > 0.3 { unit(q) } else { D }
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let Some(mut c) = f.brain.altcl[k].chairs.take() else {
        return;
    };
    let o = 1 - k;
    let beat = f.rules.beat;
    let b = (f.t - c.t0) / beat + 1e-9;
    // the fight is over, or something has taken hold of the clarinet
    let mine_gone = if c.sits {
        driven(f, k) || !f.balls[k].held
    } else {
        f.balls[k].held || driven(f, k)
    };
    if f.winner.is_some() || mine_gone {
        end(f, k, &c, true);
        return;
    }
    if b < STOP {
        let u = clamp(b / STOP, 0.0, 1.0);
        run(f, &c, k, u);
        run(f, &c, o, u);
        f.brain.altcl[k].chairs = Some(c);
        return;
    }
    if c.won.is_none() {
        stop(f, k, &mut c);
        if c.won == Some(Won::Nobody) || !c.sits {
            // the clarinet pulls up: it lands on its feet
            f.balls[k].boost = 0.0;
        }
    }
    // the enemy was taken from it by a move of its own
    if c.holds && lost(f, k) {
        f.balls[o].held = false;
        c.holds = false;
    }
    let chair = c.chair();
    let ease = |u: f64| {
        let u = clamp(u, 0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let dash = ease((b - STOP) / (GRAB - STOP));
    let along = |a: V2, z: V2| geom::add(a, geom::scale(geom::sub(z, a), dash));
    if c.sits {
        let p = along(c.from[1], chair);
        f.balls[k].p = p;
    }
    if c.holds {
        let to = if c.won == Some(Won::Me) {
            geom::add(chair, geom::scale(front(&c), FRONT))
        } else {
            chair
        };
        carry(f, o, along(c.from[0], to));
    }
    if !c.whipped && b >= GRAB && c.won != Some(Won::Me) {
        c.whipped = true;
        f.ev("ac_whip", k as i64, vec![fv(chair[0]), fv(chair[1])]);
    }
    if !c.landed && b >= LAND {
        c.landed = true;
        if c.holds && c.won == Some(Won::Enemy) {
            let hurt = f.damage(k, o, DMG_WHUMP, "whump", chair, 0);
            f.ev(
                "ac_whump",
                k as i64,
                vec![fv(chair[0]), fv(chair[1]), iv(i64::from(hurt))],
            );
        } else if c.holds {
            let way = front(&c);
            let at = f.balls[o].p;
            c.holds = false;
            let_go(f, o, way, 0.0);
            let hurt = f.damage(k, o, DMG_BOOT, "boot", at, 0);
            send(f, o, way, KNOCK_BOOT);
            f.ev(
                "ac_boot",
                k as i64,
                vec![fv(at[0]), fv(at[1]), fv(way[0]), fv(way[1]), iv(i64::from(hurt))],
            );
        }
        if c.sits {
            // it gets up, with the chair
            c.sits = false;
            let_go(f, k, D, 0.0);
        }
        if f.winner.is_some() {
            end(f, k, &c, true);
            return;
        }
    }
    if !c.clanged && b >= CLANG {
        c.clanged = true;
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let gap = geom::sub(foe, me);
        let dist = geom::norm(gap);
        let to = if dist > 1e-6 { unit(gap) } else { D };
        let thrown = dist > super::SWING_R;
        if c.holds {
            c.holds = false;
            let_go(f, o, to, 0.0);
        }
        // away from the clarinet, to the side with more floor
        let lim = lim_of(f, o);
        let side = |s: f64| unit(geom::add(to, geom::scale(perp(to), s)));
        let way = [side(0.5), side(-0.5), to]
            .into_iter()
            .max_by(|a, b| {
                room(foe, *a, lim)
                    .partial_cmp(&room(foe, *b, lim))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(to);
        let hurt = !f.balls[o].held && f.damage(k, o, DMG_CLANG, "clang", foe, 0);
        if hurt {
            send(f, o, way, KNOCK_CLANG);
        }
        f.ev(
            "ac_clang",
            k as i64,
            vec![
                fv(foe[0]),
                fv(foe[1]),
                fv(way[0]),
                fv(way[1]),
                iv(i64::from(hurt)),
                iv(i64::from(thrown)),
            ],
        );
    }
    if b >= END || f.winner.is_some() {
        end(f, k, &c, false);
        return;
    }
    f.brain.altcl[k].chairs = Some(c);
}

/// Where the clarinet goes while it waits to swing the chair, and how fast (`None`: it goes its own way): beside the
/// enemy on the floor.
pub(super) fn spot(s: &State, t: f64, beat: f64) -> Option<(V2, f64)> {
    let c = s.chairs.as_ref()?;
    let b = (t - c.t0) / beat;
    if c.won != Some(Won::Enemy) || !(STOP..CLANG).contains(&b) {
        return None;
    }
    let chair = c.chair();
    let q = geom::sub(c.from[1], chair);
    let side = if geom::norm(q) > 0.3 {
        unit(q)
    } else {
        geom::scale(U, -1.0)
    };
    // it backs off a step while they hang there, and comes in for the swing
    let r = if b < LAND { 1.9 } else { 1.45 };
    Some((geom::add(chair, geom::scale(side, r)), 1.8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The beats come in order and the music is back before the chair hits.
    #[test]
    fn the_beats_are_in_order() {
        const { assert!(GONE < STOP && STOP < GRAB && GRAB < LAND && LAND < CLANG && CLANG < END) };
        const { assert!(LAP_R - CHAIR_R > 1.2) };
    }
}
