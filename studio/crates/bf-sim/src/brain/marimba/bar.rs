//! NO PEEKING, the Marimba's standard attack: one bar of it. It spins (0), staggers to where it thinks its enemy is and pokes
//! about (1), winds up (2), and down comes the mallet, WHACK (3). What it finds with its spin or its pokes it is certain of, and
//! that is not always its enemy.
//!
//! Beats are counted from the bar's own start ([`Bar::t0`]); every blow lands on a beat, or on the half of one.

use super::*;
use crate::brain::tells::{self, Shape};

/// Turns of a spin, and of one it was struck in; how far out the head goes then.
const TURNS: f64 = 1.5;
const TURNS_WIDE: f64 = 2.0;
const CIRCLE: f64 = 1.8;
const CIRCLE_WIDE: f64 = 2.1;
/// A blow this hard (points of a hundred) makes it spin on; one this hard ends the bar.
const WIDER: f64 = 1.5;
const FLOORED: f64 = 14.0;
/// An enemy no farther off than this gets the backhand after the second whack into the floor in a row.
const TURNS_ROUND: f64 = 2.4;
/// Beats of the two pokes, how far to either side of its guess they go (radians), and how far out.
const POKES: [f64; 2] = [4.0 / 3.0, 5.0 / 3.0];
const POKE_A: f64 = 0.35;
const POKE_R: f64 = 2.1;
/// How near and how far away the head can land, and how much further it reaches for a post or the Dad.
const NEAR: f64 = 1.6;
const FAR: f64 = 2.5;
const STRETCH: f64 = 3.1;
/// Nearer than this and it whacks straight down from above; how fast its pats follow (units a second).
const CLOSE: f64 = 1.5;
const FEELS: f64 = 8.0;
/// How far off its guess is if it has found nobody, and if it has.
const OFF: (f64, f64) = (0.35, 1.75);
const OFF_FOUND: f64 = 0.2;
/// Seconds the head takes to come down, and stays where it landed.
const FALL: f64 = 0.1;
const STAYS: f64 = 0.08;
/// The head over its shoulder: how far behind, how high.
const BACK: f64 = 0.9;
const HIGH: f64 = 3.5;
/// Beats of the four mallets' blows, and of the four pats.
const FOUR: [f64; 4] = [1.0, 2.0, 2.5, 3.0];
/// How fast it slides on a sweet, and for how many beats at most.
const SLIDER_V: f64 = 6.5;
const SLIDER: f64 = 1.5;
/// Seconds a twang takes down the ropes, how far it gets, how near a ball has to be.
const TWANG_S: f64 = 0.21;
const TWANG_L: f64 = 3.4;
const TWANG_R: f64 = 1.25;
/// Bars between two times it is certain of somebody else, and between two bandages; and between two bars with a whack and a
/// backhand.
const WRONG_GAP: i64 = 3;
const QUICK_GAP: i64 = 3;

/// Damage, in points of a hundred.
const DMG_WHACK: [f64; 3] = [3.4, 4.0, 4.6];
const DMG_BURST: f64 = 9.5;
const DMG_CLIP: f64 = 1.2;
const DMG_WIDE: f64 = 2.0;
const DMG_ABOVE: f64 = 2.4;
const DMG_PAT: f64 = 0.3;
const DMG_BACK: f64 = 2.0;
const DMG_HAND: f64 = 0.6;
const DMG_FOUR: f64 = 1.4;
const DMG_OPEN: f64 = 3.0;
const DMG_TWANG: f64 = 1.5;
const DMG_ROPE: f64 = 2.6;
const DMG_SLIDER: f64 = 3.0;

/// Whom it is certain of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Who {
    Foe,
    Post(usize),
    Dad,
}

/// One bar.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    /// 0 a spin, 1 two tugs at the mallet, 2 four mallets, 3 with open eyes.
    kind: i64,
    pub(super) t0: f64,
    side: f64,
    /// The way the mallet points while it spins.
    th: f64,
    wide: bool,
    clipped: bool,
    who: Who,
    /// How far its guess is off, whether a poke or the spin found somebody, and how many pokes, pats, tugs, blows of the four
    /// there have been.
    err: V2,
    found: bool,
    pokes: usize,
    pats: usize,
    tugs: usize,
    four: usize,
    /// The beat of its whack; whether the wind-up has begun, how often it has said where it will land, and where it has locked,
    /// seen from the Marimba.
    blow: f64,
    wound: bool,
    told: usize,
    lock: Option<V2>,
    /// The enemy is right in front of it, and the place over which the mallet hangs then; the enemy is behind it.
    close: bool,
    spot: V2,
    behind: bool,
    /// When it landed, and where.
    struck: Option<(f64, V2)>,
    /// The blow after the blow: at which beat, and whether it is the backhand (else the rope has thrown the head back).
    again: Option<(f64, bool)>,
    felt: bool,
    /// It slides on a sweet: from where, which way, since when.
    slides: Option<(V2, V2, f64)>,
    end: f64,
}

