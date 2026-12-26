//! Sarrusophone, the skeleton: whenever it plays, the bones of a T. rex come round its ball ([`rex`]), and are gone again a beat
//! and a half later. Its bones are cream, its dust is the green of ferns.

use super::prelude::*;
use rex::{CAGE, H, LIFT, PARTS, Part, Rex, Tail, long_tail, loose_bone};

mod rex;

/// The green of ferns: its rings of light and its dust.
const FERN: V3 = [109.0, 184.0, 74.0];
/// Dust of old bones.
const DUST: V3 = [236.0, 214.0, 172.0];
const LAVA: V3 = [255.0, 122.0, 28.0];

pub static ART: Art = Art {
    play: |fx, s, p, b| match p.slot {
        Slot::Ability => short_arms(fx, s, p, b),
        Slot::Lv2 => no_guts(fx, s, p, b),
        Slot::Lv3 => bone_to_pick(fx, s, p, b),
        Slot::Low => not_this_time(fx, s, p, b),
    },
    body: |s, p, b, who| match p.slot {
        _ if who == p.who => in_the_ribs(s, p, b),
        Slot::Ability => off_its_feet(p, b, who),
        Slot::Lv2 => swallowed(s, p, b, who),
        Slot::Lv3 => shot_through(s, p, b, who),
        Slot::Low => blown_up(s, p, b, who),
    },
    ..Art::NONE
};

// ---- the skeleton comes, walks and goes

/// When the bones come, and when they go again.
const COMES: f64 = -3.35;

fn goes(slot: Slot) -> f64 {
    match slot {
        Slot::Ability => 1.4,
        Slot::Lv2 => 1.55,
        Slot::Lv3 => 2.35,
        Slot::Low => 2.0,
    }
}

/// The order in which its bones fly together: out of the boards upwards, the skull last.
const ORDER: [Part; PARTS] = [
    Part::Hips,
    Part::Spine,
    Part::NearLeg,
    Part::FarLeg,
    Part::Ribs,
    Part::Tail,
    Part::Neck,
    Part::FarArm,
    Part::NearArm,
    Part::Skull,
];

/// How far its bones are from where they belong: they click into place one after the other from `from` on, and fly off after
/// `until`.
fn apart(b: f64, from: f64, until: f64) -> [f64; PARTS] {
    let mut all = [0.0; PARTS];
    for (i, part) in ORDER.into_iter().enumerate() {
        let i = i as f64;
        let comes = 1.0 - spring(seg(b, from + 0.035 * i, from + 0.035 * i + 0.4));
        let leaves = ei(seg(b, until + 0.02 * i, until + 0.02 * i + 0.28));
        all[part as usize] = if b < from + 0.035 * i {
            1.0
        } else {
            comes.min(0.999).max(leaves)
        };
    }
    all
}

/// The way it looks over the page toward floor point `to`, 1 or -1: straight to the back or to the front it is the side on
/// which there is more room.
fn side(s: &Scene, from: (f64, f64), to: (f64, f64)) -> f64 {
    let d = to.0 - from.0;
    if d.abs() > 20.0 {
        d.signum()
    } else if from.0 <= s.geo.whole().0 {
        1.0
    } else {
        -1.0
    }
}

/// The same skeleton with its neck drawn in as far as its snout would be out of the picture otherwise, and with its head down as
/// far as the ribbon with the move's name would hide it.
fn in_the_picture(s: &Scene, rex: Rex) -> Rex {
    let (x, y, _) = s.geo.whole();
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let at = |p: P3| view.to_screen(p.0, p.1, p.2).0;
    let snout = at(rex.world((138.0 * rex.big, 70.0)));
    let one = (at(rex.world((100.0, 70.0))) - at(rex.world((0.0, 70.0)))).abs() / 100.0;
    let out = (snout - 356.0).max(4.0 - snout).max(0.0) / one.max(0.1);
    let k = seg(rex.look, 0.0, 1.0);
    let back = out.min(66.0) * k;
    let crown = rex.crown();
    let ducks = (H * (crown.2 - headroom(s, crown))).clamp(0.0, 64.0);
    Rex {
        head: (rex.head.0 - back + 0.15 * ducks, rex.head.1 + 0.12 * back - ducks),
        ..rex
    }
}

/// It stands round its ball, breathing, and strides while it walks.
fn stands(s: &Scene, p: &Played, b: f64, face: f64) -> Rex {
    let mut rex = Rex::new(s.mid(p.who), face);
    rex.apart = apart(b, COMES, goes(p.slot));
    rex.tail = Tail::Home(wave(0.5 * b));
    rex.head.1 = 2.5 * wave(b);
    for &((from, to), _) in &p.steps {
        let u = seg(b, from - 0.05, to);
        if u > 0.0 && u < 1.0 {
            let c = wave(0.5 * u);
            rex.feet = [(20.0 * (2.0 * u - 1.0), 13.0 * c), (-20.0 * (2.0 * u - 1.0), 4.0 * c)];
            rex.head = (8.0 * c, -4.0 * c);
            rex.tilt = -0.10 * c;
        }
    }
    rex
}

/// Its ball: off the boards as long as it hangs in there.
fn in_the_ribs(s: &Scene, p: &Played, b: f64) -> Body {
    let until = goes(p.slot);
    let mut k = spring(seg(b, COMES + 0.05, COMES + 0.45)) * (1.0 - ei(seg(b, until + 0.05, until + 0.3)));
    let mut body = Body::SAME;
    let there = seg(b, COMES, COMES + 0.1) * (1.0 - seg(b, until + 0.2, until + 0.35));
    match p.slot {
        // on tiptoe, down again, and round
        Slot::Ability => k += 0.55 * tiptoe(b) - 0.14 * hop(b, -0.5, -0.1),
        Slot::Lv2 => {
            k += 0.12 * wave(2.0 * b).abs() * running(p, b) - 0.35 * hop(b, -0.35, 0.3);
        }
        Slot::Lv3 => {
            // the ball drops as all of it falls to pieces, and is thrown up as they come home
            let down = seg(b, FALLS, FALLS + 0.16) * (1.0 - eo(seg(b, 0.18, 0.34)));
            let bounce = 0.3 * hop(b, FALLS + 0.16, FALLS + 0.42);
            k = k * (1.0 - down) + bounce + 0.9 * hop(b, 0.2, 0.62) - 0.2 * bends(b);
            // (at the back it comes forward for it, out from under the ribbon with its name)
            let room = headroom(s, up(s.at(p.at), 0.0));
            body.by.1 = (232.0 - room).clamp(0.0, 62.0)
                * eo(seg(b, COMES, COMES + 0.4))
                * (1.0 - ei(seg(b, until, until + 0.4)));
        }
        Slot::Low => k -= 0.28 * hop(b, -1.0, -0.3),
    }
    body.by.2 = LIFT * k;
    body.bar = 1.0 - there;
    if p.slot == Slot::Lv2 {
        let shakes = hop(b, -0.02, 0.35);
        body.by.0 += 3.0 * shakes * wave(6.0 * b);
    }
    if p.slot == Slot::Ability {
        body.turn = 360.0 * eo(seg(b, -0.24, 0.2)) * f64::from(u8::from(b < 0.2));
    }
    body
}

