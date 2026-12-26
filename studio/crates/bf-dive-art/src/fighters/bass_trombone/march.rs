//! FUNERAL MARCH: four little stone men with top hats carry somebody off in an open coffin, all knees at once.

use bf_picture::dive::tricks::Card;

use super::super::prelude::*;
use super::{BLACK, MARBLE, SHADE, SLATE};

/// Half the coffin's length, how deep it is, and how high its bottom is carried.
const HALF: f64 = 104.0;
const DEEP: f64 = 58.0;
const CARRIED: f64 = 102.0;
/// How high whoever lies in it is, over its bottom.
const LIES: f64 = 16.0;
/// The stone they are of: darker than what they carry.
const STONE: V3 = [142.0, 154.0, 176.0];
const VELVET: V3 = [120.0, 78.0, 176.0];

/// In the beats of the move: they come, it is in, their steps, the throw, and the big one.
const COMES: f64 = -3.85;
const IN: f64 = -3.0;
const STEPS: [f64; 3] = [-2.0, -1.5, -1.0];
const THROWS: f64 = -0.5;

/// The way of the coffin: the floor points it steps on.
struct Way {
    who: usize,
    at: Vec<(f64, f64)>,
}

impl Way {
    /// As it was told: from where, and a digit for each step ([`march`] in the rules).
    fn told(s: &Scene, t: &Told) -> Option<Way> {
        let mut now = s.at(*t.sq.first()?);
        let mut at = vec![now];
        let mut n = t.n as u32;
        for _ in 0..3 {
            let d = n % 10;
            n /= 10;
            if d < 8 {
                let d = Dir(d as u8);
                now = (now.0 + 100.0 * f64::from(d.dc()), now.1 + 100.0 * f64::from(d.dr()));
                at.push(now);
            }
        }
        Some(Way {
            who: *t.who.first()?,
            at,
        })
    }

    /// Where it is after `u` of its steps.
    fn after(&self, u: f64) -> (f64, f64) {
        let last = self.at.len() - 1;
        let u = u.clamp(0.0, last as f64);
        let i = (u.floor() as usize).min(last);
        let (p, q) = (self.at[i], self.at[(i + 1).min(last)]);
        let k = u - i as f64;
        (lerp(p.0, q.0, k), lerp(p.1, q.1, k))
    }

    fn steps(&self) -> f64 {
        (self.at.len() - 1) as f64
    }
}

/// How they stand: where, how deep in their knees (0 to 1), how far they lean to one side (-1 to 1), and how far the coffin
/// is thrown up over their hats.
#[derive(Clone, Copy)]
struct Stance {
    at: (f64, f64),
    knees: f64,
    lean: f64,
    thrown: f64,
    /// How far all of it is over the boards, and how big it is.
    up: f64,
    size: f64,
    /// How far the coffin is tipped over to its side.
    tipped: f64,
    /// How far their hats are off.
    hats: f64,
}

impl Stance {
    /// As they stand on floor point `at`: a little smaller where there is little room under the banner.
    fn at(s: &Scene, at: (f64, f64)) -> Stance {
        Stance {
            at,
            knees: 0.0,
            lean: 0.0,
            thrown: 0.0,
            up: 0.0,
            size: (headroom(s, up(at, 0.0)) / 225.0).clamp(0.76, 1.0),
            tipped: 0.0,
            hats: 0.0,
        }
    }

    /// How high the coffin's bottom is.
    fn high(&self) -> f64 {
        (self.up + CARRIED - 17.0 * self.knees + self.thrown * self.size) * self.size
    }

    /// What it does to whoever lies in it, whose own foot is at `foot`: on its back, on the coffin's bottom.
    fn holds(&self, foot: (f64, f64)) -> Body {
        Body {
            by: (self.at.0 - foot.0, self.at.1 - foot.1, self.high() + LIES),
            roll: -90.0 + 9.0 * self.lean,
            scale: self.size,
            ring: 0.0,
            ..Body::SAME
        }
    }
}

/// One step that ends at `end`: how far it is made at `b`, and how deep the knees go right after it.
fn step(b: f64, end: f64, lasts: f64) -> (f64, f64) {
    let u = seg(b, end - lasts, end);
    (u * u * (3.0 - 2.0 * u), hop(b, end - 0.06, end + 0.34))
}

