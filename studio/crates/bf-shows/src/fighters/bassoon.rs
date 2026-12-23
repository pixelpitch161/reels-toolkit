//! BASSOON's show ([`Show`]): its four attacks as Bar Fight's page draws them. In Boxing it is the clown of the
//! woodwinds, on tiptoe; here everything it sends comes on tiptoe too, till it is there.
//!
//! - Ordinary, Tiptoe (steps, plain hit): grandmother's footsteps. A note of the page gets up on two legs in striped
//!   stockings and elf shoes and comes over; on every beat the ball turns round to look, and it lies there, just a note.
//!   Then it kicks with a leg longer than all of it, and lies there again as if nothing had been.
//! - LV2, STACCATO (3 shots): staccato is a dot over a note, so a green hole punch comes hopping like a frog and punches
//!   the ball like a ticket. The ball runs out of its holes, then the pressure gets up: round it goes like a lawn
//!   sprinkler, and washes the punch away.
//! - LV3, BOCAL HOOK (freeze): the ball does its act in the spotlight, in a straw hat; the hook from the old variety
//!   theatre sneaks in from the wings and yanks it off, out from under its hat. A little curtain shuts on it till it may
//!   play again.
//! - LOW, MOUNTAIN KING (many shots): the trolls of the mountain come in file and jump on the ball, faster and faster; the
//!   last to come is the King, of whom one sees a foot.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, seg, sin,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SCRAP, SILVER, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(tiptoe).hit(KICK),
    lv2: Act::new(staccato).marks(punched).hit(CLACK),
    lv3: Act::new(bocal_hook).hit(YANK),
    low: Act::new(mountain_king).marks(stamped).hit(JUMP),
    wears: Some(curtained),
};

/// A boot, right on it: the star is small, for the sole is what one is to see.
const KICK: Hit = Hit { star: 0.5, ..Hit::FULL };
/// A steel pin through glass: a clean blow.
const CLACK: Hit = Hit {
    star: 0.0,
    light: 0.3,
    dust: 0.4,
    ..Hit::FULL
};
/// It is caught and pulled, not struck: the hook shuts on it with a jolt.
const YANK: Hit = Hit {
    star: 0.0,
    light: 0.4,
    chips: 0.5,
    dust: 1.0,
    jolt: 0.7,
    ..Hit::FULL
};
/// Small feet, many of them.
const JUMP: Hit = Hit {
    star: 0.0,
    light: 0.3,
    dust: 0.6,
    ..Hit::FULL
};

/// Forest green, as in Boxing; maple; brass; and the black of the page's own notes.
const GREEN: Col = hex(0x2f8f57);
const GREEN_HI: Col = hex(0x7ad39a);
const GREEN_LO: Col = hex(0x17462f);
const MAPLE: Col = hex(0x8a4636);
const BRASS: Col = hex(0xe8bc5c);
const PRINT: Col = hex(0x17121c);

/// The beat a shot lands on, from the one: an eighth, exactly.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    0.5 * (2.0 * (s.age - shot.age) / s.beat).round()
}

// ---- Tiptoe

/// When it dares to run, and how far along its way that takes it: between the beats, for on them the ball looks round.
const RUNS: [(f64, f64, f64); 3] = [(-2.72, -2.08, 0.36), (-1.72, -1.08, 0.72), (-0.72, -0.2, 1.0)];
/// The beats the ball looks round on, the last of them after the kick.
const LOOKS: [f64; 4] = [-3.0, -2.0, -1.0, 1.0];

/// A note of the page that is not only that.
struct Sneak {
    /// Where its head lies when it lies.
    at: P,
    /// How far it has got up on its feet, 0 to 1.
    stands: f64,
    /// Where its feet are in their step, turns.
    step: f64,
    /// How far it leans, radians.
    lean: f64,
    /// Which way it goes, 1 to the right.
    dir: f64,
    k: f64,
}

impl Sneak {
    fn draw(&self, fx: &mut Fx, h: f64) {
        if self.k < 0.04 {
            return;
        }
        let up_by = STANDS * self.stands;
        let mut t = Tool::new(Place::facing(up(self.at, h), self.lean).scaled(self.k * self.dir, self.k));
        for i in 0..2 {
            // (the shoe that is behind is drawn first)
            let turn = TAU * (self.step + 0.5 * f64::from(i));
            let foot = (0.72 * cos(turn) - 0.1, 0.8 * sin(turn).max(0.0));
            if self.stands > 0.12 {
                leg(
                    &mut t,
                    (0.16 - 0.3 * f64::from(i), up_by - 0.35),
                    foot,
                    0.8 + 0.3 * self.stands,
                );
            }
        }
        printed(&mut t, (0.0, up_by), self.dir);
        fx.tool(t);
    }
}

/// How high over the page a note's head is that stands on its legs.
const STANDS: f64 = 2.0;

/// A stockinged leg from the hip `p` to the ankle `q`, its knee the farther out the higher the foot, and its shoe, of the
/// size `k`.
fn leg(t: &mut Tool, p: P, q: P, k: f64) {
    let knee = (0.5 * (p.0 + q.0) + 0.75 * q.1, 0.5 * (p.1 + q.1) + 0.2 * q.1);
    stocking(t, &[p, knee, q], 0.19, 1);
    shoe(t, q, k);
}

/// A white stocking with green rings along `pts`, `r` thick, `n` rings between each two points.
fn stocking(t: &mut Tool, pts: &[P], r: f64, n: u32) {
    t.taper(pts, r, r, WHITE);
    for (p, q) in pts.iter().zip(&pts[1..]) {
        let (a, half) = (angle(*p, *q), 0.22 * dist(*p, *q) / f64::from(n));
        for i in 0..n {
            // (cut straight across: with round ends they would run together into one green leg)
            let mid = along(*p, *q, (f64::from(i) + 0.5) / f64::from(n));
            let c = |on: f64, across: f64| off(mid, a, on * half, across * r);
            t.slab(&[c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)], GREEN)
                .flat();
        }
    }
}