#[cfg(test)]
impl Bar {
    /// Where it is: its beat, its kind, when it whacks, and whether it has.
    pub(super) fn at(&self, f: &Fight) -> (f64, i64, f64, bool, bool, Option<(f64, bool)>) {
        let b = (f.t - self.t0) / f.rules.beat;
        (b, self.kind, self.blow, self.struck.is_some(), self.close, self.again)
    }
}

/// A bar begins, on the beat.
pub(super) fn begin(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let me = f.balls[k].p;
    let s = &mut f.brain.marimba[k];
    s.bars += 1;
    let kind = if s.open {
        3
    } else if s.stuck.is_some() {
        1
    } else if std::mem::take(&mut s.four) {
        2
    } else {
        0
    };
    s.stuck = s.stuck.filter(|_| kind == 1);
    s.lean = -s.lean;
    let (n, side) = (s.bars, s.lean);
    let th = angle([s.head[0] - me[0], s.head[1] - me[1]]);
    let blow = if kind == 3 { 1.0 } else { 3.0 };
    s.bar = Some(Bar {
        kind,
        t0,
        side,
        th,
        wide: false,
        clipped: false,
        who: Who::Foe,
        err: [0.0; 2],
        found: false,
        pokes: 0,
        pats: 0,
        tugs: 0,
        four: 0,
        blow,
        wound: false,
        told: 0,
        lock: None,
        close: false,
        spot: [0.0; 2],
        behind: false,
        struck: None,
        again: None,
        felt: false,
        slides: None,
        end: blow + 0.9,
    });
    let beat = f.rules.beat;
    f.ev(
        "mb_bar",
        k as i64,
        vec![iv(n), iv(kind), fv(t0), fv(t0 + blow * beat), fv(side), fv(th)],
    );
}

/// The bar, this step. `hurt` is the hardest blow it took since the last one.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, hurt: f64) {
    let Some(mut q) = f.brain.marimba[k].bar.take() else {
        let foe = f.balls[1 - k].p;
        if f.brain.marimba[k].stuck.is_none() {
            shoulder(f, k, dt, 7.0);
        }
        look(f, k, foe, dt);
        return;
    };
    let beat = f.rules.beat;
    let b = (f.t - q.t0) / beat;
    if (lost(f, k) && !hugged(f, k) && !swept(f, k)) || stunned(f, k) || hurt > FLOORED {
        let s = &mut f.brain.marimba[k];
        s.t_free = f.t + 0.3 * beat;
        if s.me.is_some() {
            set_down(f, k);
        }
        f.ev("mb_off", k as i64, Vec::<Value>::new());
        return;
    }
    if b + 1e-9 >= q.end {
        if f.brain.marimba[k].me.is_some() {
            set_down(f, k);
        }
        return;
    }
    if q.kind == 2 {
        four(f, k, &mut q, b);
    } else if q.slides.is_some() {
        slide(f, k, &mut q, dt);
    } else if b < 1.0 && q.kind == 0 {
        spin(f, k, &mut q, b, dt, hurt);
    } else if b < 1.0 && q.kind == 1 {
        tugs(f, k, &mut q, b, dt);
    } else if b < q.blow - 1.0 {
        stagger(f, k, &mut q, b, dt);
    } else if q.struck.is_none() {
        wind_up(f, k, &mut q, b, dt);
    } else {
        after(f, k, &mut q, b, dt);
    }
    let guess = f.brain.marimba[k].guess;
    if q.kind != 0 || b >= 1.0 {
        look(f, k, guess, dt);
    } else {
        // (dizzy: it looks where the mallet flies)
        f.brain.marimba[k].face = q.th;
    }
    f.brain.marimba[k].bar = Some(q);
}

