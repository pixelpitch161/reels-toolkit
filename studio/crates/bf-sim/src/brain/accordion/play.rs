//! The third clap: it does not let go. It turns round to face us, with its enemy across its front like the instrument
//! he is by now, and plays him, four beats: squeezed shut (0), pulled ([`PULLS`]), pushed, pulled further, and then
//! one end slips out of its hand ([`SNAP`]) and he shoots off into the ropes ([`ROPE`]), a ball again.
//!
//! The first tune of a fight he is held sideways, the second he hangs from one hand, the third is as wide as its arms
//! go, and it shakes; then from the start. Only the snap and the rope can take the last of his health.
//!
//! Events: `acc_play`, `acc_snap` (see the module above), `acc_note` (which: 0 pulls, 1 pushes, 2 pulls again; until
//! when).

use bf_core::dmath::{self, PI, TAU};

use super::{
    D2, DMG_ROPE, Fold, Mode, NEAR, SHUT_W, V2, after, at, between, blow, broken, bv, carry_me, clamp, dirv, face, fly,
    fv, gripped, hand, inside, iv, keys_side, lerp, lost, mix, mix_at, natural, seen_at, set_down, smooth, soft_blow,
    sway, take, to_rope,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the clap: it pulls, pushes, pulls again; one end slips; he is at the rope.
pub const PULLS: [f64; 3] = [0.5, 1.5, 2.25];
pub const SNAP: f64 = 3.5;
pub const ROPE: f64 = 4.0;
/// Beats it has him in its hands.
pub(super) const HELD: f64 = SNAP;
/// How long he is: shut, after the first pull, pushed together, after the second pull; what every tune adds to that.
/// How far in front of itself it holds him.
const AWAY: f64 = 1.5;
/// How far beside him it stands when he hangs from its hand.
const BESIDE: f64 = 1.75;
/// How long he is shut, and at the ends of its two pulls; how much more each further tune has.
const SHUT: f64 = 0.8;
const LONG: [f64; 2] = [2.5, 3.5];
const MORE: f64 = 0.25;

pub(super) const DMG_SQUEEZE: f64 = 2.0;
const DMG_NOTE: f64 = 1.4;
const DMG_SNAP: f64 = 3.6;

/// He is being played.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Play {
    t0: f64,
    /// Which tune of the fight it is, and whether he hangs from one hand.
    n: i64,
    hangs: bool,
    /// Where he was when it began, his middle between its hands, and where it plays him.
    was: V2,
    from: V2,
    c: V2,
    /// How many of the notes have begun.
    notes: usize,
    /// Which end slips: the keys' (0) or the buttons' (1).
    slips: usize,
}

/// Starts it: he is in its hands, his middle at `c`, and he was at `was`.
pub(super) fn start(f: &mut Fight, k: usize, c: V2, was: V2) {
    let (t, beat) = (f.t, f.rules.beat);
    let slips = usize::from(f.rng.random() < 0.5);
    let s = &mut f.brain.accordion[k];
    s.tunes += 1;
    let n = s.tunes;
    let hangs = n % 3 == 2;
    // where there is room for him on both sides, a little toward us
    let half = 0.5 * long(n, 1) + 0.3;
    let (x, y) = (geom::dot(c, super::U2), geom::dot(c, D2));
    let y = clamp(y, -0.9, 1.5);
    let room = std::f64::consts::SQRT_2 * (f.rules.a - 0.25) - y.abs();
    let (left, right) = if hangs { (0.8, BESIDE + 0.7) } else { (half, half) };
    let there = seen_at(clamp(x, (left - room).min(0.0), (room - right).max(0.0)), y);
    s.mode = Mode::Play(Play {
        t0: t,
        n,
        hangs,
        was,
        from: c,
        c: there,
        notes: 0,
        slips: if hangs { 1 } else { slips },
    });
    f.ev(
        "acc_play",
        k as i64,
        vec![fv(t), iv(n), bv(hangs), fv(t + SNAP * beat), fv(t + ROPE * beat)],
    );
}

/// How long he is at the end of pull `i` of tune `n`.
fn long(n: i64, i: usize) -> f64 {
    LONG[i] + (MORE * (n - 1) as f64).min(3.0 * MORE)
}

