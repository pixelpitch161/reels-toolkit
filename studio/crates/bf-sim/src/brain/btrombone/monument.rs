//! BASS TROMBONE's level 3 special, MIND THE STEP.: the enemy is put on a monument, and the monument is taken away. The
//! grave opens under the enemy, which turns to marble (it is held: the fight does not move it and nothing clashes with
//! it), and is drawn to a spot with room to both sides ([`spot`]); on beat [`RISE`] stone drums shoot up under it and
//! carry it up. Then the ball shoots through the bottom drum across the screen, from one side to the other and back
//! ([`SHOT`]), and each time the tower drops a floor. It leans back for a beat, and on beat [`LAST`] goes through
//! everything that is left. For a moment the enemy hangs there, over nothing; on beat [`DROP`] it finds the floor.
//!
//! The drums that are knocked out are bodies ([`Drum`]): they slide off at an angle, come back off the ropes, hurt the
//! enemy once the tower is gone, bump the ball too (PARDON.), and crumble after [`DRUM_LIFE`] beats, or when more than
//! [`LOOSE`] of them lie about. Heights are the picture's.
//!
//! Anything else that takes hold of the enemy, or of the ball, breaks it: the enemy is let go where it is and the drums
//! still standing sink.
//!
//! Events: `gs_mon` (which telling, how many drums, the start, the beat, where the enemy stood x, y, the tower x, y, the
//! side the ball starts from (-1 left, 1 right)); `gs_shot` (which, 1 to the right or -1 to the left, x, y, drums left);
//! `gs_drum` (which drum, x, y, velocity x, y: knocked out, or its new way after a rope or a body, then 0 knocked out 1
//! rope 2 enemy 3 ball); `gs_crumble` (which drum, x, y); `gs_last` (x, y, way x, y, drums that burst); `gs_splat` (x,
//! y, way x, y, 1 if it hurt); `gs_mbreak`; `gs_mdone`. Hits: `floor`, `monument`, `drum`.

use bf_core::dmath;
use bf_core::event::Value;

use super::{D, TUNE, U, clamp, free, fv, held, iv, reachable, unit};
use crate::fight::{Fight, radius, rewinding};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 2.
pub const NAME: &str = "MIND THE STEP.";
/// Beats from the start to the drums' rise, the shots, the last one, and the enemy's landing, which ends it.
pub const RISE: f64 = 1.0;
pub const SHOTS: usize = 4;
pub const SHOT: [f64; SHOTS] = [2.0, 3.0, 4.0, 4.5];
pub const LAST: f64 = 6.0;
pub const DROP: f64 = 7.0;
/// Beats before and after its beat that a shot leaves one side and reaches the other.
pub const RUN: f64 = 0.25;
/// The drums: a tower's, the first time and later; a drum's radius.
const DRUMS: [usize; 2] = [5, 6];
pub const DRUM_R: f64 = 0.72;
/// How far to each side of the tower the ball stands, at least and at most.
const SIDE: (f64, f64) = (1.75, 2.6);
/// Room it keeps the tower from the ring's near and far corners, along the camera's way.
const DEEP: (f64, f64) = (-0.9, 1.2);
/// A loose drum: its speed when it is shot out, how it slows, what a rope gives back, beats it lives, and how many may
/// lie about.
const DRUM_V: f64 = 7.5;
pub const FRICTION: f64 = 1.3;
const ROPE: f64 = 0.72;
pub const DRUM_LIFE: f64 = 5.0;
pub const LOOSE: usize = 3;
/// How far to the side of the shot's own way each drum leaves, down the screen above zero (radians): a fan.
const SKEW: [f64; SHOTS] = [0.6, -0.6, 0.2, -0.95];
/// Damage: a floor's drop, the last shot, a drum's touch; what a drum does to its own fighter; the knocks.
const DMG_FLOOR: f64 = 1.8;
const DMG_LAST: f64 = 16.7;
const DMG_DRUM: f64 = 2.2;
const DMG_OWN: f64 = 1.0;
const KNOCK_LAST: f64 = 1.2;
const KNOCK_DRUM: f64 = 0.6;
/// Seconds of daze the enemy is given each step it stands up there.
const DAZE: f64 = 0.05;

