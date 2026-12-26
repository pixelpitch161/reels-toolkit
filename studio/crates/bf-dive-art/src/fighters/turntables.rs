//! Turntables, the stage is the record: a giant record on the floor with a needle for whoever rides under it, headphones with a
//! stack of records growing on them, a tape that runs back, and a bass that is a fish.

use bf_picture::dive::tricks::Bar;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

const LIME: V3 = [176.0, 238.0, 36.0];
const VINYL: V3 = [34.0, 31.0, 46.0];
const GROOVE: V3 = [80.0, 77.0, 102.0];
const SILVER: V3 = [214.0, 222.0, 236.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => scratch(fx, s, p, b),
        Slot::Lv2 => silent_disco(fx, s, p, b),
        Slot::Lv3 => rewind(fx, s, p, b),
        Slot::Low => bass_drop(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => riding(s, p, b, who),
        Slot::Lv2 => at_the_disco(s, p, b, who),
        Slot::Lv3 => rewound(s, p, b, who),
        Slot::Low => under_the_bass(s, p, b, who),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "phones" => phones_on(fx, s, it, b),
        "fish" => flopping(fx, s, it, b),
        _ => {}
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "phones" => nodding(it, b, who),
        "fish" => flopped_on(it, b, who),
        _ => Body::SAME,
    }
}

/// A record `r` in radius on `page`, turned by `spin`.
fn record(page: Place, r: f64, spin: f64) -> Tool {
    labelled(page, r, spin, LIME)
}

/// The same with a label in this colour.
fn labelled(page: Place, r: f64, spin: f64, label: V3) -> Tool {
    let mut t = Tool::new(page);
    let mid = (0.0, 0.0);
    t.oval(mid, r, r, VINYL);
    for (out, col) in [(0.86, GROOVE), (0.79, VINYL), (0.66, GROOVE), (0.59, VINYL)] {
        t.oval(mid, out * r, out * r, col).flat();
    }
    // the light on it
    for a in [spin, spin + dmath::PI] {
        let on = |da: f64, k: f64| polar(mid, a + da, k * r);
        t.slab(
            &[on(-0.2, 0.42), on(-0.2, 0.93), on(0.2, 0.93), on(0.2, 0.42)],
            mix(VINYL, WHITE, 0.38),
        )
        .flat();
    }
    t.oval(mid, 0.40 * r, 0.40 * r, label).flat();
    let on = |k: f64| polar(mid, spin + 1.2, k * r);
    t.rod(on(0.18), on(0.30), 0.05 * r, mix(label, INK, 0.75))
        .flat()
        .dot(mid, 0.07 * r, INK)
        .flat();
    t
}

// ---- Scratch

/// How big the record is.
const RIM: f64 = 252.0;
/// How many degrees before the needle the first one stands, and how long the record takes from there to a quarter: as in the rules.
const FIRST: f64 = 26.0;
const JERK: f64 = 0.4;

/// The record: its middle, where the needle comes down (radians on the floor), and whether it turns with the clock (1) or against
/// it (-1).
struct Deck {
    mid: (f64, f64),
    needle: f64,
    side: f64,
    riders: Vec<Rider>,
}

/// Who rides on it: from which angle, how far round, and how far out it is before and after that.
struct Rider {
    who: usize,
    from: f64,
    round: f64,
    out: (f64, f64),
}

fn deck(s: &Scene, p: &Played) -> Option<Deck> {
    let t = p.told("record")?;
    let mid = s.at(*t.sq.first()?);
    let side = if t.n >= 1000.0 { -1.0 } else { 1.0 };
    let rides = p.all("rides").filter_map(|r| {
        let (a, z) = (s.at(*r.sq.first()?), s.at(*r.sq.get(1)?));
        let from = angle(mid, a);
        let on = side * (angle(mid, z) - from);
        Some(Rider {
            who: *r.who.first()?,
            from,
            round: (on + 0.02).rem_euclid(dmath::TAU) - 0.02,
            out: (dist(mid, a), dist(mid, z)),
        })
    });
    Some(Deck {
        mid,
        needle: t.n.rem_euclid(1000.0).to_radians(),
        side,
        riders: rides.collect(),
    })
}

/// How many degrees the record has turned at beat `b`: a little back first, and then a jerk that has the first one under the
/// needle right on the big beat.
fn turned(b: f64) -> f64 {
    const BACK: f64 = -12.0;
    if b < -0.25 {
        BACK * eo(seg(b, -0.75, -0.35))
    } else if b < 0.0 {
        let u = seg(b, -0.25, 0.0);
        lerp(BACK, FIRST, u * u)
    } else {
        let u = 1.0 - seg(b, 0.0, JERK);
        lerp(FIRST, 92.0, 1.0 - u * u) - 2.0 * eo(seg(b, JERK, JERK + 0.2))
    }
}

impl Rider {
    /// Where it is at beat `b`. (Where the floor ends the record turns on under it.)
    fn at(&self, deck: &Deck, b: f64) -> (f64, f64) {
        let on = turned(b).to_radians().min(self.round);
        let u = if self.round > 0.01 {
            (on / self.round).clamp(0.0, 1.0)
        } else {
            0.0
        };
        polar(deck.mid, self.from + deck.side * on, lerp(self.out.0, self.out.1, u))
    }

    /// When it goes under the needle, if it does.
    fn scratched(&self, deck: &Deck) -> Option<f64> {
        let far = (deck.side * (deck.needle - self.from) + 0.02).rem_euclid(dmath::TAU) - 0.02;
        let u = (far.to_degrees() - FIRST) / (92.0 - FIRST);
        (far <= self.round + 0.02).then(|| JERK * (1.0 - (1.0 - u.clamp(0.0, 1.0)).sqrt()))
    }
}

