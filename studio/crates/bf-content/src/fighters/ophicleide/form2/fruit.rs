//! FORBIDDEN FRUIT in the picture: a tree grows in the ring, the snake winds up its trunk with an apple hanging from its mouth. The
//! enemy bites; or it does not, and gets the apple thrown at it; or the snake cannot resist and bites it itself. A cloud looks for the
//! one who did it, the snake points at the enemy, and the bolt strikes. From then on the enemy wears a fig leaf.

use bf_core::dmath::{self as dm, PI, TAU};

use super::actor::{Actor, CALM, Face, Goal, Scene, glance};
use super::canvas::{Canvas, Pt, whole};
use super::head::{Jaw, Lips, Pose};
use super::props::{self, Bite};
use super::show::Apple;
use super::spine::{P2, V, apart, go, lerp, long, ring, round, seen, way};
use super::stage::{Set, Shot, shade};

/// Beats: the tree is up; it is gone again after the end.
const GROWN: f64 = 0.6;
const SINKS: f64 = 0.7;
/// The snake is up the trunk.
const WOUND: f64 = 0.95;
/// How far the snake's body goes round the trunk, to the side and to the front; how high each turn is; how many.
const TRUNK: (f64, f64) = (23.0, 9.0);
const RISES: f64 = 25.0;
const TURNS: f64 = 2.0;
/// Where the apple hangs, from the middle of a ball that bites it (away from the tree).
const HANGS: P2 = (-20.0, -22.0);
/// From the middle of the apple to the tip of its stalk.
const STALK: P2 = (1.0, -11.0);
/// How long the enemy wears the leaf (beats), and from when on a rope takes it off.
const WORN: f64 = 16.0;
const LOOSE: f64 = 8.0;
/// How high the cloud floats over the foot of the tree.
const CLOUD: f64 = 168.0;
/// From the middle of the enemy's ball to the joint of the neck, so that all of the head is to be seen.
const ROOM: f64 = 58.0;
/// The pupils, up at the cloud.
const UP: Pt = (0, -2);

/// The moments of one of them (beats from its start).
struct Beats {
    crime: f64,
    /// The cloud comes; the snake points; the shadow has the enemy; the bolt.
    cloud: f64,
    points: f64,
    locks: f64,
    bolt: f64,
}

fn beats(q: &Apple) -> Beats {
    if q.first {
        Beats {
            crime: 3.0,
            cloud: 5.0,
            points: 6.0,
            locks: 7.0,
            bolt: 8.0,
        }
    } else {
        Beats {
            crime: 1.5,
            cloud: 2.9,
            points: 3.5,
            locks: 4.0,
            bolt: 5.0,
        }
    }
}

/// From when to when the apple is on its way to the enemy, if it does not come for it.
fn flies(q: &Apple) -> Option<(f64, f64)> {
    match (q.first, q.crime.0) {
        (true, 3) => Some((3.05, 3.5)),
        (false, 2) => Some((2.5, 3.0)),
        _ => None,
    }
}

// ---- the snake ---------------------------------------------------------------------------------------------------------------

/// Where the joint of its neck is when the apple hangs where it should.
fn holds(s: &Scene<'_>, q: &Apple, pose: Pose) -> P2 {
    let (h, m) = (s.still.ball(q.hangs, 0.0).mid(), pose.mouth(Jaw::Shut));
    (
        h.0 + q.side * HANGS.0 + STALK.0 - f64::from(m.0),
        h.1 + HANGS.1 + STALK.1 - f64::from(m.1),
    )
}

/// The joint `j` with the head kept clear of an enemy that stands in front of it: the ball would hide the face. It goes up and
/// back, `need` pixels from the ball's middle.
fn clear(j: P2, foe: P2, need: f64) -> P2 {
    let before = ((foe.1 - j.1 + 16.0) / 16.0).clamp(0.0, 1.0);
    let (to, far) = way(foe, (j.0, j.1.min(foe.1 - 14.0)));
    let short = (need - far).max(0.0) * before;
    (j.0 + to.0 * short, j.1 + to.1 * short)
}

