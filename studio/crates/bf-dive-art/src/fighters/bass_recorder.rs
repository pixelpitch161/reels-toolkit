//! Bass Recorder, the tape recorder: the enemy's own last steps as a copy of tape, two arrow heads that make it run, a cassette full of
//! tape with a pencil to wind it up again, and the three best hits of the fight once more.

use super::prelude::*;

mod tape;

use tape::{
    AQUA, CREAM, Copied, SHINE, belt, cassette, coil, curls, fat_ball, golden_record, loops, pencil, reel, ribbon,
    strip,
};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => playback(fx, s, p, b),
        Slot::Lv2 => fast_forward(fx, s, p, b),
        Slot::Lv3 => tape_salad(fx, s, p, b),
        Slot::Low => greatest_hits(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "heads" => wound_on(fx, s, it, b),
        "tape" => salad(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return plays(b);
    }
    match p.slot {
        Slot::Ability => run_into(s, p, b, who),
        Slot::Lv2 => clicked(p, b, who),
        Slot::Lv3 => under_the_cassette(p, b, who),
        Slot::Low => dragged(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "heads" => at_double_speed(s, it, b, who),
        "tape" => wound_up(s, it, b, who),
        _ => Body::SAME,
    }
}

/// Its tape runs: the recorder in its glass turns as reels do.
fn plays(b: f64) -> Body {
    let k = there(b, -3.1, 0.5, 0.4);
    Body {
        turn: 360.0 * eo(seg(b, -3.1, 0.6)) * 2.0,
        roll: 5.0 * k * wave(b),
        ..Body::SAME
    }
}

// ---- Playback

/// When the tape lights up, and when the copy is out of its reel.
const LIGHTS: (f64, f64) = (-3.1, -2.45);
const OUT: (f64, f64) = (-2.55, -2.0);

/// When the copy lands on its squares: the last one but the enemy's own on beat 3.
fn lands(hops: usize, i: usize) -> f64 {
    let space = if hops > 1 {
        (0.92 / (hops - 1) as f64).min(0.5)
    } else {
        0.5
    };
    -1.0 - space * (hops - 1 - i) as f64
}

/// Where the copy is at beat `b`: its foot, how high it is, and which way it goes.
fn on_its_way(way: &[(f64, f64)], b: f64) -> ((f64, f64), f64, f64) {
    let hops = way.len() - 2;
    let on = |i: usize| angle(way[i], way[i + 1]);
    for i in 0..hops {
        let land = lands(hops, i);
        let takes = if hops > 1 {
            (lands(hops, 1) - lands(hops, 0)).min(0.42)
        } else {
            0.42
        };
        if b < land - takes {
            return (way[i], 0.0, on(i));
        }
        if b < land {
            let u = seg(b, land - takes, land);
            return (along(way[i], way[i + 1], eo(u)), 34.0 * bump(u), on(i));
        }
    }
    (way[hops], 0.0, on(hops))
}

fn playback(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(told), Some(foe)) = (p.told("tape"), p.foe()) else {
        return;
    };
    let way: Vec<(f64, f64)> = told.sq.iter().map(|&q| s.at(q)).collect();
    if way.len() < 2 {
        falls_on_its_head(fx, s, p, b, foe);
        return;
    }
    let age = b * s.beat;
    // its last way lights up, from where it set off
    let gone = seg(b, 0.35, 1.5);
    let grown = seg(b, LIGHTS.0, LIGHTS.1);
    let lit = 0.45 + 0.55 * bump(b.rem_euclid(1.0));
    if gone < 1.0 && grown > 0.0 {
        let from = along_path(&way, gone).0;
        let first = (gone * (way.len() - 1) as f64).floor() as usize + 1;
        let mut left = vec![from];
        left.extend(way.iter().skip(first));
        strip(fx, &left, grown, 40.0, b, lit * (1.0 - gone));
    }
    // the reel it comes out of spins on after all is over, and the end of the tape flaps
    let start = way[0];
    let up_k = eo(seg(b, LIGHTS.0, LIGHTS.0 + 0.5)) * (1.0 - ei(seg(b, 2.3, 2.7)));
    let speed = if b < 0.0 { 2.2 * b } else { 2.2 * b + 0.4 * b * b };
    let hub = up(start, 46.0 * up_k + 5.0 * hop(b, OUT.0, OUT.1));
    if up_k > 0.02 {
        let place = Place::facing(behind(hub, 16.0), 0.0);
        reel(
            fx,
            place,
            46.0 * up_k,
            -dmath::TAU * speed,
            1.0 - 0.8 * seg(b, OUT.0, 0.0),
        );
        if b > 0.3 {
            flaps(fx, behind(hub, 8.0), 46.0 * up_k, speed);
        }
    }
    // the copy winds itself out of it, and takes the same steps
    if (OUT.0..0.0).contains(&b) {
        let k = spring(seg(b, OUT.0, OUT.1));
        let (foot, h, on) = on_its_way(&way, b);
        let last = way.len() - 2;
        // it takes a run-up, and throws itself into its back
        let back = 26.0 * eo(seg(b, -0.62, -0.2)) * (1.0 - seg(b, -0.2, -0.1));
        let hit = ei(seg(b, -0.2, 0.0));
        let to = s.foot(foe);
        let stop = polar(to, angle(way[last], to), -62.0);
        let foot = along(polar(foot, on, -back), stop, hit);
        let lands = if h == 0.0 { 1.0 } else { 0.0 };
        let side = dmath::cos(on);
        let copy = Copied {
            size: k,
            roll: 0.22 * side * hit - 0.18 * side * seg(back, 0.0, 26.0) + 2.2 * (1.0 - k),
            squash: (1.0 - 0.06 * (1.0 - lands), 1.0 + 0.06 * (1.0 - lands)),
            winds: 0.9 * b,
            ..Copied::new(foe, up(foot, MID * k + h + 16.0 * bump(hit)))
        };
        copy.draw(fx, s);
        // the tape it is made of still runs to the reel
        if k > 0.2 {
            let line = Throw::new(up(start, 48.0), up(foot, MID + h), 26.0);
            let pts: Vec<P3> = (0..=8).map(|i| line.at(f64::from(i) / 8.0)).collect();
            ribbon(fx, &pts, 8.0, -b);
        }
    }
    // a puff at every step
    let hops = way.len() - 2;
    for i in 0..hops {
        fx.dust(
            way[i + 1],
            42.0,
            seg(b, lands(hops, i), lands(hops, i) + 0.6),
            u64::from(p.sn) + i as u64,
        );
    }
    if b < 0.0 {
        return;
    }
    // CRASH: into its back, and all of it is only tape again
    let from = way[way.len() - 2];
    let (at, on) = s.side(foe, from);
    fx.blow(at, Some(on), CREAM, 0.9 + 0.12 * told.n, age, u64::from(p.sn));
    let burst = up(polar(way[way.len() - 1], on, -58.0), MID);
    curls(fx, burst, Some(on + dmath::PI), 170.0, 6, seg(b, 0.0, 1.7), p.sn);
    fx.shock(way[way.len() - 1], 120.0, seg(age, 0.0, 0.4), AQUA);
}

