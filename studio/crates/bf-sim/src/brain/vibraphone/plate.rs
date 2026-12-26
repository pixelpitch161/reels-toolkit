//! Its level 3 special, VIBE CHECK: a handful of sand, and the ring's floor is an aluminium plate. The Vibraphone hops on
//! to the left corner post and draws a bow along the plate's edge, three strokes, each a lower note, and the sand runs
//! into the plate's real figures, fewer lines the lower the note ([`Figure`]): TARGET, RING, X. At the end of each stroke
//! the plate heaves. On a line nothing moves; off it a ball is thrown up and lands hard. The enemy is wide awake and runs
//! for the nearest line ([`run`]); the band it has to be on shows a shorter while each time ([`SHOWN`]). A crash-test
//! sheep stands off the line every time, so that nobody needs the rule explained. Then the sand writes the verdict.
//!
//! An enemy that hurts the Vibraphone for [`SLIP`] while it bows makes the bow slip: that check is void.
//!
//! Events: `vp_start` (when, the post x, y); `vb_bow` (which stroke, when it starts, when its band shows, when the plate
//! heaves, the sheep x, y, its place before x, y); `vp_heave` (which, 0 thrown up, 1 on a line, 2 off its feet anyway, 3
//! void, x, y, how far off, where it lands x, y); `vp_slip` (which); `vp_verdict` (how many passed); `vp_end`. Hits:
//! `heave`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::{State, TUNE, carry_me, clamp, driven, fv, iv, lerp, release, set_down, smooth, sway, take, unit};
use crate::brain::Want;
use crate::brain::blocks::{MISS, REACTION, View};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beat of the bar it starts on: the third.
pub const START: i64 = 2;
/// Beats from the start: each stroke, each heave, the verdict, the end; and before each heave that its band shows.
pub const BOW: [f64; 3] = [1.5, 3.5, 5.5];
pub const HEAVE: [f64; 3] = [3.0, 5.0, 7.0];
pub const SHOWN: [f64; 3] = [1.5, 1.25, 1.0];
pub const VERDICT: f64 = 10.0;
pub const END: f64 = 12.0;
/// Beats from the start between which it hops on to its post, and from which it hops down again.
const UP: (f64, f64) = (0.5, 1.4);
const DOWN: f64 = 11.0;
/// The post, and where it comes down in the ring.
pub const POST: V2 = [-2.92, 2.92];
const FOOT: V2 = [-1.75, 1.75];
/// How high the post is.
pub const HIGH: f64 = 1.0;
/// A ball whose middle is this near a line stands on it.
pub const SAFE: f64 = 0.35;
/// Damage on the Vibraphone in one check that makes the bow slip.
const SLIP: f64 = 5.0;
/// Beats a thrown ball is in the air.
pub const FALL: f64 = 0.5;
const DMG: [f64; 3] = [4.8, 6.0, 7.2];
/// The pace of an enemy that runs for a line.
const RUN: f64 = 1.45;

/// The figures the sand makes: the lines of a free square plate where nothing moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    /// A circle in a box that stands on its corner, and a quarter circle at every post.
    Target,
    /// One ring along the ropes.
    Ring,
    /// Two lines from rope to rope: an X, as the camera sees them.
    Cross,
}

/// The three strokes' figures.
pub const FIGURES: [Figure; 3] = [Figure::Target, Figure::Ring, Figure::Cross];

impl Figure {
    /// How far `p` is from its nearest line.
    pub fn off(self, p: V2) -> f64 {
        let (x, y) = (p[0].abs(), p[1].abs());
        let r = geom::norm(p);
        match self {
            Figure::Target => {
                let post = geom::norm([3.0 - x, 3.0 - y]);
                (r - 1.03)
                    .abs()
                    .min((post - 1.03).abs())
                    .min((x + y - 3.0).abs() / 1.414)
            }
            Figure::Ring => {
                let a = dmath::atan2(p[1], p[0]);
                (r - (2.43 + 0.115 * dmath::cos(4.0 * a))).abs()
            }
            Figure::Cross => x.min(y),
        }
    }

    /// The place on its lines nearest to `p` that a ball can stand on (its middle at most `lim` from the ring's).
    fn nearest(self, p: V2, lim: f64) -> V2 {
        for step in 0..40 {
            let far = 0.08 * f64::from(step);
            for i in 0..24 {
                let a = TAU * f64::from(i) / 24.0;
                let q = geom::add(p, [far * dmath::cos(a), far * dmath::sin(a)]);
                if q[0].abs() <= lim && q[1].abs() <= lim && self.off(q) < 0.09 {
                    return q;
                }
                if step == 0 {
                    break;
                }
            }
        }
        p
    }
}