/// An elf's shoe, its heel at `q`: a curled toe with a bell on it.
fn shoe(t: &mut Tool, q: P, k: f64) {
    let p = |x: f64, y: f64| (q.0 + k * x, q.1 + k * y);
    t.slab(
        &[
            p(-0.24, 0.24),
            p(-0.3, -0.14),
            p(0.5, -0.16),
            p(0.86, 0.08),
            p(0.9, 0.36),
            p(0.72, 0.2),
            p(0.46, 0.08),
            p(0.2, 0.26),
        ],
        GREEN,
    )
    .dot(p(0.88, 0.42), 0.13 * k, BRASS);
}

/// A printed note: its head at `c`, its stem up, its flag.
fn printed(t: &mut Tool, c: P, dir: f64) {
    let q = |x: f64, y: f64| (c.0 + x, c.1 + y);
    let head: Vec<P> = (0..14)
        .map(|i| {
            let a = TAU * f64::from(i) / 14.0;
            let (x, y) = (0.76 * cos(a), 0.52 * sin(a));
            q(x * 0.94 - y * 0.34, x * 0.34 + y * 0.94)
        })
        .collect();
    // (its stem stands on the right of the head, whichever way it runs)
    let x = 0.66 * dir;
    t.taper(&[q(x, 0.15), q(x, 2.75)], 0.07, 0.07, PRINT).flat();
    t.slab(
        &[
            q(x, 2.8),
            q(x + 0.55 * dir, 2.0),
            q(x + 0.62 * dir, 1.3),
            q(x + 0.42 * dir, 1.95),
            q(x, 2.25),
        ],
        PRINT,
    )
    .flat();
    t.slab(&head, PRINT)
        .taper(&[q(-0.35, 0.12), q(0.05, 0.3)], 0.06, 0.05, hex(0x5a5266))
        .flat();
}

fn tiptoe(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let start = (s.me.0 + 2.0 * d, s.me.1 + 0.5);
    // its way ends a leg's length before the ball, and that is a long leg
    let stands_off = 1.0 - (2.75 / shot.len.max(2.0)).min(0.6);
    let at = |u: f64| along(start, shot.at(u * stands_off).0, eio(seg(u, 0.0, 0.3)));
    let far = |b: f64| -> f64 {
        let mut from = 0.0;
        let mut sum = 0.0;
        for (b0, b1, to) in RUNS {
            sum += (to - from) * seg(b, b0, b1);
            from = to;
        }
        sum
    };
    let gone = eio(s.on(1.95, 3.45));
    let u = far(s.b) - gone;
    // up between the beats, down on them
    let up_and = |b0: f64, b1: f64| pop(s.on(b0, b0 + 0.14)) * (1.0 - ei(s.on(b1 - 0.1, b1)));
    let wakes = up_and(-3.68, -3.04);
    let runs: f64 = RUNS[..2].iter().map(|&(b0, b1, _)| up_and(b0 - 0.06, b1 + 0.04)).sum();
    let kicks = up_and(-0.8, 0.52);
    let home = up_and(1.8, 3.6);
    let stands = wakes + runs + kicks + home;
    // it looks round first, over one shoulder and the other
    let shy = 0.26 * wakes * sin(TAU * s.on(-3.6, -3.1));
    let windup = 0.42 * eio(s.on(-0.34, -0.1)) * (1.0 - eo(s.on(-0.06, 0.02)));
    let swing = 0.3 * eo(s.on(-0.06, 0.02)) * (1.0 - eio(s.on(0.2, 0.45)));
    let dir = if gone > 0.0 { -d } else { d };
    let p = at(u.max(0.0));
    let bob = 0.12 * stands * sin(TAU * 6.0 * u * 2.0).abs();
    let p = (p.0, p.1 - bob);
    Sneak {
        at: p,
        stands,
        step: if (runs + home) > 0.1 { 6.0 * u } else { 0.08 },
        lean: d * (shy - windup + swing) + 0.12 * dir * (runs + home),
        dir,
        k: pop(s.on(-4.05, -3.85)) * (1.0 - ei(s.on(3.35, 3.6))),
    }
    .draw(fx, if stands > 0.1 { LOW + 0.5 } else { LOW + 0.05 });
    // the leg it kicks with is longer than all of it, and the whole sole lands
    let leg_out = eo(s.on(-0.07, 0.0)) * (1.0 - eio(seg(s.age, 0.14, 0.34)));
    if leg_out > 0.02 {
        let hip = (p.0 + 0.25 * d, p.1 - STANDS + 0.45);
        let a = angle(hip, touch);
        let ankle = along(hip, polar(touch, a, -0.92), leg_out);
        let mut t = Tool::new(Place::page(MID + 1.2));
        stocking(&mut t, &[hip, ankle], 0.22, 4);
        let q = |x: f64, y: f64| off(ankle, a, x, y * d);
        t.slab(
            &[
                q(-0.24, -0.24),
                q(-0.24, 0.26),
                q(0.3, 0.52),
                q(0.88, 0.56),
                q(0.92, -0.1),
                q(0.9, -0.85),
                q(0.62, -1.3),
                q(0.24, -1.26),
                q(0.5, -0.95),
                q(0.42, -0.42),
            ],
            GREEN,
        )
        .taper(&[q(0.82, 0.45), q(0.82, -0.8)], 0.08, 0.08, GREEN_LO)
        .flat()
        .dot(q(0.2, -1.32), 0.17, BRASS);
        fx.tool(t);
    }
    // a toe that was left out in the open is pulled in, when nobody could have seen it
    let tell = pop(s.on(0.56, 0.7)) * (1.0 - eo(s.on(1.32, 1.4)));
    if tell > 0.05 {
        let mut t = Tool::new(Place::facing(up((p.0, p.1 + 0.25), LOW), 0.0).scaled(d, 1.0));
        shoe(&mut t, (0.2 + 0.55 * tell, -0.12), 1.05 * tell);
        fx.tool(t);
    }
    for i in 0..5u64 {
        // little puffs where it ran
        let from = RUNS[(i % 3) as usize].0 + 0.3;
        let u = seg(s.since(from), 0.0, 0.4);
        if u > 0.0 {
            fx.dust(at(far(from)), 0.42, u, s.seed + i);
        }
    }
    let Some(b) = s.blows.first() else { return };
    // the ball looks round on the beat, and there is nothing
    let toward = angle(c, p);
    let mut look = 0.0;
    for at in LOOKS {
        look += eio(s.on(at - 0.16, at - 0.02)) * (1.0 - eio(s.on(at + 0.42, at + 0.62)));
        let starts = s.since(at - 0.04);
        let a = fade(starts, 0.42);
        if a > 0.0 && !b.popped {
            let mut pen = fx.paper();
            for i in -1..=1 {
                let an = toward + 0.42 * f64::from(i);
                pen.line(
                    polar(c, an, 1.95),
                    polar(c, an, 1.95 + 0.75 * eo(seg(starts, 0.0, 0.1))),
                    0.2,
                    INK,
                    0.9 * a,
                );
            }
        }
    }
    let side = if cos(toward) < 0.0 { 1.0 } else { -1.0 };
    let spin = if s.age > 0.0 {
        720.0 * d * eo(seg(s.age, 0.0, 0.62))
    } else {
        0.0
    };
    fx.pose(
        b.ball,
        Pose {
            off: polar((0.0, 0.0), toward, 0.24 * look),
            roll: spin + side * 16.0 * look + 6.0 * ring(s.age - 0.6, 3.0, 0.5),
            ..Pose::REST
        },
    );
}

