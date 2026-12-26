//! Trumpet, the king: a red carpet he snaps in like a tongue, two heralds and a guard under a fur hat, a sword in a stone that
//! only he gets out, and two rows of knights with swords.

use bf_picture::dive::air::Panes;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => red_carpet(fx, s, p, b),
        Slot::Lv2 => fanfare(fx, s, p, b),
        Slot::Lv3 => stone_falls(fx, s, p, b),
        Slot::Low => knight_school(fx, s, p, b),
    }
    crown(fx, s, p.who, there(b, -4.0, 4.0, 0.12), body(s, p, b, p.who).roll);
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "flipped" => flipped(fx, s, it, b),
        "guard" => guard_on_duty(fx, s, it, b),
        "stone" => sword_in_the_stone(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => pulls_it_away(s, p, b, who),
        Slot::Lv2 => blasted(s, p, b, who),
        Slot::Lv3 => hops_beside(p, b, who),
        Slot::Low => at_school(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "flipped" => upside_down(s, it, b, who),
        "guard" => under_his_arm(s, it, b, who),
        "stone" => at_the_sword(s, it, b, who),
        _ => Body::SAME,
    }
}

/// The king's colours.
const CRIMSON: V3 = [206.0, 26.0, 48.0];
const VELVET: V3 = [150.0, 14.0, 40.0];
const ROYAL: V3 = [255.0, 200.0, 56.0];
const STEEL: V3 = [196.0, 206.0, 226.0];
const GLOVE: V3 = [250.0, 248.0, 255.0];

/// Which way something falls over on the screen that goes toward `way` over the floor: 1 to the right, -1 to the left.
fn leans(way: f64) -> f64 {
    if dmath::cos(way) < -0.05 { -1.0 } else { 1.0 }
}

/// His little crown on the ball of fighter `who`, `k` (0 to 1) of its size, leaning with the ball by `roll` degrees.
fn crown(fx: &mut Fx, s: &Scene, who: usize, k: f64, roll: f64) {
    if k < 0.05 || !s.there(who) {
        return;
    }
    let ((x, y, h), r) = s.ball(who).unwrap_or(((0.0, 0.0, 0.0), 0.0));
    let a = roll * dmath::PI / 180.0 + 0.10;
    // (on the ball's top edge as the camera sees it, a little to the front)
    let up_there = 0.80 * r;
    let at = Place::facing((x, y, h), a).point((0.0, up_there));
    let mut t = Tool::sized(Place::facing((at.0, at.1 + 12.0, at.2 + 12.0), a), spring(k) * r / MID);
    t.slab(
        &[
            (-21.0, 4.0),
            (-34.0, 50.0),
            (-15.0, 31.0),
            (0.0, 60.0),
            (15.0, 31.0),
            (34.0, 50.0),
            (21.0, 4.0),
        ],
        ROYAL,
    )
    .metal()
    .slab(
        &[(-20.0, -5.0), (-22.0, 9.0), (22.0, 9.0), (20.0, -5.0)],
        mix(ROYAL, [200.0, 120.0, 20.0], 0.35),
    )
    .dot((-34.0, 51.0), 6.4, WHITE)
    .dot((0.0, 61.0), 7.4, CRIMSON)
    .dot((34.0, 51.0), 6.4, WHITE)
    .dot((0.0, 2.0), 5.0, CRIMSON);
    fx.tool(t);
}

// ---- Red carpet

/// How wide the carpet is.
const WIDE: f64 = 66.0;
/// When it is pulled, a moment before the big beat, and when the last of it is back in his bell.
const PULL: f64 = -0.14;
const BACK: f64 = 0.55;

/// The way the carpet lies: under the king's steps, and then on along its row; how long the first part is.
struct Laid {
    pts: Vec<(f64, f64)>,
    walk: f64,
    long: f64,
}

impl Laid {
    fn of(s: &Scene, p: &Played) -> Option<Laid> {
        let row = &p.told("carpet")?.sq;
        let (&at, &end) = (row.first()?, row.last()?);
        let mut pts = vec![s.at(p.from)];
        pts.extend(p.steps.iter().map(|q| s.at(q.1)));
        let length = |pts: &[(f64, f64)]| pts.windows(2).map(|w| dist(w[0], w[1])).sum::<f64>();
        let walk = length(&pts);
        let (at, end) = (s.at(at), s.at(end));
        pts.push(polar(end, angle(at, end), 40.0));
        let long = length(&pts);
        Some(Laid { pts, walk, long })
    }

    fn spot(&self, far: f64) -> ((f64, f64), f64) {
        along_path(&self.pts, (far / self.long).clamp(0.0, 1.0))
    }

    /// How far the king has come at beat `b`.
    fn king(&self, p: &Played, b: f64) -> f64 {
        let n = p.steps.len();
        let each = |i: usize| dist(self.pts[i], self.pts[i + 1]);
        let steps = p.steps.iter().take(n).enumerate();
        steps.map(|(i, ((t0, t1), _))| each(i) * seg(b, *t0, *t1)).sum()
    }

    /// How far it is rolled out at beat `b`: always ahead of him, and at its end before the big beat.
    fn head(&self, p: &Played, b: f64) -> f64 {
        let ahead = self.king(p, b + 0.4) + 70.0;
        (ahead * seg(b, -3.9, -3.5))
            .max(self.long * seg(b, -3.7, -0.85))
            .min(self.long)
    }
}

/// The king leans back and pulls; then the carpet snaps into his bell and he gulps.
fn pulls_it_away(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(carpet) = p.told("carpet") else {
        return Body::SAME;
    };
    let (Some(&at), Some(&end)) = (carpet.sq.first(), carpet.sq.last()) else {
        return Body::SAME;
    };
    let way = angle(s.at(at), s.at(end));
    if who == p.who {
        let bends = seg(b, -0.75, -0.35) * (1.0 - seg(b, PULL - 0.08, PULL + 0.02));
        let pulls = seg(b, PULL - 0.06, 0.02) * (1.0 - eo(seg(b, BACK - 0.1, BACK + 0.4)));
        let gulp = hop(b, BACK - 0.06, BACK + 0.55);
        let by = polar((0.0, 0.0), way, 14.0 * bends - 20.0 * pulls);
        return Body {
            by: (by.0, by.1, 0.0),
            roll: leans(way) * (20.0 * bends - 26.0 * pulls),
            squash: (1.0 + 0.20 * gulp, 1.0 + 0.08 * gulp),
            ..Body::SAME
        };
    }
    // the others' feet go first
    if carpet.who.contains(&who) && b < 0.0 {
        let k = ei(seg(b, PULL, 0.0));
        return Body {
            by: (0.0, 0.0, 16.0 * k),
            roll: leans(way) * TIPS * k,
            ..Body::SAME
        };
    }
    Body::SAME
}

/// How far somebody has tipped over on the big beat, degrees.
const TIPS: f64 = 38.0;

fn red_carpet(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(laid) = Laid::of(s, p) else { return };
    let head = laid.head(p, b);
    if b < PULL {
        runner(fx, s, &laid, 0.0, head);
        // the roll itself, thinner and thinner
        let left = 1.0 - head / laid.long;
        let gone = 1.0 - seg(b, -0.85, -0.7);
        if b > -3.9 && gone > 0.05 {
            let ((x, y), way) = laid.spot(head);
            roll_of_it(fx, (x, y), way, (13.0 + 20.0 * left) * gone);
        }
        return;
    }
    if b > 1.4 {
        return;
    }
    // what lies behind him is gone with a flick
    let behind = laid.walk * eo(seg(b, PULL, 0.35));
    if behind < laid.walk - 4.0 {
        runner(fx, s, &laid, behind, laid.walk);
    }
    // and the rest flies back into his bell like a tongue
    let row = laid.long - laid.walk;
    let u = seg(b, PULL, BACK);
    let left = row * (1.0 - u * u);
    let me = laid.spot(laid.walk).0;
    let way = laid.spot(laid.long).1;
    let mouth = s.top(p.who);
    if left > 8.0 {
        let wave_now = 0.35 + 0.65 * seg(b, PULL, 0.1);
        let spot = |v: f64| -> P3 {
            let far = v * left;
            let (x, y) = polar(me, way, far);
            // out of the bell, over the boards in waves, its end flying up
            let neck = (1.0 - v / 0.22).clamp(0.0, 1.0);
            let bend = 44.0 * wave_now * bump(v) * (0.55 - 0.45 * wave(1.4 * v + 1.9 * b));
            let tail = 96.0 * u.min(0.75) * v * v * v;
            let h = 4.0 + bend + tail;
            (x, y, lerp(h, mouth.2, neck * neck))
        };
        const N: usize = 18;
        let pts: Vec<P3> = (0..=N).map(|i| spot(i as f64 / N as f64)).collect();
        cloth(fx, &pts, way + dmath::PI / 2.0, |v| {
            WIDE * (0.35 + 0.65 * (v / 0.3).min(1.0)) * (left / 70.0).min(1.0)
        });
        // it is fast
        let end = spot(1.0);
        fx.streaks(end, way + dmath::PI, 120.0, 34.0, CRIMSON, 0.9 * bump(u));
    }
    let age = (b - BACK) * s.beat;
    if age >= 0.0 {
        cloud(
            fx,
            up((mouth.0, mouth.1), mouth.2 + 12.0),
            36.0,
            6,
            mix(CRIMSON, WHITE, 0.45),
            after(b, BACK, 0.8).unwrap_or(0.0),
            p.sn,
        );
        fx.sparks(up((mouth.0, mouth.1), mouth.2 + 6.0), ROYAL, 12, age, u64::from(p.sn));
    }
    // whom it was pulled from under
    let whom = p.told("carpet").map(|t| t.who.clone()).unwrap_or_default();
    for (i, foe) in whom.into_iter().enumerate() {
        let foot = s.foot_at(foe, p.one);
        let age = b * s.beat;
        let seed = u64::from(p.sn) * 5 + i as u64;
        fx.blow(
            up(polar(foot, way + dmath::PI, 34.0), 12.0),
            Some(way),
            ROYAL,
            1.0,
            age,
            seed,
        );
        fx.shock(foot, 110.0, seg(age, 0.0, 0.4), CRIMSON);
    }
}