/// A ball the plate has thrown up: from where, to where, from when to when, how high.
#[derive(Clone, Copy, Debug)]
struct Thrown {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
    high: f64,
}

/// A VIBE CHECK under way.
#[derive(Clone, Debug)]
pub struct Plate {
    t0: f64,
    from: V2,
    /// Strokes begun, plates heaved, and whether this stroke's bow has slipped.
    bowed: usize,
    heaved: usize,
    slipped: bool,
    /// Damage on the Vibraphone since the stroke began.
    hurt: f64,
    passed: i64,
    told: bool,
    up: Option<Thrown>,
    /// The crash-test sheep's place.
    sheep: V2,
    /// The enemy's plan for this stroke: where it runs, or that it has misread the sand.
    plan: Option<(usize, Option<V2>)>,
}

/// Starts it, on beat [`START`] of the bar.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t = super::on_beat(f, k);
    let from = f.balls[k].p;
    f.brain.vibraphone[k].plate = Some(Plate {
        t0: t,
        from,
        bowed: 0,
        heaved: 0,
        slipped: false,
        hurt: 0.0,
        passed: 0,
        told: false,
        up: None,
        sheep: [0.0, 0.0],
        plan: None,
    });
    f.ev("vp_start", k as i64, vec![fv(t), fv(POST[0]), fv(POST[1])]);
}

/// What the plate does to the enemy.
pub(super) fn foe_does(s: &State) -> Option<(i64, i64)> {
    let p = s.plate.as_ref()?;
    Some((if p.up.is_some() { 6 } else { 0 }, 0))
}

/// The enemy's footwork while the plate sings: after its reaction it runs for the nearest line, unless it has misread
/// the sand ([`MISS`] of the time). `k` is the enemy.
pub(super) fn run(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let o = 1 - k;
    if !super::on(f, o) {
        return None;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.brain.vibraphone[o].plate.as_ref()?;
    let i = p.heaved;
    if i >= FIGURES.len() || p.bowed <= i || p.slipped {
        return None;
    }
    let shows = p.t0 + (HEAVE[i] - SHOWN[i]) * beat;
    if t < shows + REACTION {
        return None;
    }
    let plan = match p.plan {
        Some((j, plan)) if j == i => plan,
        _ => {
            let misread = f.rng.random() < MISS;
            let to = (!misread).then(|| FIGURES[i].nearest(v.me, v.lim));
            if let Some(p) = f.brain.vibraphone[o].plate.as_mut() {
                p.plan = Some((i, to));
            }
            to
        }
    };
    let gap = geom::sub(plan?, v.me);
    let d = geom::norm(gap);
    Some(Want {
        dir: if d > 0.04 { unit(gap) } else { v.u },
        pace: if d > 0.04 { (d / 0.14).min(RUN) } else { 0.0 },
        turn: 1440.0,
        accel: 40.0,
        ropes: true,
    })
}

/// Where the crash-test sheep stands for figure `fig`: off the line, two units from the enemy or more, and as near as
/// that allows to where it is.
fn stand(fig: Figure, was: V2, foe: V2) -> V2 {
    let mut best = (f64::MAX, was);
    for i in 0..23 {
        for j in 0..23 {
            let p = [-2.2 + 0.2 * f64::from(i), -2.2 + 0.2 * f64::from(j)];
            let (off, far) = (fig.off(p), geom::norm(geom::sub(p, foe)));
            // (not under the letters of the verdict, and not behind the Vibraphone's bow)
            let bow = geom::norm(geom::sub(p, POST));
            if off < 0.55 || bow < 1.6 {
                continue;
            }
            let cost = geom::norm(geom::sub(p, was)) + 4.0 * (2.0 - far).max(0.0) - 0.4 * off;
            if cost < best.0 - 1e-12 {
                best = (cost, p);
            }
        }
    }
    best.1
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.vibraphone[k].foe.is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, k, way, 0.0);
    }
    set_down(f, k);
    let s = &mut f.brain.vibraphone[k];
    s.plate = None;
    s.t_free = f.t + 2.0 * f.rules.beat;
    f.ev("vp_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, hurt: f64) {
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.vibraphone[k].plate.clone() else {
        return;
    };
    super::hands_off(f, 1 - k);
    let since = (t - s.t0) / beat;
    if super::torn_off(f, k) || t + 1e-9 >= s.t0 + END * beat {
        end(f, k);
        return;
    }
    if since < UP.0 {
        // (the way up starts where it stands then, not where it stood when the sand flew)
        s.from = f.balls[k].p;
    }
    seat(f, k, &s, since);
    // a stroke begins
    let i = s.bowed;
    if i < BOW.len() && since + 1e-9 >= BOW[i] {
        let was = s.sheep;
        let foe = f.balls[1 - k].p;
        s.sheep = stand(FIGURES[i], if i == 0 { [1.4, -1.4] } else { was }, foe);
        s.bowed += 1;
        s.hurt = 0.0;
        s.slipped = false;
        let at = |b: f64| fv(s.t0 + b * beat);
        let data = vec![
            iv(i as i64),
            at(BOW[i]),
            at(HEAVE[i] - SHOWN[i]),
            at(HEAVE[i]),
            fv(s.sheep[0]),
            fv(s.sheep[1]),
            fv(was[0]),
            fv(was[1]),
        ];
        f.ev("vb_bow", k as i64, data);
    }
    if s.bowed > s.heaved && !s.slipped {
        s.hurt += hurt;
        if s.hurt >= SLIP {
            s.slipped = true;
            f.ev("vp_slip", k as i64, vec![iv(s.heaved as i64)]);
        }
    }
    let i = s.heaved;
    if i < HEAVE.len() && since + 1e-9 >= HEAVE[i] {
        heave(f, k, &mut s, i);
        s.heaved += 1;
    }
    if let Some(u) = s.up {
        let q = clamp((t - u.t0) / (u.t1 - u.t0), 0.0, 1.0);
        f.brain.vibraphone[k].foe_z = u.high * 4.0 * q * (1.0 - q);
        take(f, k, lerp(u.from, u.to, smooth(q)));
        if t + 1e-9 >= u.t1 {
            s.up = None;
            let v = f.balls[1 - k].v;
            release(f, k, v, 0.0);
        }
    }
    if !s.told && since + 1e-9 >= VERDICT {
        s.told = true;
        f.ev("vp_verdict", k as i64, vec![iv(s.passed)]);
    }
    f.brain.vibraphone[k].plate = Some(s);
}