/// A MIND THE STEP. under way.
#[derive(Clone, Debug)]
pub struct Monument {
    t0: f64,
    beat: f64,
    /// Where the enemy stood, the tower, and where the ball stood.
    from: V2,
    at: V2,
    me: V2,
    /// The side the ball starts from (-1 left, 1 right) and how far from the tower it stands there and opposite.
    side: f64,
    reach: [f64; 2],
    drums: usize,
    shots: usize,
    /// Whether the last shot has been.
    burst: bool,
}

/// A drum on the loose.
#[derive(Clone, Debug)]
pub struct Drum {
    id: usize,
    p: V2,
    v: V2,
    t0: f64,
    /// How often it has hurt the enemy, and when it last touched either.
    hurt: usize,
    t_touch: f64,
}

/// Where the tower goes for an enemy at `foe` in a ring `a` wide: as near as leaves the ball [`SIDE`] to both sides of
/// it, and off the near and far corners.
pub fn spot(foe: V2, a: f64) -> V2 {
    let far = std::f64::consts::SQRT_2 * (a - 0.62);
    let k = a / 3.0;
    let d = clamp(geom::dot(foe, D), DEEP.0 * k, DEEP.1 * k);
    let w = (far - d.abs() - SIDE.0 * k).max(0.0);
    let u = clamp(geom::dot(foe, U), -w, w);
    geom::add(geom::scale(U, u), geom::scale(D, d))
}

/// How far the ball can stand to the side `s` (-1 left, 1 right) of a tower at `at`.
fn room(at: V2, s: f64, a: f64) -> f64 {
    let far = std::f64::consts::SQRT_2 * (a - 0.62);
    let (u, d) = (geom::dot(at, U), geom::dot(at, D));
    clamp(far - d.abs() - s * u, 0.6, SIDE.1)
}

/// Starts one: the enemy is taken hold of.
pub(super) fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let at = spot(foe, a);
    let side = if geom::dot(geom::sub(me, at), U) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let s = &mut f.brain.btrombone[k];
    let telling = s.told[1];
    s.told[1] += 1;
    let drums = DRUMS[telling.min(1)];
    s.monument = Some(Monument {
        t0: t,
        beat,
        from: foe,
        at,
        me,
        side,
        reach: [room(at, -1.0, a), room(at, 1.0, a)],
        drums,
        shots: 0,
        burst: false,
    });
    let ball = &mut f.balls[o];
    ball.held = true;
    ball.v = geom::scale(U, 1e-3);
    f.balls[k].air = true;
    f.ev(
        "gs_mon",
        k as i64,
        vec![
            iv(telling as i64),
            iv(drums as i64),
            fv(t),
            fv(beat),
            fv(foe[0]),
            fv(foe[1]),
            fv(at[0]),
            fv(at[1]),
            fv(side),
        ],
    );
}