/// The part of the carpet that is still rolled up, `r` thick, on the floor at `at` and rolling on toward `way`.
fn roll_of_it(fx: &mut Fx, at: (f64, f64), way: f64, r: f64) {
    let across = way + dmath::PI / 2.0;
    let w = 0.5 * WIDE + 3.0;
    let c = up(at, r);
    let mut t = Tool::new(Place::axis(c, (dmath::cos(across), dmath::sin(across), 0.0)));
    let part = |a: f64, z: f64| [(a, -r), (z, -r), (z, r), (a, r)];
    t.slab(&part(-w, w), CRIMSON)
        .slab(&part(-w, 9.0 - w), ROYAL)
        .slab(&part(w - 9.0, w), ROYAL)
        .rod(
            (12.0 - w, 0.45 * r),
            (w - 12.0, 0.45 * r),
            0.13 * r,
            mix(CRIMSON, WHITE, 0.4),
        );
    fx.tool(t);
    // the end that looks at us, wound up like a snail
    if dmath::cos(way).abs() > 0.2 {
        let (x, y) = polar(at, across, if dmath::sin(across) > 0.0 { w } else { -w });
        let mut end = Tool::new(Place {
            at: (x, y + 2.0, r),
            x: (dmath::cos(way), dmath::sin(way), 0.0),
            y: (0.0, 0.0, 1.0),
        });
        for (k, col) in [(1.0, ROYAL), (0.80, CRIMSON), (0.52, ROYAL), (0.34, CRIMSON)] {
            end.oval((0.0, 0.0), k * r, k * r, col);
        }
        fx.tool(end);
    }
}

/// The carpet as it lies, from `a` to `z` of its length.
fn runner(fx: &mut Fx, s: &Scene, laid: &Laid, a: f64, z: f64) {
    if z - a < 2.0 {
        return;
    }
    let n = ((z - a) / 25.0).ceil().max(1.0) as usize;
    let pts: Vec<(f64, f64)> = (0..=n).map(|i| laid.spot(lerp(a, z, i as f64 / n as f64)).0).collect();
    let layers = [
        (WIDE + 9.0, INK, 0.75),
        (WIDE + 3.0, ROYAL, 1.0),
        (WIDE - 11.0, CRIMSON, 1.0),
    ];
    for (w, col, k) in layers {
        for q in pts.windows(2) {
            strip(fx, q[0], q[1], w, col, k);
        }
        // (round at its corners)
        let mut far = 0.0;
        for q in laid.pts.windows(3) {
            far += dist(q[0], q[1]);
            if a < far && far < z && dist(q[1], q[2]) > 1.0 {
                fx.floor().disc(q[1], 0.5 * w, col, k);
            }
        }
    }
    for q in pts.windows(2) {
        hangs_over(fx, s, q[0], q[1], WIDE + 3.0, CRIMSON);
    }
    // a pattern down its middle, so it is seen to run
    let mut far = (a / 50.0).ceil() * 50.0;
    while far < z - 14.0 {
        let (c, way) = laid.spot(far);
        let d = |ang: f64, r: f64| polar(c, way + ang, r);
        let quarter = dmath::PI / 2.0;
        let sign = [
            d(0.0, 13.0),
            d(quarter, 9.0),
            d(2.0 * quarter, 13.0),
            d(3.0 * quarter, 9.0),
        ];
        if s.geo.holds(c) {
            fx.floor().poly(&sign, ROYAL, 0.9);
        } else {
            let sign = sign.iter().map(|&q| up(q, 2.0)).collect();
            pane(fx, up((c.0, c.1 + 20.0), 2.0), vec![(sign, ROYAL, 1.0)]);
        }
        far += 50.0;
    }
}

/// Where a carpet `wide` across from `p` to `q` doesn't lie on the boards all over, it is drawn again as it hangs over the gap:
/// `col` with gold edges.
fn hangs_over(fx: &mut Fx, s: &Scene, p: (f64, f64), q: (f64, f64), wide: f64, col: V3) {
    let way = angle(p, q) + dmath::PI / 2.0;
    let quad = |w: f64| {
        let side = |c: (f64, f64), k: f64| polar(c, way, 0.5 * k * w);
        [side(p, -1.0), side(q, -1.0), side(q, 1.0), side(p, 1.0)]
    };
    let lies = |i: u32, k: u32| {
        let c = along(p, q, 0.5 * f64::from(i));
        s.geo.holds(polar(c, way, wide * (0.25 * f64::from(k) - 0.5)))
    };
    if (0..3).all(|i| (0..5).all(|k| lies(i, k))) {
        return;
    }
    let air = |w: f64| quad(w).into_iter().map(|c| up(c, 1.0)).collect();
    let layers = [(wide + 6.0, INK), (wide, ROYAL), (wide - 12.0, col)];
    let panes = layers.into_iter().map(|(w, col)| (air(w), col, 1.0)).collect();
    pane(fx, up(along(p, q, 0.5), 1.0), panes);
}

/// A flat strip on the boards from `p` to `q`, `w` wide, a little longer than that so that two of them meet.
fn strip(fx: &mut Fx, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
    let way = angle(p, q);
    let (p, q) = (polar(p, way, -1.0), polar(q, way, 1.0));
    let side = |c: (f64, f64), k: f64| polar(c, way + dmath::PI / 2.0, 0.5 * k * w);
    fx.floor()
        .poly(&[side(p, -1.0), side(q, -1.0), side(q, 1.0), side(p, 1.0)], col, a);
}

/// Flat pieces in the air, sorted among the balls as if they were at `at`.
fn pane(fx: &mut Fx, at: P3, panes: Vec<(Vec<P3>, V3, f64)>) {
    let edge = Vec::new();
    fx.panes(
        at,
        Panes {
            edge,
            panes,
            glint: 0.0,
        },
    );
}

/// A piece of carpet through the air along `pts`, crimson with gold edges and a dark outline: toward `side` it is `wide(v)`
/// across, `v` from 0 at its start to 1 at its end.
fn cloth(fx: &mut Fx, pts: &[P3], side: f64, wide: impl Fn(f64) -> f64) {
    let last = (pts.len() - 1).max(1) as f64;
    let edge = |i: usize, k: f64| {
        let off = polar((0.0, 0.0), side, 0.5 * k * wide(i as f64 / last));
        moved(pts[i], up(off, 0.0))
    };
    let long: f64 = pts.windows(2).map(|w| dist((w[0].0, w[0].1), (w[1].0, w[1].1))).sum();
    for (i, w) in pts.windows(2).enumerate() {
        let (p, q) = (w[0], w[1]);
        // the light falls on it as it bends
        let steep = (q.2 - p.2) / (long / pts.len() as f64).max(6.0);
        let lit = (0.10 - 0.35 * steep).clamp(-0.4, 0.22);
        let tone = |c: V3| {
            if lit > 0.0 {
                mix(c, WHITE, lit)
            } else {
                mix(c, INK, -lit)
            }
        };
        let quad = |a: f64, z: f64| vec![edge(i, a), edge(i + 1, a), edge(i + 1, z), edge(i, z)];
        let mut panes = vec![
            (quad(-1.14, 1.14), INK, 1.0),
            (quad(-1.0, 1.0), tone(ROYAL), 1.0),
            (quad(-0.80, 0.80), tone(CRIMSON), 1.0),
        ];
        if i % 3 == 1 {
            panes.push((quad(-0.18, 0.18), tone(ROYAL), 1.0));
        }
        pane(fx, between(p, q, 0.5), panes);
    }
}

/// How long the somersault takes.
const FLIPS: f64 = 0.8;

/// A somersault, and it lies upside down until its own turn.
fn upside_down(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let Some(&q) = it.came.sq.first() else {
        return Body::SAME;
    };
    let way = leans(angle(s.foot_at(it.by, it.from), s.at(q)));
    let u = seg(b, 0.0, FLIPS);
    let gets_up = it.all("up").next().map(|t| seg(b, t.b + 0.2, t.b + 0.78));
    let rock = 13.0 * wave(0.75 * (b - FLIPS)) * dmath::exp(-0.35 * (b - FLIPS).max(0.0)) * seg(b, FLIPS, FLIPS + 0.2);
    let falls = lerp(TIPS, 540.0, u) + rock;
    let (roll, high, flat) = match gets_up {
        Some(k) if k > 0.0 => (lerp(180.0, 360.0, eo(k)), 34.0 * bump(k), 0.16 * hop(k, 0.85, 1.0)),
        _ => (
            falls,
            16.0 * (1.0 - u) + 104.0 * bump(u),
            0.26 * hop(b, FLIPS - 0.02, FLIPS + 0.4),
        ),
    };
    // (whoever goes out is let go)
    let left = 1.0 - seg(b, it.goes, it.goes + 0.3) * f64::from(u8::from(gets_up.is_none()));
    Body {
        by: (0.0, 0.0, high * left),
        roll: way * roll * left,
        squash: (1.0 + flat, 1.0 - flat),
        ..Body::SAME
    }
}

