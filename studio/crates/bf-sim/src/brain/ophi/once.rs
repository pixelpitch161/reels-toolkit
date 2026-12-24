//! The two things that happen to it once in a fight. **It plays dead** ([`Dead`]): in the bar after the first hit that
//! stings it it flops on its back; an eye opens; it rolls over and goes on. **It grows out of its skin** ([`Skin`]): from
//! its eighth key on the old one is loose; the enemy's next hit lands on it, it is empty, and the snake sits behind the
//! enemy ([`spared`], [`moult`]).

use super::{EDGE, U, fv, inside, on, stopped, turned, unit, whip};
use crate::fight::{Fight, radius};
use crate::geom;

/// It plays dead after one hit of this many hit points, or under this share of its health, or, if neither has come by
/// then, after any hit from an enemy under that share of its own; the beats of it: the eye opens, it rolls over. How much
/// of a hit lands on it meanwhile.
pub(super) const STUNG: f64 = 8.0;
pub(super) const HALF: f64 = 0.5;
pub(super) const THIRD: f64 = 0.35;
const EYE: f64 = 1.5;
const ROLLS: f64 = 2.0;
pub(super) const POSSUM: f64 = 0.6;
/// A hit this small (hit points) does not waste its old skin on; how far behind the enemy it sits then.
const SCRATCH: f64 = 0.4;
const BEHIND: f64 = 2.5;

/// Whether it has played dead yet: not yet, in the next bar, since when, and it has been.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Dead {
    #[default]
    Not,
    Due,
    Since(f64),
    Been,
}

/// Its old skin: it still fits, it is loose, a hit has just landed on it, it is gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Skin {
    #[default]
    Fits,
    Loose,
    Struck,
    Shed,
}

/// [`Fight::damage`] asks whether a hit of `dmg` on fighter `k` comes to nothing: its ball is Medusa's jewel, or what is
/// hit is its old skin, which is empty.
pub fn spared(f: &mut Fight, k: usize, dmg: f64, kind: &str) -> bool {
    if !on(f, k) {
        return false;
    }
    let s = &f.brain.ophi[k];
    if s.away || s.skin == Skin::Struck {
        return true;
    }
    let side = f.rules.dmg_side.map_or(1.0, |side| side[1 - k]);
    // (not in the middle of a strike: the head is out, and that is no empty skin)
    let still = s.special.is_none() && s.whip.as_ref().is_none_or(whip::Whip::rests);
    if s.skin == Skin::Loose
        && still
        && kind != "rope_slam"
        && !stopped(f, k)
        && dmg * f.rules.dmg_scale * side >= SCRATCH
    {
        f.brain.ophi[k].skin = Skin::Struck;
        return true;
    }
    false
}

/// It has grown out of its skin: what was hit is empty, and the snake, one bend longer, sits behind the enemy.
pub(super) fn moult(f: &mut Fight, k: usize) {
    if f.brain.ophi[k].skin != Skin::Struck {
        return;
    }
    if stopped(f, k) {
        f.brain.ophi[k].skin = Skin::Loose;
        return;
    }
    let (skin, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let line = unit(geom::sub(foe, skin));
    let line = if geom::norm(line) > 0.5 { line } else { U };
    // straight behind it, or as near to that as the ropes let it
    let lim = f.rules.a - radius(f, k) - EDGE;
    let behind = |i: i32| {
        let a = 0.35 * f64::from((i + 1) / 2) * if i % 2 == 0 { 1.0 } else { -1.0 };
        geom::add(foe, geom::scale(turned(line, a), BEHIND))
    };
    let to = (0..18)
        .map(behind)
        .find(|q| q[0].abs() <= lim && q[1].abs() <= lim)
        .unwrap_or(geom::scale(foe, -0.5));
    let to = inside(f, to, radius(f, k) + EDGE);
    let b = &mut f.balls[k];
    b.p = to;
    b.boost = 0.0;
    f.ev(
        "op_skin",
        k as i64,
        vec![fv(skin[0]), fv(skin[1]), fv(to[0]), fv(to[1])],
    );
    let s = &mut f.brain.ophi[k];
    s.skin = Skin::Shed;
    s.doubled = false;
    if let Some(w) = &mut s.whip {
        w.moved(to);
    }
}

/// The bar in which it plays dead begins, at `t0`.
pub(super) fn flop(f: &mut Fight, k: usize, t0: f64) {
    let beat = f.rules.beat;
    f.brain.ophi[k].dead = Dead::Since(t0);
    let data = vec![fv(t0), fv(t0 + EYE * beat), fv(t0 + ROLLS * beat)];
    f.ev("op_dead", k as i64, data);
}

/// What this step has cost it, how the enemy moves, and whether that hit was one to play dead after.
pub(super) fn watch(f: &mut Fight, k: usize, dt: f64) {
    let (hp, foe, weak) = (f.balls[k].hp, f.balls[1 - k].p, f.balls[1 - k].hp < THIRD * f.rules.hp);
    let (full, t, beat) = (f.rules.hp, f.t, f.rules.beat);
    let s = &mut f.brain.ophi[k];
    s.lost = (s.hp - hp).max(0.0);
    s.hp = hp;
    if let Some(p) = s.foe_p {
        let v = geom::scale(geom::sub(foe, p), 1.0 / dt);
        // (a jump is no pace)
        s.foe_v = if geom::norm(v) < 25.0 { v } else { [0.0; 2] };
    }
    s.foe_p = Some(foe);
    if s.dead == Dead::Not && (s.lost >= STUNG || hp < HALF * full || weak && s.lost > 0.0) {
        s.dead = Dead::Due;
    }
    if matches!(s.dead, Dead::Since(t0) if t >= t0 + ROLLS * beat) {
        s.dead = Dead::Been;
    }
}
