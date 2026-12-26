//! SNAKE, its level 3 special, 14 beats: the ring is the computer game, five squares by five. Its ball sits in a corner,
//! and the snake fills one square after another, a square on every note of the *Mountain King* ([`FILLS`]), on one of six
//! routes or its mirror image ([`ROUTES`]). A filled square is a wall. What is left of a route is always one piece, so the
//! enemy is always in it; and at last it is in the only square there is.
//!
//! Then the snake looks at the enemy, at its own ball, and at us. What it bites is no matter of dice: the enemy, and it
//! leaves with all its keys; or, if the enemy has hurt it for [`FORK`] or more meanwhile, its own ball, and it is as small
//! as it was. An enemy that is not in the last square after all is left alone.
//!
//! Events: `opb_start` (t0, the corner's signs, the route as text, 1 if the first square was free), `opb_step` (which
//! square is full now, 1 to 24), `opb_shove` (x, y), `opb_look` (when, the last square's middle x, y, 1 if the enemy is in
//! it), `opb_bite` (1 the enemy or 0 its own ball, x, y), `opb_pop` (x, y, way x, y, when the ropes slam it), `opb_end` (1
//! if it ran to its end). Hits: `shove`, `gulp`, `pop`.

use bf_core::event::Value;

use super::{
    FEWEST, MOST, between, bv, clamp, dirv, dist, done, footed, free, fv, gain, gone, hit, iv, put_down, smooth, stand,
    take, throw, to_rope, unit,
};
use crate::ball::Slot;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The routes, square by square from the ball's corner, each square as its two numbers along the two ropes that meet
/// there; the last one is the enemy's. The two whose last square lies beside the ball come up twice as often: there the
/// snake's look goes to and fro.
pub const ROUTES: [(&str, f64); 6] = [
    ("00102030404142434434241404030201112131323323131222", 1.0),
    ("00102030404131211101021222324243332313030414243444", 1.0),
    ("00010203041424344443332313122232424140303121111020", 2.0),
    ("00102030404142434434241404031323333231212212020111", 2.0),
    ("00010203041413121110203040414243443424232221313233", 1.0),
    ("00102030404131211101020304141312223242434434332324", 1.0),
];
/// The beat on which each of the 24 squares is full.
pub const FILLS: [f64; 24] = [
    0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 4.25, 4.5, 5.0, 5.25, 5.5, 6.0, 6.25, 6.5, 6.75, 7.0, 7.25, 7.5, 7.75, 8.0,
    8.5, 9.0,
];
/// A route may be taken if it comes to the enemy's square as this number or later.
const LATE: usize = 15;
/// From this beat on the enemy's own way leads to the last square; it is in it, whatever it is, on this one.
const LEADS: f64 = 6.0;
const SITS: f64 = 9.0;
/// The look; the bite; the pop; the end.
const LOOKS: f64 = 9.5;
const BITES: f64 = 12.0;
const POPS: f64 = 13.0;
const ENDS: f64 = 14.0;
/// How far a ball has room to either side in the middle of a square between two walls (of the squares' width).
const PLAY: f64 = 0.15;
/// How long the head takes to push the enemy out of its way (seconds), and how often that costs it something.
const PUSH: f64 = 0.12;
const PUSHES: i64 = 3;
/// How fast it is led (units a second).
const LEAD: f64 = 2.6;
/// So much from the enemy meanwhile (hit points), and it bites itself.
const FORK: f64 = 14.0;
/// How much of a hit lands on its ball in the corner.
pub(super) const GUARD: f64 = 0.8;
/// Damage, of 100 HP.
const DMG_SHOVE: f64 = 1.5;
const DMG_GULP: f64 = 6.0;
const DMG_POP: f64 = 11.0;
/// Beats from its start to the next one: after a bite, and when it caught nothing.
const AGAIN: f64 = 72.0;
const SOON: f64 = 24.0;

/// A square of the board.
pub(super) type Square = [usize; 2];

/// The special under way.
#[derive(Clone, Debug)]
pub struct Board {
    pub(super) t0: f64,
    /// Where its ball set out from; the signs of its corner.
    from: V2,
    corner: V2,
    route: Vec<Square>,
    /// Squares filled so far.
    full: usize,
    /// The square the enemy was last in, and where; a push it is given: from, to, since when.
    at: Square,
    place: V2,
    push: Option<(V2, V2, f64)>,
    pushes: i64,
    /// What the enemy has done to it meanwhile.
    hurt: f64,
    looked: bool,
    /// Whom it has bitten: the enemy, itself, nobody.
    bitten: Option<Option<bool>>,
    popped: bool,
}

