//! GLISSANDO, its standard attack: a bar of four beats. From the first it slides on its belly at the enemy, steering for
//! [`STEER`] beats; on the second a jerk of the head sends its own ball up; on the third its tail slaps the enemy, all the
//! way round it ([`REACH`]); on the fourth the ball is back on its nose. A slap that lands is paid with a fish.
//!
//! From [`super::RALLY`] fish on a slap sends the enemy into the ropes and back down the ice, for a second slap two beats
//! later, and it bows to the stands: two bars.
//!
//! HIC! A hard hit while its ball is up: a fish pops out, the slap is lost if it was still to come, and the ball comes
//! down a little late. Not two bars running: it digs in for the next one, and no hit costs it that one's slap.
//!
//! Events: `hp_slide` (t0, t1, from x, y, to x, y), `hp_toss` (t0, t1, 0 or 1 the rally's), `hp_slap` (x, y, way x, y, 1 if
//! it hit, 0 or 1 the rally's, fish), `hp_fly` (from x, y, to x, y, t0, t1, 0 to the rope, 1 back), `hp_tink` (how it caught
//! it, fish), `hp_fish` (when it is thrown, when it is eaten, fish after), `hp_hic` (when the ball comes down, fish after),
//! `hp_bow` (t0, t1). Hits: `slap`, `slap2`, and the ropes' own `rope_slam`.

