//! LAST TRY, HONEST, the Cello's low special. The smallest apple of the fight drops on the enemy's head, and swells, and
//! swells, until nobody could miss it and the enemy is flat under it. The Cello leans out over the ropes behind the
//! biggest bow it has. Nothing makes a sound. And this time it hits the apple. BULLSEYE! The galop at last, the crowd is up, the
//! enemy hops about, unhurt. The music stops. There is a second arrow: the one it has worn in its hat since the first
//! picture. Three notes are owed: one for the arrow, one for the far corner, one for the apple's two halves.
//!
//! None of the blows before the last can take the last of the enemy's health.
//!
//! Events: `cec_start` (when, the Cello's corner x, y, the enemy's place x, y); `cec_press` (which: 0, 1, 2, x, y: the
//! apple swells); `cec_bull` (x, y); `cec_cut` (the music stops); `cec_dum` (which: 0 the arrow, 1 the corner, 2 the
//! halves, x, y); `cec_end`. Hits: `press`, `second_arrow`, `far_post`, `halves`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{Foe, U2, carry_me, clamp, fv, iv, lerp, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beat of the bar it starts on: the third, so that BULLSEYE and the first of the three notes come on a bar's first.
pub const STARTS: [i64; 1] = [2];
/// Beats from the start: the apple is at its full size, the note stops, the arrow is through, the music stops, the three
/// notes, it is over.
pub const PRESSED: [f64; 3] = [1.0, 2.0, 3.0];
pub const HUSH: f64 = 4.75;
pub const BULL: f64 = 6.0;
pub const CUT: f64 = 11.9;
pub const DUM: [f64; 3] = [16.0, 17.0, 18.0];
pub const END: f64 = 19.0;

const DMG_PRESS: f64 = 0.5;
const DMG_SECOND: f64 = 6.0;
const DMG_POST: f64 = 6.0;
const DMG_HALVES: f64 = 14.0;

/// One under way.
#[derive(Clone, Debug)]
pub struct Last {
    t0: f64,
    /// Which side of the picture the Cello shoots from: -1 the left.
    side: f64,
    foe: V2,
    me: V2,
    done: usize,
}

/// Starts it: from the side corner further from the enemy.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let o = 1 - k;
    let foe = f.balls[o].p;
    let me = f.balls[k].p;
    let across = geom::dot(geom::sub(me, foe), U2);
    let side = if across < 0.0 { -1.0 } else { 1.0 };
    super::hands_off(f, o);
    f.balls[o].boost = 0.0;
    f.balls[o].slow = 0.0;
    f.brain.cello[k].last = Some(Last {
        t0,
        side,
        foe,
        me,
        done: 0,
    });
    take_whole(f, k, foe);
    let (q, e) = (stand(f, k, side), under(side));
    f.ev(
        "cec_start",
        k as i64,
        vec![fv(t0), fv(q[0]), fv(q[1]), fv(e[0]), fv(e[1])],
    );
}

/// The Cello's corner.
fn stand(f: &Fight, k: usize, side: f64) -> V2 {
    let lim = f.rules.a - radius(f, k);
    geom::scale(U2, side * 0.97 * lim * std::f64::consts::SQRT_2)
}

/// Where the enemy lies under the apple.
fn under(side: f64) -> V2 {
    geom::scale(U2, -side * 0.9)
}

