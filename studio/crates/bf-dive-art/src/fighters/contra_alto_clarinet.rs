//! Contra-Alto Clarinet, the office: a rubber stamp with an enemy for its rubber, a giant paperclip, a queue with a counter, and
//! a shredder that eats the floor.

use super::prelude::*;
use bf_picture::dive::tricks::*;

mod built;

pub(super) use built::Built;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => rubber_stamp(fx, s, p, b),
        Slot::Lv2 => the_clip_comes(fx, s, p, b),
        Slot::Lv3 => the_posts_come(fx, s, p, b),
        Slot::Low => shredder(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "prints" => prints(fx, s, it, b),
        "clip" => clipped(fx, s, it, b),
        "queue" => queue(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => is_stamped(s, p, b, who),
        Slot::Lv2 => is_clipped(p, b, who),
        Slot::Lv3 => is_hemmed_in(p, b, who),
        Slot::Low => is_pulled_in(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "clip" => is_squeezed(s, it, b, who),
        "queue" => stands_in_line(s, it, b, who),
        _ => Body::SAME,
    }
}

/// What the office is made of.
const RED_INK: V3 = [226.0, 58.0, 46.0];
const DEEP_RED: V3 = [150.0, 22.0, 30.0];
const STEEL: V3 = [169.0, 184.0, 198.0];
const DARK_STEEL: V3 = [78.0, 90.0, 112.0];
const PAPER: V3 = [240.0, 242.0, 248.0];
const WALNUT: V3 = [168.0, 96.0, 48.0];
const LAMPLIGHT: V3 = [255.0, 214.0, 116.0];

// ---- Rubber stamp

/// In the beats of the move: the handle sits down on it, and it goes into the ink.
const SITS: f64 = -2.2;
const INKED: f64 = -1.5;
/// When it comes down on the boards, as the rules have it.
const THUMPS: [f64; 3] = [-1.0, -0.5, 0.0];
/// How high the ink pad is.
const PAD: f64 = 14.0;
/// When the handle lets go.
const LETS_GO: f64 = 0.95;

/// The way of the stamp over the floor.
struct Stamping {
    foe: usize,
    from: (f64, f64),
    /// Where it comes down, and how high it lies there: on the boards or on somebody's head.
    to: [P3; 3],
    /// How many of them there are: it may be out before the last one.
    many: usize,
}

fn stamping(s: &Scene, p: &Played) -> Option<Stamping> {
    let t = p.told("stamp")?;
    let foe = *t.who.first()?;
    let from = s.at(*t.sq.first()?);
    let mut to = [up(from, 0.0); 3];
    let mut many = 0;
    for (i, spot) in to.iter_mut().enumerate() {
        let on = p.all("thump").find(|t| t.n == i as f64);
        let high = if on.is_some_and(|t| !t.who.is_empty()) {
            58.0
        } else {
            0.0
        };
        *spot = up(s.at(*t.sq.get(i + 1)?), high);
        many += usize::from(on.is_some());
    }
    Some(Stamping { foe, from, to, many })
}

impl Stamping {
    /// Where its foot is at beat `b`, up to when the handle lets go.
    fn at(&self, s: &Scene, b: f64) -> P3 {
        let home = up(self.from, 0.0);
        if b < INKED {
            let rises = 62.0 * eo(seg(b, SITS + 0.18, -1.85)) * (1.0 - ei(seg(b, -1.75, INKED)));
            return up(self.from, rises + PAD * seg(b, -1.75, INKED));
        }
        let mut last = up(self.from, PAD);
        for (i, &t) in THUMPS.iter().enumerate().take(self.many.max(1)) {
            let (leaves, lift) = if i == 2 { (t - 0.42, 105.0) } else { (t - 0.36, 78.0) };
            if b < t {
                if b < leaves {
                    return last;
                }
                // (it hangs for a moment, and comes down hard)
                let u = seg(b, leaves, t);
                let w = u * u * (0.4 + 0.6 * u);
                let fly = Throw::new(last, self.to[i], lift).in_view(s, 100.0);
                let (x, y, _) = between(last, self.to[i], eo(u));
                return (x, y, fly.at(w).2);
            }
            last = self.to[i];
        }
        let _ = home;
        last
    }

    /// How flat it is pressed at beat `b`, 0 to 1.
    fn flat(&self, b: f64) -> f64 {
        let beats = [(INKED, 0.55), (THUMPS[0], 0.8), (THUMPS[1], 0.8), (THUMPS[2], 1.0)];
        let some = beats.iter().take(1 + self.many);
        some.map(|&(t, k)| k * seg(b, t - 0.03, t + 0.02) * (1.0 - eo(seg(b, t + 0.03, t + 0.3))))
            .fold(0.0, f64::max)
    }

    /// How far it leans as it is rocked on the last print, radians clockwise.
    fn rocks(&self, b: f64) -> f64 {
        if self.many < 3 || b < 0.0 {
            return 0.0;
        }
        0.34 * (bump(seg(b, 0.42, 0.68)) - bump(seg(b, 0.14, 0.42)))
    }
}

fn is_stamped(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(st) = stamping(s, p) else { return Body::SAME };
    if who == p.who {
        // it never looks up: it only nods with every thump
        let nods: f64 = THUMPS.iter().map(|&t| hop(b, t - 0.08, t + 0.26)).sum();
        return Body {
            squash: (1.0 + 0.07 * nods, 1.0 - 0.1 * nods),
            ..Body::SAME
        };
    }
    if who != st.foe {
        // whoever is stamped on
        let on = p.all("thump").find(|t| t.who.contains(&who));
        let k = on.map_or(0.0, |t| {
            seg(b, t.b - 0.03, t.b + 0.03) * (1.0 - eo(seg(b, t.b + 0.14, t.b + 0.7)))
        });
        return Body {
            squash: (1.0 + 0.4 * k, 1.0 - 0.5 * k),
            ..Body::SAME
        };
    }
    let (own, at) = (s.foot(who), st.at(s, b));
    // head down, and back on its feet when the handle is gone
    let over = eo(seg(b, SITS - 0.35, SITS - 0.05)) + eo(seg(b, LETS_GO, LETS_GO + 0.4));
    let lets = eo(seg(b, LETS_GO + 0.05, LETS_GO + 0.45));
    let (flat, rocks) = (st.flat(b), st.rocks(b));
    let high = 1.0 - 0.36 * flat;
    let hops = 26.0 * hop(b, SITS - 0.38, SITS) + 30.0 * hop(b, LETS_GO + 0.05, LETS_GO + 0.5);
    Body {
        by: (
            (at.0 - own.0) * (1.0 - lets) + MID * high * dmath::sin(rocks),
            (at.1 - own.1) * (1.0 - lets),
            at.2 * (1.0 - lets) + hops,
        ),
        roll: 180.0 * over + rocks.to_degrees(),
        squash: (1.0 + 0.3 * flat, high),
        ring: 1.0 - 0.7 * there(b, SITS, LETS_GO + 0.3, 0.2),
        ..Body::SAME
    }
}

fn rubber_stamp(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(st) = stamping(s, p) else { return };
    let seed = p.sn * 17;
    // the ink: an open tin under it, and squelch
    let tin = there(b, -2.05, -1.0, 0.16);
    if tin > 0.0 {
        ink_pad(fx, st.from, spring(tin.min(1.0)) * tin.min(1.0), st.flat(b));
    }
    if let Some(u) = after(b, INKED, 0.7) {
        for i in 0..7u32 {
            let way = f64::from(i) * dmath::TAU / 7.0 + 0.3;
            let at = Throw::new(
                up(polar(st.from, way, 34.0), 16.0),
                up(polar(st.from, way, 104.0), 2.0),
                54.0,
            )
            .at(1.4 * u);
            blob(fx, at, 9.0 * (1.0 - ei(u)), RED_INK);
        }
    }
    // the thumps
    for (i, t) in p.all("thump").enumerate() {
        let at = st.to[i.min(2)];
        let (foot, age, big) = ((at.0, at.1), (b - t.b) * s.beat, if i == 2 { 1.5 } else { 0.95 });
        fx.blow(
            up((foot.0, foot.1 + 34.0), at.2 + 16.0),
            None,
            RED_INK,
            big,
            age,
            u64::from(seed) + i as u64,
        );
        fx.shock(foot, 86.0 * big, seg(b, t.b, t.b + 0.42), RED_INK);
        fx.dust(foot, 66.0 * big, seg(b, t.b, t.b + 0.7), u64::from(seed) + i as u64);
        if let Some(u) = after(b, t.b, 0.55) {
            let n = if i == 2 { 10u32 } else { 6 };
            for k in 0..n {
                let d = |j: u64| dice(seed + i as u32, 10 * u64::from(k) + j);
                let way = (f64::from(k) + 0.6 * d(1)) * dmath::TAU / f64::from(n);
                let far = (62.0 + 40.0 * d(2)) * big;
                let fly = Throw::new(
                    up(polar(foot, way, 36.0), at.2 + 8.0),
                    up(polar(foot, way, far), 2.0),
                    20.0 + 40.0 * d(3),
                );
                blob(fx, fly.at(u), (6.0 + 4.0 * d(4)) * (1.0 - ei(u)), RED_INK);
            }
        }
        if i == 2 {
            fx.stage(Moved::up(-9.0 * hop(b, 0.0, 0.3)));
        }
    }
    // the handle flies over, sits down on it, and goes when the last print is made
    let (on, gone) = (seg(b, SITS - 0.75, SITS), seg(b, LETS_GO, LETS_GO + 0.55));
    let out = !s.there(st.foe);
    if on <= 0.0 || gone >= 1.0 || (out && b > 0.4) {
        return;
    }
    let (x, y, h) = s.mid(st.foe);
    let (flat, rocks) = (st.flat(b), st.rocks(b));
    let top = MID * (1.0 - 0.36 * flat) - 7.0;
    let seat = (x + top * dmath::sin(rocks), y, h + top * dmath::cos(rocks));
    let from = s.top(p.who);
    let fly = Throw::new(from, seat, 60.0).in_view(s, 105.0);
    let mut at = if on < 1.0 { fly.at(eo(on)) } else { seat };
    let mut lean = rocks + if on < 1.0 { 0.9 * (1.0 - eo(on)) } else { 0.0 };
    if gone > 0.0 {
        let back = Throw::new(seat, s.top(p.who), 50.0).in_view(s, 105.0);
        at = back.at(ei(gone));
        lean = 0.8 * gone;
    }
    if b >= INKED && gone < 0.6 {
        inked(fx, s, &st, b, rocks);
    }
    let size = (0.3 + 0.7 * eo(on)) * (1.0 - 0.8 * ei(gone));
    handle(fx, at, lean, size, 1.0 - 0.16 * flat);
}

/// A drop of something.
fn blob(fx: &mut Fx, at: P3, r: f64, col: V3) {
    if r > 1.0 {
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.dot((0.0, 0.0), r, col)
            .dot((-0.3 * r, 0.35 * r), 0.25 * r, WHITE)
            .flat();
        fx.tool(t);
    }
}

/// The wooden handle of a rubber stamp with its foot at `at`: a brass collar, a turned neck and a fat round knob.
fn handle(fx: &mut Fx, at: P3, lean: f64, size: f64, high: f64) {
    if size < 0.05 {
        return;
    }
    let page = Place::facing((at.0, at.1 + 3.0, at.2 + 3.0), lean);
    let (light, dark) = (mix(WALNUT, [255.0, 226.0, 160.0], 0.4), mix(WALNUT, INK, 0.45));
    let mut t = Tool::sized(page, size);
    let h = |v: f64| v * high;
    // the plate that grips the ball, and its brass rim
    t.slab(
        &[
            (-44.0, h(-14.0)),
            (-41.0, h(4.0)),
            (-26.0, h(15.0)),
            (26.0, h(15.0)),
            (41.0, h(4.0)),
            (44.0, h(-14.0)),
        ],
        WALNUT,
    )
    .slab(
        &[(-46.0, h(-20.0)), (-45.0, h(-9.0)), (45.0, h(-9.0)), (46.0, h(-20.0))],
        BRASS,
    )
    .metal();
    // the neck and the knob
    t.taper(&[(0.0, h(12.0)), (0.0, h(26.0)), (0.0, h(40.0))], 24.0, 12.0, WALNUT)
        .taper(&[(0.0, h(38.0)), (0.0, h(56.0))], 12.0, 17.0, WALNUT)
        .rod((-15.0, h(30.0)), (15.0, h(30.0)), 4.0, dark)
        .oval((0.0, h(76.0)), 31.0, h(27.0), WALNUT)
        .oval((-3.0, h(80.0)), 24.0, h(18.0), mix(WALNUT, light, 0.6))
        .flat()
        .oval((-10.0, h(86.0)), 9.0, h(6.0), [255.0, 238.0, 200.0])
        .flat()
        .taper(&[(-30.0, h(3.0)), (-20.0, h(9.0))], 2.4, 2.4, light)
        .flat();
    fx.tool(t);
}

/// The open tin with the red cushion on floor point `at`, `pressed` 0 to 1.
fn ink_pad(fx: &mut Fx, at: (f64, f64), size: f64, pressed: f64) {
    if size < 0.05 {
        return;
    }
    let mut tin = Built::new(up(at, 0.0), 0.0, size);
    let high = PAD - 5.0 * pressed;
    tin.block((-62.0, -48.0, 0.0), (62.0, 48.0, 9.0), DARK_STEEL)
        .block_by((-54.0, -40.0, 9.0), (54.0, 40.0, high), RED_INK, 20.0)
        .block((-62.0, -56.0, 6.0), (62.0, -50.0, 74.0), STEEL)
        .block_by((-52.0, -49.0, 14.0), (52.0, -48.0, 66.0), [196.0, 40.0, 42.0], 4.0);
    tin.draw(fx, Some(up((at.0, at.1 - 50.0), 0.0)));
}

/// The lower half of the ball, thick with red ink that runs down.
fn inked(fx: &mut Fx, s: &Scene, st: &Stamping, b: f64, rocks: f64) {
    let (x, y, h) = s.mid(st.foe);
    let flat = st.flat(b);
    let (wide, high) = (1.0 + 0.3 * flat, 1.0 - 0.36 * flat);
    let left = 1.0 - ei(seg(b, LETS_GO - 0.1, LETS_GO + 0.3));
    let r = MID + 1.5;
    // (from the left edge of the ink round the bottom, and back along its wavy top)
    let level = lerp(-0.95, 0.06, left);
    let a0 = dmath::atan2(level, (1.0 - level * level).max(0.0).sqrt());
    let mut pts: Vec<(f64, f64)> = (0..=14)
        .map(|i| {
            let a = dmath::PI - a0 + (dmath::PI + 2.0 * a0) * f64::from(i) / 14.0;
            (r * wide * dmath::cos(a), r * high * dmath::sin(a))
        })
        .collect();
    let edge = (1.0 - level * level).max(0.0).sqrt();
    for i in 1..8 {
        let u = 1.0 - f64::from(i) / 4.0;
        let wavy = 5.0 * wave(0.42 * f64::from(i) + 0.15);
        pts.push((r * wide * edge * u, r * high * level + wavy));
    }
    let mut t = Tool::new(Place::facing((x, y + 6.0, h + 6.0), rocks));
    t.slab(&pts, RED_INK)
        .taper(
            &[
                (-0.62 * r * wide, -0.34 * r * high),
                (-0.38 * r * wide, -0.62 * r * high),
            ],
            3.6,
            2.4,
            [255.0, 170.0, 150.0],
        )
        .flat()
        .rod(
            (-0.5 * r * wide, -0.9 * r * high + 2.0),
            (0.5 * r * wide, -0.9 * r * high + 2.0),
            2.6,
            DEEP_RED,
        )
        .flat();
    fx.tool(t);
}

/// The red prints on the boards: a ring, and the instrument in it, the wrong way round as prints are.
fn prints(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let some: Vec<((f64, f64), f64)> = (it.all("print"))
        .filter(|t| b >= t.b)
        .filter_map(|t| Some((s.at(*t.sq.first()?), t.b)))
        .collect();
    if some.is_empty() {
        return;
    }
    let left = 1.0 - it.out(b, 1.0);
    for (at, since) in some {
        let a = left * lerp(1.0, 0.82, seg(b, since, since + 3.0));
        let wet = 1.0 - seg(b, since, since + 1.2);
        fx.floor().ring(at, 38.0, 11.0, RED_INK, a);
        fx.floor().ring(at, 38.0, 4.0, [255.0, 120.0, 96.0], 0.6 * a * wet);
        let mut page = Place::level(up(at, 1.0), 0.0);
        page.x = (-1.0, 0.0, 0.0);
        fx.card(Card::instrument(foe, page).size(0.86).tint([1.0, 0.2, 0.17]).fade(a));
        fx.light().ring(at, 38.0, 9.0, RED_INK, 0.35 * a * wet);
    }
}

// ---- SEE ATTACHED

/// In the beats of the move: the clip is up there, springs open, and hangs round them.
const UP_THERE: f64 = -2.3;
const OPENS: f64 = -2.0;
const ROUND: f64 = -1.0;
/// How far apart the middles of two balls are that are clipped together, and how thick the wire is.
const CLOSE: f64 = 62.0;
const WIRE: f64 = 6.4;

/// A paperclip `long` and `high` round `at`, leaning by `roll` on the screen; its inner loop is `open` (0 shut), and its
/// big loop lies so much further `back` than the small one: what it holds is between the two.
fn paperclip(fx: &mut Fx, at: P3, roll: f64, (long, high): (f64, f64), open: f64, (size, back): (f64, f64)) {
    if size < 0.05 {
        return;
    }
    let g = 0.17 * high;
    let round = |c: (f64, f64), r: f64, right: bool| {
        (0..=8).map(move |i| {
            let a = dmath::PI * (0.5 - f64::from(i) / 8.0);
            let a = if right { a } else { dmath::PI + a };
            (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a))
        })
    };
    let (half, r1) = (0.5 * long, 0.5 * high);
    let (r2, r3) = (0.5 * (high - g), 0.5 * high - g);
    // the big loop from its loose end round the right, along the foot and round the left; the small one goes on from there
    let mut outer = vec![(-0.2 * long, r1)];
    outer.extend(round((half - r1, 0.0), r1, true));
    let left: Vec<(f64, f64)> = round((-half + r2, -0.5 * g), r2, false).collect();
    outer.extend(left.iter().take(5));
    let mut inner: Vec<(f64, f64)> = left[4..].to_vec();
    inner.extend(round((half - r1 - 0.5 * g, 0.0), r3, true));
    inner.push((-0.24 * long, -r3));
    let hinge = left[4];
    let (c, z) = (dmath::cos(open), dmath::sin(open));
    let turn = |p: &(f64, f64)| {
        let (x, y) = (p.0 - hinge.0, p.1 - hinge.1);
        (hinge.0 + x * c - y * z, hinge.1 + x * z + y * c)
    };
    let inner: Vec<(f64, f64)> = inner.iter().map(turn).collect();
    for (part, deep) in [(&outer, back), (&inner, 0.0)] {
        let mut t = Tool::sized(Place::facing((at.0, at.1 - deep, at.2 - deep), roll), size);
        t.taper(part, WIRE + 2.8, WIRE + 2.8, [44.0, 52.0, 70.0]).flat();
        t.taper(part, WIRE, WIRE, STEEL).metal();
        fx.tool(t);
    }
}