// ---- STACCATO

/// The hole punch: green enamel, a jaw, two bolts for eyes, and legs like a frog's.
struct Punch {
    /// Where its pin stands, on the page.
    pin: P,
    dir: f64,
    /// How far its jaw is open, 0 to 1.
    open: f64,
    /// How far it crouches, and how far its legs are stretched behind it in a leap, 0 to 1.
    squat: f64,
    leaps: f64,
    k: f64,
}

/// How far behind its pin the punch's hinge is.
const HINGE: f64 = 2.55;

impl Punch {
    fn draw(&self, fx: &mut Fx, h: f64) {
        if self.k < 0.04 {
            return;
        }
        let place = Place::facing(up(self.pin, h), -0.3 * self.leaps * self.dir)
            .scaled(self.k * self.dir, self.k * (1.0 - 0.2 * self.squat));
        let mut t = Tool::new(place);
        // the hind leg that is farther off, the foot it stands on, the body, its jaw, the nearer leg
        self.leg(&mut t, (0.25, 0.12), GREEN_LO);
        t.slab(
            &[
                (-3.1, -0.45),
                (-3.1, -0.05),
                (0.55, -0.05),
                (0.75, -0.25),
                (0.55, -0.45),
            ],
            GREEN_LO,
        )
        .metal();
        t.dot((0.0, -0.1), 0.24, INK).flat();
        t.slab(
            &[(-3.0, -0.05), (-3.05, 0.75), (-2.3, 1.05), (-1.5, 0.6), (-1.1, -0.05)],
            GREEN,
        )
        .metal();
        let (cs, sn) = (cos(0.62 * self.open), sin(0.62 * self.open));
        let q = |x: f64, y: f64| {
            (
                -HINGE + (x + HINGE) * cs - (y - 0.55) * sn,
                0.55 + (x + HINGE) * sn + (y - 0.55) * cs,
            )
        };
        t.rod(q(0.0, 0.5), q(0.0, -0.28 + 0.1 * self.open), 0.15, SILVER)
            .metal();
        t.slab(
            &[
                q(-2.9, 0.4),
                q(-2.7, 1.15),
                q(-1.6, 1.3),
                q(0.3, 1.0),
                q(0.7, 0.7),
                q(0.45, 0.42),
                q(-1.6, 0.45),
            ],
            GREEN,
        )
        .metal();
        t.taper(&[q(-2.3, 1.05), q(0.1, 0.86)], 0.06, 0.05, GREEN_HI).flat();
        // its eyes are two bolts, that look where it bites
        for (x, y) in [(-1.75, 1.55), (-1.2, 1.5)] {
            t.dot(q(x, y), 0.36, BRASS)
                .dot(q(x + 0.03, y), 0.25, WHITE)
                .flat()
                .dot(q(x + 0.13, y - 0.03), 0.12, INK)
                .flat();
        }
        t.dot(q(-HINGE, 0.55), 0.2, BRASS).metal();
        self.leg(&mut t, (0.0, 0.0), GREEN);
        fx.tool(t);
    }

    /// One of its hind legs: folded under it, or long behind it.
    fn leg(&self, t: &mut Tool, by: P, col: Col) {
        let u = self.leaps;
        let hip = (-2.6 + by.0, 0.1 + by.1);
        let knee = (lerp(-3.5, -3.5, u) + by.0, lerp(0.75, -0.35, u) + by.1);
        let foot = (lerp(-3.0, -4.6, u) + by.0, lerp(-0.45, -0.75, u) + by.1);
        t.taper(&[hip, knee], 0.26, 0.2, col)
            .taper(&[knee, foot], 0.18, 0.13, col);
        let a = lerp(0.0, -2.7, u);
        let toe = |an: f64, l: f64| (foot.0 + l * cos(a + an), foot.1 + l * sin(a + an));
        t.slab(
            &[
                toe(PI, 0.12),
                toe(0.5, 0.55),
                toe(0.25, 0.3),
                toe(0.0, 0.65),
                toe(-0.25, 0.3),
                toe(-0.5, 0.55),
            ],
            col,
        );
    }
}

/// Where on the ball the bite `i` goes in: before it, then on its far side, then lower down before it: the punch stands
/// beside the ball each time, not on it.
fn bite_at(way: f64, i: usize) -> f64 {
    way + PI + [0.45, PI - 0.25, -0.8][i % 3]
}

