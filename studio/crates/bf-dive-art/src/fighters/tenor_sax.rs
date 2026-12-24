//! Tenor Sax, the goose: her ball is a goose's body, with a long white neck, flat orange feet and wings. Solid white numbers, three
//! goslings, bread and geese from everywhere, and somebody's health bar as a rubber band.

use bf_picture::dive::tricks::Bar;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => finders_keepers(fx, s, p, b),
        Slot::Lv2 => my_kids(fx, s, p, b),
        Slot::Lv3 => do_not_feed(fx, s, p, b),
        Slot::Low => mine_now(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "number" => lying_number(fx, s, it, b),
        "kids" => trotting(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let own = if who == p.who { on_her_feet(p, b) } else { Body::SAME };
    own.and(match p.slot {
        Slot::Ability => whacked(s, p, b, who),
        Slot::Lv2 => p
            .all("storm")
            .last()
            .map_or(Body::SAME, |t| stormed(s, t, b - t.b - 0.3, who, p.who, 1.0)),
        Slot::Lv3 => trampled(s, p, b, who),
        Slot::Low => stretched(s, p, b, who),
    })
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "crooked" if it.came.who.first() == Some(&who) => Body {
            hang: 10.0 * spring(seg(b, 0.35, 1.4)),
            ..Body::SAME
        },
        "kids" => {
            let storms = it.all("storm").map(|t| stormed(s, t, b - t.b - THERE, who, it.by, 0.7));
            storms.fold(Body::SAME, Body::and)
        }
        _ => Body::SAME,
    }
}

// ---- the goose

const FEATHERS: V3 = [250.0, 248.0, 246.0];
const SHADE: V3 = [200.0, 202.0, 222.0];
const BILL: V3 = [255.0, 146.0, 36.0];
const BILL_DARK: V3 = [204.0, 90.0, 24.0];
const BEAD: V3 = [28.0, 24.0, 36.0];

/// When she has stormed at somebody at the start of this turn: whom, from where, and the beat she got there.
fn came_storming(p: &Played) -> Option<(usize, Sq, f64)> {
    let storm = p.told("storm").filter(|t| t.b < -2.0)?;
    Some((*storm.who.first()?, *storm.sq.first()?, storm.b + THERE))
}

/// How long she is on her way when she storms at somebody at the start of her turn.
const THERE: f64 = 0.35;

/// How far she is out of her ball: all the time from the start of her turn until she [`LEAVES`]. When she has stormed at somebody
/// first she is out already ([`trotting`] draws her until she gets there).
fn comes_out(p: &Played, b: f64) -> f64 {
    let comes = match came_storming(p) {
        Some((_, _, there)) => f64::from(u8::from(b >= there)),
        None => spring(seg(b, -3.95, -3.35)),
    };
    comes * (1.0 - ei(seg(b, LEAVES - 0.4, LEAVES)))
}

/// When she draws in her neck after her move.
const LEAVES: f64 = 1.9;

/// She waddles from one foot to the other.
fn on_her_feet(p: &Played, b: f64) -> Body {
    let out = comes_out(p, b);
    let mut sways = 2.0 * wave(0.5 * b);
    for (i, step) in p.steps.iter().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        sways += side * 13.0 * hop(b, step.0.0 - 0.1, step.0.1 + 0.1);
    }
    Body {
        by: (0.0, 0.0, 12.0 * out),
        roll: out * sways,
        ..Body::SAME
    }
}

/// How a goose looks at the world.
#[derive(Clone, Copy)]
struct Look {
    /// To the right (1) or to the left (-1).
    side: f64,
    /// How far her head is tipped up, radians, and how far her beak is open, 0 to 1.
    tip: f64,
    beak: f64,
    /// How far she has turned her face to us, 0 to 1.
    at_us: f64,
}

/// A goose's head with its middle at `at` on the page of `t`, `k` times 34 units high.
fn head(t: &mut Tool, at: (f64, f64), look: Look, k: f64) {
    let (co, si) = (dmath::cos(look.tip), dmath::sin(look.tip));
    let p = |(x, y): (f64, f64)| (at.0 + look.side * k * (x * co - y * si), at.1 + k * (x * si + y * co));
    t.dot(p((0.0, 0.0)), 17.0 * k, FEATHERS);
    if look.at_us > 0.5 {
        // right at us: two eyes, and the beak in the middle
        t.slab(
            &[
                (-10.0, -3.0),
                (0.0, 3.0),
                (10.0, -3.0),
                (7.0, -15.0),
                (0.0, -19.0),
                (-7.0, -15.0),
            ]
            .map(p),
            BILL,
        );
        t.slab(&[(-6.0, -13.0), (6.0, -13.0), (0.0, -20.0)].map(p), BILL_DARK);
        for x in [-8.0, 8.0] {
            t.dot(p((x, 6.0)), 8.6 * k, BEAD)
                .flat()
                .dot(p((x, 6.0)), 7.0 * k, WHITE)
                .flat();
            t.dot(p((0.86 * x, 5.4)), 3.8 * k, BEAD).flat();
            let brow = [p((2.2 * x, 17.0)), p((1.2 * x, 14.5)), p((0.2 * x, 9.0))];
            t.taper(&brow, 1.8 * k, 2.8 * k, BEAD).flat();
        }
        return;
    }
    // her beak, a knob at its foot
    let turned = |pts: &[(f64, f64)], a: f64| {
        let (c, z) = (dmath::cos(a), dmath::sin(a));
        let about = |q: &(f64, f64)| {
            let (x, y) = (q.0 - 11.0, q.1 + 3.0);
            p((11.0 + x * c - y * z, -3.0 + x * z + y * c))
        };
        pts.iter().map(about).collect::<Vec<_>>()
    };
    let lower = [(9.0, -3.0), (36.0, -5.0), (40.0, -8.0), (32.0, -12.0), (12.0, -12.0)];
    let upper = [
        (8.0, 7.0),
        (18.0, 8.0),
        (32.0, 3.0),
        (46.0, -1.0),
        (47.0, -7.0),
        (38.0, -6.0),
        (10.0, -5.0),
    ];
    t.slab(&turned(&lower, -0.42 * look.beak), BILL_DARK);
    t.slab(&turned(&upper, 0.42 * look.beak), BILL);
    t.dot(p((13.0, 7.0)), 5.0 * k, BILL);
    // two eyes, and the brow of somebody who is up to no good
    for (x, r) in [(10.5, 5.6), (0.5, 7.6)] {
        t.dot(p((x, 6.5)), (r + 1.5) * k, BEAD)
            .flat()
            .dot(p((x, 6.5)), r * k, WHITE)
            .flat();
        t.dot(p((x + 2.4, 5.4)), 0.52 * r * k, BEAD).flat();
    }
    t.taper(
        &[p((-9.0, 16.0)), p((2.0, 13.0)), p((15.0, 9.5))],
        1.6 * k,
        2.4 * k,
        BEAD,
    )
    .flat();
}

/// A goose: her ball is her body.
struct Goose {
    mid: P3,
    out: f64,
    look: Look,
    /// Where the middle of her head is, on the page in front of her ball.
    head: (f64, f64),
    /// How far her wings are open, 0 to 1, and how they beat, -1 to 1.
    wings: (f64, f64),
    /// How high each of her feet is.
    feet: [f64; 2],
    /// How far before the middle of her ball her neck is.
    near: f64,
}

/// Which way she looks from `foot` at `to`: to the right (1) or to the left (-1), and straight up or down the stage to its middle.
fn towards(s: &Scene, foot: (f64, f64), to: (f64, f64)) -> f64 {
    let far = to.0 - foot.0;
    let middle = 0.5 * s.geo.side() + 1.0 - foot.0;
    if far.abs() > 20.0 {
        far.signum()
    } else {
        middle.signum()
    }
}

/// How far before the middle of her ball her neck is as a rule.
const NEAR: f64 = 40.0;

impl Goose {
    /// The one on the ball of the fighter who plays `p`, as she stands and walks, looking at `to`.
    fn of(s: &Scene, p: &Played, b: f64, to: (f64, f64)) -> Goose {
        let foot = s.foot(p.who);
        let side = towards(s, foot, to);
        let mut feet = [0.0; 2];
        for (i, step) in p.steps.iter().enumerate() {
            feet[i % 2] += 15.0 * hop(b, step.0.0 - 0.1, step.0.1);
        }
        let mut goose = Goose {
            mid: s.mid(p.who),
            out: comes_out(p, b),
            look: Look {
                side,
                tip: 0.06 * wave(0.5 * b),
                beak: 0.0,
                at_us: 0.0,
            },
            head: Goose::rest(s, foot, side, b),
            wings: (0.0, 0.0),
            feet,
            near: NEAR,
        };
        if let Some((foe, from, there)) = came_storming(p) {
            charging(&mut goose, angle(s.at(from), s.foot(foe)), b - there);
        }
        goose
    }

