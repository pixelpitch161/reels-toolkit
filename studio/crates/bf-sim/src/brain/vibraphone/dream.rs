//! Its low-HP special, SWEET DREAMS: the cap lands and the ring waves with the instrument's own vibrato; the floor is
//! gone, and across the ring lie five huge bars ([`BARS`]) under a night sky. The yarn head drops off the Vibraphone's
//! mallet, and the bare stick goes pop onto the enemy: it is the mallet now. The Vibraphone plays a tune with it
//! ([`TUNE_OF`]: everybody knows how it ends), a bar a note; then the gap, in which the two bars not yet played light up
//! by themselves, one, then the other; then those two. The last blow knocks it off the stick, and it flies into the real
//! ropes, awake.
//!
//! No blow before the last can take the last of its health, so the joke is always finished.
//!
//! Events: `vb_tune` (when it starts, the beat); `vd_pop` (when the stick is on it, x, y); `vd_blow` (which of the tune's
//! notes, which bar, x, y); `vd_light` (which bar); `vd_fly` (from x, y to x, y, from when to when); `vd_end`. Hits:
//! `dream`, `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{State, Swing, TUNE, carry_me, clamp, fv, iv, lerp, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beat of the bar it starts on: the first.
pub const START: i64 = 0;
/// The five bars, lowest first (C, G, A, B, C): how far along the ring each lies, and the line on which the enemy meets
/// them all.
pub const BARS: [f64; 5] = [-2.15, -1.08, 0.0, 1.08, 2.15];
pub const LINE: f64 = -0.25;
/// Where the Vibraphone stands to play: before the middle of them, moving a little with the notes.
pub const STAND: f64 = 2.35;
/// Beats from the start until the stick is on the enemy.
pub const POP: f64 = 3.0;
/// The tune: beats from the start, the bar, the damage. A different tune is a different table.
pub const TUNE_OF: [(f64, usize, f64); 7] = [
    (4.0, 4, 1.8),
    (5.0, 1, 1.8),
    (5.5, 1, 1.8),
    (6.0, 2, 1.8),
    (7.0, 1, 1.8),
    (11.0, 3, 4.8),
    (12.0, 0, 7.2),
];
/// The bars that light up by themselves in the gap: beats from the start, the bar.
pub const LIGHTS: [(f64, usize); 2] = [(9.0, 3), (10.0, 0)];
/// Beats the last flight takes.
pub const FLIGHT: f64 = 2.0;
/// The health that is left before the last blow, whatever the ones before it would take.
const LEFT: f64 = 0.4;
const DMG_SLAM: f64 = 3.0;
/// Beats of strolling after it.
const REST: f64 = 8.0;

/// A SWEET DREAMS under way.
#[derive(Clone, Debug)]
pub struct Dream {
    t0: f64,
    /// Where both stood when it began (the Vibraphone, the enemy), and where they are held: inside the ropes, apart.
    was: [V2; 2],
    me: V2,
    foe: V2,
    popped: bool,
    blows: usize,
    lights: usize,
    fly: Option<(V2, V2, f64, f64)>,
}

/// Starts it, on the bar's first beat.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (super::on_beat(f, k), f.rules.beat);
    let was = [f.balls[k].p, f.balls[1 - k].p];
    // (whoever has just been pressed into the ropes comes back in, and the other one makes room)
    let foe = super::inside(was[1], f.rules.a - radius(f, 1 - k));
    let mut me = super::inside(was[0], f.rules.a - radius(f, k));
    let apart = radius(f, 0) + radius(f, 1) + 0.02;
    let gap = geom::sub(me, foe);
    if geom::norm(gap) < apart {
        let way = if geom::norm(gap) > 1e-6 {
            gap
        } else {
            geom::scale(foe, -1.0)
        };
        let way = geom::scale(way, apart / geom::norm(way).max(1e-6));
        me = super::inside(geom::add(foe, way), f.rules.a - radius(f, k));
    }
    f.brain.vibraphone[k].dream = Some(Dream {
        t0: t,
        was,
        me,
        foe,
        popped: false,
        blows: 0,
        lights: 0,
        fly: None,
    });
    f.balls[1 - k].slow = 0.0;
    f.balls[1 - k].boost = 0.0;
    take_whole(f, k, was[1]);
    carry_me(f, k, was[0]);
    f.ev("vb_tune", k as i64, vec![fv(t), fv(beat)]);
}

/// Its cap: over to the enemy in the first half beat, off again with the last blow.
pub(super) fn cap(s: &State, foe: V2) -> Option<(i64, V2, f64)> {
    let d = s.dream.as_ref()?;
    Some(if d.fly.is_some() { (5, foe, 0.0) } else { (2, foe, 1.0) })
}

/// What the enemy is doing: dreaming, or flying.
pub(super) fn foe_does(s: &State) -> Option<(i64, i64)> {
    let d = s.dream.as_ref()?;
    Some(if d.fly.is_some() { (2, 0) } else { (7, 3) })
}

/// Where the enemy meets bar `i`.
fn on_bar(i: usize) -> V2 {
    [BARS[i], LINE]
}

/// Where the Vibraphone stands to strike bar `i`.
fn player(i: usize) -> V2 {
    [0.55 * BARS[i], STAND]
}

