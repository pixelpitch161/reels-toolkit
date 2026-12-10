//! PICCOLO's rework, round 2: its three specials, built on the bank shot Aedan picked (`PA2`). A PICCOLO in a form
//! past its merged one, in a fight whose `lab` rule names `PA2` and one of these codes, fires that idea in place of
//! the special it has today. Nothing here is the PICCOLO's form 2 yet: the picks are built from this.
//!
//! TRILL (two notes, as fast as the fingers go):
//! - `PT1` crossfire trill: it trills between two bank shots, one off each of two ropes, so the lines cross on the
//!   enemy; eight shots in four beats.
//! - `PT2` the stitch: one long note sews the ring shut, zigzagging rope to rope across it; then the seam pulls tight.
//! - `PT3` the trill loop: a note fired corner-wise runs a closed loop round the ropes; the trill feeds eight more
//!   into it, a ring of light racing round.
//!
//! OVER THE BAND (the highest voice carries over everything):
//! - `PO1` over the top: three notes lofted high over the ring, each dropping straight down where the enemy will be.
//! - `PO2` the top note: one ear-splitting note rings out across the ring; the enemy is dazed, and the next bank shot
//!   is already on its way.
//! - `PO3` splitting notes: for two bars each bank shot splits in two at every rope it touches.
//!
//! GLASS SHATTER (the low-hit-point special):
//! - `PG1` shatter the ropes: it holds its top note until the ropes frost and crack like glass, then they burst and
//!   every shard flies at the enemy.
//! - `PG2` the glass needle: a bank shot of glass that shatters inside the enemy and sprays splinters out the far side.
//! - `PG3` the glass box: four rising notes raise four panes round the enemy; the top note shatters the box.
//!
//! Its state lives in the round-1 [`Lab`] (`lab.sp`); its shots fly with the round-1 shots (kinds 3 to 8).

use super::*;
use crate::abilities;
use crate::brain::lab::has;
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
pub(super) const DMG_TRILL: f64 = 3.0;
pub(super) const DMG_STITCH: f64 = 2.0;
const DMG_PULL: f64 = 4.0;
pub(super) const DMG_LOOP: f64 = 1.6;
const DMG_LOB: f64 = 5.0;
const DMG_DAZE: f64 = 2.0;
const DMG_TOP_SHOT: f64 = 9.0;
/// A split note's halves each carry this much of it.
pub(super) const SPLIT_KEEP: f64 = 0.55;
/// How far apart the halves of a split note fly (radians either way).
pub(super) const SPLIT_ANG: f64 = 0.22;
const DMG_FROST_SHARD: f64 = 1.0;
const DMG_GLASS: f64 = 7.0;
pub(super) const DMG_SPLINTER: f64 = 1.0;
const DMG_BOX: f64 = 10.0;

/// PT1: shots in the trill, and how long it lasts in beats.
const TRILL_SHOTS: i64 = 8;
const TRILL_BEATS: f64 = 4.0;
/// PT2: the stitch's speed, and how far along it drifts on each crossing.
pub const STITCH_SPEED: f64 = 24.0;
pub const STITCH_STEP: f64 = 0.9;
/// PT3: the loop's notes, their speed.
const LOOP_NOTES: i64 = 8;
pub const LOOP_SPEED: f64 = 11.0;
/// PO1: lobs, and how near the drop must land.
const LOBS: i64 = 3;
pub const LOB_R: f64 = 1.0;
/// PO2: the top note's ring: how fast it spreads, how far.
pub const TOP_SPEED: f64 = 10.0;
pub const TOP_REACH: f64 = 7.0;
/// PG1: shards off the ropes, their speed.
const FROST_SHARDS: i64 = 24;
pub const SHARD_SPEED: f64 = 6.5;
/// PG2: the glass needle's speed, its splinters.
pub const GLASS_SPEED: f64 = 16.0;
pub(super) const SPLINTERS: i64 = 10;
/// PG3: the box's half-width.
pub const BOX_HALF: f64 = 1.25;