fn staccato(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let rim = |i: usize| polar(c, bite_at(way, i), 0.86);
    // every place it stands on, and from which beat
    let mut stops: Vec<(f64, P, f64)> = vec![(-4.0, (s.me.0 + 4.0 * d, s.me.1 + 0.4), d)];
    for (i, b) in [-3.0, -2.0, -1.0].into_iter().enumerate() {
        let p = shot.at(0.26 + 0.24 * i as f64).0;
        stops.push((b, (p.0 + 0.6 * d, p.1), d));
    }
    let bites: Vec<f64> = s.shots.iter().map(|sh| lands(s, sh)).collect();
    for (i, &b) in bites.iter().enumerate() {
        // it bites from whichever side of the ball it stands on
        let faces = if i % 3 == 1 { -d } else { d };
        stops.push((b, rim(i), faces));
    }
    let last = bites.last().copied().unwrap_or(0.0);
    let away = (
        s.me.0 - 5.0 * d,
        if c.1 > 0.5 * s.page.1 { -4.0 } else { s.page.1 + 4.0 },
    );
    // (the ball's own water washes it off, backwards)
    stops.push((
        last + 1.3,
        along(c, away, 0.4),
        if bites.len() % 3 == 2 { -d } else { d },
    ));
    stops.push((last + 2.0, away, -d));
    let now = stops.iter().rposition(|x| x.0 <= s.b).unwrap_or(0);
    let (b0, p0, f0) = stops[now];
    let (mut pin, mut high, mut leaps, mut squat, mut dir) = (p0, 0.0, 0.0, 0.0, f0);
    squat += 0.9 * ring(s.since(b0), 3.0, 0.3).abs();
    if let Some(&(b1, p1, f1)) = stops.get(now + 1) {
        // a leap takes half a beat at most, and lands on its beat
        let from = b1 - 0.52_f64.min(b1 - b0);
        squat += eio(seg(s.b, from - 0.22, from)) * (1.0 - seg(s.b, from, from + 0.08));
        let u = seg(s.b, from, b1);
        if u > 0.0 {
            pin = along(p0, p1, u);
            high = 2.6 * bump(u);
            leaps = bump(u);
            dir = if u > 0.45 { f1 } else { f0 };
        }
    }
    let is_bite = now >= 4 && now - 4 < bites.len();
    let since = s.since(b0);
    // the jaw: wide open in the air, shut with a clack as it lands, and it chews on what it has
    let open = if is_bite || (1..4).contains(&now) {
        let opens = eio(seg(since, 0.22, 0.42));
        (0.12 + 0.88 * opens) * eo(seg(since, 0.05, 0.4)).max(0.12)
    } else {
        0.7 + 0.3 * sin(9.0 * s.t)
    };
    let shake = if is_bite {
        0.1 * fade(since, 0.32) * sin(70.0 * s.t)
    } else {
        0.0
    };
    let burps = pop(s.on(last + 0.42, last + 0.5)) * (1.0 - s.on(last + 1.3, last + 1.4));
    Punch {
        pin: (pin.0 + shake, pin.1),
        dir,
        open: if s.b < -3.85 { 0.3 } else { open.max(burps) },
        squat: squat.min(1.0),
        leaps,
        k: 0.82 * pop(s.on(-4.05, -3.8)),
    }
    .draw(fx, if high > 0.05 { MID + 0.5 + high } else { MID + 0.2 });
    // dots flutter from it at every clack, of the page and then of the ball; and a burp of them
    let glass = s.blows.first().map_or(SCRAP, |b| b.glass);
    let clacks = [-3.0, -2.0, -1.0].into_iter().chain(bites.iter().copied());
    for (i, b) in clacks.enumerate() {
        let from = stops[i + 1].1;
        dots(
            fx,
            from,
            s.since(b),
            3,
            if i < 3 { SCRAP } else { glass },
            s.seed + 9 * i as u64,
        );
    }
    dots(
        fx,
        (pin.0 + 0.8 * dir, pin.1 - 0.8),
        s.since(last + 0.45),
        7,
        glass,
        s.seed + 99,
    );
    // the ball: a hole for every bite, and it runs out of them; then the pressure sets it going like a lawn sprinkler
    let ticks = (TICKS * (s.b.min(SHUT) - last - 0.6)).max(0.0);
    let turned = 0.5 * d * (ticks.floor() + pop(seg(ticks.fract(), 0.0, 0.5)));
    let presses = 0.36 + 0.64 * eo(s.on(last + 0.55, last + 0.75));
    let runs = presses * (1.0 - eio(s.on(SHUT, SHUT + 0.25)));
    for (i, b) in s.blows.iter().enumerate() {
        let gone = s.blows.iter().any(|x| x.popped && x.ball == b.ball && x.landed());
        if !b.landed() || gone || dist(b.at, c) > 0.5 {
            continue;
        }
        let k = pop(seg(b.age, 0.0, 0.07)) * (1.0 - ei(s.on(3.7, 3.95)));
        let shakes = 0.14 * fade(b.age, 0.32) * sin(70.0 * s.t);
        let out = bite_at(way, i) + turned;
        let p = polar((c.0 + shakes, c.1), out, 0.86);
        squirt(fx, p, out, runs * eo(seg(b.age, 0.24, 0.45)), s.t + i as f64, b.glass);
        // (a hole in glass: the dark through it, and light on the lower edge of the cut; a white rim all round it would
        // make an eye of it)
        let mut t = Tool::new(Place::page(MID + 0.12));
        t.oval((p.0 + 0.05, p.1 + 0.07), 0.33 * k, 0.33 * k, mix(b.glass, WHITE, 0.6))
            .flat()
            .oval(p, 0.31 * k, 0.31 * k, PRINT)
            .flat();
        fx.tool(t);
        fx.pose(
            b.ball,
            Pose {
                off: (shakes, 0.4 * shakes),
                squash: 0.22 * bump(seg(b.age, 0.0, 0.2)),
                way: bite_at(way, i),
                roll: if i == 0 { turned.to_degrees() } else { 0.0 },
                ..Pose::REST
            },
        );
    }
}

/// How many times a beat the sprinkler jerks on, and the beat its water is turned off.
const TICKS: f64 = 4.0;
const SHUT: f64 = 3.65;

/// What runs out of a hole at `from` the way `way`: a thin bow of the ball's own drink `col`, `k` of its whole reach,
/// that falls toward the foot of the picture as the drink in the glass does.
fn squirt(fx: &mut Fx, from: P, way: f64, k: f64, t: f64, col: Col) {
    if k < 0.05 {
        return;
    }
    let at = |u: f64| {
        let p = polar(from, way, 1.95 * k * u);
        (p.0 + 0.05 * sin(26.0 * t - 9.0 * u), p.1 + 0.9 * k * u * u)
    };
    let pts: Vec<(P, f64)> = (0..=9)
        .map(|i| f64::from(i) / 9.0)
        .map(|u| (at(u), 0.19 - 0.07 * u))
        .collect();
    fx.pipe(MID + 0.06, &pts, mix(col, INK, 0.1), 0.25);
    // drops fly on ahead of it
    let mut drops = Tool::new(Place::page(MID + 0.06));
    for i in 0..3 {
        let u = (2.6 * t + f64::from(i) / 3.0).fract();
        drops.dot(at(1.03 + 0.32 * u), 0.12 * (1.0 - u), col);
    }
    fx.tool(drops);
}