/// One of the men at `at`: a pawn with a top hat, on two short legs, with both arms up. One of those `before` the coffin is
/// drawn over it.
fn man(fx: &mut Fx, at: (f64, f64), g: &Stance, turn: f64, before: bool) {
    let page = Place::facing((at.0, at.1, g.up * g.size), 0.13 * g.lean);
    let size = 1.12 * g.size;
    let sorted = if before { at.1 + g.high() + 70.0 } else { at.1 };
    let mut t = Tool::new(Place::facing((at.0, sorted, g.up * g.size), 0.0));
    let slab = |t: &mut Tool, pts: &[(f64, f64)], col: V3| {
        let pts: Vec<P3> = pts.iter().map(|&(u, v)| page.point((u * size, v * size))).collect();
        t.side(&pts, col);
    };
    let round = |t: &mut Tool, c: (f64, f64), rx: f64, ry: f64, col: V3| {
        let point = |i: u32| {
            let (u, v) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 14.0, 1.0);
            (c.0 + rx * u, c.1 + ry * v)
        };
        slab(t, &(0..14).map(point).collect::<Vec<_>>(), col);
    };
    let limb = |t: &mut Tool, p: (f64, f64), q: (f64, f64), r: f64, col: V3| {
        let long = dist(p, q).max(0.1);
        let (nx, ny) = (r * (q.1 - p.1) / long, -r * (q.0 - p.0) / long);
        slab(
            t,
            &[
                (p.0 - nx, p.1 - ny),
                (q.0 - nx, q.1 - ny),
                (q.0 + nx, q.1 + ny),
                (p.0 + nx, p.1 + ny),
            ],
            col,
        );
    };
    let low = 11.0 * g.knees;
    // (his knees go out to both sides)
    for k in [-1.0, 1.0] {
        let knee = ((13.0 + 12.0 * g.knees) * k, 14.0 - 0.3 * low);
        limb(&mut t, (13.0 * k, 4.0), knee, 7.5, STONE);
        limb(&mut t, knee, (9.0 * k, 26.0 - low), 8.5, STONE);
        round(&mut t, (15.0 * k, 4.0), 12.0, 6.0, SLATE);
    }
    let h = |v: f64| v - low;
    slab(
        &mut t,
        &[
            (-21.0, h(22.0)),
            (-20.0, h(32.0)),
            (-12.0, h(56.0)),
            (12.0, h(56.0)),
            (20.0, h(32.0)),
            (21.0, h(22.0)),
        ],
        STONE,
    );
    slab(
        &mut t,
        &[(-23.0, h(20.0)), (-23.0, h(27.0)), (23.0, h(27.0)), (23.0, h(20.0))],
        SLATE,
    );
    for k in [-1.0, 1.0] {
        limb(&mut t, (11.0 * k, h(50.0)), (25.0 * k, h(57.0)), 6.0, STONE);
        limb(&mut t, (25.0 * k, h(54.0)), (25.0 * k, h(74.0)), 5.5, STONE);
        round(&mut t, (25.0 * k, h(77.0)), 7.0, 7.0, MARBLE);
    }
    slab(
        &mut t,
        &[(-16.0, h(55.0)), (-16.0, h(61.0)), (16.0, h(61.0)), (16.0, h(55.0))],
        MARBLE,
    );
    round(&mut t, (0.0, h(71.0)), 16.0, 16.0, MARBLE);
    // the hat, pale at its rim
    let (tilt, off) = (3.0 * turn, 34.0 * g.hats);
    let hat = |g: f64| {
        [
            (-14.0 - g, 82.0 - g),
            (-17.5 - g, 120.0 + g),
            (17.5 + g, 120.0 + g),
            (14.0 + g, 82.0 - g),
        ]
        .map(|(u, v)| (u + tilt * (v - 82.0) / 30.0, h(v) + off))
    };
    let brim = |g: f64| {
        [
            (-26.0 - g, 80.0 - g),
            (-26.0 - g, 85.0 + g),
            (26.0 + g, 85.0 + g),
            (26.0 + g, 80.0 - g),
        ]
        .map(|(u, v)| (u, h(v) + off))
    };
    slab(&mut t, &hat(2.6), MARBLE);
    slab(&mut t, &brim(2.4), MARBLE);
    slab(&mut t, &hat(0.0), BLACK);
    slab(&mut t, &brim(0.0), BLACK);
    slab(
        &mut t,
        &[
            (-13.0, h(87.0) + off),
            (-13.5, h(94.0) + off),
            (13.5, h(94.0) + off),
            (13.0, h(87.0) + off),
        ],
        RED,
    );
    fx.tool(t);
}