/// Everybody who is scratched: when, who, and how far out it is then.
fn scratches(s: &Scene, p: &Played, deck: &Deck) -> Vec<(f64, usize, f64)> {
    let ours = s.ring(p.who);
    let mut all: Vec<(f64, usize, f64)> = (deck.riders.iter())
        .filter(|r| s.ring(r.who) != ours)
        .filter_map(|r| {
            let at = r.scratched(deck)?;
            Some((at, r.who, dist(deck.mid, r.at(deck, at))))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

fn riding(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(deck) = deck(s, p).filter(|_| b > -0.8) else {
        return Body::SAME;
    };
    if who == p.who {
        let dips = hop(b, -0.8, -0.2) + hop(b, -0.05, 0.6);
        return Body {
            turn: deck.side * turned(b),
            squash: (1.0 + 0.06 * dips, 1.0 - 0.08 * dips),
            ..Body::SAME
        };
    }
    let Some(r) = deck.riders.iter().find(|r| r.who == who) else {
        return Body::SAME;
    };
    let (at, foot) = (r.at(&deck, b), s.foot(who));
    let (x0, x1) = (r.at(&deck, b - 0.04).0, r.at(&deck, b + 0.04).0);
    let mut body = Body {
        by: (at.0 - foot.0, at.1 - foot.1, 0.0),
        roll: (0.42 * (x1 - x0)).clamp(-30.0, 30.0),
        ..Body::SAME
    };
    // the needle goes right over it
    if let Some(&(hit, ..)) = scratches(s, p, &deck).iter().find(|x| x.1 == who) {
        let k = hop(b, hit - 0.1, hit + 0.35);
        body.squash = (1.0 + 0.16 * k, 1.0 - 0.20 * k);
        let rock = 1.0 - seg(b, hit + 0.3, hit + 1.4);
        body.roll += 16.0 * wave(1.7 * (b - hit)) * rock * f64::from(u8::from(b > hit));
    }
    body
}

fn scratch(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(deck) = deck(s, p) else { return };
    // (it comes along under its feet, and is as big as it gets where they stop)
    let mid = if b < -1.0 { s.foot(p.who) } else { deck.mid };
    let big = 0.34 * spring(seg(b, -2.8, -2.3)) + 0.66 * eo(seg(b, -1.5, -0.95));
    let k = big * (1.0 - ei(seg(b, 1.5, 2.0)));
    if k > 0.0 {
        floor_record(fx, mid, RIM * k, deck.side * turned(b).to_radians(), b);
    }
    let hits = scratches(s, p, &deck);
    // the marks it leaves run on with the record, and the air behind the riders is torn
    let on = turned(b).to_radians();
    let fades = 1.0 - seg(b, 0.8, 1.6);
    if b > -0.3 {
        for &(at, _, out) in &hits {
            let far = (on - turned(at - 0.12).to_radians()).max(0.0);
            let (a0, a1) = (deck.needle, deck.needle + deck.side * far);
            fx.floor()
                .arc(mid, out, 9.0, a0.min(a1), a0.max(a1), WHITE, 0.95 * fades);
        }
    }
    let fast = seg(b, -0.2, 0.0) * (1.0 - seg(b, 0.2, 0.6));
    if fast > 0.0 {
        for (i, r) in deck.riders.iter().enumerate() {
            let at = r.at(&deck, b);
            let (a, out) = (angle(mid, at), dist(mid, at));
            let far = deck.side * 0.62 * fast * (1.0 + 0.1 * wave(0.3 * i as f64));
            let (a0, a1) = (a - far, a - 0.25 * deck.side);
            fx.arc3(up(mid, MID - 12.0), out, a0.min(a1), a0.max(a1), 15.0, LIME, 0.9 * fast);
            fx.arc3(up(mid, MID + 16.0), out, a0.min(a1), a0.max(a1), 9.0, WHITE, 0.9 * fast);
        }
        for i in 0..3 {
            let a = deck.needle + deck.side * (on + 2.1 * f64::from(i));
            let (a0, a1) = (a, a - deck.side * 0.9 * fast);
            fx.light()
                .arc(mid, 236.0, 12.0, a0.min(a1), a0.max(a1), LIME, 0.8 * fast);
        }
    }
    tone_arm(fx, s, p.one, &deck, &hits, b);
    for (i, &(at, who, out)) in hits.iter().enumerate() {
        if b < at {
            continue;
        }
        let (age, seed) = ((b - at) * s.beat, u64::from(p.sn) * 3 + i as u64);
        let (x, y) = polar(deck.mid, deck.needle, out);
        let spot = (x, y + 8.0, 2.0 * MID + 4.0);
        let way = deck.needle + deck.side * 0.5 * dmath::PI;
        fx.blow(spot, Some(way), LIME, if i == 0 { 1.25 } else { 0.95 }, age, seed);
        fx.sparks(spot, GOLD, 22, age, seed);
        // three white scratches right over its glass
        let k = seg(b, at + 0.02, at + 0.1) * (1.0 - seg(b, at + 1.7, at + 2.2));
        if k > 0.0 && s.there(who) {
            let (x, y, h) = s.mid(who);
            let mut line = Tool::sized(Place::facing((x, y + 34.0, h + 34.0), 0.0), k);
            for (off, half) in [(-15.0, 19.0), (0.0, 30.0), (15.0, 21.0)] {
                // (each from the upper left down to the right, thin at its ends)
                let at = |far: f64, out: f64| (0.7 * (far + off + out), 0.7 * (off + out - far));
                line.slab(
                    &[
                        at(-half, 0.0),
                        at(-0.2 * half, 3.6),
                        at(half, 0.0),
                        at(0.1 * half, -3.6),
                    ],
                    WHITE,
                )
                .flat();
            }
            fx.tool(line);
        }
    }
}

/// The record on the floor round `mid`, `r` in radius, turned by `spin` on beat `b`.
fn floor_record(fx: &mut Fx, mid: (f64, f64), r: f64, spin: f64, b: f64) {
    let k = r / RIM;
    let mut pen = fx.floor();
    pen.disc(mid, r + 9.0 * k, INK, 1.0);
    pen.ring(mid, r + 2.0 * k, 9.0 * k, SILVER, 1.0);
    pen.disc(mid, r - 3.0 * k, VINYL, 1.0);
    for (i, out) in [108.0, 126.0, 144.0, 162.0, 180.0, 198.0, 216.0, 232.0]
        .into_iter()
        .enumerate()
    {
        let wide = if i % 3 == 0 { 5.0 } else { 3.0 };
        pen.ring(mid, out * k, wide * k, GROOVE, 0.85);
    }
    // what turns with it: the light on it, and its label
    let on = |a: f64, out: f64| polar(mid, spin + a, out * k);
    for (a, wide, much) in [
        (0.5, 0.20, 0.42),
        (0.5 + dmath::PI, 0.20, 0.42),
        (2.1, 0.09, 0.25),
        (2.1 + dmath::PI, 0.09, 0.25),
    ] {
        let line: Vec<(f64, f64)> = (0..=4)
            .map(|i| on(a + lerp(-wide, wide, f64::from(i) / 4.0), 243.0))
            .chain([on(a + 0.6 * wide, 92.0), on(a - 0.6 * wide, 92.0)])
            .collect();
        pen.poly(&line, WHITE, much);
    }
    pen.disc(mid, 90.0 * k, INK, 1.0);
    pen.disc(mid, 85.0 * k, LIME, 1.0);
    let dark = mix(LIME, INK, 0.72);
    pen.arc(mid, 72.0 * k, 9.0 * k, spin + 0.3, spin + 1.5, dark, 1.0);
    pen.arc(mid, 72.0 * k, 9.0 * k, spin + 2.4, spin + 3.0, dark, 1.0);
    pen.arc(mid, 72.0 * k, 9.0 * k, spin + 3.9, spin + 5.6, dark, 1.0);
    // the dots on the rim of the platter
    for i in 0..24 {
        let at = on(f64::from(i) * dmath::TAU / 24.0, RIM + 2.0);
        fx.light().disc(at, 4.0 * k, LIME, 0.9);
    }
    let tick = 1.0 - seg(b, -1.0, -0.4);
    if b >= -1.0 {
        fx.light().ring(mid, r, 14.0, LIME, 0.8 * tick);
    }
}

/// The silver arm: it stands on a corner of the deck, swings out, puts its needle down one beat before the big one, bumps over
/// everybody who rides under it, and swings back.
fn tone_arm(fx: &mut Fx, s: &Scene, one: f64, deck: &Deck, hits: &[(f64, usize, f64)], b: f64) {
    let k = there(b, -2.4, 1.9, 0.35);
    let Some(&(_, _, first)) = hits.first().filter(|_| k > 0.0) else {
        return;
    };
    // the corner of the deck that is on the stage, with nobody on it, and nearest to the needle
    let corners = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let at = |c: (f64, f64)| (deck.mid.0 + 216.0 * c.0, deck.mid.1 + 216.0 * c.1);
    let good = |c: (f64, f64)| {
        let q = at(c);
        let far = (angle(deck.mid, q) - deck.needle).rem_euclid(dmath::TAU);
        let far = far.min(dmath::TAU - far);
        let taken = s.nearest(q, 9999.0, |v| dist(s.foot_at(v, one), q) > 70.0).is_some();
        f64::from(u8::from(s.geo.holds(q))) * 4.0 - f64::from(u8::from(taken)) * 1.5 - far - 0.2 * c.1
    };
    let post = at(corners
        .into_iter()
        .max_by(|&a, &b| good(a).total_cmp(&good(b)))
        .unwrap_or(corners[2]));
    // how far out the needle is: from one to the next
    let mut out = first;
    for w in hits.windows(2) {
        out = lerp(out, w[1].2, seg(b, w[0].0 + 0.03, w[1].0.max(w[0].0 + 0.05)));
    }
    let down = polar(deck.mid, deck.needle, out);
    let away = (1.0 - eo(seg(b, -2.1, -1.25))) + ei(seg(b, 0.9, 1.5));
    let (long, way) = (dist(post, down), angle(post, down));
    let turn = if dmath::sin(way - angle(post, deck.mid)) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let way = way + turn * 1.15 * away;
    let tip = polar(post, way, long);
    // its height: in the groove, or on the glass of who is under it
    let mut rests: f64 = 5.0;
    for r in &deck.riders {
        let d = dist(r.at(deck, b), tip);
        if d < 46.0 {
            rests = rests.max(MID + (46.0 * 46.0 - d * d).sqrt());
        }
    }
    let lifted = (1.0 - ei(seg(b, -1.3, -1.0))).max(eo(seg(b, 0.7, 1.0)));
    let h = lerp(rests, 112.0, lifted);
    const HIGH: f64 = 100.0;
    let top = up(post, HIGH * k);
    fx.floor().disc(post, 36.0 * k, INK, 0.9);
    fx.floor().disc(post, 30.0 * k, mix(SILVER, INK, 0.45), 1.0);
    fx.floor().ring(post, 24.0 * k, 5.0, LIME, 1.0);
    fx.pipe(
        &[
            (up(post, 0.0), 13.0 * k),
            (up(post, 0.5 * HIGH * k), 11.0 * k),
            (top, 11.0 * k),
        ],
        SILVER,
        0.4,
    );
    // the weight behind, the bent tube, and the shell with the needle
    let shell = up(polar(post, way, long - 26.0), h + 30.0);
    let bend = polar((0.0, 0.0), way + 0.5 * dmath::PI, 24.0 * turn);
    let tube: Vec<(P3, f64)> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            let (x, y, h) = between(top, shell, u);
            let k1 = bump((1.3 * u - 0.3).max(0.0));
            ((x + bend.0 * k1, y + bend.1 * k1, h + 16.0 * bump(u)), 6.5 * k)
        })
        .collect();
    let back = up(polar(post, way, -48.0), HIGH * k + 4.0);
    fx.pipe(&[(top, 7.0 * k), (back, 7.0 * k)], SILVER, 0.4);
    let weight = up(polar(post, way, -34.0), HIGH * k + 3.0);
    fx.pipe(&[(weight, 17.0 * k), (back, 17.0 * k)], mix(VINYL, WHITE, 0.12), 0.25);
    fx.pipe(&tube, SILVER, 0.45);
    let nose = up(tip, h + 20.0);
    let dir = (nose.0 - shell.0, nose.1 - shell.1, nose.2 - shell.2);
    let mut head = Tool::sized(Place::axis(between(shell, nose, 0.6), dir), k);
    head.slab(
        &[
            (-24.0, -11.0),
            (-24.0, 11.0),
            (18.0, 13.0),
            (26.0, 6.0),
            (26.0, -6.0),
            (18.0, -13.0),
        ],
        VINYL,
    )
    .slab(&[(-6.0, -12.0), (-6.0, 12.0), (8.0, 12.5), (8.0, -12.5)], LIME)
    .flat();
    fx.tool(head);
    let mut needle = Tool::sized(Place::facing(up(tip, h + 10.0), 0.0), k);
    needle.slab(&[(-6.5, 12.0), (6.5, 12.0), (0.0, -13.0)], WHITE);
    fx.tool(needle);
    // tick
    if let Some(u) = after(b, -1.0, 0.5) {
        fx.star(up(tip, 10.0), 26.0, LIME, (b + 1.0) * s.beat, 5);
        fx.ring3(up(tip, 6.0), 16.0 + 46.0 * eo(u), 7.0 * (1.0 - u), WHITE, 1.0 - u);
    }
}

// ---- SILENT DISCO

/// When the headphones leave their owner's head, beats.
const THROWN: f64 = -0.8;

/// The lime headphones on a head that has its middle at `mid`, leaning by `roll` and open by `wide` (1: as they sit).
fn headphones(fx: &mut Fx, mid: P3, roll: f64, wide: f64, size: f64) {
    if size < 0.05 {
        return;
    }
    let dark = mix(LIME, INK, 0.45);
    let far = 45.0 * wide;
    // the band goes over the head behind its brow
    let mut band = Tool::sized(Place::facing(behind(mid, -4.0), roll), size);
    let arc = |r: f64| -> Vec<(f64, f64)> {
        (0..=12)
            .map(|i| {
                let a = dmath::PI * f64::from(i) / 12.0;
                (far * dmath::cos(a) * r, 4.0 + 49.0 * dmath::sin(a) * r)
            })
            .collect()
    };
    band.taper(&arc(1.0), 7.5, 7.5, LIME)
        .taper(&arc(1.03), 2.2, 2.2, WHITE)
        .flat();
    fx.tool(band);
    // and the cups are on its ears
    let mut cups = Tool::sized(Place::facing(behind(mid, -30.0), roll), size);
    for side in [-1.0, 1.0] {
        cups.oval((side * (far - 7.0), -2.0), 9.0, 20.0, mix(VINYL, INK, 0.3))
            .oval((side * (far + 3.0), -2.0), 13.0, 25.0, LIME)
            .oval((side * (far + 6.0), -2.0), 8.0, 17.0, dark)
            .flat()
            .oval((side * (far + 6.5), -2.0), 4.0, 9.0, LIME)
            .flat();
    }
    fx.tool(cups);
}

/// A small mirror ball at `at` that has turned by `turns`, on its string, and its dots of light on the floor round `foot`.
fn mirror_ball(fx: &mut Fx, at: P3, foot: (f64, f64), turns: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let r = 23.0 * k;
    fx.pipe(
        &[(moved(at, (0.0, 0.0, r)), 1.6), (moved(at, (0.0, 0.0, r + 46.0)), 1.6)],
        SILVER,
        0.0,
    );
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, [70.0, 74.0, 104.0]);
    // its little mirrors come round from the left
    for row in -2..=2 {
        let v = f64::from(row) * 0.36;
        let wide = (1.0 - v * v).sqrt();
        for i in 0..7 {
            let a = dmath::TAU * (turns + f64::from(i) / 7.0 + 0.07 * f64::from(row));
            let (x, front) = (dmath::sin(a), dmath::cos(a));
            if front < 0.12 {
                continue;
            }
            let c = (r * x * wide, r * v);
            let (w, h) = (0.17 * r * front.max(0.35), 0.13 * r);
            let lit = dice(i + 9 * (row + 3) as u32, (5.0 * turns).floor() as u64) > 0.84;
            let own = [
                [150.0, 158.0, 190.0],
                [118.0, 124.0, 160.0],
                LIME,
                [186.0, 194.0, 220.0],
                [240.0, 120.0, 206.0],
            ][(i as usize + 2 * (row + 2) as usize) % 5];
            let col = if lit { WHITE } else { own };
            t.slab(
                &[
                    (c.0 - w, c.1 - h),
                    (c.0 - w, c.1 + h),
                    (c.0 + w, c.1 + h),
                    (c.0 + w, c.1 - h),
                ],
                col,
            )
            .flat();
        }
    }
    fx.tool(t);
    fx.glow(at, 34.0, WHITE, 0.5 * k);
    for i in 0..12 {
        let a = dmath::TAU * (f64::from(i) / 12.0 + 0.30 * turns);
        let far = 64.0 + 34.0 * f64::from(i % 3);
        let col = [WHITE, LIME, [255.0, 130.0, 214.0]][(i % 3) as usize];
        fx.light().disc(polar(foot, a, far), 11.0, col, 0.62 * k);
    }
}