/// The loose end of the tape on a reel at `hub`, `r` in radius: it flaps once every turn.
fn flaps(fx: &mut Fx, hub: P3, r: f64, speed: f64) {
    let a = -dmath::TAU * speed;
    let point = |i: u32| {
        let u = f64::from(i) / 6.0;
        let q = polar((0.0, 0.0), a - 0.75 * u * u, r * (0.7 + 0.95 * u));
        moved(hub, (q.0, 0.0, q.1))
    };
    let pts: Vec<P3> = (0..=6).map(point).collect();
    ribbon(fx, &pts, 7.0, 0.0);
}

/// It stood still: the copy is wound over its head, and falls on it.
fn falls_on_its_head(fx: &mut Fx, s: &Scene, p: &Played, b: f64, foe: usize) {
    let (age, top) = (b * s.beat, s.top(foe));
    let foot = s.foot(foe);
    // (no ribbon with a name hangs over an ability)
    let high = (headroom(s, up(foot, 0.0)) + 18.0).min(220.0).max(top.2 + 1.6 * MID);
    // the tape goes round and round where it stands
    let ring = there(b, LIGHTS.0, 1.2, 0.4);
    if ring > 0.0 {
        let line: Vec<(f64, f64)> = (0..=24)
            .map(|i| polar(foot, dmath::TAU * f64::from(i) / 24.0, 62.0 * ring))
            .collect();
        strip(fx, &line, seg(b, LIGHTS.0, LIGHTS.1), 26.0, b, ring);
    }
    if (OUT.0..0.0).contains(&b) {
        let k = spring(seg(b, OUT.0, OUT.1));
        let falls = ei(seg(b, -0.42, 0.0));
        let h = lerp(high, top.2 + 0.8 * MID, falls) + 7.0 * wave(0.5 * b) * (1.0 - falls);
        let copy = Copied {
            size: k,
            roll: 0.16 * wave(0.5 * b) * (1.0 - falls) + 3.0 * (1.0 - k),
            squash: (1.0 - 0.1 * falls, 1.0 + 0.14 * falls),
            winds: 0.9 * b,
            ..Copied::new(foe, up(foot, h))
        };
        copy.draw(fx, s);
        // the tape it is made of goes up to it, round and round
        let left = 1.0 - seg(b, -0.6, -0.2);
        if left > 0.0 {
            let pts: Vec<P3> = (0..=20)
                .map(|i| {
                    let u = f64::from(i) / 20.0;
                    let p = polar(foot, dmath::TAU * (1.6 * u - 0.9 * b), 62.0 * (1.0 - 0.5 * u * u));
                    up(p, (h - 0.6 * MID) * u * k)
                })
                .collect();
            ribbon(fx, &pts, 8.0 * left, -b);
        }
    }
    if b < 0.0 {
        return;
    }
    let at = up(foot, 1.9 * MID);
    fx.blow(behind(at, 14.0), None, CREAM, 1.0, age, u64::from(p.sn));
    curls(fx, at, None, 128.0, 8, seg(b, 0.0, 2.0), p.sn);
    dizzy(fx, s.top(foe), 0.5 * b, there(b, 0.3, 2.2, 0.3), SHINE);
}