/// Its bones click together, and fall off again: a little dust of the green of ferns.
fn comes_and_goes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let foot = s.foot(p.who);
    if let Some(u) = after(b, COMES + 0.05, 0.8) {
        fx.shock(foot, 105.0, u, FERN);
        cloud(fx, up(foot, 24.0), 62.0, 7, mix(DUST, FERN, 0.35), u, p.sn);
    }
    if let Some(u) = after(b, goes(p.slot), 0.8) {
        cloud(fx, up(foot, 40.0), 74.0, 8, mix(DUST, FERN, 0.35), u, p.sn + 7);
    }
}

// ---- Short arms

/// When it has stopped walking, and may wave.
fn stopped(p: &Played) -> f64 {
    p.steps.last().map_or(-3.0, |s| s.0.1).max(-3.0) + 0.35
}

/// How far it is up on tiptoe, 0 to 1.
fn tiptoe(b: f64) -> f64 {
    spring(seg(b, -1.08, -0.86)) * (1.0 - eo(seg(b, -0.52, -0.38)))
}

/// Where the tail is, radians round from the way to its enemy (below 0: before it), and how fast it goes, 0 to 1.
fn swings(p: &Played, b: f64) -> (f64, f64) {
    const EIGHTH: f64 = dmath::PI / 4.0;
    let first = p.told("tail").map_or(0.0, |t| t.n) * EIGHTH;
    // (an eighth of a circle in an eighth of a beat, from half a circle before the first one on)
    let speed = EIGHTH / 0.125;
    let from = -dmath::PI;
    let starts = (from - first) / speed;
    let on = first + speed * b;
    let (end, stops) = (0.5 * dmath::PI, stops(p));
    let at = if b < starts {
        from
    } else if b < stops {
        on
    } else {
        // past them all it runs out, and swings back to where its back is
        let u = b - stops;
        end + 0.35 * bump(seg(u, 0.0, 0.5)) - 0.5 * dmath::PI * eo(seg(u, 0.12, 0.6))
    };
    (at, seg(b, starts, starts + 0.05) * (1.0 - seg(b, stops, stops + 0.15)))
}

/// When it has gone right round.
fn stops(p: &Played) -> f64 {
    0.125 * (2.0 - p.told("tail").map_or(0.0, |t| t.n))
}

fn short_arms(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(arms), true) = (p.told("arms"), b > COMES - 0.1) else {
        return;
    };
    comes_and_goes(fx, s, p, b);
    let (here, there) = (s.at(p.at), s.at(arms.sq[1]));
    let (way, first) = (angle(here, there), side(s, here, there));
    let (foot, seed) = (s.foot(p.who), p.sn);
    // it turns its back on them just before the tail comes round
    let turned = eo(seg(b, -0.25, -0.06));
    let mut rex = stands(s, p, b, first * lerp(1.0, -1.0, turned));
    let from = stopped(p);
    // it leans over and waves its tiny arms, twice, and on tiptoe once more
    let (tries, tip) = (there_from(b, from, -1.0), tiptoe(b));
    if b < -0.5 {
        let k = tries.max(tip);
        let (waves, late) = (wave(2.0 * b) * k, wave(2.0 * b - 0.2) * k);
        rex.tilt -= 0.08 * tries + 0.12 * tip;
        rex.arms = [
            (lerp(-0.7, -0.15, k) + 0.30 * waves, lerp(0.5, 0.2, k) + 0.85 * waves),
            (lerp(-0.6, -0.05, k) + 0.30 * late, lerp(0.6, 0.3, k) + 0.85 * late),
        ];
        rex.reach = 1.0 + 0.20 * tries + 0.35 * tip;
        rex.tiptoe = tip;
        // (its chin up, out of the way of its arms)
        rex.head = (2.0 * k, 17.0 * k + 2.0 * waves);
        rex.nose = 0.22 * k;
        rex.jaw = 0.10 + 0.12 * k;
        // little strokes where they beat the air
        if k > 0.5 && waves.abs() > 0.3 {
            let hand = rex.world((86.0 + 8.0 * tip, 2.0 + 22.0 * waves));
            fx.streaks(hand, -1.3 * waves.signum(), 24.0, 9.0, WHITE, 0.9);
        }
    } else if b < -0.1 {
        // it looks at them. What are those good for?
        let k = eo(seg(b, -0.5, -0.4)) * (1.0 - seg(b, -0.24, -0.1));
        rex.head = (-4.0 * k, -14.0 * k);
        rex.nose = -0.62 * k;
        rex.arms = [(-0.5, 0.9), (-0.4, 1.0)];
        rex.reach = 1.0 + 0.1 * k;
    }
    // the tail: let go it is as long as two squares
    let (at, fast) = swings(p, b);
    let out = eo(seg(b, -0.28, -0.12)) * (1.0 - eo(seg(b, stops(p) + 0.12, stops(p) + 0.42)));
    if out > 0.0 {
        rex.tail = Tail::None;
        let angle = way + at;
        let to = p
            .all("sweeps")
            .filter_map(|t| t.sq.first())
            .map(|&q| dist(here, s.at(q)));
        let long = to.fold(205.0, f64::max) + 22.0;
        long_tail(
            fx,
            foot,
            angle,
            lerp(80.0, long, out),
            0.75 * fast,
            lerp(64.0, 46.0, out),
        );
        if fast > 0.0 {
            // the light its tip and its middle draw
            for (r, w) in [(0.98, 26.0), (0.74, 16.0)] {
                let line: Vec<P3> = (0..=10)
                    .map(|i| {
                        up(
                            polar(foot, angle - 0.5 - 1.5 * (1.0 - f64::from(i) / 10.0), r * long),
                            26.0,
                        )
                    })
                    .collect();
                fx.trail(&line, w, mix(DUST, WHITE, 0.4), 0.85 * fast);
            }
            let tip = polar(foot, angle - 0.6 * fast, long);
            fx.streaks(up(tip, 26.0), angle + 0.5 * dmath::PI, 90.0, 26.0, WHITE, 0.8 * fast);
        }
    }
    if b > 0.35 && b < goes(p.slot) {
        // who was that?
        let u = seg(b, 0.55, 0.7) * (1.0 - seg(b, 1.25, 1.35));
        rex.look = lerp(1.0, -1.0, eo(seg(b, 0.55, 0.72)));
        rex.nose = 0.12 * wave(1.6 * b) * u;
        rex.head = (-10.0 * u, 8.0 * u);
        rex.jaw = 0.10 + 0.15 * u;
    }
    in_the_picture(s, rex).draw(fx);
    for t in p.all("sweeps") {
        let (Some(&v), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let (on, age) = (s.at(q), (b - t.b) * s.beat);
        let round = angle(here, on) + 0.5 * dmath::PI;
        let hit = up(polar(on, round, -34.0), 34.0);
        fx.blow(hit, Some(round), DUST, 1.2, age, (seed + v as u32).into());
        fx.shock(on, 120.0, seg(age, 0.0, 0.4), FERN);
        if age >= 0.0 {
            fx.chips(hit, Some(round), age, 0.8, 8, 300.0, DUST, seed.into());
        }
        // and down it comes again
        if let Some(u) = after(b, t.b + FALLS_DOWN, 0.6) {
            fx.dust(on, 84.0, u, (seed + 3).into());
        }
    }
}