/// The Vibraphone hops on to its post, sits there, and hops down.
fn seat(f: &mut Fight, k: usize, s: &Plate, since: f64) {
    if since < UP.0 || (since < DOWN && f.brain.vibraphone[k].me.is_some_and(|m| m.p == POST)) {
        return;
    }
    let (p, z) = if since < UP.1 {
        let u = (since - UP.0) / (UP.1 - UP.0);
        (
            lerp(s.from, POST, smooth(u)),
            HIGH * smooth(u) + 1.5 * dmath::sin(PI * u),
        )
    } else if since < DOWN {
        (POST, HIGH)
    } else {
        let u = clamp((since - DOWN) / (END - DOWN - 0.1), 0.0, 1.0);
        (
            lerp(POST, FOOT, smooth(u)),
            HIGH * (1.0 - smooth(u)) + 0.9 * dmath::sin(PI * u),
        )
    };
    f.brain.vibraphone[k].me_z = z;
    carry_me(f, k, p);
}

/// The plate heaves for the `i`th time.
fn heave(f: &mut Fight, k: usize, s: &mut Plate, i: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let p = f.balls[o].p;
    let off = FIGURES[i].off(p);
    let rolls = f.balls[o].rolling;
    let up = driven(f, o) && !rolls;
    let mut to = p;
    let how = if s.slipped {
        // (no vibration, nothing passed)
        3
    } else if up {
        s.passed += 1;
        2
    } else if off <= SAFE {
        s.passed += 1;
        1
    } else {
        // half a unit nearer to the line where it lands
        let lim = f.rules.a - radius(f, o);
        let line = FIGURES[i].nearest(p, lim);
        let gap = geom::sub(line, p);
        let d = geom::norm(gap);
        to = if d > 1e-6 {
            geom::add(p, geom::scale(gap, (0.5 / d).min(1.0)))
        } else {
            p
        };
        let dmg = DMG[i] * sway(f);
        f.damage(k, o, dmg * TUNE, "heave", p, 0);
        if !rolls {
            s.up = Some(Thrown {
                from: p,
                to,
                t0: t,
                t1: t + FALL * beat,
                high: 0.55 + 0.5 * clamp(off, 0.0, 1.0),
            });
        }
        0
    };
    f.ev(
        "vp_heave",
        k as i64,
        vec![iv(i as i64), iv(how), fv(p[0]), fv(p[1]), fv(off), fv(to[0]), fv(to[1])],
    );
}
