//! The cow: one, always the same, with a bell. The saucer has it half stolen when the bell rings for the fight, and has
//! to let it go because the enemy is there. From then on it stands in the ring and chews. A push makes it skid; a hard
//! one tips it on its back, and it slides like a curling stone and takes the enemy with it ([`Doing::Slides`]). It goes
//! up in the light with whoever stands beside it, and lands on top ([`Doing::Falls`]).

use super::{D, Fight, Mode, U, at, clamp, dice, fv, inside, iv, lerp, lim, mix, strike};
use crate::fight::radius;
use crate::geom::{self, V2};
use bf_core::dmath;

/// How high it hangs in the light by itself, and just before it is slung.
pub const STOLEN: f64 = 1.5;
pub const SLUNG: f64 = 0.35;
/// Its radius.
pub const R: f64 = 0.52;
/// How near the ring's middle it must stand to go up with the enemy.
const JOINS: f64 = 1.7;
/// How fast it stops on its feet and on its back, in units a second a second.
const FEET: f64 = 9.0;
const BACK: f64 = 4.2;
/// Faster than this it tips over, and faster than this on its back it hurts.
const TIPS: f64 = 4.0;
const HURTS: f64 = 3.0;
/// How fast it is slung.
const SLING: f64 = 13.5;
/// Beats until it is on its feet again.
const UP_AGAIN: f64 = 2.0;
/// Damage: landing on the enemy, and sliding into it.
const DMG_ON_TOP: f64 = 1.5 * super::TUNE;
const DMG_SLIDE: f64 = 2.6 * super::TUNE;

/// What it is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Doing {
    /// It stands and chews (and skids when it is shoved).
    #[default]
    Stands,
    /// On its back, since when; whether it has hurt somebody on this slide.
    Slides(f64, bool),
    /// In the light: since when, from where, how high it was.
    Hangs(f64, V2, f64),
    /// It falls: since when, until when, from how high, and whether onto the enemy.
    Falls(f64, f64, f64, bool),
    /// Out of the ring: in the hatch, or with the mother.
    Away,
    /// A special moves it.
    Led,
}

impl Doing {
    /// For the picture.
    pub fn code(&self) -> i64 {
        match self {
            Doing::Stands => 0,
            Doing::Slides(..) => 1,
            Doing::Hangs(..) => 2,
            Doing::Falls(..) => 3,
            Doing::Away => 4,
            Doing::Led => 5,
        }
    }
}

/// The cow.
#[derive(Clone, Debug, Default)]
pub struct Cow {
    pub p: V2,
    pub v: V2,
    pub h: f64,
    pub doing: Doing,
}

impl Cow {
    /// At the bell: in the light.
    pub fn stolen(p: V2, t: f64) -> Cow {
        Cow {
            p,
            v: [0.0, 0.0],
            h: STOLEN,
            doing: Doing::Hangs(t - 10.0, p, STOLEN),
        }
    }

    /// Whether it can be taken up now.
    pub fn up_for_it(&self) -> bool {
        matches!(self.doing, Doing::Stands | Doing::Slides(..))
    }

    /// Whether the light at `ring` lifts it too (or already has it).
    pub fn joins(&self, ring: V2) -> bool {
        matches!(self.doing, Doing::Hangs(..)) || self.up_for_it() && geom::norm(geom::sub(self.p, ring)) < JOINS
    }

    /// Whether it stands under the saucer at `me`.
    pub fn under(&self, me: V2) -> bool {
        self.up_for_it() && geom::norm(geom::sub(self.p, geom::add(me, geom::scale(D, super::BEHIND)))) < 0.7
    }
}

/// The light has it.
pub fn lift(f: &mut Fight, k: usize) {
    let t = f.t;
    let c = &mut f.brain.timpani[k].cow;
    if !c.up_for_it() {
        return;
    }
    c.doing = Doing::Hangs(t, c.p, c.h);
    c.v = [0.0, 0.0];
    let p = c.p;
    f.ev("tk_moo", k as i64, vec![fv(p[0]), fv(p[1])]);
}