/// How much of it is there between two beats: in and out in a tenth of one.
fn there_from(b: f64, a: f64, z: f64) -> f64 {
    there(b, a, z, 0.12)
}

/// How long somebody swept off its feet is in the air.
const FALLS_DOWN: f64 = 0.62;

/// Whoever the tail sweeps goes head over heels, comes down flat and shakes itself; a friend hops over it.
fn off_its_feet(p: &Played, b: f64, who: usize) -> Body {
    let its = |name: &'static str| p.all(name).find(move |t| t.who.first() == Some(&who)).map(|t| b - t.b);
    if let Some(u) = its("sweeps").filter(|&u| u >= 0.0) {
        let up = seg(u, 0.0, FALLS_DOWN);
        let flat = hop(u, FALLS_DOWN, FALLS_DOWN + 0.34);
        let shakes = there(u, FALLS_DOWN + 0.2, 1.4, 0.1);
        return Body {
            by: (0.0, 0.0, 78.0 * bump(up)),
            roll: 360.0 * up + 9.0 * shakes * wave(3.0 * u),
            squash: (1.0 + 0.36 * flat, 1.0 - 0.42 * flat),
            ..Body::SAME
        };
    }
    match its("hops") {
        Some(u) => Body::up(62.0 * hop(u, -0.16, 0.3)),
        None => Body::SAME,
    }
}

// ---- NO GUTS

/// Its run: when it sets off, when it is there, from where to where, and how long a square takes.
struct Run {
    from: f64,
    to: f64,
    each: f64,
    way: ((f64, f64), (f64, f64)),
    /// Which way it looks, and how its way rises on the page.
    face: f64,
    slope: f64,
}

impl Run {
    fn of(s: &Scene, p: &Played) -> Option<Run> {
        let t = p.told("run")?;
        let (a, z) = (*t.sq.first()?, *t.sq.last()?);
        let (pa, pz) = (s.at(a), s.at(z));
        let face = side(s, pa, pz);
        let w = angle(pa, pz);
        let rise = dmath::atan2(-H * dmath::sin(w), dmath::cos(w).abs());
        Some(Run {
            from: t.b,
            to: t.b + t.n,
            each: t.n / (t.sq.len() - 1).max(1) as f64,
            way: (pa, pz),
            face,
            slope: rise.clamp(-0.9, 0.9),
        })
    }
}

/// How much it runs, 0 to 1.
fn running(p: &Played, b: f64) -> f64 {
    let Some(t) = p.told("run") else { return 0.0 };
    there(b, t.b - 0.1, t.b + t.n + 0.1, 0.1)
}

/// How far it is stretched out: it grows long as it runs, and draws itself together so that everybody falls out right over the
/// square where it lands.
fn stretched(s: &Scene, p: &Played, b: f64) -> f64 {
    let Some(t) = p.told("run") else { return 0.0 };
    let mut k = spring(seg(b, t.b + 0.02, t.b + 0.5));
    let end = s.at(p.told("stops").map_or(p.at, |t| t.sq[0]));
    let mut last = 0.0;
    for t in p.all("plop") {
        let q = s.at(t.sq[0]);
        let far = dmath::hypot(q.0 - end.0, H * (q.1 - end.1));
        k = lerp(k, ((far - 74.0) / 150.0).clamp(0.0, 1.2), ei(seg(b, t.b - 0.2, t.b)));
        last = t.b;
    }
    k * (1.0 - spring(seg(b, last + 0.1, last + 0.6)))
}

/// How many beats after the gulp somebody is down the throat, and in its belly.
const DOWN: f64 = 0.34;
/// When whoever is in there bumps over the ribs, one after the other.
const RIBS: (f64, f64) = (-1.05, -0.55);

/// The skeleton of that move.
fn eater(s: &Scene, p: &Played, b: f64, run: &Run) -> Rex {
    let mut rex = stands(s, p, b, run.face);
    rex.belly = stretched(s, p, b);
    // (and leans the way it ran until all of them are out)
    let last = p.all("plop").map(|t| t.b).fold(run.to, f64::max);
    let leans = seg(b, run.from, run.from + 0.3) * (1.0 - eo(seg(b, last + 0.12, last + 0.4)));
    rex.slope = run.slope * leans.max(rex.belly.clamp(0.0, 1.0));
    // jaws as wide as they go, wider than a ball
    let opens = spring(seg(b, -2.95, -2.6).max(seg(b, run.from - 0.5, run.from - 0.3)));
    let last = p.all("gulp").last().map_or(run.to, |t| t.b);
    let mut open = opens * (1.0 - seg(b, last - 0.12, last - 0.04));
    for t in p.all("gulp") {
        // (it snaps shut on each of them)
        open *= 1.0 - 0.85 * hop(b, t.b - 0.12, t.b + 0.1);
    }
    rex.jaw = 0.10 + 1.15 * open;
    rex.nose = 0.50 * open - 0.45 * rex.slope;
    rex.big = 1.0 + 0.30 * open;
    rex.head = (8.0 * open, -20.0 * open);
    // it runs, both feet flying
    let runs = there(b, run.from - 0.05, run.to + 0.05, 0.08);
    let u = (b - run.from) / 0.25;
    if runs > 0.0 {
        let foot = |u: f64| (28.0 * wave(u), 18.0 * wave(u + 0.25).max(0.0));
        rex.feet = [foot(u), foot(u + 0.5)];
        rex.head.1 += 5.0 * wave(2.0 * u) * runs;
    } else if b < run.from && b > -2.6 {
        // (and scrapes with one foot before it does)
        let k = wave(2.0 * b);
        rex.feet[0] = (-16.0 + 14.0 * k, 5.0 * k.max(0.0));
    }
    // the ribs ring under whoever bumps over them
    for t in p.all("gulp") {
        for i in 0..CAGE {
            let at = lerp(RIBS.0, RIBS.1, i as f64 / (CAGE - 1) as f64) - 0.03 * t.n;
            let age = b - at;
            if (0.0..0.5).contains(&age) {
                rex.rings[i] += dmath::exp(-7.0 * age) * wave(5.0 * age + 0.25);
            }
        }
    }
    // it looks down into itself; then out they come, and it pats its empty ribs
    let looks = eo(seg(b, -0.62, -0.42)) * (1.0 - seg(b, 0.45, 0.65));
    rex.look = lerp(1.0, -1.0, looks);
    if looks > 0.0 {
        rex.nose = -0.62 * looks;
        rex.head = (-4.0 * looks, 4.0 * looks);
    }
    let pats = there(b, 0.8, 1.5, 0.1);
    if pats > 0.0 {
        let k = wave(2.0 * b).max(0.0);
        rex.arms[0] = (lerp(-0.7, -2.4, pats), lerp(0.5, -2.9 + 0.7 * k, pats));
        rex.reach = 1.0 + 0.7 * pats;
        rex.nose = -0.3 * pats;
    }
    rex
}