/// How far the big loop lies behind the small one when it holds what is at `p` and `q`.
fn thick(p: P3, q: P3) -> f64 {
    (p.1 - q.1).abs() + 52.0
}

/// How the clip has to lie to hold what is at `p` and `q`: round where, how far it leans on the screen, and how long it is.
fn lies(p: P3, q: P3) -> (P3, f64, f64) {
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let (p, q) = if q.0 < p.0 - 1.0 { (q, p) } else { (p, q) };
    let (x, y) = (q.0 - p.0, H * ((q.2 - p.2) - (q.1 - p.1)));
    let mid = between(p, q, 0.5);
    let front = p.1.max(q.1);
    (
        (mid.0, front + 26.0, mid.2 + front + 26.0 - mid.1),
        -dmath::atan2(y, x),
        dmath::hypot(x, y) + 118.0,
    )
}

/// The two that are clipped, where the second one stands then; or the one, and the cabinet's place.
fn the_two(s: &Scene, t: &Told) -> Option<(usize, Option<usize>, P3, P3)> {
    let a = *t.who.first()?;
    let at = s.at(*t.sq.first()?);
    let b = t.who.get(1).copied();
    let other = match t.sq.get(1) {
        Some(&q) if b.is_some() => up(s.at(q), MID),
        _ => {
            let (x, y) = polar(at, cabinet_side(s, at), CABINET);
            (x, y, 24.0)
        }
    };
    Some((a, b, up(at, MID), other))
}