fn end(f: &mut Fight, k: usize) {
    let way = geom::scale(f.balls[1 - k].p, -1.0);
    release(f, k, way, 0.5);
    set_down(f, k);
    let s = &mut f.brain.cello[k];
    s.last = None;
    s.cherry = true;
    over(f, k, 1.5);
    f.ev("cec_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut l) = f.brain.cello[k].last.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = (t - l.t0) / beat;
    if super::lost(f, k) || super::gripped(f, o) {
        end(f, k);
        return;
    }
    // nobody charges because nothing has hit for a while
    f.brain.pacing.t_last_hit = Some(t);
    let q = stand(f, k, l.side);
    let e = under(l.side);
    let lim = f.rules.a - radius(f, o);
    let post = geom::scale(U2, -l.side * 0.98 * lim * std::f64::consts::SQRT_2);
    carry_me(f, k, lerp(l.me, q, smooth(s / 3.0)));
    f.brain.cello[k].me_z = if s < 3.0 {
        0.12 * dmath::sin(PI * 2.0 * s).abs()
    } else {
        0.0
    };
    // the enemy: rolled to its place, flat, unhurt, struck, at the post
    let (p, z, does) = if s < BULL {
        let does = if s < 1.0 { Foe::Own } else { Foe::Flat };
        (lerp(l.foe, e, smooth(s / 2.5)), 0.0, does)
    } else if s < CUT {
        // two hops a beat, round its place
        let a = 2.0 * PI * (s - BULL) / 4.0;
        let r = 0.5 * clamp((s - BULL) / 0.7, 0.0, 1.0);
        let c = geom::add(e, [r * dmath::cos(a), r * dmath::sin(a)]);
        (c, 0.45 * dmath::sin(PI * 2.0 * s).abs(), Foe::Relieved)
    } else if s < DUM[0] {
        let a = 2.0 * PI * (CUT - BULL) / 4.0;
        let c = geom::add(e, [0.5 * dmath::cos(a), 0.5 * dmath::sin(a)]);
        (lerp(c, e, smooth((s - CUT) / 1.0)), 0.0, Foe::Own)
    } else if s < DUM[1] {
        let u = clamp((s - DUM[0]) / 0.92, 0.0, 1.0);
        (
            lerp(e, post, u * (1.3 - 0.3 * u)),
            0.25 * dmath::sin(PI * u),
            Foe::Carried,
        )
    } else {
        (post, 0.0, Foe::Nailed)
    };
    f.brain.cello[k].foe_z = z;
    f.brain.cello[k].foe_does = does;
    take_whole(f, k, p);
    let marks = [PRESSED[0], PRESSED[1], PRESSED[2], BULL, CUT, DUM[0], DUM[1], DUM[2]];
    while l.done < marks.len() && s + 1e-9 >= marks[l.done] {
        let at = vec![fv(p[0]), fv(p[1])];
        match l.done {
            i @ 0..=2 => {
                f.ev("cec_press", k as i64, [vec![iv(i as i64)], at].concat());
                super::blow(f, k, DMG_PRESS, "press", p, true);
            }
            3 => {
                f.brain.cello[k].tries += 1;
                f.brain.cello[k].hits += 1;
                f.ev("cec_bull", k as i64, at);
            }
            4 => f.ev("cec_cut", k as i64, Vec::<Value>::new()),
            i => {
                f.ev("cec_dum", k as i64, [vec![iv(i as i64 - 5)], at].concat());
                match i {
                    5 => super::blow(f, k, DMG_SECOND, "second_arrow", p, true),
                    6 => super::blow(f, k, DMG_POST, "far_post", p, true),
                    _ => {
                        let dmg = DMG_HALVES * super::sway(f, 0.25);
                        super::blow(f, k, dmg, "halves", p, false)
                    }
                };
            }
        }
        l.done += 1;
    }
    // the bow, for the picture: drawn from beat 3, let go on 6, and again on 16 with the arrow from its hat
    let c = &mut f.brain.cello[k];
    c.open = if s < 2.5 {
        0.35 * smooth((s - 2.0) / 0.5)
    } else if s < BULL - 0.1 {
        0.35 + 0.65 * smooth((s - 2.5) / 2.2)
    } else if s < 14.9 {
        0.35
    } else if s < DUM[0] - 0.1 {
        0.35 + 0.65 * smooth((s - 14.9) / 0.65)
    } else {
        0.35
    };
    f.brain.cello[k].last = Some(l);
    if s + 1e-9 >= END {
        end(f, k);
    }
}
