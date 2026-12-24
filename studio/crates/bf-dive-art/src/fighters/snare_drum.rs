//! Snare Drum, the drill sergeant: the ball wears a cherry red drum for a hat, white gloves with two sticks, and boots. One
//! that bounces on its hat, push-ups on two white gloves, a line that falls over like dominoes, and a high dive into a tub.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => bounce_roll(fx, s, p, b),
        Slot::Lv2 => down_with_you(fx, s, p, b),
        Slot::Lv3 => fall_in(fx, s, p, b),
        Slot::Low => drum_roll(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b < 0.0 {
        return;
    }
    match it.came.name.as_str() {
        "gloves" => push_ups(fx, s, it, b),
        "tub" => in_the_tub(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return marches(s, p, b);
    }
    match p.slot {
        Slot::Ability => bounces(s, p, b, who),
        Slot::Lv3 => in_line(p, b, who),
        Slot::Low => climbs(s, p, b, who),
        Slot::Lv2 => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "gloves" if it.came.who.first() == Some(&who) => pushes(it, b),
        "tub" if it.came.who.first() == Some(&who) => sits_in_it(it, b),
        "gloves" if it.by == who && s.there(who) => beats_time(it, b),
        _ => Body::SAME,
    }
}

// ---- the sergeant

const CHERRY: V3 = [222.0, 24.0, 52.0];
const CHROME: V3 = [186.0, 196.0, 222.0];
const DRUMSKIN: V3 = [250.0, 246.0, 236.0];
const STICK: V3 = [232.0, 172.0, 92.0];
const GLOVE: V3 = [248.0, 248.0, 255.0];
const BOOT: V3 = [52.0, 44.0, 66.0];

/// Left, right: from one side to the other with every half beat. -1 or 1, with a quick swing between them.
fn left_right(b: f64) -> f64 {
    let n = (2.0 * b).floor();
    let side = if n.rem_euclid(2.0) < 0.5 { 1.0 } else { -1.0 };
    lerp(-side, side, spring((2.0 * b - n) / 0.6))
}

/// One hand with its stick.
#[derive(Clone, Copy)]
struct Hand {
    /// To the right and up from the middle of the ball.
    at: (f64, f64),
    /// Where the tip of its stick is.
    tip: (f64, f64),
}

impl Hand {
    /// On the skin of its hat (0), or raised for the next stroke (1).
    fn over_the_hat(side: f64, raised: f64) -> Hand {
        Hand {
            at: (side * lerp(66.0, 72.0, raised), lerp(54.0, 72.0, raised)),
            tip: (side * lerp(16.0, 34.0, raised), lerp(91.0, 144.0, raised)),
        }
    }

    /// Up at the hoop of its hat, which it holds.
    fn holds_the_hat(side: f64) -> Hand {
        Hand {
            at: (side * 58.0, 74.0),
            tip: (side * 100.0, 114.0),
        }
    }
}

/// A drum as big as a ball: the middle of its skin is at `skin`, which is pressed in by `press` (0 to 1).
fn drum(fx: &mut Fx, skin: Place, size: f64, press: f64) {
    if size < 0.08 {
        return;
    }
    const W: f64 = 48.0;
    const FLAT: f64 = 20.0;
    const DEEP: f64 = 38.0;
    let mut t = Tool::sized(skin, size);
    let round = |y: f64, k: f64| -> Vec<(f64, f64)> {
        let a = |i: u32| dmath::PI * f64::from(i) / 8.0;
        (0..=8)
            .map(|i| (-k * W * dmath::cos(a(i)), y - k * FLAT * dmath::sin(a(i))))
            .collect()
    };
    let mut shell = vec![(W, 0.0), (-W, 0.0)];
    shell.extend(round(-DEEP, 1.0));
    t.slab(&shell, CHERRY);
    let dip = |x: f64| FLAT * (1.0 - (x / W) * (x / W)).max(0.0).sqrt();
    t.slab(
        &[
            (-42.0, -dip(42.0)),
            (-36.0, -dip(36.0)),
            (-36.0, -DEEP - dip(36.0)),
            (-42.0, -DEEP - dip(42.0)),
        ],
        mix(CHERRY, WHITE, 0.4),
    );
    for x in [-19.0, 9.0, 34.0] {
        t.rod((x, -14.0 - dip(x)), (x, -25.0 - dip(x)), 4.4, CHROME).metal();
    }
    t.taper(&round(-DEEP, 1.03), 5.5, 5.5, CHROME).metal();
    t.oval((0.0, 0.0), W + 5.0, FLAT + 5.0, CHROME)
        .metal()
        .oval((0.0, 1.0), W - 2.0, FLAT - 1.0, DRUMSKIN);
    if press > 0.03 {
        t.oval(
            (0.0, -3.0 * press),
            0.66 * W,
            0.62 * FLAT,
            mix(DRUMSKIN, INK, 0.35 * press.min(1.0)),
        );
    }
    fx.tool(t);
}

/// A white glove that is a fist, `r` big, its cuff towards `cuff` (an angle on the page).
fn fist(t: &mut Tool, at: (f64, f64), r: f64, cuff: f64) {
    let (c, s) = (dmath::cos(cuff), dmath::sin(cuff));
    let p = |d: f64, e: f64| (at.0 + r * (d * c - e * s), at.1 + r * (d * s + e * c));
    t.rod(p(1.15, -0.7), p(1.15, 0.7), 0.42 * r, CHERRY)
        .dot(at, r, GLOVE)
        .dot(p(-0.55, 0.55), 0.52 * r, GLOVE)
        .dot(p(-0.75, -0.05), 0.52 * r, GLOVE)
        .dot(p(-0.45, -0.6), 0.5 * r, GLOVE);
}

/// The ball of a Snare Drum on duty.
struct Sergeant {
    /// The middle of its ball.
    mid: P3,
    /// How far it has put everything on, 0 to 1.
    out: f64,
    lean: f64,
    /// How far the skin of its hat is pressed in.
    press: f64,
    hands: [Hand; 2],
    /// How high its left and its right boot are.
    boots: (f64, f64),
}

impl Sergeant {
    /// The one on the ball of fighter `who`, in beat `b`: it marches on the spot.
    fn on(s: &Scene, who: usize, b: f64, a: f64, z: f64) -> Sergeant {
        let foot = left_right(b);
        Sergeant {
            mid: s.mid(who),
            out: spring(seg(b, a, a + 0.6)) * (1.0 - ei(seg(b, z - 0.3, z))),
            lean: 0.05 * foot,
            press: 0.0,
            hands: [Hand::over_the_hat(-1.0, 0.6), Hand::over_the_hat(1.0, 0.6)],
            boots: (12.0 * foot.max(0.0), 12.0 * (-foot).max(0.0)),
        }
    }

    /// Both sticks beat its hat, left and right in turn, `many` strokes in a beat.
    fn drums(&mut self, b: f64, many: f64) {
        let stroke = |b: f64| bump((0.5 * many * b).rem_euclid(1.0));
        let (l, r) = (stroke(b), stroke(b + 1.0 / many));
        self.hands = [Hand::over_the_hat(-1.0, l), Hand::over_the_hat(1.0, r)];
        self.press = 1.0 - l.min(r).min(0.5) * 2.0;
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.out.clamp(0.0, 1.12);
        if k < 0.08 {
            return;
        }
        let mut feet = Tool::new(Place::facing(behind(self.mid, -34.0), 0.0));
        boots(&mut feet, k, self.boots);
        fx.tool(feet);
        let hat = Place::facing(behind(self.mid, -30.0), self.lean).point((0.0, lerp(120.0, 85.0, k.min(1.0))));
        drum(fx, Place::facing(hat, self.lean), k, self.press);
        self.sticks(fx);
    }

    fn sticks(&self, fx: &mut Fx) {
        let k = self.out.clamp(0.0, 1.12);
        if k < 0.08 {
            return;
        }
        for (i, hand) in self.hands.iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let mut t = Tool::new(Place::facing(behind(self.mid, -64.0), self.lean));
            let at = (hand.at.0, hand.at.1 - 40.0 * (1.0 - k.min(1.0)));
            let (dx, dy) = (hand.tip.0 - hand.at.0, hand.tip.1 - hand.at.1);
            let long = (dx * dx + dy * dy).sqrt().max(1.0);
            let end = (at.0 - 22.0 * dx / long, at.1 - 22.0 * dy / long);
            let tip = (at.0 + dx * k, at.1 + dy * k);
            t.taper(&[end, tip], 6.0, 4.5, STICK).dot(tip, 7.5, STICK);
            fist(
                &mut t,
                at,
                14.0 * k,
                -0.9 * side + if side < 0.0 { dmath::PI } else { 0.0 },
            );
            fx.tool(t);
        }
    }
}