    /// Where her head is when it has nothing to do.
    fn rest(s: &Scene, foot: (f64, f64), side: f64, b: f64) -> (f64, f64) {
        let nods = 5.0 * bump(b.rem_euclid(1.0));
        let high = Goose::room(s, foot).min(102.0);
        (side * (40.0 + nods + 0.4 * (102.0 - high)), high - 0.4 * nods)
    }

    /// How high her head can go before the name of the move hides it: far in front, hardly at all in the back row.
    fn room(s: &Scene, foot: (f64, f64)) -> f64 {
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        (H * (headroom(s, up(foot, 0.0)) - 57.0) - 22.0).max(34.0)
    }

    /// The page her neck and her head are on.
    fn page(&self) -> Place {
        Place::facing(behind(self.mid, -self.near), 0.0)
    }

    /// The point of the world at `at` on that page.
    fn spot(&self, at: (f64, f64)) -> P3 {
        self.page().point(at)
    }

    /// Where the world point `p` is on that page.
    fn sees(&self, p: P3) -> (f64, f64) {
        const H: f64 = std::f64::consts::FRAC_1_SQRT_2;
        (p.0 - self.mid.0, H * ((p.2 - self.mid.2) - (p.1 - self.mid.1)))
    }

    /// Where the tip of her beak is, on her page.
    fn tip(&self) -> (f64, f64) {
        let (co, si) = (dmath::cos(self.look.tip), dmath::sin(self.look.tip));
        let (x, y) = (42.0, -7.0);
        (
            self.head.0 + self.look.side * (x * co - y * si),
            self.head.1 + x * si + y * co,
        )
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.out;
        if k < 0.05 {
            return;
        }
        let side = self.look.side;
        // behind her ball: her tail and her wings
        let mut back = Tool::new(Place::facing(behind(self.mid, 30.0), 0.0));
        for (x, y) in [(66.0, 34.0), (76.0, 20.0), (70.0, 5.0)] {
            let tip = (-side * x * k, y);
            back.slab(&[(-side * 26.0, 14.0), (-side * 30.0, -10.0), tip], FEATHERS);
        }
        fx.tool(back);
        wings(fx, self.mid, side, self.wings, k);
        // her feet, flat and orange
        let mut feet = Tool::new(Place::facing(behind(self.mid, -30.0), 0.0));
        for (x, lift) in [(-17.0, self.feet[0]), (15.0, self.feet[1])] {
            let y = -47.0 + lift;
            feet.rod((x, y + 14.0), (x, y + 2.0), 4.6 * k, BILL_DARK);
            let web = [
                (-9.0, 4.0),
                (4.0, 5.0),
                (24.0, 1.0),
                (17.0, -5.0),
                (13.0, -3.0),
                (6.0, -9.0),
                (2.0, -5.0),
                (-8.0, -7.0),
            ];
            feet.slab(&web.map(|(a, c)| (x + side * a * k, y + c * k)), BILL);
        }
        fx.tool(feet);
        // her neck, and her head
        let mut t = Tool::new(self.page());
        let root = (side * 25.0, 16.0);
        let to = along(root, self.head, k.min(1.0));
        let far = dist(root, to);
        let up = (0.42 * far).clamp(20.0, 90.0);
        let (p1, p2) = (
            (root.0 + side * 20.0, root.1 + up),
            (
                to.0 - side * 0.12 * far - 14.0 * side,
                to.1 - 0.42 * up * dmath::cos(self.look.tip),
            ),
        );
        let at = |u: f64| {
            let (a, b, c) = (along(root, p1, u), along(p1, p2, u), along(p2, to, u));
            along(along(a, b, u), along(b, c, u), u)
        };
        let neck: Vec<(f64, f64)> = (0..=12).map(|i| at(f64::from(i) / 12.0)).collect();
        t.taper(&neck[..3], 19.0 * k, 13.0 * k, FEATHERS);
        t.taper(&neck[1..], 13.0 * k, 10.0 * k, FEATHERS);
        head(&mut t, to, self.look, 0.3 + 0.7 * k);
        fx.tool(t);
    }
}

/// Two white wings behind the ball round `mid`, open and beating as `(open, flap)` says.
fn wings(fx: &mut Fx, mid: P3, side: f64, (open, flap): (f64, f64), k: f64) {
    if open < 0.05 {
        // folded: one of them shows behind her
        return;
    }
    let mut t = Tool::new(Place::facing(behind(mid, 24.0), 0.0));
    for way in [-1.0, 1.0] {
        let a = lerp(-0.6, 0.55 + 0.5 * flap, open);
        let (co, si) = (dmath::cos(a), dmath::sin(a));
        let p = |(x, y): (f64, f64)| {
            let (x, y) = (k * lerp(0.6, 1.0, open) * x, k * y);
            (way * (14.0 + x * co - y * si), 10.0 + x * si + y * co)
        };
        let edge = [
            (0.0, 18.0),
            (46.0, 34.0),
            (96.0, 26.0),
            (126.0, 4.0),
            (104.0, 2.0),
            (110.0, -18.0),
            (82.0, -14.0),
            (80.0, -34.0),
            (52.0, -26.0),
            (44.0, -40.0),
            (10.0, -24.0),
        ];
        t.slab(
            &edge.map(p),
            if way == side {
                FEATHERS
            } else {
                mix(FEATHERS, SHADE, 0.4)
            },
        );
        t.slab(
            &[(8.0, 8.0), (48.0, 20.0), (88.0, 12.0), (60.0, -4.0), (24.0, -8.0)].map(p),
            WHITE,
        )
        .flat();
    }
    fx.tool(t);
}

/// White feathers that burst out of `at`, `far`, and come down slowly as `u` goes from 0 to 1.
fn feathers(fx: &mut Fx, at: P3, u: f64, n: u64, far: f64, seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 50 + 7 * i + k);
        let way = (i as f64 + d(0)) * dmath::TAU / n as f64;
        let out = far * eo((2.2 * u).min(1.0)) * (0.4 + 0.6 * d(1));
        let high = at.2 + (40.0 + 70.0 * d(2)) * eo((3.0 * u).min(1.0)) - (at.2 + 60.0) * u * u;
        let sways = 14.0 * wave(1.4 * u + d(3)) * u;
        let p = polar((at.0, at.1), way, out);
        let mut t = Tool::sized(
            Place::facing(
                (p.0 + sways, p.1, high.max(4.0)),
                1.2 * wave(1.1 * u + d(4)) + 6.0 * d(5),
            ),
            (0.75 + 0.5 * d(6)) * (1.0 - seg(u, 0.75, 1.0)),
        );
        t.slab(
            &[
                (-20.0, 0.0),
                (-8.0, 8.0),
                (10.0, 6.0),
                (18.0, 0.0),
                (8.0, -6.0),
                (-10.0, -5.0),
            ],
            FEATHERS,
        )
        .rod((-23.0, 0.0), (6.0, 0.0), 1.4, SHADE);
        fx.tool(t);
    }
}

// ---- Finders keepers

/// How high a number is that lies there: as big as a square.
fn high(n: u32) -> f64 {
    if n > 99 { 54.0 } else { 70.0 }
}

/// Where a number lies on square `q`: as far in front as there is floor, so that whoever stands there doesn't hide it.
fn before(s: &Scene, q: Sq) -> (f64, f64) {
    let at = s.at(q);
    let wide = 78.0_f64.min(0.5 * s.geo.side());
    let front = (at.1 + 52.0).min(s.geo.depth() - 38.0);
    (at.0.clamp(wide, s.geo.side() - wide), front)
}

/// The number `n` as it lies flat on the floor at `at`, `h` over the boards and turned by `roll`.
fn put(fx: &mut Fx, s: &Scene, n: u32, at: (f64, f64), h: f64, roll: f64, k: f64) {
    let (thick, high) = (8.0, high(n));
    for (i, d) in number(s, n, at, high).into_iter().enumerate() {
        let sways = 0.08 * wave(roll + 0.3 * i as f64);
        let lies = d.thick(thick).up(h + thick - 0.26 * high);
        lies.stood(0.4 * seg(h, 0.0, 90.0)).turned(sways).sized(k).draw(fx);
    }
}

