//! Synth, the glitch: The stage is only a screen to it: it programs the squares, cuts pieces out of the picture and breaks it.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => sequencer(fx, s, p, b),
        Slot::Lv2 => cuts(fx, s, p, b),
        _ => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pad" => pad(fx, s, it, b),
        "island" => island(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => goes_off(s, p, b, who),
        Slot::Lv2 => is_cut_out(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "pad" => on_a_pad(s, it, b, who),
        "island" => on_the_island(s, it, b, who),
        _ => Body::SAME,
    }
}

/// The colours of its screen.
const CYAN: V3 = [36.0, 222.0, 255.0];
const PINK: V3 = [255.0, 66.0, 190.0];
/// The case of a drum machine.
const CASE: V3 = [40.0, 36.0, 62.0];

// ---- Step sequencer

/// How high a pad lies when nothing happens, and how high it jumps.
const LIES: f64 = 9.0;
const JUMPS: f64 = 62.0;

/// Where the bar of light is, and how many columns it does in a beat (below 0: to the left).
fn the_bar(s: &Scene, p: &Played, b: f64) -> Option<(f64, f64)> {
    let bar = p.told("bar")?;
    let speed = 1.0 / bar.n;
    Some((s.at(*bar.sq.first()?).0 + 100.0 * speed * b, speed))
}

/// The floor is a drum machine: its pads glow faintly, and the bar of light runs over them column by column.
fn sequencer(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (geo, seed) = (s.geo, u64::from(p.sn));
    let (side, deep) = (geo.side(), geo.depth());
    let on = there(b, -3.4, 0.9, 0.5);
    let Some((x, speed)) = the_bar(s, p, b) else { return };
    // the grid of all its pads, and those of the columns the bar has just passed
    for (c, r) in geo.squares().filter(|_| on > 0.0) {
        let mid = 100.0 * (f64::from(c) + 0.5);
        let since = (x - mid) / (100.0 * speed);
        let lit = if since > -0.5 / speed.abs() && b > -2.0 {
            dmath::exp(-2.6 * (since + 0.5 / speed.abs()).max(0.0))
        } else {
            0.0
        };
        let wave_in = seg(on, 0.0, 1.0);
        let (px, py) = (100.0 * f64::from(c), 100.0 * f64::from(r));
        let col = mix(CYAN, WHITE, lit);
        fx.light()
            .rrect(px + 9.0, py + 9.0, 82.0, 82.0, 14.0, col, 0.1 * wave_in + 0.42 * lit);
    }
    // the bar itself: a tube between two carriages that run along the edges
    let there = seg(x, -40.0, 0.0) * (1.0 - seg(x, side, side + 40.0)) * seg(b, -2.0, -1.9);
    if there > 0.0 {
        fx.light().rrect(x - 13.0, 0.0, 26.0, deep, 4.0, WHITE, 0.75 * there);
        let rows = geo.rows as u32;
        for r in 0..rows {
            let y = 100.0 * f64::from(r);
            let pts = [((x, y - 2.0, 15.0), 7.5), ((x, y + 102.0, 15.0), 7.5)];
            fx.pipe(&pts, mix(CYAN, WHITE, 0.8), 1.0);
            fx.glow((x, y + 50.0, 16.0), 74.0, WHITE, 0.5 * there);
        }
        for y in [-9.0, deep + 9.0] {
            let mut t = Tool::new(Place::facing((x, y, 18.0), 0.0));
            t.slab(&[(-19.0, -15.0), (19.0, -15.0), (19.0, 15.0), (-19.0, 15.0)], CASE)
                .dot((0.0, 0.0), 8.0, WHITE)
                .hot();
            fx.tool(t);
        }
    }
    // BANG: squares of light run out from under the enemy
    let foe = p.told("pad").and_then(|t| Some((*t.sq.first()?, *t.who.first()?)));
    if let Some((q, foe)) = foe {
        let mid = s.at(q);
        for far in 1..=3_i32 {
            let Some(u) = after(b, 0.11 * f64::from(far), 0.42) else {
                continue;
            };
            let ring = geo
                .squares()
                .filter(|&(c, r)| (c - i32::from(q.c)).abs().max((r - i32::from(q.r)).abs()) == far);
            for (c, r) in ring {
                let k = (1.0 - u) * (1.0 - 0.25 * f64::from(far));
                fx.light().rrect(
                    100.0 * f64::from(c) + 9.0,
                    100.0 * f64::from(r) + 9.0,
                    82.0,
                    82.0,
                    14.0,
                    CYAN,
                    k,
                );
            }
        }
        if p.blows.iter().any(|h| h.who == foe) {
            let at = up(mid, 40.0);
            fx.blow(at, None, CYAN, 1.5, b * s.beat, seed);
            fx.sparks(at, CYAN, 14, b * s.beat, seed + 1);
        }
    }
    for (i, hit) in p.blows.iter().enumerate() {
        if foe.is_some_and(|f| f.1 == hit.who && hit.b.abs() < 0.02) {
            continue;
        }
        let (x, y) = s.foot(hit.who);
        fx.blow(
            (x, y, 34.0),
            None,
            PINK,
            0.95,
            (b - hit.b) * s.beat,
            seed + 5 + i as u64,
        );
    }
}