/// `n` round scraps of the colour `col` that a punch has let fall at `p` `age` seconds ago.
fn dots(fx: &mut Fx, p: P, age: f64, n: u64, col: Col, seed: u64) {
    if !(0.0..1.5).contains(&age) {
        return;
    }
    for i in 0..n {
        let a = TAU * rnd(seed, i);
        let far = (0.7 + 1.5 * rnd(seed, 20 + i)) * eo(seg(age, 0.0, 0.6));
        let h = 2.0 * (0.6 + 0.6 * rnd(seed, 30 + i)) * bump(seg(age, 0.0, 0.75));
        let tilt = lerp(cos(11.0 * age + i as f64).abs().max(0.2), 1.0, seg(age, 0.6, 0.75));
        let k = 1.0 - ei(seg(age, 1.2, 1.5));
        let mut t = Tool::new(Place::facing(up(polar(p, a, far), LOW + 0.05 + h), a).scaled(k, k * tilt));
        t.oval((0.0, 0.0), 0.26, 0.26, col);
        fx.tool(t);
    }
}

/// What stays of it: three clean round holes in the page, a staccato written with a punch.
fn punched(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    for (i, shot) in s.shots.iter().enumerate() {
        let u = s.since(lands(s, shot));
        if u < 0.0 {
            continue;
        }
        // (beside the ball's mat, not under it)
        let p = polar(c, bite_at(way, i), 2.2);
        fx.paper()
            .disc((p.0 - 0.03, p.1 - 0.05), 0.47, hex(0xfff6dc), 0.95)
            .disc(p, 0.4, hex(0x24140f), 1.0)
            .disc((p.0 + 0.05, p.1 + 0.07), 0.33, hex(0x3d261c), 1.0);
    }
}

// ---- BOCAL HOOK

/// How far off the ball is pulled, balls.
const PULLED: f64 = 3.2;

fn bocal_hook(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let c = s.blows.first().map_or(s.to, |b| b.at);
    // the house lights go down, the spotlight finds it, and it does its act
    let house = eio(s.on(-3.9, -2.9)) * (1.0 - eio(s.on(0.6, 1.8)));
    fx.dim(0.55 * house);
    let lamp = pop(s.on(-3.4, -3.1)) * (1.0 - eio(s.on(0.55, 0.9)));
    if lamp > 0.02 {
        fx.light()
            .disc(c, 2.9 * lamp, hex(0xfff3c4), 0.5)
            .disc(c, 2.6 * lamp, hex(0xfffbe6), 0.5);
    }
    let sway = s.on(-3.7, -3.4) * (1.0 - s.on(-0.35, -0.15));
    let beat = (s.b + 4.0) * PI;
    let dance = (0.42 * sway * sin(beat), -0.32 * sway * sin(2.0 * beat).abs());
    // pulled off, and back on the hook's straight end: go on, get out there
    let pull = PULLED * (eo(seg(s.age, 0.02, 0.2)) - eio(s.on(1.0, 1.55)));
    let pull = pull + 0.18 * ring(s.since(1.5), 3.0, 0.4);
    let who = s.blows.first().filter(|b| !b.popped || !b.landed());
    if let Some(b) = who {
        let bow = 0.5 * bump(s.on(-0.9, -0.3));
        fx.pose(
            b.ball,
            Pose {
                off: (dance.0 + d * pull, dance.1),
                lift: 0.5 * sway * sin(2.0 * beat).abs(),
                roll: 17.0 * sway * sin(beat) + 40.0 * d * bow + 360.0 * d * eo(s.on(1.0, 1.9)),
                squash: 0.28 * bump(seg(s.age, 0.0, 0.25)),
                way: 0.0,
                ..Pose::REST
            },
        );
    }
    // its straw hat: it dances along; when the ball is gone it hangs in the air for a moment, before it falls; and it
    // is on again, all askew, when the ball is back
    let on_head = (c.0, c.1 - 0.92);
    let on_mat = (c.0, c.1 + 0.35);
    let there = who.is_some();
    let falls = ei(s.on(HANGS, HANGS + 0.22));
    let hops = if there { s.on(1.42, 1.62) } else { 0.0 };
    let at = along(along(on_head, on_mat, falls), on_head, eio(hops));
    // (a later blow of the bar may pop the ball that is back: then it lies on the empty mat)
    let gone = (s.blows.iter()).find(|b| b.popped && b.landed() && who.is_some_and(|w| w.ball == b.ball));
    let at = along(at, on_mat, gone.map_or(0.0, |b| ei(seg(b.age, 0.12, 0.35))));
    let wobbles = 0.3 * ring(s.since(HANGS + 0.22), 5.0, 0.4) * (1.0 - hops);
    let tips = 0.5 * bump(s.on(-0.9, -0.3)) + 0.3 * sway * sin(beat);
    let worn = pop(s.on(-3.95, -3.75));
    boater(
        fx,
        up(
            (at.0 + dance.0, at.1 + dance.1 - 0.9 * bump(hops) - 0.35 * tips.abs()),
            MID + 0.2,
        ),
        d * (0.12 + 0.6 * tips) + wobbles + 0.3 * d * hops,
        worn,
    );
    // the hook: from the wings on tiptoe, a bit further on every beat; still when it might be seen
    let wings = if d > 0.0 { s.page.0 + 1.5 } else { -1.5 };
    let out = (wings - c.0) * d;
    let sneaks = eio(s.on(-3.3, -2.9)) * 0.3
        + eio(s.on(-2.3, -1.9)) * 0.3
        + eio(s.on(-1.3, -0.9)) * 0.22
        + eio(s.on(-0.5, -0.12)) * 0.18;
    let leaves = eio(s.on(1.55, 2.2));
    let reach = out * (1.0 - sneaks) + out * leaves;
    let over = 0.85 * (1.0 - eio(s.on(-0.5, -0.1))) + 0.85 * eio(s.on(0.55, 0.8));
    let sniff = 0.1 * sin(5.0 * s.t) * (1.0 - s.on(-0.6, -0.4));
    let at = (c.0 + d * (pull.max(0.0) * (1.0 - leaves) + reach), c.1 - 2.1 * over);
    if s.b > -3.4 && leaves < 1.0 {
        crook(fx, at, d, sniff, out + 4.0);
    }
    // it drags the ball's heels over the page
    if s.age > 0.0 {
        let a = 0.55 * (1.0 - s.on(2.6, 3.6));
        let on = PULLED * eo(seg(s.age, 0.02, 0.2));
        for y in [-0.45, 0.45] {
            fx.paper()
                .line((c.0, c.1 + y), (c.0 + d * on, c.1 + y), 0.16, hex(0x4a3222), a);
        }
    }
}