fn ease(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

impl Monument {
    /// Where the ball stands on side `s` (-1 left, 1 right).
    fn post(&self, s: f64) -> V2 {
        let r = self.reach[usize::from(s > 0.0)];
        geom::add(self.at, geom::scale(U, s * r))
    }

    /// Where the ball is `b` beats after the start: on its way to its side, waiting there, or shooting across.
    fn ball(&self, b: f64) -> V2 {
        let lead = SHOT[0] - RUN;
        if b < lead {
            return geom::add(
                self.me,
                geom::scale(geom::sub(self.post(self.side), self.me), ease(b / (lead - 0.25))),
            );
        }
        let mut s = self.side;
        for at in SHOT.iter().copied().chain([LAST]) {
            if b < at - RUN {
                break;
            }
            let u = (b - (at - RUN)) / (2.0 * RUN);
            if u < 1.0 {
                let (p, q) = (self.post(s), self.post(-s));
                return geom::add(p, geom::scale(geom::sub(q, p), clamp(u, 0.0, 1.0)));
            }
            s = -s;
        }
        // leaning back before the last one: a little further into the ropes
        let p = self.post(s);
        let last = SHOT[SHOTS - 1] + RUN;
        if b > last && b < LAST - RUN {
            let u = (b - last) / (LAST - RUN - last);
            let back = 0.3 * dmath::sin(dmath::PI * clamp(u, 0.0, 1.0));
            return geom::add(p, geom::scale(U, s * back));
        }
        p
    }
}

/// Lets the enemy and the ball go.
fn release(f: &mut Fight, k: usize, way: V2) {
    let v = f.rules.v;
    let o = 1 - k;
    let b = &mut f.balls[o];
    b.held = false;
    b.v = geom::scale(unit(way), v);
    let b = &mut f.balls[k];
    b.air = false;
    b.boost = 0.0;
}

/// Its step, and its loose drums'.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    drums(f, k, dt);
    let Some(mut m) = f.brain.btrombone[k].monument.take() else {
        return;
    };
    let o = 1 - k;
    let t = f.t;
    if f.winner.is_some() {
        return;
    }
    let foe = &f.balls[o];
    let taken = foe.grabbed
        || foe.pinned
        || foe.smashed > 0.0
        || foe.swan.is_some()
        || foe.dive.is_some()
        || foe.strut.is_some()
        || !foe.held
        || rewinding(f, o);
    if taken || held(f, k) || crate::fight::stunned(f, k) {
        release(f, k, U);
        f.ev("gs_mbreak", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.btrombone[k].steady = Some(0.0);
    let b = (t + 1e-9 - m.t0) / m.beat;
    f.balls[k].p = m.ball(b);
    if b < DROP {
        // the enemy, a statue, slides to the tower's spot and stands there
        let u = ease(b / RISE);
        let ball = &mut f.balls[o];
        ball.p = geom::add(m.from, geom::scale(geom::sub(m.at, m.from), u));
        ball.stun = ball.stun.max(DAZE);
    }
    while m.shots < SHOTS && b >= SHOT[m.shots] {
        let i = m.shots;
        m.shots += 1;
        // it goes from its side to the other: the even ones away from the side it began on
        let s = if i % 2 == 0 { -m.side } else { m.side };
        let left = m.drums - m.shots;
        f.ev(
            "gs_shot",
            k as i64,
            vec![iv(i as i64), fv(s), fv(m.at[0]), fv(m.at[1]), iv(left as i64)],
        );
        knock_out(f, k, &m, i, s);
        f.damage(k, o, DMG_FLOOR * TUNE, "floor", m.at, i as i64);
        if f.winner.is_some() {
            release(f, k, U);
            return;
        }
    }
    let way = geom::scale(U, if SHOTS.is_multiple_of(2) { -m.side } else { m.side });
    if b >= LAST && !m.burst {
        m.burst = true;
        let left = m.drums - m.shots;
        f.ev(
            "gs_last",
            k as i64,
            vec![fv(m.at[0]), fv(m.at[1]), fv(way[0]), fv(way[1]), iv(left as i64)],
        );
    }
    if b >= DROP {
        f.balls[o].p = m.at;
        release(f, k, way);
        let hurt = f.damage(k, o, DMG_LAST * TUNE, "monument", m.at, 0);
        if hurt {
            f.knock(o, way, KNOCK_LAST);
        }
        f.ev(
            "gs_splat",
            k as i64,
            vec![
                fv(m.at[0]),
                fv(m.at[1]),
                fv(way[0]),
                fv(way[1]),
                iv(i64::from(hurt)),
            ],
        );
        // back at it, from the side it stopped at
        f.balls[k].v = geom::scale(way, -f.rules.v);
        f.ev("gs_mdone", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.btrombone[k].monument = Some(m);
}

/// Shot `i`, to the side `s`, knocks the bottom drum out at an angle: up the screen and down it in turn.
fn knock_out(f: &mut Fight, k: usize, m: &Monument, i: usize, s: f64) {
    let t = f.t;
    let turn = SKEW[i];
    let way = geom::add(geom::scale(U, s * dmath::cos(turn)), geom::scale(D, dmath::sin(turn)));
    let id = 10 * f.brain.btrombone[k].told[1] + i;
    let v = geom::scale(way, DRUM_V);
    let list = &mut f.brain.btrombone[k].drums;
    let old = (list.len() >= LOOSE).then(|| list.remove(0));
    list.push(Drum {
        id,
        p: m.at,
        v,
        t0: t,
        hurt: 0,
        t_touch: t,
    });
    if let Some(d) = old {
        crumble(f, k, &d);
    }
    tell(f, k, id, m.at, v, 0);
}

fn tell(f: &mut Fight, k: usize, id: usize, p: V2, v: V2, what: i64) {
    f.ev(
        "gs_drum",
        k as i64,
        vec![iv(id as i64), fv(p[0]), fv(p[1]), fv(v[0]), fv(v[1]), iv(what)],
    );
}

fn crumble(f: &mut Fight, k: usize, d: &Drum) {
    f.ev("gs_crumble", k as i64, vec![iv(d.id as i64), fv(d.p[0]), fv(d.p[1])]);
}

/// The loose drums slide, slow down, come back off the ropes and off both balls, and crumble in the end.
fn drums(f: &mut Fight, k: usize, dt: f64) {
    if f.brain.btrombone[k].drums.is_empty() {
        return;
    }
    let mut list = std::mem::take(&mut f.brain.btrombone[k].drums);
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let slow = dmath::exp(-FRICTION * dt);
    let mut keep = Vec::with_capacity(list.len());
    for mut d in list.drain(..) {
        if t - d.t0 >= DRUM_LIFE * beat || f.winner.is_some() {
            crumble(f, k, &d);
            continue;
        }
        d.v = geom::scale(d.v, slow);
        d.p = geom::add(d.p, geom::scale(d.v, dt));
        let lim = a - DRUM_R;
        let mut turned = None;
        for ax in 0..2 {
            if d.p[ax].abs() > lim && d.v[ax] * d.p[ax] > 0.0 {
                d.p[ax] = lim.copysign(d.p[ax]);
                d.v[ax] *= -ROPE;
                turned = Some(1);
            }
        }
        for who in [1 - k, k] {
            let b = &f.balls[who];
            let r = DRUM_R + radius(f, who);
            let q = geom::sub(b.p, d.p);
            let gap = geom::norm(q);
            if b.air || held(f, who) || gap > r || gap < 1e-6 || t - d.t_touch < 0.25 || !reachable(f, who) {
                continue;
            }
            let n = geom::scale(q, 1.0 / gap);
            let into = geom::dot(d.v, n);
            d.t_touch = t;
            if into > 1.2 {
                let at = geom::add(d.p, geom::scale(n, DRUM_R));
                let landed = if who == k {
                    f.damage(1 - k, k, DMG_OWN, "drum", at, 1)
                } else if d.hurt < 2 {
                    d.hurt += 1;
                    f.damage(k, who, DMG_DRUM * TUNE, "drum", at, 0)
                } else {
                    false
                };
                if landed {
                    f.knock(who, n, KNOCK_DRUM);
                }
            }
            if into > 0.0 {
                d.v = geom::sub(d.v, geom::scale(n, 1.5 * into));
                turned = Some(if who == k { 3 } else { 2 });
            }
        }
        if let Some(what) = turned {
            tell(f, k, d.id, d.p, d.v, what);
        }
        keep.push(d);
    }
    f.brain.btrombone[k].drums = keep;
}

/// Whether it may start: the enemy is free (the fighter's own hands are, or [`super::taken`] would have said so).
#[allow(dead_code)]
pub(super) fn may(f: &Fight, k: usize) -> bool {
    free(f, 1 - k)
}