/// The light lets it go: it drops where it is.
pub fn let_go(f: &mut Fight, k: usize) {
    let t = f.t;
    let c = &mut f.brain.timpani[k].cow;
    if matches!(c.doing, Doing::Hangs(..)) {
        c.doing = Doing::Falls(t, t + 0.12 + 0.07 * c.h, c.h, false);
    }
}

/// The enemy has landed: half a beat later the cow lands on it.
pub fn on_top(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    let c = &mut f.brain.timpani[k].cow;
    if matches!(c.doing, Doing::Hangs(..)) {
        c.doing = Doing::Falls(t, t + 0.5 * beat, c.h.max(1.2), true);
    }
}

/// It comes back into the ring after a special that was broken off.
pub fn back(f: &mut Fight, k: usize) {
    let t = f.t;
    let l = lim(f, k);
    let c = &mut f.brain.timpani[k].cow;
    if !c.up_for_it() {
        c.p = inside(c.p, l);
        c.doing = Doing::Falls(t, t + 0.12 + 0.07 * c.h, c.h, false);
    }
}

/// The saucer slings it at the enemy.
pub fn sling(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let c = f.brain.timpani[k].cow.p;
    if !matches!(f.brain.timpani[k].cow.doing, Doing::Hangs(..)) {
        super::light(f, k, false);
        return;
    }
    super::light(f, k, false);
    let far = geom::norm(geom::sub(f.balls[o].p, c));
    let ahead = super::super::lead(f, c, o, (far / SLING).min(0.4));
    let to = geom::sub(geom::add(f.balls[o].p, ahead), c);
    let u = if geom::norm(to) > 0.05 { super::unit(to) } else { U };
    let t = f.t;
    let c = &mut f.brain.timpani[k].cow;
    c.v = geom::scale(u, SLING);
    c.h = 0.0;
    c.doing = Doing::Slides(t, false);
    let p = c.p;
    f.ev("tk_sling", k as i64, vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1])]);
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let l = (f.rules.a - R).max(0.1);
    let mut c = std::mem::take(&mut f.brain.timpani[k].cow);
    let foe = f.balls[o].p;
    let foe_h = f.brain.timpani[k].foe_h;
    let mut moo = None;
    let mut thud = None;
    let mut skid = false;
    match c.doing {
        Doing::Stands | Doing::Slides(..) => {
            let mut fast = geom::norm(c.v);
            let brake = if c.doing == Doing::Stands { FEET } else { BACK };
            let slower = (fast - brake * dt).max(0.0);
            if fast > 1e-9 {
                c.v = geom::scale(c.v, slower / fast);
            }
            fast = slower;
            c.p = geom::add(c.p, geom::scale(c.v, dt));
            c.h = 0.0;
            for ax in 0..2 {
                if c.p[ax].abs() > l {
                    c.p[ax] = l.copysign(c.p[ax]);
                    c.v[ax] *= -0.55;
                }
            }
            // whoever runs into it
            let d = geom::sub(c.p, foe);
            let dist = geom::norm(d);
            let touch = R + radius(f, o);
            if dist < touch && foe_h < 0.5 && f.brain.timpani[k].pin.is_none() && !super::driven(f, o) {
                let n = if dist > 1e-6 { geom::div(d, dist) } else { U };
                let b = &f.balls[o];
                let theirs = geom::dot(b.v, n);
                let mine = geom::dot(c.v, n);
                if let Doing::Slides(t0, false) = c.doing
                    && mine < -0.1
                    && fast > HURTS
                {
                    c.doing = Doing::Slides(t0, true);
                    skid = true;
                    // it bounces off whom it hits
                    c.v = geom::sub(c.v, geom::scale(n, 1.6 * mine));
                } else if theirs > mine {
                    let push = theirs - mine;
                    c.v = geom::add(c.v, geom::scale(n, 1.15 * push));
                    if geom::norm(c.v) > TIPS && c.doing == Doing::Stands {
                        c.doing = Doing::Slides(t, true);
                        moo = Some(c.p);
                    }
                }
                c.p = inside(geom::add(foe, geom::scale(n, touch)), l);
            }
            if let Doing::Slides(t0, _) = c.doing
                && t > t0 + UP_AGAIN * beat
                && geom::norm(c.v) < 0.4
            {
                c.doing = Doing::Stands;
            }
        }
        Doing::Hangs(t0, from, h0) => {
            let u = clamp((t - t0) / 0.3, 0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let me = f.balls[k].p;
            let mode = f.brain.timpani[k].mode;
            let bob = 0.08 * dmath::sin(5.0 * t);
            let (to, h) = match mode {
                // beside the enemy, a head higher
                Mode::Lift(_) => (geom::add(foe, at(0.62, -0.25)), foe_h + 0.55),
                Mode::Fetch => (geom::add(me, geom::scale(D, super::BEHIND)), SLUNG),
                _ => (geom::add(me, geom::scale(D, super::BEHIND)), STOLEN),
            };
            c.p = mix(from, inside(to, l), e);
            c.h = (lerp(h0, h + bob, e)).max(0.0);
        }
        Doing::Falls(t0, t1, h0, on) => {
            let u = clamp((t - t0) / (t1 - t0).max(1e-6), 0.0, 1.0);
            if on {
                let to = inside(foe, l);
                c.p = mix(c.p, to, clamp(14.0 * dt, 0.0, 1.0));
            }
            // (a hop up first, so that it is seen to come down)
            c.h = h0 * (1.0 - u * u) + if on { 0.9 * u * (1.0 - u) } else { 0.0 };
            if u >= 1.0 {
                c.h = 0.0;
                let hit = on && geom::norm(geom::sub(foe, c.p)) < 1.2 && !f.balls[o].carried;
                thud = Some((c.p, hit));
                if hit {
                    let a = f.rng.uniform(0.0, dmath::TAU);
                    c.v = geom::scale([dmath::cos(a), dmath::sin(a)], 4.5);
                    c.doing = Doing::Slides(t, true);
                } else {
                    c.doing = Doing::Stands;
                    c.v = [0.0, 0.0];
                }
            }
        }
        Doing::Away | Doing::Led => {}
    }
    f.brain.timpani[k].cow = c;
    if let Some(p) = moo {
        f.ev("tk_moo", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if skid && f.winner.is_none() {
        let p = f.brain.timpani[k].cow.p;
        let way = geom::sub(foe, p);
        f.ev("tk_skid", k as i64, vec![fv(p[0]), fv(p[1])]);
        if strike(f, k, DMG_SLIDE, "cowslide", p) && super::free(f, o) {
            f.knock(o, way, 0.6);
            let b = &mut f.balls[o];
            b.boost = b.boost.max(1.3);
        }
    }
    if let Some((p, hit)) = thud {
        f.ev("tk_thud", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hit))]);
        if hit && f.winner.is_none() {
            let dmg = dice(f, DMG_ON_TOP);
            f.damage(k, o, dmg, "cowdrop", p, 0);
        }
    }
}

/// A special puts the cow at `p`, `h` high.
pub(super) fn led(f: &mut Fight, k: usize, p: V2, h: f64) {
    let c = &mut f.brain.timpani[k].cow;
    c.p = p;
    c.h = h;
    c.v = [0.0, 0.0];
    c.doing = Doing::Led;
}

/// A special takes it out of the ring.
pub(super) fn away(f: &mut Fight, k: usize) {
    let c = &mut f.brain.timpani[k].cow;
    c.v = [0.0, 0.0];
    c.doing = Doing::Away;
}

/// It stands at `p` again.
pub(super) fn stand(f: &mut Fight, k: usize, p: V2, v: V2) {
    let l = (f.rules.a - R).max(0.1);
    let c = &mut f.brain.timpani[k].cow;
    c.p = inside(p, l);
    c.h = 0.0;
    c.v = v;
    c.doing = Doing::Stands;
}