/// Falling from over somebody's head to the floor, with a bounce, as `u` goes from 0 to 1: how high it is.
fn falls_down(u: f64) -> f64 {
    let first = 1.0 - (u / 0.62).min(1.0);
    150.0 * (1.0 - (1.0 - first) * (1.0 - first)) * f64::from(u8::from(u < 0.62)) + 26.0 * hop(u, 0.62, 1.0)
}

/// The number of the last hit, which lies there until she takes it, or until another one falls down.
fn lying_number(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let all = || std::iter::once(&it.came).chain(it.all("drops"));
    let Some(now) = all().filter(|t| t.b <= b).last() else {
        return;
    };
    let Some(&q) = now.sq.first() else { return };
    let taken = it.last("taken", b).is_some_and(|t| t.b >= now.b);
    let left = 1.0 - seg(b, it.goes, it.goes + 0.4);
    let age = b - now.b;
    let at = before(s, q);
    // the one before it is swept away
    if let Some(old) = all().filter(|t| t.b < now.b - 0.9).last()
        && it.last("taken", b).is_none_or(|t| t.b < old.b)
        && age < 0.35
        && let Some(&q) = old.sq.first()
    {
        put(fx, s, old.n as u32, before(s, q), 0.0, 0.0, 1.0 - seg(age, 0.0, 0.35));
    }
    if taken || age < 0.3 || left <= 0.0 {
        return;
    }
    let u = seg(age, 0.3, 1.0);
    let ticks = 5.0 * hop(b.rem_euclid(1.0), 0.0, 0.3) * f64::from(u8::from(u >= 1.0));
    put(
        fx,
        s,
        now.n as u32,
        at,
        falls_down(u) + ticks,
        0.25 * b * (1.0 - u),
        left * seg(age, 0.3, 0.42),
    );
    fx.dust(at, 60.0, seg(age, 0.73, 1.4), u64::from(it.id) + 7);
}

fn whacked(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(takes) = p.told("takes") else {
        return Body::SAME;
    };
    if takes.who.first() != Some(&who) {
        return Body::SAME;
    }
    let side = if s.foot(who).0 < s.foot(p.who).0 { -1.0 } else { 1.0 };
    let pulled = if takes.sq.is_empty() { hop(b, -1.25, -0.8) } else { 0.0 };
    let flat = hop(b, -0.03, 0.4);
    Body {
        by: (side * 14.0 * hop(b, 0.0, 0.6) - side * 16.0 * pulled, 0.0, 0.0),
        squash: (1.0 + 0.34 * flat - 0.1 * pulled, 1.0 - 0.4 * flat + 0.14 * pulled),
        roll: side * 11.0 * wave(1.6 * b) * there(b, 0.15, 1.4, 0.25),
        ..Body::SAME
    }
}

fn finders_keepers(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(takes) = p.told("takes") else { return };
    let Some(&foe) = takes.who.first() else { return };
    let (n, seed) = (takes.n as u32, u64::from(p.sn));
    let mut goose = Goose::of(s, p, b, s.foot(foe));
    let side = goose.look.side;
    let lies = takes.sq.first().map(|&q| before(s, q));
    // the number, if it doesn't lie there yet
    if let Some(at) = lies.filter(|_| p.told("lay").is_none())
        && b < -1.0
    {
        let u = seg(b, -3.7, -3.0);
        put(fx, s, n, at, falls_down(u), 0.25 * b * (1.0 - u), seg(b, -3.7, -3.55));
        fx.dust(at, 60.0, seg(b, -3.27, -2.6), seed);
    }
    for step in &p.steps {
        fx.dust(s.at(step.1), 44.0, seg(b, step.0.1, step.0.1 + 0.6), seed);
    }
    // her neck goes to where the number is, comes back with it, and is quite still; then it hits
    let foe_at = s.mid(foe);
    goose.near = NEAR + 70.0 * there(b, -1.5, -0.1, 0.2);
    let grab = match lies {
        Some(at) => goose.sees((at.0, at.1 - 30.0, 8.0)),
        None => goose.sees((foe_at.0, foe_at.1, foe_at.2 + 6.0)),
    };
    let rest = goose.head;
    // (its beak has to be there, not its head)
    let reach = (grab.0 - side * 38.0, grab.1 + 10.0);
    let holds = (rest.0 - side * 6.0, rest.1 + 8.0);
    let back = (rest.0 - side * 52.0, rest.1 + 2.0);
    let hits = goose.sees((foe_at.0 - side * 46.0, foe_at.1, foe_at.2 + 52.0));
    (goose.head, goose.look.tip) = if b < -1.0 {
        let u = eo(seg(b, -1.5, -1.08));
        (along(rest, reach, u), lerp(goose.look.tip, -0.35, u))
    } else if b < -0.22 {
        let u = spring(seg(b, -0.95, -0.55));
        (along(reach, holds, u), lerp(-0.35, 0.0, u))
    } else if b < -0.13 {
        (along(holds, back, eo(seg(b, -0.22, -0.13))), 0.35)
    } else if b < 0.0 {
        let u = ei(seg(b, -0.13, 0.0));
        let (x, y) = along(back, hits, u);
        ((x, y + 60.0 * bump(u)), lerp(0.35, -0.75, u))
    } else {
        let u = eo(seg(b, 0.32, 0.8));
        (along(hits, rest, u), lerp(-0.75, 0.0, u))
    };
    goose.look.beak = there(b, -1.45, -1.0, 0.2) * f64::from(u8::from(b < -1.0))
        + 0.35 * f64::from(u8::from((-1.0..0.0).contains(&b)))
        + 0.8 * hop(b, 0.75, 1.2);
    goose.draw(fx);
    // the number in her beak
    if (-1.0..0.0).contains(&b) {
        // (behind her beak, but before everybody else)
        let tip = behind(goose.spot(goose.tip()), goose.near - NEAR);
        let wide = high(n) * (0.75 * n.to_string().len() as f64 - 0.15);
        for d in number(s, n, (tip.0, tip.1), high(n)) {
            let (up, k) = (seg(b, -1.0, -0.7), lerp(1.0, 0.92, seg(b, -1.0, -0.6)));
            let (x, h) = (side * (0.5 * wide - 14.0) * up, lerp(0.0, tip.2 - 26.0, up));
            d.stood(0.5 * up).moved((x, lerp(30.0, 6.0, up), h)).sized(k).draw(fx);
        }
    }
    if (-1.02..-0.6).contains(&b) {
        let at = lies.map_or(foe_at, |at| (at.0, at.1, 24.0));
        fx.chips(at, None, (b + 1.0) * s.beat, 0.4, 8, 210.0, WHITE, seed);
    }
    // whack: white digits fly
    if let Some(u) = after(b, 0.0, 1.1) {
        let at = (foe_at.0, foe_at.1 + 8.0, foe_at.2 + 40.0);
        for (i, d) in number(s, n, (at.0, at.1), high(n)).into_iter().enumerate() {
            for piece in d
                .stood(0.5)
                .up(at.2 - 26.0)
                .shattered(u, 150.0, 5, p.sn + 11 * i as u32)
            {
                piece.draw(fx);
            }
        }
        fx.blow(at, None, WHITE, 1.7, b * s.beat, seed);
        fx.shock(s.foot(foe), 150.0, seg(b, 0.0, 0.6), WHITE);
        dizzy(fx, s.top(foe), 1.3 * b, there(b, 0.4, 1.6, 0.2), GOLD);
    }
}

// ---- MY KIDS!

const FLUFF: V3 = [255.0, 222.0, 74.0];
const DOWN: V3 = [255.0, 240.0, 150.0];
const LOVE: V3 = [255.0, 62.0, 92.0];