fn silent_disco(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    // the lamps go down over the dance floor
    let night = there(b, -2.8, 1.4, 0.6);
    fx.out.dark = fx.out.dark.max(0.42 * night);
    let lamps = fx.lamps();
    lamps.fill([36.0, 14.0, 74.0], night);
    for i in 0..7 {
        let x = -5.6 + (1.6 * f64::from(i) + 1.4 * b).rem_euclid(11.2);
        let col = [LIME, [255.0, 110.0, 206.0], [120.0, 200.0, 255.0]][i as usize % 3];
        lamps.disc((x, 0.45 * wave(0.25 * b + 0.3 * f64::from(i))), 0.42, col, 0.75 * night);
    }
    // it puts them on first, and nods; then they fly over
    let k = spring(seg(b, -2.9, -2.4));
    let nod = 0.12 * wave(0.5 * b);
    if b < THROWN {
        let at = moved(s.mid(p.who), (0.0, 0.0, 3.0 * wave(b).abs()));
        headphones(fx, at, nod, 1.0, k);
        fx.glow(at, 70.0, LIME, 0.3 * k);
    } else if b < 0.0 {
        let u = seg(b, THROWN, 0.0);
        let throw = Throw::new(s.mid(p.who), s.mid(foe), 120.0).in_view(s, 50.0);
        let at = throw.at(u);
        fx.trail(&throw.trail(u, 0.35), 22.0, LIME, 0.8);
        headphones(fx, at, dmath::TAU * u, 1.0 + 0.35 * bump(u), 1.0);
    }
    // the mirror ball comes down over it
    if b < 0.0 {
        let foot = s.foot(foe);
        let hangs = hangs_at(s, foot, 0);
        let down = eo(seg(b, -2.6, -0.6));
        mirror_ball(fx, moved(hangs, (0.0, 0.0, 240.0 * (1.0 - down))), foot, 0.4 * b, down);
        return;
    }
    // clap
    let (x, y, h) = s.mid(foe);
    let age = b * s.beat;
    for side in [-1.0, 1.0] {
        fx.star(
            (x + 58.0 * side, y + 24.0, h + 22.0),
            36.0,
            LIME,
            age,
            u64::from(p.sn) + side as u64,
        );
    }
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.ring3((x, y, h), 50.0 + 70.0 * eo(u), 15.0 * (1.0 - u), LIME, 1.0 - u);
        fx.pool((x, y), 130.0, LIME, 0.8 * (1.0 - u));
    }
}