/// The squares of route `i`, or of its mirror image.
pub(super) fn squares(i: usize, mirror: bool) -> Vec<Square> {
    let digit = |c: u8| usize::from(c.wrapping_sub(b'0')).min(4);
    ROUTES[i]
        .0
        .as_bytes()
        .chunks(2)
        .map(|c| {
            let (u, v) = (digit(c[0]), digit(c[c.len() - 1]));
            if mirror { [v, u] } else { [u, v] }
        })
        .collect()
}

/// A square's width.
fn wide(f: &Fight) -> f64 {
    f.rules.a / 2.5
}

/// The middle of square `q` on the board of `corner`.
fn middle(f: &Fight, corner: V2, q: Square) -> V2 {
    let s = wide(f);
    [0, 1].map(|ax| corner[ax] * (2.0 - q[ax] as f64) * s)
}

/// The square `p` is in.
fn square(f: &Fight, corner: V2, p: V2) -> Square {
    let s = wide(f);
    [0, 1].map(|ax| clamp((2.5 - corner[ax] * p[ax] / s).floor(), 0.0, 4.0) as usize)
}

/// The square's neighbours along the ropes.
fn beside(q: Square) -> impl Iterator<Item = Square> {
    [(0, 1), (0, -1), (1, 1), (1, -1)]
        .into_iter()
        .filter_map(move |(ax, d)| {
            let mut n = q;
            n[ax] = q[ax].checked_add_signed(d).filter(|&c| c < 5)?;
            Some(n)
        })
}

impl Board {
    /// The square's number on the route, from 0.
    fn number(&self, q: Square) -> usize {
        self.route.iter().position(|&r| r == q).unwrap_or(0)
    }

    /// Whether square `q` is still free; the one the head is just coming into is not.
    fn open(&self, q: Square, coming: bool) -> bool {
        self.number(q) >= self.full + usize::from(coming)
    }

    /// Where the enemy ends up.
    fn last(&self) -> Square {
        self.route.last().copied().unwrap_or([2, 2])
    }

    /// The next square from `q` on the shortest way through the free ones to the last.
    fn onward(&self, q: Square, coming: bool) -> Square {
        let last = self.last();
        let mut seen = vec![last];
        let mut i = 0;
        while i < seen.len() {
            let z = seen[i];
            i += 1;
            for n in beside(z) {
                if n == q {
                    return z;
                }
                if self.open(n, coming) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
        }
        q
    }
}

/// It begins on the beat `t0`: from the corner nearest its ball that the enemy leaves room at, on a route that comes to
/// the enemy late.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) -> Board {
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let mut corners = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]];
    corners.sort_by(|a, b| dist(me, middle(f, *a, [0, 0])).total_cmp(&dist(me, middle(f, *b, [0, 0]))));
    let clear = |c: &V2| {
        let q = square(f, *c, foe);
        q[0] + q[1] >= 2
    };
    let found = corners.iter().find(|c| clear(c));
    let (corner, room) = (*found.unwrap_or(&corners[0]), found.is_some());
    let at = square(f, corner, foe);
    let mut all: Vec<(f64, Vec<Square>)> = Vec::with_capacity(12);
    for (i, &(_, worth)) in ROUTES.iter().enumerate() {
        for mirror in [false, true] {
            let route = squares(i, mirror);
            let number = route.iter().position(|&q| q == at).unwrap_or(0) + 1;
            all.push((if number >= LATE { worth } else { 1e-6 }, route));
        }
    }
    let mut dice = f.rng.random() * all.iter().map(|r| r.0).sum::<f64>();
    let pick = all.iter().position(|r| {
        dice -= r.0;
        dice <= 0.0
    });
    let route = all.swap_remove(pick.unwrap_or(0)).1;
    let text: String = route.iter().map(|q| format!("{}{}", q[0], q[1])).collect();
    let data = vec![
        fv(t0),
        iv(corner[0] as i64),
        iv(corner[1] as i64),
        Value::Str(text),
        bv(room),
    ];
    f.ev("opb_start", k as i64, data);
    Board {
        t0,
        from: me,
        corner,
        route,
        full: 0,
        at,
        place: foe,
        push: None,
        pushes: 0,
        hurt: 0.0,
        looked: false,
        bitten: None,
        popped: false,
    }
}