fn flipped(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    if !s.there(foe) {
        return;
    }
    let foot = s.foot(foe);
    if let Some(u) = after(b, FLIPS, 0.9) {
        fx.dust(foot, 66.0, u, u64::from(it.id));
        fx.star(up(foot, 10.0), 44.0, ROYAL, (b - FLIPS) * s.beat, u64::from(it.id));
    }
    let ends = it.all("up").next().map_or(it.goes, |t| t.b);
    crowns_round(fx, s, foe, 0.45 * b, there(b, FLIPS + 0.1, ends + 0.3, 0.3));
}

/// Three tiny crowns go round over the head of somebody who has met the king.
fn crowns_round(fx: &mut Fx, s: &Scene, who: usize, turns: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    let (x, y, h) = s.top(who);
    for i in 0..3 {
        let u = turns + f64::from(i) / 3.0;
        let at = (
            x + 46.0 * wave(u + 0.25),
            y + 24.0 * wave(u),
            h + 12.0 + 3.0 * wave(2.0 * u),
        );
        let mut t = Tool::sized(Place::facing(at, 0.3 * wave(u)), k);
        t.slab(
            &[
                (-9.0, -6.0),
                (-12.0, 8.0),
                (-5.0, 2.0),
                (0.0, 11.0),
                (5.0, 2.0),
                (12.0, 8.0),
                (9.0, -6.0),
            ],
            ROYAL,
        );
        fx.tool(t);
    }
}

// ---- FANFARE

/// Whoever stands in the blast is blown out of shape.
fn blasted(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("heralds") else { return Body::SAME };
    let (Some(&from), Some(&on)) = (t.sq.first(), t.sq.get(1)) else {
        return Body::SAME;
    };
    let way = angle(s.at(from), s.at(on));
    if who == p.who {
        // he keeps time, very pleased
        let k = there(b, -3.0, 1.0, 0.3);
        return Body {
            roll: 6.0 * k * wave(0.5 * b),
            ..Body::SAME
        };
    }
    if t.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    let left = 1.0 - seg(b, 0.55, 1.2);
    let shakes = wave(5.0 * b) * left;
    let by = polar((0.0, 0.0), way, 26.0 * left);
    Body {
        by: (by.0, by.1, 0.0),
        roll: leans(way) * (34.0 + 7.0 * shakes) * left,
        squash: (1.0 - (0.14 + 0.08 * shakes) * left, 1.0 + (0.08 - 0.10 * shakes) * left),
        ..Body::SAME
    }
}

/// When the two heralds are there, and when both take aim.
const HERALDS: [f64; 2] = [-3.0, -2.0];
const AIMS: (f64, f64) = (-0.66, -0.36);

fn fanfare(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("heralds") else { return };
    let (Some(&foe), Some(&on)) = (t.who.first(), t.sq.get(1)) else {
        return;
    };
    let me = s.foot(p.who);
    let on = s.at(on);
    let far = dist(me, on);
    let way = angle(me, on);
    let age = b * s.beat;
    // where the mouths of their bells are when they blow: before the king, one on each side of him
    let front = (far - 74.0).clamp(20.0, 78.0);
    for (i, &comes) in HERALDS.iter().enumerate() {
        let k = spring(seg(b, comes - 0.45, comes + 0.15)) * (1.0 - ei(seg(b, 0.95, 1.4)));
        if k < 0.04 {
            continue;
        }
        // first they stand straight up at his left and at his right
        let at_left = if i == 0 { -1.0 } else { 1.0 };
        let sways = 0.05 * wave(0.5 * b + 0.25 * i as f64);
        let steep = ((headroom(s, up(me, 0.0)) - 34.0) / HERALD).clamp(0.45, 0.97);
        let stands = (
            up((me.0 + 62.0 * at_left, me.1 + 6.0), 16.0),
            ((1.0 - steep * steep).sqrt() * at_left + sways, 0.0, steep),
        );
        // then they take aim, one on each side of the way
        let left = polar((0.0, 0.0), way + dmath::PI / 2.0, 1.0);
        let side = if (if left.0.abs() > 0.3 { left.0 } else { left.1 }) * at_left > 0.0 {
            1.0
        } else {
            -1.0
        };
        let mouth = polar(polar(me, way, front), way + dmath::PI / 2.0, 62.0 * side);
        let aim = angle(mouth, on);
        let kick = 22.0 * hop(b, -0.02, 0.5);
        let aims = (
            up(polar(mouth, aim, -HERALD - kick), 52.0),
            (dmath::cos(aim), dmath::sin(aim), 0.03),
        );
        let down = spring(seg(b, AIMS.0, AIMS.1 + 0.25)) * (1.0 - eo(seg(b, 0.6, 1.0)));
        let at = between(stands.0, aims.0, down);
        let dir = between(stands.1, aims.1, down);
        let long = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt().max(0.1);
        let dir = (dir.0 / long, dir.1 / long, dir.2 / long);
        herald(fx, at, dir, k, b + 0.3 * i as f64);
        let bell = moved(at, (dir.0 * HERALD * k, dir.1 * HERALD * k, dir.2 * HERALD * k));
        // a call as each of them comes, and one from both
        for call in [comes, -1.0] {
            if let Some(u) = after(b, call, 0.5) {
                fx.ring3(
                    moved(bell, (0.0, 0.0, 10.0 + 34.0 * u)),
                    14.0 + 40.0 * eo(u),
                    13.0 * (1.0 - u) + 3.0,
                    ROYAL,
                    1.0 - u,
                );
            }
        }
        // and the blast: wave after wave out of the bell, wider and wider
        let c = if i == 0 { ROYAL } else { mix(CRIMSON, WHITE, 0.12) };
        for wave_no in 0..5u32 {
            let starts = -0.26 + 0.11 * f64::from(wave_no);
            if let Some(u) = after(b, starts, 0.34) {
                let r = (dist((bell.0, bell.1), on) + 20.0) * u;
                let c = if wave_no % 2 == 0 { c } else { mix(c, WHITE, 0.4) };
                fx.arc3(
                    (bell.0, bell.1, 50.0),
                    12.0 + r,
                    aim - 0.38,
                    aim + 0.38,
                    22.0 - 5.0 * u,
                    c,
                    1.0 - 0.4 * u * u,
                );
            }
        }
    }
    if b >= 0.0 {
        let (at, to) = s.side(foe, me);
        fx.blow(at, Some(to), ROYAL, 1.25, age, u64::from(p.sn));
        for i in 0..3u32 {
            if let Some(u) = after(b, 0.13 * f64::from(i), 0.65) {
                let c = if i == 1 { mix(CRIMSON, WHITE, 0.2) } else { ROYAL };
                fx.arc3(
                    up(on, 46.0),
                    46.0 + 86.0 * eo(u),
                    way - 0.95,
                    way + 0.95,
                    17.0 * (1.0 - u) + 4.0,
                    c,
                    1.0 - u,
                );
            }
        }
    }
}

/// How long a herald's trumpet is.
const HERALD: f64 = 168.0;

/// A herald's long trumpet from `at` toward `dir`, `k` of its size, its flag blowing.
fn herald(fx: &mut Fx, at: P3, dir: P3, k: f64, b: f64) {
    let place = Place::axis(at, dir);
    let mut t = Tool::sized(place, k);
    let dark = mix(ROYAL, [150.0, 80.0, 10.0], 0.45);
    t.rod((0.0, 0.0), (HERALD - 34.0, 0.0), 5.2, ROYAL)
        .metal()
        .slab(
            &[
                (HERALD - 46.0, 5.0),
                (HERALD - 22.0, 11.0),
                (HERALD, 31.0),
                (HERALD, -31.0),
                (HERALD - 22.0, -11.0),
                (HERALD - 46.0, -5.0),
            ],
            ROYAL,
        )
        .metal()
        .oval((HERALD, 0.0), 7.0, 31.0, mix(ROYAL, WHITE, 0.45))
        .oval((HERALD + 1.0, 0.0), 4.0, 23.0, dark)
        .rod((-6.0, 0.0), (2.0, 0.0), 8.0, mix(ROYAL, WHITE, 0.3));
    for x in [26.0, 104.0] {
        t.rod((x - 3.0, 0.0), (x + 3.0, 0.0), 8.0, dark);
    }
    fx.tool(t);
    // its flag hangs from the tube, whichever way that points
    let hang = |x: f64, down: f64| -> P3 {
        let q = place.point((k * x, 0.0));
        let blows = 0.10 * down * wave(0.75 * b + 0.006 * x + 0.004 * down);
        (q.0 + blows, q.1 + 2.0, q.2 - k * down)
    };
    const LONG: f64 = 92.0;
    let (a, z) = (30.0, 100.0);
    let mid = 0.5 * (a + z);
    let outline = vec![
        hang(a, 0.0),
        hang(z, 0.0),
        hang(z, 0.5 * LONG),
        hang(z, LONG),
        hang(mid, 0.76 * LONG),
        hang(a, LONG),
        hang(a, 0.5 * LONG),
    ];
    let inner = |ins: f64| {
        vec![
            hang(a + ins, 0.0),
            hang(z - ins, 0.0),
            hang(z - ins, LONG - 1.9 * ins),
            hang(mid, 0.76 * LONG - 1.3 * ins),
            hang(a + ins, LONG - 1.9 * ins),
        ]
    };
    // three points of a crown on it
    let sign = [
        (mid - 17.0, 50.0),
        (mid - 21.0, 24.0),
        (mid - 9.0, 36.0),
        (mid, 18.0),
        (mid + 9.0, 36.0),
        (mid + 21.0, 24.0),
        (mid + 17.0, 50.0),
    ];
    let centre = hang(mid, 0.5 * LONG);
    fx.panes(
        (centre.0, centre.1 + 4.0, centre.2),
        Panes {
            edge: outline.clone(),
            panes: vec![
                (outline, ROYAL, 1.0),
                (inner(6.0), CRIMSON, 1.0),
                (sign.iter().map(|q| hang(q.0, q.1)).collect(), ROYAL, 1.0),
            ],
            glint: 0.0,
        },
    );
}