/// A gosling with its feet at `at`, a little yellow ball on two feet.
fn gosling(at: P3, way: f64, size: f64, run: (f64, f64), look: P3, b: f64) -> Critter {
    let bob = 3.0 * run.1 * wave(run.0).abs();
    let mut c = Critter::new(at, way, size);
    c.legs(&[(0.0, 6.0)], 9.0, 2.8, run, BILL, BILL)
        .limb((-8.0, 0.0, 20.0 + bob), (4.0, 0.0, 18.0 + bob), 12.0, 14.0, FLUFF)
        .patch((9.0, 0.0, 17.0 + bob), 9.0, DOWN)
        .limb((-18.0, 0.0, 24.0 + bob), (-26.0, 0.0, 31.0 + bob), 5.0, 2.4, FLUFF);
    for side in [-1.0, 1.0] {
        let flaps = 6.0 * run.1 * wave(run.0 + 0.2).max(0.0);
        c.limb(
            (1.0, 12.0 * side, 22.0 + bob),
            (-12.0, (15.0 + flaps) * side, 19.0 + bob + flaps),
            5.0,
            3.0,
            [238.0, 184.0, 48.0],
        );
    }
    c.from((9.0, 0.0, 43.0 + bob), 0.0, 0.0)
        .ball((0.0, 0.0, 0.0), 13.5, FLUFF)
        .bend(
            &[(-2.0, 0.0, 12.0), (-3.0, 0.0, 18.0), (1.0, 0.0, 22.0)],
            2.4,
            1.6,
            FLUFF,
        )
        .limb((10.0, 0.0, -3.0), (21.0, 0.0, -5.0), 5.0, 2.8, BILL)
        .eyes((7.0, 6.5, 2.5), 5.2, look, b);
    c
}

/// A red heart, `r` in radius.
fn heart(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 1.5 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), r / 10.0);
    let line = [
        (0.0, -11.0),
        (-10.5, 0.0),
        (-11.0, 6.0),
        (-7.0, 10.0),
        (-3.0, 9.5),
        (0.0, 6.0),
        (3.0, 9.5),
        (7.0, 10.0),
        (11.0, 6.0),
        (10.5, 0.0),
    ];
    t.slab(&line, LOVE)
        .slab(&[(-7.5, 3.0), (-6.5, 7.0), (-3.5, 7.0), (-5.0, 3.0)], WHITE)
        .flat();
    fx.tool(t);
}

/// Which of the three goslings: the first one is fetched first.
const KIDS: [usize; 3] = [0, 1, 2];

/// On which side of `foe` there is room for three goslings at second `t`, 1 or -1, and whether there is.
fn free_side(s: &Scene, foe: usize, t: f64) -> (f64, bool) {
    let at = s.foot_at(foe, t);
    let others: Vec<P3> = (0..8)
        .filter(|&v| v != foe)
        .filter_map(|v| s.ball_at(v, t))
        .map(|b| b.0)
        .collect();
    let taken = |side: f64| {
        let near = |p: &&P3| (20.0..170.0).contains(&(side * (p.0 - at.0))) && (-70.0..90.0).contains(&(p.1 - at.1));
        let room = if side > 0.0 { s.geo.side() - at.0 } else { at.0 };
        others.iter().filter(near).count() as f64 + 2.0 * f64::from(u8::from(room < 120.0)) - 1e-4 * room
    };
    let (left, right) = (taken(-1.0), taken(1.0));
    (if right < left { 1.0 } else { -1.0 }, left.min(right) < 0.5)
}

/// Where the `i`-th gosling stands in the line beside `foe`, as things are at second `t`.
fn in_line(s: &Scene, foe: usize, i: usize, t: f64) -> (f64, f64) {
    let (side, room) = free_side(s, foe, t);
    let at = s.foot_at(foe, t);
    let y = at.1 + if room { 14.0 } else { 40.0 } + 8.0 * (i % 2) as f64;
    (at.0 + side * (60.0 + 34.0 * i as f64), y.min(s.geo.depth() - 14.0))
}

/// Where the `i`-th gosling trots behind `foe` at second `t`: it is where that one was a moment ago, and stops at its feet, the
/// second one on the left and the third one on the right.
fn at_its_feet(s: &Scene, foe: usize, i: usize, t: f64) -> (f64, f64) {
    let at = s.foot_at(foe, t - (0.15 + 0.2 * i as f64) * s.beat);
    let side = if i == 1 { -1.0 } else { 1.0 };
    let x = (at.0 + side * 50.0).clamp(16.0, s.geo.side() - 16.0);
    (x, (at.1 + 24.0).min(s.geo.depth() - 14.0))
}

/// The `i`-th gosling at the floor point that `at` gives for a second: it looks up at `foe`, hops on the beats, and has a heart over
/// it, `love` of it.
fn adores(fx: &mut Fx, s: &Scene, i: usize, foe: usize, at: &dyn Fn(f64) -> (f64, f64), b: f64, (k, love): (f64, f64)) {
    let (now, was) = (at(s.t), at(s.t - 0.05 * s.beat));
    let fast = (dist(now, was) / 5.0).min(1.0);
    let looks = s.mid(foe);
    let way = if fast > 0.2 {
        angle(was, now)
    } else {
        angle(now, (looks.0, looks.1 + 40.0))
    };
    let own = (b + 0.33 * i as f64).rem_euclid(1.0);
    let hops = 9.0 * hop(own, 0.0, 0.35) * (1.0 - fast);
    waddles(fx, up(now, hops), way, k, fast, looks, b + 1.3 * i as f64);
    let beats = 1.0 + 0.25 * bump(own);
    let over = (now.0, now.1 + 6.0, 92.0 * k + hops - 26.0 * (1.0 - love));
    heart(
        fx,
        before_all(over),
        11.5 * k * love * beats,
        0.12 * wave(0.5 * b + 0.3 * i as f64),
    );
}

/// The same point of the picture, but before the balls that stand beside it.
fn before_all(p: P3) -> P3 {
    behind(p, -36.0)
}

/// A gosling that waddles, `fast` of it, on the boards; over a gap it flutters.
fn waddles(fx: &mut Fx, at: P3, way: f64, k: f64, fast: f64, looks: P3, b: f64) {
    let (h, fast) = if fx.over_boards((at.0, at.1)) {
        (at.2, fast)
    } else {
        (at.2 + 14.0 + 4.0 * wave(2.0 * b), 1.0)
    };
    gosling(before_all((at.0, at.1, h)), way, k, (3.0 * b, fast), looks, b).draw(fx);
}

/// Who is stormed at, or over, `b` beats after she has got there; `hard`: how hard.
fn stormed(s: &Scene, storm: &Told, b: f64, who: usize, me: usize, hard: f64) -> Body {
    if who == me {
        // flat and fast
        let k = there(b, -0.42, 0.12, 0.1);
        return Body {
            squash: (1.0 + 0.2 * k, 1.0 - 0.16 * k),
            ..Body::SAME
        };
    }
    let Some(i) = storm.who.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let from = storm.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let side = if s.foot(who).0 < from.0 { -1.0 } else { 1.0 };
    let b = if i == 0 { b } else { b + 0.12 };
    let hit = hop(b, -0.04, 0.6);
    let flat = hop(b, -0.04, 0.26);
    Body {
        by: (side * 40.0 * hard * hit, 0.0, 34.0 * hard * hop(b, 0.0, 0.5)),
        roll: side * hard * (38.0 * hit + 10.0 * wave(1.5 * b) * there(b, 0.45, 1.3, 0.2)),
        squash: (1.0 - 0.3 * hard * flat, 1.0 + 0.2 * hard * flat),
        ..Body::SAME
    }
}

/// One white charge: her streak, her feathers, and what she does with whom she hits, `b` beats from when she gets there.
fn charge(fx: &mut Fx, s: &Scene, storm: &Told, me: usize, b: f64, (size, seed): (f64, u32)) {
    let Some(&foe) = storm.who.first() else { return };
    let from = storm.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let to = s.foot(foe);
    let mid = s.mid(me);
    if (-0.4..0.35).contains(&b) {
        let left = 1.0 - seg(b, 0.05, 0.35);
        let start = along(from, (mid.0, mid.1), 0.55 * seg(b, 0.0, 0.3));
        let line = |off: f64, h: f64| {
            let way = angle(from, to) + 0.5 * dmath::PI;
            (0..=6)
                .map(|i| up(polar(along(start, (mid.0, mid.1), f64::from(i) / 6.0), way, off), h))
                .collect::<Vec<P3>>()
        };
        if dist(start, (mid.0, mid.1)) > 20.0 {
            fx.trail(&line(0.0, 46.0), 104.0 * size, WHITE, 0.95 * left);
            fx.trail(&line(-34.0, 70.0), 22.0 * size, WHITE, 0.8 * left);
            fx.trail(&line(34.0, 24.0), 22.0 * size, WHITE, 0.8 * left);
        }
    }
    let on = along((mid.0, mid.1), to, 0.62);
    if let Some(u) = after(b, 0.0, 1.0) {
        fx.blow(
            up(on, 52.0),
            Some(angle(from, to)),
            WHITE,
            1.8 * size,
            u * s.beat,
            seed.into(),
        );
        fx.shock(to, 170.0 * size, u / 0.6, WHITE);
    }
    feathers(
        fx,
        up(on, 50.0),
        seg(b, 0.0, 1.5),
        (13.0 * size) as u64,
        150.0 * size,
        seed,
    );
    for (i, &v) in storm.who.iter().skip(1).enumerate() {
        if let Some(u) = after(b, -0.12, 0.9) {
            fx.blow(
                up(s.foot(v), 48.0),
                None,
                WHITE,
                0.9,
                u * s.beat,
                u64::from(seed) + 5 + i as u64,
            );
        }
        feathers(
            fx,
            up(s.foot(v), 50.0),
            seg(b, -0.12, 1.1),
            5,
            90.0,
            seed + 9 + i as u32,
        );
    }
}