#[derive(Clone, Copy, Debug)]
enum Hold {
    /// PT2: the breath before the stitch.
    Stitch { t0: f64, fire: f64 },
    /// PT3: feeding the loop.
    Loop { t0: f64, until: f64, u: V2, n: i64 },
    /// PO2: the note climbs, then its ring spreads.
    Top { t0: f64, ring: f64, c: V2, hit: bool },
    /// PG1: the held note, then the burst.
    Frost { t0: f64, burst: f64 },
    /// PG2: aiming the glass needle.
    Glass {
        t0: f64,
        lock: f64,
        fire: f64,
        u: V2,
        b: V2,
        tgt: V2,
    },
    /// PG3: the four panes, then the break.
    Box {
        t0: f64,
        c: V2,
        n: usize,
        next: f64,
        brk: f64,
        order: [usize; 4],
        out_: bool,
    },
}

#[derive(Clone, Copy, Debug)]
struct Lob {
    from: V2,
    to: V2,
    t1: f64,
    n: i64,
}

/// One PICCOLO's round-2 state.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    hold: Option<Hold>,
    /// PT1: until, next shot, shots so far.
    trill: Option<(f64, f64, i64)>,
    /// PT2: the stitch's id, where it began, where it is, and the axis it drifts along.
    stitch: Option<(i64, V2, V2, usize)>,
    /// PO1.
    lobs: Vec<Lob>,
    lob_next: Option<(f64, i64)>,
    /// PO3.
    pub(super) split_until: f64,
    /// PG3: the panes up (side index: 0 +x, 1 +y, 2 -x, 3 -y), last knock.
    panes: [bool; 4],
    t_knock: f64,
    /// Take two (specials of their own): see `piccolo2b.rs`.
    pub(super) b: super::sp2::Sp2,
}

impl Sp {
    /// Whether a special has the body (it stands still for it).
    pub(super) fn holds(&self) -> bool {
        self.hold.is_some() || self.b.holds()
    }
}

/// Whether fighter `k`'s special of kind `kind` is one of this round's try-outs.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    if !on(f, k) || which(f) != 2 {
        return false;
    }
    let codes: &[&str] = match kind {
        AbilityKind::Haste => &["PT1", "PT2", "PT3", "PT4", "PT5", "PT6"],
        AbilityKind::OverBand => &["PO1", "PO2", "PO3", "PO4", "PO5", "PO6"],
        AbilityKind::Shatter => &["PG1", "PG2", "PG3", "PG4", "PG5", "PG6"],
        _ => &[],
    };
    codes.iter().any(|c| has(f, c))
}

/// The code named for this kind.
fn code(f: &Fight, kind: &AbilityKind) -> &'static str {
    let codes: &[&'static str] = match kind {
        AbilityKind::Haste => &["PT1", "PT2", "PT3", "PT4", "PT5", "PT6"],
        AbilityKind::OverBand => &["PO1", "PO2", "PO3", "PO4", "PO5", "PO6"],
        _ => &["PG1", "PG2", "PG3", "PG4", "PG5", "PG6"],
    };
    codes.iter().copied().find(|c| has(f, c)).unwrap_or("")
}

/// The axis and sign of a rope, from its side index (0 +x, 1 +y, 2 -x, 3 -y).
fn side_axis(s: usize) -> (usize, f64) {
    (s % 2, if s < 2 { 1.0 } else { -1.0 })
}

