//! Its low special, JUST PAINT, sixteen beats: a canvas on an easel comes down at one of the two far ropes (0), and with
//! three strokes it paints a tunnel (1), its darkness (2) and rails that run out across the ring floor (3). Then it is
//! behind the enemy, and the brush swats it at the tunnel: SMACK (5). It is flat on it: it is just paint. A beat in which
//! nobody moves; then it slides down and rolls out of the way. The artist lifts its beret (7) and walks in ([`IN`]).
//! Silence. A yellow dot ([`DOT`]); it grows; the rails bend after the enemy, and lock ([`LOCK`]). Then a real train comes
//! out ([`TRAIN`]), right across the ring, stops at the far ropes, and backs into its canvas again, over whoever has got out
//! of its way. The canvas falls on its face ([`FALLS`]), and there is the artist.
//!
//! Every hit on it counts half until it is in the tunnel, and in there nothing can hit it ([`super::gone`]).
//!
//! The rails run from the canvas ([`Train::x_at`]): `s` is how far a place is from the canvas's rope, `x` how far along that
//! rope from its middle.
//!
//! Events: `tbc_start` (when, the beat, the rope's axis, where the tunnel is along it, half the ring's width); `tbc_stroke` (which of the three);
//! `tbc_swat` (x, y, 1 if it hit); `tbc_smack` (x, y); `tbc_in` (when it is in the tunnel); `tbc_rail` (where the rails lead:
//! x, s; 30 a second while they bend); `tbc_lock` (x, s); `tbc_out` (when the train comes, when it is at the far ropes);
//! `tbc_nose` (how far its nose has got; 30 a second); `tbc_hit` (x, y, 1 on its way back); `tbc_back` (when, until when);
//! `tbc_fall`; `tbc_end`. Hits: `swat`, `smack`, `train`, `rope_slam`.

use bf_core::dmath::{self, PI};

