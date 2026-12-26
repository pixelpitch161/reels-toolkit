//! Its level 3 special, GUARD OF HONOR, up and down the picture. The herald takes its place at the ring's far corner ([`KICK`]) and
//! kicks a carpet down the whole length of the ring; the roll bowls the enemy to the near end ([`BOWLED`]). Six guards stamp
//! in, three on either side ([`PAIRS`]), and raise their trumpets to an arch. A beat of nothing. Then the herald pulls the carpet in
//! with the enemy on it ([`HAUL`]): the first pair bats it on, the second pair bats it on, the third stands to attention and lets it
//! by. At the top ([`TOP`]) waits the big glove, for a whole beat. TAAA ([`TAAA`]): back down the avenue, into the ropes. The last
//! guard strikes a beat late, at nothing ([`LATE`]).
//!
//! Events: `tpb_start` (when, where across the ring the avenue is, how far up it begins, how far down it ends, from where the
//! herald comes x, y); `tpb_kick` (when, when the roll is at the near end, where across); `tpb_bowl` (x, y); `tpb_down` (x, y:
//! the enemy is at the near end); `tpb_pair` (which, 1 if they bat; x, y); `tpb_taaa` (x, y, 1 if it landed); `tpb_slam` (x,
//! y); `tpb_late`; `tpb_end`. Hits: `roll`, `guard`, `taaa`, `rope_slam`.