/// Where the enemy, the Vibraphone and the enemy's height are `since` beats after the start.
fn staged(d: &Dream, since: f64) -> (V2, V2, f64) {
    if since < POP {
        let u = smooth(since / 0.6);
        return (lerp(d.was[1], d.foe, u), lerp(d.was[0], d.me, u), 0.0);
    }
    // the stop before, and the one after
    let next = TUNE_OF.iter().position(|n| since < n.0);
    let Some(j) = next else {
        let last = TUNE_OF[TUNE_OF.len() - 1].1;
        return (on_bar(last), player(last), 0.0);
    };
    let (t1, bar, _) = TUNE_OF[j];
    let (t0, from, me) = if j == 0 {
        (POP, d.foe, d.me)
    } else {
        let b = TUNE_OF[j - 1].1;
        (TUNE_OF[j - 1].0, on_bar(b), player(b))
    };
    let u = clamp((since - t0) / (t1 - t0), 0.0, 1.0);
    let long = t1 - t0 > 2.0;
    if long {
        // the gap: it hangs over the middle, and looks from one bar to the other
        let up = [0.3, LINE];
        let (a, b) = (smooth(u / 0.2), smooth((u - 0.86) / 0.14));
        let foe = lerp(lerp(from, up, a), on_bar(bar), b);
        let own = lerp(lerp(me, player(2), a), player(bar), smooth((u - 0.7) / 0.3));
        return (foe, own, 2.1 * a * (1.0 - b * b));
    }
    // up off the bar, over, and down on the next one, faster than it rose
    let z = if t1 - t0 > 0.6 { 1.35 } else { 0.8 };
    let v = u * u * (1.6 - 0.6 * u);
    (
        lerp(from, on_bar(bar), smooth(u / 0.8)),
        lerp(me, player(bar), smooth(u / 0.7)),
        z * dmath::sin(PI * v),
    )
}

/// A blow of `dmg` on the enemy at `p` that leaves it alive.
fn blow(f: &mut Fight, k: usize, p: V2, dmg: f64, last: bool) {
    let o = 1 - k;
    let mut dmg = dmg * TUNE;
    if !last {
        let b = &f.balls[o];
        let scale =
            f.rules.dmg_scale * f.rules.dmg_side.map_or(1.0, |side| side[k]) * if b.resting { b.guard } else { 1.0 };
        if scale > 1e-9 {
            dmg = dmg.min((b.hp - LEFT) / scale);
        }
        if dmg <= 0.0 {
            return;
        }
    }
    f.damage(k, o, dmg, "dream", p, 0);
}

/// It is over.
fn end(f: &mut Fight, k: usize) {
    if f.brain.vibraphone[k].foe.is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, k, way, 0.0);
    }
    set_down(f, k);
    let s = &mut f.brain.vibraphone[k];
    s.dream = None;
    s.t_free = f.t + REST * f.rules.beat;
    f.ev("vd_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut d) = f.brain.vibraphone[k].dream.clone() else {
        return;
    };
    // (a blow that was under way when it began may still catch the Vibraphone: it was dreamt too)
    if super::torn_off(f, k) || super::gripped(f, o) {
        end(f, k);
        return;
    }
    let since = (t - d.t0) / beat;
    if let Some((a, b, t0, t1)) = d.fly {
        let u = clamp((t - t0) / (t1 - t0), 0.0, 1.0);
        f.brain.vibraphone[k].foe_z = 1.6 * 4.0 * u * (1.0 - u);
        take_whole(f, k, lerp(a, b, u * (1.3 - 0.3 * u)));
        if t + 1e-9 >= t1 {
            f.brain.vibraphone[k].dream = None;
            set_down(f, k);
            super::slam_with(f, k, b, geom::sub(b, a), Swing::Flat, DMG_SLAM);
            f.brain.vibraphone[k].t_free = t + REST * beat;
            f.ev("vd_end", k as i64, Vec::<Value>::new());
        }
        return;
    }
    let (foe, me, z) = staged(&d, since);
    f.brain.vibraphone[k].foe_z = z;
    take_whole(f, k, foe);
    carry_me(f, k, me);
    if !d.popped && since + 1e-9 >= POP {
        d.popped = true;
        f.ev("vd_pop", k as i64, vec![fv(t), fv(foe[0]), fv(foe[1])]);
    }
    if d.lights < LIGHTS.len() && since + 1e-9 >= LIGHTS[d.lights].0 {
        f.ev("vd_light", k as i64, vec![iv(LIGHTS[d.lights].1 as i64)]);
        d.lights += 1;
    }
    if d.blows < TUNE_OF.len() && since + 1e-9 >= TUNE_OF[d.blows].0 {
        let (_, bar, dmg) = TUNE_OF[d.blows];
        let p = on_bar(bar);
        f.ev(
            "vd_blow",
            k as i64,
            vec![iv(d.blows as i64), iv(bar as i64), fv(p[0]), fv(p[1])],
        );
        d.blows += 1;
        let last = d.blows == TUNE_OF.len();
        if last {
            // off the stick, over all the bars and into the ropes at the other end
            let lim = f.rules.a - radius(f, o);
            let to = [lim, 0.5];
            let t1 = d.t0 + (TUNE_OF[TUNE_OF.len() - 1].0 + FLIGHT) * beat;
            f.ev(
                "vd_fly",
                k as i64,
                vec![fv(p[0]), fv(p[1]), fv(to[0]), fv(to[1]), fv(t), fv(t1)],
            );
            d.fly = Some((p, to, t, t1));
        }
        blow(f, k, p, dmg, last);
    }
    f.brain.vibraphone[k].dream = Some(d);
}