/// How she looks as she storms at somebody, `b` beats from when she gets there: stretched out flat, wings wide.
fn charging(goose: &mut Goose, way: f64, b: f64) {
    let k = there(b, -0.42, 0.42, 0.1);
    if k <= 0.0 {
        return;
    }
    let (co, si) = (dmath::cos(way), dmath::sin(way));
    goose.look.side = if co < -0.05 { -1.0 } else { 1.0 };
    let low = (goose.look.side * (34.0 + 56.0 * co.abs()), 30.0 - 52.0 * si);
    goose.head = along(goose.head, low, k);
    goose.look.tip = lerp(goose.look.tip, -0.1 - 0.4 * si, k);
    goose.look.beak = goose.look.beak.max(k);
    goose.wings = (k.max(goose.wings.0), wave(3.0 * b) * 0.8);
    goose.feet = [10.0 * k * wave(5.0 * b).max(0.0), 10.0 * k * (-wave(5.0 * b)).max(0.0)];
}

fn my_kids(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(kids), Some(storm)) = (p.told("kids"), p.all("storm").last()) else {
        return;
    };
    let (Some(&foe), Some(&start)) = (kids.who.first(), kids.sq.first()) else {
        return;
    };
    let to = s.foot(foe);
    let mut goose = Goose::of(s, p, b, if b < 0.0 { to } else { s.foot(foe) });
    for step in &p.steps {
        fx.dust(s.at(step.1), 44.0, seg(b, step.0.1, step.0.1 + 0.6), p.sn.into());
    }
    // her neck shoots straight up, and she looks for her kids
    let rises = there(b, -1.25, -0.28, 0.16);
    let side = goose.look.side;
    let foot = s.foot(p.who);
    let top = (side * 22.0, (goose.head.1 + 64.0).min(Goose::room(s, foot)));
    let u = spring(seg(b, -1.25, -0.8)) * rises.min(1.0);
    goose.head = along(goose.head, top, u);
    if (-0.95..-0.62).contains(&b) {
        goose.look.side = -side;
    }
    goose.look.beak = 0.9 * hop(b, -0.62, -0.32);
    goose.wings = (0.55 * there(b, -0.5, -0.2, 0.15), 0.6);
    let from = storm.sq.first().map_or(foot, |&q| s.at(q));
    charging(&mut goose, angle(from, to), b);
    if b > 0.55 {
        // she looks down at the one she has fetched
        goose.look.side = -side;
        goose.head = along(goose.head, (-side * 34.0, 0.72 * goose.head.1), eo(seg(b, 0.55, 0.85)));
        goose.look.tip = -0.45;
    }
    goose.draw(fx);
    charge(fx, s, storm, p.who, b, (1.0, p.sn));
    // the three of them waddle off, and line up behind the enemy
    let lined_up = s.t - (b + 1.0) * s.beat;
    if b < 0.0 {
        let home = s.at(start);
        for i in KIDS {
            let d = 0.28 * i as f64;
            let end = in_line(s, foe, i, lined_up);
            let at = |t: f64| {
                // (round whoever stands there, not through)
                let u = seg(b + (t - s.t) / s.beat, -3.85 + d, -1.75 + d);
                let (x, y) = along((home.0, home.1 + 30.0), end, u);
                (x, y + 34.0 * bump(u))
            };
            let grows = spring(seg(b, -3.95 + 0.6 * d, -3.5 + 0.6 * d));
            adores(
                fx,
                s,
                i,
                foe,
                &at,
                b,
                (1.05 * grows, spring(seg(b, -1.7 + d, -1.35 + d))),
            );
        }
        return;
    }
    goes_home(fx, s, (p.who, foe), 0, in_line(s, foe, 0, lined_up), b);
    if p.told("home").is_some() {
        // (nobody left to trot behind)
        for i in [1, 2] {
            goes_home(fx, s, (p.who, foe), i, in_line(s, foe, i, lined_up), b);
        }
    }
}

/// The `i`-th gosling runs from `from` to its mother `me`, away from `foe`, as she has just got there, waits at her feet, and is
/// gone with her neck.
fn goes_home(fx: &mut Fx, s: &Scene, (me, foe): (usize, usize), i: usize, from: (f64, f64), b: f64) {
    let foot = s.foot(me);
    let side = if s.foot(foe).0 < foot.0 { -1.0 } else { 1.0 };
    let beside = (
        foot.0 - side * (50.0 - 26.0 * f64::from(u8::from(i == 2))),
        foot.1 + 24.0 + 6.0 * (i % 2) as f64,
    );
    let (runs, leaps) = (seg(b, 0.1, 0.75), seg(b, 1.4, 1.75));
    let (x, y) = along(from, beside, runs);
    let on_the_floor = (x, y + 20.0 * bump(runs), 0.0);
    let at = if leaps > 0.0 {
        Throw::new(up(beside, 0.0), s.mid(me), 40.0).at(leaps)
    } else {
        on_the_floor
    };
    let k = 1.05 * (1.0 - ei(leaps));
    if k < 0.1 {
        return;
    }
    let way = if runs < 1.0 {
        angle(from, beside)
    } else {
        angle(beside, (foot.0, foot.1 + 30.0))
    };
    let mother = (foot.0, foot.1, 130.0);
    waddles(fx, at, way, k, f64::from(u8::from(runs < 1.0)), mother, b);
}

/// Two goslings, then one, trot after the enemy, until she storms after them.
fn trotting(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let storms: Vec<&Told> = it.all("storm").collect();
    // (they stood in line when it began)
    let lined_up = s.t - (b + 1.0) * s.beat;
    let left = 1.0 - ei(seg(b, it.goes, it.goes + 0.5));
    // (not into the crowd with it)
    let until = s.t - (b - it.goes) * s.beat;
    for i in [1, 2] {
        let fetched = storms.get(i - 1).map(|t| t.b + THERE);
        if fetched.is_some_and(|z| z <= b) {
            continue;
        }
        let at = |t: f64| {
            let u = seg(b + (t - s.t) / s.beat, 0.1 + 0.15 * i as f64, 0.7 + 0.15 * i as f64);
            let to = at_its_feet(s, foe, i, t.min(until));
            if u < 1.0 {
                along(in_line(s, foe, i, lined_up), to, u)
            } else {
                to
            }
        };
        let k = lerp(1.05, 0.9, seg(b, 0.2, 0.9)) * if fetched.is_some() { 1.0 } else { left };
        adores(fx, s, i, foe, &at, b, (k, 1.0));
    }
    for (i, storm) in storms.into_iter().enumerate() {
        let there = storm.b + THERE;
        // (if she plays a move in this turn, that one draws her from then on)
        let busy = it.goes < there + 0.2 || it.all("plays").any(|t| (there..there + 5.0).contains(&t.b));
        let (all, b) = (b, b - there);
        if !(-0.9..1.9).contains(&b) {
            continue;
        }
        let from = storm.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
        let (foot, to) = (s.foot(it.by), s.foot(foe));
        let out = if b < 0.0 {
            spring(seg(b, -0.8, -0.45))
        } else {
            f64::from(u8::from(!busy)) * (1.0 - ei(seg(b, 0.5, 0.9)))
        };
        let side = towards(s, foot, to);
        let mut goose = Goose {
            mid: s.mid(it.by),
            out,
            look: Look {
                side,
                tip: 0.1,
                beak: 0.8 * f64::from(u8::from(b < 0.2)),
                at_us: 0.0,
            },
            head: Goose::rest(s, foot, side, all),
            wings: (seg(b, -0.6, -0.4) * f64::from(u8::from(b < 0.0)), 0.7),
            feet: [0.0; 2],
            near: NEAR,
        };
        charging(&mut goose, angle(from, to), b);
        goose.draw(fx);
        charge(fx, s, storm, it.by, b, (0.72, it.id + 31 * (i as u32 + 1)));
        if b >= 0.0 {
            let stood = at_its_feet(s, foe, i + 1, s.t - b * s.beat);
            goes_home(fx, s, (it.by, foe), i + 1, stood, b);
        }
    }
}