/// Whoever is over one that goes off is thrown up.
fn goes_off(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    if who == p.who
        && let Some(on) = p.told("pad").map(|t| t.b)
    {
        // it taps it on
        let k = hop(b, on - 0.35, on + 0.1);
        body = Body {
            squash: (1.0 + 0.14 * k, 1.0 - 0.2 * k),
            ..Body::SAME
        };
    }
    for hit in p.blows.iter().filter(|h| h.who == who) {
        let main = hit.b.abs() < 0.02;
        let most = (headroom(s, up(s.foot(who), 0.0)) - 2.0 * MID - 20.0).max(20.0);
        let (high, long): (f64, f64) = if main { (62.0, 1.0) } else { (22.0, 0.6) };
        body = body.and(Body {
            roll: if main { 14.0 * hop(b, hit.b, hit.b + long) } else { 0.0 },
            ..Body::up(high.min(most) * hop(b, hit.b, hit.b + long))
        });
    }
    body
}

/// How high the pad is, `b` beats after it was switched on.
fn high(it: &Stay, b: f64) -> f64 {
    let mut h = LIES * spring(seg(b, 0.0, 0.5)) * (1.0 - ei(seg(b, it.goes, it.goes + 0.4)));
    for jump in it.all("jumps") {
        h += JUMPS * hop(b, jump.b, jump.b + 0.55) - 5.0 * hop(b, jump.b - 0.18, jump.b);
    }
    h
}

/// The pad on the square of `it`, as it is now. The first turn it is cyan, then pink.
fn the_pad(s: &Scene, it: &Stay, b: f64) -> Option<Plate> {
    let q = *it.came.sq.first()?;
    let (x, y) = s.at(q);
    let round = |a: f64, z: f64| -> Vec<(f64, f64)> {
        let corners = [(-z, -a), (z, -a), (a, -z), (a, z), (z, a), (-z, a), (-a, z), (-a, -z)];
        corners.iter().map(|p| (x + p.0, y + p.1)).collect()
    };
    let first = it.all("jumps").next().map_or(2.0, |t| t.b);
    let col = mix(CYAN, PINK, seg(b, first + 1.0, first + 1.8));
    let flash = it
        .all("jumps")
        .map(|t| hop(b, t.b - 0.02, t.b + 0.7))
        .fold(0.0, f64::max);
    let pulse = 0.5 + 0.5 * wave(0.5 * b + 0.25);
    let on = (1.0 - hop(b, 0.0, 0.12)) * (1.0 - seg(b, it.goes, it.goes + 0.3));
    let glow = on * (0.3 + 0.14 * pulse + 0.7 * flash);
    let h = high(it, b);
    // (rubber, with a brighter middle where the lamp is)
    let bright = mix(col, WHITE, 0.2 + 0.5 * flash);
    Some(
        Plate::cut(s, &round(47.0, 36.0))
            .thick(14.0)
            .sides(mix(CASE, col, 0.4))
            .painted(mix(col, WHITE, 0.3 * flash), 1.0)
            .glowing(mix(col, WHITE, 0.25 * flash), glow)
            .paint(
                &round(36.0, 26.0),
                bright.map(|v| 0.5 * v),
                bright.map(|v| v * (0.16 + 0.6 * glow).min(1.0)),
            )
            .up(h),
    )
}