/// The spin: whoever is in reach is clipped once, and then it knows.
fn spin(f: &mut Fight, k: usize, q: &mut Bar, b: f64, dt: f64, hurt: f64) {
    let o = 1 - k;
    if hurt >= WIDER && !q.wide {
        q.wide = true;
        let p = f.balls[k].p;
        f.ev("mb_wide", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    let (turns, circle) = if q.wide {
        (TURNS_WIDE, CIRCLE_WIDE)
    } else {
        (TURNS, CIRCLE)
    };
    let was = q.th;
    let rate = TAU * turns / f.rules.beat * (0.25 + 4.5 * b * (1.0 - b));
    q.th += q.side * rate * dt;
    let me = f.balls[k].p;
    let u = smooth(b / 0.2);
    let r = mix(geom::norm(REST), circle, u);
    let z = mix(REST_Z, 0.62, u);
    put_head(f, k, geom::add(me, geom::scale(dirv(q.th), r)), z);
    let foe = f.balls[o].p;
    let to = geom::sub(foe, me);
    let (d, reach) = (geom::norm(to), head_r(&f.brain.marimba[k]) + radius(f, o));
    if q.clipped || d > circle + reach || b < 0.12 || f.balls[o].carried {
        return;
    }
    let half = dmath::asin(clamp(reach / d.max(circle), 0.0, 0.95));
    if !geom::swept(was, q.th - was, angle(to), half) {
        return;
    }
    let dmg = if q.wide { DMG_WIDE } else { DMG_CLIP };
    q.clipped = true;
    if !blow(f, k, foe, dmg, "clip") {
        return;
    }
    let way = geom::add(geom::scale(perp(unit(to)), q.side), geom::scale(unit(to), 0.35));
    f.knock(o, way, 0.72);
    let side = if q.side > 0.0 { 1 } else { -1 };
    f.ev("mb_clip", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(side), bv(q.wide)]);
    let s = &mut f.brain.marimba[k];
    s.guess = foe;
    if s.bars - s.quick >= QUICK_GAP {
        // now it knows: one from above, and one with the back of the mallet
        s.quick = s.bars;
        q.found = true;
        q.blow = 2.0;
        q.again = Some((3.0, true));
        q.end = 3.9;
    }
}

/// Two tugs at the mallet that is stuck in the canvas.
fn tugs(f: &mut Fight, k: usize, q: &mut Bar, b: f64, dt: f64) {
    let Some(at) = f.brain.marimba[k].stuck else {
        shoulder(f, k, dt, 9.0);
        return;
    };
    f.brain.marimba[k].holder = 4;
    if q.tugs < 2 && b >= [1.0 / 3.0, 2.0 / 3.0][q.tugs] {
        f.ev("mb_tug", k as i64, vec![iv(q.tugs as i64), fv(at[0]), fv(at[1])]);
        q.tugs += 1;
    }
    let pull = |t0: f64| arch((b - t0) / 0.3);
    put_head(f, k, at, 0.3 + 0.12 * (pull(1.0 / 3.0) + pull(2.0 / 3.0)));
    if b > 0.92 {
        let s = &mut f.brain.marimba[k];
        s.stuck = None;
        s.holder = 0;
    }
}

/// Where it goes: at the first moment it makes up its mind whom it is after.
fn choose(f: &mut Fight, k: usize, q: &mut Bar) {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let (a, r, dice, slip) = (
        f.rng.uniform(-PI, PI),
        f.rng.uniform(0.4, 2.0),
        f.rng.random(),
        f.rng.random(),
    );
    let s = &f.brain.marimba[k];
    let (n, t) = (s.bars, f.t);
    if q.found {
        return;
    }
    f.brain.marimba[k].guess = geom::add(foe, geom::scale(dirv(a), r));
    let s = &f.brain.marimba[k];
    if n - s.wrong < WRONG_GAP || n < 2 || gap(me, foe) < CLOSE {
        return;
    }
    let sweet = s.sweets.iter().position(|w| t > w.lies && gap(w.p, me) < 1.1);
    if let Some(i) = sweet
        && slip < 0.3
        && !f.balls[k].carried
        && me[0].abs().max(me[1].abs()) < 2.2
    {
        let at = eat(f, k, i, 0).p;
        let way = unit(geom::add(
            unit(geom::sub(foe, me)),
            geom::scale(perp(unit(geom::sub(foe, me))), 0.3 * dmath::sin(a)),
        ));
        q.slides = Some((me, way, t));
        f.brain.marimba[k].wrong = n;
        let until = t + SLIDER * f.rules.beat;
        f.ev(
            "mb_slide",
            k as i64,
            vec![iv(0), fv(at[0]), fv(at[1]), fv(way[0]), fv(way[1]), fv(until)],
        );
        return;
    }
    // the Dad, or a corner post, if one is about and the enemy is somewhere else
    let away = |p: V2| geom::wrap(angle(geom::sub(p, me)) - angle(geom::sub(foe, me))).abs() > 0.5;
    let near = |p: V2| gap(p, me) < STRETCH + 0.9 && away(p);
    let dad = dad_fits(s).filter(|&p| near(p) && s.dad.is_some_and(|d| t > d.up + 0.5 && n - d.bar >= WRONG_GAP));
    let post = (0..4)
        .map(|i| (i, geom::scale(CORNERS[i], f.rules.a)))
        .filter(|c| near(c.1))
        .min_by(|x, y| gap(x.1, me).total_cmp(&gap(y.1, me)));
    let (who, at) = match (dad, post) {
        (Some(p), _) if dice < 0.5 => (Who::Dad, p),
        (_, Some((i, p))) if dice > 0.4 => (Who::Post(i), p),
        _ => return,
    };
    q.who = who;
    let s = &mut f.brain.marimba[k];
    s.wrong = n;
    s.guess = at;
}

/// It staggers toward its guess, and pokes.
fn stagger(f: &mut Fight, k: usize, q: &mut Bar, b: f64, dt: f64) {
    if !q.wound {
        q.wound = true;
        choose(f, k, q);
        if q.slides.is_some() {
            return;
        }
    }
    let (me, guess) = (f.balls[k].p, f.brain.marimba[k].guess);
    let to = angle(geom::sub(guess, me));
    let side = |i: usize| if (i == 0) == (q.side > 0.0) { POKE_A } else { -POKE_A };
    // the head goes ahead of it, low over the floor, from one side to the other
    let i = usize::from(b > 0.5 * (POKES[0] + POKES[1]));
    let u = clamp(1.0 - (b - POKES[i]).abs() / 0.17, 0.0, 1.0);
    let sway = mix(0.4 * side(i), side(i), smooth(u));
    let r = mix(1.45, POKE_R, smooth(u));
    let there = geom::add(me, geom::scale(dirv(to + sway), r));
    steer(f, k, there, 0.6, dt, mix(20.0, 60.0, smooth((b - 1.0) / 0.25)));
    if q.pokes < 2 && b >= POKES[q.pokes] {
        let tip = geom::add(me, geom::scale(dirv(to + side(q.pokes)), POKE_R));
        let foe = f.balls[1 - k].p;
        let hr = head_r(&f.brain.marimba[k]);
        let touched = match q.who {
            Who::Foe if gap(tip, foe) < hr + radius(f, 1 - k) + 0.12 => 1,
            Who::Post(_) if gap(tip, guess) < hr + 0.7 => 2,
            Who::Dad if gap(tip, guess) < hr + 0.8 => 3,
            _ => 0,
        };
        f.ev(
            "mb_poke",
            k as i64,
            vec![iv(q.pokes as i64), fv(tip[0]), fv(tip[1]), iv(touched)],
        );
        q.pokes += 1;
        if touched > 0 {
            q.found = true;
            if q.who == Who::Foe {
                f.brain.marimba[k].guess = foe;
            }
        }
    }
}

/// Where the mallet will land, seen from the Marimba, if it came down now.
fn aim(f: &Fight, k: usize, q: &Bar, left: f64) -> V2 {
    let (me, o) = (f.balls[k].p, 1 - k);
    let (at, most) = match q.who {
        Who::Foe => {
            let foe = f.balls[o].p;
            let lead = if q.found || q.kind == 3 {
                crate::brain::lead(f, me, o, left)
            } else {
                [0.0; 2]
            };
            let there = inside(geom::add(foe, lead), f.rules.a - radius(f, o));
            (geom::add(there, q.err), FAR)
        }
        Who::Post(i) => (geom::scale(CORNERS[i], f.rules.a - 0.1), STRETCH + 1.2),
        Who::Dad => (f.brain.marimba[k].guess, STRETCH + 1.2),
    };
    let to = geom::sub(at, me);
    let d = geom::norm(to);
    let u = if d > 0.05 {
        unit(to)
    } else {
        dirv(f.brain.marimba[k].face)
    };
    geom::scale(u, clamp(d, NEAR, most))
}

/// What the whack is going to be, as `mb_whack` says it.
fn code(q: &Bar) -> i64 {
    match (q.who, q.close) {
        (Who::Post(_), _) => 3,
        (Who::Dad, _) => 4,
        (_, true) => 6,
        _ if q.kind == 3 => 10,
        _ => 1,
    }
}

/// The mallet goes up over its shoulder, a shadow follows the place it will land on and locks; then it comes down.
fn wind_up(f: &mut Fight, k: usize, q: &mut Bar, b: f64, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let from = q.blow - 1.0;
    let t1 = q.t0 + q.blow * beat;
    let left = t1 - f.t;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    if q.told == 0 {
        // it makes up its mind where
        let (a, r, r1) = (
            f.rng.uniform(-PI, PI),
            f.rng.uniform(OFF.0, OFF.1),
            f.rng.uniform(0.0, OFF_FOUND),
        );
        // (the first whack of a fight lands, if it can: everybody has to see what it does; and whoever has just hit nothing but
        // the floor listens better)
        let s = &f.brain.marimba[k];
        q.found |= q.who == Who::Foe && (s.bars == 1 || s.misses > 0);
        let r = if q.found || q.kind == 3 { r1 } else { r };
        q.err = geom::scale(dirv(a), r);
        let dir = unit(aim(f, k, q, left));
        let back = geom::sub(me, geom::scale(dir, 1.4));
        let foes = q.who == Who::Foe && free(f, o);
        q.close = foes && gap(me, foe) < CLOSE;
        q.behind = foes && !q.close && q.kind != 3 && gap(back, foe) < 1.05;
        q.spot = foe;
        if q.close {
            q.found = true;
        }
    }
    let off = q.lock.unwrap_or_else(|| aim(f, k, q, left));
    let land = geom::add(me, off);
    let says = [0.0, 0.17, 0.33];
    if q.told < says.len() && b >= from + says[q.told] {
        q.told += 1;
        f.ev(
            "mb_wind",
            k as i64,
            vec![fv(land[0]), fv(land[1]), fv(t1), iv(code(q)), bv(q.found)],
        );
    }
    if q.lock.is_none() && b >= q.blow - 0.5 {
        q.lock = Some(off);
        f.ev("mb_lock", k as i64, vec![fv(land[0]), fv(land[1]), fv(t1)]);
        if q.who == Who::Foe && !q.close && !q.found {
            // (nobody steps aside in the last moment: it would only look like a miss that hurts)
            let r = head_r(&f.brain.marimba[k]) + 0.1;
            tells::publish(f, k, Shape::Circle { c: land, r }, t1 - 0.1);
        }
    }
    if q.who == Who::Foe {
        f.brain.marimba[k].guess = land;
    }
    // up and back, and it hangs there; then down in no time
    let dir = unit(off);
    let up = geom::sub(me, geom::scale(dir, BACK));
    if q.close {
        // (whoever is gone in the wink of an eye is not under it any more)
        let d = geom::sub(foe, q.spot);
        let far = geom::norm(d);
        let to = geom::add(q.spot, geom::scale(d, (FEELS * dt / far.max(1e-6)).min(1.0)));
        q.spot = toward(me, to, gap(me, to).min(FAR));
        close(f, k, q, b, from, up, dt);
    } else {
        let pull = 0.18 * smooth((b - from - 0.55) / 0.3);
        let back = geom::sub(up, geom::scale(dir, pull));
        steer(
            f,
            k,
            back,
            HIGH + 0.5 * pull,
            dt,
            mix(9.0, 34.0, smooth((b - from) / 0.6)),
        );
    }
    if q.behind && b >= from + 0.25 {
        q.behind = false;
        backswing(f, k, dir);
    }
    if left <= FALL {
        let down = if q.close { 1.35 } else { 0.5 };
        let to = if q.close { q.spot } else { land };
        falls(f, k, to, down, left, FALL);
    }
    if left <= 1e-9 {
        strike(f, k, q, land);
    }
}

/// The enemy is right in front of it: four pats to be sure, and the mallet hangs straight over it.
fn close(f: &mut Fight, k: usize, q: &mut Bar, b: f64, from: f64, up: V2, dt: f64) {
    let foe = f.balls[1 - k].p;
    while q.pats < 4 && b >= from + 0.2 * q.pats as f64 {
        let i = q.pats;
        q.pats += 1;
        if soft_blow(f, k, foe, DMG_PAT, "pat") {
            f.ev("mb_pat", k as i64, vec![iv(i as i64), fv(foe[0]), fv(foe[1])]);
        }
    }
    let u = (b - from) / 0.2;
    if u < 3.6 {
        // pat, pat, pat, pat
        let dip = dmath::sin(PI * u);
        steer(f, k, q.spot, 1.45 + 0.6 * dip * dip, dt, 45.0);
    } else {
        steer(f, k, up, HIGH, dt, 38.0);
    }
}

/// Whoever stands behind it gets the wind-up.
fn backswing(f: &mut Fight, k: usize, dir: V2) {
    let foe = f.balls[1 - k].p;
    let way = geom::scale(dir, -1.0);
    let hit = blow(f, k, foe, DMG_BACK, "backswing");
    whack(f, k, foe, if hit { 7 } else { 0 }, way);
    if hit {
        cone(f, k);
        sweets(f, k, foe, 1, 1.4);
        fling(f, k, way, 1.8, 0.9, 0.8);
    }
}

fn whack(f: &mut Fight, k: usize, at: V2, what: i64, way: V2) {
    f.ev(
        "mb_whack",
        k as i64,
        vec![fv(at[0]), fv(at[1]), iv(what), fv(way[0]), fv(way[1])],
    );
}

/// The enemy has been whacked, with a hard blow `code` at `at`: a cone, or the burst; and off it goes.
fn landed(f: &mut Fight, k: usize, code: i64, dmg: f64, how: &str, way: V2, short: bool) -> bool {
    let foe = f.balls[1 - k].p;
    let s = &f.brain.marimba[k];
    let burst = s.cones >= CONES;
    let (dmg, how, code) = if burst {
        (DMG_BURST, "burst", 2)
    } else {
        (dmg, how, code)
    };
    if !blow(f, k, foe, dmg, how) {
        whack(f, k, foe, 0, way);
        return false;
    }
    whack(f, k, foe, code, way);
    f.brain.marimba[k].misses = 0;
    if burst {
        let s = &mut f.brain.marimba[k];
        s.cones = 0;
        s.bursts += 1;
        s.four = true;
        let (n, big) = (s.bursts, size(s));
        f.ev("mb_burst", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(n), iv(big)]);
        sweets(f, k, foe, 14, 2.6);
        fling(f, k, way, 5.4, 1.5, 1.6);
        return true;
    }
    cone(f, k);
    sweets(f, k, foe, 2, 1.7);
    if code == 6 {
        // squashed flat, for half a beat
        take(f, k, foe);
        f.brain.marimba[k].does = 9;
    } else if short {
        fling(f, k, way, 1.3, 0.8, 0.7);
    } else {
        fling(f, k, way, 2.8, 1.0, 1.1);
    }
    true
}