fn is_clipped(p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("clip") else { return Body::SAME };
    if !t.who.contains(&who) {
        return Body::SAME;
    }
    // they look up at it, and tremble when it hangs round them
    let shakes = there(b, ROUND, 0.0, 0.1);
    Body {
        by: (2.4 * wave(6.0 * b) * shakes, 0.0, 0.0),
        squash: (1.0 - 0.05 * shakes, 1.0 + 0.04 * shakes),
        ..Body::SAME
    }
}

fn the_clip_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("clip") else { return };
    let Some((a, other, one, two)) = the_two(s, t) else {
        return;
    };
    let age = b * s.beat;
    let (at, lean, long) = lies(one, two);
    let foot = along((one.0, one.1), (two.0, two.1), 0.5);
    if b < 0.0 {
        let u = seg(b, -3.4, UP_THERE);
        if u <= 0.0 {
            return;
        }
        // out of its hand, turning, and up over them: as tall as two balls
        let high = (headroom(s, up(foot, 0.0)) - 112.0).clamp(96.0, 190.0);
        let over = up(foot, high);
        let fly = Throw::new(s.top(p.who), over, 40.0).in_view(s, 90.0);
        let down = ei(seg(b, -1.42, ROUND));
        let here = between(fly.at(eo(u)), at, down);
        let upright = -0.5 * dmath::PI - 3.0 * dmath::PI * (1.0 - eo(u));
        let shakes = 0.05 * wave(5.0 * b) * there(b, ROUND, 0.0, 0.1);
        let open = 0.62 * spring(seg(b, OPENS - 0.05, OPENS + 0.45));
        let wide = lerp(100.0, 132.0, down);
        if other.is_none() {
            let falls = seg(b, -1.5, -1.05);
            if falls > 0.0 {
                let way = cabinet_way((two.0, two.1), (one.0, one.1));
                cabinet(fx, up((two.0, two.1), 260.0 * (1.0 - ei(falls))), way, [0.0; 3], 1.0);
            }
            fx.dust((two.0, two.1), 74.0, seg(b, -1.05, -0.4), p.sn.into());
        }
        paperclip(
            fx,
            here,
            lerp(upright, lean, down) + shakes,
            (lerp(190.0, long + 20.0, down), wide),
            open * lerp(1.0, 0.55, down),
            (0.25 + 0.75 * eo(u), if down > 0.4 { thick(one, two) } else { 0.0 }),
        );
        if let Some(u) = after(b, OPENS - 0.03, 0.4) {
            fx.ring3(here, 60.0 + 60.0 * eo(u), 6.0, WHITE, 0.8 * (1.0 - u));
        }
        return;
    }
    // snap: from both sides at once
    let _ = a;
    fx.blow(
        up((foot.0, foot.1 + 46.0), 92.0),
        None,
        [214.0, 230.0, 255.0],
        1.4,
        age,
        p.sn.into(),
    );
    fx.shock(foot, 150.0, seg(b, 0.0, 0.5), STEEL);
    fx.dust(foot, 110.0, seg(b, 0.0, 0.9), p.sn.into());
    fx.sparks(up((foot.0, foot.1 + 40.0), 96.0), WHITE, 16, age, p.sn.into());
}

/// How far from the ball the middle of the filing cabinet stands.
const CABINET: f64 = 80.0;

/// On which side of who stands at `at` the cabinet lands: toward the middle of the stage.
fn cabinet_side(s: &Scene, at: (f64, f64)) -> f64 {
    if at.0 < 0.5 * (s.geo.x0 + s.geo.x1()) - 1.0 {
        0.0
    } else {
        dmath::PI
    }
}

/// Which way the drawers of a cabinet at `at` open: to `ball`, but a little toward the viewer, so that one sees them.
fn cabinet_way(at: (f64, f64), ball: (f64, f64)) -> f64 {
    let way = angle(at, ball);
    let front = 0.5 * dmath::PI;
    let off = (way - front + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
    front + 0.34 * off
}

/// A filing cabinet with four drawers at `at` that open toward `way`, the upper three each `open` 0 to 1.
fn cabinet(fx: &mut Fx, at: P3, way: f64, open: [f64; 3], size: f64) {
    const BODY: V3 = [150.0, 118.0, 78.0];
    const FRONT: V3 = [240.0, 218.0, 168.0];
    const HANDLE: V3 = [58.0, 48.0, 60.0];
    let mut c = Built::new(at, way, size);
    c.block((-26.0, -35.0, 0.0), (26.0, 35.0, 154.0), BODY);
    for i in 0..4_u32 {
        let out = open.get((3 - i) as usize).copied().unwrap_or(0.0);
        let (h, x) = (5.0 + 37.0 * f64::from(i), 26.0 + 58.0 * out);
        if out > 0.02 {
            // (the drawer is full of paper)
            c.block_by((24.0, -28.0, h + 2.0), (x, 28.0, h + 24.0), BODY, 2.0);
            c.block_by((28.0, -23.0, h + 20.0), (x - 4.0, 23.0, h + 34.0), PAPER, 3.0);
        }
        c.block_by((x, -30.0, h + 1.0), (x + 5.0, 30.0, h + 31.0), FRONT, 8.0)
            .block_by((x + 5.0, -17.0, h + 6.0), (x + 12.0, 17.0, h + 14.0), HANDLE, 12.0)
            .block_by((x + 5.0, -11.0, h + 18.0), (x + 6.0, 11.0, h + 27.0), WHITE, 11.0);
    }
    c.draw(fx, Some((at.0, at.1, at.2 + 40.0)));
}

/// Where the cabinet is at beat `b` of what stays, and where the ball that it hangs on.
fn cabinet_at(s: &Scene, it: &Stay, on: usize, b: f64) -> (f64, f64) {
    let start = it.came.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let mut way = cabinet_side(s, start);
    let mut here = polar(s.foot(on), way, CABINET);
    for t in it.all("dragged").filter(|t| t.b - 0.3 <= b) {
        let (Some(&from), Some(&to)) = (t.sq.first(), t.sq.get(1)) else {
            continue;
        };
        let (from, to) = (s.at(from), s.at(to));
        let last = polar(from, way, CABINET);
        way = angle(to, from);
        let next = polar(s.foot(on), way, CABINET);
        here = along(last, next, eo(seg(b, t.b - 0.3, t.b)));
    }
    // (it waits where it stood while its ball takes its step)
    if let Some(t) = it.next("dragged", b).filter(|t| t.b - b < 1.0 && t.b - 0.3 > b)
        && let Some(&from) = t.sq.first()
    {
        here = polar(s.at(from), way, CABINET);
    }
    here
}

/// How strongly two that stand `far` apart are pulled to each other: how far apart they are seen then.
/// (`level` is 1 for two side by side and 0 for one behind the other, who keep more room: the front one would hide the other.)
fn pulled(far: f64, level: f64) -> f64 {
    let close = lerp(88.0, CLOSE, level);
    let near = if far <= 110.0 {
        close
    } else {
        close + 0.92 * (far - 110.0)
    };
    lerp(near, far, seg(far, 230.0, 330.0)).min(far)
}

fn is_squeezed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(i) = it.came.who.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let (own, out) = (s.foot(who), it.out(b, 0.4));
    let bang = |t: &Told| t.n == 1.0;
    let bangs: f64 = it
        .all("dragged")
        .filter(|t| bang(t))
        .map(|t| hop(b, t.b - 0.04, t.b + 0.3))
        .sum();
    let snaps = hop(b, -0.01, 0.3) + bangs;
    let Some(&other) = it.came.who.get(1 - i.min(1)).filter(|_| it.came.who.len() > 1) else {
        // alone: the cabinet pushes, and on every bang its drawers hit it in the back
        let at = cabinet_at(s, it, who, b);
        let way = angle(at, own);
        let hit = 30.0 * bangs;
        let leaves = 60.0 * bump(out);
        return Body {
            by: (
                (hit - 6.0) * dmath::cos(way),
                (hit - 6.0) * dmath::sin(way),
                20.0 * bangs + 0.6 * leaves,
            ),
            squash: (
                1.0 - 0.12 * (1.0 - out) - 0.14 * snaps,
                1.0 + 0.05 * (1.0 - out) + 0.08 * snaps,
            ),
            roll: 16.0 * bangs * if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 } + 4.0 * wave(0.5 * b) * (1.0 - out),
            ..Body::SAME
        };
    };
    let to = s.foot(other);
    let far = dist(own, to);
    if far < 1.0 {
        return Body::SAME;
    }
    // each of them wants to go somewhere else, and pulls once
    let quiet = 1.0 - seg(far, 104.0, 130.0);
    let tugs = quiet * (hop(b, 0.75, 1.25) + hop(b, 1.3, 1.8));
    let k = spring(seg(b, -0.02, 0.24)) * (1.0 - eo(out));
    let way = angle(own, to);
    let level = dmath::cos(way).abs();
    let near = pulled(far, level) + 44.0 * tugs;
    let by = 0.5 * (far - near) * k - 26.0 * bump(out);
    let tight = k * (1.0 - seg(near, CLOSE, CLOSE + 70.0));
    let side = if i == 0 { 1.0 } else { -1.0 };
    let waddles = wave(0.5 * b) * (1.0 - out);
    Body {
        by: (
            by * dmath::cos(way),
            by * dmath::sin(way),
            7.0 * wave(b + 0.25 * side).max(0.0) * k * (1.0 - quiet) + 40.0 * bump(out),
        ),
        roll: side * 6.0 * waddles * k + 9.0 * tugs * -dmath::cos(way),
        squash: (
            1.0 - (0.27 * tight + 0.1 * snaps) * lerp(0.3, 1.0, level),
            1.0 + (0.09 * tight + 0.06 * snaps) * lerp(0.0, 1.0, level),
        ),
        ..Body::SAME
    }
}

