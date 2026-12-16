#![allow(clippy::too_many_lines)]
//! The PICCOLO's three specials in its second form (see [`super`]): the smallest, highest voice in the band, and
//! the note that breaks glass.
//!
//! - **TRILL, birdsong**: it lets loose a flock of six birds of light for six beats; they circle the enemy, and
//!   every half beat one folds its wings and dives at where the enemy will be, a peck of 10.
//! - **OVER THE BAND, the echo canon**: it stands and sings four notes a beat apart; each is a ring of sound, and
//!   every rope sings each one back (a ring round the note's mirror image in each rope): 3.5 a ring.
//! - **GLASS SHATTER, the shattered floor** (the low-HP move; the owner's own idea): the whole floor turns to glass
//!   and three blows crack it like real glass (spokes, rings, cracks that stop at cracks, until no open spot is
//!   left) over a beat and a half; the light then runs through the cracks from the corner nearest it to the far one
//!   over a beat, and a crack burns whoever stands on it while it is lit (8, once every 0.12 s); half a beat later
//!   the whole floor breaks and its shards pop up: 50 and a stun of a beat and a quarter.
//!
//! Events: `pb_flock` (seconds, birds, x, z), `pb_dive` (bird, from, to, seconds), `pb_peck` (bird, x, z, hit),
//! `pb_gone`; `pec_canon` (beat, notes), `pec_note` (n, x, z, speed), `pec_hit` (ring 0 or echo 1 to 4, x, z);
//! `pgf_glass` (beat, corner, paths, crack speed, 3, the three blows), `pgf_path` (i, when, points, the points),
//! `pgf_blow` (i, x, z), `pgf_rumble` (how far into the hold), `pgf_zap` (x, z, crack x, z), `pgf_break` (x, z,
//! hit). Hits: `peck`, `echo`, `crack`, `shatter_floor`. The numbers above are before the re-balance
//! ([`super::TUNE`]).

use bf_core::dmath;

use super::super::{clamp, unit};
use super::{State as Lab, TUNE, ang, dirv, fv, iv, seg_dist, turn_to};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::AbilityKind;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_PECK: f64 = 1.0 * TUNE;
const DMG_ECHO: f64 = 0.35 * TUNE;
const DMG_CRACK: f64 = 0.8 * TUNE;
const DMG_SHATTER_FLOOR: f64 = 5.0 * TUNE;

/// Birdsong: birds, how far out they circle, how long a dive takes, how long the flock stays (beats).
pub const BIRDS: i64 = 6;
pub const BIRD_R: f64 = 1.45;
pub const DIVE_T: f64 = 0.2;
const FLOCK_BEATS: f64 = 6.0;
/// The echo canon: the rings' speed and reach, and how many notes.
pub const ECHO_SPEED: f64 = 6.0;
pub const ECHO_REACH: f64 = 6.0;
const ECHO_NOTES: i64 = 4;
/// The shattered floor: beats to glaze and crack, to light corner to corner, to hold before it breaks; how long a
/// lit crack burns; the stun (beats).
pub const SHF_GLAZE: f64 = 1.5;
pub const SHF_SWEEP: f64 = 1.0;
pub const SHF_HOLD: f64 = 0.5;
const SHF_HOT: f64 = 0.35;
const SHF_STUN: f64 = 1.25;

/// The shattered floor: when it was called, its corner, the way the light runs, every crack (from, to, when it lights).
#[derive(Clone, Debug)]
struct Shf {
    t0: f64,
    c0: V2,
    d: V2,
    segs: Vec<(V2, V2)>,
    last: f64,
    /// The blows, how many have landed, when the floor next shudders.
    blows: [V2; 3],
    landed: usize,
    rumble: f64,
}