/// Its step; `None` when it is over.
pub(super) fn step(f: &mut Fight, k: usize, mut s: Board, _dt: f64) -> Option<Board> {
    let beat = f.rules.beat;
    let x = (f.t - s.t0) / beat + 1e-9;
    let home = middle(f, s.corner, [0, 0]);
    stand(f, k, between(s.from, home, smooth(x / 0.8)));
    if x < BITES {
        s.hurt += f.brain.ophi[k].lost;
    }
    while s.full < FILLS.len() && x >= FILLS[s.full] {
        s.full += 1;
        f.ev("opb_step", k as i64, vec![iv(s.full as i64)]);
    }
    let last = middle(f, s.corner, s.last());
    if x >= SITS && !s.popped {
        // the last square: it is in it, or as soon as it can be taken
        if f.brain.ophi[k].hand.is_some() || free(f, 1 - k) {
            let p = f.balls[1 - k].p;
            let near = between(p, last, clamp((x - SITS) / 0.5, 0.05, 1.0));
            take(f, k, near);
            f.brain.ophi[k].foe = 6;
        }
    }
    if !s.looked && x >= LOOKS {
        s.looked = true;
        let here = caught(f, k, &s);
        let t = s.t0 + LOOKS * beat;
        f.ev("opb_look", k as i64, vec![fv(t), fv(last[0]), fv(last[1]), bv(here)]);
    }
    if s.bitten.is_none() && x >= BITES {
        s.bitten = Some(bite(f, k, &s, last));
    }
    if !s.popped && x >= POPS {
        s.popped = true;
        pop(f, k, &s, last);
    }
    if x >= ENDS {
        let after = if s.bitten.flatten().is_some() { AGAIN } else { SOON };
        done(f, k, s.t0, Slot::Unlock2, after);
        f.ev("opb_end", k as i64, vec![iv(1)]);
        return None;
    }
    Some(s)
}

/// Whether the enemy is in the last square, in its hands or on its own feet.
fn caught(f: &Fight, k: usize, s: &Board) -> bool {
    let o = 1 - k;
    let here = square(f, s.corner, f.balls[o].p) == s.last();
    f.brain.ophi[k].hand.is_some() || here && !f.balls[o].held && !gone(f, o)
}

/// It has looked at the enemy, at its own ball and at us: what it bites now.
fn bite(f: &mut Fight, k: usize, s: &Board, last: V2) -> Option<bool> {
    if s.hurt >= FORK {
        // itself: it is the little snake of the first bar again
        let me = f.balls[k].p;
        f.ev("opb_bite", k as i64, vec![iv(0), fv(me[0]), fv(me[1])]);
        let side = f.rules.dmg_side.map_or(1.0, |side| side[1 - k]);
        let scale = f.rules.dmg_scale * side * f.balls[k].guard;
        let left = f.balls[k].hp - super::LEFT;
        let dmg = DMG_GULP.min(left.max(0.0) / scale.max(1e-6));
        f.damage(1 - k, k, dmg, "gulp", me, 0);
        f.brain.ophi[k].keys = FEWEST;
        return Some(false);
    }
    if !caught(f, k, s) {
        return None;
    }
    f.ev("opb_bite", k as i64, vec![iv(1), fv(last[0]), fv(last[1])]);
    hit(f, k, DMG_GULP, "gulp", last, false);
    gain(f, k, MOST);
    Some(true)
}

/// The enemy leaves the board like a cork, over the lanes, the longest way there is; or it is let go.
fn pop(f: &mut Fight, k: usize, s: &Board, last: V2) {
    let me = f.balls[k].p;
    if s.bitten.flatten() != Some(true) {
        let way = geom::sub(last, me);
        put_down(f, k, way);
        return;
    }
    let r = radius(f, 1 - k);
    let first = f.rng.uniform(0.0, 0.4);
    // (not through its own ball)
    let past = |w: V2| {
        let to = geom::sub(me, last);
        let along = geom::dot(to, w);
        along < 0.0 || dist(to, geom::scale(w, along)) > r + radius(f, k) + 0.05
    };
    let mut best = (f64::MIN, unit(geom::sub(last, me)));
    for i in 0..16 {
        let w = dirv(first + 0.4 * f64::from(i));
        let room = to_rope(f, last, w, r).min(5.0);
        if past(w) && room > best.0 {
            best = (room, w);
        }
    }
    let way = best.1;
    hit(f, k, DMG_POP, "pop", last, true);
    let slam = throw(f, k, way, s.t0 + POPS * f.rules.beat);
    let data = vec![
        fv(last[0]),
        fv(last[1]),
        fv(way[0]),
        fv(way[1]),
        fv(slam.unwrap_or(0.0)),
    ];
    f.ev("opb_pop", k as i64, data);
}