use super::{
    BRACED, EDGE, MOST, POISE, RALLY, ang, astray, between, dirv, dist, ease_out, fling, free, fv, hit, inside, iv,
    now, pay, put_down, slam, smooth, take, to_rope,
};
use crate::brain::{lead, tells, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The slide: how far it goes, beats it steers, the beat it is there, and the last beat it can still set out on.
const FAR: f64 = 3.4;
const STEER: f64 = 1.4;
const THERE: f64 = 1.9;
pub(super) const LATE: f64 = 0.9;
/// Where it stops: this far from the enemy, centre to centre. An enemy this near is not slid at: it turns on the spot.
const SHORT: f64 = 1.3;
const GLUED: f64 = 1.6;
/// How far off the enemy it aims at most (units), and how quickly it steers.
const AIM: f64 = 0.35;
const RUDDER: f64 = 14.0;
/// The tail reaches this far from its ball's place.
pub(super) const REACH: f64 = 2.4;
/// The circle a dodger steps out of.
const TOLD: f64 = 1.6;
/// Damage, of 100 HP: the slap, and more for each fish; the rally's second one; its ropes.
const DMG_SLAP: f64 = 4.5;
const DMG_FISH: f64 = 0.25;
const DMG_SECOND: f64 = 3.0;
const DMG_ROPE: f64 = 1.5;
/// The throws: the slap's, how wild; how far a slapped walker, which stands, sends the seal.
const KNOCK: f64 = 1.8;
const KNOCK_SECOND: f64 = 1.6;
const ASTRAY: f64 = 0.35;
const STRAIGHT: f64 = 0.15;
const RECOIL: f64 = 1.1;
/// The room the enemy needs to the ropes for the rally.
const ROOM: f64 = 1.0;
/// Where the ropes send it back to, from the seal; how high it flies.
const BACK: f64 = 1.5;
const HIGH: f64 = 0.9;
/// How late a bonked ball comes down (beats), at most.
const DROP: f64 = 0.4;
const DROP_MOST: f64 = 0.25;

/// A flight of the enemy's, off a slap.
#[derive(Clone, Copy, Debug)]
struct Fly {
    from: V2,
    to: V2,
    /// Beats of the bar it starts and ends on.
    x0: f64,
    x1: f64,
}

/// A bar of it, or two.
#[derive(Clone, Debug)]
pub struct Slap {
    /// The first beat of its bar; where in it it set out.
    t0: f64,
    x0: f64,
    /// Where it slides to (`None`: it turns on the spot), and how far off the enemy it aims.
    to: Option<V2>,
    off: V2,
    /// How much of the slide it has done.
    slid: f64,
    /// Tosses, slaps and catches so far; whether the slap to come is lost to a HIC, and whether there was one.
    tosses: usize,
    slaps: usize,
    tinks: usize,
    lost: bool,
    hic: bool,
    /// The beat the ball in the air comes down on.
    down: f64,
    /// Two bars: slapped into the ropes and back.
    rally: bool,
    fly: Option<Fly>,
    way: V2,
    /// Which way it looked when it began to whip round.
    whip: Option<f64>,
    bowed: bool,
    /// Whether the enemy has been warned of the tail.
    told: bool,
}

/// Where it means to stand for the slap: a ball short of where the enemy will be.
fn spot(f: &Fight, k: usize, from: V2, off: V2, secs: f64) -> V2 {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let aim = geom::add(geom::add(foe, geom::scale(lead(f, from, o, secs), 0.85)), off);
    let aim = inside(f, aim, radius(f, o));
    let to = geom::sub(aim, from);
    let d = (geom::norm(to) - SHORT).clamp(0.0, FAR);
    inside(f, geom::add(from, geom::scale(unit(to), d)), radius(f, k) + EDGE)
}

/// Sets out, `x0` beats into the bar whose first beat is `t0`.
fn set_out(f: &mut Fight, k: usize, t0: f64, x0: f64) -> Slap {
    let beat = f.rules.beat;
    let me = f.balls[k].p;
    let off = [f.rng.uniform(-AIM, AIM), f.rng.uniform(-AIM, AIM)];
    let to = (dist(me, f.balls[1 - k].p) > GLUED).then(|| spot(f, k, me, off, (2.0 - x0) * beat));
    if let Some(q) = to {
        let data = vec![
            fv(t0 + x0 * beat),
            fv(t0 + THERE * beat),
            fv(me[0]),
            fv(me[1]),
            fv(q[0]),
            fv(q[1]),
        ];
        f.ev("hp_slide", k as i64, data);
    }
    Slap {
        t0,
        x0,
        to,
        off,
        slid: 0.0,
        tosses: 0,
        slaps: 0,
        tinks: 0,
        lost: false,
        hic: false,
        down: 3.0,
        rally: false,
        fly: None,
        way: [1.0, 0.0],
        whip: None,
        bowed: false,
        told: false,
    }
}

/// Its step: a bar under way, or the next one's start. `hard` when it has just been hit hard.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, hard: bool) {
    let Some(mut s) = f.brain.harp[k].slap.take() else {
        begin(f, k, dt);
        return;
    };
    let x = (f.t - s.t0) / f.rules.beat + 1e-9;
    if hard && s.tosses > s.tinks && !s.hic && f.t >= f.brain.harp[k].braced {
        hic(f, k, &mut s, x);
    }
    slide(f, k, &mut s, x, dt);
    if s.tosses == 0 && x >= 1.0 {
        toss(f, k, &mut s, 1.0);
    }
    if !s.told && x >= STEER {
        s.told = true;
        let (c, t_hit) = (s.to.unwrap_or(f.balls[k].p), s.t0 + 2.0 * f.rules.beat);
        tells::publish(f, k, tells::Shape::Circle { c, r: TOLD }, t_hit);
    }
    fly(f, k, &mut s, x);
    if s.slaps == 0 && x >= 2.0 {
        s.slaps = 1;
        if !std::mem::take(&mut s.lost) {
            slap(f, k, &mut s, false);
        }
    }
    if s.tinks == 0 && x >= s.down {
        tink(f, k, &mut s);
        if s.rally {
            toss(f, k, &mut s, 3.0);
        }
    }
    if s.rally && s.slaps == 1 && x >= 4.0 {
        s.slaps = 2;
        let way = s.way;
        put_down(f, k, way, 0.0);
        if !std::mem::take(&mut s.lost) {
            slap(f, k, &mut s, true);
        }
    }
    if s.tosses == 2 && s.tinks == 1 && x >= s.down {
        tink(f, k, &mut s);
    }
    if s.rally && !s.bowed && x >= 6.0 {
        s.bowed = true;
        let (t0, beat) = (s.t0, f.rules.beat);
        f.ev("hp_bow", k as i64, vec![fv(t0 + 6.0 * beat), fv(t0 + 7.5 * beat)]);
    }
    turn(f, k, &mut s, x);
    if f.winner.is_some() || x < if s.rally { 8.0 } else { 4.0 } {
        f.brain.harp[k].slap = Some(s);
    } else {
        f.brain.harp[k].look = None;
    }
}

/// The next bar's start: a step after its first beat, so that a special that is due on it goes first, or up to [`LATE`]
/// beats late if something kept it; if it kept it for longer, on the beat after that.
fn begin(f: &mut Fight, k: usize, dt: f64) {
    let beat = f.rules.beat;
    let st = &f.brain.harp[k];
    let (Some(x), Some(zero)) = (now(f, k), st.zero) else {
        return;
    };
    let bar = (x / 4.0).floor() as i64;
    let first = 4 * bar;
    let mut n = first;
    if st.missed == Some(bar) && x > first as f64 + LATE {
        n = x.floor() as i64;
    }
    let into = x - n as f64;
    if into * beat < 0.5 * dt || into > LATE || st.bar >= bar {
        return;
    }
    f.brain.harp[k].bar = bar;
    // (on time is on the beat, not the step after it)
    let x0 = if into * beat < 2.5 * dt { 0.0 } else { into };
    let s = set_out(f, k, zero + n as f64 * beat, x0);
    f.brain.harp[k].slap = Some(s);
}