use super::{
    Mode, State, V2, bv, carry_me, clamp, free, fv, gripped, inside, iv, lerp, mix, on_beat, reach_for, release,
    set_down, smooth, soft_blow, sway, take, unit,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start: the easel stands; the three strokes; it is behind the enemy; the swat; SMACK; the enemy is down;
/// the artist is before the tunnel, and in it.
pub const STANDS: f64 = 0.6;
pub const STROKES: [f64; 3] = [1.0, 2.0, 3.0];
const BEHIND: f64 = 4.2;
pub const SWAT: f64 = 4.5;
pub const SMACK: f64 = 5.0;
/// (it sticks to the canvas until then)
pub const STILL: f64 = 6.0;
pub const DOWN: f64 = 6.45;
/// It has rolled clear of the tunnel.
const CLEAR: f64 = 7.1;
pub const BEFORE: f64 = 7.0;
/// The beret is on again, and in it goes.
pub const GOES: f64 = 7.75;
pub const IN: f64 = 8.5;
/// The dot appears; the rails begin to bend, and lock; the train comes, is at the far ropes, backs, is gone; the canvas
/// falls; it is over.
pub const DOT: f64 = 9.5;
pub const LOCK: f64 = 11.5;
pub const TRAIN: f64 = 12.0;
pub const FAR_ROPES: f64 = 13.0;
pub const BACKS: f64 = 13.6;
pub const BACK: f64 = 14.75;
pub const FALLS: f64 = 15.0;
const END: f64 = 15.7;
/// How far along the rope the tunnel can be from its middle.
const OFF_MIDDLE: f64 = 1.05;
/// How fast the rails bend (ring units a second along the rope).
const BENDS: f64 = 4.6;
/// Half the train's width, and its length.
pub const HALF: f64 = 0.52;
pub const LONG: f64 = 3.1;
/// How high on the canvas the enemy sticks.
const HIGH: f64 = 1.25;

const DMG_SWAT: f64 = 2.5;
const DMG_SMACK: f64 = 4.0;
const DMG_TRAIN: f64 = 14.0;
const DMG_END: f64 = 4.0;
const DMG_BACK: f64 = 8.0;

/// A JUST PAINT under way.
#[derive(Clone, Copy, Debug)]
pub struct Train {
    t0: f64,
    /// The axis of the canvas's rope (its ring coordinate is `-a`), and where the tunnel is along it.
    ax: usize,
    x: f64,
    /// Where the artist was when it began, and when it went after the enemy; where it swats from.
    was: V2,
    from: Option<V2>,
    post: V2,
    strokes: usize,
    swatted: bool,
    /// The enemy flies at the canvas from here.
    fly: Option<V2>,
    smacked: bool,
    own: Option<V2>,
    /// Where the rails lead.
    to_x: f64,
    to_s: f64,
    locked: bool,
    out: bool,
    backs: bool,
    fell: bool,
    /// The enemy is on the train's nose; it has been hit; it has been hit on the way back.
    on_nose: bool,
    hit: bool,
    t_tell: f64,
}

impl Train {
    /// The place `s` from the canvas's rope and `x` along it, in the ring frame.
    fn at(&self, a: f64, s: f64, x: f64) -> V2 {
        let mut p = [0.0; 2];
        p[self.ax] = s - a;
        p[1 - self.ax] = x;
        p
    }

    /// Whether the train is still to come, or on its way.
    pub(super) fn comes(&self, f: &Fight) -> bool {
        f.t < self.t0 + FAR_ROPES * f.rules.beat
    }

    /// The side of the canvas on which the artist waits: off to the side for the camera, if there is room.
    fn side(&self) -> f64 {
        if self.x > -0.4 { -1.0 } else { 1.0 }
    }

    /// Where the rails are along the rope, `s` from it.
    fn x_at(&self, s: f64) -> f64 {
        rails(self.x, self.to_x, self.to_s, s)
    }
}

/// Where rails that come out of a tunnel at `x` and lead to `to_x`, `to_s` away, are along the rope, `s` from it.
pub fn rails(x: f64, to_x: f64, to_s: f64, s: f64) -> f64 {
    mix(x, to_x, smooth(s / to_s.max(0.5)))
}

/// How far the train's nose is out, `b` beats after the start, in a ring `2 a` across.
pub fn nose(b: f64, a: f64) -> f64 {
    let far = 2.0 * a - 0.75;
    if b < TRAIN {
        -0.6
    } else if b < FAR_ROPES {
        let u = (b - TRAIN) / (FAR_ROPES - TRAIN);
        -0.6 + (far + 0.6) * u * (1.25 - 0.25 * u)
    } else if b < BACKS {
        far
    } else {
        let u = clamp((b - BACKS) / (BACK - BACKS), 0.0, 1.0);
        mix(far, -0.6, u * u * (1.6 - 0.6 * u))
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    // away from where its name will be
    let ax = 1 - k;
    let foe = f.balls[1 - k].p;
    let x = clamp(foe[1 - ax], -OFF_MIDDLE, OFF_MIDDLE);
    let was = f.balls[k].p;
    let s = &mut f.brain.trombone[k];
    s.train = Some(Train {
        t0: t,
        ax,
        x,
        was,
        from: None,
        post: was,
        strokes: 0,
        swatted: false,
        fly: None,
        smacked: false,
        own: None,
        to_x: x,
        to_s: 3.0,
        locked: false,
        out: false,
        backs: false,
        fell: false,
        on_nose: false,
        hit: false,
        t_tell: 0.0,
    });
    s.dip = Some(4);
    carry_me(f, k, was);
    let a = f.rules.a;
    f.ev(
        "tbc_start",
        k as i64,
        vec![fv(t), fv(beat), iv(ax as i64), fv(x), fv(a)],
    );
}

/// What is left of a hit on it while it works.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    if f.brain.trombone[k].train.is_some() { 0.5 } else { 1.0 }
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    set_down(f, k);
    let s: &mut State = &mut f.brain.trombone[k];
    s.train = None;
    s.dip = None;
    s.mode = Mode::Pose { t1: t + 0.5 * beat };
    s.t_free = t + beat;
    f.ev("tbc_end", k as i64, vec![]);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat, dt, a) = (f.t, f.rules.beat, f.rules.dt, f.rules.a);
    let Some(mut c) = f.brain.trombone[k].train else {
        return;
    };
    let b = (t - c.t0) / beat;
    let (lim, lim_foe) = (a - radius(f, k), a - radius(f, o));
    if f.brain.trombone[k].foe.is_some() && gripped(f, o) {
        let p = f.balls[o].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
        c.fly = None;
        c.on_nose = false;
    }
    let foe = f.balls[o].p;
    let wall = c.at(a, 0.4, c.x);

    // ------------------------------------------------ the artist
    if b < STROKES[2] + 0.25 {
        // beside the canvas, a stroke a beat
        let side = if c.x > 0.0 { -1.0 } else { 1.0 };
        let post = inside(c.at(a, 1.75, c.x + 0.95 * side), lim);
        let u = clamp(b / 0.85, 0.0, 1.0);
        let far = geom::norm(geom::sub(post, c.was));
        f.brain.trombone[k].me_z = if far > 0.4 { 0.9 * dmath::sin(PI * u) } else { 0.0 };
        carry_me(f, k, lerp(c.was, post, smooth(u)));
        // the bristles: over the arch from foot to foot, up and down in it, out along the floor
        let n = clamp(b - 0.35, 0.0, 2.9);
        let (i, v) = (n.floor(), n - n.floor());
        let at = if i < 1.0 {
            c.at(a, 0.35, c.x + 0.85 * dmath::cos(PI * v) * side)
        } else if i < 2.0 {
            c.at(a, 0.35, c.x + 0.45 * dmath::sin(4.0 * PI * v))
        } else {
            c.at(a, 0.4 + 2.2 * smooth(v / 0.75), c.x)
        };
        reach_for(f, k, at, 2.6);
        while c.strokes < 3 && b + 1e-9 >= STROKES[c.strokes] {
            f.ev("tbc_stroke", k as i64, vec![iv(c.strokes as i64)]);
            c.strokes += 1;
        }
    } else if b < SWAT + 0.3 {
        // behind the enemy, wherever that is
        let from = *c.from.get_or_insert(f.balls[k].p);
        if b < BEHIND {
            let out = unit(geom::sub(foe, wall));
            let mut post = inside(geom::add(foe, geom::scale(out, 1.5)), lim);
            if geom::norm(geom::sub(post, foe)) < 1.15 {
                // the ropes are behind it: from the side then, the one toward the middle
                let w = super::perp(out);
                let w = if geom::dot(w, foe) > 0.0 {
                    geom::scale(w, -1.0)
                } else {
                    w
                };
                post = inside(geom::add(foe, geom::scale(w, 1.5)), lim);
            }
            c.post = post;
        }
        let v = clamp((b - STROKES[2] - 0.25) / (BEHIND - STROKES[2] - 0.25), 0.0, 1.0);
        f.brain.trombone[k].me_z = 1.1 * dmath::sin(PI * v);
        carry_me(f, k, lerp(from, c.post, smooth(v)));
        // the brush goes back, and comes round
        let me = f.balls[k].p;
        let to = super::angle(geom::sub(foe, me));
        let s = &mut f.brain.trombone[k];
        s.dip = None;
        if b < SWAT {
            let w = clamp((b - SWAT + 0.45) / 0.45, 0.0, 1.0);
            let back = 2.3 * (1.0 - w * w);
            s.th = to - back - 0.45 * w * w;
            s.len = mix(1.2, clamp(geom::norm(geom::sub(foe, me)), 1.1, 2.4), w);
        } else {
            let w = super::settle((b - SWAT) / 0.4);
            s.th += (1.0 - w) * 9.0 * dt;
        }
        if b + 1e-9 >= SWAT && !c.swatted {
            c.swatted = true;
            let near = geom::norm(geom::sub(foe, me)) < 3.0;
            let hit = near && free(f, o) && soft_blow(f, k, foe, DMG_SWAT, "swat");
            f.ev("tbc_swat", k as i64, vec![fv(foe[0]), fv(foe[1]), bv(hit)]);
            if hit {
                c.fly = Some(foe);
                f.balls[o].slow = 0.0;
                take(f, k, foe);
            }
        }
    } else if b < IN {
        // out of the way, to have a look at it with everybody else; then it walks there, lifts its beret, and goes in
        let from = *c.own.get_or_insert(f.balls[k].p);
        let (aside, door) = (inside(c.at(a, 1.5, c.x + 2.0 * c.side()), lim), c.at(a, 1.0, c.x));
        let p = if b < STILL {
            lerp(from, aside, smooth((b - SWAT - 0.3) / (SMACK - SWAT - 0.2)))
        } else if b < GOES {
            lerp(aside, door, smooth((b - STILL) / (BEFORE - STILL)))
        } else {
            lerp(door, c.at(a, 0.15, c.x), smooth((b - GOES) / (IN - GOES)))
        };
        f.brain.trombone[k].me_z = 0.0;
        carry_me(f, k, p);
        let s = &mut f.brain.trombone[k];
        let to = super::angle(c.at(0.0, -1.0, 0.0));
        s.th += geom::wrap(to + PI + 0.5 - s.th) * (1.0 - dmath::exp(-8.0 * dt));
        s.len += (super::REACH - s.len) * (1.0 - dmath::exp(-8.0 * dt));
    } else {
        if !f.brain.trombone[k].gone && !c.fell {
            f.brain.trombone[k].gone = true;
            f.ev("tbc_in", k as i64, vec![fv(c.t0 + IN * beat)]);
        }
        carry_me(f, k, c.at(a, radius(f, k) + 0.05, c.x));
    }

    // ------------------------------------------------ the enemy, against the canvas
    if let Some(from) = c.fly {
        let to = c.at(a, radius(f, o) * 0.75, c.x);
        if b < SMACK {
            let u = clamp((b - SWAT) / (SMACK - SWAT), 0.0, 1.0);
            take(f, k, lerp(from, to, u));
            let s = &mut f.brain.trombone[k];
            s.foe_z = HIGH * u + 0.5 * dmath::sin(PI * u);
            s.does = 2;
        } else {
            if !c.smacked {
                c.smacked = true;
                let dmg = DMG_SMACK * sway(f, k);
                soft_blow(f, k, to, dmg, "smack");
                f.ev("tbc_smack", k as i64, vec![fv(to[0]), fv(to[1])]);
            }
            // it stays there: it is just paint; then it slides, and rolls out of the way
            let out = inside(c.at(a, 2.6, c.x - 0.6 * c.side()), lim_foe);
            let u = clamp((b - DOWN) / (CLEAR - DOWN), 0.0, 1.0);
            take(f, k, lerp(to, out, u * (1.6 - 0.6 * u)));
            let s = &mut f.brain.trombone[k];
            s.does = if b < DOWN { 7 } else { 9 };
            let v = clamp((b - STILL) / (DOWN - STILL), 0.0, 1.0);
            s.foe_z = HIGH * (1.0 - v * v);
            if b >= CLEAR {
                release(f, k, geom::sub(out, to), 0.0);
                c.fly = None;
                // (dizzy)
                let e = &mut f.balls[o];
                e.slow = e.slow.max(1.5 * beat);
                e.slow_mult = 0.3;
            }
        }
    }

    // ------------------------------------------------ the rails, and the train
    if (DOT..LOCK).contains(&b) {
        let u = clamp((b - DOT) / 0.5, 0.0, 1.0);
        let (x, s) = (foe[1 - c.ax], foe[c.ax] + a);
        let go = BENDS * u * dt;
        c.to_x += clamp(x - c.to_x, -go, go);
        c.to_s += clamp(clamp(s, 1.7, 4.6) - c.to_s, -go, go);
        if t >= c.t_tell {
            c.t_tell = t + 1.0 / 30.0 - 1e-9;
            f.ev("tbc_rail", k as i64, vec![fv(c.to_x), fv(c.to_s)]);
        }
    }
    if b + 1e-9 >= LOCK && !c.locked {
        c.locked = true;
        f.ev("tbc_lock", k as i64, vec![fv(c.to_x), fv(c.to_s)]);
        let p0 = c.at(a, 0.0, c.x_at(1.0));
        let to = c.at(a, 2.0 * a, c.to_x);
        super::tells::publish(
            f,
            k,
            super::tells::Shape::Line {
                p0,
                u: unit(geom::sub(to, p0)),
                len: 2.0 * a,
                half: HALF,
            },
            c.t0 + FAR_ROPES * beat,
        );
    }
    if b + 1e-9 >= TRAIN {
        if !c.out {
            c.out = true;
            f.ev(
                "tbc_out",
                k as i64,
                vec![fv(c.t0 + TRAIN * beat), fv(c.t0 + FAR_ROPES * beat)],
            );
        }
        if b + 1e-9 >= BACKS && !c.backs {
            c.backs = true;
            f.ev(
                "tbc_back",
                k as i64,
                vec![fv(c.t0 + BACKS * beat), fv(c.t0 + BACK * beat)],
            );
        }
        let n = nose(b, a);
        if b < BACK && t >= c.t_tell {
            c.t_tell = t + 1.0 / 30.0 - 1e-9;
            f.ev("tbc_nose", k as i64, vec![fv(n)]);
        }
        if c.on_nose {
            let s = (n + radius(f, o) * 0.8).min(a + lim_foe);
            let p = inside(c.at(a, s, c.x_at(s)), lim_foe);
            take(f, k, p);
            f.brain.trombone[k].does = 8;
            if b + 1e-9 >= FAR_ROPES {
                c.on_nose = false;
                // off to the side with more room
                let mut out = c.at(0.0, -0.25, if p[1 - c.ax] > 0.0 { -1.0 } else { 1.0 });
                out = unit(out);
                release(f, k, out, 1.4);
                super::slam(f, k, p, 1, false, DMG_END);
            }
        } else if b < BACK {
            let (s, x) = (foe[c.ax] + a, foe[1 - c.ax]);
            let ro = radius(f, o);
            let in_way = s - ro < n && s + ro > n - LONG && (x - c.x_at(s)).abs() < ro + HALF;
            let forth = b < FAR_ROPES;
            if in_way && !c.hit {
                c.hit = true;
                f.ev("tbc_hit", k as i64, vec![fv(foe[0]), fv(foe[1]), bv(!forth)]);
                let front = s > n - 0.9;
                let hit = if forth {
                    // (whom it catches it takes along to the ropes, alive)
                    let dmg = DMG_TRAIN * sway(f, k);
                    soft_blow(f, k, foe, dmg, "train")
                } else {
                    let dmg = DMG_BACK * sway(f, k) * super::TUNE;
                    f.damage(k, o, dmg, "train", foe, 0)
                };
                if hit && forth && front && free(f, o) {
                    c.on_nose = true;
                    f.balls[o].slow = 0.0;
                    take(f, k, foe);
                } else if hit {
                    let w = c.at(0.0, 0.0, if x >= c.x_at(s) { 1.0 } else { -1.0 });
                    f.knock(o, w, 1.6);
                }
            }
        }
    }
    if b + 1e-9 >= FALLS && !c.fell {
        c.fell = true;
        f.brain.trombone[k].gone = false;
        f.ev("tbc_fall", k as i64, vec![]);
    }
    if b + 1e-9 >= END {
        end(f, k);
        return;
    }
    f.brain.trombone[k].train = Some(c);
}