fn at_the_disco(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it nods in time, and throws them
        let nod = seg(b, -2.6, -2.2) * (1.0 - seg(b, -0.9, -0.7));
        let throw = hop(b, THROWN - 0.15, THROWN + 0.35);
        let beat = 1.0 - b.rem_euclid(1.0);
        return Body {
            by: (0.0, 0.0, 14.0 * throw),
            roll: 9.0 * nod * wave(0.5 * b),
            squash: (1.0 + 0.05 * nod * beat, 1.0 - 0.07 * nod * beat),
            ..Body::SAME
        };
    }
    if Some(who) == p.foe() {
        let clap = hop(b, -0.04, 0.35);
        return Body {
            squash: (1.0 - 0.20 * clap, 1.0 + 0.16 * clap),
            ..Body::SAME
        };
    }
    let _ = s;
    Body::SAME
}

/// How thick a record on the stack is, and how big; and the colours of their labels, so that one sees how many there are.
const THICK: f64 = 14.0;
const DISC: f64 = 35.0;
const LABELS: [V3; 4] = [LIME, [255.0, 96.0, 176.0], [70.0, 196.0, 255.0], [255.0, 176.0, 44.0]];

/// When each record of the stack lands on it. Three to begin with, and up to four for every hit it does not feel.
fn landings(it: &Stay) -> Vec<f64> {
    let mut all = Vec::new();
    for t in it.all("drop") {
        // (the first one waits until the headphones are on)
        let (first, n) = if t.b < 0.1 {
            (0.55, 3)
        } else {
            (0.12, (3.0 * t.n).round().clamp(1.0, 4.0) as u32)
        };
        all.extend((0..n).map(|i| t.b + first + 0.16 * f64::from(i)));
    }
    all.truncate(10);
    all
}

/// Where the mirror ball hangs: over whoever stands on `foot` with `n` records on its head.
fn hangs_at(s: &Scene, foot: (f64, f64), n: usize) -> P3 {
    let h = 2.0 * MID + 62.0 + THICK * n as f64;
    let most = headroom(s, up(foot, 0.0)) - 22.0;
    (foot.0 + 66.0, foot.1, h.min(most))
}

/// How far record `i` of `n` leans over with the stack, `b` beats after that came.
fn sways(i: usize, n: usize, b: f64) -> f64 {
    let u = (i + 1) as f64 / 5.0;
    let much = 3.0 + 2.6 * n as f64;
    much * u * wave(0.5 * b + 0.06 * i as f64)
}

fn phones_on(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    let crash = it.all("crash").next().map_or(it.goes, |t| t.b);
    let lands = landings(it);
    if b < crash {
        if !s.there(who) {
            return;
        }
        let (x, y, h) = s.mid(who);
        let foot = s.foot(who);
        let pulse = 1.0 - b.rem_euclid(1.0);
        // off with them: half a beat before that all is still
        let off = eo(seg(b, crash - 0.42, crash - 0.05));
        let still = seg(b, crash - 0.5, crash - 0.4);
        let up_there = (x - 90.0 * off, y, h + 6.0 + 150.0 * off);
        headphones(
            fx,
            up_there,
            nods(b) * (1.0 - still) - 1.1 * off,
            1.0 + 0.4 * bump(off),
            1.0 + 0.05 * pulse * (1.0 - still),
        );
        // the stack
        let n = lands.iter().filter(|&&l| l <= b).count();
        let base = h + 72.0 - 12.0 * off;
        for (i, &l) in lands.iter().enumerate() {
            let falls = seg(b, l - 0.4, l);
            if falls <= 0.0 {
                continue;
            }
            let drop = 260.0 * (1.0 - falls * falls) + 9.0 * hop(b, l, l + 0.25);
            let lean = sways(i, n.max(1), b) * (1.0 + 0.8 * still);
            let at = (x + lean, y, base + THICK * i as f64 + drop);
            on_the_stack(fx, at, 0.9 * i as f64 + 0.6 * (1.0 - falls), DISC, LABELS[i % 4]);
            if let Some(u) = after(b, l, 0.35) {
                fx.ring3((at.0, at.1, at.2), DISC + 26.0 * eo(u), 6.0 * (1.0 - u), WHITE, 1.0 - u);
            }
        }
        // (its health goes down to its foot: the stack is where that hangs)
        let low = eo(seg(b, 0.1, 0.5));
        let bar = |side: f64| (x + 30.0 * side, y, h + lerp(MID + 12.0, 6.0 - MID, low));
        fx.bar(Bar::of(s, who, bar(-1.0), bar(1.0)));
        let at = hangs_at(s, foot, n);
        mirror_ball(
            fx,
            moved(at, (0.0, 0.0, 220.0 * ei(off))),
            foot,
            0.4 * b * (1.0 - still),
            1.0 - off,
        );
        // thin little notes leak out of them
        let side = if b.div_euclid(1.0).rem_euclid(2.0) < 1.0 {
            1.0
        } else {
            -1.0
        };
        let u = b.rem_euclid(1.0);
        if b > 1.0 && still <= 0.0 && u < 0.8 {
            let at = (x + side * (62.0 + 26.0 * u), y + 10.0, h + 10.0 + 34.0 * u);
            fx.note(at, 20.0 * (1.0 - ei(seg(u, 0.5, 0.8))), LIME, 0.3 * side);
        }
        return;
    }
    // crash
    let late = b - crash;
    let (foot, age) = (s.foot(who), late * s.beat);
    let (x, y) = foot;
    let seed = it.id * 31;
    let much = (lands.len() as f64 / 6.0).clamp(0.6, 1.5);
    let low = (x, y + 6.0, 0.9 * MID);
    fx.blow(
        (x, y + 6.0, 1.5 * MID),
        None,
        LIME,
        1.0 + 0.5 * much,
        age,
        u64::from(seed),
    );
    fx.shock(foot, 150.0 + 60.0 * much, seg(late, 0.0, 0.7), LIME);
    for (i, _) in lands.iter().enumerate() {
        let d = |k: u64| dice(seed, 9 * i as u64 + k);
        let gone = 0.9 + 0.5 * d(0);
        let Some(u) = after(late, 0.0, gone) else { continue };
        // each one down to the boards, off to its side, and there it breaks
        let way = (i as f64 + 0.6 * d(1)) * 2.4;
        let to = up(polar(foot, way, 78.0 + 70.0 * d(2)), 8.0);
        let from = (x, y, 2.0 * MID + THICK * i as f64);
        let throw = Throw::new(from, to, 26.0 + 50.0 * d(3));
        let hit = 0.5;
        if u < hit {
            let v = u / hit;
            let page = Place::facing(throw.at(v), 6.0 * v * (d(4) - 0.5)).turned(1.2 * wave(v + d(5)));
            fx.tool(labelled(page, DISC, 9.0 * v, LABELS[i % 4]));
        } else {
            let v = seg(u, hit, 1.0);
            for part in 0..4 {
                let a = way + f64::from(part) * 0.5 * dmath::PI + 0.6;
                let at = up(polar((to.0, to.1), a, 12.0 + 34.0 * eo(v)), 8.0 + 26.0 * bump(v));
                let mut shard = Tool::sized(Place::facing(at, a + 5.0 * v), 1.0 - 0.8 * v);
                shard
                    .slab(&[(0.0, 2.0), (30.0, 6.0), (24.0, 24.0), (6.0, 30.0)], VINYL)
                    .slab(&[(1.0, 3.0), (12.0, 5.0), (4.0, 13.0)], LABELS[i % 4])
                    .flat();
                fx.tool(shard);
            }
        }
    }
    fx.chips(low, None, age, 0.9, 14, 380.0, VINYL, u64::from(seed) + 5);
    fx.chips(low, None, age, 0.8, 7, 330.0, LIME, u64::from(seed) + 6);
}