fn clipped(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&a) = it.came.who.first() else { return };
    let other = it.came.who.get(1).copied();
    let gone = it.out(b, 0.7);
    if gone >= 1.0 {
        return;
    }
    let one = s.mid(a);
    let two = match other {
        Some(v) => s.mid(v),
        None => {
            let (x, y) = cabinet_at(s, it, a, b.min(it.goes));
            // its drawers shoot out, one after the other
            let bangs = |i: f64| -> f64 {
                let some = it.all("dragged").filter(|t| t.n == 1.0);
                some.map(|t| {
                    let at = t.b - 0.04 + 0.07 * i;
                    eo(seg(b, at, at + 0.07)) * (1.0 - seg(b, at + 0.4, at + 0.75))
                })
                .sum()
            };
            let rocks = 3.0 * hop(b, -0.02, 0.3);
            let size = 1.0 - ei(gone);
            cabinet(
                fx,
                (x, y, rocks + 90.0 * gone),
                cabinet_way((x, y), (one.0, one.1)),
                [bangs(2.0), bangs(1.0), bangs(0.0)],
                size,
            );
            (x, y, 24.0)
        }
    };
    // the bangs
    for (i, t) in it.all("dragged").filter(|t| t.n == 1.0).enumerate() {
        let (x, y, h) = between(one, two, 0.5);
        let age = (b - t.b) * s.beat;
        fx.blow(
            (x, y + 20.0, h + 30.0),
            None,
            [255.0, 232.0, 150.0],
            1.0,
            age,
            u64::from(it.id) * 3 + i as u64,
        );
        fx.dust((x, y), 84.0, seg(b, t.b, t.b + 0.7), u64::from(it.id) + i as u64);
    }
    steps_dust(fx, s, it.all("dragged"), b, it.id);
    let (at, lean, long) = lies(one, two);
    let snaps = spring(seg(b, 0.0, 0.35));
    let (wide, open) = (lerp(132.0, 114.0, snaps), 0.34 * (1.0 - snaps));
    if gone > 0.0 {
        // ping
        let u = gone;
        let high = (headroom(s, at) - at.2 - 60.0).clamp(20.0, 130.0);
        paperclip(
            fx,
            (at.0, at.1, at.2 + high * eo(u)),
            lean + 5.0 * u,
            (long, wide),
            0.8 * eo(u),
            (1.0 - ei(u), 0.0),
        );
        return;
    }
    paperclip(fx, at, lean, (long, wide), open, (1.0, thick(one, two)));
}

// ---- TAKE A NUMBER

/// How far left and right the posts stand, and on which lines the belts run, from the front to the back.
const WIDE: f64 = 92.0;
const GAP: f64 = 46.0;
const LINES: [f64; 3] = [74.0, 26.0, -22.0];
/// The lanes between them, and where the counter stands.
const LANES: [f64; 3] = [48.0, 2.0, -42.0];
const COUNTER: f64 = -84.0;
/// How high the posts are.
const POST: f64 = 66.0;
/// When the posts shoot up, in the beats of the move: two at a time.
const PLOPS: [f64; 3] = [-3.0, -2.0, -1.0];

/// The middle of the queue round `at`: moved in from the edges of the stage, so that all of it stands on the boards.
fn queue_mid(s: &Scene, at: (f64, f64)) -> (f64, f64) {
    let (x0, x1) = (s.geo.x0 + WIDE + 8.0, s.geo.x1() - WIDE - 8.0);
    let (y0, y1): (f64, f64) = (118.0, s.geo.depth() - LINES[0] - 12.0);
    (at.0.clamp(x0.min(x1), x1.max(x0)), at.1.clamp(y0.min(y1), y1.max(y0)))
}

/// Where the ends of belt `i` are, from the middle: there is a gap at the left of the second one, and at the right of the third.
fn belt_ends(i: usize) -> ((f64, f64), (f64, f64)) {
    let y = LINES[i];
    match i {
        0 => ((-WIDE, y), (WIDE, y)),
        1 => ((-GAP, y), (WIDE, y)),
        _ => ((-WIDE, y), (GAP, y)),
    }
}

/// A golden post on floor point `at`, `up` 0 to 1 out of the boards.
fn post(fx: &mut Fx, at: (f64, f64), k: f64) {
    if k < 0.04 {
        return;
    }
    let high = POST * k;
    let mut t = Tool::new(Place::facing(up(at, 0.0), 0.0));
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let top = H * high;
    t.oval((0.0, 1.0), 17.0 * k.min(1.0), 9.0 * k.min(1.0), [196.0, 138.0, 40.0])
        .oval((0.0, 4.0), 12.0 * k.min(1.0), 6.0 * k.min(1.0), GOLD)
        .rod((0.0, 4.0), (0.0, top), 5.4, GOLD)
        .metal()
        .dot((0.0, top + 5.0), 9.5, GOLD)
        .dot((-3.0, top + 8.0), 2.8, WHITE)
        .flat();
    fx.tool(t);
}

/// A red belt between two posts, `k` of it drawn out from the first.
fn belt(fx: &mut Fx, p: (f64, f64), q: (f64, f64), k: f64) {
    if k < 0.03 {
        return;
    }
    let q = along(p, q, k);
    let long = dist(p, q);
    let sag = 0.07 * long;
    let mut t = Tool::new(Place::facing(up(along(p, q, 0.5), 0.0), 0.0));
    const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let line = |h: f64| -> Vec<(f64, f64)> {
        (0..=8)
            .map(|i| {
                let u = f64::from(i) / 8.0;
                (long * (u - 0.5), H * (h - 4.0 * sag * u * (1.0 - u)))
            })
            .collect()
    };
    let (low, high) = (line(POST - 26.0), line(POST - 4.0));
    let mut pts = high.clone();
    pts.extend(low.iter().rev());
    t.slab(&pts, RED_INK);
    t.taper(&line(POST - 8.0), 1.6, 1.6, [255.0, 150.0, 120.0]).flat();
    fx.tool(t);
}

/// All of the queue round `mid`: how far every pair of posts is up, how far every belt is out, and the counter.
struct Queue {
    mid: (f64, f64),
    posts: [f64; 3],
    belts: [f64; 3],
    /// How far the counter is up, how far its lamp is on, and how far its shutter is down, 0 to 1.
    counter: f64,
    lamp: f64,
    shut: f64,
    /// The number that is called: 1, 2 or 3, and 0 when the counter is closed.
    calls: usize,
}