/// The coffin over `at`, its bottom `h` high, open, with the picture of the one it is for on its side toward us.
fn coffin(fx: &mut Fx, g: &Stance, who: usize) {
    let (x, y) = g.at;
    let h = g.high();
    let swing = 0.05 * g.lean + 0.9 * g.tipped;
    let (sn, cs) = (dmath::sin(swing), dmath::cos(swing));
    // (its outline from above: the head to the left)
    let front = [(-HALF, 26.0), (-0.42 * HALF, 48.0), (HALF, 22.0)];
    let at = |u: f64, out: f64, v: f64| {
        let (u, v) = (u * g.size, v * g.size);
        (x + u * cs + v * sn, y + out * g.size, h + v * cs - u * sn)
    };
    let mut t = Tool::new(Place::facing((x, y - 34.0, h), 0.0));
    let top: Vec<P3> = (front.iter().map(|&(u, o)| at(u, o, DEEP - 6.0)))
        .chain(front.iter().rev().map(|&(u, o)| at(u, -o, DEEP - 6.0)))
        .collect();
    let lip: Vec<P3> = (front.iter().map(|&(u, o)| at(u * 1.05, o + 6.0, DEEP)))
        .chain(front.iter().rev().map(|&(u, o)| at(u * 1.05, -o - 6.0, DEEP)))
        .collect();
    t.side(&lip, MARBLE);
    t.side(&top, VELVET);
    fx.tool(t);
    let mut t = Tool::new(Place::facing((x, y + 33.0, h + 36.0), 0.0));
    for (pair, col) in front.windows(2).zip([SHADE, MARBLE]) {
        let ((u0, o0), (u1, o1)) = (pair[0], pair[1]);
        t.side(
            &[at(u0, o0, 0.0), at(u0, o0, DEEP), at(u1, o1, DEEP), at(u1, o1, 0.0)],
            col,
        );
        for (a, z) in [(0.0, 7.0), (DEEP - 9.0, DEEP)] {
            t.side(
                &[
                    at(u0, o0 + 1.0, a),
                    at(u0, o0 + 1.0, z),
                    at(u1, o1 + 1.0, z),
                    at(u1, o1 + 1.0, a),
                ],
                SLATE,
            );
        }
    }
    // brass handles
    for u in [-0.88, 0.9] {
        let (a, z) = (u * HALF - 11.0, u * HALF + 11.0);
        t.side(
            &[
                at(a, 44.0, 25.0),
                at(a, 44.0, 34.0),
                at(z, 44.0, 34.0),
                at(z, 44.0, 25.0),
            ],
            GOLD,
        );
    }
    fx.tool(t);
    let mid = at(0.0, 58.0, 0.5 * DEEP);
    let place = Place::facing((mid.0, mid.1 + 2.0, mid.2), swing);
    fx.card(Card::paper(who, place).size(0.66 * g.size).edge(GOLD, 4.0));
}

/// All of it: two men behind, the coffin, and two before it.
fn all(fx: &mut Fx, g: &Stance, who: usize, b: f64) {
    if g.size < 0.05 {
        return;
    }
    let (x, y) = g.at;
    let turn = 0.6 * wave(0.5 * b);
    for (u, o) in [(-1.02, -46.0), (1.02, -46.0)] {
        man(fx, (x + u * HALF * g.size, y + o * g.size), g, turn, false);
    }
    coffin(fx, g, who);
    for (u, o) in [(-0.6, 50.0), (0.6, 50.0)] {
        man(fx, (x + u * HALF * g.size, y + o * g.size), g, turn, true);
    }
}