/// When he stamps down, in beats after he came.
const STAMPS: f64 = 0.65;

/// Where the guard stands: at the king's right hand, or behind him where there is no floor or the stage ends.
fn at_his_side(s: &Scene, king: usize, t: f64) -> (f64, f64) {
    const LOOKS: usize = 5;
    let mut sum = (0.0, 0.0);
    for i in 0..LOOKS {
        let (x, y) = s.foot_at(king, t - 0.05 * i as f64);
        let right = (x + 70.0, y - 14.0);
        let left = (x - 70.0, y - 14.0);
        let there = [right, left]
            .into_iter()
            .find(|&(px, py)| s.geo.holds((px + 18.0 * (px - x).signum(), py)));
        let q = there.unwrap_or((x + 22.0, y - 44.0));
        sum = (sum.0 + q.0 - x, sum.1 + q.1 - y);
    }
    let now = s.foot_at(king, t);
    (now.0 + sum.0 / LOOKS as f64, now.1 + sum.1 / LOOKS as f64)
}

/// The two things he does at the end: from when he has it under his arm until it is dumped, in the beats of the stay.
fn duty(it: &Stay) -> Option<(&Told, f64)> {
    let carries = it.all("carries").next()?;
    let ends = it.all("dumped").next().map_or(it.goes, |t| t.b);
    Some((carries, ends))
}

/// How the one he has got hangs under his arm, and how it is dumped.
fn under_his_arm(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some((carries, ends)) = duty(it) else {
        return Body::SAME;
    };
    if carries.who.first() != Some(&who) || b < carries.b - 0.2 {
        return Body::SAME;
    }
    let (from, to) = (carries.b - 0.15, ends);
    if b < to {
        let up_now = spring(seg(b, from, from + 0.3));
        let over = eo(seg(b, to - 0.55, to - 0.25));
        let falls = ei(seg(b, to - 0.22, to));
        let kicks = wave(2.5 * b) * seg(b, from, from + 0.2) * (1.0 - over);
        return Body {
            by: (0.0, 0.0, (38.0 * up_now + 84.0 * over) * (1.0 - falls)),
            roll: 90.0 * up_now + 13.0 * kicks + 90.0 * over,
            ..Body::SAME
        };
    }
    // flat on its head, and up again
    let flat = 0.42 * (1.0 - eo(seg(b, to + 0.05, to + 0.5)));
    Body {
        by: (0.0, 0.0, 26.0 * hop(b, to + 0.25, to + 0.75)),
        roll: 180.0 + 180.0 * eo(seg(b, to + 0.35, to + 1.0)),
        squash: (1.0 + flat, 1.0 - flat),
        ..Body::SAME
    }
}

fn guard_on_duty(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    /// How long he takes to get to whoever has hit the king.
    const RUNS: f64 = 0.55;
    let out = b - it.goes;
    let seed = u64::from(it.id);
    let home = at_his_side(s, it.by, s.t);
    if b < STAMPS {
        // he comes down, already standing to attention
        let high = 420.0 * (1.0 - ei(seg(b, 0.1, STAMPS)));
        let near = seg(b, 0.0, STAMPS);
        fx.floor().disc(home, 30.0 * near, INK, 0.4 * near);
        if b > 0.1 {
            Guard::new(up(home, high)).draw(fx);
        }
        return;
    }
    if let Some(u) = after(b, STAMPS, 0.8) {
        fx.dust(home, 56.0, u, seed);
        fx.shock(home, 110.0, seg((b - STAMPS) * s.beat, 0.0, 0.4), CRIMSON);
    }
    let lands = 0.22 * hop(b, STAMPS - 0.02, STAMPS + 0.35);
    let Some((carries, ends)) = duty(it) else {
        // beside the king, and he never moves a muscle
        let before = at_his_side(s, it.by, s.t - 0.06);
        let walks = (dist(home, before) / 9.0).min(1.0);
        let mut he = Guard::new(up(home, 0.0));
        (he.march, he.beat, he.squash) = (walks, 2.0 * b, lands);
        he.leaves(fx, out, it.id);
        return;
    };
    let foe = carries.who.first().copied().unwrap_or(it.by);
    let c = carries.b;
    // he goes and gets it, and walks behind it
    let goal = |i: usize| carries.sq.get(i).map_or(home, |&q| s.at(q));
    let ahead = goal(1).0 - goal(0).0;
    let side = if ahead.abs() > 1.0 {
        -ahead.signum()
    } else if s.geo.holds((goal(1).0 - 84.0, goal(1).1)) {
        -1.0
    } else {
        1.0
    };
    // (if there is no floor behind it he picks it up from the back)
    let beside = s.geo.holds((goal(0).0 + 74.0 * side, goal(0).1));
    let place = |b: f64| -> (f64, f64) {
        let (x, y) = s.foot_at(foe, it.from + b * s.beat);
        let k = if beside { 1.0 } else { eo(seg(b, c, c + 0.5)) };
        (x + lerp(16.0, 50.0, k) * side, y - lerp(34.0, 12.0, k))
    };
    let (at, walks) = if b < c - 0.15 {
        let u = seg(b, c - 0.15 - RUNS, c - 0.15);
        (along(home, place(c - 0.15), u), if u > 0.0 { 1.0 } else { 0.0 })
    } else {
        (place(b.min(ends)), 1.0 - seg(b, ends - 0.55, ends - 0.5))
    };
    let holds = seg(b, c - 0.2, c - 0.05) * (1.0 - seg(b, ends - 0.05, ends));
    let over = eo(seg(b, ends - 0.55, ends - 0.25)) * holds;
    let mut he = Guard::new(up(at, 0.0));
    (he.march, he.beat, he.squash) = (walks, 2.0 * b, lands + 0.12 * hop(b, ends - 0.05, ends + 0.3));
    (he.holds, he.over, he.arm) = (holds, over, -side);
    he.leaves(fx, out - 0.35, it.id);
    if holds > 0.0 && s.there(foe) {
        // his sleeve right round it, and his white glove
        let (x, y, h) = s.mid(foe);
        let mut arm = Tool::new(Place::facing(moved((x, y, h), (0.0, 40.0, 40.0)), 0.0));
        let from = (at.0 - 18.0 * side - x, 0.707 * (68.0 - h - at.1 + y));
        let hand = (-side * lerp(17.0, 4.0, over), lerp(-9.0, -30.0, over));
        arm.taper(
            &[from, (0.5 * (from.0 + hand.0), 0.5 * (from.1 + hand.1) - 7.0), hand],
            10.0 * holds,
            9.0 * holds,
            CRIMSON,
        )
        .rod(
            (hand.0 + side, hand.1),
            (hand.0 - 5.0 * side, hand.1 + 1.0),
            11.0 * holds,
            GLOVE,
        );
        fx.tool(arm);
    }
    let drop = b - ends;
    if drop >= 0.0 {
        let foot = s.at(it
            .all("dumped")
            .next()
            .and_then(|t| t.sq.first().copied())
            .unwrap_or(it.came.sq[0]));
        let age = drop * s.beat;
        fx.blow(
            up((foot.0 + 20.0, foot.1 + 18.0), 14.0),
            None,
            CRIMSON,
            1.15,
            age,
            seed + 3,
        );
        fx.shock(foot, 150.0, seg(age, 0.0, 0.42), ROYAL);
        fx.dust(foot, 84.0, seg(drop, 0.0, 1.0), seed + 4);
        crowns_round(fx, s, foe, 0.45 * drop, there(drop, 0.5, 1.9, 0.3));
    }
}

/// A palace guard: a red coat, white gloves, and a black fur hat that is bigger than the rest of him.
struct Guard {
    at: P3,
    /// How high he lifts his feet, 0 stands still; they go by `beat`.
    march: f64,
    beat: f64,
    /// How far he is pressed together.
    squash: f64,
    /// How far one arm is away round somebody, on which side of him (-1 left, 1 right), and how far both are up over his head.
    holds: f64,
    arm: f64,
    over: f64,
}

const FUR: V3 = [40.0, 36.0, 52.0];
const NAVY: V3 = [44.0, 50.0, 92.0];

impl Guard {
    /// How big he is.
    const SIZE: f64 = 0.92;