/// The way an enemy flies that a head coming down at `land` has hit: away from the Marimba, and to the side it stood on.
fn off_centre(me: V2, land: V2, foe: V2) -> V2 {
    let out = unit(geom::sub(land, me));
    let aside = geom::dot(geom::sub(foe, land), perp(out));
    dirv(angle(out) + clamp(0.5 * aside, -0.44, 0.44))
}

/// The mallet comes down at `land`.
fn strike(f: &mut Fight, k: usize, q: &mut Bar, land: V2) {
    let land = if q.close { q.spot } else { land };
    let (o, t) = (1 - k, f.t);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let out = unit(geom::sub(land, me));
    q.struck = Some((t, land));
    let hr = head_r(&f.brain.marimba[k]);
    let reach = hr + radius(f, o) + 0.02;
    let a = f.rules.a;
    match q.who {
        Who::Post(i) => {
            whack(f, k, land, 3, out);
            boing(f, k, i);
            return;
        }
        Who::Dad => {
            whack(f, k, land, 4, out);
            bandage(f, k, 0);
            return;
        }
        Who::Foe => {}
    }
    if q.close && gap(q.spot, foe) < reach && free(f, o) {
        q.struck = Some((t, foe));
        landed(f, k, 6, DMG_ABOVE, "whack", unit(geom::sub(foe, me)), false);
        return;
    }
    if gap(land, foe) <= reach && (free(f, o) || !gripped(f, o)) {
        let (code, dmg) = if q.kind == 3 {
            (10, DMG_OPEN)
        } else {
            (1, DMG_WHACK[size(&f.brain.marimba[k]) as usize])
        };
        let way = off_centre(me, land, foe);
        q.struck = Some((t, foe));
        landed(f, k, code, dmg, "whack", way, q.again.is_some());
        return;
    }
    if q.again.is_some() {
        q.again = None;
    }
    if land[0].abs().max(land[1].abs()) > a - 0.1 {
        // beyond the ropes: the Dad, or the ropes themselves throw the head back
        let s = &f.brain.marimba[k];
        let found = dad_fits(s).is_some_and(|p| gap(p, land) < 1.1)
            && s.dad.is_some_and(|d| t > d.up && s.bars - d.bar >= WRONG_GAP);
        if found {
            whack(f, k, land, 4, out);
            bandage(f, k, 0);
        } else {
            whack(f, k, land, 5, out);
            q.again = Some((q.blow + 0.5, false));
        }
        return;
    }
    whack(f, k, land, 0, out);
    let s = &mut f.brain.marimba[k];
    s.misses += 1;
    if s.misses > 1 && gap(me, foe) < TURNS_ROUND {
        // (once is bad luck; the second time in a row it hears where the enemy has gone, and comes round with the back of the
        // mallet)
        q.again = Some((q.blow + 0.5, true));
        q.end = q.end.max(q.blow + 1.4);
        return;
    }
    s.stuck = Some(land);
    s.holder = 4;
}