/// Two boots under a ball, `k` of their size, each lifted.
fn boots(t: &mut Tool, k: f64, lifted: (f64, f64)) {
    for (side, up) in [(-1.0, lifted.0), (1.0, lifted.1)] {
        let y = -44.0 + up;
        t.rod((18.0 * side, y + 14.0), (18.0 * side, y + 3.0), 8.0 * k, BOOT)
            .oval((21.0 * side, y), 18.0 * k, 9.5 * k, BOOT)
            .oval((23.0 * side, y + 3.5), 7.0 * k, 2.8 * k, mix(BOOT, WHITE, 0.5));
    }
}

/// It marches as stiff as a post; on the Bounce roll it gets a kick with every bounce, and takes its step to the side.
fn marches(s: &Scene, p: &Played, b: f64) -> Body {
    let k = there(b, -3.9, 1.6, 0.4);
    let mut its = Body {
        roll: 5.0 * k * left_right(b),
        squash: (1.0 - 0.04 * k, 1.0 + 0.05 * k),
        ..Body::SAME
    };
    if p.slot == Slot::Low {
        // it trembles with the roll
        its.by.0 = 2.5 * wave(9.0 * b) * there(b, ROLLS, HUSH, 0.2);
    }
    if p.slot == Slot::Ability
        && let Some(told) = p.told("bounces")
        && let &[here, aside] = told.sq.as_slice()
    {
        let kick = skin(told).map(|t| hop(b, t - 0.01, t + 0.2)).fold(0.0, f64::max);
        its.squash = (its.squash.0 + 0.14 * kick, its.squash.1 - 0.2 * kick);
        if b > BOUNCES[2] && b < 1.0 && falls(told) {
            let u = eo(seg(b, ASIDE.0, ASIDE.1));
            let (at, now) = (along(s.at(here), s.at(aside), u), s.foot(p.who));
            its.by = (at.0 - now.0, at.1 - now.1, 34.0 * bump(u));
            its.roll *= 1.0 - bump(u);
        }
    }
    its
}

// ---- Bounce roll

/// When it jumps up to the hat, comes down on it three times, and the drum steps aside: the rules' own times.
const JUMPS_ON: f64 = -1.45;
const BOUNCES: [f64; 3] = [-1.0, -0.72, -0.48];
const ASIDE: (f64, f64) = (-0.3, -0.08);
/// How high the middle of a ball on the hat is over where it usually is, floor units.
const ON_THE_HAT: f64 = 168.0;

/// When it comes down on the skin.
fn skin(told: &Told) -> impl Iterator<Item = f64> {
    BOUNCES.into_iter().take(told.n as usize)
}

/// Whether it comes down on the floor at last: not if a bounce has thrown it out.
fn falls(told: &Told) -> bool {
    told.n > BOUNCES.len() as f64
}

/// How deep the skin is pressed in by whoever comes down on it, 0 to 1.
fn pressed(told: &Told, b: f64) -> f64 {
    skin(told)
        .map(|t| seg(b, t - 0.05, t) * (1.0 - seg(b, t + 0.02, t + 0.1)))
        .fold(0.0, f64::max)
}

/// How high it goes over the hat with each bounce, floor units: less where the picture ends.
fn bouncy(s: &Scene, at: (f64, f64)) -> f64 {
    (headroom(s, up(at, 0.0)) - ON_THE_HAT - 66.0).clamp(26.0, 120.0)
}

