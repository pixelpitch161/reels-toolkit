//! PICCOLO's rework, round 2, take two: specials of their own. Aedan found the first nine too close to the bank shot;
//! these share its world (the smallest, highest voice in the band, the note that breaks glass) without being shots.
//! The glass box (`PG3`, in `piccolo2.rs`) stays; these are new.
//!
//! TRILL:
//! - `PT4` birdsong: it lets loose a flock of six birds of light; they circle the enemy and dive at it in turn.
//! - `PT5` the key ring: its silver keys spin off and orbit it like blades while it closes in.
//! - `PT6` out of earshot: a trill pitched too high to hear; the enemy it reaches loses its bearings for two bars.
//!
//! OVER THE BAND:
//! - `PO4` the chandelier: a crystal chandelier hangs over the enemy and follows it; the top note brings it down.
//! - `PO5` echo canon: four notes, each a ring of sound, and every rope sings each one back.
//! - `PO6` the glass statue: the top note turns the enemy to glass; the next hit shatters it.
//!
//! GLASS SHATTER:
//! - `PG4` the glass floor: the floor under the enemy turns to glass, slippery and cracking; the top note breaks it.
//! - `PG5` crystal spires: three lines of glass spires burst up out of the floor toward the enemy, then shatter.
//! - `PG6` the shattered floor (Aedan's idea): the whole floor turns to glass and cracks; over a beat the cracks light
//!   up from one corner to the other and burn whoever stands on them; then every shard of the floor breaks and pops up,
//!   stunning the enemy.

use super::*;
use crate::abilities;
use crate::roster::AbilityCfg;

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_PECK: f64 = 1.0;
const DMG_KEY: f64 = 0.6;
const DMG_EARSHOT: f64 = 1.5;
const DMG_CHAND: f64 = 7.0;
const DMG_ECHO: f64 = 0.35;
const DMG_STATUE: f64 = 2.0;
const DMG_STATUE_BREAK: f64 = 6.0;
const DMG_FLOOR: f64 = 8.0;
const DMG_SPIRE: f64 = 2.5;
const DMG_SPIRE_BREAK: f64 = 1.5;
const DMG_CRACK: f64 = 0.8;
const DMG_SHATTER_FLOOR: f64 = 5.0;

/// PT4: birds, how far out they circle, how long a dive takes.
pub const BIRDS: i64 = 6;
pub const BIRD_R: f64 = 1.45;
pub const DIVE_T: f64 = 0.2;
/// PT5: keys, how far out, how fast round (turns a second).
pub const KEYS: i64 = 6;
pub const KEY_R: f64 = 1.15;
pub const KEY_SPIN: f64 = 1.6;
/// PT6: the unheard wave's speed, how long they are lost (beats).
pub const EAR_SPEED: f64 = 8.0;
const EAR_BEATS: f64 = 8.0;
/// PO4: the chandelier's speed, how far its crystals fall, how long it hangs (beats).
pub const CHAND_SPEED: f64 = 1.9;
pub const CHAND_R: f64 = 1.3;
const CHAND_BEATS: f64 = 4.0;
/// PO5: the rings' speed and reach.
pub const ECHO_SPEED: f64 = 6.0;
pub const ECHO_REACH: f64 = 6.0;
const ECHO_NOTES: i64 = 4;
/// PO6: the glass's speed out, how long it holds (beats).
pub const STATUE_SPEED: f64 = 8.0;
const STATUE_BEATS: f64 = 2.5;
/// PG4: the glass floor's radius, first and last, and how long it takes (beats).
pub const FLOOR_R0: f64 = 0.9;
pub const FLOOR_R1: f64 = 1.9;
const FLOOR_BEATS: f64 = 3.0;
/// PG5: how fast the spires run, how far apart they stand, how near one must come up to hit.
pub const SPIRE_SPEED: f64 = 6.0;
pub const SPIRE_STEP: f64 = 0.28;
const SPIRE_HIT: f64 = 0.15;
const SPIRE_LINES: usize = 3;
/// PG6: beats to glaze and crack, to light corner to corner, to hold before it breaks; how long a lit crack burns.
pub const SHF_GLAZE: f64 = 1.5;
pub const SHF_SWEEP: f64 = 1.0;
pub const SHF_HOLD: f64 = 0.5;
const SHF_HOT: f64 = 0.35;
const SHF_STUN: f64 = 1.25;

/// PG6's floor: when it was called, its corner, the way the light runs, every crack (from, to, when it lights).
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

/// PG6: how far a crack runs in one glaze (units), and when each blow lands (fraction of the glaze).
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

#[derive(Clone, Copy, Debug)]
struct Line {
    p: V2,
    u: V2,
    next: f64,
    hit: bool,
    done: bool,
}