/// Where somebody who was swallowed is, on the page of the skeleton: `u` from 0, its mouth, to 1, its belly.
fn throat(u: f64) -> (f64, f64) {
    const WAY: [(f64, f64); 5] = [(122.0, 26.0), (52.0, 56.0), (-8.0, 60.0), (-60.0, 34.0), (-84.0, -4.0)];
    let u = (u.clamp(0.0, 1.0) * 4.0).min(3.999);
    let i = u.floor() as usize;
    along(WAY[i], WAY[i + 1], u - i as f64)
}

/// Whoever is swallowed: in at its mouth, down the throat, over the ribs and out at the back.
fn swallowed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let its = |name: &'static str| p.all(name).find(move |t| t.who.first() == Some(&who));
    let (Some(run), Some(gulp)) = (Run::of(s, p), its("gulp")) else {
        return Body::SAME;
    };
    // (its jaws are there a little before its feet)
    let snap = gulp.b - 0.85 * run.each;
    if b < snap {
        return Body::SAME;
    }
    let out = its("plop").map_or(0.0, |t| t.b);
    let me = s.mid(p.who);
    let own = in_the_ribs(s, p, b);
    let rex = Rex {
        at: moved(me, own.by),
        ..eater(s, p, b, &run)
    };
    let here = s.mid(who);
    let n = p.all("gulp").count() as f64;
    let down = seg(b, snap + 0.12, gulp.b + DOWN);
    // where it is in the belly: the first one is the last on its way down
    let place = 34.0 * (n - 1.0 - gulp.n);
    let rolls = seg(b, RIBS.0 - 0.1, RIBS.1);
    const BUMPS: f64 = 5.0;
    let (step, part) = ((rolls * BUMPS).floor(), (rolls * BUMPS).fract());
    let on = (step + eo(part)) / BUMPS;
    let belly = (
        lerp(-84.0, rex.hips().0 + 24.0 + 30.0 * gulp.n * rex.belly, on) - place * (1.0 - on),
        11.0 * bump(part) - 7.0,
    );
    let q = if down < 1.0 { throat(down) } else { belly };
    let size = lerp(1.0, 0.86, seg(down, 0.0, 0.4));
    let at = rex.world(q);
    // (it is behind the near ribs, and before the far ones)
    let to = |k: f64| ((at.0 - here.0) * k, (at.1 - here.1) * k, (at.2 - here.2) * k);
    if b < out {
        let k = eo(seg(b, snap, snap + 0.08));
        return Body {
            by: to(k),
            roll: -run.face * (200.0 * down + 420.0 * on),
            scale: size,
            squash: (1.0 - 0.18 * bump(down), 1.0 + 0.2 * bump(down)),
            ring: 0.0,
            bar: 0.0,
            ..Body::SAME
        };
    }
    // plop, like an egg: long as it comes out, and then it lies there and gets its breath
    let u = seg(b, out, out + 0.5);
    let back = Rex {
        at: rex.at,
        ..eater(s, p, out, &run)
    };
    let back = back.world((back.hips().0 - 26.0, -4.0));
    let k = 1.0 - eo(u);
    let lands = hop(b - out, 0.48, 0.86);
    let squeezed = 1.0 - seg(b, out + 0.05, out + 0.22);
    Body {
        by: (
            (back.0 - here.0) * k,
            (back.1 - here.1) * k,
            (back.2 - here.2) * k + 34.0 * bump(u),
        ),
        roll: -run.face * (180.0 + 540.0 * (1.0 - u)) * f64::from(u8::from(u < 1.0))
            + run.face * -180.0 * (1.0 - spring(seg(b, out + 0.9, out + 1.3))) * f64::from(u8::from(u >= 1.0)),
        scale: lerp(0.86, 1.0, eo(seg(b, out, out + 0.15))),
        squash: (
            1.0 + 0.45 * squeezed + 0.28 * lands,
            1.0 - 0.32 * squeezed - 0.32 * lands,
        ),
        ring: seg(u, 0.4, 1.0),
        bar: seg(u, 0.5, 1.0),
        ..Body::SAME
    }
}

fn no_guts(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(run), true) = (Run::of(s, p), b > COMES - 0.1) else {
        return;
    };
    comes_and_goes(fx, s, p, b);
    let rex = eater(s, p, b, &run);
    let (foot, seed) = (s.foot(p.who), p.sn);
    let way = angle(run.way.0, run.way.1);
    if running(p, b) > 0.5 && b < run.to {
        fx.streaks(up(polar(foot, way, -60.0), 60.0), way, 150.0, 46.0, WHITE, 0.7);
    }
    // the dust of its feet
    let n = ((run.to - run.from) / 0.125).round().max(0.0) as u32;
    for i in 0..=n {
        let t = run.from + 0.125 * f64::from(i);
        if let Some(u) = after(b, t, 0.7) {
            let at = along(run.way.0, run.way.1, seg(t, run.from, run.to));
            fx.dust(polar(at, way, -40.0), 46.0, u, (seed + i).into());
        }
    }
    in_the_picture(s, rex).draw(fx);
    for t in p.all("gulp") {
        let age = (b - t.b + 0.04) * s.beat;
        let mouth = rex.mouth();
        fx.star(moved(mouth, (0.0, 0.0, 10.0)), 44.0, WHITE, age, seed.into());
        // ding, ding, ding: a spark at every rib
        for i in 0..CAGE {
            let at = lerp(RIBS.0, RIBS.1, i as f64 / (CAGE - 1) as f64) - 0.03 * t.n;
            if let Some(u) = after(b, at, 0.3) {
                let q = behind(rex.world((rex.rib(i) - 8.0, 60.0 + 26.0 * eo(u))), -30.0);
                little_star(fx, q, 15.0 * (1.0 - u) + 3.0, 1.2 * u, [255.0, 226.0, 90.0]);
            }
        }
    }
    for t in p.all("plop") {
        let (Some(&v), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let age = (b - t.b) * s.beat;
        let back = rex.world((rex.hips().0 - 34.0, -2.0));
        fx.blow(
            behind(back, -20.0),
            Some(way + dmath::PI),
            DUST,
            1.4,
            age,
            (seed + v as u32).into(),
        );
        if let Some(u) = after(b, t.b, 0.6) {
            cloud(fx, back, 78.0, 8, DUST, u, seed + 40);
        }
        if let Some(u) = after(b, t.b + 0.46, 0.6) {
            fx.dust(s.at(q), 92.0, u, (seed + 9).into());
            fx.shock(s.at(q), 110.0, u, FERN);
        }
    }
}