/// It hears something behind it, turns round, and there it comes.
fn run_into(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("tape").filter(|_| Some(who) == p.foe()) else {
        return Body::SAME;
    };
    let n = told.sq.len();
    if n < 2 {
        let looks = there(b, -1.6, -0.1, 0.3);
        let flat = hop(b, -0.02, 0.9);
        return Body {
            roll: 9.0 * looks * wave(0.5 * b),
            squash: (1.0 + 0.3 * flat, 1.0 - 0.42 * flat),
            ..Body::SAME
        };
    }
    let (from, to) = (s.at(told.sq[n - 2]), s.at(told.sq[n - 1]));
    let on = angle(from, to);
    // (round, and its back to the front again as it is hit)
    let turns = eo(seg(b, -0.95, -0.55)) * (1.0 - seg(b, 0.0, 0.7));
    let start = hop(b, -0.62, -0.2);
    let flies = hop(b, 0.0, 0.8);
    let co = dmath::cos(on);
    Body {
        by: (
            22.0 * flies * co,
            22.0 * flies * dmath::sin(on),
            14.0 * start + 26.0 * flies,
        ),
        turn: 180.0 * turns,
        roll: -12.0 * co * start + 30.0 * flies * if co.abs() < 0.2 { 1.0 } else { co.signum() },
        squash: (1.0 - 0.14 * flies, 1.0 + 0.1 * start),
        ..Body::SAME
    }
}

// ---- FAST FORWARD

/// Two fat arrow heads that point to the right, as on the button of every recorder: their middle at `at`, `size` of their size, `shown` how much
/// of each is there. They glow in their own light, `lit` (0 to 1).
fn heads(fx: &mut Fx, at: P3, size: f64, shown: [f64; 2], lit: f64) {
    for (i, k) in shown.into_iter().enumerate() {
        if k * size < 0.05 {
            continue;
        }
        let x = (58.0 * i as f64 - 29.0) * size;
        let mut t = Tool::sized(Place::facing(moved(at, (x, 0.0, 0.0)), 0.0), size * k);
        t.slab(
            &[(-29.0, 44.0), (33.0, 0.0), (-29.0, -44.0)],
            mix(AQUA, WHITE, 0.25 + 0.5 * lit),
        );
        t.slab(&[(-21.0, 30.0), (20.0, 0.0), (-21.0, -30.0)], WHITE).flat();
        fx.tool(t);
    }
}

/// Where the two big heads hang before they come down on the enemy on floor point `foot`, and how big they are: over it, or in front of it
/// where the ribbon leaves no room, in the back rows.
fn hang(s: &Scene, foot: (f64, f64)) -> (P3, f64) {
    let low = 2.0 * MID + 36.0;
    let room = headroom(s, up(foot, 0.0)) - low;
    // (both of them in the picture, at the sides of the stage, too)
    let foot = (foot.0.clamp(s.geo.x0 + 78.0, s.geo.x1() - 78.0), foot.1);
    if room > 62.0 {
        let size = (room / 100.0).min(1.0);
        (behind(up(foot, low + 46.0 * size), -40.0), size)
    } else {
        (up((foot.0, foot.1 + 74.0), 40.0), 0.8)
    }
}

/// One lights up over it, then the other, and then somebody presses the button.
fn fast_forward(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let (age, foot) = (b * s.beat, s.foot(foe));
    if (-2.2..0.0).contains(&b) {
        let shown = [spring(seg(b, -2.12, -1.7)), spring(seg(b, -1.12, -0.7))];
        let (from, size) = hang(s, foot);
        let lifts = 10.0 * eo(seg(b, -0.6, -0.22));
        let press = ei(seg(b, -0.2, 0.0));
        let at = between(
            up((from.0, from.1), from.2 + lifts),
            behind(up(foot, 1.25 * MID), -40.0),
            press,
        );
        heads(fx, at, lerp(size, 1.0, press), shown, bump(b.rem_euclid(1.0)));
        fx.pool(foot, 80.0, AQUA, 0.5 * shown[0]);
    }
    if b < 0.0 {
        return;
    }
    // CLICK
    fx.blow(
        up((foot.0, foot.1 + 10.0), 1.8 * MID),
        None,
        AQUA,
        1.0,
        age,
        u64::from(p.sn),
    );
    fx.shock(foot, 130.0, seg(age, 0.0, 0.42), AQUA);
    if let Some(u) = after(b, 0.0, 0.7) {
        for i in 0..8 {
            let a = (f64::from(i) + 0.5) * dmath::TAU / 8.0;
            let ray = |r: f64| moved(up(foot, MID), (r * dmath::cos(a), 0.0, r * dmath::sin(a)));
            let (from, to) = (lerp(60.0, 104.0, eo(u)), lerp(84.0, 112.0, eo(u)));
            fx.pipe(&[(ray(from), 4.5 * (1.0 - u)), (ray(to), 4.5 * (1.0 - u))], WHITE, 0.0);
        }
    }
}