/// How it leans in time, radians.
fn nods(b: f64) -> f64 {
    0.13 * wave(0.5 * b) * seg(b, 0.4, 1.0)
}

/// One record lying on the stack at `at`: a thick one, with a stripe round its edge in the colour of its label.
fn on_the_stack(fx: &mut Fx, at: P3, spin: f64, r: f64, label: V3) {
    for (down, col) in [(THICK - 3.0, VINYL), (0.55 * THICK, label), (0.3 * THICK, VINYL)] {
        let mut under = Tool::new(Place::level(moved(at, (0.0, 0.0, -down)), 0.0));
        under.oval((0.0, 0.0), r, r, col).flat();
        fx.tool(under);
    }
    fx.tool(labelled(Place::level(at, 0.0), r, spin, label));
}

fn nodding(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    let crash = it.all("crash").next().map_or(it.goes, |t| t.b);
    if b >= crash {
        // flat under all of it, for a moment
        let late = b - crash;
        let flat = eo(seg(late, 0.0, 0.08)) * (1.0 - spring(seg(late, 0.75, 1.2)));
        return Body {
            squash: (1.0 + 0.40 * flat, 1.0 - 0.58 * flat),
            ..Body::SAME
        };
    }
    // it feels nothing: it only nods in time, and dips under each record
    let pulse = (1.0 - b.rem_euclid(1.0)) * seg(b, 0.4, 1.0) * (1.0 - seg(b, crash - 0.5, crash - 0.4));
    let dips: f64 = landings(it).iter().map(|&l| hop(b, l, l + 0.3)).fold(0.0, f64::max);
    Body {
        roll: nods(b).to_degrees(),
        squash: (1.0 + 0.05 * pulse + 0.12 * dips, 1.0 - 0.07 * pulse - 0.14 * dips),
        ..Body::NO_BAR
    }
}

// ---- REWIND

/// When the tape stops at the beginning of that turn, and when it has played it again up to the hit.
const STOPS: f64 = -1.45;
const LIVE: f64 = -0.5;
/// The beats of that turn, counted from this one's big one: where it began, and where its hit is about to come.
const BEGAN: f64 = -7.15;
const COMES: f64 = -4.55;
/// When the record is on its way.
const FLIES: f64 = -0.42;

/// The beat that is seen at beat `b` instead, and how much of a tape it is.
fn tape(b: f64) -> Option<(f64, f64)> {
    if !(-2.9..LIVE).contains(&b) {
        return None;
    }
    if b < STOPS {
        // back, faster and faster
        let u = seg(b, -2.9, STOPS - 0.12);
        return Some((lerp(-3.0, BEGAN, u * (0.6 + 0.4 * u)), 1.0));
    }
    let u = seg(b, STOPS + 0.05, LIVE);
    Some((lerp(BEGAN, COMES, u), 0.35 * (1.0 - u)))
}

fn rewind(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("record").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let one = p.one;
    if let Some((then, much)) = tape(b) {
        fx.play_again(one + then * s.beat);
        fx.tape(much);
        two_arrows(fx, b);
        return;
    }
    if b < LIVE {
        // click
        fx.tape(seg(b, -3.1, -2.9));
        return;
    }
    if b < 0.0 {
        fx.tape(0.5 * (1.0 - seg(b, LIVE, LIVE + 0.12)));
        fx.lamps().fill([10.0, 12.0, 34.0], 1.0 - seg(b, LIVE + 0.1, -0.1));
    }
    let (from, to) = (s.foot_at(p.who, one), s.foot_at(foe, one));
    let way = angle(from, to);
    let hand = up(polar(from, way, 34.0), MID + 16.0);
    let face = up(polar(to, way, -30.0), MID + 10.0);
    let throw = Throw::new(hand, face, 16.0);
    let spin = 14.0 * b;
    if b < FLIES {
        let k = spring(seg(b, LIVE - 0.02, FLIES));
        fx.tool(record(Place::level(hand, 0.0), 40.0 * k, spin));
    } else if b < 0.0 {
        let u = seg(b, FLIES, 0.0);
        fx.trail(&throw.trail(u, 0.45), 34.0, LIME, 0.9);
        fx.trail(&throw.trail(u, 0.30), 14.0, WHITE, 0.9);
        fx.tool(record(Place::level(throw.at(u), 0.0), 40.0, spin));
        fx.lane(from, (throw.at(u).0, throw.at(u).1), 60.0, LIME, 0.5);
    } else {
        // in its face
        let (age, seed) = (b * s.beat, u64::from(p.sn));
        let (at, way) = s.side(foe, from);
        fx.blow(at, Some(way), LIME, 1.4, age, seed);
        fx.chips(at, Some(way + dmath::PI), age, 0.9, 12, 360.0, VINYL, seed);
        fx.chips(at, Some(way + dmath::PI), age, 0.8, 6, 330.0, LIME, seed + 1);
        for (side, turn) in [(-1.0, 1.0), (1.0, -1.0)] {
            let Some(u) = after(b, 0.0, 1.2) else { continue };
            // it is in two halves
            let to = up(polar(to, way + side * 1.75, 118.0), 8.0);
            let at = Throw::new(face, to, 70.0).at(u);
            let page = Place::facing(at, turn * (0.4 + 5.0 * u)).turned(0.9 * wave(u));
            half_record(fx, page, 38.0 * (1.0 - ei(seg(u, 0.75, 1.0))), side);
        }
    }
}

/// Half of a broken record.
fn half_record(fx: &mut Fx, page: Place, r: f64, side: f64) {
    if r < 2.0 {
        return;
    }
    let round = |out: f64| -> Vec<(f64, f64)> {
        (0..=10)
            .map(|i| {
                let a = dmath::PI * (f64::from(i) / 10.0 - 0.5);
                (side * out * r * dmath::cos(a), out * r * dmath::sin(a))
            })
            .chain([
                (side * 0.10 * r * out, 0.4 * r * out),
                (-side * 0.08 * r, 0.0),
                (side * 0.12 * r * out, -0.4 * r * out),
            ])
            .collect()
    };
    let mut t = Tool::new(page);
    t.slab(&round(1.0), VINYL);
    for (out, col) in [(0.84, GROOVE), (0.76, VINYL), (0.40, LIME)] {
        t.slab(&round(out), col).flat();
    }
    fx.tool(t);
}