/// How they stand at `b` of the move.
fn walks(s: &Scene, w: &Way, b: f64) -> Stance {
    let (mut u, mut knees) = (0.0, 0.0);
    for end in STEPS {
        let (k, dip) = step(b, end, 0.4);
        u += k * w.steps() / 3.0;
        knees = f64::max(knees, dip);
    }
    let mut g = Stance::at(s, w.after(u));
    let comes = seg(b, COMES, COMES + 0.45);
    // (they jump in from above, and the big beat goes deep into their knees)
    g.up = 420.0 * (1.0 - comes) * (1.0 - comes);
    g.knees = knees
        .max(hop(b, COMES + 0.4, COMES + 0.75))
        .max(hop(b, IN - 0.05, IN + 0.4))
        .max(0.9 * seg(b, -0.75, THROWS) * (1.0 - seg(b, THROWS, THROWS + 0.12)));
    g.lean = sways(b) * seg(b, -2.6, -2.2) * (1.0 - seg(b, -0.8, -0.6));
    let t = seg(b, THROWS, 0.0);
    g.thrown = 4.0 * 104.0 * t * (1.0 - t);
    g
}

/// From one foot to the other, once a beat.
fn sways(b: f64) -> f64 {
    wave(0.5 * b + 0.25).clamp(-0.75, 0.75) / 0.75
}

pub fn funeral_march(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(w) = p.told("march").and_then(|t| Way::told(s, t)) else {
        return;
    };
    let seed = p.sn * 19 + 2;
    if (COMES..0.0).contains(&b) {
        all(fx, &walks(s, &w, b), w.who, b);
        fx.dust(w.at[0], 120.0, seg(b, COMES + 0.45, COMES + 1.0), seed.into());
    }
    for t in p.all("bump") {
        bumped(fx, s, t, b - t.b, w.after(w.steps()), seed);
    }
    let last = w.after(w.steps());
    fx.dust(last, 130.0, seg(b, 0.0, 0.7), u64::from(seed) + 5);
    if b >= 0.0 {
        fx.shock(last, 170.0, seg(b * s.beat, 0.0, 0.35), MARBLE);
    }
}

/// A corner of the coffin hits somebody.
fn bumped(fx: &mut Fx, s: &Scene, t: &Told, b: f64, from: (f64, f64), seed: u32) {
    let Some(&v) = t.who.first() else { return };
    if (0.0..0.8).contains(&b) && s.there(v) {
        let (at, way) = s.side(v, from);
        fx.blow(at, Some(way), GOLD, 0.8, b * s.beat, u64::from(seed) + v as u64);
    }
}

/// What a bump does to whoever it hits.
fn knocked(s: &Scene, t: &Told, b: f64, from: (f64, f64), who: usize) -> Option<Body> {
    if t.who.first() != Some(&who) || !(0.0..0.8).contains(&b) {
        return None;
    }
    let side = if s.foot(who).0 >= from.0 { 1.0 } else { -1.0 };
    let k = hop(b, 0.0, 0.7);
    Some(Body {
        by: (26.0 * side * k, 0.0, 20.0 * k),
        roll: 24.0 * side * k,
        ..Body::SAME
    })
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(w) = p.told("march").and_then(|t| Way::told(s, t)) else {
        return Body::SAME;
    };
    if let Some(body) = p
        .all("bump")
        .find_map(|t| knocked(s, t, b - t.b, w.after(w.steps()), who))
    {
        return body;
    }
    if who != w.who || !(COMES + 0.3..0.0).contains(&b) {
        return Body::SAME;
    }
    let foot = s.foot(who);
    let g = walks(s, &w, b);
    let into = g.holds(foot);
    // up it goes, and into it
    let k = seg(b, COMES + 0.45, IN);
    let k = k * k * (3.0 - 2.0 * k);
    let from = w.at[0];
    Body {
        by: (
            lerp(from.0 - foot.0, into.by.0, k),
            lerp(from.1 - foot.1, into.by.1, k),
            lerp(0.0, into.by.2, k) + 74.0 * hop(b, COMES + 0.45, IN),
        ),
        roll: into.roll * k,
        ring: 1.0 - k,
        ..into
    }
}

/// When they march on, and when they have dropped it.
struct Rest {
    on: Option<(f64, Way)>,
    drops: f64,
}

fn rest(s: &Scene, it: &Stay) -> Rest {
    let on = it.all("march").next().and_then(|t| Some((t.b, Way::told(s, t)?)));
    Rest { on, drops: it.goes }
}

