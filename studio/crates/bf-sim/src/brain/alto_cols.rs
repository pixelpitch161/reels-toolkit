//! ALTO SAX's low special (its low-HP slot, today ENCORE), try-out AF19, Light columns: Aedan's pick from the last
//! dance variations (AE30). The ring's floor turns into a dance floor of 6 by 6 tiles. On each of eight beats a new
//! pattern lights (checker one way, checker the other, every other row, then the 3 by 3 round them) and every lit
//! tile shoots a column of light straight up: the rise hits them and knocks them toward a dark tile, and a lit tile
//! burns them on every 16th they stay on it. The Alto hops to a dark tile clear of them just before each beat lands.
//! While it hops it is airborne: nothing clashes with it, and this step flies it.
//!
//! It runs when the fight's `lab` rule names `AF19` (or a themed `AF19L` light columns, `AF19R` rainbow, `AF19N`
//! orchid neon, `AF19C` cathedral) beside the standard attack's code; the theme is the picture's only.
//!
//! Events: `af_floor` (its timetable), `af_beat` (a beat's pattern: its lit tiles as a 36-bit mask), `af_rise` (the
//! columns reach full height: whether they hit), `af_burn` (a 16th's burn caught them), `af_hop` (a hop: from, to and
//! when).

use super::{fv, iv};
use crate::brain::{clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100.
const DMG_RISE: f64 = 1.5;
const DMG_BURN: f64 = 0.5;
/// How hard the rise knocks them toward a dark tile.
const KNOCK: f64 = 1.0;
/// Tiles across.
pub const N: i64 = 6;
/// How far from them it lands (units).
const CLEAR: f64 = 1.9;
/// In beats: the floor fades in, then eight patterns, then the floor fades out.
const FLOOR: f64 = 1.0;
const BEATS: i64 = 8;
const END: f64 = FLOOR + BEATS as f64 + 0.5;
/// The hop: it leaves this long before a beat lands and touches down just after.
const HOP_LEAD: f64 = 0.35;
const HOP_LAND: f64 = 0.05;
/// The rise reaches full height this far into the beat.
const RISE: f64 = 0.1;

#[derive(Clone, Debug, Default)]
pub struct Cols {
    pub on: bool,
    /// Fired while another special was up: it starts when that one ends.
    armed: bool,
    t0: f64,
    /// The beat whose pattern is decided (-1: none yet), and whether its rise has been checked.
    b: i64,
    mask: u64,
    risen: bool,
    k16: i64,
    hop: Option<(V2, V2, f64, f64)>,
}

/// This fight's theme for the light columns, if its `lab` rule names it.
pub fn theme(f: &Fight) -> Option<i64> {
    f.rules.lab.iter().find_map(|c| match c.as_str() {
        "AF19" | "AF19L" => Some(0),
        "AF19R" => Some(1),
        "AF19N" => Some(2),
        "AF19C" => Some(3),
        _ => None,
    })
}

/// Whether the try-out takes this special.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    super::on(f, k) && matches!(kind, AbilityKind::Encore) && theme(f).is_some()
}

/// A tile's side, and the centre of tile (i, j) (i along x, j along y).
fn side(a: f64) -> f64 {
    2.0 * a / N as f64
}

fn centre(a: f64, i: i64, j: i64) -> V2 {
    let s = side(a);
    [-a + (i as f64 + 0.5) * s, -a + (j as f64 + 0.5) * s]
}

fn cell(a: f64, p: V2) -> (i64, i64) {
    let s = side(a);
    let c = |x: f64| (((x + a) / s).floor() as i64).clamp(0, N - 1);
    (c(p[0]), c(p[1]))
}

/// Beat `b`'s pattern (0 checker, 1 the other checker, 2 every other row, 3 the 3 by 3 round tile `at`), as a mask
/// with bit `j * N + i` for each lit tile.
pub fn pattern(b: i64, at: (i64, i64)) -> u64 {
    let mut m = 0u64;
    for j in 0..N {
        for i in 0..N {
            let lit = match b.rem_euclid(4) {
                0 => (i + j) % 2 == 0,
                1 => (i + j) % 2 == 1,
                2 => i % 2 == 0,
                _ => (i - at.0).abs() <= 1 && (j - at.1).abs() <= 1,
            };
            if lit {
                m |= 1 << (j * N + i);
            }
        }
    }
    m
}

fn lit(mask: u64, i: i64, j: i64) -> bool {
    (mask >> (j * N + i)) & 1 == 1
}

/// Whether a ball at `p` of radius `r` stands on a lit tile (a tile counts a little past its edge).
fn on_lit(a: f64, mask: u64, p: V2, r: f64) -> bool {
    let h = side(a) / 2.0 + 0.5 * r;
    (0..N).any(|j| {
        (0..N).any(|i| {
            if !lit(mask, i, j) {
                return false;
            }
            let c = centre(a, i, j);
            (p[0] - c[0]).abs() <= h && (p[1] - c[1]).abs() <= h
        })
    })
}