/// The two arrows of a tape that runs back, on the wall; then the one of a tape that plays.
fn two_arrows(fx: &mut Fx, b: f64) {
    let lamps = fx.lamps();
    lamps.fill([10.0, 12.0, 34.0], 1.0);
    let blink = if b.rem_euclid(0.5) < 0.34 { 1.0 } else { 0.35 };
    let arrow = |x: f64, way: f64| [(x - 0.42 * way, 0.62), (x + 0.42 * way, 0.0), (x - 0.42 * way, -0.62)];
    if b < STOPS {
        lamps
            .slab(&arrow(0.45, -1.0), LIME, blink)
            .slab(&arrow(-0.45, -1.0), LIME, blink);
    } else {
        lamps.slab(&arrow(0.0, 1.0), LIME, 1.0);
    }
}

fn rewound(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(foe) = p.told("record").and_then(|t| t.who.first().copied()) else {
        return Body::SAME;
    };
    if b < LIVE {
        return Body::SAME;
    }
    let (from, to) = (s.foot_at(p.who, p.one), s.foot_at(foe, p.one));
    let way = angle(from, to);
    if who == p.who {
        // it only leans aside
        let k = eo(seg(b, LIVE, -0.2)) * (1.0 - seg(b, 0.7, 1.3));
        let side = if dmath::cos(way) >= 0.0 { -1.0 } else { 1.0 };
        let throw = hop(b, FLIES - 0.1, FLIES + 0.3);
        return Body {
            by: (24.0 * side * k, 0.0, 10.0 * throw),
            roll: side * 30.0 * k,
            ..Body::SAME
        };
    }
    if who != foe {
        return Body::SAME;
    }
    if b < 0.0 {
        // here it comes, just as before
        let k = eo(seg(b, LIVE, -0.1));
        let by = polar((0.0, 0.0), way, -20.0 * k);
        return Body {
            by: (by.0, by.1, 8.0 * wave(b).abs()),
            roll: -dmath::cos(way) * 14.0 * k,
            ..Body::SAME
        };
    }
    let k = eo(seg(b, 0.0, 0.12)) - eo(seg(b, 0.35, 1.2));
    let by = polar((0.0, 0.0), way, 34.0 * k);
    let rock = 20.0 * wave(1.5 * b) * (1.0 - seg(b, 0.1, 1.7));
    Body {
        by: (by.0, by.1, 0.0),
        roll: dmath::cos(way) * 40.0 * k + rock,
        turn: 720.0 * eo(seg(b, 0.0, 1.5)),
        squash: (1.0 - 0.14 * hop(b, 0.0, 0.3), 1.0),
        ..Body::SAME
    }
}

// ---- BASS DROP

const GREEN: V3 = [96.0, 178.0, 62.0];
const FIN: V3 = [52.0, 118.0, 58.0];
const DARK: V3 = [34.0, 82.0, 46.0];
const BELLY: V3 = [240.0, 238.0, 196.0];
const LIPS: V3 = [168.0, 214.0, 98.0];
const WATER: V3 = [130.0, 210.0, 255.0];

/// When it can be seen that it falls.
const DROPS: f64 = -0.34;

/// The bass, three squares long: where its belly touches the boards, which way its head is (1 right, -1 left, and in between it
/// turns round), how far its two ends are bent up (below 0: its back is up), how tall it is against as usual, how far its mouth
/// is open, and how its fins beat.
#[derive(Clone, Copy)]
struct Bass {
    at: P3,
    side: f64,
    bend: f64,
    tall: f64,
    gape: f64,
    flap: f64,
    roll: f64,
    size: f64,
}

impl Bass {
    /// A point of it, `x` ahead of its middle and `y` over that, as it is bent.
    fn on(&self, x: f64, y: f64) -> (f64, f64) {
        let u = x / 150.0;
        let slope = 0.85 * self.bend * u;
        let y = y * self.tall;
        (
            self.side * (x * (1.0 - 0.12 * self.bend.abs()) - y * dmath::sin(slope)),
            62.0 * self.bend * u * u + y * dmath::cos(slope),
        )
    }

    /// Its outline, for its shadow.
    fn outline(&self) -> Vec<(f64, f64)> {
        let mut line = Self::BACK.to_vec();
        line.extend(Self::FRONT);
        line.extend(Self::UNDER);
        line.extend(Self::TAIL);
        line.into_iter().map(|(x, y)| self.on(x, y)).collect()
    }

    const BACK: [(f64, f64); 8] = [
        (-110.0, 9.0),
        (-84.0, 20.0),
        (-52.0, 32.0),
        (-16.0, 41.0),
        (24.0, 45.0),
        (62.0, 43.0),
        (94.0, 37.0),
        (120.0, 29.0),
    ];
    const FRONT: [(f64, f64); 3] = [(136.0, 16.0), (140.0, -4.0), (134.0, -24.0)];
    const UNDER: [(f64, f64); 7] = [
        (112.0, -36.0),
        (78.0, -43.0),
        (36.0, -45.0),
        (-8.0, -42.0),
        (-48.0, -32.0),
        (-84.0, -18.0),
        (-110.0, -9.0),
    ];
    const TAIL: [(f64, f64); 5] = [
        (-128.0, -20.0),
        (-160.0, -46.0),
        (-147.0, 0.0),
        (-160.0, 48.0),
        (-128.0, 22.0),
    ];

    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        // (a little behind who is on the same row, so it hides nobody but in the air)
        let mid = behind(moved(self.at, (0.0, -22.0, 45.0 * self.tall * self.size)), 26.0);
        let mut t = Tool::sized(Place::facing(mid, self.roll), self.size);
        let on = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&(x, y)| self.on(x, y)).collect() };
        let f = self.flap;
        // what is behind it: its tail, its fins, its other eye
        t.slab(
            &on(&[
                (-100.0, 10.0),
                (-128.0, 22.0 + 4.0 * f),
                (-162.0, 48.0 + 9.0 * f),
                (-148.0, 3.0 * f),
                (-162.0, -46.0 + 9.0 * f),
                (-128.0, -20.0 + 4.0 * f),
                (-100.0, -10.0),
            ]),
            FIN,
        );
        for y in [26.0, 0.0, -26.0] {
            t.rod(self.on(-122.0, 0.4 * y), self.on(-144.0, 0.86 * y + 6.0 * f), 1.6, DARK)
                .flat();
        }
        t.slab(
            &on(&[
                (-40.0, 30.0),
                (-40.0, 60.0),
                (-26.0, 50.0),
                (-20.0, 71.0),
                (-6.0, 56.0),
                (2.0, 76.0),
                (14.0, 58.0),
                (24.0, 72.0),
                (34.0, 54.0),
                (50.0, 40.0),
            ]),
            FIN,
        );
        t.slab(&on(&[(-92.0, 14.0), (-98.0, 46.0), (-74.0, 47.0), (-50.0, 30.0)]), FIN);
        t.slab(
            &on(&[(-84.0, -14.0), (-96.0, -42.0), (-72.0, -43.0), (-50.0, -28.0)]),
            FIN,
        );
        t.dot(self.on(113.0, 37.0), 15.0, WHITE)
            .dot(self.on(118.0, 42.0), 6.5, INK)
            .flat();
        // its body
        let mut body = on(&Self::BACK);
        body.extend(on(&Self::FRONT));
        body.extend(on(&Self::UNDER));
        t.slab(&body, GREEN);
        let mut belly = on(&Self::UNDER);
        belly.extend(on(&[
            (-84.0, -11.0),
            (-48.0, -18.0),
            (-8.0, -24.0),
            (36.0, -26.0),
            (78.0, -24.0),
            (110.0, -22.0),
        ]));
        t.slab(&belly, BELLY).flat();
        t.slab(
            &on(&[
                (-76.0, 19.0),
                (-20.0, 35.0),
                (30.0, 39.0),
                (64.0, 36.0),
                (30.0, 32.0),
                (-20.0, 28.0),
            ]),
            mix(GREEN, WHITE, 0.42),
        )
        .flat();
        // the dark stripe along its side
        t.slab(
            &on(&[
                (-108.0, 4.0),
                (-90.0, 11.0),
                (-70.0, 4.0),
                (-50.0, 13.0),
                (-28.0, 4.0),
                (-6.0, 14.0),
                (16.0, 4.0),
                (38.0, 12.0),
                (54.0, 3.0),
                (38.0, -6.0),
                (16.0, 0.0),
                (-6.0, -8.0),
                (-28.0, 0.0),
                (-50.0, -7.0),
                (-70.0, 0.0),
                (-90.0, -4.0),
            ]),
            DARK,
        )
        .flat();
        // its gill, and the fin behind it
        t.taper(
            &on(&[(74.0, 33.0), (62.0, 16.0), (59.0, -6.0), (68.0, -28.0)]),
            3.4,
            3.4,
            DARK,
        )
        .flat();
        t.slab(
            &on(&[
                (52.0, -8.0),
                (22.0, 2.0 + 12.0 * f),
                (6.0, -8.0 + 18.0 * f),
                (12.0, -24.0 + 14.0 * f),
                (44.0, -24.0),
            ]),
            mix(GREEN, LIPS, 0.55),
        );
        // its mouth is one big O
        let g = self.gape;
        let m = self.on(130.0, -7.0);
        t.oval(m, 22.0 + 6.0 * g, 24.0 + 17.0 * g, LIPS)
            .oval(m, 14.0 + 6.0 * g, 14.0 + 17.0 * g, [96.0, 20.0, 40.0])
            .flat()
            .oval(
                (m.0, m.1 - 7.0 - 9.0 * g),
                9.0 + 4.0 * g,
                5.0 + 5.0 * g,
                [232.0, 96.0, 120.0],
            )
            .flat();
        // and its eye has never been so big
        let eye = self.on(88.0, 22.0);
        t.dot(eye, 20.0, WHITE)
            .dot((eye.0 + 4.0 * self.side, eye.1 + 1.0), 9.0, INK)
            .flat()
            .dot((eye.0 + 4.0 * self.side - 3.0, eye.1 + 5.0), 3.2, WHITE)
            .flat();
        fx.tool(t);
    }
}