// ---- BONE TO PICK

/// When it falls to pieces, and when they are all home again.
const FALLS: f64 = -2.0;
const HOME: f64 = 0.24;
/// Until when it is put together wrong.
const WRONG: f64 = 1.75;

/// How far it is bent down for the tiny bone.
fn bends(b: f64) -> f64 {
    eo(seg(b, -2.72, -2.4)) * (1.0 - seg(b, FALLS, FALLS + 0.05))
}

/// Its teeth come together: on beat 3 and half a beat later.
fn clacks(b: f64) -> f64 {
    let one = |at: f64| seg(b, at - 0.22, at - 0.1) * (1.0 - seg(b, at - 0.05, at));
    one(-1.0).max(one(-0.5))
}

/// Where a loose bone is, how it is turned on the page, and how high it has been thrown.
fn loose(s: &Scene, t: &Told, b: f64, seed: u32) -> (P3, f64) {
    let (home, lies) = (s.at(t.sq[0]), s.at(t.sq[1]));
    let i = t.n;
    let turns = |k: f64| (2.0 + (i % 2.0)) * dmath::PI * k * (lies.0 - home.0 + 0.1).signum();
    let rests = 0.5 * wave(0.37 * i + 0.1) + 0.2 * dice(seed, i as u64);
    // rolls out: two jumps and a bit, and lies there
    let u = seg(b, FALLS, FALLS + 0.62 + 0.05 * i);
    let hops = if u < 0.45 {
        74.0 * bump(u / 0.45)
    } else {
        30.0 * bump(seg(u, 0.45, 0.8))
    };
    // every clack makes it start; from the second one on it hovers and turns toward home
    let starts = 26.0 * hop(b, -1.0, -0.72);
    let wakes = eo(seg(b, -0.5, -0.32));
    let out = up(
        along(home, lies, eo(u)),
        13.0 + hops + starts + 34.0 * wakes + 2.5 * wakes * wave(4.0 * b),
    );
    let roll = rests + turns(1.0 - eo(u)) + 0.25 * hop(b, -1.0, -0.72) * wave(6.0 * b);
    (out, roll + 0.6 * wakes)
}

fn bone_to_pick(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if b < COMES - 0.1 {
        return;
    }
    comes_and_goes(fx, s, p, b);
    let (foot, seed) = (s.foot(p.who), p.sn);
    let first = p.told("bone").map_or(foot, |t| s.at(t.sq[1]));
    let face = side(s, s.at(p.at), first);
    let mut rex = stands(s, p, b, face);
    // the tiny bone: tick, tick, and it lies before its feet
    let tiny = {
        let u = seg(b, -3.0, -2.62);
        let h = if u < 0.6 {
            44.0 * (1.0 - (u / 0.6) * (u / 0.6))
        } else {
            14.0 * bump(seg(u, 0.6, 1.0))
        };
        up((foot.0 + face * lerp(52.0, 86.0, u), foot.1 + 16.0), 6.0 + h)
    };
    let gone = eo(seg(b, 0.02, HOME));
    if b > -3.0 && gone < 1.0 {
        let at = between(tiny, s.mid(p.who), gone);
        loose_bone(fx, at, 0.5 + 9.0 * (1.0 - seg(b, -3.0, -2.62)), 0.34);
        fx.star(
            moved(tiny, (0.0, 0.0, 14.0)),
            24.0,
            WHITE,
            (b + 2.77) * s.beat,
            seed.into(),
        );
    }
    if b < FALLS {
        // it bends down for it, its tiny arms out
        let k = bends(b);
        rex.tilt -= 0.42 * k;
        rex.head = (12.0 * k, -44.0 * k);
        rex.nose = -0.12 * k;
        rex.jaw = 0.10 + 0.12 * k;
        let feels = wave(3.0 * b) * k;
        rex.arms = [
            (-0.7 + 0.1 * k, 0.5 - 0.7 * k + 0.4 * feels),
            (-0.6 + 0.1 * k, 0.6 - 0.7 * k - 0.4 * feels),
        ];
        rex.reach = 1.0 + 0.3 * k;
        rex.tail = Tail::Home(wave(0.5 * b) + 2.2 * k);
    } else if b < HOME {
        // only the skull is left: it sits on its ball and rocks, and calls them
        let k = 1.0 - eo(seg(b, 0.1, HOME));
        let drops = 1.0 - spring(seg(b, FALLS, FALLS + 0.5));
        let rocks = dmath::exp(-1.1 * (b - FALLS)) * wave(2.0 * (b - FALLS));
        rex.apart = [1.0; PARTS];
        rex.apart[Part::Skull as usize] = 0.0;
        let jumps = hop(b, -1.0, -0.74) + hop(b, -0.5, -0.28);
        rex.head = (-70.0 * k, (-6.0 + 40.0 * drops + 20.0 * jumps) * k);
        rex.nose = (0.34 * rocks + 0.05) * k + 0.18 * clacks(b);
        rex.jaw = 0.06 + 0.72 * clacks(b) + 0.9 * seg(b, -0.1, 0.0) * (1.0 - seg(b, 0.1, HOME));
        rex.tilt = 0.0;
    } else if b < WRONG {
        // all there, and all wrong: the tail stands on its head, one of its arms is its tail, a leg its arm
        let k = 1.0 - eo(seg(b, WRONG - 0.12, WRONG));
        let shakes = dmath::exp(-5.0 * (b - HOME)) * wave(5.0 * (b - HOME));
        let sways = 0.10 * wave(b);
        rex.wrong[Part::NearArm as usize] = Some(((-128.0 * k, 14.0 * k), 2.7 * k + sways));
        rex.wrong[Part::FarLeg as usize] = Some(((92.0 * k, 26.0 * k), (1.35 + sways) * k));
        rex.tilt = 0.12 * shakes;
        // it squints up at what is on its head, and down along itself
        let up = seg(b, 0.55, 0.7) * (1.0 - seg(b, 1.05, 1.2));
        let down = seg(b, 1.1, 1.25) * (1.0 - seg(b, 1.6, WRONG));
        rex.nose = 0.10 * shakes + 0.16 * up - 0.30 * down;
        rex.head = (0.0, (-34.0 - 6.0 * down) * k);
        rex.jaw = 0.10 + 0.22 * up;
        rex.tail_on_head(k, -1.15 + sways + rex.nose);
    } else {
        // plop: right. It nods along itself and counts
        let u = b - WRONG;
        rex.tilt = 0.10 * dmath::exp(-5.0 * u) * wave(4.0 * u);
        rex.nose = -0.26 * hop(b, WRONG + 0.12, WRONG + 0.34) - 0.26 * hop(b, WRONG + 0.36, WRONG + 0.58);
    }
    if let Some(u) = after(b, FALLS, 0.9) {
        // clatter
        cloud(fx, up(foot, 40.0), 96.0, 10, DUST, u, seed + 3);
        fx.chips(
            up(foot, 60.0),
            None,
            (b - FALLS) * s.beat,
            0.9,
            12,
            300.0,
            DUST,
            seed.into(),
        );
        fx.shock(foot, 130.0, seg(u, 0.0, 0.6), DUST);
    }
    in_the_picture(s, rex).draw(fx);
    for (i, at) in [-1.0, -0.5].into_iter().enumerate() {
        // clack
        let age = (b - at) * s.beat;
        let teeth = rex.world((rex.head.0 + 38.0 + 62.0, rex.head.1 + 46.0));
        fx.star(behind(teeth, -40.0), 34.0, WHITE, age, u64::from(seed) + i as u64);
        if let Some(u) = after(b, at, 0.5) {
            // its call goes out over the boards
            fx.ring3(
                up(foot, 62.0),
                60.0 + 190.0 * eo(u),
                7.0 * (1.0 - u),
                FERN,
                0.8 * (1.0 - u),
            );
        }
    }
    let middle = up(foot, MID + 0.6 * LIFT);
    for t in p.all("bone") {
        let (Some(&v), 2) = (t.who.first(), t.sq.len()) else {
            continue;
        };
        if !(FALLS..HOME).contains(&b) {
            continue;
        }
        let (lies, roll) = loose(s, t, b.min(-0.14), seed);
        let through = up(s.foot(v), 46.0 + 9.0 * (t.n - 1.5));
        if b < -0.14 {
            fx.dust(
                s.at(t.sq[1]),
                50.0,
                seg(b, FALLS + 0.28, FALLS + 1.0),
                (seed + t.n as u32).into(),
            );
            loose_bone(fx, lies, roll, 1.0);
            continue;
        }
        // home, right through whoever stands there
        let (from, to, u) = if b < 0.0 {
            (lies, through, ei(seg(b, -0.14, 0.0)).max(0.15 * seg(b, -0.14, 0.0)))
        } else {
            (through, middle, seg(b, 0.0, HOME - 0.02))
        };
        let at = between(from, to, u);
        let way = angle((from.0, from.1), (to.0, to.1));
        loose_bone(fx, at, roll + 14.0 * (b + 0.14), 1.0);
        fx.streaks(at, way, 150.0, 20.0, WHITE, 0.9);
    }
    let mut done: Vec<usize> = Vec::new();
    for t in p.all("bone") {
        let Some(&v) = t.who.first() else { continue };
        let age = b * s.beat;
        if done.contains(&v) {
            continue;
        }
        done.push(v);
        let (hit, way) = s.side(v, s.at(t.sq[1]));
        fx.blow(hit, Some(way), DUST, 1.7, age, (seed + v as u32).into());
        fx.shock(s.foot(v), 130.0, seg(age, 0.0, 0.4), DUST);
        if age >= 0.0 {
            fx.chips(hit, Some(way), age, 0.9, 10, 340.0, DUST, (seed + 5).into());
        }
    }
    // clonk: all of it together; and plop
    for (at, r) in [(HOME, 120.0), (WRONG, 90.0)] {
        if let Some(u) = after(b, at, 0.6) {
            fx.shock(foot, 1.3 * r, u, FERN);
            cloud(fx, up(foot, 50.0), r, 8, DUST, u, seed + 11);
        }
        fx.star(
            behind(rex.world((0.0, 40.0)), 60.0),
            1.5 * r,
            FERN,
            (b - at) * s.beat,
            seed.into(),
        );
    }
}