/// A number in [0, 1) from `seed` and `i`.
fn h01(seed: u64, i: u64) -> f64 {
    let mut x = seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^= x >> 33;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// The shattered floor: how far a crack runs in one glaze (units), and when each blow lands (fraction of the glaze).
pub const SHF_RUN: f64 = 10.0;
const SHF_BLOWS: [f64; 3] = [0.0, 0.2, 0.35];

/// Where segment `p`-`q` first meets segment `a`-`b`: the fraction along `p`-`q`.
fn meet(p: V2, q: V2, a: V2, b: V2) -> Option<f64> {
    let r = geom::sub(q, p);
    let s = geom::sub(b, a);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-12 {
        return None;
    }
    let ap = geom::sub(a, p);
    let u = (ap[0] * s[1] - ap[1] * s[0]) / den;
    let v = (ap[0] * r[1] - ap[1] * r[0]) / den;
    ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some(u)
}

/// How far along `p`-`q` it may run before it meets a crack already there (glass stops a crack at a crack);
/// `skip` is a point it starts from that may touch others (its blow, or the crack it forks from).
fn arrest(p: V2, q: V2, all: &[(V2, V2)], skip: V2) -> Option<f64> {
    let mut best: Option<f64> = None;
    for &(a, b) in all {
        if let Some(u) = meet(p, q, a, b) {
            let at = geom::add(p, geom::scale(geom::sub(q, p), u));
            if geom::norm(geom::sub(at, skip)) < 0.06 || geom::norm(geom::sub(at, p)) < 1e-6 {
                continue;
            }
            best = Some(best.map_or(u, |x: f64| x.min(u)));
        }
    }
    best
}

/// The point at distance `r` from `c` along a spoke, and how far along the spoke it is.
fn at_radius(pts: &[V2], c: V2, r: f64) -> Option<(V2, f64)> {
    let mut run = 0.0;
    for w in pts.windows(2) {
        let (da, db) = (geom::norm(geom::sub(w[0], c)), geom::norm(geom::sub(w[1], c)));
        let l = geom::norm(geom::sub(w[1], w[0]));
        if da <= r && db >= r && db > da {
            let f = (r - da) / (db - da);
            return Some((geom::add(w[0], geom::scale(geom::sub(w[1], w[0]), f)), run + f * l));
        }
        run += l;
    }
    None
}

/// The cracks of a floor of glass struck at `blows` (the first under the enemy): from each blow, nearly straight
/// spokes that kink and fork now and then, and rings of short straight cracks between them, tighter near the blow;
/// every crack stops where it meets one already there. Each crack is a path with when it starts to run (fraction of
/// the glaze); it runs at `SHF_RUN`.
fn shatter_web(a: f64, seed: u64, blows: &[V2]) -> Vec<(f64, Vec<V2>)> {
    let lim = a - 0.12;
    let mut n = 0u64;
    let mut r = || {
        n += 1;
        h01(seed, n)
    };
    let mut out: Vec<(f64, Vec<V2>)> = Vec::new();
    let mut all: Vec<(V2, V2)> = Vec::new();
    let clip = |p: V2, q: V2| -> (V2, bool) {
        if q[0].abs() < lim && q[1].abs() < lim {
            return (q, false);
        }
        let st = geom::sub(q, p);
        let mut f = 1.0f64;
        for ax in 0..2 {
            if st[ax].abs() > 1e-9 {
                f = f.min(((lim * st[ax].signum() - p[ax]) / st[ax]).max(0.0));
            }
        }
        (geom::add(p, geom::scale(st, f)), true)
    };
    for (bi, &c) in blows.iter().enumerate() {
        let f0 = SHF_BLOWS[bi.min(2)];
        let m = [14usize, 10, 8][bi.min(2)];
        let base = r() * TAU_;
        let mut spokes: Vec<Vec<V2>> = Vec::new();
        // forks: (from, heading, when it starts, steps left)
        let mut forks: Vec<(V2, f64, f64, i32)> = Vec::new();
        for j in 0..m {
            let mut dir = base + TAU_ * (j as f64 + 0.6 * (r() - 0.5)) / m as f64;
            let mut p = c;
            let mut pts = vec![c];
            let mut run = 0.0;
            for st in 0..14 {
                dir += 0.16 * (r() - 0.5);
                let q0 = geom::add(p, geom::scale(dirv(dir), 0.4 + 0.45 * r()));
                let (mut q, edge) = clip(p, q0);
                let stop = arrest(p, q, &all, c);
                if let Some(u) = stop {
                    q = geom::add(p, geom::scale(geom::sub(q, p), u));
                }
                all.push((p, q));
                run += geom::norm(geom::sub(q, p));
                pts.push(q);
                if edge || stop.is_some() {
                    break;
                }
                if st >= 1 && r() < 0.2 {
                    let side = if r() < 0.5 { -1.0 } else { 1.0 };
                    forks.push((
                        q,
                        dir + side * (0.35 + 0.35 * r()),
                        f0 + run / SHF_RUN,
                        2 + (r() * 3.0) as i32,
                    ));
                }
                p = q;
            }
            spokes.push(pts);
        }
        for (i, pts) in spokes.iter().enumerate() {
            let _ = i;
            out.push((f0, pts.clone()));
        }
        for (from, mut dir, t0, steps) in forks {
            let mut p = from;
            let mut pts = vec![from];
            for _ in 0..steps {
                dir += 0.16 * (r() - 0.5);
                let q0 = geom::add(p, geom::scale(dirv(dir), 0.3 + 0.35 * r()));
                let (mut q, edge) = clip(p, q0);
                let stop = arrest(p, q, &all, from);
                if let Some(u) = stop {
                    q = geom::add(p, geom::scale(geom::sub(q, p), u));
                }
                all.push((p, q));
                pts.push(q);
                if edge || stop.is_some() {
                    break;
                }
                p = q;
            }
            if pts.len() > 1 {
                out.push((t0, pts));
            }
        }
        // the rings: short straight cracks from spoke to spoke, close together near the blow, sparse far out
        let rings: [(f64, f64); 5] = [(0.28, 0.95), (0.6, 0.9), (1.05, 0.7), (1.7, 0.5), (2.5, 0.3)];
        for (rr, chance) in rings {
            let rr = rr * (0.85 + 0.3 * r());
            for j in 0..m {
                if r() > chance {
                    continue;
                }
                let (sa, sb) = (&spokes[j], &spokes[(j + 1) % m]);
                let (Some((pa, la)), Some((pb, lb))) = (
                    at_radius(sa, c, rr * (0.9 + 0.2 * r())),
                    at_radius(sb, c, rr * (0.9 + 0.2 * r())),
                ) else {
                    continue;
                };
                // a slight bow toward the blow, as rings in glass do
                let mid = geom::scale(geom::add(pa, pb), 0.5);
                let inw = unit(geom::sub(c, mid));
                let mid = geom::add(mid, geom::scale(inw, 0.04 * geom::norm(geom::sub(pb, pa)) * r()));
                let mut pts = vec![pa];
                let mut p = pa;
                for q in [mid, pb] {
                    let stop = arrest(p, q, &all, if q == mid { pa } else { pb });
                    let q2 = stop.map_or(q, |u| geom::add(p, geom::scale(geom::sub(q, p), u)));
                    all.push((p, q2));
                    pts.push(q2);
                    if stop.is_some() {
                        break;
                    }
                    p = q2;
                }
                out.push((f0 + la.max(lb) / SHF_RUN, pts));
            }
        }
    }
    // the open spots: where the floor is still whole, a crack runs in from the nearest crack and on through it, as
    // the stress in a pane finds the last unbroken glass; until nowhere is more than half a unit from a crack
    let g = 14;
    let inner = lim - 0.15;
    let samples: Vec<V2> = (0..g * g)
        .map(|i| {
            let (x, y) = ((i % g) as f64 / (g - 1) as f64, (i / g) as f64 / (g - 1) as f64);
            [(2.0 * x - 1.0) * inner, (2.0 * y - 1.0) * inner]
        })
        .collect();
    let gap = |q: V2, all: &[(V2, V2)]| all.iter().map(|&(a, b)| seg_dist(q, a, b)).fold(f64::MAX, f64::min);
    for _ in 0..40 {
        let Some((far, d)) = samples
            .iter()
            .map(|&q| (q, gap(q, &all)))
            .max_by(|x, y| x.1.total_cmp(&y.1))
        else {
            break;
        };
        if d < 0.5 {
            break;
        }
        // the nearest point of the cracks already there
        let mut from = far;
        let mut best = f64::MAX;
        for &(a, b) in &all {
            let ab = geom::sub(b, a);
            let u = (geom::dot(geom::sub(far, a), ab) / geom::dot(ab, ab).max(1e-12)).clamp(0.0, 1.0);
            let q = geom::add(a, geom::scale(ab, u));
            let dq = geom::norm(geom::sub(far, q));
            if dq < best {
                best = dq;
                from = q;
            }
        }
        let mut dir = ang(geom::sub(far, from));
        let mut p = from;
        let mut pts = vec![from];
        for _ in 0..14 {
            dir += 0.2 * (r() - 0.5);
            let q0 = geom::add(p, geom::scale(dirv(dir), 0.35 + 0.3 * r()));
            let (mut q, edge) = clip(p, q0);
            let stop = arrest(p, q, &all, from);
            if let Some(u) = stop {
                q = geom::add(p, geom::scale(geom::sub(q, p), u));
            }
            all.push((p, q));
            pts.push(q);
            if edge || stop.is_some() {
                break;
            }
            p = q;
        }
        let start = blows
            .iter()
            .enumerate()
            .map(|(bi, &c)| SHF_BLOWS[bi.min(2)] + geom::norm(geom::sub(from, c)) / SHF_RUN)
            .fold(f64::MAX, f64::min)
            .min(0.7);
        out.push((start, pts));
    }
    out
}

#[derive(Clone, Copy, Debug)]
struct Birds {
    until: f64,
    next: f64,
    n: i64,
    /// A dive: which bird, from, to, when it lands.
    dive: Option<(i64, V2, V2, f64)>,
}

/// What the specials of a PICCOLO in its second form remember.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    birds: Option<Birds>,
    /// The canon: start, next note, notes so far; each ring (centre, start, hit flags for itself and its four
    /// echoes).
    echo: Option<(f64, f64, i64)>,
    rings: Vec<(V2, f64, [bool; 5])>,
    shf: Option<Shf>,
}