    fn new(at: P3) -> Guard {
        Guard {
            at,
            march: 0.0,
            beat: 0.0,
            squash: 0.0,
            holds: 0.0,
            arm: 1.0,
            over: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        self.under_his_hat(fx, 0.0, 1.0);
    }

    /// Drawn until he goes, `out` beats ago: then his hat comes down over all of him, and is gone with a puff of fur.
    fn leaves(&self, fx: &mut Fx, out: f64, id: u32) {
        if out < 1.15 {
            let down = ei(seg(out, 0.25, 0.6));
            let size = 1.0 + 0.18 * hop(out, 0.58, 0.85) - ei(seg(out, 0.95, 1.15));
            self.under_his_hat(fx, down, size);
        }
        let foot = (self.at.0, self.at.1);
        fx.dust(foot, 44.0, seg(out, 0.6, 1.2), u64::from(id) + 9);
        cloud(
            fx,
            up(foot, 30.0),
            46.0,
            8,
            mix(FUR, WHITE, 0.25),
            seg(out, 1.05, 1.7),
            id + 9,
        );
    }

    /// He as he stands, his hat down over him by `down` (0 to 1).
    fn under_his_hat(&self, fx: &mut Fx, down: f64, size: f64) {
        if size < 0.05 {
            return;
        }
        let flat = 1.0 - self.squash;
        let mut t = Tool::sized(Place::facing(self.at, 0.0), Guard::SIZE * size);
        let y = |v: f64| v * flat;
        if down < 0.95 {
            for (x, phase) in [(-9.0, 0.0), (9.0, 0.5)] {
                let lift = 13.0 * self.march * wave(self.beat + phase).max(0.0);
                t.rod((x, y(34.0)), (x, 9.0 + lift), 7.4, NAVY)
                    .rod(
                        (x + 5.5 * f64::signum(x), y(34.0)),
                        (x + 5.5 * f64::signum(x), 12.0 + lift),
                        1.6,
                        CRIMSON,
                    )
                    .rod((x - 3.0, 4.0 + lift), (x + 5.0, 4.0 + lift), 5.6, [26.0, 24.0, 34.0]);
            }
            let sway = 5.0 * self.march * wave(self.beat);
            for x in [-1.0, 1.0] {
                // (the one toward whoever he has got is drawn over that one)
                if x * self.arm > 0.0 && self.holds > 0.3 {
                    continue;
                }
                let hand = (
                    x * lerp(25.0, 20.0, self.over),
                    lerp(y(40.0) + x * sway, 128.0, self.over),
                );
                t.rod((21.0 * x, y(70.0)), hand, 6.6, CRIMSON).dot(hand, 7.4, GLOVE);
            }
            t.slab(
                &[
                    (-21.0, y(30.0)),
                    (-22.0, y(66.0)),
                    (-15.0, y(78.0)),
                    (15.0, y(78.0)),
                    (22.0, y(66.0)),
                    (21.0, y(30.0)),
                ],
                CRIMSON,
            )
            .rod((-20.0, y(45.0)), (20.0, y(45.0)), 3.6, WHITE)
            .slab(
                &[(-5.0, y(40.0)), (-5.0, y(50.0)), (5.0, y(50.0)), (5.0, y(40.0))],
                ROYAL,
            )
            .dot((0.0, y(57.0)), 3.0, ROYAL)
            .dot((0.0, y(67.0)), 3.0, ROYAL)
            .rod((-19.0, y(75.0)), (-13.0, y(77.0)), 4.6, ROYAL)
            .rod((13.0, y(77.0)), (19.0, y(75.0)), 4.6, ROYAL)
            .dot((0.0, y(88.0)), 14.0, [246.0, 192.0, 160.0])
            .taper(&[(-13.0, y(80.0)), (-4.0, y(83.0)), (0.0, y(82.0))], 1.6, 3.4, FUR)
            .taper(&[(13.0, y(80.0)), (4.0, y(83.0)), (0.0, y(82.0))], 1.6, 3.4, FUR);
        }
        // the hat, down to where his nose would be, with its fur
        let foot = lerp(y(89.0), 0.0, down);
        let c = (0.0, foot + 42.0);
        let fur: Vec<(f64, f64)> = (0..30)
            .map(|i| {
                let a = f64::from(i) * dmath::TAU / 30.0;
                let out = if i % 2 == 0 { 1.0 } else { 0.90 };
                (
                    c.0 + 38.0 * out * dmath::cos(a),
                    (c.1 + 46.0 * out * dmath::sin(a)).max(foot),
                )
            })
            .collect();
        t.slab(&fur, FUR)
            .taper(
                &[(-24.0, c.1 + 2.0), (-21.0, c.1 + 18.0), (-11.0, c.1 + 31.0)],
                2.0,
                3.4,
                mix(FUR, WHITE, 0.22),
            )
            .flat()
            .taper(
                &[(-13.0, c.1 - 2.0), (-10.0, c.1 + 10.0), (-3.0, c.1 + 18.0)],
                1.6,
                2.8,
                mix(FUR, WHITE, 0.16),
            )
            .flat()
            .taper(
                &[(27.0, foot + 20.0), (36.0, foot + 34.0), (35.0, foot + 56.0)],
                4.5,
                7.5,
                CRIMSON,
            );
        fx.tool(t);
    }
}

// ---- EXCALIBUR

const ROCK: V3 = [138.0, 136.0, 158.0];
const HILT: V3 = [70.0, 84.0, 200.0];

/// Whoever stands beside the stone hops as it comes down.
fn hops_beside(p: &Played, b: f64, who: usize) -> Body {
    let beside = p.told("stone").is_some_and(|t| t.who.contains(&who));
    if who == p.who {
        return Body {
            by: (0.0, 0.0, 14.0 * hop(b, 0.02, 0.4)),
            ..Body::SAME
        };
    }
    if !beside {
        return Body::SAME;
    }
    let k = hop(b, -0.01, 0.75);
    Body {
        by: (0.0, 0.0, 58.0 * k),
        roll: 26.0 * wave(1.3 * b) * k,
        squash: (1.0 + 0.24 * hop(b, 0.7, 1.05), 1.0 - 0.24 * hop(b, 0.7, 1.05)),
        ..Body::SAME
    }
}

/// It floats down out of a beam of light like something holy, and then it just drops.
fn stone_falls(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    /// When it stops floating.
    const DROPS: f64 = -0.42;
    let Some(q) = p.told("stone").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return;
    };
    if b < 0.0 {
        let shines = seg(b, -3.4, -2.6) * (1.0 - seg(b, DROPS, -0.1));
        light_from_above(fx, q, shines);
        let near = seg(b, -2.6, 0.0);
        for i in 0..3 {
            fx.floor()
                .disc(q, (18.0 + 40.0 * near) * (1.0 - 0.22 * f64::from(i)), INK, 0.18 * near);
        }
        let top = (headroom(s, up(q, 0.0)) - 190.0).clamp(60.0, 170.0);
        let comes = seg(b, -2.6, -2.0);
        if comes > 0.0 {
            let floats = top + 130.0 * (1.0 - eo(seg(b, -2.6, -1.4))) + 7.0 * wave(0.5 * b);
            let h = floats * (1.0 - ei(seg(b, DROPS, 0.0)));
            let sword = Sword::in_it(0.05 * wave(0.4 * b));
            rock(fx, up(q, h), 0.35 + 0.65 * eo(comes), 0.0, Some(sword));
            if b < DROPS {
                fx.glow(up(q, h + 60.0), 90.0, ROYAL, 0.35 * comes);
            }
        }
    } else {
        let age = b * s.beat;
        fx.blow(up((q.0, q.1 + 40.0), 14.0), None, WHITE, 1.35, age, u64::from(p.sn));
        fx.shock(q, 190.0, seg(age, 0.0, 0.45), ROYAL);
        fx.dust(q, 104.0, seg(b, 0.0, 1.2), u64::from(p.sn));
        fx.chips(up(q, 20.0), None, age, 0.9, 12, 330.0, ROCK, u64::from(p.sn));
        fx.scorch(q, 74.0, 0.9 * (1.0 - seg(b, 2.0, 3.6)), u64::from(p.sn));
        fx.flash(up(q, 60.0), ROYAL, 2.0, 170.0, age);
    }
}

/// A shaft of light on the boards at `q`, `k` strong.
fn light_from_above(fx: &mut Fx, q: (f64, f64), k: f64) {
    if k <= 0.0 {
        return;
    }
    fx.pool(q, 74.0, ROYAL, 1.1 * k);
    fx.lit(up(q, 70.0), ROYAL, 1.2 * k, 100.0);
    let (foot, high) = (46.0, 620.0);
    let pane = |a: f64, z: f64| {
        vec![
            up((q.0 + a * foot, q.1), 0.0),
            up((q.0 + z * foot, q.1), 0.0),
            up((q.0 + 0.5 * z * foot, q.1), high),
            up((q.0 + 0.5 * a * foot, q.1), high),
        ]
    };
    fx.panes(
        (q.0, q.1 - 40.0, 0.0),
        Panes {
            edge: Vec::new(),
            panes: vec![
                (pane(-1.0, 1.0), ROYAL, 0.17 * k),
                (pane(-0.62, 0.62), mix(ROYAL, WHITE, 0.5), 0.20 * k),
            ],
            glint: 0.0,
        },
    );
}

/// The sword as it stands in the stone.
#[derive(Clone, Copy)]
struct Sword {
    /// How far it leans, radians.
    leans: f64,
    /// How far it is out, floor units.
    out: f64,
}

impl Sword {
    fn in_it(leans: f64) -> Sword {
        Sword { leans, out: 0.0 }
    }
}

/// The stone at `at`, `size` of its size, sunk in by `gone` (0 to 1), and the sword in it if that is still there.
fn rock(fx: &mut Fx, at: P3, size: f64, gone: f64, sword: Option<Sword>) {
    let size = size * (1.0 - gone);
    if size < 0.05 {
        return;
    }
    if let Some(sw) = sword {
        // the blade goes into it: what is in the stone is not drawn
        let place = Place::facing(moved(at, (0.0, 6.0, 0.0)), 0.0);
        let foot = place.point((4.0 * size, 46.0 * size));
        let mut t = Tool::sized(Place::facing(foot, sw.leans), size);
        blade_up(&mut t, sw.out);
        fx.tool(t);
    }
    let mut t = Tool::sized(Place::facing(moved(at, (0.0, 14.0, 0.0)), 0.0), size);
    t.slab(
        &[
            (-58.0, -8.0),
            (-52.0, 22.0),
            (-34.0, 44.0),
            (-8.0, 52.0),
            (22.0, 50.0),
            (44.0, 34.0),
            (58.0, 6.0),
            (54.0, -10.0),
            (0.0, -16.0),
        ],
        ROCK,
    )
    .slab(
        &[(-34.0, 44.0), (-8.0, 52.0), (22.0, 50.0), (12.0, 36.0), (-20.0, 34.0)],
        mix(ROCK, WHITE, 0.42),
    )
    .slab(
        &[
            (22.0, 50.0),
            (44.0, 34.0),
            (58.0, 6.0),
            (54.0, -10.0),
            (26.0, -13.0),
            (12.0, 36.0),
        ],
        mix(ROCK, INK, 0.36),
    )
    .slab(
        &[(-52.0, 22.0), (-34.0, 44.0), (-20.0, 34.0), (-36.0, 8.0)],
        mix(ROCK, WHITE, 0.18),
    )
    .rod((-6.0, 41.0), (14.0, 43.0), 2.6, INK);
    fx.tool(t);
}

