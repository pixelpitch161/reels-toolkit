//! LOST PICK, the ACOUSTIC's low special from its second form on (form 1's BIG STRUM): the pick must be in his biggest guitar. So he
//! shakes it out, with the enemy in it. Everything comes out, hundreds of picks, but not the red one. Then it slides off his
//! own head.
//!
//! Beats: 0 the giant guitar slides in on its back, 1 it tips and the enemy slides towards its hole, 2 PLOP; he picks it up by
//! the neck; 3 a coin, 4 the other sock, 5 a blue pick, he shakes his head; 6 the neck goes down, 6.5 up with a slap, 7 the enemy lies in a
//! heap of picks; 8.5 he sags, 9 the red one slides down his face, 9.5 it stands in the heap: nothing moves; 10.5
//! he sees it; 12 one real strum: the picks rise and hang still, all points at the enemy; 14 they go in, string by string; 15 it is over,
//! and he has his pick.
//!
//! On the picture the guitar stands upright, so everybody is where the picture needs him on the floor: the hole at the ring's
//! middle, he on the neck near its back corner, the heap in front.
//!
//! Events: `agl_start` (the hole x, y, and when it slides in), `agl_wait` (nothing to be had yet: it all comes a beat later), `agl_go`
//! (the hole x, y, the middle x, y, the heap x, y, where he stands x, y, when it began, the enemy's x, y), `agl_shake` (0 a coin, 1 a sock, 2 a blue pick), `agl_slap`,
//! `agl_land`, `agl_red` (it slides), `agl_tock`, `agl_oh`, `agl_strum`, `agl_wave` (0 to 5, 1 if it hit), `agl_end` (1 if he has
//! it). Hits: `shake`, `heap`, `picks`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::super::Want;
use super::super::blocks::View;
use super::{
    D2, DMG_SLAM, GUARDED, TUNE, U2, bv, carry_me, foe_lost, free, fv, inside, iv, lerp, lim_of, over, release, seized,
    set_down, smooth, strike, sway, take,
};
use crate::fight::Fight;
use crate::geom::{self, V2};

pub const TIP: f64 = 1.0;
pub const PLOP: f64 = 2.0;
pub const SHAKES: [f64; 3] = [3.0, 4.0, 5.0];
pub const DOWN: f64 = 6.0;
pub const SLAP: f64 = 6.5;
pub const LAND: f64 = 7.0;
pub const SAG: f64 = 8.5;
pub const SLIDE: f64 = 9.0;
pub const TOCK: f64 = 9.5;
pub const OH: f64 = 10.5;
pub const STRUM: f64 = 12.0;
pub const WAVES: f64 = 14.0;
/// Beats between two strings' picks.
pub const NEXT: f64 = 0.125;
pub const END: f64 = 15.0;

/// How far from the ring's middle the hole may lie when it slides in.
const HOLE: f64 = 1.4;
/// Where he hangs on the neck, and where he stands afterwards: from the ring's middle.
const NECK: f64 = 2.9;
/// Longer than this the guitar does not wait for an enemy that something else has hold of.
const PATIENCE: f64 = 16.0;

const DMG_SHAKE: f64 = 1.5;
const DMG_HEAP: f64 = 4.0;
const DMG_WAVE: f64 = 2.3;

/// The one of a fight.
#[derive(Clone, Copy, Debug)]
pub struct Lost {
    t0: f64,
    hole: V2,
    /// The enemy slides in, from there.
    go: Option<V2>,
    me: V2,
    /// The heap, and where he stands by it.
    heap: V2,
    post: V2,
    waited: f64,
    done: usize,
    waves: usize,
    guarded: bool,
}

impl Lost {
    /// Whether hardly anything can touch him now.
    pub(super) fn guarded(&self) -> bool {
        self.guarded
    }
}

/// On which beats it may start: the strum is on the bar's first or third.
pub(super) fn starts(kb: i64) -> bool {
    kb.rem_euclid(2) == 0
}