impl Queue {
    fn draw(&self, fx: &mut Fx, s: &Scene) {
        let on = |p: (f64, f64)| (self.mid.0 + p.0, self.mid.1 + p.1);
        for i in 0..3 {
            let (p, q) = belt_ends(i);
            let (p, q) = (on(p), on(q));
            // (the belt comes out of the post on the side of the gap last)
            let (p, q) = if i == 1 { (q, p) } else { (p, q) };
            belt(fx, p, q, self.belts[i]);
            post(fx, p, self.posts[i]);
            post(fx, q, self.posts[i]);
        }
        let foot = on((0.0, COUNTER));
        let size = ((headroom(s, up(foot, 0.0)) - 6.0) / 176.0).clamp(0.62, 1.0);
        counter(fx, foot, self.counter * size, self.lamp, self.shut, self.calls);
    }
}

/// The numbers that are called, in lamps.
const CALLED: [[&str; 5]; 3] = [
    [".#.", "##.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", ".##", "..#", "###"],
];

/// A little ticket counter with its foot at `at`: a desk, a window with a rolling shutter, and on its roof a black board with the
/// number that it `calls` (0: none, it is dark).
fn counter(fx: &mut Fx, at: (f64, f64), size: f64, lamp: f64, shut: f64, calls: usize) {
    if size < 0.05 {
        return;
    }
    const WOOD: V3 = [196.0, 92.0, 52.0];
    const CREAM: V3 = [252.0, 232.0, 190.0];
    let mut c = Built::new(up(at, 0.0), 0.0, size);
    let inside = mix([44.0, 34.0, 52.0], LAMPLIGHT, lamp);
    // the back of it, dark or warm, the desk, two sides and the roof
    c.block((-54.0, -18.0, 50.0), (54.0, -14.0, 116.0), inside)
        .block((-58.0, -20.0, 0.0), (58.0, 18.0, 48.0), WOOD)
        .block_by((-46.0, 18.0, 8.0), (-6.0, 20.0, 40.0), mix(WOOD, CREAM, 0.35), 4.0)
        .block_by((6.0, 18.0, 8.0), (46.0, 20.0, 40.0), mix(WOOD, CREAM, 0.35), 4.0)
        .block_by((-64.0, -20.0, 48.0), (64.0, 27.0, 56.0), CREAM, 6.0)
        .block((-58.0, -18.0, 56.0), (-47.0, 18.0, 116.0), WOOD)
        .block((47.0, -18.0, 56.0), (58.0, 18.0, 116.0), WOOD)
        .block_by((-66.0, -22.0, 116.0), (66.0, 24.0, 132.0), RED_INK, 10.0);
    // the shutter: slats, one under the other
    let low = lerp(108.0, 57.0, shut);
    let n = ((116.0 - low) / 10.0).ceil() as usize;
    for i in 0..n {
        let top = 116.0 - 10.0 * i as f64;
        let col = if i % 2 == 0 { STEEL } else { mix(STEEL, DARK_STEEL, 0.4) };
        c.block_by((-47.0, 12.0, (top - 10.0).max(low)), (47.0, 15.0, top), col, 2.0);
    }
    c.block_by((-47.0, 11.0, low - 1.0), (47.0, 17.0, low + 5.0), DARK_STEEL, 7.0);
    // the board: red lamps, and golden ones when it is its turn at last
    c.block_by((-28.0, -8.0, 130.0), (28.0, 6.0, 178.0), DARK_STEEL, 12.0)
        .block_by((-23.0, 6.0, 134.0), (23.0, 8.0, 174.0), [20.0, 14.0, 26.0], 14.0);
    let lit = mix([255.0, 74.0, 56.0], [255.0, 232.0, 130.0], lamp);
    let mut digit = Tool::sized(Place::facing(c.spot((0.0, 8.0, 156.0)), 0.0), size);
    for (r, line) in CALLED.get(calls.wrapping_sub(1)).into_iter().flatten().enumerate() {
        for (i, _) in line.bytes().enumerate().filter(|&(_, l)| l == b'#') {
            let (x, y) = (7.4 * (i as f64 - 1.0), 5.2 * (2.0 - r as f64));
            digit
                .slab(
                    &[
                        (x - 3.8, y - 2.7),
                        (x + 3.8, y - 2.7),
                        (x + 3.8, y + 2.7),
                        (x - 3.8, y + 2.7),
                    ],
                    lit,
                )
                .flat();
        }
    }
    let glows = c.spot((0.0, 8.0, 154.0));
    let warm = c.spot((0.0, 20.0, 84.0));
    c.draw(fx, None);
    fx.tool(digit);
    if lamp > 0.02 {
        fx.glow(glows, 46.0, LAMPLIGHT, 0.9 * lamp);
        fx.lit(
            (warm.0, warm.1 + 30.0, warm.2),
            LAMPLIGHT,
            1.6 * lamp * (1.0 - shut),
            150.0,
        );
        fx.pool((at.0, at.1 + 70.0), 84.0, LAMPLIGHT, 0.7 * lamp * (1.0 - shut));
    }
}

fn is_hemmed_in(p: &Played, b: f64, who: usize) -> Body {
    if p.told("posts").is_none_or(|t| !t.who.contains(&who)) || b >= 0.0 {
        return Body::SAME;
    }
    // a start with every plop
    let hops: f64 = PLOPS.iter().map(|&t| hop(b, t, t + 0.35)).sum();
    Body {
        by: (0.0, 0.0, 15.0 * hops),
        roll: 8.0 * hops * if b < -1.5 { -1.0 } else { 1.0 },
        ..Body::SAME
    }
}

fn the_posts_come(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("posts") else { return };
    let Some(&q) = t.sq.first() else { return };
    let mid = queue_mid(s, s.at(q));
    for (i, &t) in PLOPS.iter().enumerate() {
        let (a, z) = belt_ends(i);
        for (k, x) in [a, z].into_iter().enumerate() {
            let at = (mid.0 + x.0, mid.1 + x.1);
            fx.dust(at, 40.0, seg(b, t, t + 0.6), u64::from(p.sn) + (2 * i + k) as u64);
            fx.sparks(
                up(at, POST),
                GOLD,
                7,
                (b - t) * s.beat,
                u64::from(p.sn) + (2 * i + k) as u64,
            );
        }
    }
    if b < 0.0 {
        Queue {
            mid,
            posts: PLOPS.map(|t| spring(seg(b, t - 0.06, t + 0.4)) * seg(b, t - 0.06, t)),
            // (the last one is drawn out slowly, and clicks in on the big beat)
            belts: [
                eo(seg(b, PLOPS[0] + 0.3, PLOPS[0] + 0.55)),
                eo(seg(b, PLOPS[1] + 0.3, PLOPS[1] + 0.55)),
                0.72 * eo(seg(b, PLOPS[2] + 0.3, PLOPS[2] + 0.6)) + 0.28 * ei(seg(b, -0.14, 0.0)),
            ],
            counter: spring(seg(b, -0.55, -0.1)) * seg(b, -0.55, -0.5),
            lamp: 0.0,
            shut: 0.0,
            calls: 1,
        }
        .draw(fx, s);
        return;
    }
    // click: the last belt is in
    let age = b * s.beat;
    let (_, z) = belt_ends(2);
    fx.blow(
        (mid.0 + z.0, mid.1 + z.1 + 8.0, POST - 6.0),
        None,
        RED_INK,
        1.1,
        age,
        p.sn.into(),
    );
    fx.shock(mid, 140.0, seg(b, 0.0, 0.45), GOLD);
}

/// Where in the queue it is at beat `b` of its turn (from the middle), how high, how far it leans, and whether it trots.
fn waits(b: f64) -> (P3, f64, f64) {
    let far = 66.0;
    let keys = [
        (-3.3, (0.0, LANES[0])),
        (-2.62, (-far - 6.0, LANES[0])),
        (-2.4, (-far - 10.0, LANES[1])),
        (-1.62, (far + 6.0, LANES[1])),
        (-1.4, (far + 10.0, LANES[2])),
        (-0.72, (0.0, LANES[2])),
    ];
    let mut at = keys[0].1;
    let mut runs = 0.0;
    let mut lean = 0.0;
    for k in keys.windows(2) {
        let u = seg(b, k[0].0, k[1].0);
        if u > 0.0 {
            at = along(k[0].1, k[1].1, u);
            runs = if u < 1.0 { 1.0 } else { 0.0 };
            lean = 13.0 * bump(u).max(0.0).sqrt() * (k[1].1.0 - k[0].1.0).signum();
        }
    }
    let trots = 13.0 * wave(2.0 * b).abs() * runs;
    // the lamp: up on its toes, and its head in the window
    let perks = eo(seg(b, -0.5, -0.3)) * (1.0 - ei(seg(b, 0.06, 0.3)));
    let (x, y) = at;
    let back = eo(seg(b, 0.2, 0.5));
    (
        (x, y + (LANES[1] - LANES[2]) * back + 4.0 * perks, trots + 34.0 * perks),
        lean * runs,
        perks,
    )
}

/// The beat of its turn: from the word that it walks.
fn turn_beat(it: &Stay, b: f64) -> f64 {
    it.all("walks").next().map_or(-9.0, |t| b - t.b - 3.0)
}