/// How much of the blade shows over the stone as long as nobody has it.
const SHOWS: f64 = 62.0;

/// The long sword standing on a page, its hilt up, pulled out of the stone by `out`: only what is out of it shows.
fn blade_up(t: &mut Tool, out: f64) {
    let hilt = out + SHOWS;
    let tip = (hilt - BLADE).max(-10.0);
    let point = if hilt - BLADE > -10.0 { 18.0 } else { 0.0 };
    t.slab(
        &[
            (-9.0, hilt),
            (-9.0, tip + point),
            (0.0, tip),
            (9.0, tip + point),
            (9.0, hilt),
        ],
        STEEL,
    )
    .metal()
    .rod((0.0, tip + point + 4.0), (0.0, hilt - 4.0), 1.8, WHITE);
    hilt_at(t, hilt);
}

/// How long its blade is, once it is out.
const BLADE: f64 = 190.0;

/// Guard, grip and pommel, up the page from `y`.
fn hilt_at(t: &mut Tool, y: f64) {
    t.rod((0.0, y + 6.0), (0.0, y + 32.0), 5.6, HILT)
        .rod((-26.0, y + 3.0), (26.0, y + 3.0), 5.8, ROYAL)
        .metal()
        .dot((-28.0, y + 3.0), 7.0, ROYAL)
        .dot((28.0, y + 3.0), 7.0, ROYAL)
        .dot((0.0, y + 38.0), 9.4, ROYAL)
        .dot((0.0, y + 38.0), 5.0, CRIMSON);
}

/// How long somebody hauls at it, and how long it lies there then.
const HAULS: f64 = 0.5;

/// Whoever pulls hangs on the hilt, slips off and lands on its back; and whom the king hits spins round.
fn at_the_sword(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&q) = it.came.sq.first() else {
        return Body::SAME;
    };
    let stone = s.at(q);
    let mut all = Body::SAME;
    for t in it.all("pulls").filter(|t| t.who.first() == Some(&who)) {
        let u = b - t.b;
        if !(0.0..1.2).contains(&u) {
            continue;
        }
        let Some(&at) = t.sq.first() else { continue };
        let way = angle(s.at(at), stone);
        let falls = -leans(way);
        let hangs = spring(seg(u, 0.0, 0.16)) * (1.0 - seg(u, HAULS - 0.08, HAULS));
        let heaves = wave(4.0 * u) * hangs;
        let lies = ei(seg(u, HAULS - 0.1, HAULS)) * (1.0 - eo(seg(u, HAULS + 0.28, HAULS + 0.5)));
        let off = polar((0.0, 0.0), way, 30.0 * hangs - 30.0 * lies + 7.0 * heaves);
        let thud = 0.3 * hop(u, HAULS - 0.01, HAULS + 0.25);
        all = all.and(Body {
            by: (off.0, off.1, 20.0 * hangs + 26.0 * hop(u, HAULS - 0.14, HAULS + 0.02)),
            roll: -falls * (16.0 + 9.0 * heaves) * hangs + falls * 100.0 * lies,
            squash: (1.0 - 0.10 * hangs + thud, 1.0 + 0.12 * hangs - thud),
            ..Body::SAME
        });
    }
    let Some(t) = it.all("swings").next() else { return all };
    let Some(&from) = t.sq.first() else { return all };
    let (u, me) = (b - t.b, s.at(from));
    if who == it.by {
        let way = angle(me, stone);
        let near = there(u, -0.98, -0.12, 0.2);
        let lifts = seg(u, DRAWS.0, DRAWS.1) * (1.0 - seg(u, -0.1, 0.05));
        let off = polar((0.0, 0.0), way, 16.0 * near - 22.0 * lifts * near);
        let turns = eo(seg(u, -0.2, 0.45));
        return all.and(Body {
            by: (off.0, off.1, 16.0 * lifts + 14.0 * hop(u, -0.15, 0.4)),
            roll: leans(way) * 12.0 * near * (1.0 - 1.8 * lifts),
            turn: 360.0 * turns * f64::from(u8::from(u < 0.45)),
            ..Body::SAME
        });
    }
    if t.who.contains(&who) && u >= 0.0 {
        let left = 1.0 - seg(u, 0.5, 1.3);
        let away = angle(me, s.foot(who));
        let off = polar((0.0, 0.0), away, 34.0 * bump(seg(u, 0.0, 1.0)));
        all = all.and(Body {
            by: (off.0, off.1, 40.0 * hop(u, 0.0, 0.8)),
            roll: leans(away) * 360.0 * eo(seg(u, 0.0, 1.1)),
            squash: (1.0 - 0.12 * left, 1.0 + 0.06 * left),
            ..Body::SAME
        });
    }
    all
}

/// When the king draws it, in beats before he swings it.
const DRAWS: (f64, f64) = (-0.72, -0.24);

fn sword_in_the_stone(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&sq) = it.came.sq.first() else { return };
    let q = s.at(sq);
    let out = b - it.goes;
    let swings = it.all("swings").next();
    // who hauls at it just now bends it
    let now = it.all("pulls").rfind(|t| (0.0..HAULS).contains(&(b - t.b)));
    let bent = now.map_or(0.0, |t| {
        let way = t.sq.first().map_or(0.0, |&at| angle(q, s.at(at)));
        let u = b - t.b;
        leans(way) * 0.17 * (1.0 + 0.8 * wave(4.0 * u)) * seg(u, 0.0, 0.15)
    });
    let slips = it.all("pulls").rfind(|t| b >= t.b + HAULS).map_or(0.0, |t| {
        let u = b - t.b - HAULS;
        0.16 * wave(3.0 * u) * dmath::exp(-3.0 * u)
    });
    let lands = 0.10 * wave(3.0 * b) * dmath::exp(-2.6 * b);
    let mut sword = Sword::in_it(bent + slips + lands);
    let mut has_it = true;
    if let Some(t) = swings {
        let u = b - t.b;
        sword.out = 0.72 * BLADE * eo(seg(u, DRAWS.0, DRAWS.1));
        has_it = u < DRAWS.1;
        excalibur(fx, s, it, t, u, q);
    }
    if !has_it && swings.is_none() {
        return;
    }
    let sinks = if swings.is_some() {
        seg(out, 0.5, 1.3)
    } else {
        seg(out, 0.0, 1.0)
    };
    rock(fx, up(q, 0.0), 1.0, ei(sinks), has_it.then_some(sword));
    if sinks > 0.0 {
        fx.dust(q, 70.0, sinks, u64::from(it.id) + 2);
    }
    // it gleams on every beat, so nobody can resist
    if has_it && sinks <= 0.0 {
        let beat = b.rem_euclid(1.0);
        let gleam = there(beat, 0.0, 0.55, 0.2);
        let tip = Place::facing(moved(up(q, 0.0), (0.0, 50.0, 50.0)), 0.0).point((24.0, 122.0 + sword.out));
        sparkle(fx, tip, 28.0 * gleam, WHITE);
        fx.lit(up(q, 90.0), ROYAL, 0.5 + 0.7 * (1.0 - beat), 84.0);
        fx.pool(q, 86.0, ROYAL, 0.45 * (1.0 - 0.6 * beat));
    }
    for t in it.all("pulls") {
        let (Some(&at), u) = (t.sq.first(), b - t.b) else {
            continue;
        };
        if !(0.0..1.6).contains(&u) {
            continue;
        }
        let (at, seed) = (s.at(at), u64::from(it.id) * 7 + (t.b * 4.0) as u64);
        let way = angle(q, at);
        let hands = up(polar(q, way, 26.0), 112.0);
        for k in [0.12, 0.34] {
            fx.splash(
                hands,
                (u - k) * s.beat,
                0.4,
                4,
                170.0,
                [190.0, 232.0, 255.0],
                seed + (k * 100.0) as u64,
            );
        }
        let fell = u - HAULS;
        if fell >= 0.0 {
            let foot = polar(at, way, 30.0);
            fx.blow(up((foot.0, foot.1 + 16.0), 12.0), None, STEEL, 0.9, fell * s.beat, seed);
            fx.dust(foot, 62.0, seg(fell, 0.0, 0.9), seed);
        }
    }
}

/// A white star with four long points, `r` out.
fn sparkle(fx: &mut Fx, at: P3, r: f64, col: V3) {
    if r < 3.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * dmath::TAU / 8.0,
                if i % 2 == 0 { r } else { 0.24 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, col).hot();
    fx.tool(t);
    fx.glow(at, 1.3 * r, ROYAL, 0.4);
}