/// Whoever the bones fly through is spun round like a top by them.
fn shot_through(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.all("bone").find(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    if b < 0.0 {
        // (it hears them behind it, and trembles)
        let fears = there(b, -0.5, 0.0, 0.1);
        return Body {
            by: (2.6 * fears * wave(8.0 * b), 0.0, 0.0),
            ..Body::SAME
        };
    }
    let way = angle(s.at(t.sq[1]), s.at(t.sq[0]));
    let (dx, dy) = polar((0.0, 0.0), way, 34.0 * hop(b, 0.0, 0.6));
    let spin = eo(seg(b, 0.0, 1.3));
    let dizzy = there(b, 0.5, 1.9, 0.3);
    Body {
        by: (dx, dy, 26.0 * hop(b, 0.0, 0.42)),
        turn: 1080.0 * spin * f64::from(u8::from(spin < 1.0)),
        roll: 12.0 * dizzy * wave(1.3 * b),
        ..Body::SAME
    }
}

// ---- NOT THIS TIME

/// When the tail meets the meteor.
const CRACK: f64 = -0.5;
/// How big the meteor is, from its middle.
const ROCK: f64 = 58.0;
const SKY: V3 = [255.0, 112.0, 30.0];

/// How far the tail is up, 0 to 1, and how far it has swung, 0 to 1.
fn bat(b: f64) -> (f64, f64) {
    (
        spring(seg(b, -1.35, -0.95)) * (1.0 - eo(seg(b, 0.15, 0.5))),
        ei(seg(b, CRACK - 0.16, CRACK)) * 0.30 + 0.70 * eo(seg(b, CRACK, CRACK + 0.3)),
    )
}

/// Where the meteor is, and which way it flies.
fn meteor(s: &Scene, p: &Played, b: f64) -> Option<(P3, P3)> {
    let t = p.told("meteor")?;
    let (from, end) = (s.at(t.sq[0]), s.at(t.sq[1]));
    let way = angle(from, end);
    // where the tail meets it: over the back of the skeleton
    let front = side(s, from, end);
    let high = (headroom(s, up(from, 0.0)) - 30.0).min(208.0);
    let hit = (from.0 + 122.0 * front, from.1, high);
    let on = |b: f64| {
        if b < CRACK {
            // out of the sky over them, slowly at first and then straight at it
            let u = seg(b, -3.2, CRACK);
            let far = 1.0 - (0.25 * u + 0.75 * u * u * u);
            let (x, y) = polar((hit.0, hit.1), way, 330.0 * far);
            (x, y, hit.2 + 560.0 * far)
        } else {
            let u = seg(b, CRACK, 0.0);
            let (x, y) = along((hit.0, hit.1), end, u);
            (x, y, lerp(hit.2, 52.0, eo(seg(u, 0.0, 0.4))))
        }
    };
    let (a, z) = (on(b - 0.03), on(b));
    let mut way = (z.0 - a.0, z.1 - a.1, z.2 - a.2);
    if (CRACK..CRACK + 0.03).contains(&b) {
        way = (end.0 - from.0, end.1 - from.1, 0.0);
    }
    Some((z, way))
}

/// The meteor: a lump of dark rock with fire in its cracks, and three tongues of flame behind it.
fn burning_rock(fx: &mut Fx, at: P3, way: P3, r: f64, b: f64) {
    // the way it goes on the page
    let (x, y) = (way.0, H * (way.2 - way.1));
    let a = dmath::atan2(y, x);
    let mut t = Tool::new(Place::facing(at, 0.0));
    let back = a + dmath::PI;
    let tongue = |t: &mut Tool, off: f64, long: f64, w: f64, col: V3| {
        let root = polar((0.0, 0.0), back + 1.2 * off, 0.55 * r);
        let lick = 1.0 + 0.14 * wave(3.0 * b + off);
        let tip = polar(root, back + 0.30 * off + 0.05 * wave(2.0 * b + 2.0 * off), long * lick);
        t.taper(&[root, along(root, tip, 0.5), tip], w, 0.06 * w, col).flat();
    };
    for (k, col) in [
        (1.0, [232.0, 60.0, 24.0]),
        (0.74, [255.0, 140.0, 30.0]),
        (0.46, [255.0, 226.0, 110.0]),
    ] {
        for off in [-1.0, 1.0, 0.0] {
            let long = r * if off == 0.0 { 2.6 } else { 1.9 };
            tongue(&mut t, off, long * (0.4 + 0.6 * k), r * 0.62 * k, col);
        }
        t.dot((0.0, 0.0), r * (0.98 + 0.24 * k), col).flat();
    }
    let turn = 1.4 * b;
    let edge = |i: u32, k: f64| {
        let u = f64::from(i) / 9.0;
        polar(
            (0.0, 0.0),
            dmath::TAU * u + turn,
            k * r * (0.92 + 0.14 * wave(2.0 * u + 0.1 * f64::from(i % 3))),
        )
    };
    let all: Vec<(f64, f64)> = (0..9).map(|i| edge(i, 1.0)).collect();
    t.slab(&all, [112.0, 74.0, 66.0]);
    // facets, and the fire in its cracks
    for (i, col) in [
        (0, [146.0, 98.0, 82.0]),
        (3, [84.0, 54.0, 56.0]),
        (6, [128.0, 84.0, 72.0]),
    ] {
        t.slab(&[(0.0, 0.0), edge(i, 0.84), edge(i + 1, 0.84), edge(i + 2, 0.84)], col)
            .flat();
    }
    let c = |i: u32, k: f64| edge(i, k);
    for line in [
        vec![c(0, 0.92), c(1, 0.45), (0.0, 0.0), c(5, 0.5), c(4, 0.9)],
        vec![(0.0, 0.0), c(7, 0.5), c(8, 0.92)],
        vec![c(5, 0.5), c(6, 0.9)],
    ] {
        t.taper(&line, 4.6, 3.6, [255.0, 190.0, 60.0]).flat();
    }
    fx.tool(t);
    fx.glow(at, 2.2 * r, SKY, 0.5);
    fx.lit(at, SKY, 1.1, 5.0 * r);
}

fn not_this_time(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(told), true) = (p.told("meteor"), b > COMES - 0.1) else {
        return;
    };
    let (from, end) = (s.at(told.sq[0]), s.at(told.sq[1]));
    let (foot, seed) = (s.foot(p.who), p.sn);
    // the sky goes orange
    let sky = seg(b, -3.2, -2.4) * (1.0 - seg(b, 0.25, 1.1));
    fx.lamps().fill(SKY, 0.75 * sky);
    fx.lit(up(foot, 380.0), SKY, 0.8 * sky, 620.0);
    comes_and_goes(fx, s, p, b);
    // it turns its back on them
    let front = side(s, from, end);
    let turned = eo(seg(b, -1.5, -1.2)) * (1.0 - eo(seg(b, 0.42, 0.62)));
    let mut rex = stands(s, p, b, front * lerp(1.0, -1.0, turned));
    if let Some((at, way)) = meteor(s, p, b).filter(|_| b < 0.0) {
        // its shadow grows on the skeleton, until the tail sends it off
        if b < CRACK {
            let k = seg(b, -3.2, CRACK);
            for (r, a) in [(1.0, 0.20), (0.8, 0.22), (0.62, 0.20)] {
                fx.floor()
                    .disc(foot, 104.0 * r * (0.25 + 0.75 * k), INK, a * seg(k, 0.0, 0.2));
            }
        } else {
            let foot = (at.0, at.1);
            fx.floor().line(from, foot, 74.0, INK, 0.5);
            fx.lane(from, foot, 110.0, LAVA, 1.4);
            let flat = angle(from, end);
            for i in 0..6 {
                let t = CRACK + (b - CRACK) * f64::from(i) / 6.0;
                if let Some((q, _)) = meteor(s, p, t) {
                    fx.puff(
                        q,
                        40.0,
                        mix(LAVA, SOOT, 0.3 + 0.1 * f64::from(i % 3)),
                        seg(b - t, -0.05, 0.5),
                        (seed + i).into(),
                    );
                }
            }
            fx.streaks(at, flat, 170.0, 56.0, [255.0, 236.0, 170.0], 0.9);
        }
        burning_rock(fx, at, way, ROCK * lerp(0.8, 1.0, seg(b, -3.2, -1.0)), b);
    }
    let (ups, swung) = bat(b);
    if b < -1.3 {
        // it looks up at it. Not again!
        let k = seg(b, -2.7, -2.4) * (1.0 - seg(b, -1.5, -1.3));
        rex.nose = 0.55 * k;
        rex.head = (-6.0 * k, 4.0 * k);
        rex.jaw = 0.10 + 0.6 * k * seg(b, -2.45, -2.2);
        let shakes = wave(4.0 * b) * k;
        rex.arms = [
            (-0.7 + 0.3 * k, 0.5 + 0.8 * k + 0.4 * shakes),
            (-0.6 + 0.3 * k, 0.6 + 0.8 * k - 0.4 * shakes),
        ];
    } else if b < 0.42 {
        // the tail goes straight up like a bat, swings a little, and then: over the shoulder
        let room = headroom(s, up((foot.0, foot.1), 0.0)) - (MID + LIFT);
        let long = (room * H - 14.0).clamp(120.0, 200.0);
        let ready = there(b, -0.95, CRACK - 0.12, 0.1);
        let cocked = 0.5 * dmath::PI - 0.20 - 0.14 * seg(b, -0.72, CRACK - 0.16) + 0.07 * ready * wave(2.0 * b);
        let hit = cocked + 2.0 * swung;
        if ups > 0.02 {
            rex.tail = Tail::Bat(lerp(80.0, long, ups), lerp(2.9, hit, ups.min(1.0)));
        }
        rex.look = lerp(1.0, -1.0, eo(seg(b, -1.1, -0.95)));
        rex.nose = 0.30 * seg(b, -1.1, -0.9) * (1.0 - swung);
        rex.head = (-6.0, -6.0 * swung);
        rex.tilt = -0.14 * ups * (1.0 - swung) + 0.10 * swung;
        // it scrapes with one foot
        let k = wave(2.0 * b) * ready;
        rex.feet[0] = (-10.0 + 16.0 * k, 6.0 * k.max(0.0));
        rex.feet[1] = (8.0, 0.0);
        if ready > 0.5 && k < -0.6 {
            fx.dust(polar(foot, 0.5 * dmath::PI, 20.0), 40.0, seg(-k, 0.6, 1.4), seed.into());
        }
        if b > CRACK && swung < 0.98 {
            // the light the bat draws
            let hips = rex.hips();
            let line: Vec<P3> = (0..=8)
                .map(|i| rex.world(polar(hips, hit - 1.1 * (1.0 - f64::from(i) / 8.0) * swung, 0.96 * long)))
                .collect();
            fx.trail(&line, 34.0, WHITE, 0.9);
        }
    } else {
        // it claps, and this time the two tiny arms just reach each other
        let k = there(b, 0.6, goes(p.slot), 0.12);
        let open = wave(b).abs();
        rex.arms = [
            (lerp(-0.7, -0.35 - 0.35 * open, k), lerp(0.5, 0.75 - 1.1 * open, k)),
            (lerp(-0.6, -0.75 + 0.75 * open, k), lerp(0.6, 0.55 + 0.75 * open, k)),
        ];
        rex.reach = 1.0 + 0.25 * k;
        rex.head = (0.0, 12.0 * k + 3.0 * wave(b));
        rex.nose = 0.14 * k;
        rex.jaw = 0.10 + 0.25 * k;
        for i in 1..=3 {
            if let Some(u) = after(b, 0.5 * f64::from(i), 0.3).filter(|_| k > 0.5) {
                let at = behind(rex.world((82.0, 18.0)), -30.0);
                little_star(fx, moved(at, (0.0, 0.0, 20.0 * u)), 15.0 * (1.0 - u) + 2.0, u, GOLD);
            }
        }
    }
    in_the_picture(s, rex).draw(fx);
    // crack
    if let Some((at, _)) = meteor(s, p, CRACK) {
        let age = (b - CRACK) * s.beat;
        fx.star(behind(at, -40.0), 96.0, GOLD, age, seed.into());
        fx.flash(at, SKY, 1.8, 360.0, age);
        fx.shock(foot, 170.0, seg(age, 0.0, 0.4), GOLD);
        if age >= 0.0 {
            fx.embers(at, angle(from, end), age, 0.9, 14, 460.0, GOLD, seed.into());
        }
    }
    for t in p.all("goes_through") {
        let Some(&v) = t.who.first() else { continue };
        let (hit, way) = s.side(v, from);
        if t.b < -0.01 {
            fx.blow(hit, Some(way), LAVA, 1.5, (b - t.b) * s.beat, (seed + v as u32).into());
        }
    }
    // boom
    let age = b * s.beat;
    explosion(fx, up(end, 44.0), 126.0, age, seed);
    fx.shock(end, 215.0, seg(age, 0.0, 0.5), LAVA);
    if b >= 0.0 {
        fx.pool(end, 210.0, LAVA, 1.1 * (1.0 - seg(b, 0.2, 1.2)));
        for i in 0..5u32 {
            // pieces of it fly off, burning
            let d = |k: u64| dice(seed, 50 + 7 * u64::from(i) + k);
            let u = seg(b, 0.0, 0.9 + 0.3 * d(1));
            if u < 1.0 {
                let to = polar(end, (f64::from(i) + d(2)) * dmath::TAU / 5.0, 90.0 + 80.0 * d(3));
                let q = Throw::new(up(end, 50.0), up(to, 6.0), 120.0 + 60.0 * d(4)).at(u);
                let mut t = Tool::new(Place::facing(q, 6.0 * u + d(5)));
                let r = 17.0 * (1.0 - 0.6 * u);
                // (a splinter of rock, hot along one side)
                let lump = [
                    (-r, -0.5 * r),
                    (0.3 * r, -0.9 * r),
                    (r, 0.0),
                    (0.2 * r, 0.9 * r),
                    (-0.7 * r, 0.6 * r),
                ];
                t.slab(&lump, mix([255.0, 200.0, 80.0], LAVA, seg(u, 0.0, 0.5)));
                t.slab(
                    &[
                        (-0.9 * r, -0.4 * r),
                        (0.2 * r, -0.5 * r),
                        (0.1 * r, 0.8 * r),
                        (-0.7 * r, 0.5 * r),
                    ],
                    [122.0, 78.0, 66.0],
                )
                .flat();
                fx.tool(t);
            }
        }
    }
}