// ---- DO NOT FEED

const CRUST: V3 = [204.0, 128.0, 56.0];
const CRUMB: V3 = [255.0, 230.0, 172.0];
const BUTTER: V3 = [255.0, 186.0, 24.0];

/// When the necks come up along the edges, when their owners set off, and when they are gone again.
const STARE: f64 = -1.35;
const RACE: f64 = -0.62;
const GONE: f64 = 0.85;

/// A slice of toast round `at`, leaning by `roll`, `k` times 66 units wide.
fn toast(fx: &mut Fx, at: P3, roll: f64, turn: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let slice = |k: f64| {
        [
            (-26.0, -26.0),
            (26.0, -26.0),
            (27.0, 8.0),
            (33.0, 16.0),
            (30.0, 28.0),
            (16.0, 34.0),
            (0.0, 30.0),
            (-16.0, 34.0),
            (-30.0, 28.0),
            (-33.0, 16.0),
            (-27.0, 8.0),
        ]
        .map(|(x, y)| (k * x, k * y))
    };
    let mut t = Tool::sized(Place::facing(at, roll).turned(turn), k);
    t.slab(&slice(1.05).map(|(x, y)| (x + 4.0, y - 5.0)), mix(CRUST, BEAD, 0.4))
        .slab(&slice(1.0), CRUST)
        .slab(&slice(0.82), CRUMB)
        .flat()
        .slab(
            &[
                (-20.0, 6.0),
                (-24.0, 16.0),
                (-20.0, 23.0),
                (-10.0, 25.0),
                (2.0, 21.0),
                (-12.0, 16.0),
            ],
            mix(CRUMB, WHITE, 0.6),
        )
        .flat();
    // a pat of butter, and it runs
    t.slab(
        &[
            (-15.0, -4.0),
            (-8.0, 7.0),
            (6.0, 11.0),
            (17.0, 3.0),
            (15.0, -9.0),
            (8.0, -19.0),
            (4.0, -11.0),
            (-7.0, -13.0),
        ],
        BUTTER,
    )
    .flat()
    .slab(
        &[(-9.0, -3.0), (-5.0, 6.0), (4.0, 8.0), (-2.0, 0.0)],
        mix(BUTTER, WHITE, 0.6),
    )
    .flat();
    fx.tool(t);
}

/// Where the bread is on top of its ball.
fn on_top(s: &Scene, who: usize) -> P3 {
    let (x, y, h) = s.mid(who);
    (x, y + 14.0, h + 60.0)
}

/// A neck, `tall` units of it, that has come up behind the edge of the stage at `at`, and stares at `to`. It comes out of the dark,
/// or, at the back, from behind the boards: `cut` off there.
fn neck(fx: &mut Fx, at: P3, to: (f64, f64), tall: f64, cut: bool, b: f64) {
    if tall < 4.0 {
        return;
    }
    let side = if to.0 < at.0 { -1.0 } else { 1.0 };
    let mut t = Tool::new(Place::facing(at, 0.0));
    let sways = 3.0 * wave(0.5 * b);
    let far = (to.1 - at.1).clamp(-120.0, 120.0) / 120.0;
    if cut {
        let edge = [
            (-15.0, 0.0),
            (15.0, 0.0),
            (side * 3.0 + sways + 10.0, tall),
            (side * 3.0 + sways - 10.0, tall),
        ];
        t.slab(&edge, FEATHERS);
        t.slab(
            &[(-15.0, 0.0), (15.0, 0.0), (14.0, 9.0), (-14.0, 9.0)],
            [112.0, 96.0, 140.0],
        )
        .flat();
    } else {
        let line = [
            (-side * 6.0, -26.0),
            (-side * 12.0 + sways, 0.45 * tall),
            (side * 3.0 + sways, tall),
        ];
        t.taper(&line, 15.0, 9.5, FEATHERS);
        t.rod((-side * 6.0, -28.0), (-side * 9.0, -8.0), 16.0, [122.0, 106.0, 150.0])
            .flat();
        t.rod((-side * 6.0, -32.0), (-side * 7.0, -20.0), 16.5, [44.0, 32.0, 62.0])
            .flat();
    }
    let look = Look {
        side,
        tip: -0.45 * far,
        beak: 0.0,
        at_us: 0.0,
    };
    head(&mut t, (side * 5.0 + sways, tall + 6.0), look, 0.86);
    fx.tool(t);
}

fn trampled(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(geese) = p.told("geese") else {
        return Body::SAME;
    };
    if geese.who.first() == Some(&who) {
        let flop = hop(b, -2.03, -1.7);
        // under all of them, and there it is again
        let under = there(b, -0.02, GONE - 0.1, 0.1);
        let shakes = wave(5.0 * b) * under;
        return Body {
            by: (6.0 * shakes, 0.0, 0.0),
            squash: (
                1.0 + 0.16 * flop + 0.3 * under + 0.06 * shakes,
                1.0 - 0.16 * flop - 0.42 * under - 0.08 * shakes,
            ),
            roll: 9.0 * shakes + 10.0 * wave(1.5 * b) * there(b, GONE, GONE + 1.0, 0.2),
            bar: 1.0 - under,
            ..Body::SAME
        };
    }
    if geese.who.contains(&who) {
        let flat = 1.0 - spring(seg(b, 0.3, 0.9));
        let k = if b < 0.0 { ei(seg(b, -0.08, 0.0)) } else { flat };
        return Body {
            squash: (1.0 + 0.4 * k, 1.0 - 0.55 * k),
            roll: 8.0 * wave(1.5 * b) * there(b, 0.7, 1.6, 0.2),
            ..Body::SAME
        };
    }
    Body::SAME
}