pub(super) fn fits(f: &Fight, k: usize) -> bool {
    free(f, 1 - k)
}

pub(super) fn start(f: &mut Fight, k: usize) {
    let hole = inside(f.balls[1 - k].p, HOLE);
    let t0 = f.t;
    f.ev("agl_start", k as i64, vec![fv(hole[0]), fv(hole[1]), fv(t0)]);
    let me = f.balls[k].p;
    // he ends up on the side of the heap he comes from
    let side = if geom::dot(me, U2) > geom::dot(hole, U2) {
        1.0
    } else {
        -1.0
    };
    let heap = geom::scale(D2, 1.05);
    let post = geom::add(geom::scale(D2, 1.0), geom::scale(U2, 2.0 * side));
    f.brain.acoustic[k].lost = Some(Lost {
        t0,
        hole,
        go: None,
        me,
        heap,
        post,
        waited: 0.0,
        done: 0,
        waves: 0,
        guarded: false,
    });
}

fn off(f: &mut Fight, k: usize, found: bool) {
    let p = f.balls[1 - k].p;
    let way = geom::sub(p, f.balls[k].p);
    // (no ropes at the end of this one)
    f.brain.pacing.slam_armed[1 - k] = false;
    release(f, k, way, if found { 0.5 } else { 0.0 });
    set_down(f, k);
    let s = &mut f.brain.acoustic[k];
    s.lost = None;
    s.found |= found;
    f.ev("agl_end", k as i64, vec![bv(found)]);
    if !found {
        // broken off before the point: it is still owed
        f.balls[k].low_done = false;
    }
    over(f, k);
}

/// A blow that cannot knock out: only the picks may finish the fight.
fn soft(f: &mut Fight, k: usize, dmg: f64, kind: &str, at: V2) {
    let o = 1 - k;
    let mut scale = f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |s| s[k]) * TUNE;
    if f.balls[o].resting {
        scale *= f.balls[o].guard;
    }
    let most = (f.balls[o].hp - 0.1) / scale.max(1e-9);
    if most > 0.0 {
        strike(f, k, dmg.min(most), kind, at, 0);
    }
}