/// Up the trunk to the joint `j`: from the ball round the front, twice round and out.
fn climbs(s: &Scene<'_>, q: &Apple, j: P2, neck: P2, u: f64) -> Vec<V> {
    let foot = s.still.floor(q.foot);
    let mut c: Vec<V> = Vec::new();
    let n = (TURNS * 8.0) as usize;
    for i in 0..=n {
        let v = i as f64 / 8.0;
        let a = 0.5 * PI - TAU * v;
        c.push([
            foot.0 + q.side * TRUNK.0 * dm::cos(a),
            foot.1 + TRUNK.1 * dm::sin(a),
            6.0 + RISES * v,
        ]);
    }
    let row = foot.1 + TRUNK.1 + 3.0;
    let seen_at = |x: f64, y: f64| [x, row, row - y];
    c.push(seen_at(j.0 + neck.0 * 10.0, j.1 + neck.1 * 10.0));
    c.push(seen_at(j.0, j.1));
    let c = round(&c);
    // it follows its own nose: so much of the way it has come
    let all = long(&c);
    let gone = (all * u).max(24.0);
    let mut way = Vec::new();
    let mut arc = 0.0;
    for w in c.windows(2) {
        if arc > gone {
            break;
        }
        way.push(w[0]);
        arc += apart(seen(w[0]), seen(w[1]));
    }
    if u >= 1.0 {
        way.push(c[c.len() - 1]);
    }
    let left = (s.long - gone.min(all)).max(30.0);
    let mut out = ring(&s.me, left, -q.side);
    out.extend(way);
    out
}

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, q: &Apple) -> Option<Goal> {
    let (x, b) = ((s.t - q.t0) / s.show.beat, beats(q));
    let side = Pose::facing(if q.side > 0.0 { 0.0 } else { PI });
    let j0 = holds(s, q, side);
    let foe = way(j0, s.foe.mid()).0;
    let at_foe = glance(foe);
    let (mut pose, mut j, mut face) = (side, j0, CALM);
    let sly = Face {
        lid: 2,
        pupil: at_foe,
        lips: Lips::Smile,
        ..CALM
    };
    let line = |lid, pupil| Face { lid, pupil, ..CALM };
    let mut head = 0.04;
    let swing = 2.5 * dm::sin(PI * x);
    if q.first {
        if x < 1.0 {
            face.pupil = at_foe;
        } else if x < b.crime {
            face = sly;
            j.0 += swing;
        } else if x < 4.0 {
            // it bites; or it gets the apple anyway
            face = Face {
                lid: 0,
                lips: Lips::Smile,
                ..CALM
            };
            if q.crime.0 == 3 {
                let back = go(x, 2.95, 3.05) - 2.4 * go(x, 3.05, 3.15) + 1.4 * go(x, 3.4, 3.8);
                j.0 -= q.side * 9.0 * back;
                face.jaw = if x < 3.35 { Jaw::Open } else { Jaw::Shut };
                head = 0.0;
            }
        } else if x < b.cloud {
            pose = Pose::AT_US;
            face = line(0, (0, 0));
        } else if x < b.points {
            pose = Pose::AT_US;
            // (it shrinks from the cloud)
            j.1 += 7.0 * go(x, b.cloud + 0.35, b.cloud + 0.5);
            face = line(
                0,
                if x > b.cloud + 0.35 {
                    UP
                } else {
                    (-whole(q.side) * 2, -2)
                },
            );
        }
    } else if x < b.crime {
        // it cannot take its eyes off it
        let back = go(x, 0.9, 1.35) * (1.0 - go(x, 1.38, 1.5));
        j.0 -= q.side * (9.0 + 9.0 * back);
        face = Face {
            lid: if x < 1.0 { 1 } else { 2 },
            pupil: (whole(q.side) * 2, 1),
            tongue: x > 0.7 && (x * 6.0) as i64 % 2 == 0,
            jaw: if x > 1.36 { Jaw::Open } else { Jaw::Shut },
            ..CALM
        };
    } else if x < 2.0 {
        face = Face {
            lid: 3,
            lips: Lips::Cheeks,
            ..CALM
        };
        j.1 += 2.0 * dm::sin(TAU * 2.0 * x);
    } else if x < 2.45 {
        // it remembers
        pose = Pose::AT_US;
        face = Face {
            lid: 0,
            lips: Lips::Cheeks,
            ..CALM
        };
    } else if x < b.points {
        face = Face {
            lid: 0,
            lips: Lips::Cheeks,
            pupil: at_foe,
            ..CALM
        };
        j.0 += q.side * 14.0 * go(x, 2.45, 2.58) * (1.0 - go(x, 2.7, 3.1));
    }
    let full = if q.first { Lips::Line } else { Lips::Cheeks };
    if x >= b.points {
        // its whole neck points at the enemy
        // (from the side, also when it stands right below: a snout that points, not a face); twice if there is time
        let from = clear(j0, s.foe.mid(), ROOM + 12.0);
        let to = way(from, s.foe.mid());
        let far = (0.35 * to.1).min(to.1 - ROOM).clamp(0.0, 34.0);
        let out = go(x, b.points, b.points + 0.12);
        let again = if q.first {
            go(x, b.points + 0.3, b.points + 0.42) - go(x, b.points + 0.5, b.points + 0.6)
        } else {
            0.0
        };
        let out = out - 0.8 * again;
        pose = match side.kept(dm::atan2(to.0.1, to.0.0)) {
            Pose::AT_US => Pose::DOWN,
            seen => seen,
        };
        j = (from.0 + to.0.0 * far * out, from.1 + to.0.1 * far * out);
        face = Face {
            lid: 2,
            pupil: if x < b.points + 0.25 { UP } else { at_foe },
            lips: full,
            ..CALM
        };
        if x >= b.locks {
            // it was somewhere else at the time
            pose = Pose::AT_US;
            j = (j0.0 + q.side * 10.0, j0.1 - 8.0);
            face = Face {
                lid: if x < b.bolt - 0.5 { 2 } else { 3 },
                pupil: (-whole(q.side) * 2, -1),
                lips: if q.first { Lips::Whistle } else { Lips::Cheeks },
                ..CALM
            };
        }
        if x >= b.bolt {
            pose = side;
            j = (
                j0.0 - q.side * 8.0 * (1.0 - go(x, b.bolt + 0.4, b.bolt + 0.9)),
                j0.1 - 4.0,
            );
            face = Face {
                lid: 0,
                jaw: if x < b.bolt + 0.5 { Jaw::Gaping } else { Jaw::Shut },
                pupil: at_foe,
                ..CALM
            };
            if x < b.bolt + 0.35 {
                a.body.open = u32::MAX;
            }
            if x >= b.bolt + 0.75 {
                pose = Pose::AT_US;
                face = Face {
                    lid: 2,
                    lips: Lips::Smile,
                    pupil: if x < b.bolt + 1.1 {
                        (whole(q.side) * 2, 1)
                    } else {
                        (0, 0)
                    },
                    ..CALM
                };
            }
        }
    }
    if x > b.crime + 0.8 && x < b.bolt && pose == Pose::AT_US {
        j = clear(j, s.foe.mid(), ROOM - 4.0);
    }
    let u = go(x, 0.05, if q.first { WOUND } else { 0.7 });
    if u < 0.6 {
        face.lips = Lips::Line;
    }
    let mut g = Goal {
        path: climbs(s, q, j, pose.neck(), u),
        pose,
        face,
        late: 0.05,
        head,
    };
    if u < 1.0 {
        g.late = 0.03;
        g.head = 0.0;
    }
    a.turn = -q.side;
    Some(g)
}

