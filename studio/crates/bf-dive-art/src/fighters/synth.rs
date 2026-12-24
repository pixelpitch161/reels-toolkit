//! Synth, the glitch: The stage is only a screen to it: it programs the squares, cuts pieces out of the picture and breaks it.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => sequencer(fx, s, p, b),
        Slot::Lv2 => cuts(fx, s, p, b),
        Slot::Lv3 => goes_to_sleep(fx, s, p, b),
        Slot::Low => breaks_the_picture(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pad" => pad(fx, s, it, b),
        "island" => island(fx, s, it, b),
        "drifts" => drifts(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => goes_off(s, p, b, who),
        Slot::Lv2 => is_cut_out(s, p, b, who),
        Slot::Lv3 => Body::SAME,
        Slot::Low => is_torn(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "pad" => on_a_pad(s, it, b, who),
        "island" => on_the_island(s, it, b, who),
        "drifts" => is_adrift(s, it, b, who),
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
    let (left, right, deep) = (geo.x0, geo.x1(), geo.depth());
    let on = there(b, -3.4, 0.9, 0.5);
    let Some((x, speed)) = the_bar(s, p, b) else { return };
    // the grid of all its pads, and those of the columns the bar has just passed
    for (c, r) in geo.squares().filter(|_| on > 0.0) {
        let (px, py) = geo.tc(f64::from(c), f64::from(r));
        let since = (x - px) / (100.0 * speed);
        let lit = if since > -0.5 / speed.abs() && b > -2.0 {
            dmath::exp(-2.6 * (since + 0.5 / speed.abs()).max(0.0))
        } else {
            0.0
        };
        let wave_in = seg(on, 0.0, 1.0);
        let col = mix(CYAN, WHITE, lit);
        fx.light()
            .rrect(px - 41.0, py - 41.0, 82.0, 82.0, 14.0, col, 0.1 * wave_in + 0.42 * lit);
    }
    // the bar itself: a tube between two carriages that run along the edges
    let there = seg(x, left - 40.0, left) * (1.0 - seg(x, right, right + 40.0)) * seg(b, -2.0, -1.9);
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
                let (x, y) = geo.tc(f64::from(c), f64::from(r));
                fx.light().rrect(x - 41.0, y - 41.0, 82.0, 82.0, 14.0, CYAN, k);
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

/// Whether the pad is outside with the piece of the stage it lies on ([`Cut`]).
fn is_outside(it: &Stay, b: f64) -> bool {
    let last = |name: &str| it.last(name, b).map(|t| t.b);
    last("leaves") > last("is_back")
}

/// The outline of a pad in the middle of a square at `(x, y)`: `a` to its sides, its corners cut off from `z` on.
fn rounded((x, y): Foot, a: f64, z: f64) -> Vec<Foot> {
    let corners = [(-z, -a), (z, -a), (a, -z), (a, z), (z, a), (-z, a), (-a, z), (-a, -z)];
    corners.iter().map(|p| (x + p.0, y + p.1)).collect()
}

/// A ring round `at` on a pad: [`Plate::ring`] would lie under its colours.
fn with_ring(mut on: Plate, at: Foot, col: V3) -> Plate {
    for i in 0..20 {
        let a = |k: i32| f64::from(k) * dmath::TAU / 20.0;
        let quad = [
            polar(at, a(i), 36.0),
            polar(at, a(i + 1), 36.0),
            polar(at, a(i + 1), 43.0),
            polar(at, a(i), 43.0),
        ];
        on = on.paint(&quad, col.map(|v| 0.4 * v), col.map(|v| 0.75 * v));
    }
    on
}

/// The pad on the square of `it`, as it is now. The first turn it is cyan, then pink.
fn the_pad(s: &Scene, it: &Stay, b: f64) -> Option<Plate> {
    let at = s.at(*it.came.sq.first()?);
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
        Plate::cut(s, &rounded(at, 47.0, 36.0))
            .thick(14.0)
            .sides(mix(CASE, col, 0.4))
            .painted(mix(col, WHITE, 0.3 * flash), 1.0)
            .glowing(mix(col, WHITE, 0.25 * flash), glow)
            .paint(
                &rounded(at, 36.0, 26.0),
                bright.map(|v| 0.5 * v),
                bright.map(|v| v * (0.16 + 0.6 * glow).min(1.0)),
            )
            .up(h),
    )
}

fn pad(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b > it.goes + 0.4 || is_outside(it, b) {
        return;
    }
    let (Some(mut pad), Some(&q)) = (the_pad(s, it, b), it.came.sq.first()) else {
        return;
    };
    let at = s.at(q);
    if let Some(v) = s.nearest(at, 46.0, |_| false).filter(|_| high(it, b) < 30.0) {
        // (its ring lies on the pad)
        pad = with_ring(pad, s.foot(v), s.ring(v));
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
    if on <= 0.0 || b > it.goes + 0.4 || is_outside(it, b) {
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
    pads: &'t [Sq],
    who: &'t [usize],
    a: Foot,
    z: Foot,
    framed: f64,
    snip: f64,
}

/// How high over the hall the piece hangs, and how big it is there: small enough to be in the picture, over the words that
/// a phone's app writes there.
const HANGS: f64 = 76.0;
const COPY: f64 = 0.76;

impl<'t> Cut<'t> {
    fn of(s: &Scene, told: &'t Told, pads: Option<&'t Told>, framed: f64) -> Cut<'t> {
        let far = |by: f64, pick: fn(f64, f64) -> f64| {
            let all = told.sq.iter().map(|q| s.at(*q));
            all.map(|p| (p.0 + by, p.1 + by))
                .reduce(|a, b| (pick(a.0, b.0), pick(a.1, b.1)))
                .unwrap_or((0.0, 0.0))
        };
        Cut {
            sq: &told.sq,
            pads: pads.map_or(&[], |t| &t.sq),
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
        let (half, left, right) = (0.5 * (self.z.0 - self.a.0), s.geo.x0, s.geo.x1());
        let x = lerp(self.mid().0, 0.5 * (left + right), 0.25).clamp(left + half, (right - half).max(left + half));
        (x, s.geo.depth() + 10.0 + 0.5 * COPY * (self.z.1 - self.a.1), HANGS)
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
                    .sized(lerp(1.0, COPY, seg(u, 0.05, 0.3)) * (1.0 - 0.42 * small))
                    .to((p.0, p.1, p.2 + high))
                    .tipped(0.0, 0.16 * small * wave(1.5 * u)),
            );
        }
        // it hangs there, not quite still, and flies back in the end
        let u = seg(b, back - 0.75, back);
        let hangs = 1.0 - seg(u, 0.0, 0.2);
        let sinks = -20.0 * hop(b, 0.0, 0.4) + 5.0 * hangs * wave(0.25 * b);
        let tips = 0.05 * hangs * wave(0.25 * b + 0.1) + 0.1 * hop(b, 0.0, 0.7);
        let p = between(there, home, ei(seg(u, 0.12, 1.0)));
        let high = 40.0 * eo(seg(u, 0.0, 0.3)) + 130.0 * bump(seg(u, 0.1, 1.0));
        let high = high * (1.0 - ei(seg(u, 0.55, 1.0)));
        Some(
            plate
                .sized(lerp(COPY, 1.0, seg(u, 0.1, 0.7)))
                .to((p.0, p.1, p.2 + high + sinks))
                .tipped(0.4, tips),
        )
    }

    /// The piece with the rings of all who stand on it.
    fn draw(&self, fx: &mut Fx, s: &Scene, b: f64, back: f64) {
        if let Some(mut plate) = self.piece(s, b, back) {
            for q in self.pads {
                let at = s.at(*q);
                plate = plate
                    .paint(&rounded(at, 47.0, 36.0), PINK.map(|v| 0.5 * v), PINK.map(|v| 0.35 * v))
                    .paint(&rounded(at, 36.0, 26.0), PINK.map(|v| 0.5 * v), PINK.map(|v| 0.6 * v));
            }
            for &v in self.who.iter().filter(|&&v| s.there(v) && s.health(v).0 > 0.0) {
                let on = stands_on(&plate, s.mid(v));
                plate = with_ring(plate, on, s.ring(v));
            }
            plate.draw(fx);
        }
    }

    /// Whoever is on it goes along.
    fn takes(&self, s: &Scene, b: f64, back: f64, who: usize) -> Body {
        let Some(plate) = self.piece(s, b, back) else {
            return Body::SAME;
        };
        let (x, y) = s.foot(who);
        let on = (x.clamp(self.a.0, self.z.0), y.clamp(self.a.1, self.z.1));
        // (whoever is knocked out there flies off from it)
        let flies_off = s.health(who).0 <= 0.0 && self.who.contains(&who);
        if on == (x, y) || flies_off {
            plate.rides(s, who, on)
        } else {
            Body::SAME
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
        4.4 * size * (1.0 - 0.14 * pressed),
    );
    t.slab(
        &[
            (0.0, 0.0),
            (0.0, -17.4),
            (4.1, -13.6),
            (8.0, -22.4),
            (11.4, -20.9),
            (7.6, -12.2),
            (13.0, -11.8),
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
    let cut = Cut::of(s, told, p.told("pads"), told.b);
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
        // (over whoever stands in the frame, as a pointer is over everything)
        let at = behind(at, -0.35 * (cut.z.1 - at.1).max(0.0));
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
    let (wide, off) = (0.5 * COPY * (cut.z.0 - cut.a.0), 70.0 * ei(seg(b, 0.4, 1.1)));
    let tip = (
        at.0 + wide - 18.0 + off,
        at.1 + 0.5 * COPY * (cut.z.1 - cut.a.1) - 26.0,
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
    Cut::of(s, told, None, told.b).takes(s, b, f64::INFINITY, who)
}

/// The piece hangs outside, and its hole is in the stage, for a round. Then it jumps back.
fn island(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let cut = Cut::of(s, &it.came, it.all("pads").next(), -2.0);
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
    let rides = Cut::of(s, &it.came, None, -2.0).takes(s, b, it.goes, who);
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

// ---- SCREENSAVER

/// The colours it drifts in, one after the other: a new one at every edge.
const SAVERS: [V3; 4] = [CYAN, PINK, [255.0, 222.0, 40.0], [80.0, 255.0, 110.0]];
/// How dark the stage is meanwhile.
const ASLEEP: f64 = 0.5;

/// How high it floats at depth `y`: at the back it would be behind the name of the move. (The same more for every step, so
/// that its way stays straight.)
fn floats(s: &Scene, y: f64) -> f64 {
    lerp(14.0, 74.0, y / s.geo.depth())
}

/// The stage as a screen that is off, `k` of the way.
fn dark(fx: &mut Fx, s: &Scene, k: f64) {
    let (left, right) = (s.geo.x0, s.geo.x1());
    fx.floor()
        .rect(left, 0.0, right - left, s.geo.depth(), [6.0, 4.0, 20.0], k);
}

/// The edges of the screen: the back one, the front one, the left one and the right one.
fn edges(s: &Scene) -> [(Foot, Foot); 4] {
    let (l, r, d) = (s.geo.x0 + 3.0, s.geo.x1() - 3.0, s.geo.depth() - 3.0);
    [
        ((l, 3.0), (r, 3.0)),
        ((l, d), (r, d)),
        ((l, 3.0), (l, d)),
        ((r, 3.0), (r, d)),
    ]
}

/// The screen goes off: its picture falls together to a line, and the line to a dot under the one it is about.
fn goes_to_sleep(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("drifts").filter(|t| !t.sq.is_empty()) else {
        return;
    };
    let (x, y) = s.at(told.sq[0]);
    let (l, r, d) = (s.geo.x0, s.geo.x1(), s.geo.depth());
    if b < 0.0 {
        let shut = ei(seg(b, -3.0, -2.1));
        if shut < 1.0 {
            // from the back and from the front it goes black, up to a line of light
            let (back, front) = (y * shut, d - (d - y) * shut);
            let mut pen = fx.floor();
            pen.rect(l, 0.0, r - l, back, [6.0, 4.0, 20.0], 0.8);
            pen.rect(l, front, r - l, d - front, [6.0, 4.0, 20.0], 0.8);
            let mut pen = fx.light();
            for at in [back, front] {
                pen.rect(l, at - 5.0, r - l, 10.0, WHITE, 0.4 + 0.6 * shut);
            }
        } else {
            dark(fx, s, lerp(0.8, ASLEEP, seg(b, -1.0, 0.0)));
            // the line runs together to a dot
            let u = ei(seg(b, -1.9, -1.1));
            let (left, right) = (lerp(l, x - 26.0, u), lerp(r, x + 26.0, u));
            let thick = 11.0 + 5.0 * bump(seg(b, -2.1, -1.8));
            let mut pen = fx.light();
            if u < 1.0 {
                pen.rect(left, y - 0.5 * thick, right - left, thick, WHITE, 1.0);
            }
            if u > 0.0 {
                let beats = 0.5 + 0.5 * wave(2.0 * b);
                pen.disc((x, y), 44.0 * u + 12.0 * beats, mix(WHITE, CYAN, 0.6 * beats), 0.85 * u);
            }
        }
        // and the frame of the screen lights up round it
        let u = seg(b, -1.1, -0.1);
        for (from, to) in edges(s) {
            let mid = along(from, to, 0.5);
            if u > 0.0 {
                fx.beam(
                    up(along(mid, from, u), 5.0),
                    up(along(mid, to, u), 5.0),
                    13.0,
                    CYAN,
                    0.8,
                );
            }
        }
        return;
    }
    // a click, and it is off the ground
    let age = b * s.beat;
    for (i, hit) in p.blows.iter().enumerate() {
        fx.blow(s.mid(hit.who), None, CYAN, 1.0, age, u64::from(p.sn) + i as u64);
    }
    for k in 0..3 {
        if let Some(u) = after(b, 0.12 * f64::from(k), 0.8) {
            fx.light()
                .ring((x, y), 40.0 + 90.0 * eo(u), 11.0, CYAN, 0.9 * (1.0 - u));
        }
    }
}

/// The way somebody drifts: the points it goes through, each with its beat.
fn course(s: &Scene, it: &Stay) -> Vec<(f64, Foot)> {
    let mut all = vec![(0.0, it.came.sq.first().map_or((0.0, 0.0), |q| s.at(*q)))];
    let mut shoved: Option<f64> = None;
    for t in &it.did {
        let (last, at) = all[all.len() - 1];
        match t.name.as_str() {
            "glides" => {
                // (over which column and row it is then: `n` is a hundred for a row and one for a column)
                let to = s.geo.tc(t.n.rem_euclid(100.0), (t.n / 100.0).floor());
                let when = shoved.take().map_or(t.b, |b| t.b.max(b + 0.45));
                all.push((when.max(last), to));
            }
            "shoved" => {
                // (up to there it went on as before)
                let (first, from) = if all.len() > 1 {
                    all[all.len() - 2]
                } else {
                    (last - 1.0, at)
                };
                let on = seg(t.b, last, last + 1.0) / (last - first).max(0.5);
                let got = (
                    (at.0 + (at.0 - from.0) * on).clamp(s.geo.x0 + 50.0, s.geo.x1() - 50.0),
                    (at.1 + (at.1 - from.1) * on).clamp(50.0, s.geo.depth() - 50.0),
                );
                all.push((t.b.max(last), got));
                if let Some(q) = t.sq.first() {
                    all.push((t.b.max(last) + 0.35, s.at(*q)));
                }
                shoved = Some(t.b);
            }
            _ => {}
        }
    }
    all
}

/// Where on its `course` it is at beat `b`.
fn on_course(course: &[(f64, Foot)], b: f64) -> Foot {
    let next = course.iter().position(|p| p.0 > b).unwrap_or(course.len());
    match (next.checked_sub(1).map(|i| course[i]), course.get(next)) {
        (Some(p), Some(q)) => along(p.1, q.1, seg(b, p.0, q.0)),
        (Some(p), None) => p.1,
        (None, _) => course.first().map_or((0.0, 0.0), |p| p.1),
    }
}

/// What colour it has at beat `b`.
fn saver(it: &Stay, b: f64) -> V3 {
    SAVERS[it.all("bounces").filter(|t| t.b <= b).count() % 4]
}

fn is_adrift(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let left = 1.0 - eo(seg(b, it.goes, it.goes + 0.6));
    if !it.came.who.contains(&who) || left <= 0.0 {
        return Body::SAME;
    }
    let (x, y) = s.foot(who);
    let on = on_course(&course(s, it), b.min(it.goes));
    let ticks = it.last("bounces", b).map_or(0.0, |t| 1.0 - seg(b, t.b, t.b + 0.4));
    let pops = hop(b, 0.0, 0.25);
    Body {
        by: (
            (on.0 - x) * left,
            (on.1 - y) * left,
            floats(s, on.1) * eo(seg(b, 0.0, 0.6)) * left,
        ),
        tint: dyed(s.color(who), saver(it, b), 0.85 * left * seg(b, 0.0, 0.2)),
        glow: (0.12 + 0.3 * ticks) * left,
        squash: (1.0 - 0.12 * ticks + 0.12 * pops, 1.0 + 0.1 * ticks - 0.16 * pops),
        ring: 1.0 - left,
        ..Body::SAME
    }
}

/// Somebody drifts over the sleeping stage. At every edge it gets another colour, and in a corner there are fireworks.
fn drifts(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    let way = course(s, it);
    let left = 1.0 - seg(b, it.goes, it.goes + 0.7);
    let (at, col) = (on_course(&way, b.min(it.goes)), saver(it, b));
    dark(fx, s, ASLEEP * left);
    let (l, r, d) = (s.geo.x0, s.geo.x1(), s.geo.depth());
    let touches = |p: Foot| [p.1 < 100.0, p.1 > d - 100.0, p.0 < l + 100.0, p.0 > r - 100.0];
    let bounced = it.last("bounces", b).map(|t| (t.b, touches(on_course(&way, t.b))));
    for (i, (from, to)) in edges(s).into_iter().enumerate() {
        let hit = bounced.filter(|t| t.1[i]).map_or(0.0, |t| 1.0 - seg(b, t.0, t.0 + 0.7));
        fx.beam(
            up(from, 5.0),
            up(to, 5.0),
            13.0 + 16.0 * hit,
            mix(col, WHITE, 0.6 * hit),
            (0.8 + 0.2 * hit) * left,
        );
    }
    if b < it.goes {
        // where it goes next: a dash, a gap, up to the edge and on from there
        let mut from = b + 0.35;
        for i in 0..18 {
            let to = from + 0.13;
            if to > (b + 4.0).min(it.goes) {
                break;
            }
            let k = 1.0 - 0.8 * seg(f64::from(i), 0.0, 18.0);
            fx.beam(
                up(on_course(&way, from), 5.0),
                up(on_course(&way, to), 5.0),
                8.0,
                saver(it, from),
                0.85 * k,
            );
            from += 0.22;
        }
        // the light it throws on the floor
        let lift = eo(seg(b, 0.0, 0.6));
        let mut pen = fx.light();
        pen.disc(at, 40.0, col, 0.35 * lift);
        pen.ring(at, 46.0, 9.0, col, lift);
        // what stays on a screen for a moment of something that moves
        if s.there(who) {
            for k in (1..6).rev() {
                let was = b - 0.32 * f64::from(k);
                if was > 0.0 {
                    let p = on_course(&way, was);
                    let a = 0.95 - 0.16 * f64::from(k);
                    fx.ghost(up(p, MID + floats(s, p.1)), who, MID, saver(it, was), a);
                }
            }
        }
    }
    let seed = u64::from(it.id);
    for t in it.all("bounces").filter(|t| b >= t.b) {
        let (p, new) = (on_course(&way, t.b), saver(it, t.b));
        let (age, on) = ((b - t.b) * s.beat, touches(p));
        let side = |a: bool, z: bool| {
            if a {
                -46.0
            } else if z {
                46.0
            } else {
                0.0
            }
        };
        let high = MID + floats(s, p.1);
        let edge = (p.0 + side(on[2], on[3]), p.1 + side(on[0], on[1]), high);
        fx.blow(up(p, high), None, new, 0.8, age, seed + t.b as u64);
        fx.star(edge, 40.0, new, age, seed + t.b as u64);
        fx.sparks(edge, new, 12, age, seed + t.b as u64);
    }
    if let Some(t) = it.last("corner", b) {
        in_the_corner(fx, s, on_course(&way, t.b), b - t.b, seed);
        fx.blow(s.mid(who), None, WHITE, 1.5, (b - t.b) * s.beat, seed);
    }
}

/// Fireworks in all four colours, from the corner inward.
fn in_the_corner(fx: &mut Fx, s: &Scene, at: Foot, b: f64, seed: u64) {
    let left = at.0 < 0.5 * (s.geo.x0 + s.geo.x1());
    let back = at.1 < 0.5 * s.geo.depth();
    let from = Place::facing(up(at, 90.0), 0.0);
    for (i, col) in SAVERS.into_iter().enumerate() {
        let (across, along) = ([10.0, 150.0, 40.0, 195.0][i], [30.0, 50.0, 190.0, 215.0][i]);
        // (on the screen: down from a back corner, up from a front one)
        let to = (if left { across } else { -across }, if back { -along } else { along });
        if let Some(u) = after(b, 0.17 * i as f64, 1.2) {
            burst(fx, from.point(to), 122.0 - 5.0 * i as f64, u, col, seed + i as u64);
        }
    }
}

/// A round firework that opens to `r`, hangs and falls.
fn burst(fx: &mut Fx, at: P3, r: f64, u: f64, col: V3, seed: u64) {
    const N: u64 = 16;
    let (far, falls) = (r * eo(seg(u, 0.0, 0.5)), 46.0 * u * u);
    let left = 1.0 - seg(u, 0.55, 1.0);
    let on = Place::facing(at, 0.0);
    let p = |a: f64, k: f64| {
        moved(
            on.point((far * k * dmath::cos(a), far * k * dmath::sin(a))),
            (0.0, 0.0, -falls * k),
        )
    };
    for i in 0..N {
        let a = (i as f64 + 0.5 * dice(seed as u32, i)) * dmath::TAU / N as f64;
        let inner = i % 2 == 1;
        let long = if inner { 0.62 } else { 1.0 };
        let hot = if inner { mix(col, WHITE, 0.35) } else { col };
        fx.trail(&[p(a, long * (0.35 + 0.4 * u)), p(a, long)], 10.0, hot, left);
        fx.glow(p(a, long), 16.0, hot, 0.8 * left);
    }
    fx.flash(at, col, 0.7, 2.0 * r, u);
}

// ---- WHITE NOISE

/// When the rules have everybody where its row has slipped to: the picture is whole again.
const WHOLE: f64 = 0.9;
/// When it tears, so that it is torn on the big beat, and until when it stands still then: somebody is in two halves.
const TEARS: f64 = -0.06;
const HALVES: f64 = 0.66;

/// A row that slips.
struct Strip {
    row: i8,
    /// How many squares to the right, and how many when somebody in it is cut in two at the edge (or half of it).
    by: f64,
    half: f64,
    /// Who goes round the edge.
    round: Vec<usize>,
}

/// The rows that slip.
fn strips(s: &Scene, p: &Played) -> Vec<Strip> {
    let wide = f64::from(s.geo.cols);
    let column = |who: usize| (s.foot_at(who, p.one - 0.01).0 - s.geo.x0) / 100.0 - 0.5;
    let mut all = Vec::new();
    for (slips, round) in p.all("slips").zip(p.all("round")) {
        let Some(row) = slips.sq.first().map(|q| q.r) else {
            continue;
        };
        // (whatever stands in a row stays there, and the others slip past it: the picture slips as the first one does)
        let on = |who: usize| slips.sq.iter().position(|q| (f64::from(q.c) - column(who)).abs() < 0.3);
        let goes = |who: usize| {
            let (i, n) = (on(who)? as i32, slips.sq.len() as i32);
            let to =
                f64::from(slips.sq[(i + slips.n as i32).rem_euclid(n) as usize].c) - f64::from(slips.sq[i as usize].c);
            Some(if to * slips.n < 0.0 {
                to + wide * slips.n.signum()
            } else {
                to
            })
        };
        let first = round.who.first().copied();
        let by = first.and_then(goes).unwrap_or(slips.n);
        let half = first.map_or(0.5 * by, |who| {
            if by > 0.0 {
                wide - 0.5 - column(who)
            } else {
                -0.5 - column(who)
            }
        });
        all.push(Strip {
            row,
            by,
            half,
            round: round.who.clone(),
        });
    }
    all
}

/// The picture flickers, its colours come apart, and then it tears: every row for itself.
fn breaks_the_picture(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(-3.2..2.0).contains(&b) {
        return;
    }
    // (everything jumps from one eighth of a beat to the next)
    let slot = (8.0 * (b + 4.0)).floor() as u64;
    let d = |k: u64| dice(p.sn, 1000 * slot + k);
    let rows = s.geo.rows as i8;
    // (it crackles as it tears)
    let crackles = seg(b, -0.2, -0.1) * (1.0 - seg(b, -0.06, 0.01));
    if b < TEARS {
        // it holds its breath just before
        let grows = seg(b, -3.2, -0.4) * (1.0 - seg(b, -0.36, -0.28));
        let on = if d(0) < 0.4 + 0.5 * grows { 1.0 } else { 0.3 };
        fx.snow((0.1 + 0.26 * grows) * on * seg(grows, 0.0, 0.05) + 0.6 * crackles);
        fx.apart((1.0 + 4.0 * grows) * on * seg(grows, 0.0, 0.05) + 5.0 * crackles);
        for r in 0..rows {
            let k = 10 + 2 * r as u64;
            if d(k) < 0.1 + 0.3 * grows && grows > 0.0 {
                let by = (d(k + 1) - 0.5) * (0.3 + 0.9 * grows);
                fx.tear(Tear { row: r.into(), by });
            }
        }
        bits(
            fx,
            s,
            (2.0 + 9.0 * grows) as u64,
            seg(grows, 0.0, 0.05).max(crackles),
            &d,
        );
        return;
    }
    // KRRK: the strips jump, stand still for a moment, and jump on
    let all = strips(s, p);
    let (to, on) = (seg(b, TEARS, -0.01), ei(seg(b, HALVES, HALVES + 0.13)));
    let jumps = crackles.max(hop(b, HALVES - 0.05, 0.88));
    fx.snow(0.55 * jumps + 0.05 * (1.0 - seg(b, 0.8, 1.1)));
    fx.apart(5.0 * jumps + 2.0 * (1.0 - seg(b, 0.8, 1.2)));
    bits(fx, s, (12.0 * jumps) as u64, 1.0, &d);
    for r in 0..rows {
        let own = all.iter().find(|a| a.row == r);
        let shakes = 0.03 * (d(200 + r as u64) - 0.5);
        let by = match own {
            Some(a) if b < WHOLE => (a.half + shakes) * to + (a.by - a.half) * on,
            // (the two halves don't fit at once)
            Some(a) if !a.round.is_empty() && d(300 + r as u64) < 0.4 * (1.0 - seg(b, 1.0, 1.6)) => 0.12,
            Some(_) => 0.0,
            None => (off_line(s, p, r) + shakes) * to * (1.0 - on),
        };
        fx.tear(Tear { row: r.into(), by });
        // the edges of the torn strips
        let white = to * (1.0 - on);
        if white > 0.0 && r > 0 {
            let y = 100.0 * f64::from(r);
            fx.beam((s.geo.x0, y, MID), (s.geo.x1(), y, MID), 7.0, WHITE, 0.75 * white);
        }
    }
    let round = |who: usize| all.iter().any(|a| a.round.contains(&who));
    for (i, hit) in p.blows.iter().enumerate() {
        let (at, seed) = (s.mid_at(hit.who, p.one), u64::from(p.sn) + 7 * i as u64);
        if b < WHOLE {
            fx.blow(
                at,
                None,
                if round(hit.who) { WHITE } else { CYAN },
                0.9,
                b * s.beat,
                seed,
            );
        }
        if round(hit.who) && b < HALVES {
            // where it is cut
            let flick = slot + 5 * i as u64;
            fx.bolt(
                &[(at.0, at.1, at.2 - 44.0), at, (at.0, at.1, at.2 + 44.0)],
                6.0,
                WHITE,
                1.0,
                flick,
            );
        }
        if let Some(u) = after(b, WHOLE, 0.6).filter(|_| s.health(hit.who).0 > 0.0) {
            fx.shock(s.foot(hit.who), 90.0, u, if round(hit.who) { WHITE } else { CYAN });
        }
    }
}

/// How far a row without an enemy is off for a moment: so that nobody who stands at its end is cut in two.
fn off_line(s: &Scene, p: &Played, row: i8) -> f64 {
    let far = 0.22 + 0.33 * dice(p.sn, 40 + row as u64);
    let y = 100.0 * f64::from(row) + 50.0;
    let stands = |x: f64| s.nearest((x, y), 45.0, |_| false).is_some();
    match (stands(s.geo.x0 + 50.0), stands(s.geo.x1() - 50.0)) {
        (true, true) => 0.06,
        (true, false) => far,
        (false, true) => -far,
        _ if row % 2 == 0 => far,
        _ => -far,
    }
}

/// Bits of the picture that are wrong: `n` of them, `k` strong.
fn bits(fx: &mut Fx, s: &Scene, n: u64, k: f64, d: &dyn Fn(u64) -> f64) {
    if k <= 0.0 {
        return;
    }
    let (left, right, deep) = (s.geo.x0, s.geo.x1(), s.geo.depth());
    let mut pen = fx.light();
    for i in 0..n {
        let at = |k: u64| d(500 + 10 * i + k);
        let (long, wide) = (50.0 + 150.0 * at(0), 12.0 + 24.0 * at(1));
        let (x, y) = (lerp(left, right - long, at(2)), lerp(0.0, deep - wide, at(3)));
        pen.rect(x, y, long, wide, [CYAN, PINK, WHITE][(i % 3) as usize], 0.8 * k);
    }
}

fn is_torn(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if b < TEARS {
        // the Synth itself is what makes it
        let grows = seg(b, -3.0, -0.4) * (1.0 - seg(b, -0.36, -0.28));
        let d = |k: u64| dice(p.sn, 1000 * (8.0 * (b + 4.0)).floor() as u64 + k) - 0.5;
        return if who == p.who && grows > 0.0 {
            Body {
                by: (16.0 * grows * d(900), 0.0, 8.0 * grows * (d(901) + 0.5)),
                glow: 0.3 * grows * (d(902) + 0.5),
                ..Body::SAME
            }
        } else {
            Body::SAME
        };
    }
    // (a bar doesn't slip with the picture)
    let no_bar = if b < WHOLE { Body::NO_BAR } else { Body::SAME };
    let row = (s.foot_at(who, p.one - 0.01).1 / 100.0).floor() as i8;
    let Some(strip) = strips(s, p).into_iter().find(|a| a.row == row) else {
        return no_bar;
    };
    if b < WHOLE {
        // (it is all on its strip, and nothing of it on the next one)
        return Body {
            by: (0.0, 0.0, 7.0),
            scale: 0.84,
            ring: 0.0,
            ..no_bar
        };
    }
    let k = if strip.round.contains(&who) {
        1.0 - seg(b, WHOLE, WHOLE + 0.9)
    } else {
        0.0
    };
    Body {
        squash: (
            1.0 + 0.2 * k * wave(3.0 * (b - WHOLE)),
            1.0 - 0.2 * k * wave(3.0 * (b - WHOLE)),
        ),
        ..Body::SAME
    }
}