/// `fire`'s branch for this round's try-outs: starts the move, and says whether it took the special.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let mut lab = std::mem::take(&mut f.brain.piccolo[k]);
    let (t, beat) = (f.t, f.rules.beat);
    let me = f.balls[k].p;
    let o = 1 - k;
    let foe = f.balls[o].p;
    let busy = lab.sp.hold.is_some();
    let c = code(f, &ab.kind);
    if super::sp2::fire(f, k, &mut lab, c, ab) {
        f.brain.piccolo[k] = lab;
        return true;
    }
    match c {
        "PT1" if lab.sp.trill.is_none() => {
            lab.aim = None;
            lab.sp.trill = Some((t + TRILL_BEATS * beat, t, 0));
            f.ev("pt_trill", k as i64, vec![fv(TRILL_BEATS * beat)]);
        }
        "PT2" if !busy && lab.sp.stitch.is_none() => {
            lab.aim = None;
            lab.sp.hold = Some(Hold::Stitch { t0: t, fire: t + beat });
            f.ev("pt_wind", k as i64, vec![fv(beat)]);
        }
        "PT3" if !busy => {
            lab.aim = None;
            let u = loop_dir(f, me, foe, f.balls[o].v);
            lab.sp.hold = Some(Hold::Loop {
                t0: t,
                until: t + 2.0 * beat,
                u,
                n: 0,
            });
            f.ev(
                "pt_loop",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(u[0]), fv(u[1]), fv(2.0 * beat)],
            );
        }
        "PO1" if lab.sp.lob_next.is_none() => {
            lab.aim = None;
            lab.sp.lob_next = Some((t, 0));
        }
        "PO2" if !busy => {
            lab.aim = None;
            let wind = beat;
            lab.sp.hold = Some(Hold::Top {
                t0: t,
                ring: t + wind,
                c: me,
                hit: false,
            });
            f.ev("po_top", k as i64, vec![fv(me[0]), fv(me[1]), fv(wind), fv(TOP_SPEED)]);
        }
        "PO3" => {
            let dur = abilities::ab_dur(f, ab);
            lab.sp.split_until = t + dur;
            f.ev("po_split", k as i64, vec![fv(dur)]);
        }
        "PG1" if !busy => {
            lab.aim = None;
            lab.sp.hold = Some(Hold::Frost {
                t0: t,
                burst: t + 3.0 * beat,
            });
            f.ev("pg_frost", k as i64, vec![fv(3.0 * beat)]);
        }
        "PG2" if !busy => {
            lab.aim = None;
            let (u, b, tgt) = bank(me, foe, f.balls[o].v, f.rules.a - SHOT_R);
            lab.sp.hold = Some(Hold::Glass {
                t0: t,
                lock: t + 0.6 * beat,
                fire: t + beat,
                u,
                b,
                tgt,
            });
            f.ev("pg_ready", k as i64, vec![fv(0.6 * beat), fv(beat)]);
        }
        "PG3" if !busy => {
            lab.aim = None;
            let m = f.rules.a - BOX_HALF;
            let c = [clamp(foe[0], -m, m), clamp(foe[1], -m, m)];
            // the first pane where it is heading, then behind it, then the other two
            let fv_ = f.balls[o].v;
            let ax = if fv_[0].abs() >= fv_[1].abs() { 0 } else { 1 };
            let s0 = if fv_[ax] >= 0.0 { ax } else { ax + 2 };
            let order = [s0, (s0 + 2) % 4, (s0 + 1) % 4, (s0 + 3) % 4];
            lab.sp.panes = [false; 4];
            lab.sp.hold = Some(Hold::Box {
                t0: t,
                c,
                n: 0,
                next: t,
                brk: t + 4.5 * beat,
                order,
                out_: false,
            });
            f.ev(
                "pg_box",
                k as i64,
                vec![fv(c[0]), fv(c[1]), fv(BOX_HALF), fv(4.5 * beat)],
            );
        }
        _ => {}
    }
    f.brain.piccolo[k] = lab;
    true
}

/// The rope point `s` round the ring (`8 lim` the whole way), counter-clockwise from (-lim, -lim).
fn round_pt(s: f64, lim: f64) -> V2 {
    let s = s.rem_euclid(8.0 * lim);
    let l = 2.0 * lim;
    if s < l {
        [s - lim, -lim]
    } else if s < 2.0 * l {
        [lim, s - l - lim]
    } else if s < 3.0 * l {
        [lim - (s - 2.0 * l), lim]
    } else {
        [-lim, lim - (s - 3.0 * l)]
    }
}

/// The path from `p` along `u`, folded at the ropes, `legs` legs long.
pub fn folded(p: V2, u: V2, lim: f64, legs: usize) -> Vec<V2> {
    let mut pts = vec![p];
    let (mut p, mut u) = (p, u);
    for _ in 0..legs {
        let s = to_wall(p, u, lim);
        p = geom::add(p, geom::scale(u, s));
        for i in 0..2 {
            if p[i].abs() >= lim - 1e-9 {
                u[i] = -u[i];
            }
        }
        pts.push(p);
    }
    pts
}

/// PT3: of the four corner-wise directions, the one whose loop passes nearest where the enemy will be.
fn loop_dir(f: &Fight, me: V2, foe: V2, foe_v: V2) -> V2 {
    let lim = f.rules.a - 0.07;
    let q = geom::add(foe, geom::scale(foe_v, 0.4));
    let mut best = (f64::MAX, [1.0, 0.0]);
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let u = unit([sx, sy]);
        let pts = folded(me, u, lim, 5);
        let d = pts.windows(2).map(|w| seg_dist(q, w[0], w[1])).fold(f64::MAX, f64::min);
        if d < best.0 {
            best = (d, u);
        }
    }
    best.1
}