fn do_not_feed(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(geese) = p.told("geese") else { return };
    let (Some(&foe), Some(&q)) = (geese.who.first(), geese.sq.first()) else {
        return;
    };
    let (at, seed) = (s.at(q), u64::from(p.sn));
    let mut goose = Goose::of(s, p, b, at);
    for step in &p.steps {
        fx.dust(s.at(step.1), 44.0, seg(b, step.0.1, step.0.1 + 0.6), seed);
    }
    let rest = goose.head;
    let side = goose.look.side;
    // she throws the bread with a swing of her neck
    let swing = there(b, -3.75, -3.0, 0.3) - hop(b, -3.05, -2.5);
    goose.head = (
        rest.0 - side * 40.0 * swing,
        rest.1 + 8.0 * swing - 24.0 * hop(b, -3.05, -2.5),
    );
    goose.look.tip = 0.5 * swing.max(0.0) - 0.3 * hop(b, -3.05, -2.5);
    goose.look.beak = 0.3 * there(b, -3.75, -2.6, 0.1) + 0.7 * hop(b, -3.0, -2.5) + 0.9 * hop(b, -0.9, -0.5);
    // (and minds her own business)
    let innocent = there(b, -2.0, -0.95, 0.12);
    if innocent > 0.5 {
        goose.look.side = -side;
        goose.look.tip = 0.35;
    }
    goose.draw(fx);
    let held = goose.spot(goose.tip());
    let hits = on_top(s, foe);
    if b < -3.0 {
        // (not while she storms at somebody)
        let k = if came_storming(p).is_some_and(|c| b < c.2) {
            0.0
        } else {
            0.85
        };
        toast(
            fx,
            (held.0, held.1 + 4.0, held.2),
            0.3 * swing,
            0.0,
            k * spring(seg(b, -3.9, -3.5)),
        );
    } else if b < -2.0 {
        let fly = Throw::new(held, hits, 130.0).in_view(s, 36.0);
        let u = seg(b, -3.0, -2.0);
        toast(fx, fly.at(u), -side * 0.6 * dmath::TAU * u, 0.5 * wave(u), 0.95);
    } else if b < 0.12 {
        let flop = spring(seg(b, -2.0, -1.6));
        toast(fx, hits, 0.16 * side + 0.05 * wave(b), 0.0, lerp(1.2, 0.95, flop));
        if after(b, -2.0, 0.6).is_some() {
            fx.chips(hits, None, (b + 2.0) * s.beat, 0.5, 7, 190.0, CRUST, seed);
        }
    } else if b < 1.0 {
        // torn to crumbs
        fx.chips(up(at, 70.0), None, (b - 0.12) * s.beat, 0.6, 12, 260.0, CRUMB, seed + 1);
    }
    // necks all round the stage
    let (wide, front) = (s.geo.side(), s.geo.front());
    let (cols, rows) = (
        (wide / Geo::SQ).round() as i32,
        (s.geo.depth() / Geo::SQ).round() as i32,
    );
    let k = |far: f64| {
        spring(seg(b, STARE + 0.0009 * far, STARE + 0.4 + 0.0009 * far)) * (1.0 - ei(seg(b, RACE, RACE + 0.2)))
    };
    if (STARE..RACE + 0.2).contains(&b) {
        for r in 0..rows {
            let y = Geo::SQ * (f64::from(r) + 0.5);
            let tall = 74.0 * k((y - at.1).abs());
            if (y - at.1).abs() < 330.0 {
                neck(fx, (-20.0, y, 0.0), at, tall, false, b);
                neck(fx, (wide + 20.0, y, 0.0), at, tall, false, b + 0.4);
            }
        }
        for c in 0..cols {
            let x = Geo::SQ * (f64::from(c) + 0.5);
            let tall = 74.0 * k((x - at.0).abs());
            if (x - at.0).abs() < 330.0 {
                // (there is less room for them at the back, under the name of the move)
                neck(fx, (x, -4.0, 0.0), at, 0.36 * tall, true, b + 0.7);
                neck(fx, (x, front + 26.0, -26.0), at, tall, false, b + 0.2);
            }
        }
    }
    // four files of geese along its row and its column, into one heap
    let files = [
        ((-70.0, at.1), at.0 + 70.0),
        ((wide + 70.0, at.1), wide + 70.0 - at.0),
        ((at.0, 4.0), at.1 - 4.0),
        ((at.0, front + 70.0), front + 70.0 - at.1),
    ];
    if (RACE..0.0).contains(&b) {
        for (f, &(from, far)) in files.iter().enumerate() {
            let way = angle(from, at);
            for i in 0..4 {
                let late = 74.0 * f64::from(i);
                let u = seg(b, RACE, 0.0);
                let gone = (far + 230.0) * u * (0.45 + 0.55 * u) - late - 10.0;
                if gone <= 0.0 {
                    continue;
                }
                let spot = polar(from, way, gone.min(far - 34.0));
                let grows = seg(gone, 0.0, 40.0);
                let run = (4.0 * b + 0.3 * f64::from(i), 1.0);
                let flap = (0.75, wave(5.0 * b + 0.27 * f64::from(i) + 0.2 * f as f64));
                bird(up(spot, 0.0), way, 1.05 * grows, run, flap, up(at, 60.0), b).draw(fx);
                if i == 0 {
                    fx.dust(spot, 60.0, (3.0 * u).rem_euclid(1.0), seed + f as u64);
                }
            }
        }
    }
    if (0.0..GONE + 0.35).contains(&b) {
        let off = eo(seg(b, GONE - 0.15, GONE + 0.35));
        for i in 0..13u32 {
            let d = |k: u64| dice(p.sn, 300 + 5 * u64::from(i) + k);
            let (r, h) = match i {
                0..=7 => (58.0, 0.0),
                8..=11 => (30.0, 34.0),
                _ => (0.0, 66.0),
            };
            let n = if i < 8 { 8.0 } else { 4.0 };
            let a = f64::from(i) * dmath::TAU / n + 0.3 * d(0);
            let spot = polar(at, a, r + 300.0 * off);
            let hops = 13.0 * hop((3.0 * b + d(1)).rem_euclid(1.0), 0.0, 0.6);
            let fly = h + hops + 150.0 * off;
            let way = a + if off > 0.0 { 0.0 } else { dmath::PI };
            let mut one = bird(
                (spot.0, spot.1, fly),
                way,
                1.0 * (1.0 - 0.6 * off) * (1.0 - seg(off, 0.75, 1.0)),
                (6.0 * b + d(2), 1.0),
                (0.85, wave(4.0 * b + d(3))),
                up(at, 40.0),
                b,
            );
            one.leaning(0.0, 0.5 * bump((3.0 * b + d(1)).rem_euclid(1.0)) * (1.0 - off));
            one.draw(fx);
        }
    }
    if let Some(u) = after(b, 0.0, 1.0) {
        fx.blow(up(at, 60.0), None, WHITE, 2.4, u * s.beat, seed + 3);
        fx.shock(at, 230.0, seg(b, 0.0, 0.6), WHITE);
        for (i, &v) in geese.who.iter().skip(1).enumerate() {
            fx.blow(up(s.foot(v), 40.0), None, WHITE, 1.0, u * s.beat, seed + 11 + i as u64);
            feathers(fx, up(s.foot(v), 40.0), seg(b, 0.0, 1.2), 4, 80.0, p.sn + 21 + i as u32);
        }
    }
    feathers(fx, up(at, 70.0), seg(b, 0.02, 1.7), 14, 190.0, p.sn + 3);
    // one is back for the last crumb
    if (0.95..2.6).contains(&b) {
        let crumb = (at.0 + 40.0 * if at.0 > 0.5 * wide { -1.0 } else { 1.0 }, at.1 + 34.0);
        let away = if crumb.0 < 0.5 * wide { -60.0 } else { wide + 60.0 };
        let (comes, goes) = (eo(seg(b, 0.95, 1.55)), ei(seg(b, 1.95, 2.6)));
        let from = (away, crumb.1 + 20.0);
        let beside = (crumb.0 + if away < 0.0 { -34.0 } else { 34.0 }, crumb.1);
        let spot = if b < 1.75 {
            along(from, beside, comes)
        } else {
            along(beside, from, goes)
        };
        let way = angle(from, beside) + if b < 1.95 { 0.0 } else { dmath::PI };
        let dry = fx.over_boards(spot);
        let runs = f64::from(u8::from(!dry || !(1.55..1.95).contains(&b)));
        let h = if dry { 0.0 } else { 14.0 };
        let mut one = gosling(before_all(up(spot, h)), way, 1.15, (4.0 * b, runs), up(crumb, 0.0), b);
        one.leaning(0.0, 0.7 * hop(b, 1.58, 1.88));
        one.draw(fx);
        if b < 1.75 {
            let mut t = Tool::new(Place::facing(up(crumb, 6.0), 0.3));
            t.slab(
                &[(-10.0, -6.0), (8.0, -8.0), (11.0, 3.0), (2.0, 9.0), (-9.0, 5.0)],
                CRUST,
            )
            .slab(&[(-6.0, -3.0), (5.0, -4.0), (7.0, 2.0), (1.0, 5.0), (-6.0, 3.0)], CRUMB)
            .flat();
            fx.tool(t);
        }
    }
}

// ---- MINE NOW

/// When her beak shuts on the bar, when she looks at us, when she lets go, and when the piece is in her beak.
const BITES: f64 = -2.0;
const AT_US: (f64, f64) = (-0.95, -0.24);
const LETS_GO: f64 = -0.16;
const CATCHES: f64 = 0.62;

/// The point of somebody's health bar over its ball that is `x` to the right of its middle.
fn bar_end(mid: P3, x: f64) -> P3 {
    Place::facing(behind(mid, -20.0), 0.0).point((x, 57.0))
}

/// How far the enemy hangs on to its end of the bar, 0 to 1.
fn hangs_on(b: f64) -> f64 {
    eo(seg(b, BITES, -1.0)) * f64::from(u8::from(b < LETS_GO))
        + (1.0 - seg(b, LETS_GO, 0.0)) * f64::from(u8::from((LETS_GO..0.0).contains(&b)))
}