/// Pressed like a button, and up again.
fn clicked(p: &Played, b: f64, who: usize) -> Body {
    if Some(who) != p.foe() {
        return Body::SAME;
    }
    let ducks = 0.16 * seg(b, -0.6, -0.2) * (1.0 - seg(b, 0.0, 0.1));
    let pressed = 0.55 * hop(b, -0.06, 0.62) + ducks;
    Body {
        squash: (1.0 + 0.6 * pressed, 1.0 - pressed),
        ..Body::SAME
    }
}

/// When a run starts, how long it takes, and when its own move strikes, in beats after it is told of.
const RUN: f64 = 5.0 / 3.0;
const STRIKES: f64 = 3.0;

/// The two heads stay over it, small, until it has played. As it runs it leaves pictures of itself behind.
fn wound_on(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    if !s.there(who) {
        return;
    }
    let out = seg(b, it.goes, it.goes + 0.6);
    let run = it.all("runs").next();
    let since = run.map_or(-9.0, |r| b - r.b);
    let runs = there(since, -0.35, RUN + 0.2, 0.25);
    // from the big ones to the small ones
    let small = lerp(1.0, 0.44, eo(seg(b, 0.05, 0.6))) + 0.26 * runs;
    let (x, y, top) = s.top(who);
    let h = lerp(1.25 * MID, top + 54.0 + 10.0 * runs, eo(seg(b, 0.05, 0.6)));
    let quick = if runs > 0.0 { 3.0 * b } else { b };
    let blinks = 1.0 - quick.rem_euclid(1.0);
    let beats = [1.0 + 0.16 * blinks, 1.0 + 0.16 * (1.0 - (quick + 0.5).rem_euclid(1.0))];
    let shown = beats.map(|k| k * (1.0 - ei(out)));
    let lean = if b < 0.6 {
        -40.0 * (1.0 - seg(b, 0.05, 0.6))
    } else {
        0.0
    };
    heads(fx, behind((x, y, h + 30.0 * out), lean), small, shown, blinks);
    if (0.0..RUN + 0.5).contains(&since) {
        // where it was a moment ago, and a moment before that
        for (i, back) in [0.17, 0.34, 0.52].into_iter().enumerate() {
            let then = (since - back).max(0.0);
            let t = s.t - (since - then) * s.beat;
            let at = s.mid_at(who, t);
            let k = (0.62 - 0.17 * i as f64) * (1.0 - seg(since, RUN + 0.1, RUN + 0.5));
            if dist((at.0, at.1), s.foot(who)) > 14.0 {
                fx.ghost(at, who, MID, AQUA, k);
            }
        }
        let was = s.mid_at(who, s.t - 0.09 * s.beat);
        let now = s.mid(who);
        if since < RUN && dist((was.0, was.1), (now.0, now.1)) > 4.0 {
            let way = angle((was.0, was.1), (now.0, now.1));
            fx.streaks(now, way, 150.0, 34.0, WHITE, 0.8);
        }
    }
    // it stops at last: a long skid
    if let Some(r) = run
        && r.sq.len() > 1
    {
        let (from, to) = (s.at(r.sq[r.sq.len() - 2]), s.at(r.sq[r.sq.len() - 1]));
        let k = seg(since, RUN - 0.2, RUN) * (1.0 - seg(since, RUN + 0.8, RUN + 1.6));
        let side = angle(from, to) + dmath::PI / 2.0;
        for off in [-15.0, 15.0] {
            let (p, q) = (polar(along(from, to, 0.35), side, off), polar(to, side, off));
            fx.floor().line(p, q, 7.0, [40.0, 26.0, 52.0], 0.7 * k);
        }
        fx.dust(to, 64.0, seg(since, RUN, RUN + 0.8), u64::from(it.id) + 40);
    }
    for (i, bump) in it.all("bump").enumerate() {
        if let Some(&q) = bump.sq.first().filter(|_| b >= bump.b) {
            let at = up(s.at(q), 1.9 * MID);
            fx.blow(
                behind(at, -8.0),
                None,
                WHITE,
                0.8,
                (b - bump.b) * s.beat,
                u64::from(it.id) * 7 + i as u64,
            );
        }
    }
    // nobody there: it strikes the empty air
    if let Some(m) = it.all("misses").next()
        && let Some(u) = after(b, m.b, 0.6)
    {
        let a0 = -2.4 + 3.4 * eo(u);
        let foot = s.foot(who);
        fx.blade(
            up(foot, MID),
            92.0,
            a0 - 1.5 * (1.0 - u),
            a0,
            26.0,
            WHITE,
            0.8 * (1.0 - u),
        );
        fx.dust(foot, 60.0, u, u64::from(it.id) + 80);
    }
}