// ---- the rest ----------------------------------------------------------------------------------------------------------------

/// How much of the tree there is (0 to 1).
fn grown(x: f64, end: f64) -> f64 {
    let v = (x / GROWN).clamp(0.0, 1.0);
    // (a little too far, and back)
    let up = 1.0 - (1.0 - v) * (1.0 - v) * (1.0 - 1.9 * v);
    up * (1.0 - go(x, end, end + SINKS))
}

/// Puts it into the ring.
pub(super) fn dress(s: &Shot<'_>, q: &Apple, set: &mut Set) {
    let (x, b) = (s.beats(q.t0), beats(q));
    let end = (q.end - q.t0) / s.show.beat;
    if x < 0.0 {
        return;
    }
    leaf(s, q, set);
    if x >= end + SINKS {
        return;
    }
    let struck = q.bolt.filter(|z| s.t >= z.0);
    let foot = s.floor(q.foot);
    let u = grown(x, end);
    let on = |x: i32, y: i32| s.on_floor(x, y);
    let at = (whole(foot.0), whole(foot.1));
    let brown = struck.is_some_and(|z| s.t >= z.0 + 0.12);
    if u > 0.05 {
        let wide = u.min(1.0);
        let grass = (at.0 + whole(q.side * 8.0), at.1 + 2);
        props::garden(
            &mut set.floor,
            grass,
            whole(84.0 * wide).max(4),
            whole(27.0 * wide).max(3),
            brown,
            on,
        );
    }
    let down = whole((1.0 - u) * 176.0);
    let mut c = Canvas::screen();
    let root = (at.0, at.1 + down);
    props::trunk(&mut c, root);
    props::branches(&mut c, root);
    // (it shivers when it is struck)
    let shiver = struck.map_or(0, |z| {
        let v = (s.t - z.0) / s.show.beat;
        if v < 0.6 && (v * 12.0) as i64 % 2 == 0 { 2 } else { 0 }
    });
    props::crown(&mut c, (root.0 + shiver, root.1), brown);
    if down > 0 {
        c.clear_where(|_, y, _| y > at.1 + 10);
    }
    set.tall = Some((foot.1, c));
    apple(s, q, x, set);
    falling(s, q, x, &b, set);
    // ------------------------------------------------------------------ the weather
    let home = (foot.0 + q.side * 14.0, foot.1 - CLOUD);
    let foe = (s.foe.0, home.1 + 0.25 * (s.foe.1 - foot.1));
    if x > b.cloud - 0.1 && x < end + SINKS {
        let from = (if q.side > 0.0 { -110.0 } else { 470.0 }, home.1 - 14.0);
        let come = go(x, b.cloud - 0.1, b.cloud + 0.4);
        let over = if q.point.is_some() {
            go(x, b.points + 0.5, b.locks)
        } else {
            0.0
        };
        let mut p = lerp(lerp(from, home, come), foe, over);
        let gone = go(
            x,
            if struck.is_some() { b.bolt + 0.6 } else { end },
            if struck.is_some() { b.bolt + 1.5 } else { end + SINKS },
        );
        p.0 += q.side * 330.0 * gone;
        p.1 += 2.0 * dm::sin(TAU * x / 2.0);
        let size = whole(66.0 + 26.0 * over + 8.0 * go(x, b.locks, b.bolt));
        let under = lerp((s.joint.0, foot.1 + 4.0), s.foe_floor, over);
        if gone < 0.2 && come > 0.6 {
            let locked = go(x, b.locks - 0.1, b.locks + 0.05);
            shade(
                &mut set.floor,
                under,
                46.0 - 10.0 * locked,
                whole(72.0 - 26.0 * locked).max(1) as u32,
                on,
            );
        }
        if let Some(z) = struck {
            let v = (s.t - z.0) / s.show.beat;
            // (it flickers twice)
            if v < 0.2 || (0.28..0.4).contains(&v) {
                let hit = s.floor(z.1);
                props::bolt(
                    &mut set.front,
                    (whole(p.0) + 4, whole(p.1) + 26),
                    (whole(hit.0), whole(hit.1)),
                );
            }
        }
        props::cloud(&mut set.front, (whole(p.0), whole(p.1)), size);
    }
    if let Some(z) = q.bolt.filter(|z| s.t >= z.0) {
        let v = (s.t - z.0) / s.show.beat;
        let hit = s.floor(z.1);
        let mut c = Canvas::screen();
        props::scorch(&mut c, (whole(hit.0), whole(hit.1)));
        c.fade((100.0 * (1.0 - go(x, end - 0.2, end + SINKS))) as u32, 100);
        set.floor.stamp(&c);
        if v < 2.0 {
            props::smoke(
                &mut set.front,
                (whole(hit.0), whole(hit.1) - 4),
                whole(8.0 + v * 46.0).min(100),
            );
        }
    }
}