fn stretched(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(bite) = p.told("bite") else { return Body::SAME };
    if bite.who.first() != Some(&who) {
        let hit = p.told("snap").is_some_and(|t| t.who.contains(&who));
        let k = if hit { hop(b, -0.06, 0.4) } else { 0.0 };
        return Body {
            squash: (1.0 + 0.2 * k, 1.0 - 0.26 * k),
            ..Body::SAME
        };
    }
    let me = s.foot(p.who);
    let foot = s.foot(who);
    let way = angle(foot, me);
    let (co, si) = (dmath::cos(way), dmath::sin(way));
    // it hangs on to its end, leaning after it, and gets it all back in the face
    let pulls = hangs_on(b);
    let shakes = 2.6 * wave(8.0 * b) * pulls;
    let hit = hop(b, -0.02, 0.7);
    let flat = hop(b, -0.02, 0.26);
    let side = if co.abs() > 0.2 { co.signum() } else { 1.0 };
    Body {
        by: (
            co * (14.0 * pulls - 46.0 * hit) + shakes,
            si * (14.0 * pulls - 30.0 * hit),
            24.0 * pulls + 30.0 * hop(b, 0.0, 0.5),
        ),
        roll: side * (20.0 * pulls - 40.0 * hit) + 10.0 * wave(1.5 * b) * there(b, 0.5, 1.6, 0.25),
        squash: (1.0 - 0.1 * pulls - 0.34 * flat, 1.0 + 0.14 * pulls + 0.22 * flat),
        bar: if (BITES..0.3).contains(&b) { 0.0 } else { 1.0 },
        ..Body::SAME
    }
}

fn mine_now(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(bite), Some(snap)) = (p.told("bite"), p.told("snap")) else {
        return;
    };
    let Some(&foe) = bite.who.first() else { return };
    let (seed, mid) = (u64::from(p.sn), s.mid(foe));
    let mut goose = Goose::of(s, p, b, s.foot(foe));
    let side = goose.look.side;
    // she backs away on her flat feet
    for (i, at) in [-1.7, -1.2, -0.7].into_iter().enumerate() {
        goose.feet[i % 2] += 16.0 * hop(b, at - 0.25, at + 0.2) * f64::from(u8::from(snap.n > 1.0));
    }
    for step in &p.steps {
        fx.dust(s.at(step.1), 44.0, seg(b, step.0.1, step.0.1 + 0.6), seed);
    }
    let rest = goose.head;
    // (when it is pulled, what is left to the enemy is the very end of it, over its middle, and low)
    let on = hangs_on(b);
    let (near, end) = (bar_end(mid, -31.0 * side), bar_end(mid, side * lerp(31.0, 4.0, on)));
    let far = moved(end, (0.0, 0.0, -10.0 * on));
    // (she takes the end on her side)
    let grab = goose.sees(near);
    let reach = (grab.0 - side * 34.0, grab.1 + 7.0);
    let tug = (rest.0 - side * 26.0, rest.1 - 16.0 + 4.0 * wave(4.0 * b));
    (goose.head, goose.look.tip) = if b < BITES {
        let u = eo(seg(b, BITES - 0.45, BITES - 0.06));
        (along(rest, reach, u), -0.1 * u)
    } else if b < LETS_GO {
        (along(reach, tug, eo(seg(b, BITES + 0.05, -1.2))), 0.12)
    } else {
        let caught = hop(b, CATCHES - 0.3, CATCHES + 0.25);
        let u = eo(seg(b, LETS_GO, 0.25));
        (along(tug, (rest.0, rest.1 + 16.0 * caught), u), 0.12 + 0.6 * caught)
    };
    goose.look.beak = 0.9 * there(b, BITES - 0.4, BITES, 0.12) * f64::from(u8::from(b < BITES))
        + 0.18 * f64::from(u8::from((BITES..LETS_GO).contains(&b)))
        + hop(b, LETS_GO, 0.35).max(hop(b, CATCHES - 0.3, CATCHES));
    let looks = (AT_US.0..AT_US.1).contains(&b);
    goose.look.at_us = f64::from(u8::from(looks));
    goose.draw(fx);
    // the bar itself: a rubber band between her beak and the end that hangs on to its ball
    let beak = if looks {
        goose.spot((goose.head.0, goose.head.1 - 13.0))
    } else {
        goose.spot(goose.tip())
    };
    if (BITES..0.3).contains(&b) {
        let long = dist((beak.0, beak.1), (far.0, far.1)).max(60.0);
        let thin = (74.0 / long).sqrt().clamp(0.3, 1.0);
        let back = ei(seg(b, LETS_GO, 0.0));
        let end = between(beak, near, back);
        let whips = 26.0 * wave(3.0 * back) * (1.0 - back);
        let thick = lerp(thin, 1.35, seg(b, LETS_GO, 0.05));
        let (from, to) = if side > 0.0 { (end, far) } else { (far, end) };
        let whole = Bar::of(s, foe, from, to).thick(thick);
        if whips.abs() < 0.3 {
            fx.bar(whole);
        } else {
            // (it whips: two halves that meet over or under the line)
            let middle = moved(between(from, to, 0.5), (0.0, 0.0, whips));
            for (from, to, a) in [(from, middle, 0.0), (middle, to, 0.5)] {
                let cut = |v: f64| (2.0 * (v - a)).clamp(0.0, 1.0);
                fx.bar(Bar {
                    from,
                    to,
                    full: cut(whole.full),
                    white: cut(whole.white),
                    ..whole
                });
            }
        }
    }
    // two screws fly out of it as she bites
    if let Some(u) = after(b, BITES, 1.0) {
        for (i, way) in [-1.0, 1.0].into_iter().enumerate() {
            let from = between(near, far, i as f64);
            let to = (from.0 + way * 74.0, from.1 + 60.0, 5.0);
            let at = Throw::new(from, to, 62.0).in_view(s, 14.0).at(u);
            let mut t = Tool::sized(Place::facing(at, way * 11.0 * u), 1.25 * (1.0 - seg(u, 0.8, 1.0)));
            t.oval((0.0, 9.0), 9.0, 5.5, STEEL)
                .rod((0.0, 6.0), (0.0, -9.0), 3.4, STEEL)
                .metal();
            t.rod((-5.0, 9.0), (5.0, 9.0), 1.4, BEAD).flat();
            fx.tool(t);
        }
        fx.blow(near, None, GOLD, 0.7, u * s.beat, seed);
    }
    // snap
    let foot = s.foot(foe);
    if let Some(u) = after(b, 0.0, 1.0) {
        fx.blow(
            up(foot, 58.0),
            Some(angle(s.foot(p.who), foot)),
            s.bar_color(foe),
            1.3 + 0.28 * snap.n,
            u * s.beat,
            seed,
        );
        fx.shock(foot, 110.0 + 34.0 * snap.n, seg(b, 0.0, 0.6), WHITE);
        for (i, &v) in snap.who.iter().skip(1).enumerate() {
            fx.blow(up(s.foot(v), 60.0), None, WHITE, 1.0, u * s.beat, seed + 5 + i as u64);
        }
        dizzy(fx, s.top(foe), 1.3 * b, there(b, 0.4, 1.7, 0.2), GOLD);
    }
    // a lit piece of it flies off, and she catches it
    if (0.0..CATCHES).contains(&b) {
        let from = up(foot, 96.0);
        let to = goose.spot(goose.tip());
        let fly = Throw::new(from, to, 90.0).in_view(s, 18.0);
        let u = seg(b, 0.0, CATCHES);
        let mut t = Tool::sized(Place::facing(fly.at(u), side * -9.0 * u), 1.0 + 0.4 * bump(u));
        t.slab(&[(-18.0, -8.0), (18.0, -8.0), (18.0, 8.0), (-18.0, 8.0)], BEAD)
            .flat();
        t.slab(
            &[(-15.0, -5.5), (15.0, -5.5), (12.0, 5.5), (-15.0, 5.5)],
            s.bar_color(foe),
        )
        .flat();
        t.slab(
            &[(-15.0, 1.5), (13.0, 1.5), (12.0, 5.5), (-15.0, 5.5)],
            mix(s.bar_color(foe), WHITE, 0.55),
        )
        .flat();
        fx.tool(t);
        fx.trail(&fly.trail(u, 0.3), 16.0, s.bar_color(foe), 0.8);
        fx.glow(fly.at(u), 46.0, s.bar_color(foe), 0.5);
    }
    if let Some(u) = after(b, CATCHES, 0.9) {
        let at = goose.spot(goose.tip());
        for i in 0..5u32 {
            let a = f64::from(i) * dmath::TAU / 5.0;
            let to = polar((at.0, at.1), a, 60.0 * eo(u));
            little_star(
                fx,
                (to.0, to.1, at.2 + 26.0 * u),
                11.0 * (1.0 - u),
                3.0 * u,
                [130.0, 255.0, 150.0],
            );
        }
    }
}

const STEEL: V3 = [196.0, 206.0, 226.0];