/// The beat the hat finds out that there is no head under it.
const HANGS: f64 = 0.55;

/// A straw hat with a green ribbon, its brim's middle at `at`.
fn boater(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let straw = hex(0xf4dc92);
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.oval((0.0, 0.0), 1.02, 0.24, straw)
        .slab(&[(-0.6, 0.04), (-0.56, 0.62), (0.56, 0.62), (0.6, 0.04)], straw)
        .slab(&[(-0.6, 0.06), (-0.59, 0.32), (0.59, 0.32), (0.6, 0.06)], GREEN)
        .flat();
    fx.tool(t);
}

/// The hook: maple with brass rings, its curl round the place `c` from behind, its shaft away to the side `d`.
fn crook(fx: &mut Fx, c: P, d: f64, roll: f64, long: f64) {
    let q = |x: f64, y: f64| off(c, roll, d * x, y);
    // the curl goes round the far half of the ball, from over it to under it, and its shaft leaves from there
    let mut pts: Vec<P> = (0..=12)
        .map(|i| {
            let a = -1.15 - (PI - 0.2) * f64::from(i) / 12.0;
            q(1.42 * cos(a), 1.42 * sin(a))
        })
        .collect();
    let end = pts[pts.len() - 1];
    pts.push(along(end, q(1.6, 1.36), 0.6));
    pts.push(q(long, 1.2));
    let mut t = Tool::new(Place::page(MID + 0.4));
    t.taper(&pts, 0.27, 0.3, MAPLE);
    let light: Vec<P> = pts.iter().map(|&(x, y)| (x - 0.05, y - 0.09)).collect();
    t.taper(&light, 0.06, 0.07, hex(0xd08a68)).flat();
    t.dot(pts[0], 0.36, BRASS).metal();
    for x in [2.2, 2.6] {
        t.taper(&[q(x, 0.98), q(x, 1.62)], 0.12, 0.12, BRASS).metal();
    }
    fx.tool(t);
}

/// Whose act was cut: a little stage curtain is shut on it, and it looks out through the gap, till it may play again.
fn curtained(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let ends = w.ended.unwrap_or(0.0);
    // (the hook has to bring it back first)
    let from = 1.75 * w.beat;
    let k = pop(seg(w.age, from, from + 0.2)) * (1.0 - ei(seg(ends, 0.35, 0.6)));
    if k < 0.04 {
        return;
    }
    let shuts = eo(seg(w.age, from + 0.15, from + 0.5)) * (1.0 - eo(seg(ends, 0.0, 0.35)));
    let peeps = 0.5 + 0.5 * sin(TAU * 0.25 * w.t / w.beat + w.ball as f64);
    let gap = lerp(1.45, 0.62 + 0.1 * peeps, shuts);
    let top = up(w.at, MID + 0.25);
    let mut t = Tool::new(Place::facing(top, 0.0).scaled(k, k));
    for side in [-1.0, 1.0] {
        // a drape hangs in folds from its rail, gathered at its foot
        let x = |u: f64| side * lerp(gap, 1.72, u);
        let mut edge = vec![(x(0.0), 1.42), (x(1.0), 1.42)];
        edge.extend((0..=6).rev().map(|i| {
            let u = f64::from(i) / 6.0;
            (
                x(u),
                -1.3 - 0.1 * f64::from(i % 2) + 0.03 * sin(3.0 * w.t + f64::from(i)),
            )
        }));
        t.slab(&edge, GREEN);
        for i in 1..4 {
            let u = f64::from(i) / 4.0;
            t.taper(&[(x(u), 1.35), (x(u) + 0.02 * side, -1.25)], 0.05, 0.09, GREEN_LO)
                .flat();
            t.taper(&[(x(u) + 0.1, 1.35), (x(u) + 0.12, -1.2)], 0.03, 0.05, GREEN_HI)
                .flat();
        }
    }
    // the pelmet, its gold fringe, and the rail
    let mut pelmet = vec![(-1.85, 1.85), (1.85, 1.85)];
    pelmet.extend((0..=12).map(|i| {
        let u = f64::from(i) / 12.0;
        (lerp(1.85, -1.85, u), 1.28 - 0.2 * sin(PI * 4.0 * u).abs())
    }));
    t.slab(&pelmet, GREEN);
    let fringe: Vec<P> = (0..=24)
        .map(|i| {
            let u = f64::from(i) / 24.0;
            (lerp(1.85, -1.85, u), 1.26 - 0.2 * sin(PI * 4.0 * u).abs())
        })
        .collect();
    t.taper(&fringe, 0.07, 0.07, BRASS).flat();
    t.rod((-2.0, 1.9), (2.0, 1.9), 0.13, BRASS)
        .metal()
        .dot((-2.05, 1.9), 0.22, BRASS)
        .dot((2.05, 1.9), 0.22, BRASS);
    fx.tool(t);
}

// ---- MOUNTAIN KING