/// The apple: in the snake's mouth, bitten, on its way, at the enemy's feet, burnt.
fn apple(s: &Shot<'_>, q: &Apple, x: f64, set: &mut Set) {
    let b = beats(q);
    let burnt = q.bolt.is_some_and(|z| s.t >= z.0);
    let end = (q.end - q.t0) / s.show.beat;
    if x < 0.35 || x > end {
        return;
    }
    let mouth = s.body.pose.mouth(Jaw::Shut);
    let hung = (
        s.joint.0 + f64::from(mouth.0) - STALK.0,
        s.joint.1 + f64::from(mouth.1) - STALK.1,
    );
    // where it hangs by itself, from the lowest branch
    let h = s.floor(q.hangs);
    let own = (h.0 + q.side * HANGS.0, h.1 - 22.0 + HANGS.1);
    let at_foe = (s.foe.0 + q.side * HANGS.0 * 1.15, s.foe.1 + HANGS.1 * 0.8);
    let put = |c: &mut Canvas, p: P2, left: Bite| props::apple(c, (whole(p.0), whole(p.1)), left);
    let by_foe = q.crime.0 == 1;
    if burnt {
        // what is left of it drops where it was struck
        if let Some(z) = q.bolt {
            let (v, hit) = (s.beats(z.0), s.floor(z.1));
            let to = (hit.0 - q.side * 26.0, hit.1 - 3.0);
            let up = 40.0 * (1.0 - (v / 0.7).min(1.0) * (v / 0.7).min(1.0)) + 5.0;
            put(&mut set.floor, (to.0, to.1 - up), Bite::Core);
        }
        return;
    }
    if let Some((t0, t1)) = flies(q) {
        if x >= t0 {
            let u = ((x - t0) / (t1 - t0)).min(1.0);
            let from = if q.first { hung } else { own };
            if u < 1.0 {
                let p = lerp(from, s.foe, u);
                let turn = q.first && u > 0.3;
                put(
                    &mut set.front,
                    (p.0, p.1 - 60.0 * u * (1.0 - u)),
                    if turn || !q.first { Bite::Bitten } else { Bite::Whole },
                );
            } else {
                // it bounces off, and there it lies: right at its feet
                let v = ((x - t1) / 0.6).min(1.0);
                let to = (s.foe_floor.0 + q.side * 34.0, s.foe_floor.1 + 8.0);
                let p = lerp(s.foe, to, v);
                put(&mut set.worn, (p.0, p.1 - 34.0 * v * (1.0 - v) * 2.4), Bite::Bitten);
            }
            return;
        }
        if q.first {
            put(&mut set.front, hung, Bite::Whole);
        } else {
            hangs(s, q, own, &mut set.front);
            put(
                &mut set.front,
                own,
                if x >= b.crime { Bite::Bitten } else { Bite::Whole },
            );
        }
        return;
    }
    if x >= b.crime && by_foe {
        // it has it between its teeth, and that is how it is found
        put(&mut set.worn, at_foe, Bite::Bitten);
        if x > b.crime + 0.15 {
            props::crumb(&mut set.worn, s.on_foe(-6.0, 4.0));
        }
        return;
    }
    if q.first {
        put(&mut set.front, hung, Bite::Whole);
    } else {
        hangs(s, q, own, &mut set.front);
        put(&mut set.front, own, Bite::Whole);
    }
}