/// How long he is `b` beats after the clap, in tune `n`.
fn length(b: f64, n: i64) -> f64 {
    let shakes = n % 3 == 0;
    if b < PULLS[0] {
        SHUT
    } else if b < PULLS[1] {
        // out at once, and on
        let u = (b - PULLS[0]) / (PULLS[1] - PULLS[0]);
        mix(SHUT, long(n, 0), 0.72 * smooth(u * 3.0) + 0.28 * u)
    } else if b < PULLS[2] {
        let u = (b - PULLS[1]) / (PULLS[2] - PULLS[1]);
        mix(long(n, 0), SHUT + 0.15, smooth(u * 1.8))
    } else {
        let u = clamp((b - PULLS[2]) / (SNAP - PULLS[2]), 0.0, 1.0);
        let l = mix(SHUT + 0.15, long(n, 1), 0.68 * smooth(u * 2.6) + 0.32 * u);
        // it shakes him: four to a beat
        let shake = if shakes {
            0.32 * smooth((u - 0.2) * 5.0)
        } else {
            0.05 * smooth(u * 4.0)
        };
        l - shake * (0.5 - 0.5 * dmath::cos(TAU * 4.0 * b))
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, mut w: Play) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if gripped(f, o) || lost(f, k) {
        broken(f, k);
        return;
    }
    let b = (t - w.t0) / beat;
    // it goes round him until it is behind him and faces us
    let turn = clamp(b / 1.1, 0.0, 1.0);
    face(f, k, D2, 9.0);
    let u = dirv(f.brain.accordion[k].th);
    // it sways with its music
    let lean = 0.16 * dmath::sin(PI * (b - 0.5)) * smooth(b - 0.5);
    let c = geom::add(lerp(w.from, w.c, smooth(turn)), geom::scale(super::U2, lean));
    take(f, k, lerp(w.was, c, smooth((t - w.t0) / super::IN_HAND)));
    // (at arm's length, so that all of him is to be seen; whoever hangs has it beside him)
    let away = mix(NEAR, if w.hangs { 0.3 } else { AWAY }, smooth(turn));
    let beside = if w.hangs { BESIDE * smooth(turn) } else { 0.0 };
    let me = geom::sub(c, geom::scale(u, away));
    carry_me(f, k, geom::sub(me, geom::scale(keys_side(u), beside)));
    let l = length(b, w.n);
    let n = 10;
    {
        let s = &mut f.brain.accordion[k];
        s.ahead = away;
        s.wide = (0.5 * l).max(SHUT_W);
        s.high = 0.15 + 0.1 * smooth(b - 0.5);
        s.foe_z = 0.15;
    }
    if w.hangs {
        // from the hand with the keys, up high; the other one plays the buttons beside him
        let up = smooth((b - 0.2) / 0.5);
        let nat = natural(f, k);
        let p = inside(c, f.rules.a - 0.3 * radius(f, o));
        let top = at(p, mix(0.6, 1.0 + 1.25 * l, up));
        let foot = at(p, (mix(0.0, 1.0, up) + 1.25 * l - 2.05 * l).max(-0.2));
        let q = PI / 2.0;
        let a = nat[0].a + geom::wrap(q - nat[0].a) * up;
        hand(f, k, 0, mix_at(nat[0].at, top, up), a);
        let beside = at(
            geom::add(p, geom::scale(keys_side(u), -0.72)),
            0.7 + 0.35 * dmath::sin(TAU * b).abs(),
        );
        hand(f, k, 1, mix_at(nat[1].at, beside, up), nat[1].a);
        let (x, y) = (nat[0].at, nat[1].at);
        between(f, k, mix_at(x, top, up), mix_at(y, foot, up), n, 0.0);
    } else {
        let h = natural(f, k);
        // (the boards hold him by his two ends)
        let grip = (0.13 / f.brain.accordion[k].wide).min(0.4);
        between(
            f,
            k,
            mix_at(h[0].at, h[1].at, grip),
            mix_at(h[1].at, h[0].at, grip),
            n,
            0.0,
        );
    }
    if w.notes < PULLS.len() && b + 1e-9 >= PULLS[w.notes] {
        let i = w.notes;
        w.notes += 1;
        let until = w.t0 + PULLS.get(i + 1).copied().unwrap_or(SNAP) * beat;
        let dmg = DMG_NOTE * sway(f, k);
        soft_blow(f, k, c, dmg, "tune");
        f.ev("acc_note", k as i64, vec![iv(i as i64), fv(until)]);
    }
    if b + 1e-9 < SNAP {
        f.brain.accordion[k].mode = Mode::Play(w);
        return;
    }
    // one end slips, and he is off the way of the other
    let e = geom::scale(keys_side(u), if w.slips == 0 { -1.0 } else { 1.0 });
    let e = if w.hangs {
        dirv(super::angle(u) + f.rng.uniform(-0.6, 0.6))
    } else {
        dirv(super::angle(e) + f.rng.uniform(-0.25, 0.25))
    };
    f.ev(
        "acc_snap",
        k as i64,
        vec![fv(c[0]), fv(c[1]), fv(e[0]), fv(e[1]), iv(w.slips as i64)],
    );
    set_down(f, k);
    f.brain.accordion[k].t_let = t;
    after(f, k, 1.5);
    f.brain.accordion[k].t_free = t + 1.5 * beat;
    f.brain.accordion[k].fold = Fold::Sprung;
    let lim = f.rules.a - radius(f, o);
    let c = inside(c, lim);
    let room = to_rope(c, e, lim);
    // he is at the rope half a beat later, and comes back a little way
    let back = 1.3;
    let (pts, ropes) = super::curve(c, super::angle(e), room + back, lim);
    let go = room / (room + back);
    // (the time of the flight at which he is at the rope: see `flight`'s easing)
    let x = (1.45 - (1.45 * 1.45 - 4.0 * 0.45 * go).max(0.0).sqrt()) / 0.9;
    let t1 = t + (ROPE - SNAP) * beat / x.max(0.2);
    fly(f, k, pts, ropes, t1, 1.0, DMG_ROPE, Fold::Round, true);
    blow(f, k, c, DMG_SNAP, "snap");
}