/// The king has it: out with one little white glove, and once all round him, `u` beats after the swing.
fn excalibur(fx: &mut Fx, s: &Scene, it: &Stay, t: &Told, u: f64, stone: (f64, f64)) {
    crown(
        fx,
        s,
        it.by,
        there(u, -4.0, 4.0, 0.12),
        at_the_sword(s, it, t.b + u, it.by).roll,
    );
    if !(-1.0..1.9).contains(&u) {
        return;
    }
    let (me, seed) = (s.foot(it.by), u64::from(it.id) * 11);
    let first = t.who.first().map_or(stone, |&f| s.foot_at(f, it.from + t.b * s.beat));
    let hit = angle(me, first);
    let grip =
        |out: f64| Place::facing(up((stone.0, stone.1 + 24.0), 0.0), 0.0).point((4.0, 46.0 + SHOWS + 20.0 + out));
    if u < DRAWS.1 {
        // his glove goes over and takes it by the grip
        let goes = eo(seg(u, -0.98, DRAWS.0));
        let from = up(me, 60.0);
        let at = between(from, grip(0.72 * BLADE * eo(seg(u, DRAWS.0, DRAWS.1))), goes);
        glove(fx, at, 1.0);
        if u > DRAWS.0 {
            let k = bump(seg(u, DRAWS.0, DRAWS.1));
            sparkle(fx, moved(at, (16.0, 6.0, 40.0)), 40.0 * k, WHITE);
        }
        return;
    }
    // over his head, round, and up again
    let raised = 1.0 - ei(seg(u, -0.16, -0.06)) + eo(seg(u, 0.5, 0.75));
    let round = hit - 1.5 * dmath::PI * (1.0 - seg(u, -0.14, 0.0)) + dmath::TAU * eo(seg(u, 0.0, 0.42));
    let gone = 1.0 - ei(seg(u, 1.35, 1.75));
    let hand = up(
        polar(me, round, 26.0 * (1.0 - raised.min(1.0))),
        lerp(46.0, 96.0, raised.min(1.0)),
    );
    let place = if raised >= 0.5 {
        Place::facing(hand, 0.12 * wave(0.7 * u))
    } else {
        // (its page's up is where the blade points)
        let along = Place::axis(hand, (dmath::cos(round), dmath::sin(round), 0.0));
        Place {
            at: hand,
            x: along.y,
            y: along.x,
        }
    };
    let mut t2 = Tool::sized(place, gone);
    t2.slab(
        &[
            (-11.0, 14.0),
            (-11.0, BLADE - 14.0),
            (0.0, BLADE + 8.0),
            (11.0, BLADE - 14.0),
            (11.0, 14.0),
        ],
        STEEL,
    )
    .metal()
    .rod((0.0, 18.0), (0.0, BLADE - 14.0), 2.2, WHITE)
    .rod((0.0, 8.0), (0.0, -18.0), 5.6, HILT)
    .rod((-26.0, 12.0), (26.0, 12.0), 5.8, ROYAL)
    .metal()
    .dot((0.0, -24.0), 9.0, ROYAL)
    .dot((0.0, -24.0), 4.8, CRIMSON);
    fx.tool(t2);
    if gone > 0.3 {
        glove(fx, moved(hand, (0.0, 6.0, 4.0)), gone);
    }
    if raised > 0.9 && u > 0.7 {
        let k = there(u, 0.75, 1.35, 0.25);
        sparkle(fx, moved(place.point((0.0, BLADE)), (0.0, 6.0, 6.0)), 44.0 * k, WHITE);
    }
    // the flash all round
    if (-0.14..0.62).contains(&u) {
        let a0 = hit - 1.5 * dmath::PI;
        let from = lerp(a0, round, seg(u, 0.05, 0.5));
        let k = 1.0 - ei(seg(u, 0.2, 0.62));
        fx.blade(up(me, 46.0), 126.0, from, round, 104.0 * k, mix(ROYAL, WHITE, 0.55), k);
    }
    if u >= 0.0 {
        let age = u * s.beat;
        fx.shock(me, 170.0, seg(age, 0.0, 0.42), ROYAL);
        fx.ring3(
            up(me, 40.0),
            90.0 + 100.0 * eo(seg(u, 0.0, 0.5)),
            14.0,
            WHITE,
            1.0 - seg(u, 0.1, 0.6),
        );
        let (c, r) = s.geo.square_at(me);
        for (dc, dr) in [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)] {
            if s.geo.on(c + dc, r + dr) {
                fx.square(
                    Sq::new((c + dc) as i8, (r + dr) as i8),
                    ROYAL,
                    0.75 * (1.0 - seg(u, 0.1, 0.9)),
                );
            }
        }
        for (i, &foe) in t.who.iter().enumerate() {
            let (at, way) = s.side(foe, me);
            fx.blow(at, Some(way), WHITE, 1.35, age, seed + i as u64);
        }
        fx.flash(up(me, 90.0), WHITE, 2.4, 190.0, age);
    }
}

/// One little white glove at `at`.
fn glove(fx: &mut Fx, at: P3, k: f64) {
    if k < 0.1 {
        return;
    }
    let mut t = Tool::sized(Place::facing(moved(at, (0.0, 8.0, 8.0)), 0.0), 1.15 * k);
    t.rod((-15.0, -9.0), (-9.0, -5.0), 7.0, ROYAL)
        .dot((0.0, 0.0), 11.5, GLOVE)
        .rod((3.0, 6.0), (13.0, 7.0), 4.4, GLOVE)
        .rod((4.0, 0.0), (15.0, 0.0), 4.4, GLOVE)
        .rod((3.0, -6.0), (13.0, -7.0), 4.4, GLOVE);
    fx.tool(t);
}

// ---- KNIGHT SCHOOL

/// When the knights have risen, and when they sink away.
const RISE: (f64, f64) = (-3.6, -2.7);
const SINK: (f64, f64) = (0.95, 1.6);

/// Whoever marches is pressed down a little more with every blow; the king is on tiptoe, and his sword comes down.
fn at_school(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(lane) = p.told("lane") else { return Body::SAME };
    let (Some(&me), Some(&end)) = (lane.sq.first(), lane.sq.last()) else {
        return Body::SAME;
    };
    let way = angle(s.at(me), s.at(end));
    if who == p.who {
        let up_now = seg(b, KING.0, KING.1);
        let falls = ei(seg(b, -0.2, 0.0));
        let back = (1.0 - falls) * up_now;
        let off = polar((0.0, 0.0), way, -12.0 * back + 14.0 * falls * (1.0 - seg(b, 0.7, 1.1)));
        return Body {
            by: (off.0, off.1, 26.0 * eo(up_now) * (1.0 - falls)),
            roll: leans(way) * (-13.0 * back + 5.0 * back * wave(1.6 * b) + 14.0 * falls * (1.0 - seg(b, 0.7, 1.1))),
            squash: (1.0 - 0.10 * back, 1.0 + 0.14 * back),
            ..Body::SAME
        };
    }
    let mut all = Body::SAME;
    for t in p.all("step").filter(|t| t.who.first() == Some(&who)) {
        let k = hop(b, t.b - 0.03, t.b + 0.36);
        all = all.and(Body {
            squash: (1.0 + 0.24 * k, 1.0 - 0.30 * k),
            roll: 9.0 * k * if (t.n as u32).is_multiple_of(2) { 1.0 } else { -1.0 },
            ..Body::SAME
        });
    }
    if p.told("sword").is_some_and(|t| t.who.contains(&who)) && b > -0.02 {
        let flat = 0.5 * (1.0 - eo(seg(b, 0.55, 1.3)));
        all = all.and(Body {
            squash: (1.0 + flat, 1.0 - flat),
            roll: 6.0 * wave(3.0 * b) * (1.0 - seg(b, 0.55, 1.4)),
            ..Body::SAME
        });
    }
    all
}

/// When the king heaves his own sword up.
const KING: (f64, f64) = (-1.8, -0.9);

fn knight_school(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(lane) = p.told("lane") else { return };
    let Some((&me, row)) = lane.sq.split_first() else {
        return;
    };
    let Some(&end) = row.last() else { return };
    let (me, end) = (s.at(me), s.at(end));
    let way = angle(me, end);
    let gone = seg(b, SINK.0, SINK.1);
    let long = dist(me, end) + 44.0;
    // a carpet for whoever has to march
    let z = long * eo(seg(b, RISE.0 - 0.2, RISE.1 - 0.3));
    let a = long * ei(gone);
    if z - a > 4.0 {
        let laid = Laid {
            pts: vec![me, polar(me, way, long)],
            walk: 0.0,
            long,
        };
        for (w, col, k) in [(60.0, INK, 0.7), (54.0, ROYAL, 1.0), (44.0, VELVET, 1.0)] {
            strip(fx, laid.spot(a).0, laid.spot(z).0, w, col, k);
        }
        let n = (long / 25.0).ceil() as usize;
        for i in 0..n {
            let (u0, u1) = (i as f64 / n as f64 * long, (i + 1) as f64 / n as f64 * long);
            let (p0, p1) = (laid.spot(u0).0, laid.spot(u1).0);
            if u0 >= a && u1 <= z {
                hangs_over(fx, s, p0, p1, 54.0, VELVET);
            }
        }
    }
    let many = row.len().max(1) as f64;
    // (nobody stands in the air)
    let boards = row.iter().enumerate().filter(|(_, q)| s.geo.holds(s.at(**q)));
    for (i, &q) in boards {
        let (at, late) = (s.at(q), i as f64 / many);
        let comes = lerp(RISE.0, RISE.1 - 0.35, late);
        // a pair with nothing more to do sinks away at once; one that nobody passed goes with the last of the others
        let last = |here: bool| {
            let steps = p.all("step").filter(|t| !here || t.sq.contains(&q));
            steps.map(|t| t.b).reduce(f64::max)
        };
        let goes = last(true).or(last(false)).map_or(SINK.0, |t| (t + 0.32).min(SINK.0));
        let k = spring(seg(b, comes, comes + 0.35)) * (1.0 - ei(seg(b, goes, goes + 0.5)));
        // when somebody steps onto this square both swords come down
        let struck = p.all("step").filter(|t| t.sq.get(1) == Some(&q));
        let down = struck
            .map(|t| ei(seg(b, t.b - 0.16, t.b)) * (1.0 - eo(seg(b, t.b + 0.14, t.b + 0.42))))
            .fold(0.0, f64::max);
        for side in [-1.0, 1.0] {
            // (who stands nearer to us than the row stands between its squares and a little off it, or he would hide whoever
            // marches there; behind the last one there is no room for him where the stage ends)
            let across = way + side * dmath::PI / 2.0;
            let near = dmath::sin(across).max(0.0);
            let stands = |wide: f64| polar(polar(at, across, wide), way, 48.0 * near);
            if near > 0.5 && i + 1 == row.len() && !s.geo.holds(polar(stands(40.0), way, 24.0)) {
                continue;
            }
            let wide = 66.0 + 10.0 * near;
            let foot = if s.geo.holds(stands(wide)) {
                stands(wide)
            } else {
                stands(50.0)
            };
            fx.dust(foot, 34.0, seg(b, comes, comes + 0.75), u64::from(p.sn) + i as u64);
            if k > 0.05 {
                knight(fx, foot, at, way, k, down, b + 0.5 * late);
            }
        }
    }
    for (i, t) in p.all("step").enumerate() {
        let (Some(&foe), age) = (t.who.first(), (b - t.b) * s.beat) else {
            continue;
        };
        if (0.0..1.0).contains(&age) {
            let (x, y, h) = s.top(foe);
            let seed = u64::from(p.sn) * 13 + i as u64;
            fx.star((x, y + 4.0, h + 4.0), 46.0, STEEL, age, seed);
            fx.sparks((x, y, h + 6.0), WHITE, 10, age, seed);
            fx.flash((x, y, h), STEEL, 1.1, 80.0, age);
        }
    }
    kings_blow(fx, s, p, b, way);
}