impl Sp {
    /// Whether a special has the body (it stands still for it).
    pub(super) fn holds(&self) -> bool {
        self.echo.is_some() || self.shf.is_some()
    }

    /// Whether [`fire`] would do nothing for a special of kind `kind` now.
    pub(super) fn taken(&self, kind: &AbilityKind) -> bool {
        match kind {
            AbilityKind::Haste => self.birds.is_some(),
            _ => self.holds(),
        }
    }
}

/// Starts the special of kind `kind` (one already going is not started again).
pub(super) fn fire(f: &mut Fight, k: usize, lab: &mut Lab, kind: &AbilityKind) {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let o = 1 - k;
    let foe = f.balls[o].p;
    let busy = lab.sp.holds();
    let b = &mut lab.sp;
    match kind {
        AbilityKind::Haste => {
            if b.birds.is_none() {
                let dur = FLOCK_BEATS * beat;
                b.birds = Some(Birds {
                    until: t + dur,
                    next: t + 0.75 * beat,
                    n: 0,
                    dive: None,
                });
                f.ev("pb_flock", k as i64, vec![fv(dur), iv(BIRDS), fv(me[0]), fv(me[1])]);
            }
        }
        AbilityKind::OverBand if !busy => {
            lab.aim = None;
            b.echo = Some((t, t, 0));
            f.ev("pec_canon", k as i64, vec![fv(beat), iv(ECHO_NOTES)]);
        }
        AbilityKind::Shatter if !busy => {
            lab.aim = None;
            let aa = f.rules.a;
            // the light runs away from it: from the corner nearest it to the far one
            let c0 = [aa * me[0].signum(), aa * me[1].signum()];
            let d = unit(geom::scale(c0, -1.0));
            let seed = (t * 1000.0) as u64 ^ (k as u64 + 1).wrapping_mul(0x5851_F42D_4C95_7F2D);
            // three blows on the glass: under the enemy, across from it, and off to one side
            let m = aa - 0.7;
            let cl = |q: V2| [clamp(q[0], -m, m), clamp(q[1], -m, m)];
            let j = |i: u64| 0.8 * (h01(seed, 900 + i) - 0.5);
            let b0 = cl(foe);
            let b1 = cl([-0.75 * b0[0] + j(1), -0.75 * b0[1] + j(2)]);
            let side = if h01(seed, 905) < 0.5 { 1.0 } else { -1.0 };
            let b2 = cl([-side * b0[1] * 0.8 + j(3), side * b0[0] * 0.8 + j(4)]);
            let b2 = if geom::norm(geom::sub(b2, b0)) < 1.2 {
                cl([-b2[0], b2[1]])
            } else {
                b2
            };
            let blows = [b0, b1, b2];
            let web = shatter_web(aa, seed, &blows);
            let mut segs = Vec::new();
            for (_, pts) in &web {
                for w in pts.windows(2) {
                    segs.push((w[0], w[1]));
                }
            }
            let mut head = vec![fv(beat), fv(c0[0]), fv(c0[1]), iv(web.len() as i64), fv(SHF_RUN), iv(3)];
            for q in blows {
                head.push(fv(q[0]));
                head.push(fv(q[1]));
            }
            f.ev("pgf_glass", k as i64, head);
            for (i, (d0, pts)) in web.iter().enumerate() {
                let mut data = vec![iv(i as i64), fv(*d0), iv(pts.len() as i64)];
                for q in pts {
                    data.push(fv(q[0]));
                    data.push(fv(q[1]));
                }
                f.ev("pgf_path", k as i64, data);
            }
            b.shf = Some(Shf {
                t0: t,
                c0,
                d,
                segs,
                last: 0.0,
                blows,
                landed: 0,
                rumble: 0.0,
            });
        }
        _ => {}
    }
}