/// On its belly at the enemy.
fn slide(f: &mut Fight, k: usize, s: &mut Slap, x: f64, dt: f64) {
    let Some(to) = s.to else {
        return;
    };
    if s.slid >= 1.0 || x >= THERE + 0.1 {
        return;
    }
    let me = f.balls[k].p;
    let to = if x < STEER {
        let want = spot(f, k, me, s.off, (2.0 - x) * f.rules.beat);
        between(to, want, clamp01(RUDDER * dt))
    } else {
        to
    };
    s.to = Some(to);
    // what is left of the way, at the pace that has it there in time, whatever has pushed it meanwhile
    let u = smooth((x - s.x0) / (THERE - s.x0));
    let part = if u >= 1.0 { 1.0 } else { (u - s.slid) / (1.0 - s.slid) };
    s.slid = u;
    let step = geom::scale(geom::sub(to, me), part);
    let p = inside(f, geom::add(me, step), radius(f, k));
    f.balls[k].p = p;
}

fn clamp01(u: f64) -> f64 {
    super::clamp(u, 0.0, 1.0)
}

/// Its own ball goes up on beat `x0`, to come down two beats later.
fn toss(f: &mut Fight, k: usize, s: &mut Slap, x0: f64) {
    let (t0, beat) = (s.t0, f.rules.beat);
    let second = i64::from(s.tosses > 0);
    s.tosses += 1;
    s.down = x0 + 2.0;
    f.ev(
        "hp_toss",
        k as i64,
        vec![fv(t0 + x0 * beat), fv(t0 + s.down * beat), iv(second)],
    );
}

/// The tail comes round.
fn slap(f: &mut Fight, k: usize, s: &mut Slap, second: bool) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let fish = f.brain.harp[k].fish;
    let out = if dist(me, foe) > 0.05 {
        unit(geom::sub(foe, me))
    } else {
        s.way
    };
    let near = dist(me, foe) < REACH;
    let rallies = near && !second && fish >= RALLY && free(f, o);
    // for the rally the tail catches it on whichever side sends it down the ice
    let out = if rallies { down_the_ice(f, k, out) } else { out };
    let way = astray(f, out, if rallies { STRAIGHT } else { ASTRAY });
    s.way = way;
    let (dmg, how) = if second {
        (DMG_SECOND, "slap2")
    } else {
        (DMG_SLAP + DMG_FISH * fish.min(MOST) as f64, "slap")
    };
    let landed = near && hit(f, k, dmg, how, foe, true);
    let at = if near {
        foe
    } else {
        geom::add(me, geom::scale(out, 1.4))
    };
    let data = vec![
        fv(at[0]),
        fv(at[1]),
        fv(way[0]),
        fv(way[1]),
        iv(i64::from(landed)),
        iv(i64::from(second)),
        iv(fish),
    ];
    f.ev("hp_slap", k as i64, data);
    if !landed {
        return;
    }
    pay(f, k, s.t0 + if second { 5.5 } else { 3.5 } * f.rules.beat);
    let room = to_rope(f, foe, way, radius(f, o));
    if rallies && room >= ROOM {
        s.rally = true;
        let to = geom::add(foe, geom::scale(way, room));
        flight(f, k, s, foe, to, 2.0);
        take(f, k, foe);
        return;
    }
    if f.balls[o].walker || f.balls[o].walking {
        // a tree does not give way: the seal does
        let v = f.rules.v;
        f.balls[k].v = geom::scale(way, -v);
        f.balls[k].boost = RECOIL;
        f.brain.harp[k].boost = RECOIL;
        return;
    }
    fling(f, k, way, if second { KNOCK_SECOND } else { KNOCK });
}

/// The way nearest to `out` with room enough for the enemy to fly into the ropes and back.
fn down_the_ice(f: &Fight, k: usize, out: V2) -> V2 {
    let o = 1 - k;
    let (foe, r) = (f.balls[o].p, radius(f, o));
    [0.0, 0.5, -0.5, 1.0, -1.0, 1.4, -1.4]
        .into_iter()
        .map(|a| dirv(ang(out) + a))
        .find(|&w| to_rope(f, foe, w, r) >= ROOM + 0.3)
        .unwrap_or(out)
}