/// One of the King's own: all fur and nose, a cap, big bare feet. `step` where its feet are, in turns.
fn troll(fx: &mut Fx, at: P3, dir: f64, k: f64, step: f64, flat: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k * dir * (1.0 + 0.3 * flat), k * (1.0 - 0.4 * flat)));
    let skin = hex(0xd9a878);
    let fur = [hex(0x4f7d3c), hex(0x7a6a34), hex(0x3f6f5c)][(seed % 3) as usize];
    for i in 0..2 {
        let a = TAU * (step + 0.5 * f64::from(i));
        let (x, y) = (0.42 * cos(a), 0.4 * sin(a).max(0.0));
        t.taper(&[(0.2 - 0.4 * f64::from(i), 0.5), (x, y + 0.15)], 0.13, 0.12, skin);
        t.oval((x + 0.18, y + 0.1), 0.36, 0.16, skin);
    }
    // his tail, his fur in chunks
    t.taper(&[(-0.6, 0.7), (-1.1, 0.75), (-1.25, 1.2)], 0.08, 0.06, skin)
        .dot((-1.28, 1.32), 0.2, fur);
    let body: Vec<P> = (0..18)
        .map(|i| {
            let a = TAU * f64::from(i) / 18.0;
            let r = if i % 2 == 0 { 0.98 } else { 0.76 };
            (r * 0.88 * cos(a), 1.12 + r * sin(a))
        })
        .collect();
    t.slab(&body, fur);
    t.oval((0.3, 1.36), 0.17, 0.2, WHITE)
        .oval((0.68, 1.36), 0.15, 0.18, WHITE);
    t.dot((0.37, 1.36), 0.08, INK)
        .flat()
        .dot((0.72, 1.36), 0.07, INK)
        .flat();
    t.oval((0.72, 1.02), 0.4, 0.26, mix(skin, hex(0xd97a54), 0.4));
    // the cap, its point nodding behind
    t.slab(
        &[
            (-0.62, 1.62),
            (0.62, 1.74),
            (0.3, 2.2),
            (-0.4, 2.75),
            (-0.95, 2.6 + 0.2 * sin(TAU * step)),
            (-0.5, 2.3),
        ],
        MAPLE,
    );
    t.taper(&[(-0.66, 1.66), (0.66, 1.78)], 0.13, 0.13, BRASS);
    fx.tool(t);
}

/// Where the King's foot comes in from: over the page's nearer edge, its toes toward the ball. Its middle toe gap is at the
/// ball, whose middle is `c`.
fn foot_way(s: &Strike, c: P) -> f64 {
    if c.1 < 0.5 * s.page.1 { PI / 2.0 } else { -PI / 2.0 }
}

/// The King's foot, the ball between its big toe and the next: moss, hair, and nails that nobody has cut in a hundred years.
/// `wiggle` moves its toes, `pinch` closes the two on the ball.
fn foot(fx: &mut Fx, c: P, h: f64, way: f64, wiggle: impl Fn(f64) -> f64, pinch: f64) {
    let mut t = Tool::new(Place::along(up(c, h), way));
    let skin = hex(0x8fb56a);
    // (it comes over the near edge or the far one: the side of it that is up the page has the lamp's light)
    let (left, right) = if way > 0.0 {
        (mix(skin, WHITE, 0.4), hex(0x5c7f45))
    } else {
        (hex(0x5c7f45), mix(skin, WHITE, 0.4))
    };
    // the ankle, the heel, the ball of the foot (flat: so big a thing shaded round is all dark)
    t.taper(&[(-26.0, 0.6), (-8.0, 0.2)], 2.3, 1.9, skin).flat();
    t.slab(
        &[
            (-8.6, 2.0),
            (-6.0, 2.1),
            (-3.6, 2.8),
            (-1.9, 3.1),
            (-1.25, 1.9),
            (-1.2, -1.0),
            (-1.7, -3.6),
            (-3.4, -3.7),
            (-6.0, -2.3),
            (-8.6, -1.8),
        ],
        skin,
    )
    .flat();
    t.taper(
        &[(-26.0, -1.2), (-7.6, -1.3), (-4.2, -2.7), (-2.4, -3.0)],
        0.3,
        0.3,
        left,
    )
    .flat()
    .taper(&[(-26.0, 2.4), (-7.6, 1.6), (-4.0, 2.2), (-2.4, 2.5)], 0.3, 0.3, right)
    .flat();
    // the toes: the big one on one side of the ball, four on the other
    for (i, (y, r, long)) in [
        (2.1, 0.98, 1.15),
        (-1.72, 0.66, 0.75),
        (-2.75, 0.56, 0.25),
        (-3.6, 0.5, -0.45),
        (-4.25, 0.44, -1.15),
    ]
    .into_iter()
    .enumerate()
    {
        let to_ball = match i {
            0 => -0.24 * pinch,
            1 => 0.2 * pinch,
            _ => 0.0,
        };
        let lift = wiggle(i as f64);
        let y = y + to_ball;
        let tip = (long + 0.25 * lift, y + 0.12 * lift);
        let toe = [(-2.0, 0.8 * y), (long - 0.7, y), tip];
        let beside = |k: f64| toe.map(|p| (p.0, p.1 + k * r));
        t.taper(&toe, r * 0.96 + 0.1, r + 0.1, GREEN_LO).flat();
        t.taper(&toe, r * 0.96, r, skin).flat();
        t.taper(&beside(-0.62), 0.18 * r, 0.2 * r, left).flat();
        t.taper(&beside(0.62), 0.18 * r, 0.2 * r, right).flat();
        let n = |x: f64, w: f64| (tip.0 + r * x, tip.1 + r * w);
        t.slab(
            &[
                n(0.25, -0.62),
                n(0.95, -0.55),
                n(1.28, 0.1),
                n(0.95, 0.6),
                n(0.25, 0.62),
            ],
            hex(0xe9dcae),
        );
        t.taper(&[n(0.5, -0.3), n(1.05, -0.2)], 0.05, 0.05, hex(0xb59c62))
            .flat();
        for j in 0..3 {
            let x = -0.75 - 0.35 * f64::from(j);
            t.taper(
                &[n(x, 0.2 - 0.25 * f64::from(j)), n(x - 0.55, 0.45 - 0.45 * f64::from(j))],
                0.06,
                0.03,
                GREEN_LO,
            )
            .flat();
        }
    }
    // hair on the instep
    for i in 0..9 {
        let p = (-3.0 - 0.6 * f64::from(i), 1.6 * sin(2.3 * f64::from(i)));
        t.taper(
            &[p, (p.0 - 0.7, p.1 + 0.3 * cos(1.7 * f64::from(i)))],
            0.09,
            0.03,
            GREEN_LO,
        )
        .flat();
    }
    fx.tool(t);
}