/// The corner post `i` bends, grows a cone and lets go: a twang runs down both of its ropes.
fn boing(f: &mut Fight, k: usize, i: usize) {
    let t = f.t;
    let at = geom::scale(CORNERS[i], f.rules.a);
    let foe = f.balls[1 - k].p;
    let near = (0..2).any(|ax| {
        let along = (foe[1 - ax] - at[1 - ax]).abs();
        (foe[ax] - at[ax]).abs() < TWANG_R && along < TWANG_L + 0.3
    });
    f.ev("mb_boing", k as i64, vec![iv(i as i64), fv(at[0]), fv(at[1]), bv(near)]);
    f.ev(
        "mb_cone",
        k as i64,
        vec![iv(1), fv(at[0]), fv(at[1]), iv(1), iv(i as i64)],
    );
    if near {
        f.brain.marimba[k].twang = Some((t + TWANG_S, i));
    }
}

/// A twang that has run down the ropes, at whoever stands by them.
pub(super) fn twang(f: &mut Fight, k: usize) {
    let Some((t, i)) = f.brain.marimba[k].twang else { return };
    if f.t < t {
        return;
    }
    f.brain.marimba[k].twang = None;
    let foe = f.balls[1 - k].p;
    if blow(f, k, foe, DMG_TWANG, "twang") {
        let way = geom::sub(geom::scale(foe, -0.4), CORNERS[i]);
        f.knock(1 - k, way, 0.7);
    }
}