/// It hums; it runs and leans into it, bounces off whoever is in the way, skids, and looks round for the one it wanted.
fn at_double_speed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if b > it.goes + 0.9 {
        return Body::SAME;
    }
    let bumped = it.all("bump").filter(|t| t.who.get(1) == Some(&who));
    let mut body = Body::SAME;
    for t in bumped {
        let k = hop(b, t.b - 0.05, t.b + 0.7);
        body = body.and(Body {
            squash: (1.0 + 0.4 * k, 1.0 - 0.45 * k),
            turn: 360.0 * eo(seg(b, t.b, t.b + 0.9)),
            ..Body::SAME
        });
    }
    if it.came.who.first() != Some(&who) {
        return body;
    }
    let Some(run) = it.all("runs").next() else {
        // wound up: it cannot keep still
        let k = there(b, 0.6, it.goes, 0.4);
        return body.and(Body {
            roll: 2.6 * k * wave(6.0 * b),
            turn: 360.0 * 2.0 * eo(seg(b, 0.0, 1.4)),
            ..Body::SAME
        });
    };
    let since = b - run.b;
    let sq: Vec<(f64, f64)> = run.sq.iter().map(|&q| s.at(q)).collect();
    let step = ((since + 1.0 / 3.0) * 3.0).clamp(0.0, sq.len() as f64 - 1.0);
    let i = (step.floor() as usize).min(sq.len().saturating_sub(2));
    let co = if sq.len() > 1 {
        dmath::cos(angle(sq[i], sq[i + 1]))
    } else {
        0.0
    };
    let runs = there(since, -0.35, RUN + 0.02, 0.15);
    let brakes = hop(since, RUN - 0.05, RUN + 0.55);
    // over the head of whoever it runs into
    let over: f64 = it
        .all("bump")
        .map(|t| hop(b, t.b - 0.32, t.b + 0.32))
        .fold(0.0, f64::max);
    let looks = there(since, RUN + 0.45, STRIKES - 0.1, 0.15) * wave(1.1 * (since - RUN - 0.45));
    let trips = it.all("misses").next().map_or(0.0, |m| hop(b, m.b - 0.15, m.b + 0.9));
    body.and(Body {
        by: (0.0, 0.0, 2.0 * MID * over),
        roll: (17.0 * runs - 20.0 * brakes + 34.0 * trips) * if co.abs() < 0.2 { 1.0 } else { co.signum() }
            + 9.0 * looks,
        turn: 75.0 * looks,
        squash: (1.0 + 0.1 * runs, 1.0 - 0.08 * runs - 0.2 * trips),
        ..Body::SAME
    })
}

// ---- TAPE SALAD

/// The one it lands on, if somebody stands in the middle: over whose head it stops.
fn under_it(s: &Scene, p: &Played, mid: (f64, f64)) -> f64 {
    let on = s.nearest(mid, 40.0, |f| f == p.who);
    on.map_or(48.0, |f| s.top(f).2 + 40.0)
}

/// The cassette comes down on beat 3, there is far too much tape in it, and it bursts.
fn tape_salad(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(mid) = p.told("tape").and_then(|t| t.sq.first()).map(|&q| s.at(q)) else {
        return;
    };
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    let sits = under_it(s, p, mid);
    let front = -30.0;
    if (-1.95..0.0).contains(&b) {
        let from = (headroom(s, up(mid, 0.0)) + 160.0).max(300.0);
        let falls = ei(seg(b, -1.95, -1.0));
        let h = lerp(from, sits, falls) + 12.0 * hop(b, -1.0, -0.6);
        let fat = seg(b, -0.9, 0.0) * (0.75 + 0.25 * wave(4.0 * b));
        let size = 1.12 * (1.0 + 0.1 * seg(b, -0.5, 0.0)) * (1.0 - 0.14 * hop(b, -1.0, -0.7));
        let roll = 0.5 * (1.0 - falls) + 0.07 * seg(b, -0.8, -0.1) * wave(3.5 * b);
        let place = Place::facing(behind(up(mid, h), front), roll);
        cassette(fx, place, size, fat, 5.0 * b, None);
        // the first of it comes out already
        let out = seg(b, -0.8, -0.05);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let from = up((mid.0 + 40.0 * side, mid.1), h - 34.0);
            let to = up(
                (mid.0 + side * (40.0 + 40.0 * out), mid.1 + 20.0),
                h - 34.0 - 34.0 * out,
            );
            if out > 0.1 {
                coil(
                    fx,
                    behind(from, front),
                    behind(to, front),
                    8.0 * out,
                    b + 0.5 * i as f64,
                );
            }
        }
        fx.pool(mid, 90.0, AQUA, 0.6 * seg(b, -1.9, -1.0));
    }
    fx.dust(mid, 70.0, seg(b, -1.0, -0.3), seed);
    let Some(u) = after(b, 0.0, 1.5) else { return };
    // BURST: two halves of a cassette, and tape in all directions
    fx.blow(behind(up(mid, sits), front), None, CREAM, 1.35, age, seed);
    fx.shock(mid, 230.0, seg(age, 0.0, 0.5), AQUA);
    for side in [-1.0, 1.0] {
        let fly = Throw::new(up(mid, sits), up((mid.0 + 175.0 * side, mid.1 + 60.0), 24.0), 60.0).in_view(s, 40.0);
        let k = 1.12 * (1.0 - ei(seg(u, 0.72, 1.0)));
        let place = Place::facing(behind(fly.at(eo(1.4 * u)), front), 2.6 * side * eo(1.3 * u));
        cassette(fx, place, k, 1.0, 5.0 * b, Some(side));
    }
    let left = 1.0 - seg(b, 0.55, 1.0);
    if left > 0.0 {
        for i in 0..8u32 {
            let a = (f64::from(i) + 0.4 * dice(p.sn, u64::from(i))) * dmath::TAU / 8.0;
            let far = 165.0 * eo(seg(b, 0.0, 0.4));
            let end = up(polar(mid, a, far), lerp(sits, 8.0, eo(seg(b, 0.1, 0.9))));
            let from = up(polar(mid, a, 0.3 * far), lerp(sits, 8.0, eo(seg(b, 0.1, 0.8))));
            coil(fx, from, end, 13.0 * left, 0.6 * b);
        }
    }
    curls(fx, up(mid, sits), None, 190.0, 7, seg(b, 0.0, 1.6), p.sn);
}