/// The step, from PA2's: `Some(pose)` while a special keeps the bank shot from being aimed.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, lab: &mut Lab, fx: bool) -> Option<(i64, f64)> {
    let o = 1 - k;
    let (t, beat, r, a) = (f.t, f.rules.beat, f.rules.r, f.rules.a);
    let lim = a - r;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let foe_v = f.balls[o].v;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let mut out: Option<(i64, f64)> = super::sp2::step(f, k, dt, lab, fx);

    // ---- PT1 the crossfire trill: the two lines, a shot down one then the other
    if let Some((until, next, n)) = lab.sp.trill {
        let lines = banks(me, foe, foe_v, a - SHOT_R);
        let (l0, l1) = (lines[0], lines[1.min(lines.len() - 1)]);
        if fx {
            f.ev(
                "pt_lines",
                k as i64,
                vec![
                    fv(me[0]),
                    fv(me[1]),
                    fv(l0.1[0]),
                    fv(l0.1[1]),
                    fv(l0.2[0]),
                    fv(l0.2[1]),
                    fv(l1.1[0]),
                    fv(l1.1[1]),
                    fv(l1.2[0]),
                    fv(l1.2[1]),
                    iv(n % 2),
                ],
            );
        }
        if t >= next && n < TRILL_SHOTS && !held {
            let l = if n % 2 == 0 { l0 } else { l1 };
            lab.th = ang(l.0);
            let p0 = geom::add(me, geom::scale(l.0, r + 0.1));
            shoot(
                f,
                k,
                lab,
                3,
                n % 2,
                p0,
                geom::scale(l.0, SHOT_SPEED),
                SHOT_R,
                DMG_TRILL,
                1,
            );
            lab.sp.trill = Some((until, next + TRILL_BEATS * beat / TRILL_SHOTS as f64, n + 1));
        } else if n >= TRILL_SHOTS || t > until {
            lab.sp.trill = None;
            lab.next = t + 0.5 * beat;
            f.ev("pt_trill_end", k as i64, vec![]);
        } else {
            lab.th = turn_to(lab.th, ang(geom::sub(foe, me)), 12.0 * dt);
        }
        out = Some((
            9,
            ((t - (until - TRILL_BEATS * beat)) / (TRILL_BEATS * beat)).clamp(0.0, 1.0),
        ));
    }

    // ---- PT2 the stitch's seam: where its needle is, and the pull once it is spent
    if let Some((id, p0, _, ax)) = lab.sp.stitch {
        if let Some(q) = lab.projs.iter().find(|q| q.id == id) {
            lab.sp.stitch = Some((id, p0, q.p, ax));
        } else {
            let p1 = lab.sp.stitch.map_or(p0, |s| s.2);
            lab.sp.stitch = None;
            // the seam pulls tight: from where it began to where it ended; what it sewed is yanked onto that line
            let (lo, hi) = (p0[ax].min(p1[ax]), p0[ax].max(p1[ax]));
            let caught = !held && foe[ax] > lo - 0.2 && foe[ax] < hi + 0.2;
            if caught {
                let d = geom::sub(p1, p0);
                let l2 = geom::dot(d, d).max(1e-9);
                let s = clamp(geom::dot(geom::sub(foe, p0), d) / l2, 0.0, 1.0);
                let on = geom::add(p0, geom::scale(d, s));
                if f.damage(k, o, DMG_PULL, "pull", foe, 0) {
                    let to = geom::sub(on, foe);
                    if geom::norm(to) > 0.05 {
                        f.knock(o, unit(to), 2.6);
                    }
                }
            }
            f.ev(
                "pt_pull",
                k as i64,
                vec![
                    fv(p0[0]),
                    fv(p0[1]),
                    fv(p1[0]),
                    fv(p1[1]),
                    iv(i64::from(caught)),
                    iv(ax as i64),
                ],
            );
        }
    }

    // ---- PO1 over the top: the launches, and each drop
    if let Some((next, n)) = lab.sp.lob_next {
        if t >= next && !held {
            let secs = 2.0 * beat;
            let lead_ = geom::add(foe, geom::scale(foe_v, 0.8 * secs));
            let to = [clamp(lead_[0], -lim, lim), clamp(lead_[1], -lim, lim)];
            lab.sp.lobs.push(Lob {
                from: me,
                to,
                t1: t + secs,
                n,
            });
            lab.th = ang(geom::sub(to, me));
            f.ev(
                "po_lob",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(secs), iv(n)],
            );
            tells::publish(f, k, Shape::Circle { c: to, r: LOB_R }, t + secs);
            lab.sp.lob_next = if n + 1 < LOBS { Some((next + beat, n + 1)) } else { None };
            if lab.sp.lob_next.is_none() {
                lab.next = t + beat;
            }
        }
        out = Some((10, 0.0));
    }
    let mut keep = Vec::new();
    for mut lb in std::mem::take(&mut lab.sp.lobs) {
        // it falls where they are going: the spot follows them until half a beat before it lands
        if t < lb.t1 - 0.5 * beat {
            let lead_ = geom::add(foe, geom::scale(foe_v, 0.8 * (lb.t1 - t)));
            lb.to = [clamp(lead_[0], -lim, lim), clamp(lead_[1], -lim, lim)];
            if fx {
                f.ev(
                    "po_lob_aim",
                    k as i64,
                    vec![iv(lb.n), fv(lb.to[0]), fv(lb.to[1]), iv(0)],
                );
            }
        } else if t - dt < lb.t1 - 0.5 * beat {
            f.ev(
                "po_lob_aim",
                k as i64,
                vec![iv(lb.n), fv(lb.to[0]), fv(lb.to[1]), iv(1)],
            );
        }
        if t >= lb.t1 {
            let foe = f.balls[o].p;
            let d = geom::norm(geom::sub(foe, lb.to));
            let hit = d < LOB_R && !held;
            if hit && f.damage(k, o, DMG_LOB, "lob", foe, lb.n) {
                let ball = &mut f.balls[o];
                ball.stun = ball.stun.max(0.35 * beat);
                let away = if d > 0.05 {
                    unit(geom::sub(foe, lb.to))
                } else {
                    unit(geom::sub(foe, me))
                };
                f.knock(o, away, 1.6);
            }
            f.ev(
                "po_land",
                k as i64,
                vec![fv(lb.to[0]), fv(lb.to[1]), iv(i64::from(hit)), iv(lb.n)],
            );
            let _ = lb.from;
        } else {
            keep.push(lb);
        }
    }
    lab.sp.lobs = keep;
    if !lab.sp.lobs.is_empty() && out.is_none() {
        out = Some((10, 0.0));
    }

    // ---- the moves that have the body
    if let Some(h) = lab.sp.hold {
        let b = &mut f.balls[k];
        b.v = [0.0; 2];
        b.boost = 0.0;
        match h {
            Hold::Stitch { t0, fire } => {
                // across the ring the long way, drifting toward the enemy along the other
                let along = if (foe[0] - me[0]).abs() > (foe[1] - me[1]).abs() {
                    0
                } else {
                    1
                };
                let ax = 1 - along;
                let drift = if foe[along] >= me[along] { 1.0 } else { -1.0 };
                let cross = if me[ax] > 0.0 { -1.0 } else { 1.0 };
                let nlim = a - SHOT_R;
                let mut u = [0.0; 2];
                u[ax] = cross * 2.0 * nlim;
                u[along] = drift * STITCH_STEP;
                let u = unit(u);
                lab.th = turn_to(lab.th, ang(u), 14.0 * dt);
                out = Some((11, ((t - t0) / (fire - t0)).clamp(0.0, 1.0)));
                if t >= fire {
                    let room = (drift * nlim - me[along]) * drift;
                    let n = ((room / STITCH_STEP).floor() as i64).clamp(2, 12);
                    let p0 = geom::add(me, geom::scale(u, r + 0.1));
                    shoot(f, k, lab, 4, 0, p0, geom::scale(u, STITCH_SPEED), SHOT_R, DMG_STITCH, n);
                    let id = lab.next_id;
                    lab.sp.stitch = Some((id, p0, p0, along));
                    f.ev(
                        "pt_stitch",
                        k as i64,
                        vec![fv(p0[0]), fv(p0[1]), fv(u[0]), fv(u[1]), iv(n), iv(along as i64)],
                    );
                    lab.sp.hold = None;
                    lab.next = t + beat;
                    let b = &mut f.balls[k];
                    b.v = geom::scale(u, -f.rules.v);
                    b.boost = 1.2;
                }
            }
            Hold::Loop { t0, until, u, n } => {
                lab.th = turn_to(lab.th, ang(u), 14.0 * dt);
                let due = ((t - t0) / (beat / 4.0)).floor() as i64 + 1;
                let mut n = n;
                while n < due.min(LOOP_NOTES) {
                    let p0 = geom::add(me, geom::scale(u, 0.05));
                    shoot(f, k, lab, 5, n % 2, p0, geom::scale(u, LOOP_SPEED), 0.07, DMG_LOOP, 14);
                    n += 1;
                }
                out = Some((12, f64::from(n as i32) / LOOP_NOTES as f64));
                lab.sp.hold = if t >= until {
                    lab.next = t + 0.5 * beat;
                    None
                } else {
                    Some(Hold::Loop { t0, until, u, n })
                };
            }
            Hold::Top { t0, ring, c, hit } => {
                lab.th = turn_to(lab.th, ang(geom::sub(foe, me)), 10.0 * dt);
                let mut hit = hit;
                let front = (t - ring) * TOP_SPEED;
                out = Some((13, ((t - t0) / (ring - t0)).clamp(0.0, 1.0)));
                if front > 0.0 && !hit && !held && front >= geom::norm(geom::sub(foe, c)) - ro {
                    hit = true;
                    if f.damage(k, o, DMG_DAZE, "daze", foe, 0) {
                        let ball = &mut f.balls[o];
                        ball.stun = ball.stun.max(beat);
                        ball.v = geom::scale(ball.v, 0.2);
                        ball.boost = 0.0;
                    }
                    f.ev("po_daze", k as i64, vec![fv(foe[0]), fv(foe[1])]);
                    // the shot is already on its way: no aim, the line snaps straight to them
                    let (u, bo, tgt) = bank(me, foe, [0.0; 2], a - SHOT_R);
                    f.ev(
                        "pc_aim",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(bo[0]),
                            fv(bo[1]),
                            fv(tgt[0]),
                            fv(tgt[1]),
                            iv(2),
                        ],
                    );
                    let p0 = geom::add(me, geom::scale(u, r + 0.1));
                    shoot(
                        f,
                        k,
                        lab,
                        0,
                        1,
                        p0,
                        geom::scale(u, SHOT_SPEED * 1.3),
                        SHOT_R * 1.4,
                        DMG_TOP_SHOT,
                        3,
                    );
                    lab.th = ang(u);
                }
                lab.sp.hold = if hit || front > TOP_REACH {
                    lab.next = t + beat;
                    None
                } else {
                    Some(Hold::Top { t0, ring, c, hit })
                };
            }
            Hold::Frost { t0, burst } => {
                lab.th = turn_to(lab.th, ang(geom::sub(foe, me)), 6.0 * dt);
                out = Some((14, ((t - t0) / (burst - t0)).clamp(0.0, 1.0)));
                if t >= burst {
                    // every rope bursts at once: shards from all round it, each at the enemy
                    let sl = a - 0.08;
                    let start = 8.0 * sl * (ang(geom::scale(foe, -1.0)) / dmath::TAU + 1.0);
                    for i in 0..FROST_SHARDS {
                        let p0 = round_pt(start + 8.0 * sl * i as f64 / FROST_SHARDS as f64, sl);
                        let p0 = geom::add(p0, geom::scale(unit(p0), -0.06));
                        let aim = geom::add(foe, geom::scale(foe_v, 0.25));
                        let u = unit(geom::sub(aim, p0));
                        shoot(
                            f,
                            k,
                            lab,
                            8,
                            1,
                            p0,
                            geom::scale(u, SHARD_SPEED),
                            0.08,
                            DMG_FROST_SHARD,
                            0,
                        );
                    }
                    f.ev("pg_burst", k as i64, vec![iv(FROST_SHARDS)]);
                    lab.sp.hold = None;
                    lab.next = t + beat;
                }
            }
            Hold::Glass {
                t0,
                lock,
                fire,
                mut u,
                mut b,
                mut tgt,
            } => {
                out = Some((15, ((t - t0) / (fire - t0)).clamp(0.0, 1.0)));
                if t < lock {
                    (u, b, tgt) = bank(me, foe, foe_v, a - SHOT_R);
                }
                if fx || (t >= lock && t - dt < lock) {
                    f.ev(
                        "pc_aim",
                        k as i64,
                        vec![
                            fv(me[0]),
                            fv(me[1]),
                            fv(b[0]),
                            fv(b[1]),
                            fv(tgt[0]),
                            fv(tgt[1]),
                            iv(i64::from(t >= lock)),
                        ],
                    );
                }
                lab.th = turn_to(lab.th, ang(u), 12.0 * dt);
                if t >= fire {
                    let p0 = geom::add(me, geom::scale(u, r + 0.1));
                    shoot(
                        f,
                        k,
                        lab,
                        7,
                        0,
                        p0,
                        geom::scale(u, GLASS_SPEED),
                        SHOT_R * 1.6,
                        DMG_GLASS,
                        2,
                    );
                    lab.sp.hold = None;
                    lab.next = t + beat;
                    let b = &mut f.balls[k];
                    b.v = geom::scale(u, -f.rules.v);
                    b.boost = 1.6;
                } else {
                    lab.sp.hold = Some(Hold::Glass {
                        t0,
                        lock,
                        fire,
                        u,
                        b,
                        tgt,
                    });
                }
            }
            Hold::Box {
                t0,
                c,
                mut n,
                mut next,
                brk,
                order,
                out_,
            } => {
                lab.th = turn_to(lab.th, ang(geom::sub(c, me)), 10.0 * dt);
                out = Some((16, ((t - t0) / (brk - t0)).clamp(0.0, 1.0)));
                let inner = BOX_HALF - ro;
                if n == 0 {
                    // the box closes round them at once: four panes of glass
                    lab.sp.panes = [true; 4];
                }
                while n < 4 && t >= next {
                    let s = order[n];
                    // each rising note rings one pane, brighter
                    f.ev(
                        "pg_pane",
                        k as i64,
                        vec![iv(n as i64), iv(s as i64), fv(c[0]), fv(c[1]), fv(BOX_HALF)],
                    );
                    n += 1;
                    next += beat;
                }
                if t >= brk {
                    let inside = !out_ && !held && (0..2).all(|i| (foe[i] - c[i]).abs() < inner + 0.1);
                    if inside && f.damage(k, o, DMG_BOX, "box", foe, 0) {
                        let ball = &mut f.balls[o];
                        ball.stun = ball.stun.max(0.5 * beat);
                    }
                    f.ev(
                        "pg_break",
                        k as i64,
                        vec![fv(c[0]), fv(c[1]), fv(BOX_HALF), iv(i64::from(inside))],
                    );
                    lab.sp.panes = [false; 4];
                    lab.sp.hold = None;
                    lab.next = t + beat;
                } else {
                    lab.sp.hold = Some(Hold::Box {
                        t0,
                        c,
                        n,
                        next,
                        brk,
                        order,
                        out_,
                    });
                }
            }
        }
    }

    // ---- PG3's panes keep it in
    if let Some(Hold::Box { c, out_, .. }) = lab.sp.hold {
        if !out_ && !held {
            let inner = BOX_HALF - ro;
            let ball = &mut f.balls[o];
            let mut knocked = None;
            for s in 0..4 {
                if !lab.sp.panes[s] {
                    continue;
                }
                let (ax, sg) = side_axis(s);
                if sg * (ball.p[ax] - c[ax]) > inner {
                    ball.p[ax] = c[ax] + sg * inner;
                    if sg * ball.v[ax] > 0.0 {
                        ball.v[ax] = -ball.v[ax];
                        knocked = Some((s, ball.p));
                    }
                }
            }
            if let Some((s, p)) = knocked {
                if t - lab.sp.t_knock > 0.12 {
                    lab.sp.t_knock = t;
                    f.ev("pg_knock", k as i64, vec![iv(s as i64), fv(p[0]), fv(p[1])]);
                }
            }
        }
    }
    out
}

/// Every bank shot from `me`, one per rope that has one, shortest first: (aim, bounce point, where it meets them).
fn banks(me: V2, foe: V2, fv_: V2, lim: f64) -> Vec<(V2, V2, V2)> {
    let mut all: Vec<(f64, V2, V2, V2)> = Vec::new();
    for (ax, sign) in [(0, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)] {
        if let Some(s) = bank_off(me, foe, fv_, lim, ax, sign) {
            all.push(s);
        }
    }
    all.sort_by(|x, y| x.0.total_cmp(&y.0));
    if all.is_empty() {
        let u = unit(geom::sub(foe, me));
        return vec![(u, me, foe)];
    }
    all.into_iter().map(|s| (s.1, s.2, s.3)).collect()
}