/// The square it falls on.
fn falls_on(s: &Scene, p: &Played) -> Option<(f64, f64)> {
    Some(s.at(*p.told("shadow")?.sq.first()?))
}

/// Where its middle is, and which way its head, when it comes down on the square round `at`, `late` seconds from now. At the
/// side of the stage it lies a little further in, or its tail would be off the boards, and its head is on the side `wish`: but
/// not where somebody's ball would hide its face.
fn lies(s: &Scene, at: (f64, f64), late: f64, wish: f64) -> ((f64, f64), f64) {
    let (x0, x1) = (s.geo.x0, s.geo.x1());
    let inside = |by: f64| {
        if x1 - x0 > 2.0 * by {
            at.0.clamp(x0 + by, x1 - by)
        } else {
            0.5 * (x0 + x1)
        }
    };
    let free = |&(x, side): &(f64, f64)| {
        let hides = |v: usize| {
            let q = s.foot_at(v, s.t + late);
            (q.0 - x - 112.0 * side).abs() < 66.0 && (q.1 - at.1).abs() < 60.0
        };
        s.nearest(at, 9999.0, |v| !hides(v)).is_none()
    };
    let ways = [(inside(128.0), wish), (inside(150.0), -wish), (at.0, wish)];
    let (x, side) = ways.into_iter().find(free).unwrap_or(ways[0]);
    ((x, at.1), side)
}

/// Its head is toward the middle of the stage.
fn heads(s: &Scene, at: (f64, f64)) -> f64 {
    if at.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    }
}

fn bass_drop(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(at) = falls_on(s, p) else { return };
    let (mid, side) = lies(s, at, -b * s.beat, heads(s, at));
    // the lamps on the wall search the sky; one beat before it falls they stop, and it is dark and still
    let still = seg(b, -1.05, -0.95) * (1.0 - seg(b, -0.05, 0.0));
    let night = there(b, -3.0, 1.6, 0.5);
    fx.out.dark = fx.out.dark.max(0.46 * night + 0.26 * still);
    let lamps = fx.lamps();
    lamps.fill([12.0, 20.0, 48.0], night);
    let t = b.min(-1.0);
    for i in 0..6_u8 {
        let foot = -5.0 + 2.0 * f64::from(i);
        let search = 1.5 * wave(0.5 * t + 0.31 * f64::from(i)) * (1.0 - seg(b, -1.4, -1.0));
        let top = foot + search - 0.42 * foot * seg(b, -1.4, -1.0);
        let col = [LIME, WHITE, [120.0, 226.0, 160.0]][usize::from(i % 3)];
        lamps.slab(
            &[
                (foot - 0.10, -1.1),
                (foot + 0.10, -1.1),
                (top + 0.42, 1.1),
                (top - 0.42, 1.1),
            ],
            col,
            (0.75 - 0.35 * still) * night,
        );
    }
    // its shadow grows: it is a fish
    if b < 0.0 {
        let u = seg(b, -2.9, -0.05);
        let shape = Bass {
            at: up(mid, 0.0),
            side,
            bend: 0.0,
            tall: 1.0,
            gape: 0.0,
            flap: 0.0,
            roll: 0.0,
            size: 1.0,
        };
        let size = lerp(0.30, 1.12, u * u.sqrt()) * (1.0 + 0.03 * wave(b));
        let line: Vec<(f64, f64)> = (shape.outline().into_iter())
            .map(|(x, y)| (mid.0 + size * x, mid.1 - 1.3 * size * y))
            .collect();
        fx.floor()
            .poly(&line, [8.0, 6.0, 20.0], (0.35 + 0.5 * u) * seg(b, -3.0, -2.6));
        // round it is a pool of light, or nobody would see it in the dark
        let wide = lerp(110.0, 196.0, u);
        let mut pool: Vec<(f64, f64)> = (0..=48_u8)
            .map(|i| polar(mid, dmath::TAU * f64::from(i) / 48.0, wide))
            .collect();
        pool.extend(&line);
        pool.push(line[0]);
        fx.light()
            .poly(&pool, LIME, (0.10 + 0.12 * u + 0.10 * still) * seg(b, -2.9, -2.4));
        fx.light()
            .ring(mid, wide, 6.0, LIME, 0.6 * u * (1.0 - 0.6 * b.rem_euclid(0.5)));
    }
    if (DROPS..0.0).contains(&b) {
        let u = seg(b, DROPS, 0.0);
        let falls = Bass {
            at: up(mid, 760.0 * (1.0 - u * u)),
            side,
            bend: 0.75,
            tall: 1.08,
            gape: 1.0,
            flap: 0.5 * wave(6.0 * b),
            roll: 0.16 * (1.0 - u) * side,
            size: 1.0,
        };
        falls.draw(fx);
        fx.streaks(
            up(mid, 330.0 * (1.0 - u) + 120.0),
            0.5 * dmath::PI,
            120.0,
            150.0,
            WHITE,
            0.4,
        );
    }
    if b < 0.0 {
        return;
    }
    // splat
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    let low = (at.0, at.1 + 18.0, 34.0);
    fx.blow(low, None, LIME, 1.7, age, seed);
    fx.shock(mid, 250.0, seg(b, 0.0, 0.9), WATER);
    fx.splash(low, age, 1.1, 30, 520.0, WATER, seed);
    fx.splash(
        (mid.0 - 100.0 * side, at.1 + 10.0, 20.0),
        age,
        0.9,
        12,
        420.0,
        WATER,
        seed + 1,
    );
    fx.splash(
        (mid.0 + 110.0 * side, at.1 + 10.0, 20.0),
        age,
        0.9,
        12,
        420.0,
        WATER,
        seed + 2,
    );
    if let Some(u) = after(b, 0.0, 0.8) {
        fx.ring3(up(mid, 16.0), 90.0 + 150.0 * eo(u), 22.0 * (1.0 - u), WATER, 1.0 - u);
    }
    let foe = p.told("shadow").and_then(|t| t.who.first().copied());
    for (i, hit) in p.blows.iter().enumerate() {
        if b >= hit.b && Some(hit.who) != foe && s.there(hit.who) {
            let (x, y, h) = s.top(hit.who);
            fx.blow(
                (x, y + 6.0, h - 8.0),
                None,
                WATER,
                0.9,
                (b - hit.b) * s.beat,
                seed + 9 + i as u64,
            );
        }
    }
}