fn bounces(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("bounces").filter(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let &[here, home] = told.sq.as_slice() else {
        return Body::SAME;
    };
    if !(JUMPS_ON - 0.25..1.7).contains(&b) {
        return Body::SAME;
    }
    let (here, home, now) = (s.at(here), s.at(home), s.foot(who));
    let last = skin(told).last().unwrap_or(BOUNCES[0]);
    if !falls(told) && b >= last {
        // off the skin, and out
        let k = 1.0 - eo(seg(b, last, last + 0.5));
        return Body {
            by: (k * (here.0 - home.0), k * (here.1 - home.1), k * ON_THE_HAT),
            ring: 0.0,
            ..Body::SAME
        };
    }
    let high = bouncy(s, here);
    let pressed = pressed(told, b);
    let mut its = Body::SAME;
    let at: P3 = if b < JUMPS_ON {
        // it gathers itself
        let k = seg(b, JUMPS_ON - 0.25, JUMPS_ON);
        its.squash = (1.0 + 0.16 * k, 1.0 - 0.2 * k);
        up(home, 0.0)
    } else if b < BOUNCES[0] {
        let u = seg(b, JUMPS_ON, BOUNCES[0]);
        Throw::new(up(home, 0.0), up(here, ON_THE_HAT), 90.0).at(u)
    } else if b < BOUNCES[2] {
        let i = usize::from(b >= BOUNCES[1]);
        let u = seg(b, BOUNCES[i], BOUNCES[i + 1]);
        its.roll = [16.0, -16.0][i] * bump(u);
        up(here, ON_THE_HAT + [0.9, 0.7][i] * high * bump(u))
    } else if b < 0.0 {
        // up once more, there it hangs with nothing under it any more, and down
        let rise = eo(seg(b, BOUNCES[2], -0.26));
        let fall = seg(b, -0.15, 0.0);
        its.roll = 9.0 * wave(7.0 * b) * rise * (1.0 - fall);
        its.squash = (1.0 - 0.14 * fall, 1.0 + 0.2 * fall);
        up(here, lerp(ON_THE_HAT + high * rise, 0.0, fall * fall))
    } else {
        // flat as a stamp
        let flat = 1.0 - spring(seg(b, 0.85, 1.5));
        its.squash = (1.0 + 0.62 * flat, 1.0 - 0.78 * flat);
        up(here, 0.0)
    };
    if b > JUMPS_ON && b < 0.0 {
        its.squash = (its.squash.0 + 0.24 * pressed, its.squash.1 - 0.3 * pressed);
        its.ring = 0.0;
    }
    // (it sinks into the skin with it)
    its.by = (at.0 - now.0, at.1 - now.1, at.2 - 16.0 * pressed);
    its
}

fn bounce_roll(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let mut it = Sergeant::on(s, p.who, b, -3.95, 1.9);
    it.hands = [Hand::holds_the_hat(-1.0), Hand::holds_the_hat(1.0)];
    let Some(told) = p.told("bounces") else {
        it.draw(fx);
        return;
    };
    it.press = pressed(told, b);
    if b > 0.35 {
        // it beats the dust off its hat
        it.drums(b, 4.0);
    }
    it.draw(fx);
    let &[here, _] = told.sq.as_slice() else { return };
    let here = s.at(here);
    let seed = u64::from(p.sn);
    // its way through the air: up on the hat, up and down on it, and down to the floor
    if let Some(&foe) = told.who.first().filter(|_| (JUMPS_ON..0.0).contains(&b)) {
        let way: Vec<P3> = (0..=6)
            .rev()
            .map(|i| 0.032 * f64::from(i))
            .filter(|ago| b - ago > JUMPS_ON)
            .filter_map(|ago| s.ball_at(foe, s.t - ago * s.beat))
            .map(|q| behind(q.0, 50.0))
            .collect();
        fx.trail(&way, 34.0, s.color(foe), 0.8);
    }
    for (i, t) in skin(told).enumerate() {
        if let Some(u) = after(b, t, 0.45) {
            let skin = up((here.0, here.1 + 6.0), ON_THE_HAT - 6.0);
            fx.ring3(skin, 40.0 + 46.0 * eo(u), 9.0, [GOLD, WHITE, GOLD][i], 1.0 - u);
        }
    }
    if !falls(told) {
        return;
    }
    if let Some(u) = after(b, ASIDE.0, 0.6) {
        fx.dust(here, 50.0, u, seed + 5);
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    fx.blow(up((here.0, here.1 - 16.0), 26.0), None, CHERRY, 1.5, age, seed);
    fx.shock(here, 180.0, seg(age, 0.0, 0.45), DRUMSKIN);
    fx.dust(here, 90.0, seg(b, 0.02, 1.2), seed + 1);
    for i in 0..6u32 {
        // chips of the floor hop up round it
        if let Some(u) = after(b, 0.0, 0.8) {
            let ang = dmath::TAU * (f64::from(i) + 0.3 * dice(p.sn, 40 + u64::from(i))) / 6.0;
            let at = polar(here, ang, 54.0 + 70.0 * eo(u));
            let mut chip = Tool::new(Place::facing(up(at, 60.0 * bump(u)), 9.0 * u + f64::from(i)));
            let r = 13.0 * (1.0 - ei(u));
            chip.slab(&[(-r, -r), (0.0, r), (r, -0.6 * r)], [150.0, 110.0, 170.0]);
            fx.tool(chip);
        }
    }
}

// ---- GIVE ME TWENTY

/// When what stays goes on with the sergeant.
const TAKES_OVER: f64 = 0.55;

/// The big stick over the enemy points down at it with every beat, and on the big one it is down on the floor.
fn down_with_you(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let mut it = Sergeant::on(s, p.who, b, -3.95, 9.0);
    // (from the square it plays on, so that nothing changes sides while it walks there)
    let plays = s.at(p.at);
    let side = if s.foot(foe).0 >= plays.0 { 1.0 } else { -1.0 };
    let points = [-3.0, -2.0, -1.0]
        .iter()
        .map(|&t| hop(b, t - 0.3, t + 0.3))
        .fold(0.0, f64::max);
    let raised = eo(seg(b, -0.62, -0.2)) * (1.0 - ei(seg(b, -0.16, 0.0)));
    // one stick beats time on its hat, the other one says where to go: down
    let near = usize::from(side > 0.0);
    it.hands[1 - near] = Hand::over_the_hat(-side, 1.0 - points);
    it.press = points;
    let swing = lerp(0.25, -0.35, points) + 1.1 * raised - 0.5 * seg(b, -0.1, 0.0) * (1.0 - seg(b, 0.8, 1.2));
    it.hands[near] = Hand {
        at: (76.0 * side, 26.0 + 20.0 * raised),
        tip: (
            side * (76.0 + 64.0 * dmath::cos(swing)),
            26.0 + 20.0 * raised + 64.0 * dmath::sin(swing),
        ),
    };
    it.lean += 0.12 * side * seg(b, -0.3, 0.0);
    // (what stays goes on from there)
    if b < TAKES_OVER {
        it.draw(fx);
    }
    // the same hand once more over the enemy, as big as that: from its own side, or from the other one if they stand so close
    // that it would hide the sergeant
    let k = spring(seg(b, -3.4, -2.9)) * (1.0 - ei(seg(b, 0.55, 0.95)));
    if k > 0.05 && s.there(foe) {
        let (x, y, h) = s.mid(foe);
        let over = lerp(32.0, 12.0, points) + 20.0 * raised;
        let over = lerp(over, -30.0, seg(b, -0.1, 0.0)) + 70.0 * seg(b, 0.55, 0.95);
        let tip = Place::facing(behind((x, y, h), -70.0), 0.0).point((0.0, 42.0 + over));
        let mut t = Tool::sized(Place::facing(tip, 0.0), k);
        let from = if dist(plays, (x, y)) < 190.0 { side } else { -side };
        let hand = (92.0 * from, 56.0);
        let end = (116.0 * from, 70.0);
        t.taper(&[end, (0.0, 10.0)], 13.0, 9.5, STICK)
            .dot((0.0, 8.0), 15.0, STICK);
        fist(&mut t, hand, 27.0, if from < 0.0 { 2.65 } else { 0.49 });
        fx.tool(t);
    }
    if b >= 0.0 {
        let (x, y, _) = s.mid(foe);
        let age = b * s.beat;
        fx.blow(up((x, y - 14.0), 34.0), None, STICK, 1.35, age, p.sn.into());
        fx.shock((x, y), 160.0, seg(age, 0.0, 0.42), DRUMSKIN);
        fx.dust((x, y), 84.0, seg(b, 0.02, 1.1), u64::from(p.sn) + 1);
    }
}

/// How high it gets with push-up number `n` in beat `b`, and how far it is up; down again on the beat `t`.
fn push(b: f64, t: f64, n: f64) -> f64 {
    let u = seg(b, t - 0.7, t);
    let up = if u < 0.72 {
        eo(u / 0.72)
    } else {
        1.0 - ei((u - 0.72) / 0.28)
    };
    (86.0 - 17.0 * n) * up
}

/// How many push-ups are behind it in beat `b`, easing in.
fn done(it: &Stay, b: f64) -> f64 {
    it.all("pushup").map(|t| seg(b, t.b - 0.4, t.b)).sum()
}

/// Flat on the floor, and up and down on its two gloves; with every push-up it gets redder.
fn pushes(it: &Stay, b: f64) -> Body {
    let up_again = spring(seg(b, it.goes, it.goes + 0.4));
    let low = seg(b, -0.05, 0.0) * (1.0 - up_again);
    let (mut lift, mut shake) = (0.0, 0.0);
    let mut thud = hop(b, -0.05, 0.7);
    for t in it.all("pushup") {
        let k = push(b, t.b, t.n);
        lift += k;
        shake += (1.0 + 2.2 * t.n) * wave(8.0 * b) * k / 60.0;
        thud = thud.max(0.8 * hop(b, t.b - 0.03, t.b + 0.4));
    }
    let red = (done(it, b) / 3.0) * (1.0 - seg(b, it.goes + 0.3, it.goes + 1.2));
    let long = (lift / 60.0).min(1.0);
    Body {
        by: (shake, 0.0, lift),
        roll: 1.6 * shake,
        squash: (
            1.0 + 0.14 * low - 0.1 * long + 0.3 * thud,
            1.0 - 0.2 * low + 0.18 * long - 0.36 * thud,
        ),
        tint: [1.0 + 0.6 * red, 1.0 - 0.72 * red, 1.0 - 0.72 * red],
        ..Body::SAME
    }
}

/// The sergeant leans over them and nods.
fn beats_time(it: &Stay, b: f64) -> Body {
    let nods = it
        .all("pushup")
        .map(|t| hop(b, t.b - 0.1, t.b + 0.3))
        .fold(0.0, f64::max);
    Body {
        squash: (1.0 + 0.08 * nods, 1.0 - 0.1 * nods),
        ..Body::SAME
    }
}

fn push_ups(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (x, y, h) = s.mid(foe);
    let seed = u64::from(it.id) * 11;
    beats_the_time(fx, s, it, b, if x >= s.foot(it.by).0 { 1.0 } else { -1.0 });
    // (the order alone was too much for it)
    if !s.there(foe) || it.goes < 0.5 {
        return;
    }
    // two gloves on the floor, two arms up to the ball
    let gone = b - it.goes;
    let size = spring(seg(b, 0.1, 0.5)) * (1.0 - ei(seg(gone, 0.35, 0.7)));
    if size > 0.05 {
        let leaves = 46.0 * eo(seg(gone, 0.0, 0.5));
        for side in [-1.0, 1.0] {
            let hand = (x + side * (60.0 + 0.3 * leaves), y + 16.0, 6.0 + leaves);
            let mut t = Tool::sized(Place::facing(behind(hand, -42.0), 0.0), size);
            let up_there = (h - hand.2) / std::f64::consts::SQRT_2 + 11.0;
            if gone < 0.0 {
                let elbow = (side * (22.0 - 0.18 * (h - MID)).max(4.0), 0.5 * up_there);
                t.taper(&[(0.0, 4.0), elbow, (-24.0 * side, up_there)], 8.5, 8.5, GLOVE);
            }
            t.rod((-2.0 * side, 9.0), (12.0 * side, 11.0), 6.5, CHERRY)
                .oval((2.0 * side, 0.0), 20.0, 11.0, GLOVE)
                .oval((17.0 * side, -5.0), 9.0, 6.0, GLOVE)
                .oval((9.0 * side, -9.0), 9.0, 6.0, GLOVE)
                .oval((-3.0 * side, -9.0), 8.0, 6.0, GLOVE);
            fx.tool(t);
        }
    }
    for t in it.all("pushup") {
        let age = (b - t.b) * s.beat;
        // down it goes, and off fly the drops
        fx.blow(up((x, y - 10.0), 24.0), None, CHERRY, 0.8, age, seed + t.n as u64);
        fx.dust((x, y), 70.0, seg(b, t.b, t.b + 0.7), seed + 7);
        for i in 0..5u32 {
            if let Some(u) = after(b, t.b - 0.45, 0.75) {
                let d = |n: u64| dice(it.id, 90 * t.n as u64 + 10 * u64::from(i) + n);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let from = up((x + 30.0 * side, y + 20.0), h + 30.0);
                let to = (from.0 + side * (40.0 + 50.0 * d(1)), y + 30.0, 10.0 + 30.0 * d(2));
                drop(
                    fx,
                    Throw::new(from, to, 60.0 + 40.0 * d(3)).at(u),
                    12.0 * (1.0 - 0.6 * u),
                );
            }
        }
    }
    let Some(first) = it.all("pushup").next().map(|t| t.b) else {
        return;
    };
    // out of breath: steam to both sides until its turn is over
    if b > first && gone < 0.3 {
        for i in 0..4u32 {
            let t = first + 0.5 * f64::from(i) + 1.0;
            if let Some(u) = after(b, t, 0.8) {
                for side in [-1.0, 1.0] {
                    let at = (x + side * (46.0 + 50.0 * eo(u)), y + 10.0, h + 30.0 + 26.0 * u);
                    fx.puff(at, 24.0 + 10.0 * u, WHITE, 0.15 + 0.8 * u, seed + u64::from(i));
                }
            }
        }
    }
}

/// The sergeant after its order, and again as they do their push-ups: it beats time on its hat.
fn beats_the_time(fx: &mut Fx, s: &Scene, it: &Stay, b: f64, side: f64) {
    let times: Vec<f64> = it.all("pushup").map(|t| t.b).collect();
    let (first, last) = (
        times.first().map_or(99.0, |t| t - 1.2),
        times.last().map_or(99.0, |t| t + 1.0),
    );
    // (one after the other right away, or with others' turns between them)
    let (a, z) = match b {
        _ if first <= 2.0 => (-9.0, last),
        _ if b < 2.0 => (-9.0, 2.0),
        _ => (first, last),
    };
    if b < TAKES_OVER || b < a || b >= z || !s.there(it.by) {
        return;
    }
    let most = |from: f64, to: f64| times.iter().map(|t| hop(b, t + from, t + to)).fold(0.0, f64::max);
    let mut boss = Sergeant::on(s, it.by, b, a, z);
    let raised = most(-0.8, 0.0);
    boss.press = most(-0.02, 0.2);
    boss.hands = [Hand::over_the_hat(-1.0, raised), Hand::over_the_hat(1.0, raised)];
    boss.lean = 0.15 * side * there(b, first, last, 0.4).max(1.0 - seg(b, TAKES_OVER, 1.0)) + 0.05 * most(-0.45, 0.25);
    boss.boots = (0.0, 0.0);
    boss.draw(fx);
}

/// A drop of sweat or of water at `at`, `r` big.
fn drop(fx: &mut Fx, at: P3, r: f64) {
    if r < 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    let p = [
        (0.0, 1.9),
        (0.5, 0.75),
        (0.85, 0.0),
        (0.6, -0.7),
        (0.0, -1.0),
        (-0.6, -0.7),
        (-0.85, 0.0),
        (-0.5, 0.75),
    ];
    t.slab(&p.map(|(x, y)| (x * r, y * r)), WATER);
    fx.tool(t);
}

// ---- FALL IN

/// How long the stick needs from one to the next: the rules' own.
const RATTLES: f64 = 0.2;

/// The line in front of it.
struct Line {
    /// Who stands in it, in the order the stick gets to them, and where.
    who: Vec<(usize, (f64, f64))>,
    /// Which way it runs, over the floor.
    way: (f64, f64),
}

impl Line {
    fn of(s: &Scene, p: &Played) -> Option<Line> {
        let told = p.told("falls")?;
        let (drum, places) = told.sq.split_first()?;
        let who: Vec<_> = told.who.iter().copied().zip(places.iter().map(|&q| s.at(q))).collect();
        let (drum, first) = (s.at(*drum), who.first()?.1);
        // (all of them stand on one side of it: along that side)
        let row = who.iter().all(|w| (w.1.1 - first.1).abs() < 1.0) && (first.1 - drum.1).abs() > 1.0;
        Some(Line {
            who,
            way: if row { (1.0, 0.0) } else { (0.0, 1.0) },
        })
    }

    /// Where the stick is on it in beat `b`: with the first one on the big beat.
    fn at(&self, b: f64) -> (f64, f64) {
        let first = self.who[0].1;
        let on = 100.0 * b / RATTLES;
        (first.0 + on * self.way.0, first.1 + on * self.way.1)
    }
}

/// They march in step, stand to attention, and fall over one after the other.
fn in_line(p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("falls") else { return Body::SAME };
    let Some(i) = told.who.iter().position(|&w| w == who) else {
        return Body::SAME;
    };
    if !(-3.9..1.9).contains(&b) {
        return Body::SAME;
    }
    let on = b - RATTLES * i as f64;
    if on < 0.0 {
        let marches = there(b, -3.9, -0.95, 0.25);
        let stands = spring(seg(b, -1.0, -0.6));
        return Body {
            roll: 13.0 * marches * left_right(b),
            squash: (1.0 - 0.09 * stands, 1.0 + 0.14 * stands),
            by: (0.0, 0.0, 16.0 * marches * bump((2.0 * b).rem_euclid(1.0))),
            ..Body::SAME
        };
    }
    let over = spring(seg(on, 0.0, 0.32)) * (1.0 - spring(seg(on, 1.15, 1.6)));
    Body {
        by: (30.0 * over, 0.0, 34.0 * hop(on, 0.0, 0.3)),
        roll: 96.0 * over,
        squash: (1.0 + 0.16 * hop(on, 0.0, 0.25), 1.0 - 0.1 * hop(on, 0.0, 0.25)),
        ..Body::SAME
    }
}

fn fall_in(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let mut it = Sergeant::on(s, p.who, b, -3.95, 2.0);
    if b < -0.9 {
        it.drums(b, 4.0);
    }
    let Some(line) = Line::of(s, p) else {
        it.draw(fx);
        return;
    };
    let many = line.who.len() as f64;
    let last = RATTLES * (many - 1.0);
    // its arms hang down when it has taken the big stick
    let takes = seg(b, -0.95, -0.7) * (1.0 - seg(b, 1.0, 1.3));
    if takes > 0.0 {
        it.hands = it.hands.map(|h| Hand {
            at: (h.at.0, lerp(h.at.1, 34.0, takes)),
            tip: (h.tip.0 + 40.0 * takes * h.at.0.signum(), lerp(h.tip.1, 96.0, takes)),
        });
    }
    it.draw(fx);
    // everybody in boots, in step
    for &(v, _) in line.who.iter().filter(|w| s.there(w.0)) {
        let k = spring(seg(b, -3.9, -3.5)) * (1.0 - ei(seg(b, 1.7, 1.95)));
        let marches = seg(b, -3.7, -3.5) * (1.0 - seg(b, -1.0, -0.95));
        let foot = left_right(b);
        if k > 0.05 {
            // (they are its own feet: when it falls over they are in the air)
            let roll = if b < 0.0 {
                0.0
            } else {
                in_line(p, b, v).roll.to_radians()
            };
            let kicks = 7.0 * wave(3.0 * b) * f64::from(u8::from(roll > 1.0));
            let mut t = Tool::new(Place::facing(behind(s.mid(v), -36.0), roll));
            let lifted = |side: f64| 18.0 * marches * (side * foot).max(0.0) + side * kicks;
            boots(&mut t, k, (lifted(1.0), lifted(-1.0)));
            fx.tool(t);
        }
    }
    // the stick as long as two of them: back over the first one, along the line, and away
    let k = spring(seg(b, -0.95, -0.55)) * (1.0 - ei(seg(b, last + 0.45, last + 0.8)));
    if k > 0.04 {
        let runs = b.clamp(-0.07, last + 0.09);
        let back = 34.0 * eo(seg(b, -0.95, -0.35)) * (1.0 - seg(b, -0.16, -0.07));
        let mut on = line.at(runs);
        on = (on.0 - back * line.way.0, on.1 - back * line.way.1);
        let lift =
            44.0 * eo(seg(b, -0.8, -0.35)) * (1.0 - ei(seg(b, -0.2, -0.05))) + 46.0 * seg(b, last + 0.15, last + 0.6);
        let mid = it.mid;
        let from = (
            0.62 * mid.0 + 0.38 * on.0,
            0.62 * mid.1 + 0.38 * on.1,
            mid.2 + 78.0 + lift,
        );
        let over = (on.0 + 0.24 * (on.0 - mid.0), on.1 + 0.24 * (on.1 - mid.1), 50.0 + lift);
        let (dx, dy, dh) = (over.0 - from.0, over.1 - from.1, over.2 - from.2);
        let long = (dx * dx + dy * dy + dh * dh).sqrt().max(1.0);
        let mut t = Tool::sized(Place::axis(behind(between(from, over, 0.5), -80.0), (dx, dy, dh)), k);
        let half = 0.5 * long + 16.0;
        t.taper(&[(-half, 0.0), (half, 0.0)], 14.0, 10.0, STICK)
            .dot((half, 0.0), 17.0, STICK);
        fist(&mut t, (-half + 26.0, 0.0), 24.0, dmath::PI);
        fx.tool(t);
        if b > -0.07 && b < last + 0.3 {
            let trail: Vec<P3> = (0..7)
                .map(|i| {
                    let q = line.at((b - 0.03 * f64::from(i)).clamp(-0.07, last + 0.09));
                    up((q.0, q.1 + 30.0), 62.0)
                })
                .collect();
            fx.trail(&trail, 34.0, WHITE, 0.5);
        }
    }
    // trrrrat: a white spark on each of them
    for (i, &(v, at)) in line.who.iter().enumerate() {
        let on = b - RATTLES * i as f64;
        let age = on * s.beat;
        let seed = u64::from(p.sn) + 3 * i as u64;
        fx.blow(up((at.0, at.1 + 20.0), 74.0), None, DRUMSKIN, 1.1, age, seed);
        fx.star(up((at.0, at.1 + 44.0), 70.0), 58.0, GOLD, age, seed + 1);
        fx.shock(at, 120.0, seg(age, 0.0, 0.4), STICK);
        fx.dust(at, 60.0, seg(on, 0.2, 1.0), seed + 2);
        if s.there(v) {
            dizzy(
                fx,
                s.top(v),
                0.6 * on + 0.3 * i as f64,
                there(on, 0.35, 1.5, 0.25),
                GOLD,
            );
        }
    }
}

// ---- DRUM ROLL

const WATER: V3 = [70.0, 190.0, 255.0];
const TUB: V3 = [36.0, 96.0, 226.0];

/// From when to when it rolls, and when it dives.
const ROLLS: f64 = -3.7;
const HUSH: f64 = -0.62;
const LEAPS: f64 = -0.46;

/// How high the ladder is over the floor.
fn ladder_top(s: &Scene, at: (f64, f64)) -> f64 {
    (headroom(s, up(at, 0.0)) - 2.0 * MID - 14.0).clamp(90.0, 250.0)
}

/// How far up the ladder it is in beat `b`: a third with each beat.
fn rungs(b: f64) -> f64 {
    [-3.0, -2.0, -1.0]
        .iter()
        .map(|&t| spring(seg(b, t - 0.35, t)))
        .sum::<f64>()
        / 3.0
}

fn climbs(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("dives") else { return Body::SAME };
    let &[from, tub] = told.sq.as_slice() else {
        return Body::SAME;
    };
    if told.who.first() != Some(&who) {
        // a cold shower for whoever stands beside it
        if told.who.contains(&who) && b > 0.0 && b < 1.8 {
            let k = 1.0 - seg(b, 0.2, 1.8);
            return Body {
                roll: 10.0 * k * wave(4.0 * b),
                squash: (1.0 + 0.12 * hop(b, 0.0, 0.4), 1.0 - 0.14 * hop(b, 0.0, 0.4)),
                tint: [1.0 - 0.45 * k, 1.0 - 0.1 * k, 1.0 + 0.3 * k],
                ..Body::SAME
            };
        }
        return Body::SAME;
    }
    if b >= 0.0 || b < -3.6 {
        return Body::SAME;
    }
    let (from, tub, now) = (s.at(from), s.at(tub), s.foot(who));
    let high = ladder_top(s, from);
    let mut its = Body {
        ring: 1.0 - seg(b, -3.4, -3.1),
        ..Body::SAME
    };
    let at = if b < LEAPS {
        // hand over hand, and up there it would rather go down again
        let climbing = [-3.0, -2.0, -1.0]
            .iter()
            .map(|&t| hop(b, t - 0.35, t))
            .fold(0.0, f64::max);
        let side = if (b + 0.4).floor().rem_euclid(2.0) < 0.5 {
            1.0
        } else {
            -1.0
        };
        let afraid = seg(b, -0.95, -0.85) * (1.0 - seg(b, LEAPS - 0.1, LEAPS));
        its.roll = 14.0 * side * climbing + 5.0 * afraid * wave(9.0 * b);
        its.squash = (
            1.0 - 0.08 * climbing + 0.1 * afraid,
            1.0 + 0.12 * climbing - 0.12 * afraid,
        );
        up(from, high * rungs(b))
    } else {
        // head first
        let u = seg(b, LEAPS, 0.0);
        let side = if tub.0 >= from.0 { 1.0 } else { -1.0 };
        its.roll = 180.0 * side * eo(seg(u, 0.0, 0.7));
        its.squash = (1.0 - 0.16 * u, 1.0 + 0.22 * u);
        Throw::new(up(from, high), up(tub, 0.0), 60.0).in_view(s, MID).at(u)
    };
    its.by = (at.0 - now.0, at.1 - now.1, at.2);
    its
}

fn drum_roll(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    // the stage goes dim
    let dim = 0.55 * there(b, -3.7, 0.12, 0.4);
    fx.out.dark = fx.out.dark.max(dim);
    let mut it = Sergeant::on(s, p.who, b, -3.95, 2.3);
    if (ROLLS..HUSH).contains(&b) {
        // a blur of sticks
        it.lean = 0.0;
        it.boots = (0.0, 0.0);
        for ghost in [0.0, 0.33, 0.66] {
            let mut blur = Sergeant::on(s, p.who, b, -3.95, 2.3);
            blur.lean = 0.0;
            blur.boots = (0.0, 0.0);
            let k = |n: f64| 0.75 * bump((7.0 * b + ghost + n).rem_euclid(1.0));
            blur.hands = [Hand::over_the_hat(-1.0, k(0.0)), Hand::over_the_hat(1.0, k(0.5))];
            blur.press = 0.7;
            if ghost < 0.5 {
                blur.sticks(fx);
            } else {
                blur.draw(fx);
            }
        }
    } else {
        // not a sound, both sticks up; then the last stroke
        let hush = seg(b, HUSH, HUSH + 0.15) * (1.0 - ei(seg(b, -0.12, 0.0)));
        let cheers = spring(seg(b, 0.35, 0.8)) * (1.0 - seg(b, 1.6, 2.0));
        let up = hush.max(cheers);
        it.hands = [Hand::over_the_hat(-1.0, 1.15 * up), Hand::over_the_hat(1.0, 1.15 * up)];
        it.press = hop(b, -0.02, 0.25);
        if b < 0.0 {
            (it.lean, it.boots) = (0.0, (0.0, 0.0));
        }
        it.draw(fx);
    }
    let Some(told) = p.told("dives") else { return };
    let &[from, tub] = told.sq.as_slice() else { return };
    let (from, tub) = (s.at(from), s.at(tub));
    let grows = spring(seg(b, -3.7, -3.2)) * (1.0 - ei(seg(b, 0.1, 0.5)));
    ladder(fx, s, from, tub, grows, b);
    // a light that follows it up
    if b < 0.0 {
        spotlight(
            fx,
            if b < LEAPS {
                from
            } else {
                along(from, tub, seg(b, LEAPS, 0.0))
            },
            0.26 * dim / 0.55,
        );
    }
    // the tub comes down out of the air, and waits
    if (-3.6..0.0).contains(&b) {
        let falls = 1.0 - ei(seg(b, -3.6, -3.2));
        let lands = hop(b, -3.21, -2.9);
        let at = up(tub, 260.0 * falls);
        washtub(fx, s, at, (1.0 + 0.16 * lands, 1.0 - 0.2 * lands), 0.0, false);
        washtub(fx, s, at, (1.0 + 0.16 * lands, 1.0 - 0.2 * lands), 0.0, true);
        fx.dust(tub, 70.0, seg(b, -3.2, -2.5), u64::from(p.sn) + 4);
    }
    if b < 0.0 {
        return;
    }
    // SPLASH: a crown of water
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    fx.blow(up((tub.0, tub.1 - 26.0), 40.0), None, WATER, 1.3, age, seed);
    fx.shock(tub, 210.0, seg(age, 0.0, 0.5), WATER);
    crown(fx, tub, seg(b, 0.0, 0.66), 1.0, p.sn);
    fx.splash(up(tub, 50.0), age, 1.1, 16, 420.0, WATER, seed + 1);
}

/// A crown of water that rises out of the tub at `at`, `u` of the way through, `size` big.
fn crown(fx: &mut Fx, at: (f64, f64), u: f64, size: f64, seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    const TONGUES: u32 = 9;
    let high = 156.0 * size * bump(0.16 + 0.66 * eo(u));
    let thin = 1.0 - ei(seg(u, 0.25, 0.95));
    for i in 0..TONGUES {
        let a = dmath::TAU * f64::from(i) / f64::from(TONGUES) + 0.35;
        let (c, sn) = (dmath::cos(a), dmath::sin(a));
        // (those at the back behind it, those in front before it)
        let place = Place::facing(up((at.0, at.1 + 46.0 * sn), 30.0), 0.0);
        let mut t = Tool::new(place);
        let tall = high * (0.75 + 0.4 * dice(seed, 60 + u64::from(i)));
        let out = 30.0 + 36.0 * eo(u);
        let foot = (34.0 * size * c, 0.0);
        let mid = ((foot.0 + 0.55 * out * c) * size, 0.62 * tall);
        let tip = ((foot.0 + 1.15 * out * c) * size, tall);
        let thick = 21.0 * size * thin;
        if thick < 1.0 {
            continue;
        }
        t.taper(&[foot, mid, tip], thick, 0.16 * thick, WATER)
            .taper(
                &[(foot.0, 6.0), (0.92 * mid.0, 0.8 * mid.1)],
                0.3 * thick,
                0.12 * thick,
                WHITE,
            )
            .flat()
            .dot((tip.0 + 9.0 * c, tip.1 + 20.0 + 20.0 * u), 0.42 * thick, WATER);
        fx.tool(t);
    }
}

/// A ladder with red and white rails at floor point `at` with a board at its top towards the tub: `k` of it is up.
fn ladder(fx: &mut Fx, s: &Scene, at: (f64, f64), tub: (f64, f64), k: f64, b: f64) {
    if k < 0.04 {
        return;
    }
    const RED_RAIL: V3 = [236.0, 40.0, 48.0];
    let high = ladder_top(s, at) / std::f64::consts::SQRT_2 * k;
    let sways = 0.016 * wave(5.0 * b) * (1.0 + rungs(b));
    let mut t = Tool::new(Place::facing(up((at.0, at.1 - 34.0), 0.0), sways));
    // (its foot is behind the ball, so that much lower on the page)
    let y = |v: f64| v - 24.0;
    let n = (high / 23.0).round().max(2.0) as u32;
    let part = (high + 10.0) / f64::from(n);
    for i in 0..n {
        let (a, z) = (y(part * f64::from(i)), y(part * f64::from(i + 1)));
        t.rod(
            (-29.0, a + 0.6 * part),
            (29.0, a + 0.6 * part),
            4.5,
            [255.0, 220.0, 120.0],
        );
        for side in [-1.0, 1.0] {
            let col = if (i % 2 == 0) == (side > 0.0) { RED_RAIL } else { WHITE };
            t.slab(
                &[
                    (30.0 * side - 5.5, a),
                    (30.0 * side - 5.5, z),
                    (30.0 * side + 5.5, z),
                    (30.0 * side + 5.5, a),
                ],
                col,
            );
        }
    }
    let side = if tub.0 >= at.0 { 1.0 } else { -1.0 };
    let top = y(high + 10.0);
    t.slab(
        &[
            (-40.0 * side, top),
            (-40.0 * side, top + 9.0),
            (78.0 * side, top + 9.0),
            (78.0 * side, top),
        ],
        [60.0, 200.0, 220.0],
    );
    fx.tool(t);
}

/// A light from high above on the floor point `on`, `k` bright.
fn spotlight(fx: &mut Fx, on: (f64, f64), k: f64) {
    let (x, y) = (on.0, on.1 - 62.0);
    // (its foot is round: a wide oval on the floor)
    let mut pane = vec![(x - 26.0, y, 760.0), (x + 26.0, y, 760.0)];
    pane.extend((0..=8).map(|i| {
        let a = dmath::PI * f64::from(i) / 8.0;
        (x + 92.0 * dmath::cos(a), y, 0.0 - 46.0 * dmath::sin(a))
    }));
    fx.panes(
        (x, y, 40.0),
        bf_picture::dive::air::Panes {
            edge: Vec::new(),
            panes: vec![(pane, [255.0, 240.0, 190.0], k)],
            glint: 0.0,
        },
    );
}

/// The page at `at` that is `by` farther from the camera, and how much bigger things on it have to be: it is seen at the same
/// place and in the same size. (Without this what lies nearer moves away from the middle of the picture: two halves of one
/// thing come apart.)
fn layer(s: &Scene, at: P3, by: f64, roll: f64) -> (Place, f64) {
    let whole = s.geo.whole();
    let view = s.geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
    let to = behind(at, by);
    let (p, q) = (view.to_screen(at.0, at.1, at.2), view.to_screen(to.0, to.1, to.2));
    let (near, far) = (view.px_per_unit(at.0, at.1, at.2), view.px_per_unit(to.0, to.1, to.2));
    let back = Place::facing(to, 0.0).point(((p.0 - q.0) / far, (q.1 - p.1) / far));
    (Place::facing(back, roll), near / far)
}

/// A little blue tub full of water with its foot at `at`: the back of it, or its front, which hides whoever sits in it.
fn washtub(fx: &mut Fx, s: &Scene, at: P3, squash: (f64, f64), roll: f64, front: bool) {
    let (w, h) = (58.0 * squash.0, 34.0 * squash.1);
    const FLAT: f64 = 24.0;
    let arc = |k: f64, y: f64| -> Vec<(f64, f64)> {
        let a = |i: u32| dmath::PI * f64::from(i) / 10.0;
        (0..=10)
            .map(|i| (-k * w * dmath::cos(a(i)), y - k * FLAT * dmath::sin(a(i))))
            .collect()
    };
    if !front {
        let (page, k) = layer(s, at, 30.0, roll);
        let mut t = Tool::sized(page, k);
        t.oval((0.0, h), w + 4.0, FLAT + 4.0, mix(TUB, WHITE, 0.45))
            .oval((0.0, h), w - 5.0, FLAT - 4.0, WATER)
            .oval((-16.0, h + 6.0), 14.0, 4.0, WHITE);
        fx.tool(t);
        return;
    }
    let (page, k) = layer(s, at, -30.0, roll);
    let mut t = Tool::sized(page, k);
    let mut shell = arc(1.0, h);
    shell.extend(arc(0.86, -4.0).into_iter().rev());
    t.slab(&shell, TUB);
    let mut band = arc(0.965, 0.66 * h);
    band.extend(arc(0.925, 0.36 * h).into_iter().rev());
    t.slab(&band, BRASS)
        .taper(&arc(1.03, h), 5.5, 5.5, mix(TUB, WHITE, 0.45));
    fx.tool(t);
}

/// It sits in the tub up to its ears, and turns the right way up again.
fn sits_in_it(it: &Stay, b: f64) -> Body {
    if b < 0.0 || b >= it.goes {
        return Body::SAME;
    }
    let dips = hop(b, 0.0, 0.7);
    Body {
        // (never so deep that it is seen under the tub)
        by: (0.0, 0.0, -13.0 - 22.0 * dips + 4.0 * wave(0.5 * b)),
        roll: 180.0 * (1.0 - spring(seg(b, 0.7, 1.5))) + 5.0 * wave(0.5 * b),
        ring: 0.0,
        ..Body::SAME
    }
}

fn in_the_tub(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    let seed = u64::from(it.id) * 13;
    // (who went out over the splash leaves it empty: it stands there for a moment more)
    let gone = b - if it.goes < 0.5 { 0.9 } else { it.goes };
    if gone < 0.0 {
        // it slops with every beat
        let k = 0.05 * bump(b.rem_euclid(1.0)) + 0.2 * hop(b, 0.0, 0.5);
        washtub(fx, s, up(at, 0.0), (1.0 + k, 1.0 - k), 0.0, false);
        washtub(fx, s, up(at, 0.0), (1.0 + k, 1.0 - k), 0.0, true);
        for i in 0..3u32 {
            // drops over the edge now and then
            let t = (b - 1.0 - f64::from(i) / 3.0).rem_euclid(1.0);
            if b > 1.2 {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let from = (at.0 + 40.0 * side, at.1 + 30.0, 44.0);
                let to = (at.0 + (80.0 + 10.0 * f64::from(i)) * side, at.1 + 40.0, 4.0);
                drop(fx, Throw::new(from, to, 26.0).at(t), 10.0 * (1.0 - 0.7 * t));
            }
        }
        return;
    }
    // out it climbs: the tub tips over, empty
    if gone < 1.1 {
        let tips = eo(seg(gone, 0.0, 0.5));
        let left = 1.0 - ei(seg(gone, 0.6, 1.1));
        let at3 = up((at.0 + 24.0 * tips, at.1), 16.0 * bump(tips));
        washtub(fx, s, at3, (left, left), 0.9 * tips, false);
        washtub(fx, s, at3, (left, left), 0.9 * tips, true);
        crown(fx, (at.0 + 50.0 * tips, at.1 + 10.0), seg(gone, 0.1, 0.8), 0.4, it.id);
        fx.splash(up(at, 30.0), gone * s.beat, 0.6, 9, 260.0, WATER, seed);
    }
}