#[allow(clippy::too_many_lines)] // one scene, beat by beat
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut s) = f.brain.acoustic[k].lost else { return };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - s.t0) / beat;
    let lim = lim_of(f, o);
    if s.go.is_none() {
        // on its back on the floor, waiting for somebody to fall in
        if seized(f, k) {
            off(f, k, false);
            return;
        }
        let gap = geom::sub(f.balls[o].p, s.hole);
        let d = geom::norm(gap);
        if b < TIP && d > 1e-6 {
            // it slides under the enemy
            let most = 3.5 * f.rules.dt;
            s.hole = inside(geom::add(s.hole, geom::scale(gap, most.min(d) / d)), HOLE);
        }
        if b + 1e-9 >= TIP {
            if !free(f, o) {
                s.waited += 1.0;
                s.t0 += beat;
                if s.waited > PATIENCE {
                    off(f, k, false);
                    return;
                }
                f.ev("agl_wait", k as i64, Vec::<Value>::new());
                f.brain.acoustic[k].lost = Some(s);
                return;
            }
            let from = f.balls[o].p;
            s.go = Some(from);
            s.me = f.balls[k].p;
            s.guarded = true;
            f.ev(
                "agl_go",
                k as i64,
                vec![
                    fv(s.hole[0]),
                    fv(s.hole[1]),
                    fv(0.0),
                    fv(0.0),
                    fv(s.heap[0]),
                    fv(s.heap[1]),
                    fv(s.post[0]),
                    fv(s.post[1]),
                    fv(s.t0),
                    fv(from[0]),
                    fv(from[1]),
                ],
            );
        }
        f.brain.acoustic[k].lost = Some(s);
        if s.go.is_none() {
            return;
        }
    }
    if seized(f, k) || foe_lost(f, k) {
        off(f, k, b >= TOCK);
        return;
    }
    let from = s.go.unwrap_or(s.hole);
    // the enemy: slides in, goes up with the guitar, falls out of it
    let (p, z) = if b < PLOP {
        let u = b - TIP;
        (lerp(from, s.hole, u * u), 0.0)
    } else if b < SLAP {
        (lerp(s.hole, [0.0, 0.0], smooth((b - PLOP) / 0.75)), 0.0)
    } else if b < LAND {
        let u = (b - SLAP) / (LAND - SLAP);
        (lerp([0.0, 0.0], s.heap, u), 1.2 * dmath::sin(PI * u))
    } else {
        (s.heap, 0.0)
    };
    take(f, k, inside(p, lim), z);
    // himself: to the neck, up with it, down to the heap
    let up = geom::scale(D2, -NECK);
    let (q, h) = if b < PLOP {
        let to = inside(geom::add(s.hole, geom::scale(D2, -2.0)), lim_of(f, k));
        let u = b - TIP;
        (lerp(s.me, to, smooth(u)), 0.5 * dmath::sin(PI * u))
    } else if b < SLAP + 0.25 {
        let was = inside(geom::add(s.hole, geom::scale(D2, -2.0)), lim_of(f, k));
        (
            lerp(was, up, smooth((b - PLOP) / 0.75)),
            0.3 * smooth((b - PLOP) / 0.75),
        )
    } else {
        let u = ((b - SLAP - 0.25) / 0.75).clamp(0.0, 1.0);
        (lerp(up, s.post, smooth(u)), 0.3 * (1.0 - u) + 1.4 * dmath::sin(PI * u))
    };
    carry_me(f, k, inside(q, lim_of(f, k)), h);
    // what happens when
    const MARKS: [(f64, &str); 11] = [
        (PLOP, "agl_in"),
        (SHAKES[0], "agl_shake"),
        (SHAKES[1], "agl_shake"),
        (SHAKES[2], "agl_shake"),
        (SLAP, "agl_slap"),
        (LAND, "agl_land"),
        (SLIDE, "agl_red"),
        (TOCK, "agl_tock"),
        (OH, "agl_oh"),
        (STRUM, "agl_strum"),
        (f64::INFINITY, ""),
    ];
    while b + 1e-9 >= MARKS[s.done].0 {
        let i = s.done;
        s.done += 1;
        let at = f.balls[o].p;
        let data = if (1..=3).contains(&i) {
            vec![iv(i as i64 - 1)]
        } else {
            Vec::new()
        };
        f.ev(MARKS[i].1, k as i64, data);
        match i {
            1..=3 => {
                let much = sway(f);
                soft(f, k, DMG_SHAKE * much, "shake", at);
            }
            5 => {
                let much = sway(f);
                soft(f, k, DMG_HEAP * much, "heap", at);
            }
            _ => {}
        }
    }
    while s.waves < 6 && b + 1e-9 >= WAVES + NEXT * s.waves as f64 {
        let at = f.balls[o].p;
        let last = s.waves == 5;
        // (the blow is in the last one, the low string's)
        let dmg = if last { DMG_WAVE + DMG_SLAM } else { DMG_WAVE } * sway(f);
        let hit = strike(f, k, dmg, "picks", at, s.waves as i64);
        f.ev("agl_wave", k as i64, vec![iv(s.waves as i64), bv(hit)]);
        s.waves += 1;
        if last {
            s.guarded = false;
        }
    }
    f.brain.acoustic[k].lost = Some(s);
    if b + 1e-9 >= END {
        off(f, k, true);
    }
}

/// While the giant guitar lies there he goes to its neck.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let s = f.brain.acoustic[k].lost?;
    let to = geom::add(s.hole, geom::scale(D2, -2.0));
    Some(super::go(v, to, 1.6))
}

/// What is left of a hit on him then (for the tests).
#[allow(dead_code)]
pub(super) const LEFT: f64 = GUARDED;