fn pad(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b > it.goes + 0.4 {
        return;
    }
    let (Some(mut pad), Some(&q)) = (the_pad(s, it, b), it.came.sq.first()) else {
        return;
    };
    let at = s.at(q);
    if let Some(v) = s.nearest(at, 46.0, |_| false).filter(|_| high(it, b) < 30.0) {
        // (its ring lies on the pad)
        let (at, col) = (s.foot(v), s.ring(v));
        for i in 0..20 {
            let a = |k: i32| f64::from(k) * dmath::TAU / 20.0;
            let quad = [
                polar(at, a(i), 36.0),
                polar(at, a(i + 1), 36.0),
                polar(at, a(i + 1), 43.0),
                polar(at, a(i), 43.0),
            ];
            pad = pad.paint(&quad, col.map(|v| 0.4 * v), col.map(|v| 0.75 * v));
        }
    }
    pad.draw(fx);
    let first = it.all("jumps").next().map_or(2.0, |t| t.b);
    let col = if b < first + 1.4 { CYAN } else { PINK };
    // it lights up like a button that is tapped
    if let Some(u) = after(b, 0.0, 0.7) {
        let r = 46.0 + 40.0 * eo(u);
        fx.light()
            .rrect(at.0 - r, at.1 - r, 2.0 * r, 2.0 * r, 20.0, CYAN, 0.5 * (1.0 - u));
        fx.glow(up(at, 20.0), 100.0, CYAN, 0.8 * (1.0 - u));
    }
    for jump in it.all("jumps") {
        let age = (b - jump.b) * s.beat;
        fx.star(up(at, 16.0), 34.0, mix(col, WHITE, 0.4), age, it.id.into());
        fx.flash(up(at, 30.0), col, 1.0, 130.0, age);
    }
}

/// Whoever stands on one is a little higher, and goes up with it.
fn on_a_pad(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&q) = it.came.sq.first() else {
        return Body::SAME;
    };
    let on = 1.0 - seg(dist(s.foot(who), s.at(q)), 34.0, 52.0);
    if on <= 0.0 || b > it.goes + 0.4 {
        return Body::SAME;
    }
    Body {
        ring: 1.0 - on,
        ..Body::up(high(it, b).max(0.0) * on)
    }
}

// ---- CUT AND PASTE

/// A floor point.
type Foot = (f64, f64);

/// The piece it cuts out: from its back left corner to its front right one, and when it is framed and when it is cut.
struct Cut<'t> {
    sq: &'t [Sq],
    who: &'t [usize],
    a: Foot,
    z: Foot,
    framed: f64,
    snip: f64,
}

/// How high over the hall the piece hangs.
const HANGS: f64 = 54.0;