/// The dark tile nearest `p` (other than tile `skip`), scored by `cost`.
fn best_dark(a: f64, mask: u64, skip: Option<(i64, i64)>, cost: impl Fn(V2) -> f64) -> Option<V2> {
    let mut best: Option<(f64, V2)> = None;
    for j in 0..N {
        for i in 0..N {
            if lit(mask, i, j) || skip == Some((i, j)) {
                continue;
            }
            let c = centre(a, i, j);
            let v = cost(c);
            if best.is_none_or(|b| v < b.0) {
                best = Some((v, c));
            }
        }
    }
    best.map(|b| b.1)
}

/// The special fires: the floor turns into tiles (now, or when the special that is up ends). False when this try-out
/// does not take it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let c = &mut f.brain.alto[k].cols;
    if !c.on {
        c.armed = true;
    }
    true
}

fn begin(f: &mut Fight, k: usize, c: &mut Cols) {
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    // on the beat grid, so the 16ths' burns line up with the patterns
    let t0 = ((t / beat) - 0.02).ceil() * beat;
    let theme = theme(f).unwrap_or(0);
    f.ev(
        "af_floor",
        k as i64,
        vec![
            iv(theme),
            fv(t0),
            fv(t0 + FLOOR * beat),
            fv(t0 + (FLOOR + BEATS as f64) * beat),
            fv(t0 + END * beat),
            iv(N),
            fv(a),
        ],
    );
    *c = Cols {
        on: true,
        armed: false,
        t0,
        b: -1,
        mask: 0,
        risen: true,
        k16: -1,
        hop: None,
    };
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = clamp((x - a) / (b - a), 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The light columns' step: lights each beat's pattern, hits and burns, hops it. `busy`: another special is up (an
/// armed start waits for it). Returns where it looks (them), or None when nothing is running.
pub fn step(f: &mut Fight, k: usize, c: &mut Cols, busy: bool) -> Option<V2> {
    if c.armed && !c.on && !busy {
        begin(f, k, c);
    }
    if !c.on {
        return None;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let u = (t - c.t0) / beat;
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != c.k16;
    c.k16 = k16;
    // ---- the next pattern is decided as it leaves for the hop: then it hops to a dark tile clear of them
    let nb = ((u - FLOOR + HOP_LEAD) as i64).min(BEATS - 1);
    if u - FLOOR + HOP_LEAD >= 0.0 && nb > c.b {
        c.b = nb;
        c.risen = false;
        c.mask = pattern(nb, cell(a, foe));
        let tb = c.t0 + (FLOOR + nb as f64) * beat;
        f.ev(
            "af_beat",
            k as i64,
            vec![iv(nb), iv(nb.rem_euclid(4)), iv(c.mask as i64), fv(tb)],
        );
        let me = f.balls[k].p;
        if !f.balls[k].held {
            let to = best_dark(a, c.mask, Some(cell(a, me)), |q| {
                let dq = geom::norm(geom::sub(q, foe));
                geom::norm(geom::sub(q, me)) + if dq < CLEAR { 20.0 + (CLEAR - dq) * 5.0 } else { 0.0 }
            });
            if let Some(to) = to {
                let (h0, h1) = (t, tb + HOP_LAND * beat);
                c.hop = Some((me, to, h0, h1));
                f.balls[k].air = true;
                f.ev(
                    "af_hop",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), fv(to[0]), fv(to[1]), fv(h0), fv(h1)],
                );
            }
        }
    }
    // ---- the hop: it flies, then touches down
    if let Some((from, to, h0, h1)) = c.hop {
        let s = ss(h0, h1, t);
        let p = geom::add(from, geom::scale(geom::sub(to, from), s));
        let b = &mut f.balls[k];
        let d = geom::sub(to, from);
        if geom::norm(d) > 1e-6 {
            b.v = geom::scale(unit(d), f.rules.v);
        }
        b.p = p;
        if t >= h1 {
            b.air = false;
            c.hop = None;
        }
    }
    // ---- the beat: the columns rise (a hit and a knock toward the nearest dark tile), then burn on its 16ths
    if c.b >= 0 {
        let tb = c.t0 + (FLOOR + c.b as f64) * beat;
        let ub = (t - tb) / beat;
        if !c.risen && ub >= RISE {
            c.risen = true;
            let hit = !held && on_lit(a, c.mask, foe, ro) && f.damage(k, o, DMG_RISE, "light column", foe, 0);
            if hit {
                let to = best_dark(a, c.mask, None, |q| geom::norm(geom::sub(q, foe)));
                if let Some(to) = to {
                    let d = geom::sub(to, foe);
                    let dir = if geom::norm(d) > 1e-6 {
                        unit(d)
                    } else {
                        unit(geom::sub(foe, f.balls[k].p))
                    };
                    f.knock(o, dir, KNOCK);
                }
            }
            f.ev(
                "af_rise",
                k as i64,
                vec![iv(c.b), iv(i64::from(hit)), fv(foe[0]), fv(foe[1])],
            );
        }
        if tick
            && (0.2..1.0).contains(&ub)
            && !held
            && on_lit(a, c.mask, foe, ro)
            && f.damage(k, o, DMG_BURN, "light column", foe, 0)
        {
            f.ev("af_burn", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
    }
    if u >= END {
        c.on = false;
        if c.hop.take().is_some() {
            f.balls[k].air = false;
        }
    }
    Some(foe)
}