/// Whoever is in the line is rolled over, and whoever the meteor goes off under is thrown up, black with soot.
fn blown_up(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(boom) = p.told("boom") else { return Body::SAME };
    let front = p.told("meteor").map_or(1.0, |t| side(s, s.at(t.sq[0]), s.at(t.sq[1])));
    let through = p.all("goes_through").find(|t| t.who.first() == Some(&who));
    let mut body = Body::SAME;
    if let Some(u) = through
        .map(|t| b - t.b)
        .filter(|&u| u >= 0.0 && !boom.who.contains(&who))
    {
        body.by.2 = 60.0 * hop(u, 0.0, 0.6);
        body.roll = 360.0 * front * eo(seg(u, 0.0, 0.6)) * f64::from(u8::from(u < 0.6));
        body.tint = dyed(s.color(who), SOOT, 0.6 * seg(u, 0.0, 0.1) * (1.0 - seg(u, 1.0, 1.8)));
    }
    if boom.who.contains(&who) {
        if b < 0.0 {
            // it sees it come
            let fears = there(b, CRACK, 0.0, 0.08);
            body.by.0 = 3.0 * fears * wave(8.0 * b);
            body.squash = (1.0 + 0.10 * fears, 1.0 - 0.14 * fears);
        } else {
            let u = seg(b, 0.0, 0.95);
            let lands = hop(b, 0.95, 1.35);
            body.by.2 = 125.0 * bump(u);
            body.roll = 720.0 * front * u * f64::from(u8::from(u < 1.0));
            body.squash = (1.0 + 0.34 * lands, 1.0 - 0.38 * lands);
            body.tint = dyed(s.color(who), SOOT, 0.85 * seg(b, 0.0, 0.08) * (1.0 - seg(b, 1.5, 2.4)));
        }
    }
    body
}