use super::{
    D2, FIST, Honour, Mode, U2, V2, bv, carry_me, clamp, free, fv, gripped, honour, iv, lerp, on_beat, release,
    seen_at, set_down, slow, smooth, soft_blow, sway, take, whereabouts,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats: the kick, when the enemy is at the near end, when each pair of guards has stamped in, when the carpet is pulled in, when the
/// enemy passes each pair, when it is at the top, the TAAA, when it meets the ropes, the last guard, the end.
pub const KICK: f64 = 1.0;
pub const BOWLED: f64 = 2.0;
pub const PAIRS: [f64; 3] = [2.0, 2.5, 3.0];
pub const HAUL: f64 = 4.0;
pub const PASS: [f64; 3] = [4.5, 5.0, 5.5];
pub const TOP: f64 = 6.0;
pub const TAAA: f64 = 7.0;
pub const ROPES: f64 = 7.75;
pub const LATE: f64 = 8.5;
const END: f64 = 9.0;
/// How far across the ring the avenue can be.
const ACROSS: f64 = 1.05;
/// How far in front of the herald the enemy comes to rest at the top.
pub const FRONT: f64 = 1.5;
/// How far beside the roll's middle it still finds the enemy: it is a wide one, and the guards see to the rest.
const WIDE: f64 = 1.75;

const DMG_ROLL: f64 = 2.0;
const DMG_GUARD: f64 = 2.2;
const DMG_TAAA: f64 = 7.0;
const DMG_SLAM: f64 = 2.4;

/// A GUARD OF HONOR under way.
#[derive(Clone, Copy, Debug)]
pub struct Guard {
    pub(super) t0: f64,
    /// Where the avenue is across the ring, where its two ends are up and down the picture, where the herald came from.
    x: f64,
    top: f64,
    low: f64,
    from: V2,
    kicked: bool,
    /// Where the enemy was when the roll found it, and when.
    bowled: Option<(V2, f64)>,
    down: bool,
    pairs: usize,
    passed: usize,
    fist: bool,
    struck: bool,
    slammed: bool,
    late: bool,
    force: f64,
}

/// The avenue at `x` across the ring: its two ends, up and down the picture, for a ball of radius `r`.
fn ends(f: &Fight, x: f64, r: f64) -> (f64, f64) {
    let far = (f.rules.a - r) * std::f64::consts::SQRT_2 - x.abs();
    (-far, far)
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t = on_beat(f, k);
    let force = sway(f, k);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let x = clamp(geom::dot(foe, U2), -ACROSS, ACROSS);
    let r = radius(f, k).max(radius(f, 1 - k));
    let (top, low) = ends(f, x, r);
    let s = &mut f.brain.trumpet[k];
    s.guards += 1;
    s.guard = Some(Guard {
        t0: t,
        x,
        top,
        low,
        from: me,
        kicked: false,
        bowled: None,
        down: false,
        pairs: 0,
        passed: 0,
        fist: false,
        struck: false,
        slammed: false,
        late: false,
        force,
    });
    f.ev(
        "tpb_start",
        k as i64,
        vec![fv(t), fv(x), fv(top), fv(low), fv(me[0]), fv(me[1])],
    );
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.balls[1 - k].p;
    release(f, k, geom::scale(p, -1.0), 0.0);
    set_down(f, k);
    let s = &mut f.brain.trumpet[k];
    s.guard = None;
    s.does = 0;
    s.mode = Mode::Bow { t1: t + beat };
    s.t_free = t + 1.0 * beat;
    f.ev("tpb_end", k as i64, vec![]);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut h) = f.brain.trumpet[k].guard else {
        return;
    };
    let b = (t - h.t0) / beat;
    let held = f.brain.trumpet[k].foe.is_some();
    if held && gripped(f, o) || super::lost(f, k) && !super::hugged(f, k) {
        end(f, k);
        return;
    }
    // the ring can get smaller meanwhile
    let r = radius(f, k).max(radius(f, o));
    (h.top, h.low) = ends(f, h.x, r);
    let foe = whereabouts(f, k);
    if !h.kicked {
        // the avenue is laid where the enemy is, until the kick
        let want = clamp(geom::dot(foe, U2), -ACROSS, ACROSS);
        let most = 3.0 * f.rules.dt;
        h.x += clamp(want - h.x, -most, most);
    }
    let post = seen_at(h.x, h.top);
    let mut me = if b < KICK {
        let u = smooth(b / (0.85 * KICK));
        f.brain.trumpet[k].me_z = 0.9 * 4.0 * u * (1.0 - u);
        lerp(h.from, post, u)
    } else {
        f.brain.trumpet[k].me_z = 0.0;
        post
    };
    if b >= LATE {
        // down from its post again, a little
        me = lerp(post, seen_at(h.x, h.top + 0.5), smooth((b - LATE) / (END - LATE)));
    }
    carry_me(f, k, me);
    if b + 1e-9 >= KICK && !h.kicked {
        h.kicked = true;
        f.ev(
            "tpb_kick",
            k as i64,
            vec![fv(h.t0 + KICK * beat), fv(h.t0 + BOWLED * beat), fv(h.x)],
        );
    }
    // the roll: from the herald's feet to the near end
    let y = h.top + 0.9 + (h.low - h.top - 0.9 + 0.5) * clamp((b - KICK) / (BOWLED - KICK), 0.0, 1.0);
    let at = geom::dot(foe, D2);
    let near = seen_at(h.x, h.low);
    match h.bowled {
        None if b >= KICK && !held => {
            let side = (geom::dot(foe, U2) - h.x).abs();
            let comes = b < BOWLED && at < y + r + 0.4 && at > y - 0.7 && side < WIDE;
            // (whoever it has not found by then a guard shows to its place)
            let shown = (BOWLED..HAUL - 0.6).contains(&b);
            if (comes || shown) && free(f, o) {
                if comes {
                    let dmg = DMG_ROLL * h.force;
                    soft_blow(f, k, foe, dmg, "roll");
                }
                h.bowled = Some((foe, b));
                take(f, k, foe);
                f.ev("tpb_bowl", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            } else if b >= HAUL - 0.6 {
                // nobody to be had
                end(f, k);
                return;
            }
        }
        Some((from, b0)) if b < HAUL => {
            // onto the carpet, and in front of the roll to the near end
            let t1 = BOWLED.max(b0 + 0.6);
            let u = clamp((b - b0) / (t1 - b0).max(0.1), 0.0, 1.0);
            let y0 = geom::dot(from, D2);
            let x = geom::dot(from, U2) + (h.x - geom::dot(from, U2)) * smooth(u * 1.6);
            let q = seen_at(x, y0 + (h.low - y0) * u);
            take(f, k, q);
            f.brain.trumpet[k].does = 6;
            if u >= 1.0 && !h.down {
                h.down = true;
                f.ev("tpb_down", k as i64, vec![fv(q[0]), fv(q[1])]);
            }
        }
        Some(_) if b < TAAA => {
            // hauled up the avenue, and it stops in front of the big glove
            let u = clamp((b - HAUL) / (TOP - HAUL), 0.0, 1.0);
            let up = h.top + FRONT;
            take(f, k, seen_at(h.x, h.low + (up - h.low) * u));
            f.brain.trumpet[k].does = 7;
        }
        Some(_) if !h.struck => {
            h.struck = true;
            let q = whereabouts(f, k);
            let hit = f.damage(k, o, DMG_TAAA * h.force * super::TUNE, "taaa", q, 0);
            f.ev("tpb_taaa", k as i64, vec![fv(q[0]), fv(q[1]), bv(hit)]);
            f.brain.trumpet[k].taaas += 1;
            honour(f, k, Honour::Sash);
        }
        Some(_) if f.brain.trumpet[k].foe.is_some() => {
            let u = clamp((b - TAAA) / (ROPES - TAAA), 0.0, 1.0);
            let up = h.top + FRONT;
            let q = seen_at(h.x, up + (h.low - up) * u);
            take(f, k, q);
            let s = &mut f.brain.trumpet[k];
            s.does = 2;
            s.foe_z = 0.5 * 4.0 * u * (1.0 - u);
            if u >= 1.0 {
                h.slammed = true;
                super::slam(f, k, near, DMG_SLAM * h.force);
                f.ev("tpb_slam", k as i64, vec![fv(near[0]), fv(near[1])]);
                release(f, k, geom::scale(D2, -1.0), 0.3);
                slow(f, k, 1.5 * beat, 0.5);
            }
        }
        _ => {}
    }
    if h.pairs < 3 && b + 1e-9 >= PAIRS[h.pairs] {
        h.pairs += 1;
    }
    if h.passed < 3 && b + 1e-9 >= PASS[h.passed] && h.bowled.is_some() {
        let i = h.passed;
        h.passed += 1;
        let q = whereabouts(f, k);
        if i < 2 {
            let dmg = DMG_GUARD * h.force;
            soft_blow(f, k, q, dmg, "guard");
        }
        f.ev("tpb_pair", k as i64, vec![iv(i as i64), bv(i < 2), fv(q[0]), fv(q[1])]);
    }
    if !h.fist && t + FIST >= h.t0 + TAAA * beat {
        h.fist = true;
        f.ev("tp_fist", k as i64, vec![iv(2), fv(h.t0 + TAAA * beat), iv(0)]);
    }
    if !h.late && b + 1e-9 >= LATE {
        h.late = true;
        f.ev("tpb_late", k as i64, vec![]);
    }
    if b >= END {
        end(f, k);
        return;
    }
    f.brain.trumpet[k].guard = Some(h);
}