/// The twig the apple hangs from when nobody holds it.
fn hangs(s: &Shot<'_>, q: &Apple, at: P2, c: &mut Canvas) {
    let foot = s.floor(q.foot);
    let from = (whole(foot.0 + q.side * 50.0), whole(foot.1 - 92.0));
    let to = (whole(at.0 + STALK.0), whole(at.1 + STALK.1));
    let bend = ((from.0 + to.0) / 2 + whole(q.side * 5.0), (from.1 + to.1) / 2 - 7);
    c.path(&[from, bend, to], [30, 18, 8], 4);
    c.path(&[from, bend, to], [120, 78, 40], 2);
}

/// One leaf falls while nothing happens; and all of them when the bolt has struck.
fn falling(s: &Shot<'_>, q: &Apple, x: f64, b: &Beats, set: &mut Set) {
    let foot = s.floor(q.foot);
    let mut one = |t0: f64, long: f64, dx: f64, y0: f64, y1: f64, brown: bool, i: usize| {
        let u = (x - t0) / long;
        if (0.0..1.0).contains(&u) {
            let sway = 11.0 * dm::sin(TAU * 1.5 * u + i as f64);
            let p = (foot.0 + dx + sway, foot.1 + y0 + (y1 - y0) * u);
            props::leaf(&mut set.front, (whole(p.0), whole(p.1)), (u * 7.0) as usize + i, brown);
        }
    };
    let quiet = if q.first { 4.0 } else { 2.0 };
    one(quiet, 1.4, q.side * 58.0, -84.0, 14.0, false, 0);
    if q.bolt.is_some() {
        for i in 0..9_usize {
            let v = i as f64;
            let dx = -66.0 + 132.0 * (v * 0.618).fract();
            one(
                b.bolt + 0.1 + 0.09 * v,
                1.0 + 0.3 * (v * 0.37).fract(),
                dx,
                -96.0,
                16.0,
                true,
                i,
            );
        }
    }
}