/// The specials' step: `Some(pose)` while one of them has the body.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, lab: &mut Lab) -> Option<(i64, f64)> {
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let foe_v = f.balls[o].v;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let mut out: Option<(i64, f64)> = None;
    let mut b = std::mem::take(&mut lab.sp);

    // ---- TRILL, birdsong
    if let Some(mut bd) = b.birds {
        if let Some((i, from, to, t1)) = bd.dive {
            if t >= t1 {
                bd.dive = None;
                let hit = !held && geom::norm(geom::sub(foe, to)) < ro + 0.15;
                if hit && f.damage(k, o, DMG_PECK, "peck", foe, i) {
                    f.knock(o, unit(geom::sub(to, from)), 0.9);
                }
                f.ev(
                    "pb_peck",
                    k as i64,
                    vec![iv(i), fv(to[0]), fv(to[1]), iv(i64::from(hit))],
                );
            }
        } else if t >= bd.next && t < bd.until {
            // the next bird folds its wings and dives at where they will be
            let i = bd.n % BIRDS;
            let th = TAU_ * i as f64 / BIRDS as f64 + (t - (bd.until - FLOCK_BEATS * beat)) * 2.2;
            let from = geom::add(foe, geom::scale(dirv(th), BIRD_R));
            let to = geom::add(foe, geom::scale(foe_v, DIVE_T * 0.8));
            bd.dive = Some((i, from, to, t + DIVE_T));
            f.ev(
                "pb_dive",
                k as i64,
                vec![iv(i), fv(from[0]), fv(from[1]), fv(to[0]), fv(to[1]), fv(DIVE_T)],
            );
            bd.n += 1;
            bd.next = t + 0.5 * beat;
        }
        b.birds = if t > bd.until + 0.3 && bd.dive.is_none() {
            f.ev("pb_gone", k as i64, vec![]);
            None
        } else {
            Some(bd)
        };
    }

    // ---- OVER THE BAND, the echo canon: the notes, then the rings and their echoes
    if let Some((t0, next, n)) = b.echo {
        out = Some((18, ((t - t0) / (ECHO_NOTES as f64 * beat)).clamp(0.0, 1.0)));
        lab.th = turn_to(lab.th, ang(geom::sub(foe, me)), 8.0 * dt);
        if t >= next && n < ECHO_NOTES {
            b.rings.push((me, t, [false; 5]));
            f.ev("pec_note", k as i64, vec![iv(n), fv(me[0]), fv(me[1]), fv(ECHO_SPEED)]);
            b.echo = Some((t0, next + beat, n + 1));
        } else if n >= ECHO_NOTES && t >= next {
            b.echo = None;
            lab.next = t + 0.5 * beat;
        }
    }
    if !b.rings.is_empty() {
        let mut keep = Vec::new();
        for (c, r0, mut hit) in std::mem::take(&mut b.rings) {
            // the ring itself, and its four echoes: rings round the note's mirror images in the four ropes
            for (j, h) in hit.iter_mut().enumerate() {
                let src = match j {
                    0 => c,
                    1 => [2.0 * a - c[0], c[1]],
                    2 => [c[0], 2.0 * a - c[1]],
                    3 => [-2.0 * a - c[0], c[1]],
                    _ => [c[0], -2.0 * a - c[1]],
                };
                let d = geom::norm(geom::sub(foe, src));
                let r = (t - r0) * ECHO_SPEED;
                if !*h && !held && r >= d - ro * 0.5 && r < ECHO_REACH + 2.0 {
                    *h = true;
                    if f.damage(k, o, DMG_ECHO, "echo", foe, j as i64) {
                        f.knock(o, unit(geom::sub(foe, src)), 0.7);
                    }
                    f.ev("pec_hit", k as i64, vec![iv(j as i64), fv(foe[0]), fv(foe[1])]);
                }
            }
            if (t - r0) * ECHO_SPEED < ECHO_REACH + 2.0 {
                keep.push((c, r0, hit));
            }
        }
        b.rings = keep;
    }

    // ---- GLASS SHATTER, the shattered floor
    if let Some(mut sf) = b.shf.take() {
        let t1 = sf.t0 + SHF_GLAZE * beat;
        let tb = t1 + (SHF_SWEEP + SHF_HOLD) * beat;
        out = Some((19, ((t - sf.t0) / (tb - sf.t0)).clamp(0.0, 1.0)));
        // each blow lands (for the picture's shake and the sound's timing)
        while sf.landed < 3 && t >= sf.t0 + SHF_BLOWS[sf.landed] * SHF_GLAZE * beat {
            let q = sf.blows[sf.landed];
            f.ev("pgf_blow", k as i64, vec![iv(sf.landed as i64), fv(q[0]), fv(q[1])]);
            sf.landed += 1;
        }
        // the glass shudders harder and harder before it goes
        let th = t1 + SHF_SWEEP * beat;
        if t >= th && t >= sf.rumble {
            sf.rumble = t + beat / 8.0;
            f.ev(
                "pgf_rumble",
                k as i64,
                vec![fv(((t - th) / (SHF_HOLD * beat)).clamp(0.0, 1.0))],
            );
        }
        if t >= t1 && !held && t >= sf.last + 0.12 {
            // a crack burns where the light has just run through it
            let hot = SHF_HOT * beat;
            let span = 2.0 * f.rules.a * std::f64::consts::SQRT_2;
            let mut on: Option<V2> = None;
            for &(p, q) in &sf.segs {
                let pq = geom::sub(q, p);
                let l2 = geom::dot(pq, pq).max(1e-12);
                let u = (geom::dot(geom::sub(foe, p), pq) / l2).clamp(0.0, 1.0);
                let at = geom::add(p, geom::scale(pq, u));
                if geom::norm(geom::sub(foe, at)) >= ro + 0.04 {
                    continue;
                }
                let s01 = (geom::dot(geom::sub(at, sf.c0), sf.d) / span).clamp(0.0, 1.0);
                let tl = t1 + s01 * SHF_SWEEP * beat;
                if t >= tl && t < tl + hot {
                    on = Some(at);
                    break;
                }
            }
            if let Some(q) = on {
                sf.last = t;
                f.damage(k, o, DMG_CRACK, "crack", foe, 0);
                f.ev("pgf_zap", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(q[0]), fv(q[1])]);
            }
        }
        if t >= tb {
            let hit = !held && f.damage(k, o, DMG_SHATTER_FLOOR, "shatter_floor", foe, 0);
            if hit {
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(SHF_STUN * beat);
                ball.v = [0.0; 2];
            }
            f.ev("pgf_break", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(i64::from(hit))]);
            lab.next = t + beat;
        } else {
            b.shf = Some(sf);
        }
    }

    lab.sp = b;
    out
}

const TAU_: f64 = dmath::TAU;