impl<'t> Cut<'t> {
    fn of(s: &Scene, told: &'t Told, framed: f64) -> Cut<'t> {
        let far = |by: f64, pick: fn(f64, f64) -> f64| {
            let all = told.sq.iter().map(|q| s.at(*q));
            all.map(|p| (p.0 + by, p.1 + by))
                .reduce(|a, b| (pick(a.0, b.0), pick(a.1, b.1)))
                .unwrap_or((0.0, 0.0))
        };
        Cut {
            sq: &told.sq,
            who: &told.who,
            a: far(-50.0, f64::min),
            z: far(50.0, f64::max),
            framed,
            snip: 0.5 * framed,
        }
    }

    fn mid(&self) -> Foot {
        along(self.a, self.z, 0.5)
    }

    /// Where it is pasted: before the stage, over the crowd.
    fn pasted(&self, s: &Scene) -> P3 {
        let (half, side) = (0.5 * (self.z.0 - self.a.0), s.geo.side());
        let x = lerp(self.mid().0, 0.5 * side, 0.25).clamp(half, (side - half).max(half));
        (x, s.geo.depth() + 28.0 + 0.5 * (self.z.1 - self.a.1), HANGS)
    }

    /// The piece as it is `b` beats after the big one; none while it is a part of the stage. `back`: when it is in its hole
    /// again.
    fn piece(&self, s: &Scene, b: f64, back: f64) -> Option<Plate> {
        if b < self.snip || b >= back {
            return None;
        }
        let (home, there) = (up(self.mid(), 0.0), self.pasted(s));
        let plate = Plate::of(s, self.sq);
        if b < 0.0 {
            // it pops out, hangs on the pointer as a small copy, and is stamped down
            let u = seg(b, self.snip, 0.0);
            let k = eo(seg(u, 0.16, 0.8)) * 0.9 + 0.1 * seg(u, 0.8, 1.0);
            let small = seg(u, 0.05, 0.3) * (1.0 - ei(seg(u, 0.74, 1.0)));
            let p = between(home, there, k);
            let high = 46.0 * eo(seg(u, 0.0, 0.14)) + 74.0 * bump(u);
            let high = high * (1.0 - ei(seg(u, 0.8, 1.0)));
            return Some(
                plate
                    .sized(1.0 - 0.52 * small)
                    .to((p.0, p.1, p.2 + high))
                    .tipped(0.0, 0.16 * small * wave(1.5 * u)),
            );
        }
        let u = seg(b, back - 0.75, back);
        if u <= 0.0 {
            // it hangs there, not quite still
            let sinks = -20.0 * hop(b, 0.0, 0.4) + 5.0 * wave(0.25 * b);
            let tips = 0.05 * wave(0.25 * b + 0.1) + 0.1 * hop(b, 0.0, 0.7);
            return Some(plate.to(moved(there, (0.0, 0.0, sinks))).tipped(0.4, tips));
        }
        let p = between(there, home, ei(seg(u, 0.12, 1.0)));
        let high = 40.0 * eo(seg(u, 0.0, 0.3)) + 130.0 * bump(seg(u, 0.1, 1.0));
        Some(plate.to((p.0, p.1, p.2 + high * (1.0 - ei(seg(u, 0.55, 1.0))))))
    }

    /// The piece with the rings of all who stand on it.
    fn draw(&self, fx: &mut Fx, s: &Scene, b: f64, back: f64) {
        if let Some(mut plate) = self.piece(s, b, back) {
            for &v in self.who.iter().filter(|&&v| s.there(v)) {
                let on = stands_on(&plate, s.mid(v));
                plate = plate.ring(s, v, on);
            }
            plate.draw(fx);
        }
    }

    /// Whoever is on it goes along.
    fn takes(&self, s: &Scene, b: f64, back: f64, who: usize) -> Body {
        let (x, y) = s.foot(who);
        let on = x > self.a.0 && x < self.z.0 && y > self.a.1 && y < self.z.1;
        match self.piece(s, b, back) {
            Some(plate) if on => plate.rides(s, who, (x, y)),
            _ => Body::SAME,
        }
    }

    /// The hole it leaves: nothing but the grey and white checks behind every picture.
    fn checks(&self, fx: &mut Fx, s: &Scene) {
        /// How many to a square, along and across.
        const MANY: i32 = 3;
        let cell = 100.0 / f64::from(MANY);
        let mut hole = Plate::of(s, self.sq);
        for q in self.sq {
            let (x, y) = s.at(*q);
            for i in 0..MANY * MANY {
                let (c, r) = (i % MANY, i / MANY);
                let dark = (c + r + MANY * (i32::from(q.c) + i32::from(q.r))) % 2 == 0;
                let (col, light) = if dark {
                    ([44.0; 3], [66.0, 66.0, 76.0])
                } else {
                    ([70.0; 3], [146.0, 146.0, 158.0])
                };
                let (x, y) = (x - 50.0 + cell * f64::from(c), y - 50.0 + cell * f64::from(r));
                hole = hole.paint(
                    &[(x, y), (x + cell, y), (x + cell, y + cell), (x, y + cell)],
                    col,
                    light,
                );
            }
            // (the edge of the boards throws its shadow on them)
            if !self.sq.iter().any(|t| t.c == q.c && t.r + 1 == q.r) {
                let edge = [
                    (x - 50.0, y - 50.0),
                    (x + 50.0, y - 50.0),
                    (x + 50.0, y - 40.0),
                    (x - 50.0, y - 40.0),
                ];
                hole = hole.paint(&edge, [10.0, 8.0, 20.0], [22.0, 18.0, 36.0]);
            }
        }
        hole.draw(fx);
    }
}

/// Where on the plate, as a floor point where it was cut, a ball stands whose middle is at `mid` now.
fn stands_on(plate: &Plate, mid: P3) -> Foot {
    let m = plate.mid();
    let c = plate.at((m.0, m.1, 0.0));
    let to = |p: P3| (p.0 - c.0, p.1 - c.1, p.2 - c.2);
    let (x, y, z) = (
        to(plate.at((m.0 + 1.0, m.1, 0.0))),
        to(plate.at((m.0, m.1 + 1.0, 0.0))),
        to(plate.at((m.0, m.1, 1.0))),
    );
    let of = |a: P3, b: P3| a.0 * b.0 + a.1 * b.1 + a.2 * b.2;
    let foot = to((mid.0 - MID * z.0, mid.1 - MID * z.1, mid.2 - MID * z.2));
    let k = of(x, x).max(1e-6);
    (m.0 + of(foot, x) / k, m.1 + of(foot, y) / k)
}

/// The line between two corners in black and white dashes that run along it.
fn ants(fx: &mut Fx, (a, z): (Foot, Foot), b: f64) {
    const DASH: f64 = 17.0;
    let corners = [a, (z.0, a.1), z, (a.0, z.1), a];
    let mut so_far = -40.0 * b;
    for side in corners.windows(2) {
        let long = dist(side[0], side[1]);
        if long < 1.0 {
            continue;
        }
        let at = |d: f64| along(side[0], side[1], (d / long).clamp(0.0, 1.0));
        let mut pen = fx.light();
        pen.line(side[0], side[1], 11.0, INK, 0.9);
        let mut d = -(so_far.rem_euclid(2.0 * DASH));
        while d < long {
            if d + DASH > 0.0 {
                pen.line(at(d.max(0.0)), at(d + DASH), 7.0, WHITE, 1.0);
            }
            d += 2.0 * DASH;
        }
        so_far += long;
    }
}

/// The pointer of a computer, its tip at `at`.
fn pointer(fx: &mut Fx, at: P3, size: f64, pressed: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(
        Place::facing(behind(at, -40.0), 0.0),
        4.6 * size * (1.0 - 0.14 * pressed),
    );
    t.slab(
        &[
            (0.0, 0.0),
            (0.0, -17.0),
            (4.2, -13.2),
            (7.2, -20.0),
            (10.6, -18.5),
            (7.6, -11.8),
            (13.0, -11.6),
        ],
        WHITE,
    );
    fx.tool(t);
}

/// A pair of scissors on the floor at `at` that cuts toward `way`, `open` from 0 to 1.
fn scissors(fx: &mut Fx, at: Foot, way: f64, open: f64, size: f64) {
    const GRIP: V3 = [255.0, 92.0, 74.0];
    const BLADE: V3 = [226.0, 232.0, 246.0];
    let mut t = Tool::sized(Place::level((at.0, at.1, 16.0), way), size);
    for side in [-1.0, 1.0] {
        let a = side * (0.1 + 0.42 * open);
        let turn = |p: (f64, f64)| {
            let (c, z) = (dmath::cos(a), dmath::sin(a));
            (p.0 * c - p.1 * z, p.0 * z + p.1 * c)
        };
        // the grip on the other side of the screw
        let ring: Vec<(f64, f64)> = (0..=10)
            .map(|i| {
                let e = f64::from(i) * dmath::TAU / 10.0;
                turn((-52.0 + 19.0 * dmath::cos(e), side * 9.0 + 14.0 * dmath::sin(e)))
            })
            .collect();
        t.taper(&[turn((0.0, 0.0)), turn((-34.0, side * 5.0))], 6.0, 6.0, GRIP);
        t.taper(&ring, 6.5, 6.5, GRIP);
        t.slab(
            &[
                turn((-6.0, side * -7.0)),
                turn((-6.0, side * 7.0)),
                turn((40.0, side * 7.0)),
                turn((66.0, side * -2.0)),
            ],
            BLADE,
        );
    }
    t.dot((0.0, 0.0), 6.0, [120.0, 124.0, 150.0]);
    fx.tool(t);
}

fn cuts(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("frame") else { return };
    let cut = Cut::of(s, told, told.b);
    let (mid, seed) = (cut.mid(), u64::from(p.sn));
    let drags = cut.framed - 0.75;
    let me = s.mid(p.who);
    if b < cut.framed {
        // the pointer comes out of it and pulls the frame open
        let (go, pull) = (seg(b, drags - 0.55, drags), eo(seg(b, drags, cut.framed - 0.05)));
        let tip = along(cut.a, cut.z, pull);
        if pull > 0.0 {
            let (w, h) = (tip.0 - cut.a.0, tip.1 - cut.a.1);
            fx.light().rrect(cut.a.0, cut.a.1, w, h, 0.0, CYAN, 0.2);
            ants(fx, (cut.a, tip), b);
        }
        let from = moved(me, (0.0, 0.0, 30.0));
        let at = if go < 1.0 {
            between(from, up(cut.a, 4.0), eo(go))
        } else {
            up(tip, 4.0)
        };
        pointer(fx, at, seg(go, 0.0, 0.3), seg(pull, 0.0, 0.05));
        return;
    }
    if b < cut.snip {
        // the scissors run once round it
        let u = seg(b, cut.framed + 0.03, cut.snip - 0.04);
        fx.light().rrect(
            cut.a.0,
            cut.a.1,
            cut.z.0 - cut.a.0,
            cut.z.1 - cut.a.1,
            0.0,
            CYAN,
            0.2 + 0.4 * hop(b, cut.framed, cut.framed + 0.25),
        );
        ants(fx, (cut.a, cut.z), b);
        let corners = [cut.a, (cut.z.0, cut.a.1), cut.z, (cut.a.0, cut.z.1), cut.a];
        trace(fx, &corners, u, 9.0, [255.0, 236.0, 120.0], 0.0);
        let long: Vec<f64> = corners.windows(2).map(|l| dist(l[0], l[1])).collect();
        let mut left = u * long.iter().sum::<f64>();
        let mut i = 0;
        while i < 3 && left > long[i] {
            left -= long[i];
            i += 1;
        }
        let at = along(corners[i], corners[i + 1], (left / long[i].max(1.0)).min(1.0));
        let ways: Vec<f64> = corners.windows(2).map(|l| angle(l[0], l[1])).collect();
        let round = if i < 3 {
            seg(left, long[i] - 26.0, long[i] + 26.0)
        } else {
            0.0
        };
        let before = if i > 0 { seg(left, -26.0, 26.0) } else { 1.0 };
        let way = turned(turned(ways[i.max(1) - 1], ways[i], before), ways[(i + 1).min(3)], round);
        scissors(fx, at, way, 0.5 + 0.5 * wave(9.0 * u), 0.95);
        return;
    }
    if b < 0.0 {
        cut.checks(fx, s);
        cut.draw(fx, s, b, f64::INFINITY);
        // SNIP: it is out, and white light runs round the hole
        if let Some(u) = after(b, cut.snip, 0.45) {
            let e = 26.0 * eo(u);
            let (w, h) = (cut.z.0 - cut.a.0 + 2.0 * e, cut.z.1 - cut.a.1 + 2.0 * e);
            fx.light()
                .rrect(cut.a.0 - e, cut.a.1 - e, w, h, 10.0, WHITE, 0.55 * (1.0 - u));
        }
        fx.sparks(up(mid, 10.0), WHITE, 12, (b - cut.snip) * s.beat, seed);
        if let Some(piece) = cut.piece(s, b, f64::INFINITY) {
            pointer(fx, piece.at((cut.z.0 - 18.0, cut.z.1 - 26.0, 0.0)), 1.0, 1.0);
        }
        return;
    }
    // STAMP
    let (at, age) = (cut.pasted(s), b * s.beat);
    let pressed = 1.0 - seg(b, 0.15, 0.3);
    let (wide, off) = (0.5 * (cut.z.0 - cut.a.0), 70.0 * ei(seg(b, 0.4, 1.1)));
    let tip = (
        at.0 + wide - 18.0 + off,
        at.1 + 0.5 * (cut.z.1 - cut.a.1) - 26.0,
        at.2 + 4.0 + off,
    );
    pointer(fx, tip, 1.0 - seg(b, 0.8, 1.2), pressed);
    for (i, hit) in p.blows.iter().enumerate() {
        fx.blow(
            moved(s.mid(hit.who), (0.0, 0.0, -14.0)),
            None,
            CYAN,
            1.35,
            age,
            seed + i as u64,
        );
    }
    fx.apart_from_stage(|fx| {
        if let Some(u) = after(b, 0.0, 0.7) {
            fx.ring3(
                moved(at, (0.0, 0.0, -10.0)),
                120.0 + 90.0 * eo(u),
                12.0,
                WHITE,
                0.9 * (1.0 - u),
            );
        }
        cloud(
            fx,
            moved(at, (0.0, 10.0, -46.0)),
            110.0,
            8,
            SMOKE,
            seg(b, 0.0, 0.7),
            p.sn,
        );
    });
}

fn is_cut_out(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("frame").filter(|_| b < 0.0) else {
        return Body::SAME;
    };
    if who == p.who {
        return Body::SAME;
    }
    Cut::of(s, told, told.b).takes(s, b, f64::INFINITY, who)
}

/// The piece hangs outside, and its hole is in the stage, for a round. Then it jumps back.
fn island(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let cut = Cut::of(s, &it.came, -2.0);
    let mid = cut.mid();
    if b < it.goes {
        cut.checks(fx, s);
        cut.draw(fx, s, b, it.goes);
        return;
    }
    // SLAM
    let after_it = b - it.goes;
    fx.stage(Moved::up(-12.0 * hop(after_it, 0.0, 0.35)));
    let e = 60.0 * eo(seg(after_it, 0.0, 0.5));
    if let Some(u) = after(after_it, 0.0, 0.5) {
        let (w, h) = (cut.z.0 - cut.a.0 + 2.0 * e, cut.z.1 - cut.a.1 + 2.0 * e);
        fx.light()
            .rrect(cut.a.0 - e, cut.a.1 - e, w, h, 14.0, WHITE, 0.6 * (1.0 - u));
    }
    for (i, at) in [cut.a, (cut.z.0, cut.a.1), cut.z, (cut.a.0, cut.z.1), mid]
        .into_iter()
        .enumerate()
    {
        fx.dust(at, 60.0, seg(after_it, 0.0, 0.9), u64::from(it.id) + i as u64);
    }
    for hit in it.all("slams").flat_map(|t| &t.who) {
        let (x, y) = s.foot(*hit);
        fx.blow(
            (x, y, 30.0),
            None,
            CYAN,
            1.1,
            after_it * s.beat,
            u64::from(it.id) + *hit as u64,
        );
    }
}

fn on_the_island(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if b >= it.goes {
        let hit = it.all("slams").any(|t| t.who.contains(&who));
        return if hit {
            Body::up(46.0 * hop(b - it.goes, 0.0, 0.7))
        } else {
            Body::SAME
        };
    }
    let rides = Cut::of(s, &it.came, -2.0).takes(s, b, it.goes, who);
    if rides == Body::SAME {
        return rides;
    }
    // it looks down over the edge, and that is far
    let afraid = seg(b, 0.6, 1.2);
    rides.and(Body {
        roll: 5.0 * afraid * wave(0.5 * b),
        squash: (1.0 + 0.04 * afraid * wave(3.0 * b), 1.0 - 0.05 * afraid * wave(3.0 * b)),
        ..Body::SAME
    })
}