/// Whoever it lands on is pressed, and all of them jump as it bursts.
fn under_the_cassette(p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("tape").filter(|t| t.who.contains(&who)) else {
        return Body::SAME;
    };
    let first = told.who.first() == Some(&who);
    let presses = if first { hop(b, -1.04, -0.6) } else { 0.0 };
    let flies = hop(b, 0.0, 0.9);
    Body {
        by: (0.0, 0.0, 34.0 * flies),
        roll: 360.0 * eo(seg(b, 0.0, 0.9)),
        squash: (1.0 + 0.24 * presses, 1.0 - 0.3 * presses),
        ..Body::SAME
    }
}

/// When the pencil has come down, when everybody is in the ball, when it comes down, against when the pencil is told of.
const WOUND: f64 = 1.0;
const SLAM: f64 = 2.0;

/// The tape lies there, and sticks to them; then a pencil comes and winds it up.
fn salad(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&at) = it.came.sq.first() else { return };
    let mid = s.at(at);
    let pencils = it.all("pencil").next();
    let since = pencils.map_or(-9.0, |t| b - t.b);
    let winds = ei(seg(since, 0.1, WOUND));
    let gone = b > it.goes;
    if !gone {
        let grown = eo(seg(b, 0.0, 0.7));
        for dr in -1..=1i8 {
            for dc in -1..=1i8 {
                let q = Sq::new(at.c + dc, at.r + dr);
                if s.geo.on(i32::from(q.c).into(), i32::from(q.r).into()) {
                    loops(fx, s.at(q), mid, winds, grown, b);
                }
            }
        }
    }
    let stuck: Vec<usize> = it.came.who.iter().copied().filter(|&v| s.there(v)).collect();
    if b > 0.35 && since < WOUND {
        for &v in &stuck {
            let ((x, y, h), r) = (s.mid(v), MID);
            belt(fx, (x, y, h), r, 0.0, b + 0.3 * v as f64);
            // one long curly band behind it, wherever it goes
            let foot = s.foot(v);
            let far = dist(foot, mid);
            if far > 70.0 {
                let on = angle(mid, foot);
                let from = up(polar(mid, on, 26.0), 5.0);
                let to = up(polar(foot, on, -34.0), 20.0);
                coil(fx, from, to, 21.0, 0.35 * b);
            }
        }
    }
    let Some(told) = pencils else { return };
    let some: Vec<usize> = told.who.iter().copied().filter(|&v| s.there(v)).collect();
    // it sticks in the middle, turns, lifts them all up, and down
    let lift = 74.0 * eo(seg(since, WOUND, WOUND + 0.55)) * (1.0 - ei(seg(since, SLAM - 0.24, SLAM)));
    let turn = 1.3 * seg(since, 0.1, 0.5) + 2.6 * (since - 0.3).clamp(0.0, SLAM - 0.3);
    let leaves = ei(seg(since, SLAM + 0.35, SLAM + 1.0));
    if (-0.7..SLAM + 1.0).contains(&since) {
        let room = headroom(s, up(mid, 0.0)).clamp(110.0, 236.0) - 6.0;
        let long = 250.0;
        let aside = (long * long - room * room).max(0.0).sqrt() + 14.0 * wave(turn);
        let side = if mid.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
            -1.0
        } else {
            1.0
        };
        let comes = 260.0 * (1.0 - ei(seg(since, -0.7, 0.0))) + 300.0 * leaves;
        let tip = up((mid.0 + side * 0.5 * comes, mid.1), lift + comes);
        let end = (tip.0 + side * aside, tip.1 - 4.0, tip.2 + (room - 0.5 * lift).max(90.0));
        pencil(fx, tip, end, 0.5 * turn);
    }
    if (0.25..SLAM).contains(&since) {
        let r = 70.0 * eo(seg(since, 0.25, WOUND + 0.1)) * (1.0 + 0.04 * wave(3.0 * since));
        let inside = if since > 0.8 { some.as_slice() } else { &[] };
        fat_ball(fx, behind(up(mid, 0.96 * r + lift), -24.0), r, 0.7 * turn, inside);
    }
    if since >= 0.0 {
        fx.dust(mid, 46.0, seg(since, 0.0, 0.7), u64::from(it.id) + 5);
    }
    if since < SLAM {
        return;
    }
    let slam = since - SLAM;
    fx.blow(
        behind(up(mid, 40.0), -30.0),
        None,
        CREAM,
        1.5,
        slam * s.beat,
        u64::from(it.id) + 9,
    );
    fx.shock(mid, 240.0, seg(slam, 0.0, 0.8), SHINE);
    fx.dust(mid, 130.0, seg(slam, 0.0, 1.2), u64::from(it.id) + 6);
    curls(fx, up(mid, 50.0), None, 170.0, 10, seg(slam, 0.0, 1.8), it.id + 3);
}