fn stands_in_line(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if !it.came.who.contains(&who) {
        return Body::SAME;
    }
    let own = s.foot(who);
    let mid = queue_mid(s, own);
    let turn = turn_beat(it, b);
    let (at, lean, _) = waits(turn);
    let k = seg(b, 0.0, 0.3) * (1.0 - it.out(b, 0.35));
    let flat = seg(turn, -0.02, 0.03) * (1.0 - eo(seg(turn, 0.45, 0.85)));
    Body {
        by: (
            k * (mid.0 + at.0 - own.0),
            k * (mid.1 + at.1 - own.1),
            k * at.2 + 24.0 * bump(it.out(b, 0.35)),
        ),
        roll: k * lean,
        squash: (1.0 + 0.42 * flat, 1.0 - 0.5 * flat),
        ..Body::SAME
    }
}

fn queue(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let moves = it.last("moves", b).and_then(|t| t.sq.get(1)).or(it.came.sq.first());
    let Some(&q) = moves else { return };
    let mid = queue_mid(s, s.at(q));
    let (turn, gone) = (turn_beat(it, b), b - it.goes);
    // the belts fly back into their posts, and the posts drop: a straight way out
    let opens = |i: f64| 1.0 - ei(seg(gone, 0.1 * i, 0.1 * i + 0.25));
    let drops = 1.0 - ei(seg(gone, 0.45, 0.85));
    if drops <= 0.0 {
        return;
    }
    let slam = ei(seg(turn, -0.13, 0.0));
    let lamp = seg(turn, -0.5, -0.44) * (1.0 - seg(turn, 0.0, 0.05));
    Queue {
        mid,
        posts: [drops; 3],
        belts: [opens(0.0), opens(1.0), opens(2.0)],
        counter: drops,
        lamp,
        shut: slam,
        // (one more for every lane, though nobody else is there)
        calls: if turn < 0.05 {
            1 + usize::from(turn > -2.5) + usize::from(turn > -1.5)
        } else {
            0
        },
    }
    .draw(fx, s);
    // rattle, slam
    let (x, y, _) = s.mid(on);
    let age = turn * s.beat;
    fx.blow(
        (x, y + 24.0, 96.0),
        None,
        [220.0, 232.0, 255.0],
        1.35,
        age,
        it.id.into(),
    );
    fx.shock((x, y), 130.0, seg(turn, 0.0, 0.45), STEEL);
    fx.dust((x, y + 10.0), 92.0, seg(turn, 0.0, 0.9), it.id.into());
}

// ---- SHREDDER

/// In the beats of the move: the machine is up, the floor is paper, the ball is through, it is on the other side, the strips
/// clap together, and all of it is over.
const TEETH: f64 = -3.0;
const WHITES: f64 = -2.4;
const THROUGH: f64 = 0.42;
const CLAP: f64 = 1.0;
const WHOLE: f64 = 1.4;
const SINKS: f64 = 1.5;
/// How high the machine stands over the boards, and how high the slit is out of which the strips come.
const TOP: f64 = 22.0;
const SLIT: f64 = 12.0;
/// How many strips there are.
const STRIPS: u32 = 8;

/// Which way the floor goes in, and how many rows on which beats.
struct Feed {
    way: (f64, f64),
    rows: Vec<(f64, f64)>,
}

fn feed(p: &Played) -> Option<Feed> {
    let way = match p.told("paper")?.n as i32 {
        0 => (1.0, 0.0),
        4 => (-1.0, 0.0),
        _ => (0.0, 1.0),
    };
    let rows = p.all("rows").map(|t| (t.b, t.n)).collect();
    Some(Feed { way, rows })
}

impl Feed {
    /// How far the paper has gone in by beat `b`, floor units.
    fn gone(&self, b: f64) -> f64 {
        let jerk = |t: f64| {
            let u = seg(b, t - 0.06, t + 0.24);
            eo(u) + 0.12 * bump(seg(b, t + 0.12, t + 0.36))
        };
        let rows: f64 = self.rows.iter().map(|&(t, n)| 100.0 * n.max(0.12) * jerk(t)).sum();
        rows + 60.0 * ei(seg(b, 0.3, 1.2))
    }

    /// The same as a part of all rows that go in, 0 to 1.
    fn part(&self, b: f64) -> f64 {
        let all: f64 = self.rows.iter().map(|r| r.1).sum();
        let jerk = |t: f64| eo(seg(b, t - 0.06, t + 0.24));
        self.rows.iter().map(|&(t, n)| n * jerk(t)).sum::<f64>() / all.max(1.0)
    }

    /// How many rows are in before the big beat.
    fn before(&self) -> f64 {
        self.rows.iter().filter(|r| r.0 < -0.1).map(|r| r.1).sum()
    }

    /// The floor point `far` past the edge where the machine is, beside `foot`.
    fn slot(&self, s: &Scene, foot: (f64, f64), far: f64) -> (f64, f64) {
        match self.way {
            (x, _) if x > 0.5 => (s.geo.x1() + far, foot.1),
            (x, _) if x < -0.5 => (s.geo.x0 - far, foot.1),
            _ => (foot.0, s.geo.depth() + far),
        }
    }
}