fn mountain_king(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let Some(shot) = s.shots.first() else { return };
    let d = s.dir();
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let times: Vec<f64> = s.shots.iter().map(|sh| lands(s, sh)).collect();
    let (jumps, king) = match times.split_last() {
        Some((last, rest)) if !rest.is_empty() => (rest, Some(*last)),
        _ => (&times[..], None),
    };
    // each comes on tiptoe in file, jumps on the ball's head, and off, and runs for it
    for (i, &at) in jumps.iter().enumerate() {
        let one = i as f64;
        let sets_off = -3.9 + 0.3 * one;
        let leaps = at - 0.5;
        let top = (c.0 + 0.25 * (one % 3.0 - 1.0), c.1 - 0.92);
        let k = 0.74 * pop(s.on(sets_off, sets_off + 0.25));
        if s.b < leaps {
            // he walks as far as there is room for him in the file; the later in the bar, the quicker his feet
            let u = seg(s.b, sets_off, leaps);
            let queue = 1.0 - 1.9 / shot.len.max(3.0);
            let p = shot.at(u * queue).0;
            let steps = 1.6 * u * shot.len;
            let hop = 0.16 * sin(TAU * steps).abs();
            troll(
                fx,
                up((p.0, p.1 + 0.7 - hop), LOW + 0.5),
                d,
                k,
                steps,
                0.0,
                s.seed + i as u64,
            );
            continue;
        }
        let start = shot.at(1.0 - 1.9 / shot.len.max(3.0)).0;
        let down = s.since(at);
        if s.b < at {
            let u = seg(s.b, leaps, at);
            let p = along((start.0, start.1 + 0.7), top, u);
            troll(
                fx,
                up((p.0, p.1 - 2.4 * bump(u)), MID + 0.6),
                d,
                k,
                0.2,
                0.0,
                s.seed + i as u64,
            );
            continue;
        }
        // squashed, off he bounces to the far side, and is gone round the next note
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lies = (c.0 + d * (2.7 + 0.5 * (one % 2.0)), c.1 + side * (1.6 + 0.3 * one));
        let u = seg(down, 0.05, 0.38);
        let flat = bump(seg(down, -0.02, 0.1));
        let p = along(top, lies, u);
        let runs = seg(down, 0.42, 1.3);
        let p = (p.0 + d * 7.0 * runs, p.1 - 2.6 * bump(u) + side * 1.2 * runs);
        troll(
            fx,
            up(p, MID + 0.6),
            d,
            k * (1.0 - ei(seg(down, 0.95, 1.3))),
            9.0 * runs + 0.2,
            flat,
            s.seed + i as u64,
        );
    }
    // the ball under them
    let squash: f64 = jumps
        .iter()
        .map(|&at| 0.34 * bump(seg(s.since(at), -0.01, 0.2)) + 0.12 * ring(s.since(at + 0.15), 5.0, 0.3))
        .sum();
    let ball = s.blows.first().filter(|b| dist(b.at, c) < 0.5).map(|b| b.ball);
    let popped = s.blows.iter().any(|b| b.popped && Some(b.ball) == ball);
    let mut pose = Pose {
        squash,
        way: PI / 2.0,
        ..Pose::REST
    };
    if let Some(at) = king {
        // a shadow over them all; one foot, from very high up; its toes find something. (It comes in over the edge of the
        // picture, its toes first and no faster than this: so big and light a thing must not be there all at once.)
        let falls = seg(s.b, at - 1.4, at);
        let away = 1.0 - falls * falls;
        let after = s.since(at);
        let lifts = eio(seg(s.b, at + 0.55, at + 1.0));
        let from = foot_way(s, c);
        let h = MID + 0.3 + 5.0 * away + 5.0 * lifts;
        let grips = eio(seg(after, 0.12, 0.2)) * (1.0 - eio(seg(after, 0.34, 0.45)));
        if falls > 0.0 && lifts < 1.0 {
            foot(
                fx,
                polar(c, from, -18.0 * away - 12.0 * lifts),
                h,
                from,
                |i| sin(17.0 * s.t + 1.3 * i) * seg(after, 0.05, 0.15),
                grips,
            );
            pose = Pose {
                squash: 0.4 * eo(seg(after, -0.01, 0.05)) * (1.0 - eo(seg(after, 0.4, 0.55)))
                    + 0.2 * ring(after - 0.5, 4.0, 0.4),
                way: from + PI / 2.0,
                roll: 14.0 * grips * sin(23.0 * s.t),
                ..pose
            };
        }
        if after > 0.0 {
            for i in 0..8u64 {
                let a = from + PI + 0.45 * (i as f64 - 3.5);
                fx.dust(
                    polar(c, a, 3.2 + 1.6 * eo(seg(after, 0.0, 0.5))),
                    0.8,
                    seg(after, 0.0, 0.7),
                    s.seed + i,
                );
            }
        }
    }
    if let Some(ball) = ball.filter(|_| !popped) {
        fx.pose(ball, pose);
    }
}

/// What stays of it: the print of five toes.
fn stamped(fx: &mut Fx, s: &Strike) {
    let (Some(shot), Some(last)) = (s.shots.first(), s.shots.last()) else {
        return;
    };
    if s.shots.len() < 2 || s.since(lands(s, last)) < 0.0 {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = polar(touch, way, 1.0);
    let a = foot_way(s, c);
    let round = |x: f64, y: f64, rx: f64, ry: f64| -> Vec<P> {
        (0..14)
            .map(|i| {
                let an = TAU * f64::from(i) / 14.0;
                off(c, a, x + rx * cos(an), y + ry * sin(an))
            })
            .collect()
    };
    for (x, y, r) in [
        (1.15, 2.1, 0.98),
        (0.75, -1.72, 0.66),
        (0.25, -2.75, 0.56),
        (-0.45, -3.6, 0.5),
        (-1.15, -4.25, 0.44),
    ] {
        fx.press(&round(x, -y, 1.15 * r, r), 0.6);
    }
    fx.press(&round(-3.4, 0.4, 1.9, 2.9), 0.6);
}