/// The take-two state of one PICCOLO.
#[derive(Clone, Debug, Default)]
pub struct Sp2 {
    birds: Option<Birds>,
    /// PT5: from, until, each key's last cut.
    keys: Option<(f64, f64, [f64; KEYS as usize])>,
    /// PT6: (wave start, where, reached), then lost until.
    ear: Option<(f64, V2, bool)>,
    lost: f64,
    /// PO4: start, fall time, where it hangs.
    chand: Option<(f64, f64, V2)>,
    /// PO5: start, next note, notes so far; each ring (centre, start, hit flags for itself and its four echoes).
    echo: Option<(f64, f64, i64)>,
    rings: Vec<(V2, f64, [bool; 5])>,
    /// PO6: the wave (start, where, reached), then the statue until.
    glass: Option<(f64, V2, bool)>,
    statue: f64,
    /// PG4: start, break, centre.
    floor: Option<(f64, f64, V2)>,
    /// PG5: start, the lines, every spire so far, when they shatter.
    lines: Vec<Line>,
    spires: Vec<V2>,
    shatter_at: f64,
    /// PG6.
    shf: Option<Shf>,
}

impl Sp2 {
    /// Whether a take-two special has the body (it stands still for it).
    pub(super) fn holds(&self) -> bool {
        self.chand.is_some() || self.echo.is_some() || self.floor.is_some() || self.shf.is_some()
    }

    /// Whether the key ring is out (it closes in).
    pub(super) fn closes(&self, t: f64) -> bool {
        self.keys.is_some_and(|k| t < k.1)
    }
}

/// `fire` for the take-two codes: starts the move and says whether `code` was one of them.
pub(super) fn fire(f: &mut Fight, k: usize, lab: &mut Lab, code: &str, ab: &AbilityCfg) -> bool {
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let o = 1 - k;
    let foe = f.balls[o].p;
    let busy = lab.sp.holds();
    let b = &mut lab.sp.b;
    match code {
        "PT4" => {
            if b.birds.is_none() {
                let dur = 6.0 * beat;
                b.birds = Some(Birds {
                    until: t + dur,
                    next: t + 0.75 * beat,
                    n: 0,
                    dive: None,
                });
                f.ev("pb_flock", k as i64, vec![fv(dur), iv(BIRDS), fv(me[0]), fv(me[1])]);
            }
        }
        "PT5" => {
            if b.keys.is_none() {
                let dur = abilities::ab_dur(f, ab);
                b.keys = Some((t, t + dur, [f64::MIN; KEYS as usize]));
                f.ev("pk_ring", k as i64, vec![fv(dur)]);
            }
        }
        "PT6" => {
            if b.ear.is_none() {
                let wind = beat;
                b.ear = Some((t + wind, me, false));
                f.ev("pe_note", k as i64, vec![fv(me[0]), fv(me[1]), fv(wind), fv(EAR_SPEED)]);
            }
        }
        "PO4" if !busy => {
            lab.aim = None;
            let dur = CHAND_BEATS * beat;
            b.chand = Some((t, t + dur, foe));
            f.ev("pch_hang", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(dur)]);
        }
        "PO5" if !busy => {
            lab.aim = None;
            b.echo = Some((t, t, 0));
            f.ev("pec_canon", k as i64, vec![fv(beat), iv(ECHO_NOTES)]);
        }
        "PO6" => {
            if b.glass.is_none() && b.statue <= t {
                let wind = beat;
                b.glass = Some((t + wind, me, false));
                f.ev(
                    "pst_note",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(wind), fv(STATUE_SPEED)],
                );
            }
        }
        "PG4" if !busy => {
            lab.aim = None;
            let m = f.rules.a - FLOOR_R0;
            let c = [clamp(foe[0], -m, m), clamp(foe[1], -m, m)];
            let dur = FLOOR_BEATS * beat;
            b.floor = Some((t, t + dur, c));
            f.ev(
                "pfl_glass",
                k as i64,
                vec![fv(c[0]), fv(c[1]), fv(dur), fv(FLOOR_R0), fv(FLOOR_R1)],
            );
        }
        "PG6" if !busy => {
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
                cl([b2[0] * -1.0, b2[1]])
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
        "PG5" => {
            if b.lines.is_empty() {
                let th = ang(geom::sub(foe, me));
                for i in 0..SPIRE_LINES {
                    let a = th + (i as f64 - 1.0) * 0.38;
                    let u = dirv(a);
                    b.lines.push(Line {
                        p: geom::add(me, geom::scale(u, 0.75)),
                        u,
                        next: t + 0.5 * beat,
                        hit: false,
                        done: false,
                    });
                }
                b.spires.clear();
                b.shatter_at = f64::MAX;
                f.ev("psp_call", k as i64, vec![fv(0.5 * beat)]);
            }
        }
        _ => return false,
    }
    true
}