/// In the ball with it, and out again.
fn wound_up(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(told) = it.all("pencil").next().filter(|t| t.who.contains(&who)) else {
        return Body::SAME;
    };
    let since = b - told.b;
    if since < 0.0 {
        return Body::SAME;
    }
    if since < WOUND - 0.12 {
        let k = ei(seg(since, 0.0, WOUND - 0.12));
        return Body {
            roll: 540.0 * k,
            scale: 1.0 - 0.25 * k,
            ..Body::SAME
        };
    }
    if since < SLAM {
        return Body::HIDDEN;
    }
    // they shoot out of it
    let u = eo(seg(since, SLAM, SLAM + 0.7));
    let Some(mid) = it.came.sq.first().map(|&q| s.at(q)) else {
        return Body::SAME;
    };
    let foot = s.foot(who);
    let flies = hop(since, SLAM, SLAM + 0.7);
    Body {
        by: ((mid.0 - foot.0) * (1.0 - u), (mid.1 - foot.1) * (1.0 - u), 78.0 * flies),
        roll: 720.0 * u,
        scale: 0.6 + 0.4 * u,
        ..Body::SAME
    }
}

// ---- GREATEST HITS

/// How much bigger than a ball the copies are.
const BIG: f64 = 1.5;

/// On which side of floor point `at` copy `i` waits: the first on the left, the second on the right, where there is room for it.
fn its_side(s: &Scene, at: (f64, f64), i: usize) -> f64 {
    let side = if i == 0 { -1.0 } else { 1.0 };
    let there = at.0 + 110.0 * side;
    if there < s.geo.x0 - 10.0 || there > s.geo.x1() + 10.0 {
        -side
    } else {
        side
    }
}