/// The end of a step: the filled squares are walls, the head pushes the enemy on before it, and at last its own way leads
/// to the square that is left.
pub(super) fn keep(f: &mut Fight, k: usize, s: &mut Board, dt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    let x = (f.t - s.t0) / beat;
    // (one that rides on something of its own is carried by that, and stopped like any other)
    if x >= POPS || f.brain.ophi[k].hand.is_some() || f.balls[o].held || gone(f, o) {
        s.push = None;
        s.place = f.balls[o].p;
        return;
    }
    if let Some((from, to, t0)) = s.push {
        let u = (f.t - t0) / PUSH;
        s.place = between(from, to, clamp(u, 0.0, 1.0));
        f.balls[o].p = s.place;
        if u >= 1.0 {
            s.push = None;
            s.at = square(f, s.corner, to);
        }
        return;
    }
    // the head is all but in the next square
    let coming = s.full < FILLS.len() && f.t + PUSH >= s.t0 + FILLS[s.full] * beat;
    let p = f.balls[o].p;
    let mut at = square(f, s.corner, p);
    if at != s.at && !(s.open(at, coming) && (beside(s.at).any(|n| n == at) || footed(f, o))) {
        // through a wall, or over a corner
        at = s.at;
    }
    if !s.open(at, coming) {
        shove(f, k, s, at, coming);
        return;
    }
    s.at = at;
    if x >= LEADS {
        lead(f, k, s, at, coming, dt);
    }
    walls(f, o, s, at, coming);
    s.place = f.balls[o].p;
}

/// The head pushes the enemy out of its way, into the free square beside it that it will fill last.
fn shove(f: &mut Fight, k: usize, s: &mut Board, at: Square, coming: bool) {
    let o = 1 - k;
    let near = beside(at).filter(|&q| s.open(q, coming)).max_by_key(|&q| s.number(q));
    // (nothing free beside it: it was set down on the snake; the nearest square that is)
    // (from where the walls had it, wherever its own step has taken it meanwhile)
    let p = f.balls[o].p;
    let p = if dist(p, s.place) > 0.25 { s.place } else { p };
    f.balls[o].p = p;
    let far = |q: &Square| dist(p, middle(f, s.corner, *q));
    let to = near.or_else(|| {
        let open = s.route.iter().copied().filter(|&q| s.open(q, coming));
        open.min_by(|a, b| far(a).total_cmp(&far(b)))
    });
    let to = middle(f, s.corner, to.unwrap_or(s.last()));
    let v = f.rules.v;
    s.push = Some((p, to, f.t));
    if dist(p, to) > 0.05 {
        f.balls[o].v = geom::scale(unit(geom::sub(to, p)), v);
    }
    f.balls[o].boost = 0.0;
    s.pushes += 1;
    f.ev("opb_shove", k as i64, vec![fv(p[0]), fv(p[1])]);
    if s.pushes <= PUSHES {
        hit(f, k, DMG_SHOVE, "shove", p, false);
    }
}

/// The enemy's way leads on to the last square.
fn lead(f: &mut Fight, k: usize, s: &Board, at: Square, coming: bool, dt: f64) {
    let o = 1 - k;
    let to = middle(f, s.corner, if at == s.last() { at } else { s.onward(at, coming) });
    let way = geom::sub(to, f.balls[o].p);
    let left = geom::norm(way);
    if left > 0.05 {
        let step = (LEAD * dt).min(left);
        f.balls[o].p = geom::add(f.balls[o].p, geom::scale(way, step / left));
        let v = geom::norm(f.balls[o].v);
        f.balls[o].v = geom::scale(way, v / left);
    }
}

/// The walls of the square the enemy is in keep it there.
fn walls(f: &mut Fight, o: usize, s: &Board, at: Square, coming: bool) {
    let (m, play) = (middle(f, s.corner, at), PLAY * wide(f));
    for ax in 0..2 {
        // (along this axis a square's number falls toward the ball's corner)
        for d in [1, -1_isize] {
            let next = at[ax].checked_add_signed(d).filter(|&c| c < 5);
            let open = next.is_some_and(|c| {
                let mut q = at;
                q[ax] = c;
                s.open(q, coming)
            });
            if open {
                continue;
            }
            let out = -s.corner[ax] * d as f64;
            let b = &mut f.balls[o];
            if (b.p[ax] - m[ax]) * out > play {
                b.p[ax] = m[ax] + out * play;
                b.v[ax] = -out * b.v[ax].abs();
            }
        }
    }
}