fn under_the_bass(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let foe = p.told("shadow").and_then(|t| t.who.first().copied());
    // on the silent beat everybody looks up
    if b < 0.0 {
        let k = eo(seg(b, -1.0, -0.75)) * (1.0 - seg(b, -0.12, -0.02));
        return Body {
            squash: (1.0 - 0.06 * k, 1.0 + 0.09 * k),
            ..Body::SAME
        };
    }
    if Some(who) == foe {
        // a pancake under it, until that moves on
        let flat = eo(seg(b, 0.0, 0.07)) * (1.0 - spring(seg(b, 0.62, 1.1)));
        return Body {
            squash: (1.0 + 0.55 * flat, 1.0 - 0.74 * flat),
            ..Body::SAME
        };
    }
    let Some(at) = falls_on(s, p) else { return Body::SAME };
    if p.blows.iter().any(|x| x.who == who) {
        // the end of it that hit them throws them up
        let way = angle(at, s.foot(who));
        let by = polar((0.0, 0.0), way, 22.0 * hop(b, 0.0, 1.2));
        return Body {
            by: (by.0, by.1, 62.0 * hop(b, 0.02, 0.6) + 14.0 * hop(b, 0.6, 0.9)),
            roll: 26.0 * dmath::cos(way) * hop(b, 0.0, 1.0),
            ..Body::SAME
        };
    }
    // the floor shakes
    let far = dist(at, s.foot(who)) / 100.0;
    let bump = hop(b, 0.05 * far, 0.05 * far + 0.35);
    Body {
        by: (0.0, 0.0, 26.0 * bump / (1.0 + 0.4 * far)),
        ..Body::SAME
    }
}

/// How long a flop takes, beats: it lands on the beat.
const FLOP: f64 = 0.52;

fn flopping(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    if b < 0.0 {
        return;
    }
    let start = s.at(q);
    let (mut lay, mut side) = lies(s, start, -b * s.beat, heads(s, start));
    let mut fish = Bass {
        at: up(lay, 0.0),
        side,
        bend: 0.10 * wave(b) + 0.9 * hop(b, 0.02, 0.7),
        tall: 1.0 - 0.60 * hop(b, -0.12, 0.34) - 0.06 * hop(b, 0.5, 0.9),
        gape: 0.62 + 0.38 * wave(1.0 * b).abs(),
        flap: 0.8 * wave(2.0 * b),
        roll: 0.0,
        size: 1.0,
    };
    let mut wet = vec![(lay, 0.0, 1.0)];
    for t in it.all("flop") {
        let (Some(&from), Some(&to)) = (t.sq.first(), t.sq.get(1)) else {
            continue;
        };
        if b < t.b - FLOP - 0.25 {
            break;
        }
        let (gone, had) = (lay, side);
        // its head goes first
        let wish = if from.c == to.c {
            had
        } else {
            f64::from(to.c - from.c).signum()
        };
        (lay, side) = lies(s, s.at(to), (t.b - b) * s.beat, wish);
        let to = lay;
        let u = seg(b, t.b - FLOP, t.b);
        let (x, y) = along(gone, to, u);
        fish.at = (x, y, 96.0 * bump(u));
        fish.side = lerp(had, side, seg(u, 0.0, 0.5));
        // it bends like a bow, goes off, and lands flat
        let wind = seg(b, t.b - FLOP - 0.25, t.b - FLOP) * (1.0 - seg(u, 0.0, 0.25));
        fish.bend = 1.15 * wind - 0.75 * bump(u) + 0.6 * hop(b, t.b, t.b + 0.4);
        fish.tall = 1.0 - 0.30 * hop(b, t.b - 0.05, t.b + 0.3);
        fish.gape = 0.6 + 0.4 * bump(u);
        fish.flap = wave(4.0 * b) * (0.4 + 0.6 * bump(u));
        if b >= t.b {
            wet.push((to, t.b, 0.75));
            let (age, seed) = ((b - t.b) * s.beat, u64::from(it.id) * 7 + (4.0 * t.b) as u64);
            fx.splash(up(to, 14.0), age, 0.7, 12, 330.0, WATER, seed);
            fx.dust(to, 110.0, seg(b, t.b, t.b + 0.5), seed);
            if let Some(&foe) = t.who.first()
                && s.there(foe)
            {
                let (x, y, h) = s.top(foe);
                fx.blow((x, y + 8.0, h - 6.0), None, LIME, 0.95, age, seed);
            }
        }
    }
    // the boards are wet where it lay
    for (at, from, much) in wet {
        let k = seg(b, from, from + 0.25)
            * (1.0 - seg(b, from + 2.2, from + 3.4))
            * (1.0 - seg(b, it.goes + 0.6, it.goes + 1.6));
        fx.floor().ellipse(
            at,
            165.0 * much * k.sqrt(),
            58.0 * much * k.sqrt(),
            [70.0, 140.0, 214.0],
            0.42 * k,
        );
        fx.light()
            .ellipse((at.0 - 40.0, at.1 - 12.0), 50.0 * much, 9.0, WHITE, 0.35 * k);
    }
    // and off it slips, over the nearest edge
    if b >= it.goes {
        let u = seg(b, it.goes, it.goes + 1.3);
        if u >= 1.0 {
            return;
        }
        let (x0, x1) = (s.geo.x0, s.geo.x1());
        let right = x1 - fish.at.0 < fish.at.0 - x0;
        let (edge, way) = if right { (x1, 1.0) } else { (x0, -1.0) };
        let x = lerp(fish.at.0, edge + 210.0 * way, u * (0.35 + 0.65 * u));
        let over = seg(way * (x - edge), -40.0, 210.0);
        fish.at = (x, fish.at.1, -250.0 * over * over);
        fish.side = lerp(fish.side, way, seg(u, 0.0, 0.18));
        fish.bend = 0.5 * wave(3.0 * b);
        fish.flap = wave(5.0 * b);
        fish.gape = 1.0;
        fish.roll = way * 0.95 * over;
        fish.size = 1.0 - 0.35 * over;
        fx.splash(
            (x - 90.0 * way, fish.at.1, 14.0),
            (b - it.goes) * s.beat,
            0.6,
            9,
            260.0,
            WATER,
            u64::from(it.id),
        );
    }
    fish.draw(fx);
}

fn flopped_on(it: &Stay, b: f64, who: usize) -> Body {
    let mine = it.all("flop").filter(|t| t.who.first() == Some(&who));
    let flat = mine.map(|t| hop(b, t.b - 0.03, t.b + 0.42)).fold(0.0, f64::max);
    Body {
        squash: (1.0 + 0.34 * flat, 1.0 - 0.46 * flat),
        ..Body::SAME
    }
}