fn greatest_hits(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let hits: Vec<&Told> = p.all("hit").collect();
    // the reel beside it, and the tape from there round the enemy
    let foot = s.foot(p.who);
    let aside = if s.foot(foe).0 < foot.0 { -1.0 } else { 1.0 };
    let grown = eo(seg(b, -3.4, -2.95)) * (1.0 - ei(seg(b, 3.0, 3.5)));
    let speed = 1.6 * (b + 3.4) + if b > 0.0 { 0.8 * b } else { 0.0 };
    let hub = up((foot.0 + 58.0 * aside, foot.1 + 22.0), 50.0 * grown);
    if grown > 0.02 {
        reel(
            fx,
            Place::facing(hub, 0.0),
            46.0 * grown,
            -dmath::TAU * speed,
            1.0 - seg(b, -3.0, 0.4),
        );
        if b > 0.4 {
            flaps(fx, behind(hub, -8.0), 46.0 * grown, speed);
        }
    }
    let holds = seg(b, -3.1, -2.65);
    if holds > 0.0 && b < 0.35 && s.there(foe) {
        let ((x, y, h), r) = s.ball(foe).unwrap_or((s.mid(foe), MID));
        let (bx, by, bh) = (x, y, h);
        let to = (bx - 0.8 * r * aside, by + 6.0, bh - 0.3 * r);
        let lets = seg(b, 0.0, 0.35);
        let line = Throw::new(hub, to, 34.0 + 26.0 * wave(0.5 * b).abs());
        let pts: Vec<P3> = (0..=14)
            .map(|i| {
                let u = lerp(lets, 1.0, f64::from(i) / 14.0) * holds;
                let (x, y, h) = line.at(u);
                (x, y, (h + 7.0 * wave(1.5 * u - 1.2 * b)).max(5.0))
            })
            .collect();
        ribbon(fx, &pts, 9.0, -b);
        if holds >= 1.0 {
            belt(fx, (x, y, h), r, 0.0, b);
        }
    }
    for (i, hit) in hits.iter().enumerate() {
        let (Some(&to), Some(&by)) = (hit.sq.get(1), hit.who.get(1)) else {
            continue;
        };
        let at = s.at(to);
        let best = hit.n > 1.5;
        let since = b - hit.b;
        let comes = if best { -0.92 } else { -0.72 };
        let seed = p.sn * 5 + i as u32;
        let last = hits.get(i + 1).map_or(9.0, |h| h.b - 0.72);
        if since >= comes && since < 0.0 {
            let k = spring(seg(since, comes, comes + 0.4));
            let goes = ei(seg(since, -0.17, 0.0));
            let back = eo(seg(since, -0.45, -0.2)) * (1.0 - goes);
            let mut copy = Copied {
                size: BIG * k,
                winds: 0.8 * b,
                ..Copied::new(by, up(at, MID))
            };
            if best {
                let (r, h) = sun(s, at);
                let from = (at.0, at.1 - 8.0, h + 0.35 * r);
                let onto = up(at, 2.0 * MID + 0.35 * MID * BIG);
                copy.at = between(moved(from, (0.0, 0.0, 14.0 * back)), onto, goes);
                copy.squash = (1.0 - 0.08 * goes, 1.0 + 0.12 * goes);
            } else {
                let side = its_side(s, at, i);
                let far = lerp(118.0 + 26.0 * back, 74.0, goes);
                copy.at = up((at.0 + side * far, at.1 + 4.0), MID * BIG * k + 8.0 * back);
                copy.roll = side * (0.3 * back - 0.35 * goes);
            }
            if best {
                copy.at = behind(copy.at, -20.0);
            }
            copy.draw(fx, s);
        }
        if best {
            // the best one has a golden record behind it, like a sun
            let k = spring(seg(since, comes - 0.05, comes + 0.45)) * (1.0 - ei(seg(since, 0.9, 1.5)));
            let (r, h) = sun(s, at);
            if k > 0.02 {
                // (behind whoever stands there, though it is high up)
                let mid = behind((at.0, at.1 - 56.0, h), 0.5 * (h - 58.0));
                golden_record(fx, mid, r * k, 0.6 * b, seg(since, -0.6, -0.1));
                fx.lit((at.0, at.1 - 40.0, h), GOLD, 2.2 * k, 240.0);
                fx.pool(at, 170.0, GOLD, 0.7 * k);
            }
        }
        if since < 0.0 || b > last + 1.2 {
            continue;
        }
        let side = its_side(s, at, i);
        let (point, way) = if best {
            (up((at.0, at.1 + 8.0), 2.0 * MID), None)
        } else {
            let way = if side < 0.0 { 0.0 } else { dmath::PI };
            (up((at.0 + 50.0 * side, at.1 + 8.0), MID + 8.0), Some(way))
        };
        let (col, size) = if best { (GOLD, 1.7) } else { (CREAM, 0.95 + 0.2 * hit.n) };
        fx.blow(point, way, col, size, since * s.beat, u64::from(seed));
        fx.shock(
            at,
            if best { 260.0 } else { 120.0 },
            seg(since, 0.0, 0.8),
            if best { GOLD } else { AQUA },
        );
        let burst = if best {
            point
        } else {
            up((at.0 + 90.0 * side, at.1), 1.2 * MID)
        };
        curls(
            fx,
            burst,
            way.map(|w| w + dmath::PI),
            140.0,
            if best { 9 } else { 6 },
            seg(since, 0.0, 1.5),
            seed,
        );
    }
}

/// How big the golden record is behind who stands on floor point `at`, and how high its middle: as big as there is room.
fn sun(s: &Scene, at: (f64, f64)) -> (f64, f64) {
    let room = headroom(s, (at.0, at.1 - 56.0, 0.0)).clamp(150.0, 262.0);
    (0.42 * room, 0.56 * room)
}

/// Dragged from one to the next, and hit by each.
fn dragged(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if Some(who) != p.foe() {
        return Body::SAME;
    }
    let mut body = Body::SAME;
    for (i, hit) in p.all("hit").enumerate() {
        let (Some(&from), Some(&to)) = (hit.sq.first(), hit.sq.get(1)) else {
            continue;
        };
        let ((x0, _), at) = (s.at(from), s.at(to));
        let since = b - hit.b;
        // it struggles on its way
        let goes = hop(since, -0.62, 0.0);
        let way = if at.0 < x0 { -1.0 } else { 1.0 };
        body = body.and(Body {
            by: (0.0, 0.0, 10.0 * goes * wave(3.0 * since).abs()),
            roll: -22.0 * way * goes,
            ..Body::SAME
        });
        let hurt = hop(since, 0.0, if hit.n > 1.5 { 1.1 } else { 0.38 });
        body = body.and(if hit.n > 1.5 {
            Body {
                squash: (1.0 + 0.42 * hurt, 1.0 - 0.55 * hurt),
                ..Body::SAME
            }
        } else {
            let side = its_side(s, at, i);
            Body {
                by: (-24.0 * side * hurt, 0.0, 14.0 * hurt),
                roll: -50.0 * side * hurt,
                squash: (1.0 - 0.18 * hurt, 1.0 + 0.1 * hurt),
                ..Body::SAME
            }
        });
    }
    body
}