/// A PO6 hit lands on a glass statue: it shatters.
pub(super) fn on_hit(f: &mut Fight, k: usize, lab: &mut Lab, at: V2) {
    let o = 1 - k;
    if lab.sp.b.statue > f.t {
        lab.sp.b.statue = 0.0;
        f.balls[o].stun = 0.0;
        f.damage(k, o, DMG_STATUE_BREAK, "statue_break", at, 0);
        f.ev("pst_break", k as i64, vec![fv(at[0]), fv(at[1]), iv(1)]);
    }
}

/// An expanding front from `c` (`speed`, from `t0`) has reached `q` (within `ro`).
fn reached(t: f64, t0: f64, c: V2, speed: f64, q: V2, ro: f64) -> bool {
    (t - t0) * speed >= geom::norm(geom::sub(q, c)) - ro
}

/// The take-two step: `Some(pose)` while one of them has the body.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, lab: &mut Lab, fx: bool) -> Option<(i64, f64)> {
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let foe_v = f.balls[o].v;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let mut out: Option<(i64, f64)> = None;
    let mut b = std::mem::take(&mut lab.sp.b);

    // ---- PT4 birdsong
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
            let th = TAU_ * i as f64 / BIRDS as f64 + (t - (bd.until - 6.0 * beat)) * 2.2;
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

    // ---- PT5 the key ring
    if let Some((t0, until, mut last)) = b.keys {
        if t < until {
            for i in 0..KEYS {
                let th = TAU_ * i as f64 / KEYS as f64 + (t - t0) * KEY_SPIN * TAU_;
                let q = geom::add(me, geom::scale(dirv(th), KEY_R));
                let j = i as usize;
                if !held && t - last[j] > 0.4 && geom::norm(geom::sub(foe, q)) < ro + 0.12 {
                    last[j] = t;
                    if f.damage(k, o, DMG_KEY, "key", q, i) {
                        let tang = [-dmath::sin(th), dmath::cos(th)];
                        let out_ = geom::add(unit(geom::sub(foe, me)), geom::scale(tang, 0.6));
                        f.knock(o, unit(out_), 1.4);
                    }
                    f.ev("pk_cut", k as i64, vec![iv(i), fv(q[0]), fv(q[1])]);
                }
            }
            b.keys = Some((t0, until, last));
        } else {
            f.ev("pk_back", k as i64, vec![]);
            b.keys = None;
        }
    }

    // ---- PT6 out of earshot
    if let Some((t0, c, _)) = b.ear {
        if t >= t0 && !held && reached(t, t0, c, EAR_SPEED, foe, ro) {
            b.lost = t + EAR_BEATS * beat;
            f.damage(k, o, DMG_EARSHOT, "earshot", foe, 0);
            f.ev("pe_lost", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(EAR_BEATS * beat)]);
            b.ear = None;
        } else if t > t0 + 9.0 / EAR_SPEED {
            b.ear = None;
        }
    }
    if t < b.lost && !held {
        // its heading is pulled off course, one way then the other, every quarter beat
        let q = (t / (beat / 4.0)).floor() as i64;
        let side = if (q * 2_654_435_761_i64).rem_euclid(7) < 4 {
            1.0
        } else {
            -1.0
        };
        let ball = &mut f.balls[o];
        let (c, s) = (dmath::cos(side * 5.0 * dt), dmath::sin(side * 5.0 * dt));
        ball.v = [ball.v[0] * c - ball.v[1] * s, ball.v[0] * s + ball.v[1] * c];
    }

    // ---- PO4 the chandelier
    if let Some((t0, fall, mut p)) = b.chand {
        // it follows them, slower than they can run
        let d = geom::sub(foe, p);
        let n = geom::norm(d);
        if n > 1e-6 {
            p = geom::add(p, geom::scale(d, (CHAND_SPEED * dt / n).min(1.0)));
        }
        if fx {
            f.ev("pch_at", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        out = Some((17, ((t - t0) / (fall - t0)).clamp(0.0, 1.0)));
        lab.th = turn_to(lab.th, ang(geom::sub(p, me)), 8.0 * dt);
        if t >= fall {
            let hit = !held && geom::norm(geom::sub(foe, p)) < CHAND_R;
            if hit && f.damage(k, o, DMG_CHAND, "chandelier", foe, 0) {
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(0.4 * beat);
            }
            f.ev("pch_fall", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hit))]);
            b.chand = None;
            lab.next = t + beat;
        } else {
            b.chand = Some((t0, fall, p));
        }
    }

    // ---- PO5 echo canon: the notes, then the rings and their echoes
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

    // ---- PO6 the glass statue
    if let Some((t0, c, _)) = b.glass {
        if t >= t0 && !held && reached(t, t0, c, STATUE_SPEED, foe, ro) {
            b.statue = t + STATUE_BEATS * beat;
            if f.damage(k, o, DMG_STATUE, "statue", foe, 0) {
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(STATUE_BEATS * beat);
            }
            f.ev(
                "pst_glass",
                k as i64,
                vec![fv(foe[0]), fv(foe[1]), fv(STATUE_BEATS * beat)],
            );
            b.glass = None;
            // its next bank shot is quick: it wants that glass broken
            lab.next = lab.next.min(t);
        } else if t > t0 + 9.0 / STATUE_SPEED {
            b.glass = None;
        }
    }
    if b.statue > 0.0 {
        if t < b.statue {
            let ball = &mut f.balls[o];
            ball.v = [0.0; 2];
            ball.boost = 0.0;
        } else {
            // it cracks out of the glass by itself
            b.statue = 0.0;
            f.ev("pst_break", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(0)]);
        }
    }

    // ---- PG4 the glass floor
    if let Some((t0, brk, c)) = b.floor {
        let g = ((t - t0) / (brk - t0)).clamp(0.0, 1.0);
        let rr = FLOOR_R0 + (FLOOR_R1 - FLOOR_R0) * g;
        let on = !held && geom::norm(geom::sub(foe, c)) < rr;
        if on {
            // slippery: they cannot get going on it
            let ball = &mut f.balls[o];
            ball.slow = ball.slow.max(2.0 * dt);
            ball.slow_mult = ball.slow_mult.min(0.5);
        }
        out = Some((19, g));
        lab.th = turn_to(lab.th, ang(geom::sub(c, me)), 8.0 * dt);
        if t >= brk {
            if on && f.damage(k, o, DMG_FLOOR, "floor", foe, 0) {
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(beat);
                ball.v = [0.0; 2];
            }
            f.ev(
                "pfl_break",
                k as i64,
                vec![fv(c[0]), fv(c[1]), fv(rr), iv(i64::from(on))],
            );
            b.floor = None;
            lab.next = t + beat;
        } else {
            b.floor = Some((t0, brk, c));
        }
    }

    // ---- PG5 crystal spires
    if !b.lines.is_empty() {
        let lim = a - 0.2;
        for (li, ln) in b.lines.iter_mut().enumerate() {
            if ln.done || t < ln.next {
                continue;
            }
            // it bends a little toward them as it runs
            let want = unit(geom::sub(foe, ln.p));
            let turn = clamp(
                dmath::atan2(
                    ln.u[0] * want[1] - ln.u[1] * want[0],
                    ln.u[0] * want[0] + ln.u[1] * want[1],
                ),
                -0.12,
                0.12,
            );
            ln.u = dirv(ang(ln.u) + turn);
            ln.p = geom::add(ln.p, geom::scale(ln.u, SPIRE_STEP));
            ln.next += SPIRE_STEP / SPIRE_SPEED;
            if ln.p[0].abs() > lim || ln.p[1].abs() > lim {
                ln.done = true;
                continue;
            }
            b.spires.push(ln.p);
            f.ev("psp_spire", k as i64, vec![iv(li as i64), fv(ln.p[0]), fv(ln.p[1])]);
            if !ln.hit && !held && geom::norm(geom::sub(foe, ln.p)) < ro + SPIRE_HIT {
                ln.hit = true;
                ln.done = true;
                if f.damage(k, o, DMG_SPIRE, "spire", foe, li as i64) {
                    let ball = &mut f.balls[o];
                    ball.stun = ball.stun.max(0.3);
                    f.knock(o, ln.u, 1.6);
                }
                f.ev("psp_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
            if b.spires.len() > 90 {
                ln.done = true;
            }
        }
        if b.lines.iter().all(|l| l.done) && b.shatter_at == f64::MAX {
            b.shatter_at = t + 0.75 * beat;
        }
        if t >= b.shatter_at {
            let near = b.spires.iter().any(|s| geom::norm(geom::sub(foe, *s)) < ro + 0.25);
            if near && !held {
                f.damage(k, o, DMG_SPIRE_BREAK, "spire_break", foe, 0);
            }
            f.ev(
                "psp_shatter",
                k as i64,
                vec![iv(i64::from(near && !held)), iv(b.spires.len() as i64)],
            );
            b.lines.clear();
            b.spires.clear();
            b.shatter_at = f64::MAX;
        }
    }

    // ---- PG6 the shattered floor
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

    lab.sp.b = b;
    out
}

const TAU_: f64 = dmath::TAU;