/// The fig leaf the enemy wears afterwards, until the ropes knock it off.
fn leaf(s: &Shot<'_>, q: &Apple, set: &mut Set) {
    let Some((t, _, true)) = q.bolt else { return };
    let v = s.beats(t);
    if v < 0.45 {
        return;
    }
    let slams = s.show.slams.iter().map(|&z| (z - t) / s.show.beat);
    let off = slams.into_iter().find(|&z| z > LOOSE).map_or(WORN, |z| z.min(WORN));
    if v < off {
        let pop = go(v, 0.45, 0.6);
        props::fig_leaf(&mut set.worn, s.on_foe(0.0, 36.0 - 10.0 * (1.0 - pop)));
    } else if v < off + 2.2 && (s.p.lose == s.k || t + off * s.show.beat < s.p.t_ko) {
        // it sails to the floor, and is gone
        let (u, at) = (v - off, s.foe_then(t + off * s.show.beat));
        let mut c = Canvas::screen();
        let down = go(u, 0.0, 1.4);
        let sway = 13.0 * dm::sin(TAU * 0.9 * u) * (1.0 - down);
        props::fig_leaf(&mut c, (whole(at.0 + sway), whole(at.1 - 26.0 * (1.0 - down))));
        c.fade((100.0 * (1.0 - go(u, 1.7, 2.2))) as u32, 100);
        set.floor.stamp(&c);
    }
}