/// One silver knight at floor point `foot`, `k` of his height, looking at the square `mid` of the row that goes `row` from the
/// king. The swords of a pair are a roof over a row that goes up the stage; along one from left to right they are held
/// upright. They come `down` on the head of whoever stands at `mid`.
fn knight(fx: &mut Fx, foot: (f64, f64), mid: (f64, f64), row: f64, k: f64, down: f64, b: f64) {
    let way = angle(foot, mid);
    let (side, near) = (dmath::cos(way), dmath::sin(way));
    let from_behind = near < -0.4;
    // (along a row from left to right they are smaller, so that they hide less)
    let level = dmath::cos(row).abs();
    let k = k * lerp(1.0, 0.88, level);
    let mut t = Tool::sized(Place::facing(up(foot, 0.0), 0.0), k);
    let dark = mix(STEEL, INK, 0.45);
    for x in [-8.0, 8.0] {
        t.rod((x, 24.0), (x, 9.0), 6.4, dark)
            .rod((x - 2.0 + 2.0 * side, 4.0), (x + 4.0 * side + 2.0, 4.0), 5.0, STEEL);
    }
    t.slab(
        &[
            (-17.0, 18.0),
            (-20.0, 44.0),
            (-12.0, 53.0),
            (12.0, 53.0),
            (20.0, 44.0),
            (17.0, 18.0),
        ],
        STEEL,
    )
    .metal();
    if from_behind {
        // his cape
        t.slab(&[(-13.0, 50.0), (-19.0, 12.0), (19.0, 12.0), (13.0, 50.0)], CRIMSON);
    } else {
        t.slab(
            &[
                (-7.0 + 4.0 * side, 46.0),
                (-8.0 + 4.0 * side, 16.0),
                (8.0 + 4.0 * side, 16.0),
                (7.0 + 4.0 * side, 46.0),
            ],
            CRIMSON,
        );
    }
    t.dot((-19.0, 46.0), 8.4, STEEL)
        .metal()
        .dot((19.0, 46.0), 8.4, STEEL)
        .metal();
    // a pot of a helmet with a slit, and its feather
    let lean = 1.5 * wave(0.5 * b);
    t.taper(
        &[
            (-4.0 * side, 78.0),
            (-9.0 * side + lean, 94.0),
            (-22.0 * side + 2.0 * lean - 4.0 * near.abs(), 96.0),
            (-29.0 * side + 2.0 * lean - 7.0 * near.abs(), 84.0),
        ],
        6.0,
        7.0,
        CRIMSON,
    )
    .slab(
        &[
            (-14.0, 52.0),
            (-15.0, 72.0),
            (-8.0, 82.0),
            (8.0, 82.0),
            (15.0, 72.0),
            (14.0, 52.0),
        ],
        mix(STEEL, WHITE, 0.25),
    )
    .metal();
    if !from_behind {
        t.rod((-9.0 + 6.0 * side, 68.0), (9.0 + 6.0 * side, 68.0), 3.0, INK)
            .rod((5.0 * side, 63.0), (5.0 * side, 55.0), 1.4, dark);
    }
    fx.tool(t);
    // the sword: in his hand at his side toward the king, or before him under the roof (who looks at us brings it down from his
    // other side, so that the two cross over a head)
    let other = if from_behind { 1.0 } else { 1.0 - 2.0 * down };
    let beside = (-17.0 * leans(row) * level * other, 0.0);
    let before = polar(beside, way, lerp(15.0, 10.0, level));
    let hand = (
        foot.0 + before.0 * k,
        foot.1 + before.1 * k,
        (54.0 + 44.0 * down * level) * k,
    );
    let to = |high: f64| {
        let p = polar(mid, way, 8.0);
        let d = (p.0 - hand.0, p.1 - hand.1, high * k - hand.2);
        let l = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt().max(1.0);
        ((d.0 / l, d.1 / l, d.2 / l), l)
    };
    let ((roof, roof_far), (head, head_far)) = (to(146.0), to(88.0));
    let strikes = if from_behind {
        (-0.55 * leans(row), -0.8, 0.25)
    } else {
        (-0.45 * leans(row), 0.9, 0.0)
    };
    let dir = between(
        between(roof, (0.0, -0.42, 0.9), level),
        between(head, strikes, level),
        down,
    );
    let long = lerp(lerp(roof_far, head_far, down) + 14.0, 112.0, level);
    // (what strikes a head isn't behind it)
    let hand = behind(hand, -80.0 * down * level * near.max(0.0));
    let mut blade = Tool::sized(Place::axis(moved(hand, (0.0, 4.0, 4.0)), dir), k);
    blade
        .slab(
            &[
                (8.0, 5.4),
                (long - 12.0, 5.4),
                (long, 0.0),
                (long - 12.0, -5.4),
                (8.0, -5.4),
            ],
            mix(STEEL, WHITE, 0.4),
        )
        .metal()
        .rod((8.0, -12.0), (8.0, 12.0), 3.4, ROYAL)
        .rod((-9.0, 0.0), (6.0, 0.0), 3.6, VELVET)
        .dot((0.0, 0.0), 6.6, dark);
    fx.tool(blade);
}

/// The king's own sword, far too big for him: up it wobbles, and down it falls.
fn kings_blow(fx: &mut Fx, s: &Scene, p: &Played, b: f64, way: f64) {
    const LONG: f64 = 222.0;
    let k = eo(seg(b, KING.0, KING.0 + 0.4)) * (1.0 - ei(seg(b, 0.95, 1.4)));
    let whom = p.told("sword").map(|t| t.who.clone()).unwrap_or_default();
    if k > 0.05 {
        let (x, y, h) = s.mid(p.who);
        let hand = up(polar((x, y), way, 34.0), h + 16.0);
        // up as far as there is room to see it, and at 0 it lies along the row
        let room = (headroom(s, up((x, y), 0.0)) - hand.2 + 14.0) / LONG;
        let steep = dmath::asin(room.clamp(0.35, 0.98));
        let wobble = 0.13 * wave(1.6 * b) * seg(b, KING.1 - 0.3, KING.1) * (1.0 - seg(b, -0.3, -0.2));
        let high = steep * eo(seg(b, KING.0, KING.1)) + wobble;
        let lifted = (-leans(way) * dmath::cos(high), 0.0, dmath::sin(high));
        let shakes = 0.05 * wave(4.0 * b) * dmath::exp(-3.0 * b.max(0.0)) * f64::from(u8::from(b >= 0.0));
        let flat = 0.20 + shakes;
        let falls = (
            dmath::cos(way) * dmath::cos(flat),
            dmath::sin(way) * dmath::cos(flat),
            dmath::sin(flat),
        );
        // (over his head and down, never through the floor)
        let u = ei(seg(b, -0.24, 0.0));
        let dir = moved(between(lifted, falls, u), (0.0, 0.0, 0.9 * bump(u)));
        let mut t = Tool::sized(Place::axis(hand, dir), k);
        t.slab(
            &[
                (16.0, 18.0),
                (LONG - 30.0, 21.0),
                (LONG, 0.0),
                (LONG - 30.0, -21.0),
                (16.0, -18.0),
            ],
            mix(STEEL, WHITE, 0.3),
        )
        .metal()
        .rod((22.0, 0.0), (LONG - 30.0, 0.0), 3.0, WHITE)
        .rod((12.0, -36.0), (12.0, 36.0), 7.4, ROYAL)
        .metal()
        .rod((-24.0, 0.0), (10.0, 0.0), 7.0, HILT)
        .dot((-31.0, 0.0), 11.0, ROYAL)
        .dot((-31.0, 0.0), 5.6, CRIMSON);
        fx.tool(t);
        glove(fx, hand, k);
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    for (i, foe) in whom.into_iter().enumerate() {
        let (x, y, h) = s.top(foe);
        let foot = s.foot(foe);
        let seed = u64::from(p.sn) * 3 + i as u64;
        fx.blow((x, y + 8.0, h + 2.0), None, ROYAL, 1.5, age, seed);
        fx.shock(foot, 180.0, seg(age, 0.0, 0.45), ROYAL);
        fx.dust(foot, 90.0, seg(b, 0.0, 1.0), seed);
        crowns_round(fx, s, foe, 0.45 * b, there(b, 0.35, 2.4, 0.3));
    }
}