/// How they stand `b` beats after the big one of the move, on the square they have got to.
fn on_the_spot(s: &Scene, it: &Stay, r: &Rest, b: f64) -> Option<Stance> {
    let who = *it.came.who.first()?;
    let at = match &r.on {
        // (what is told as the turn starts may have moved it already)
        Some((t, w)) if b > *t - 0.6 => {
            let mut g = Stance::at(s, w.at[0]);
            let (mut u, mut knees) = (0.0, 0.0);
            for end in [0.0, 1.0, 1.5] {
                let (k, dip) = step(b - t, end, 0.42);
                u += k * w.steps() / 3.0;
                knees = f64::max(knees, dip);
            }
            g.at = w.after(u);
            g.knees = knees;
            g.lean = sways(b);
            return Some(g);
        }
        Some((_, w)) => w.at[0],
        None => s.foot(who),
    };
    let mut g = Stance::at(s, at);
    // the coffin has come down on their hats; then they keep time where they are, once a beat
    let calm = seg(b, 0.6, 1.0);
    g.knees = (1.2 * hop(b, -0.08, 0.55)).max(0.42 * calm * hop((b + 0.1).rem_euclid(1.0), 0.0, 0.5));
    g.lean = 0.7 * calm * sways(b);
    Some(g)
}

pub fn waits(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    let r = rest(s, it);
    let gone = b - r.drops;
    let Some(mut g) = on_the_spot(s, it, &r, b.min(r.drops - 0.001)) else {
        return;
    };
    if let Some((_, w)) = &r.on {
        for t in it.all("bump") {
            bumped(fx, s, t, b - t.b, w.after(t.n + 1.0), it.id);
        }
    }
    if gone < 0.0 {
        // (they swing it once before they let go)
        g.tipped = -0.22 * seg(gone, -0.4, -0.18) + 0.22 * ei(seg(gone, -0.18, 0.0));
        all(fx, &g, who, b);
        return;
    }
    // over goes the coffin; one hop with their hats off, and they are gone
    fx.dust(g.at, 110.0, seg(gone, 0.0, 0.6), u64::from(it.id) + 3);
    if gone < 0.7 {
        g.up = 58.0 * hop(gone, 0.12, 0.62);
        g.hats = hop(gone, 0.1, 0.56);
        g.knees = 0.8 * hop(gone, 0.0, 0.2);
        g.lean = 0.0;
        g.tipped = 0.5 * eo(seg(gone, 0.0, 0.15)) * (1.0 - seg(gone, 0.2, 0.5));
        g.at.1 -= 46.0 * eo(seg(gone, 0.0, 0.3));
        all(fx, &g, who, b);
    }
    for i in 0..8u32 {
        if let Some(u) = after(gone, 0.62, 0.7) {
            let x = g.at.0 + 34.0 * (f64::from(i) - 3.5);
            fx.puff(
                (x, g.at.1 + if i % 2 == 0 { 40.0 } else { -40.0 }, 30.0),
                46.0,
                SMOKE,
                u,
                u64::from(it.id * 9 + i),
            );
        }
    }
}

pub fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let r = rest(s, it);
    if let Some((_, w)) = &r.on
        && let Some(body) = it
            .all("bump")
            .find_map(|t| knocked(s, t, b - t.b, w.after(t.n + 1.0), who))
    {
        return body;
    }
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    let foot = s.foot(who);
    let gone = b - r.drops;
    let Some(g) = on_the_spot(s, it, &r, b.min(r.drops - 0.001)) else {
        return Body::SAME;
    };
    let lies = g.holds(foot);
    if gone < 0.0 {
        // (as the coffin lands it is thrown out of it, and falls back in)
        let mut body = lies;
        body.by.2 += 46.0 * hop(b, 0.02, 0.5) + 10.0 * seg(gone, -0.4, -0.18);
        return body;
    }
    if gone > 0.5 {
        return Body::SAME;
    }
    // bomp
    let k = 1.0 - seg(gone, 0.0, 0.1);
    Body {
        by: (lies.by.0 * k, lies.by.1 * k, lies.by.2 * k * k),
        roll: lies.roll * (1.0 - seg(gone, 0.12, 0.4)),
        squash: (1.0 + 0.22 * hop(gone, 0.08, 0.34), 1.0 - 0.3 * hop(gone, 0.08, 0.34)),
        ring: 1.0 - k,
        ..Body::SAME
    }
}