/// After the blow: the head stays a moment, comes round again if there is an again, and it feels for its sweets.
fn after(f: &mut Fight, k: usize, q: &mut Bar, b: f64, dt: f64) {
    let o = 1 - k;
    let Some((t1, land)) = q.struck else { return };
    let beat = f.rules.beat;
    let me = f.balls[k].p;
    if f.brain.marimba[k].does == 9 && f.t > t1 + 0.55 * beat {
        let way = geom::sub(f.balls[o].p, me);
        release(f, k, way, 0.8);
    }
    if f.brain.marimba[k].stuck.is_some() {
        let ring = 0.05 * dmath::exp(-9.0 * (f.t - t1)) * dmath::sin(60.0 * (f.t - t1));
        steer(f, k, land, 0.3 + ring, dt, 60.0);
        return;
    }
    if let Some((at, hand)) = q.again {
        let from = q.blow + 0.2;
        let foe = f.balls[o].p;
        let a0 = angle(geom::sub(land, me));
        // round the back: the long way to where the enemy is now
        let a1 = angle(geom::sub(foe, me));
        let sweep = if hand {
            geom::wrap(a1 - a0)
        } else {
            (q.side * (a1 - a0)).rem_euclid(TAU) * q.side
        };
        let u = clamp((b - from) / (at - from), 0.0, 1.0);
        let r = mix(gap(land, me).min(2.2), clamp(gap(foe, me), 1.2, 2.1), u);
        let z = 0.8 + 0.8 * arch(u);
        steer(
            f,
            k,
            geom::add(me, geom::scale(dirv(a0 + sweep * u * u), r)),
            z,
            dt,
            55.0,
        );
        if b + 1e-9 < at {
            return;
        }
        q.again = None;
        q.struck = Some((f.t, foe));
        q.felt = false;
        let reach = 2.1 + head_r(&f.brain.marimba[k]) + radius(f, o);
        if gap(me, foe) <= reach && (free(f, o) || f.brain.marimba[k].foe.is_some()) {
            let turn = if hand { sweep.signum() } else { q.side };
            let out = unit(geom::sub(foe, me));
            let way = geom::add(out, geom::scale(perp(out), 0.8 * turn));
            let (code, dmg, how) = if hand {
                (8, DMG_HAND * DMG_WHACK[size(&f.brain.marimba[k]) as usize], "backhand")
            } else {
                (11, DMG_ROPE, "off_rope")
            };
            landed(f, k, code, dmg, how, way, false);
            q.end = q.end.max(at + 0.9);
        }
        return;
    }
    if f.t < t1 + STAYS {
        return;
    }
    if !q.felt && f.t > t1 + 0.45 * beat && q.kind != 3 {
        q.felt = true;
        let at = geom::add(me, geom::scale(unit(geom::sub(land, me)), 0.95));
        f.ev("mb_feel", k as i64, vec![fv(at[0]), fv(at[1])]);
    }
    shoulder(f, k, dt, 8.0);
}