fn is_pulled_in(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(f) = feed(p) else { return Body::SAME };
    let own = s.foot(who);
    if s.ring(who) == s.ring(p.who) {
        // it holds on to its paperclip, and the floor runs away under it
        let tugs: f64 = f.rows.iter().map(|&(t, _)| hop(b, t - 0.05, t + 0.5)).sum();
        return Body {
            by: (9.0 * f.way.0 * tugs, 9.0 * f.way.1 * tugs, 0.0),
            roll: 9.0 * tugs * if f.way.0 < 0.0 { -1.0 } else { 1.0 },
            ..Body::SAME
        };
    }
    // hop, hop, uphill, and nobody gets anywhere
    let runs = there(b, WHITES, -0.55, 0.2);
    let hops = 17.0 * wave(1.5 * b).abs() * runs;
    let leans = -11.0 * f.way.0 * runs;
    if let Some(t) = p.all("through").find(|t| t.who.contains(&who)) {
        let Some(&from) = t.sq.first() else { return Body::SAME };
        let start = s.at(from);
        let comes = p.all("out").any(|t| t.who.contains(&who));
        // (still there on the hit itself, or it has no number)
        if b > 0.02 && comes {
            return if b < WHOLE { Body::HIDDEN } else { landed(b) };
        }
        let rows = 100.0 * f.before();
        let far = rows * f.part_before(b) + 20.0 * eo(seg(b, -1.0, -0.8)) - 9.0 * there(b, -0.5, -0.02, 0.1);
        let rears = there(b, -0.9, 0.0, 0.2);
        return Body {
            by: (
                start.0 + far * f.way.0 - own.0 + 2.0 * wave(7.0 * b) * there(b, -0.5, 0.0, 0.05),
                start.1 + far * f.way.1 - own.1,
                hops + 4.0 * rears,
            ),
            roll: leans + 10.0 * rears * if f.way.0 < 0.0 { -1.0 } else { 1.0 },
            ..Body::SAME
        };
    }
    if let Some(t) = p.all("dragged").find(|t| t.who.contains(&who)) {
        let Some(&to) = t.sq.first() else { return Body::SAME };
        let (to, back) = (s.at(to), 1.0 - f.part(b));
        let from = t.sq.get(1).map_or(to, |&q| s.at(q));
        return Body {
            by: (lerp(to.0, from.0, back) - own.0, lerp(to.1, from.1, back) - own.1, hops),
            roll: leans + 14.0 * hop(b, 0.0, 0.5),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// All of it is in one piece again, with a hop.
fn landed(b: f64) -> Body {
    let k = hop(b, WHOLE, WHOLE + 0.35);
    Body {
        by: (0.0, 0.0, 14.0 * k),
        squash: (1.0 - 0.08 * k, 1.0 + 0.08 * k),
        ..Body::SAME
    }
}

impl Feed {
    /// How much of the rows that go in before the big beat are in at beat `b`, 0 to 1.
    fn part_before(&self, b: f64) -> f64 {
        let all = self.before();
        if all < 0.5 {
            return 0.0;
        }
        let rows = self.rows.iter().filter(|r| r.0 < -0.1);
        rows.map(|&(t, n)| n * eo(seg(b, t - 0.06, t + 0.24))).sum::<f64>() / all
    }
}

fn shredder(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(f) = feed(p) else { return };
    let (rises, sinks) = (
        spring(seg(b, TEETH - 0.45, TEETH + 0.1)),
        ei(seg(b, SINKS, SINKS + 0.5)),
    );
    if b < TEETH - 0.45 || sinks >= 1.0 {
        return;
    }
    let runs = there(b, WHITES, 1.2, 0.2) * (1.0 - there(b, -0.55, 0.0, 0.05));
    paper(fx, s, &f, b);
    // its own side holds on
    let holds = there(b, WHITES - 0.2, 1.1, 0.2);
    for v in (0..8).filter(|&v| s.ring(v) == s.ring(p.who) && s.there(v)) {
        let (x, y) = s.foot(v);
        let (dx, dy) = if f.way.1 > 0.5 {
            (46.0, 8.0)
        } else {
            (-46.0 * f.way.0, 12.0)
        };
        paperclip(
            fx,
            (x + dx, y + dy, 26.0),
            -1.57 + 0.2 * f.way.0,
            (86.0, 40.0),
            0.0,
            (0.85 * holds, 0.0),
        );
    }
    machine(fx, s, &f, b, rises * (1.0 - sinks), runs);
    // brrr
    let age = b * s.beat;
    let shakes = there(b, 0.0, 0.7, 0.05);
    if shakes > 0.0 {
        fx.stage(Moved::up(-2.0 + 3.0 * wave(9.0 * b) * shakes));
    }
    for (i, t) in p.all("through").enumerate() {
        let (Some(&who), Some(&from)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let slot = f.slot(s, s.at(from), 4.0);
        let seed = p.sn * 7 + i as u32;
        fx.blow(
            (slot.0, slot.1 - 10.0, 60.0),
            None,
            [255.0, 240.0, 220.0],
            1.4,
            age,
            seed.into(),
        );
        if let Some(u) = after(b, 0.0, 1.1) {
            for k in 0..14u32 {
                // chips of paper
                let d = |j: u64| dice(seed, 10 * u64::from(k) + j);
                let way = -dmath::PI * d(1);
                let fly = Throw::new(
                    up(slot, 30.0),
                    up(polar(slot, way, 50.0 + 90.0 * d(2)), 4.0),
                    60.0 + 70.0 * d(3),
                );
                let mut c = Tool::sized(Place::facing(fly.at(u), 9.0 * d(4) * u), 1.0 - ei(u));
                let col = if k % 3 == 0 { s.color(who) } else { PAPER };
                c.slab(&[(-7.0, -4.0), (-7.0, 4.0), (7.0, 4.0), (7.0, -4.0)], col);
                fx.tool(c);
            }
        }
        if p.all("out").any(|t| t.who.contains(&who)) {
            goes_through(fx, s, &f, who, slot, b);
            claps_together(fx, s, who, b, seed);
        }
    }
    for t in p.all("dragged") {
        if let Some(&v) = t.who.first() {
            let (at, way) = s.side(v, polar(s.foot(v), dmath::atan2(f.way.1, f.way.0), 90.0));
            fx.blow(at, Some(way), PAPER, 0.7, age, u64::from(p.sn) + v as u64);
        }
    }
}

/// The floor as one sheet of paper with thin grey lines that run into the machine.
fn paper(fx: &mut Fx, s: &Scene, f: &Feed, b: f64) {
    let a = there(b, WHITES - 0.45, 1.7, 0.4);
    if a <= 0.0 {
        return;
    }
    // (the lamps make the boards brighter than they are)
    const SHEET: V3 = [97.0, 101.0, 115.0];
    const LINE: V3 = [34.0, 42.0, 74.0];
    const MOUTH: V3 = [7.0, 6.0, 15.0];
    let down = f.way.1 > 0.5;
    let (x0, x1, deep) = (s.geo.x0, s.geo.x1(), s.geo.depth());
    let gone = f.gone(b);
    // (it comes from the machine and spreads over the boards)
    let spreads = eo(seg(b, WHITES - 0.45, WHITES + 0.05));
    for (sx0, sy0, sx1, sy1) in s.geo.slabs() {
        let (mut l, mut t, mut r) = (sx0, sy0, sx1);
        match f.way {
            (x, _) if x > 0.5 => l = l.max(lerp(x1, x0, spreads)),
            (x, _) if x < -0.5 => r = r.min(lerp(x0, x1, spreads)),
            _ => t = t.max(lerp(deep, 0.0, spreads)),
        }
        if l >= r || t >= sy1 {
            continue;
        }
        fx.floor().rect(l, t, r - l, sy1 - t, SHEET, 0.97 * a);
        // the lines, a thicker one for every row of squares
        let (from, to, back, front) = if down { (t, sy1, l, r) } else { (l, r, t, sy1) };
        let way = if down { 1.0 } else { f.way.0 };
        let origin = if down { 0.0 } else { x0 };
        let first = ((from - origin - way * gone) / 25.0).ceil() as i64;
        let last = ((to - origin - way * gone) / 25.0).floor() as i64;
        for i in first..=last {
            let at = origin + 25.0 * i as f64 + way * gone;
            let (w, col) = if i.rem_euclid(4) == 0 {
                (5.0, [136.0, 18.0, 30.0])
            } else {
                (2.6, LINE)
            };
            let (p, q) = if down {
                ((back, at), (front, at))
            } else {
                ((at, back), (at, front))
            };
            fx.floor().line(p, q, w, col, a);
        }
        // (and thin ones the other way: squared paper)
        let (from, to) = if down { (l, r) } else { (t, sy1) };
        let first = (from / 50.0).ceil() as i64;
        for i in first..=(to / 50.0).floor() as i64 {
            let at = 50.0 * i as f64;
            let (p, q) = if down { ((at, t), (at, sy1)) } else { ((l, at), (r, at)) };
            fx.floor().line(p, q, 1.8, LINE, 0.7 * a);
        }
        // it goes down into the dark there, and the teeth stand out against that
        for (wide, k) in [(84.0, 0.45), (64.0, 0.9)] {
            let (l, t, r) = match f.way {
                (x, _) if x > 0.5 => (l.max(x1 - wide), t, r),
                (x, _) if x < -0.5 => (l, t, r.min(x0 + wide)),
                _ => (l, t.max(deep - wide), r),
            };
            if l < r && t < sy1 {
                fx.floor().rect(l, t, r - l, sy1 - t, MOUTH, k * a);
            }
        }
    }
    // the holes along both of its sides, as endless paper has them
    let long = if down { deep } else { x1 - x0 };
    let n = (long / 50.0) as i64;
    for i in 0..=n {
        let at = (50.0 * i as f64 + gone * if down { 1.0 } else { f.way.0 }).rem_euclid(long.max(1.0));
        let sides = if down {
            [(x0 + 13.0, at), (x1 - 13.0, at)]
        } else {
            [(x0 + at, 13.0), (x0 + at, deep - 13.0)]
        };
        for c in sides {
            if fx.over_boards(c) {
                fx.floor().disc(c, 6.5, [58.0, 50.0, 84.0], a);
            }
        }
    }
}

/// The shredder along the edge, out of the ground as far as it `rises`: a dark box with teeth that run, and a red lamp.
fn machine(fx: &mut Fx, s: &Scene, f: &Feed, b: f64, rises: f64, runs: f64) {
    const BODY: V3 = [44.0, 50.0, 78.0];
    const EDGE: V3 = [150.0, 166.0, 204.0];
    const TOOTH: V3 = [186.0, 200.0, 218.0];
    let down = f.way.1 > 0.5;
    let (x0, x1, deep) = (s.geo.x0, s.geo.x1(), s.geo.depth());
    let low = -110.0 * (1.0 - rises);
    let rattles = 2.5 * wave(8.0 * b) * runs + 3.0 * wave(11.0 * b) * there(b, -0.5, -0.02, 0.04);
    // (at the front it is seen from outside, at the sides from above, with its slot open to the stage)
    let (at, long, way) = if down {
        ((0.5 * (x0 + x1), deep + 18.0), x1 - x0 + 24.0, 0.0)
    } else {
        let x = if f.way.0 > 0.0 { x1 + 16.0 } else { x0 - 16.0 };
        ((x, 0.5 * deep), deep + 10.0, -0.5 * dmath::PI * f.way.0)
    };
    let half = 0.5 * long;
    let foot = (at.0 + if down { 0.0 } else { rattles }, at.1, low + rattles);
    let mut m = Built::new(foot, way, 1.0);
    let n = (long / 38.0).floor();
    let each = (long - 20.0) / n;
    let bites = |i: i32, row: f64| 6.0 * wave(3.0 * b + 0.5 * row + 0.5 * f64::from(i % 2)) * runs;
    let sorted = if down {
        up((at.0, deep + 40.0), 0.0)
    } else {
        up((at.0, deep), 0.0)
    };
    m.block((-half, -19.0, -58.0), (half, 19.0, TOP), BODY)
        .block_by((-half, 15.0, TOP - 4.0), (half, 20.0, TOP + 2.0), EDGE, 6.0)
        .block_by((-half, 19.0, -58.0), (half, 22.0, -46.0), EDGE, 6.0);
    if down {
        // the slit out of which the strips come, and two rows of teeth that bite past each other
        m.block_by(
            (-half + 12.0, 19.0, SLIT - 7.0),
            (half - 12.0, 20.0, SLIT + 5.0),
            [20.0, 16.0, 32.0],
            8.0,
        );
        for (row, y) in [(0.0, -10.0), (1.0, 6.0)] {
            for i in 0..n as i32 {
                let x = -half + 10.0 + each * (f64::from(i) + 0.25 + 0.5 * row);
                let pts = [
                    (x - 0.5 * each, TOP - 2.0),
                    (x + 0.5 * each, TOP - 2.0),
                    (x + 0.12 * each, TOP + 31.0 + bites(i, row)),
                ];
                let col = mix(mix(BODY, TOOTH, 0.4), TOOTH, row);
                m.slab(&pts, (y - 3.0, y + 3.0), col, 8.0 + 14.0 * row);
            }
        }
    }
    // the lamp
    let blinks = if runs > 0.05 { 0.55 + 0.45 * wave(2.0 * b) } else { 0.0 };
    let x = if down { half - 26.0 } else { -f.way.0 * (half - 24.0) };
    let red = mix([104.0, 22.0, 30.0], [255.0, 70.0, 54.0], blinks);
    m.block_by((x - 17.0, -4.0, TOP), (x + 17.0, 20.0, TOP + 9.0), DARK_STEEL, 40.0)
        .rod_by(
            &[(x, 9.0, TOP + 19.0), (x, 9.0, TOP + 20.0)],
            (15.0, 15.0),
            red,
            false,
            60.0,
        );
    let lamp = m.spot((x, 12.0, TOP + 20.0));
    m.draw(fx, Some(sorted));
    if down {
        paper_strips(fx, s, (-half + 22.0, half - 22.0), at, low + SLIT, f.gone(b));
    }
    if !down {
        // its teeth lie flat, and one sees them from above: a zip that opens and shuts
        for row in [0.0, 1.0] {
            let place = Place::level((at.0, at.1 + 2.0, low + TOP + 3.0 + 5.0 * row), 0.0);
            let mut t = Tool::new(place);
            for i in 0..n as i32 {
                let y = -half + 10.0 + each * (f64::from(i) + 0.25 + 0.5 * row);
                let (root, tip) = (lerp(12.0, -13.0, row), lerp(-15.0, -46.0 - bites(i, row), row));
                let pts = [(root, y - 0.5 * each), (root, y + 0.5 * each), (tip, y + 0.1 * each)];
                let pts = pts.map(|(x, y)| (x * f.way.0, y));
                t.slab(&pts, mix(mix(BODY, TOOTH, 0.62), TOOTH, row));
            }
            fx.tool(t);
        }
    }
    if blinks > 0.0 {
        fx.glow(lamp, 46.0, [255.0, 60.0, 50.0], 0.9 * blinks);
    }
    // it jams: a little smoke
    if let Some(u) = after(b, -0.55, 0.9) {
        for i in 0..3u32 {
            let x = f64::from(i) - 1.0;
            let p = if down {
                (at.0 + 40.0 * x, at.1)
            } else {
                (at.0, at.1 + 40.0 * x)
            };
            fx.puff(up(p, 40.0 + 46.0 * u), 26.0, SOOT, u, u64::from(i) + 3);
        }
    }
}

/// What has gone in hangs out of the slit at the front in thin, wavy strips of paper, from `l` to `r` beside the machine's middle
/// `at`: they get longer with every row that is `gone`.
fn paper_strips(fx: &mut Fx, s: &Scene, (l, r): (f64, f64), at: (f64, f64), slit: f64, gone: f64) {
    let long = 58.0 * (1.0 - dmath::exp(-0.012 * gone));
    if long < 2.0 {
        return;
    }
    let mut t = Tool::new(Place::facing((at.0, at.1 + 26.0, slit), 0.0));
    let n = ((r - l) / 14.5).floor() as u32;
    for i in 0..n {
        let d = |j: u64| dice(77 + i, j);
        let x = l + (r - l) * (f64::from(i) + 0.5) / f64::from(n);
        // (no two alike, or they would be the keys of a piano)
        let long = long * (0.35 + 1.15 * d(1));
        let bends = |u: f64| 7.5 * u.sqrt() * wave(0.016 * long * u + d(2) + 0.35 * s.t) * (long / 40.0).min(1.0);
        let side = |by: f64| (0..=6).map(move |k| f64::from(k) / 6.0).map(move |u| (u, by));
        let pts: Vec<(f64, f64)> = side(-4.8)
            .chain(side(4.8).rev())
            .map(|(u, by)| (x + by + bends(u), -(long + 0.5 * by) * u))
            .collect();
        t.slab(&pts, mix(PAPER, [184.0, 194.0, 224.0], d(3)));
    }
    fx.tool(t);
}

/// How high on the screen world point `p` is seen, in floor units.
fn on_screen(p: P3) -> f64 {
    std::f64::consts::FRAC_1_SQRT_2 * (p.2 - p.1)
}

/// Fighter `who` goes into the teeth, and comes out of the machine's other side in eight ribbons.
fn goes_through(fx: &mut Fx, s: &Scene, f: &Feed, who: usize, slot: (f64, f64), b: f64) {
    if !(0.02..0.72).contains(&b) {
        return;
    }
    let shakes = 3.0 * wave(11.0 * b);
    let (u, out, falls) = (seg(b, 0.0, THROUGH), eo(seg(b, 0.04, 0.4)), ei(seg(b, 0.46, 0.7)));
    let slice = |i: u32| (f64::from(i) - 4.0) / 4.0 * 1.02;
    if f.way.1 > 0.5 {
        // above: what is still to go in
        let edge = on_screen(up(slot, TOP + 8.0));
        let at = (slot.0 + shakes, slot.1, lerp(58.0, -26.0, u));
        let v = ((edge - on_screen(at)) / MID).clamp(-1.2, 1.2);
        if u < 1.0 {
            let above = [(-1.3, v), (1.3, v), (1.3, 1.3), (-1.3, 1.3)];
            fx.card(Card::new(who, Place::facing(at, 0.0)).only(&above));
        }
        // below: the ribbons, down over its front
        // (in front of it, and so much higher that this is the same place on the screen: nothing covers them there)
        const FRONT: f64 = 70.0;
        let under = f.slot(s, slot, 86.0);
        let low = on_screen(up(under, SLIT + 6.0 + FRONT));
        for i in 0..STRIPS {
            let k = f64::from(i) - 3.5;
            let d = dice(who as u32 + 5, u64::from(i));
            let hangs = FRONT + lerp(SLIT + 50.0, SLIT - 34.0 - 22.0 * d, out) - 170.0 * falls;
            let at = (under.0 + 6.0 * k + 0.5 * shakes, under.1, hangs);
            let top = ((low - on_screen(at)) / MID).clamp(-1.2, 1.2);
            let (l, r) = (slice(i), slice(i + 1));
            if top > -1.0 {
                let piece = [(l, -1.2), (r, -1.2), (r, top), (l, top)];
                let sways = 0.06 * wave(2.0 * b + 0.3 * f64::from(i)) * out;
                fx.card(Card::new(who, Place::facing(at, sways)).only(&piece));
            }
        }
        return;
    }
    // at a side it goes in sideways
    let way = f.way.0;
    let (y, h) = (s.geo.depth() + 2.0, MID + s.geo.depth() + 2.0 - slot.1);
    let at = (slot.0 + way * lerp(-46.0, 40.0, u), y, h + 0.6 * shakes);
    let cut = (way * (slot.0 - 6.0 * way - at.0) / MID).clamp(-1.2, 1.2);
    if u < 1.0 {
        let part = [
            (-1.3 * way, -1.3),
            (cut * way, -1.3),
            (cut * way, 1.3),
            (-1.3 * way, 1.3),
        ];
        fx.card(Card::new(who, Place::facing(at, 0.0)).only(&part));
    }
    let from = slot.0 + 34.0 * way;
    for i in 0..STRIPS {
        let k = f64::from(i) - 3.5;
        let d = dice(who as u32 + 5, u64::from(i));
        let x = from + way * lerp(-46.0, 34.0 + 22.0 * d, out);
        let at = (x, y, h + 6.0 * k - 120.0 * falls + 0.5 * shakes);
        let cut = (way * (from - at.0) / MID).clamp(-1.2, 1.2);
        let (l, r) = (slice(i), slice(i + 1));
        if cut < 1.0 {
            let piece = [(cut * way, l), (1.3 * way, l), (1.3 * way, r), (cut * way, r)];
            let droops = -way * (0.1 + 0.5 * falls) * out;
            fx.card(Card::new(who, Place::facing(at, droops)).only(&piece));
        }
    }
}

/// On the other side the strips slide out side by side and clap together, one of them crooked.
fn claps_together(fx: &mut Fx, s: &Scene, who: usize, b: f64, seed: u32) {
    if !(0.5..WHOLE + 0.8).contains(&b) {
        return;
    }
    let (x, y) = s.foot(who);
    if b < WHOLE {
        let (comes, claps) = (eo(seg(b, 0.5, 0.78)), ei(seg(b, CLAP - 0.14, CLAP)));
        let apart = 17.0 * comes * (1.0 - claps);
        let mends = ei(seg(b, WHOLE - 0.12, WHOLE));
        let hops = 12.0 * hop(b, CLAP, CLAP + 0.25);
        for i in 0..STRIPS {
            let k = f64::from(i) - 3.5;
            let late = 10.0 * wave(0.25 * f64::from(i) + 1.6 * b) * (1.0 - claps);
            let odd = if i == 5 { claps * (1.0 - mends) } else { 0.0 };
            let at = (
                x + apart * k + 5.0 * odd,
                y + odd,
                MID * (0.4 + 0.6 * comes) + late + hops + 17.0 * odd,
            );
            let (l, r) = ((k - 0.5) / 4.0, (k + 0.5) / 4.0);
            let slice = [(l, -1.2), (r, -1.2), (r, 1.2), (l, 1.2)];
            let card = Card::new(who, Place::facing(at, 0.2 * odd)).only(&slice);
            fx.card(card.squash(1.0, 0.5 + 0.5 * comes));
        }
    }
    fx.star((x, y + 30.0, 84.0), 44.0, WHITE, (b - CLAP) * s.beat, seed.into());
    fx.dust((x, y), 70.0, seg(b, CLAP, CLAP + 0.7), seed.into());
}