/// The enemy flies from `from` to `to`, from beat `x0` on, for a beat.
fn flight(f: &mut Fight, k: usize, s: &mut Slap, from: V2, to: V2, x0: f64) {
    let (t0, beat) = (s.t0, f.rules.beat);
    s.fly = Some(Fly {
        from,
        to,
        x0,
        x1: x0 + 1.0,
    });
    let data = vec![
        fv(from[0]),
        fv(from[1]),
        fv(to[0]),
        fv(to[1]),
        fv(t0 + x0 * beat),
        fv(t0 + (x0 + 1.0) * beat),
        iv(i64::from(x0 > 2.5)),
    ];
    f.ev("hp_fly", k as i64, data);
}

/// The rally's flight: into the ropes, and back down the ice to the tail.
fn fly(f: &mut Fight, k: usize, s: &mut Slap, x: f64) {
    let Some(fl) = s.fly else {
        return;
    };
    if super::gone(f, 1 - k) || f.brain.harp[k].hand.is_none() {
        // something has taken it out of the air
        s.fly = None;
        let way = s.way;
        put_down(f, k, way, 0.0);
        return;
    }
    let u = (x - fl.x0) / (fl.x1 - fl.x0);
    let out = fl.x0 < 2.5;
    let e = if out {
        ease_out(0.8 * u) / ease_out(0.8)
    } else {
        smooth(u)
    };
    take(f, k, between(fl.from, fl.to, clamp01(e)));
    let st = &mut f.brain.harp[k];
    st.foe = 1;
    let u = clamp01(u);
    st.foe_z = if out { HIGH * 4.0 * u * (1.0 - u) } else { 0.0 };
    if out && u >= 1.0 {
        slam(f, k, DMG_ROPE, fl.to);
        let me = f.balls[k].p;
        let to = inside(
            f,
            geom::add(me, geom::scale(unit(geom::sub(fl.to, me)), BACK)),
            radius(f, 1 - k),
        );
        flight(f, k, s, fl.to, to, 3.0);
    } else if !out && x >= 4.0 {
        s.fly = None;
    }
}

/// The ball is back on its nose.
fn tink(f: &mut Fight, k: usize, s: &mut Slap) {
    s.tinks += 1;
    let fish = f.brain.harp[k].fish;
    // in the middle of a rally, after a slap at nothing or a HIC there is no time for tricks
    let plain = s.hic || s.rally && s.tinks == 1 || f.brain.harp[k].meals.is_empty();
    let how = match fish {
        _ if plain => 5,
        0..=2 => fish,
        3..=5 => 3,
        _ => 4,
    };
    f.ev("hp_tink", k as i64, vec![iv(how), iv(fish)]);
}

/// HIC!
fn hic(f: &mut Fight, k: usize, s: &mut Slap, x: f64) {
    s.hic = true;
    // only a slap that was not already on its way is lost
    let coming = if s.tosses == 1 { s.slaps == 0 } else { s.slaps == 1 };
    s.lost = coming && x < s.down - 1.25;
    s.down = s.down.max((x + DROP).min(s.down + DROP_MOST));
    let (t0, beat) = (s.t0, f.rules.beat);
    let st = &mut f.brain.harp[k];
    st.fish = (st.fish - 1).max(0);
    let fish = st.fish;
    // it digs in until the end of its next bar
    st.braced = t0 + (if s.rally { 12.0 } else { 8.0 }) * beat;
    // (this knock too, which was let through before it knew)
    f.balls[k].boost *= BRACED / POISE;
    f.brain.harp[k].boost = f.balls[k].boost;
    f.ev("hp_hic", k as i64, vec![fv(t0 + s.down * beat), iv(fish)]);
}

/// Which way its nose points: at the enemy, until it whips round for the slap, tail first; and once more all the way
/// round, after the last of them.
fn turn(f: &mut Fight, k: usize, s: &mut Slap, x: f64) {
    const BEGINS: f64 = 1.5;
    let last = if s.rally { 4.0 } else { 2.0 };
    if x < BEGINS || x >= last + 1.0 {
        f.brain.harp[k].look = None;
        return;
    }
    let to = geom::sub(f.balls[1 - k].p, f.balls[k].p);
    let base = match s.whip {
        Some(a) => a,
        None => {
            // to the side the enemy is on, so that the tail comes round into it
            let a = if geom::norm(to) > 0.05 {
                ang(to)
            } else {
                f.brain.harp[k].th
            };
            s.whip = Some(a);
            a
        }
    };
    let round = smooth((x - BEGINS) / 0.5) + smooth((x - last - 0.3) / 0.7);
    f.brain.harp[k].look = Some(base + std::f64::consts::PI * round);
}