/// The bar after a burst: four mallets, C, E, G, C.
fn four(f: &mut Fight, k: usize, q: &mut Bar, b: f64) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    f.brain.marimba[k].guess = foe;
    let next = FOUR.get(q.four).copied();
    let last = if q.four == 0 { 0.0 } else { FOUR[q.four - 1] };
    let Some(at) = next else {
        // (the last one is down)
        shoulder(f, k, f.rules.dt, 6.0);
        if !q.felt && b > 3.45 {
            q.felt = true;
            let p = toward(me, foe, 0.95);
            f.ev("mb_feel", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        return;
    };
    let to = geom::sub(foe, me);
    let d = clamp(geom::norm(to), 1.2, 2.2);
    let there = toward(me, foe, d);
    let u = clamp((b - last) / (at - last), 0.0, 1.0);
    let up = toward(me, foe, -0.5);
    let down = smooth((u - 0.72) / 0.28);
    put_head(
        f,
        k,
        lerp(up, there, down),
        mix(mix(1.0, 3.1, settle(u / 0.6)), 0.9, down),
    );
    if b + 1e-9 < at {
        return;
    }
    let i = q.four;
    q.four += 1;
    let hit = gap(there, foe) <= head_r(&f.brain.marimba[k]) + radius(f, o)
        && !gripped(f, o)
        && blow(f, k, foe, DMG_FOUR, "four");
    whack(f, k, there, if hit { 9 } else { 0 }, unit(to));
    if !hit {
        return;
    }
    if i % 2 == 1 {
        cone(f, k);
        sweets(f, k, foe, 1, 1.5);
    }
    if i == 3 {
        fling(f, k, to, 1.8, 0.9, 0.8);
    } else if !f.balls[o].carried {
        f.knock(o, to, 0.3);
    }
}

/// It has stepped on a sweet itself: across the ring, mallet first.
fn slide(f: &mut Fight, k: usize, q: &mut Bar, dt: f64) {
    let Some((_, way, t0)) = q.slides else { return };
    let o = 1 - k;
    let lim = f.rules.a - radius(f, k);
    let me = f.balls[k].p;
    if q.struck.is_some() {
        shoulder(f, k, dt, 6.0);
        return;
    }
    let to = geom::add(me, geom::scale(way, SLIDER_V * dt));
    let stops = to[0].abs().max(to[1].abs()) >= lim || f.t > t0 + SLIDER * f.rules.beat;
    let to = inside(to, lim);
    carry_me(f, k, to);
    f.brain.marimba[k].me_z = 0.0;
    let head = geom::add(to, geom::scale(way, 1.5));
    put_head(f, k, head, 0.7);
    f.brain.marimba[k].guess = head;
    let foe = f.balls[o].p;
    let near = geom::seg_pt(foe, to, head);
    if gap(near, foe) < head_r(&f.brain.marimba[k]) + radius(f, o) && !gripped(f, o) {
        q.struck = Some((f.t, foe));
        set_down(f, k);
        landed(f, k, 12, DMG_SLIDER, "slider", way, false);
        return;
    }
    if stops {
        q.struck = Some((f.t, head));
        set_down(f, k);
    }
}

/// How it moves in a bar.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let s = &f.brain.marimba[k];
    let guess = s.guess;
    let q = s.bar?;
    let b = (f.t - q.t0) / v.beat;
    let still = go(v, v.me, 0.0);
    // the place `d` from where it believes its enemy is, on its own side of it
    let before = |at: V2, d: f64| toward(at, v.me, d);
    Some(if q.kind == 2 {
        if b < FOUR[3] {
            go(v, before(v.foe, 1.7), 1.25)
        } else {
            still
        }
    } else if q.kind == 3 {
        if b < 0.55 {
            go(v, before(geom::add(v.foe, geom::scale(v.foe_v, 0.1)), 2.05), 1.6)
        } else {
            still
        }
    } else if b < 1.0 {
        if q.kind == 1 {
            still
        } else {
            go(v, before(guess, 1.4), 0.55)
        }
    } else if b < q.blow - 1.0 {
        let d = if q.who == Who::Foe { 2.0 } else { 2.3 };
        let w = go(v, before(guess, d), 1.3);
        // (it is dizzy)
        let reel = 0.5 * dmath::sin(TAU * 1.5 * (b - 1.0)) * q.side;
        Want {
            dir: unit(geom::add(w.dir, geom::scale(perp(w.dir), reel))),
            ..w
        }
    } else if q.struck.is_none() && b < q.blow - 0.5 {
        go(v, before(guess, 2.05), 0.35)
    } else {
        still
    })
}
